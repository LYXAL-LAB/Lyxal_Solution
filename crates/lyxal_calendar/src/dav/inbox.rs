// SPDX-License-Identifier: AGPL-3.0-only

//! Boîtes des invitations (RFC 6638 §2). Un message y est déjà appliqué à l'agenda : le logiciel le
//! signale, puis l'efface.

use super::{failure, page, CalendarDav, Place, Written, CONTENT_TYPE, INBOX, OUTBOX, ROUNDS};
use crate::{models::*, object::timestamp, CalendarError};
use jiff::Timestamp;
use lyxal_dav::{
    webdav::{
        valid_availability, Collection, Content, ContentRead, DavCondition, DavFailure, DavKind,
        DavProperty, DavResource, DavStatus, ETag, MemberPage, Object, Privilege, PropertyChange,
        PropertyQuery, PropertyRefusal, PropertyValue, ResourcePath, Rights, WriteRefusal,
    },
    xml::{XmlName, XmlNamespace, XmlNode, XmlValue},
};
use lyxal_surreal::ToSql;
use uuid::Uuid;

/// Octets demandés à la base au plus par lecture.
const MAX_READ: usize = 128 << 20;

/// Heures de travail (RFC 7953 §7.2.4) et agenda des invitations (RFC 6638 §9.2).
const AVAILABILITY: &str = "calendar-availability";
const DEFAULT: &str = "schedule-default-calendar-URL";

fn caldav(name: &'static str) -> XmlName {
    XmlName::new(XmlNamespace::CalDav, name)
}

impl CalendarDav {
    pub(super) fn describe_box(&self, name: &'static str) -> Result<DavResource, DavFailure> {
        let arrivals = name == INBOX;
        let (kind, reports): (_, &[_]) = match arrivals {
            true => ("schedule-inbox", &["calendar-query", "calendar-multiget"]),
            false => ("schedule-outbox", &[]),
        };
        Ok(DavResource {
            path: self.calendar_path(name)?,
            kind: DavKind::Collection(Collection {
                types: vec![caldav(kind)],
                reports: reports.iter().map(|name| caldav(name)).collect(),
                leaf: true,
                ..Collection::default()
            }),
            rights: Rights::Read,
            owner: Some(self.person.principal.clone()),
            etag: None,
            modified: None,
            created: None,
            properties: Vec::new(),
        })
    }

    /// Boîte d'arrivée et ses réglages, lus seulement s'ils sont demandés.
    pub(super) async fn describe_inbox(
        &self,
        query: &PropertyQuery,
    ) -> Result<DavResource, DavFailure> {
        let mut inbox = self.describe_box(INBOX)?;
        let content = query.wants(&caldav(AVAILABILITY), false);
        if !content && !query.wants(&caldav(DEFAULT), false) {
            return Ok(inbox);
        }
        let params = InboxSettingsParams { content };
        let found = self.user.inbox_settings(params).await.map_err(failure)?;
        if let Some(calendar) = &found.calendar {
            let address = self.calendar_path(calendar)?.to_string();
            inbox.properties.push(DavProperty {
                name: caldav(DEFAULT),
                value: PropertyValue::Addresses(vec![address]),
            });
        }
        if let (Some(id), Some(hours)) = (&found.inbox, &found.availability) {
            let text = self.hours(id, &hours.content, &hours.sealed_key).await?;
            inbox.properties.push(DavProperty {
                name: caldav(AVAILABILITY),
                value: PropertyValue::Text(text),
            });
        }
        Ok(inbox)
    }

    /// Heures de travail en clair, liées à la fiche `inbox`.
    pub(super) async fn hours(
        &self,
        inbox: &CalendarRecordId,
        content: &CalendarBytes,
        key: &str,
    ) -> Result<String, DavFailure> {
        let organization = &self.person.organization;
        let text = self.bodies.open(organization, inbox, content, key).await;
        String::from_utf8(text.map_err(failure)?).map_err(|_| DavFailure::Store)
    }

    /// Écrit les réglages de la boîte d'arrivée, tous ou aucun.
    pub(super) async fn settle(&self, changes: &[PropertyChange]) -> Written<()> {
        let draft = Settings::read(changes, |address| self.own_calendar(address));
        if !draft.refused.is_empty() {
            return Ok(Err(WriteRefusal::Properties(draft.refused)));
        }
        if let Some(Some(text)) = draft.hours.clone() {
            // Une longue règle se développe en quelques millisecondes
            let judge = move || valid_availability(&text, Timestamp::now());
            let judged = tokio::task::spawn_blocking(judge).await;
            if !judged.map_err(|_| DavFailure::Store)? {
                return Ok(Err(refused(AVAILABILITY, DavCondition::ValidCalendarData)));
            }
        }
        let mut round = 0;
        loop {
            round += 1;
            let params = self.sealed_settings(&draft).await?;
            let Err(error) = self.user.inbox_settings_set(params).await else {
                return Ok(Ok(()));
            };
            let error = CalendarError::from(error);
            return match error.refusal() {
                // Fiche créée entre-temps : la clé du texte est liée à son identifiant
                Some("CALENDAR_CHANGED") if round < ROUNDS => continue,
                Some(
                    "CALENDAR_NOT_FOUND"
                    | "CALENDAR_ACCESS_DENIED"
                    | "CALENDAR_COMPONENT_NOT_SUPPORTED",
                ) => Ok(Err(refused(
                    DEFAULT,
                    DavCondition::ValidScheduleDefaultCalendar,
                ))),
                _ => {
                    let inbox = self.calendar_path(INBOX)?;
                    let write = Privilege::WriteProperties;
                    let refusal = self.refusal(error, &inbox, write, WriteRefusal::NotFound);
                    Ok(Err(refusal?))
                }
            };
        }
    }

    async fn sealed_settings(
        &self,
        draft: &Settings,
    ) -> Result<InboxSettingsSetParams, DavFailure> {
        let mut params = InboxSettingsSetParams::default();
        match &draft.calendar {
            Some(Some(calendar)) => params.calendar = Some(calendar.clone()),
            Some(None) => params.clear.push("calendar".to_string()),
            None => {}
        }
        match &draft.hours {
            Some(Some(text)) => {
                let light = InboxSettingsParams { content: false };
                let found = self.user.inbox_settings(light).await.map_err(failure)?;
                let fresh = || format!("i{}", Uuid::now_v7().simple());
                let inbox = found
                    .inbox
                    .unwrap_or_else(|| CalendarRecordId::new("calendar_inbox", fresh()));
                let organization = &self.person.organization;
                let sealed = self.bodies.seal(organization, &inbox, text.as_bytes());
                let sealed = sealed.await.map_err(failure)?;
                params.availability = Some(InboxHoursDraft {
                    inbox: inbox.to_sql(),
                    size: i64::try_from(text.len()).unwrap_or(i64::MAX),
                    content: sealed.content.into(),
                    sealed_key: sealed.sealed_key,
                });
            }
            Some(None) => params.clear.push("availability".to_string()),
            None => {}
        }
        Ok(params)
    }

    /// Segment de l'agenda de la personne à cette adresse. Seul le chemin est lu : elle n'écrit que
    /// dans son dossier, sous quelque nom que le logiciel connaisse ce serveur.
    fn own_calendar(&self, address: &str) -> Option<String> {
        let address = address.trim();
        let authority = address.split_once("://");
        let authority = authority.map_or("", |(_, rest)| rest.split('/').next().unwrap_or(rest));
        let path = ResourcePath::resolve(address, authority).ok()?;
        match self.place(&path) {
            Place::Calendar(calendar) => Some(calendar.to_string()),
            _ => None,
        }
    }

    fn describe_message(
        &self,
        name: &str,
        size: i64,
        created_at: &CalendarDatetime,
    ) -> Result<DavResource, DavFailure> {
        Ok(DavResource {
            path: self.object_path(INBOX, name)?,
            kind: DavKind::Object(Object {
                content_type: format!("{CONTENT_TYPE}; charset=utf-8"),
                length: u64::try_from(size).unwrap_or(0),
                schedule_tag: None,
            }),
            rights: Rights::Read,
            owner: Some(self.person.principal.clone()),
            // Un message ne change jamais
            etag: ETag::strong(name.to_string()),
            modified: timestamp(created_at),
            created: timestamp(created_at),
            properties: Vec::new(),
        })
    }

    /// Messages de la boîte d'arrivée après `after`.
    pub(super) async fn arrivals(
        &self,
        after: Option<&str>,
        max_bytes: usize,
    ) -> Result<MemberPage, DavFailure> {
        let params = InboxListParams {
            after: after.map(str::to_string),
            limit: i64::try_from(page(max_bytes)).ok(),
            person: None,
        };
        let found = self.user.inbox_list(params).await.map_err(failure)?;
        let describe =
            |one: &InboxEntry| self.describe_message(&one.name, one.size, &one.created_at);
        let members: Result<_, _> = found.items.iter().map(describe).collect();
        Ok(MemberPage {
            members: members?,
            more: found.more,
        })
    }

    /// Messages nommés, avec leur texte s'ils tiennent tous dans `max_bytes`.
    async fn arrived(
        &self,
        names: Vec<String>,
        max_bytes: usize,
    ) -> Result<Vec<InboxMessage>, DavFailure> {
        let params = InboxGetParams {
            names,
            max_bytes: i64::try_from(max_bytes.min(MAX_READ)).unwrap_or(0),
            person: None,
        };
        self.user.inbox_get(params).await.map_err(failure)
    }

    /// Les premiers messages de `paths`.
    pub(super) async fn messages(
        &self,
        paths: &[ResourcePath],
        max_bytes: usize,
    ) -> Result<Vec<Option<DavResource>>, DavFailure> {
        let names = paths.iter().map_while(|path| match self.place(path) {
            Place::Message(name) => Some(name.to_string()),
            _ => None,
        });
        let names: Vec<_> = names.take(page(max_bytes)).collect();
        let found = self.arrived(names.clone(), 0).await?;
        let describe = |name: &String| {
            let one = found.iter().find(|one| one.name == *name);
            one.map(|one| self.describe_message(&one.name, one.size, &one.created_at))
                .transpose()
        };
        names.iter().map(describe).collect()
    }

    pub(super) async fn message(
        &self,
        name: &str,
        max_bytes: usize,
    ) -> Result<ContentRead, DavFailure> {
        let Some(one) = self.arrived(vec![name.to_string()], max_bytes).await?.pop() else {
            return Ok(ContentRead::Absent);
        };
        let length = usize::try_from(one.size).map_err(|_| DavFailure::Store)?;
        if length > max_bytes {
            return Ok(ContentRead::TooLong(length));
        }
        let (Some(content), Some(key)) = (&one.content, &one.sealed_key) else {
            tracing::error!("message d'invitation sans texte");
            return Err(DavFailure::Store);
        };
        let organization = &self.person.organization;
        let bytes = self.bodies.open(organization, &one.message, content, key);
        let bytes = bytes.await.map_err(failure)?;
        let resource = self.describe_message(&one.name, one.size, &one.created_at)?;
        Ok(ContentRead::Found(Box::new(Content { resource, bytes })))
    }

    /// Efface un message ; l'agenda ne change pas.
    pub(super) async fn dismiss(&self, path: &ResourcePath, name: &str) -> Written<()> {
        let name = name.to_string();
        Ok(
            match self.user.inbox_delete(InboxDeleteParams { name }).await {
                Ok(_) => Ok(()),
                Err(error) => {
                    let missing = WriteRefusal::NotFound;
                    Err(self.refusal(error, path, Privilege::Unbind, missing)?)
                }
            },
        )
    }

    /// Ce qu'un logiciel lit de la personne pour inviter en son nom.
    pub(super) async fn describe_person(
        &self,
        query: &PropertyQuery,
    ) -> Result<Vec<DavProperty>, DavFailure> {
        let mut found = Vec::new();
        for (name, segment) in [
            ("schedule-inbox-URL", INBOX),
            ("schedule-outbox-URL", OUTBOX),
        ] {
            let name = caldav(name);
            if query.wants(&name, false) {
                let address = self.calendar_path(segment)?.to_string();
                found.push(DavProperty {
                    name,
                    value: PropertyValue::Addresses(vec![address]),
                });
            }
        }
        let kind = caldav("calendar-user-type");
        if query.wants(&kind, false) {
            found.push(DavProperty {
                name: kind,
                value: PropertyValue::Text("INDIVIDUAL".to_string()),
            });
        }
        let set = caldav("calendar-user-address-set");
        if query.wants(&set, false) {
            let params = ScheduleContextParams {
                person: self.reader(),
                calendar: None,
            };
            let context = self.host.schedule_context(params).await.map_err(failure)?;
            let mails = context.addresses.iter().map(|one| format!("mailto:{one}"));
            // L'adresse de la personne vaut aussi, pour un logiciel qui n'en a pas d'autre
            let all = mails.chain([self.person.principal.to_string()]).collect();
            found.push(DavProperty {
                name: set,
                value: PropertyValue::Addresses(all),
            });
        }
        Ok(found)
    }
}

/// Réglages demandés. Premier niveau absent : inchangé ; second : retiré.
#[derive(Default)]
struct Settings {
    calendar: Option<Option<String>>,
    hours: Option<Option<String>>,
    refused: Vec<PropertyRefusal>,
}

impl Settings {
    fn read(changes: &[PropertyChange], place: impl Fn(&str) -> Option<String>) -> Self {
        let mut all = Self::default();
        for change in changes {
            let (name, value) = match change {
                PropertyChange::Set(value) => (&value.start.name, Some(value)),
                PropertyChange::Remove(name) => (name, None),
            };
            if *name == caldav(AVAILABILITY) {
                all.hours = Some(value.map(|value| value.text().into_owned()));
            } else if *name == caldav(DEFAULT) {
                let address = value.and_then(address).filter(|one| !one.trim().is_empty());
                let calendar = address.as_deref().map(&place);
                if calendar == Some(None) {
                    let condition = Some(DavCondition::ValidScheduleDefaultCalendar);
                    all.refused.push(refusal(name.clone(), condition));
                }
                all.calendar = Some(calendar.flatten());
            } else {
                // Rien d'autre ne se range ici
                all.refused.push(refusal(name.clone(), None));
            }
        }
        all
    }
}

/// Adresse que porte une propriété ; vide si elle n'en a pas.
fn address(value: &XmlValue) -> Option<String> {
    let href = XmlName::new(XmlNamespace::Dav, "href");
    value.children.iter().find_map(|child| match child {
        XmlNode::Element(one) if one.start.name == href => Some(one.text().into_owned()),
        _ => None,
    })
}

fn refusal(name: XmlName, condition: Option<DavCondition>) -> PropertyRefusal {
    PropertyRefusal {
        name,
        status: DavStatus::Forbidden,
        condition,
    }
}

fn refused(name: &'static str, condition: DavCondition) -> WriteRefusal {
    WriteRefusal::Properties(vec![refusal(caldav(name), Some(condition))])
}
