// SPDX-License-Identifier: AGPL-3.0-only

//! Boîtes des invitations (RFC 6638 §2). Un message y est déjà appliqué à l'agenda : le logiciel le
//! signale, puis l'efface.

use super::{failure, page, CalendarDav, Written, CONTENT_TYPE, INBOX, OUTBOX};
use crate::{models::*, object::timestamp};
use lyxal_dav::{
    webdav::{
        Collection, Content, ContentRead, DavFailure, DavKind, DavProperty, DavResource, ETag,
        MemberPage, Object, Privilege, PropertyQuery, PropertyValue, ResourcePath, Rights,
        WriteRefusal,
    },
    xml::{XmlName, XmlNamespace},
};

/// Octets demandés à la base au plus par lecture.
const MAX_READ: usize = 128 << 20;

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
            super::Place::Message(name) => Some(name.to_string()),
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
