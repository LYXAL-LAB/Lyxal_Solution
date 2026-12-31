// SPDX-License-Identifier: AGPL-3.0-only

//! Agendas d'une personne pour le moteur DAV.
//!
//! Adresses : `<dossier personnel>/<agenda>/<objet>`. `ETag` et jetons : [`StoreToken`].
//!
//! Chaque opération passe d'abord par la session de la personne : la base y juge son droit. Seules
//! les lectures d'objets qui suivent prennent celle de l'hôte, en son nom. Dans un agenda partagé où
//! elle n'écrit pas, les événements privés sont masqués avant tout usage, recherche comprise.

mod inbox;
mod outbox;
mod properties;

use crate::{
    models::*,
    object::{datetime, timestamp, CalendarText},
    privacy,
    schedule::{addresses, new_object, Invitations, Planned, ScheduleSignal},
    CalendarError, CalendarStore,
};
use async_trait::async_trait;
use jiff::Timestamp;
use lyxal_dav::{
    ical::Calendar as Parsed,
    itip::Method,
    tz::Zone,
    webdav::{
        BusyPage, BusyPerson, CalendarScope, Collection, Content, ContentRead, DavCondition,
        DavFailure, DavKind, DavProperty, DavResource, DavStatus, DavStore, ETag, ExpectedState,
        MemberPage, NewCollection, Object, PrincipalSearch, Privilege, PropertyChange,
        PropertyQuery, PropertyRefusal, Proposed, Relocation, RelocationMode, ResourcePath, Rights,
        StoreToken, Stored, SyncChange, SyncPage, WriteRefusal,
    },
    xml::{XmlName, XmlNamespace},
    Address,
};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::{LyxalCallError, LyxalSurrealError, ToSql};
use properties::Draft;

/// Objets lus au plus par appel.
const PAGE: usize = 1_000;
/// Poids d'un objet au plus : une fiche et trois adresses courtes.
const OBJECT_WEIGHT: usize = 2_048;
/// Écritures refaites au plus quand une autre passe entre la comparaison et l'écriture.
const ROUNDS: usize = 3;
/// Octets d'un nom au plus, comme dans la base : rien n'existe sous un nom plus long.
const MAX_NAME: usize = 255;
const CONTENT_TYPE: &str = "text/calendar";
/// Segments des boîtes, qu'aucun agenda ne porte.
const INBOX: &str = "inbox";
const OUTBOX: &str = "outbox";

/// Personne connectée et ses adresses.
#[derive(Clone)]
pub struct CalendarPerson {
    /// Personne.
    pub identity: CalendarRecordId,
    /// Organisation active.
    pub organization: CalendarRecordId,
    /// Dossier de ses agendas.
    pub home: ResourcePath,
    /// Son adresse de personne.
    pub principal: ResourcePath,
}

/// Magasin DAV des agendas d'une personne.
pub struct CalendarDav {
    user: CalendarStore,
    host: CalendarStore,
    bodies: SealedTexts,
    person: CalendarPerson,
    signal: ScheduleSignal,
}

/// Ce que désigne une adresse.
#[derive(Clone, Copy)]
enum Place<'p> {
    Home,
    Calendar(&'p str),
    Object(&'p str, &'p str),
    /// Boîte d'arrivée des invitations, et l'un de ses messages.
    Inbox,
    Message(&'p str),
    /// Boîte de départ : toujours vide, elle ne sert qu'à poser une question.
    Outbox,
    Nothing,
}

/// État d'un agenda tel que le voit la personne : époque et niveau.
type Seen<'s> = (&'s str, AccessLevel);

/// Lettre ajoutée à l'époque chez un lecteur seul. Il reçoit d'autres textes sous les mêmes numéros :
/// si son niveau change, `ETag` et jetons ne valent plus et son logiciel relit tout.
const READER: char = 'r';
const EPOCH: usize = 12;

fn seen_epoch((epoch, level): Seen<'_>) -> String {
    let mut epoch = epoch.to_string();
    if !level.writes() {
        epoch.push(READER);
    }
    epoch
}

/// Époque de la base sous celle qu'a reçue un lecteur.
fn base_epoch(epoch: String) -> String {
    match epoch.strip_suffix(READER) {
        Some(base) if base.len() == EPOCH => base.to_string(),
        _ => epoch,
    }
}

fn rights(level: AccessLevel) -> Rights {
    if level.writes() {
        Rights::Write
    } else {
        Rights::Read
    }
}

type Written<T> = Result<Result<T, WriteRefusal>, DavFailure>;

/// Panne : le journal a le code, le client une erreur sans détail.
fn failure(error: impl Into<CalendarError>) -> DavFailure {
    let error = error.into();
    tracing::error!(code = %error.code(), error = %error, "agenda indisponible");
    DavFailure::Store
}

/// `None` si l'agenda n'existe pas, ou n'est plus à cette personne.
fn found<T>(result: Result<T, LyxalSurrealError>) -> Result<Option<T>, DavFailure> {
    match result.map_err(CalendarError::from) {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.refusal() == Some("CALENDAR_NOT_FOUND") => Ok(None),
        Err(error) => Err(failure(error)),
    }
}

impl CalendarDav {
    /// `user` : session de la personne ; `host` : session système ; `signal` : réveil du worker des
    /// invitations.
    pub fn new(
        user: CalendarStore,
        host: CalendarStore,
        bodies: SealedTexts,
        person: CalendarPerson,
        signal: ScheduleSignal,
    ) -> Self {
        Self {
            user,
            host,
            bodies,
            person,
            signal,
        }
    }

    fn place<'p>(&self, path: &'p ResourcePath) -> Place<'p> {
        if !path.is_within(&self.person.home) {
            return Place::Nothing;
        }
        if path.segments().any(|name| name.len() > MAX_NAME) {
            return Place::Nothing;
        }
        let mut rest = path.segments().skip(self.person.home.segments().len());
        match (rest.next(), rest.next(), rest.next()) {
            (None, ..) => Place::Home,
            (Some(INBOX), None, _) => Place::Inbox,
            (Some(INBOX), Some(name), None) => Place::Message(name),
            (Some(OUTBOX), None, _) => Place::Outbox,
            (Some(OUTBOX), ..) => Place::Nothing,
            (Some(calendar), None, _) => Place::Calendar(calendar),
            (Some(calendar), Some(name), None) => Place::Object(calendar, name),
            _ => Place::Nothing,
        }
    }

    fn calendar_path(&self, calendar: &str) -> Result<ResourcePath, DavFailure> {
        let path = self.person.home.member(calendar, true);
        path.ok_or(DavFailure::Unwritable)
    }

    fn object_path(&self, calendar: &str, name: &str) -> Result<ResourcePath, DavFailure> {
        let path = self.calendar_path(calendar)?.member(name, false);
        path.ok_or(DavFailure::Unwritable)
    }

    fn reader(&self) -> PersonRef {
        PersonRef {
            identity: self.person.identity.to_sql(),
            tenant: self.person.organization.to_sql(),
        }
    }

    fn describe_home(&self) -> DavResource {
        DavResource {
            path: self.person.home.clone(),
            kind: DavKind::Collection(Collection::default()),
            rights: Rights::Write,
            owner: Some(self.person.principal.clone()),
            etag: None,
            modified: None,
            created: None,
            properties: Vec::new(),
        }
    }

    /// Adresse du propriétaire ; celle d'un autre n'est pas connue ici.
    fn owner(&self, level: AccessLevel) -> Option<ResourcePath> {
        (level == AccessLevel::Owner).then(|| self.person.principal.clone())
    }

    fn describe(
        &self,
        calendar: &Calendar,
        query: &PropertyQuery,
    ) -> Result<DavResource, DavFailure> {
        Ok(DavResource {
            path: self.calendar_path(&calendar.calendar)?,
            kind: DavKind::Collection(Collection {
                types: vec![XmlName::new(XmlNamespace::CalDav, "calendar")],
                reports: ["calendar-query", "calendar-multiget", "free-busy-query"]
                    .map(|name| XmlName::new(XmlNamespace::CalDav, name))
                    .to_vec(),
                sync_token: Some(
                    StoreToken::new(&seen_epoch((&calendar.epoch, calendar.level)), calendar.seq)
                        .to_string(),
                ),
                zone: calendar.timezone.as_deref().and_then(Zone::iana),
                leaf: true,
            }),
            rights: rights(calendar.level),
            owner: self.owner(calendar.level),
            etag: None,
            modified: timestamp(&calendar.modified_at),
            created: timestamp(&calendar.created_at),
            properties: properties::of(calendar, query),
        })
    }

    fn describe_object(
        &self,
        calendar: &str,
        seen: Seen<'_>,
        object: &CalendarObject,
    ) -> Result<DavResource, DavFailure> {
        let component = object.component.to_ascii_lowercase();
        Ok(DavResource {
            path: self.object_path(calendar, &object.name)?,
            kind: DavKind::Object(Object {
                content_type: format!("{CONTENT_TYPE}; charset=utf-8; component={component}"),
                length: u64::try_from(object.size).unwrap_or(0),
                schedule_tag: object
                    .schedule_seq
                    .and_then(|seq| ETag::strong(format!("{}-{seq}", seen_epoch(seen)))),
            }),
            rights: rights(seen.1),
            owner: self.owner(seen.1),
            etag: ETag::strong(format!("{}-{}", seen_epoch(seen), object.seq)),
            modified: timestamp(&object.modified_at),
            created: timestamp(&object.created_at),
            properties: Vec::new(),
        })
    }

    /// Agenda de la personne : la base a jugé son droit.
    async fn calendar(&self, calendar: &str) -> Result<Option<Calendar>, DavFailure> {
        let calendar = calendar.to_string();
        found(
            self.user
                .collection_get(CalendarGetParams { calendar })
                .await,
        )
    }

    async fn objects(
        &self,
        calendar: &str,
        names: Vec<String>,
        content: bool,
        max_bytes: Option<usize>,
    ) -> Result<Option<FoundObjects>, DavFailure> {
        if self.calendar(calendar).await?.is_none() {
            return Ok(None);
        }
        let params = ObjectGetParams {
            calendar: calendar.to_string(),
            names,
            content: Some(content),
            max_bytes: max_bytes.and_then(|max| i64::try_from(max).ok()),
            person: Some(self.reader()),
        };
        found(self.host.object_get_many(params).await)
    }

    async fn object(
        &self,
        calendar: &str,
        name: &str,
    ) -> Result<Option<((String, AccessLevel), FoundObject)>, DavFailure> {
        let found = self.objects(calendar, vec![name.to_string()], false, None);
        let Some(mut found) = found.await? else {
            return Ok(None);
        };
        let one = found.items.pop().filter(|one| one.object.is_some());
        Ok(one.map(|one| ((found.epoch, found.level), one)))
    }

    /// Fiche et texte en clair d'un objet, lus ensemble.
    async fn text(
        &self,
        calendar: &str,
        name: &str,
    ) -> Result<Option<((String, AccessLevel), CalendarObject, Vec<u8>)>, DavFailure> {
        let found = self.objects(calendar, vec![name.to_string()], true, None);
        let Some(mut found) = found.await? else {
            return Ok(None);
        };
        let Some(one) = found.items.pop().filter(|one| one.object.is_some()) else {
            return Ok(None);
        };
        let (object, text) = self.open(one, found.level, &found.addresses).await?;
        Ok(Some(((found.epoch, found.level), object, text)))
    }

    /// Texte en clair d'un objet lu avec lui, tel que ce niveau le voit. `owner` : adresses du
    /// propriétaire, pour un lecteur.
    async fn open(
        &self,
        one: FoundObject,
        level: AccessLevel,
        owner: &[String],
    ) -> Result<(CalendarObject, Vec<u8>), DavFailure> {
        let (Some(object), Some(content), Some(key)) = (one.object, one.content, one.sealed_key)
        else {
            tracing::error!("objet d'agenda sans texte");
            return Err(DavFailure::Store);
        };
        let organization = &self.person.organization;
        let text = self
            .bodies
            .open(organization, &object.object, &content, &key);
        let text = text.await.map_err(failure)?;
        if level.writes() {
            return Ok((object, text));
        }
        match privacy::for_reader(text, addresses(owner)).await {
            Some(Ok(text)) => Ok((object, text)),
            _ => {
                tracing::error!("objet d'agenda impossible à masquer");
                Err(DavFailure::Store)
            }
        }
    }

    /// Objets d'un agenda après `after`, choisis par `wanted`.
    async fn list(
        &self,
        calendar: &str,
        after: Option<&str>,
        wanted: ObjectListParams,
        max_bytes: usize,
    ) -> Result<MemberPage, DavFailure> {
        if self.calendar(calendar).await?.is_none() {
            return Ok(MemberPage::default());
        }
        let params = ObjectListParams {
            calendar: calendar.to_string(),
            after: after.map(str::to_string),
            limit: i64::try_from(page(max_bytes)).ok(),
            person: Some(self.reader()),
            ..wanted
        };
        let Some(found) = found(self.host.object_list(params).await)? else {
            return Ok(MemberPage::default());
        };
        let describe =
            |one: &CalendarObject| self.describe_object(calendar, (&found.epoch, found.level), one);
        let members: Result<_, _> = found.items.iter().map(describe).collect();
        Ok(MemberPage {
            members: members?,
            more: found.more,
        })
    }

    /// États attendus sous le dossier de la personne ; `None` s'il est déjà sûr que l'un d'eux ne
    /// vaut plus. Rien d'autre ne change pendant l'écriture : ni le dossier, ni ce qui est ailleurs.
    fn expected(&self, expected: &[ExpectedState]) -> Option<Vec<ExpectedEntry>> {
        let mut entries = Vec::new();
        for ExpectedState { path, state } in expected {
            let (calendar, name) = match self.place(path) {
                Place::Calendar(calendar) => (calendar, None),
                Place::Object(calendar, name) => (calendar, Some(name.to_string())),
                Place::Home | Place::Inbox | Place::Message(_) | Place::Outbox | Place::Nothing => {
                    continue
                }
            };
            let mut entry = ExpectedEntry {
                calendar: calendar.to_string(),
                name,
                ..ExpectedEntry::default()
            };
            match state {
                None => entry.absent = Some(true),
                Some(state) => {
                    let etag = state.etag.as_ref().map(ToString::to_string);
                    let tag = etag.as_deref().map(|etag| etag.trim_matches('"'));
                    if let Some(tag) = tag.or(state.sync_token.as_deref()) {
                        let token = StoreToken::parse(tag)?;
                        entry.epoch = Some(base_epoch(token.epoch));
                        entry.seq = Some(token.seq);
                    }
                    if let Some(tag) = &state.schedule_tag {
                        let token = StoreToken::parse(tag.to_string().trim_matches('"'))?;
                        entry.epoch = Some(base_epoch(token.epoch));
                        entry.schedule_seq = Some(token.seq);
                    }
                    entry.modified_at = match state.modified {
                        Some(at) => Some(datetime(at)?),
                        None => None,
                    };
                }
            }
            entries.push(entry);
        }
        Some(entries)
    }

    /// Refus de la base à `path`, ou panne. `missing` : ce que veut dire un agenda introuvable.
    fn refusal(
        &self,
        error: impl Into<CalendarError>,
        path: &ResourcePath,
        privilege: Privilege,
        missing: WriteRefusal,
    ) -> Result<WriteRefusal, DavFailure> {
        let error = error.into();
        Ok(match error.refusal() {
            Some("CALENDAR_CHANGED") => WriteRefusal::Changed,
            Some("CALENDAR_NOT_FOUND") => missing,
            Some("CALENDAR_OBJECT_NOT_FOUND" | "CALENDAR_MESSAGE_NOT_FOUND") => {
                WriteRefusal::NotFound
            }
            Some("CALENDAR_NAME_EXISTS" | "CALENDAR_KEY_EXISTS") => WriteRefusal::Exists,
            Some("CALENDAR_UID_CONFLICT") => {
                let holder = details(&error).and_then(|details| details.get("name")?.as_str());
                let Place::Object(calendar, name) = self.place(path) else {
                    return Err(failure(error));
                };
                let holder = self.object_path(calendar, holder.unwrap_or(name))?;
                WriteRefusal::Condition(DavCondition::NoUidConflict(holder))
            }
            Some("CALENDAR_SCHEDULE_CONFLICT") => {
                let details = details(&error);
                let text = |name| details.and_then(|all| all.get(name)?.as_str());
                let holder = match (text("calendar"), text("name")) {
                    (Some(calendar), Some(name)) => self.object_path(calendar, name)?,
                    _ => path.clone(),
                };
                WriteRefusal::Condition(DavCondition::UniqueScheduling(holder))
            }
            Some("CALENDAR_COMPONENT_NOT_SUPPORTED") => {
                WriteRefusal::Condition(DavCondition::SupportedCalendarComponent)
            }
            Some("CALENDAR_OBJECT_TOO_LARGE") => {
                WriteRefusal::Condition(DavCondition::MaxResourceSize)
            }
            Some(
                "CALENDAR_QUOTA_EXCEEDED"
                | "CALENDAR_OBJECT_LIMIT"
                | "CALENDAR_COLLECTION_LIMIT"
                | "CALENDAR_MESSAGE_LIMIT",
            ) => WriteRefusal::Full,
            Some(
                "CALENDAR_PERMISSION_DENIED"
                | "CALENDAR_ACCESS_DENIED"
                | "CALENDAR_WRITE_FORBIDDEN",
            ) => WriteRefusal::Denied(vec![(path.clone(), privilege)]),
            _ => return Err(failure(error)),
        })
    }

    /// Fiche et texte que l'écriture remplace ; `None` si la personne n'écrit pas dans cet agenda :
    /// la base dira pourquoi.
    async fn replaced(
        &self,
        calendar: &str,
        name: &str,
    ) -> Result<Option<Option<(CalendarObject, Vec<u8>)>>, DavFailure> {
        let found = self.objects(calendar, vec![name.to_string()], true, None);
        let Some(mut found) = found.await?.filter(|found| found.level.writes()) else {
            return Ok(None);
        };
        Ok(Some(match found.items.pop() {
            Some(one) if one.object.is_some() => {
                Some(self.open(one, found.level, &found.addresses).await?)
            }
            _ => None,
        }))
    }

    fn invitations(&self) -> Invitations {
        Invitations {
            host: self.host.clone(),
            texts: self.bodies.clone(),
            organization: self.person.organization.clone(),
            person: self.reader(),
        }
    }

    /// Invitations que demande le passage de `old` à `new`, pour le propriétaire de l'agenda.
    async fn plan(
        &self,
        calendar: &str,
        object: &CalendarRecordId,
        old: Option<Vec<u8>>,
        new: Option<Parsed>,
        keep: bool,
    ) -> Result<Result<Planned, DavCondition>, DavFailure> {
        let planned = self
            .invitations()
            .plan(calendar, object, old, new, keep)
            .await;
        // Agenda disparu entre-temps : l'écriture le dira
        match planned {
            Err(error) if error.refusal() == Some("CALENDAR_NOT_FOUND") => {
                Ok(Ok(Planned::default()))
            }
            other => other.map_err(failure),
        }
    }

    async fn store(
        &self,
        path: &ResourcePath,
        (calendar, name): (&str, &str),
        text: CalendarText,
        expected: Vec<ExpectedEntry>,
    ) -> Written<Stored> {
        let uid = text.uid.trim().chars().count();
        if !(1..=1024).contains(&uid) {
            return Ok(Err(WriteRefusal::Condition(
                DavCondition::ValidCalendarObject,
            )));
        }
        let own = pinned(&expected, calendar, name);
        let keep = expected
            .iter()
            .any(|one| names(one, calendar, name) && one.schedule_seq.is_some());
        let mut round = 0;
        loop {
            round += 1;
            // La clé du texte est liée à l'objet : celui qui est là, ou un nouveau. Un autre arrivé
            // entre-temps est refusé par la base (`CALENDAR_CHANGED`).
            let there = self.replaced(calendar, name).await?;
            let writes = there.is_some();
            let (previous, old) = there.flatten().unzip();
            let object = previous
                .as_ref()
                .map_or_else(new_object, |previous| previous.object.clone());
            let planned = match writes {
                true => {
                    let new = Some(text.calendar.clone());
                    self.plan(calendar, &object, old, new, keep).await?
                }
                false => Ok(Planned::default()),
            };
            let planned = match planned {
                Ok(planned) => planned,
                Err(condition) => return Ok(Err(WriteRefusal::Condition(condition))),
            };
            let edited = match planned.text {
                None => None,
                Some(edited) => {
                    let read = CalendarText::read(edited.into_bytes()).await;
                    match read.ok_or(DavFailure::Store)? {
                        Ok(edited) => Some(edited),
                        Err(condition) => return Ok(Err(WriteRefusal::Condition(condition))),
                    }
                }
            };
            let kept = edited.as_ref().unwrap_or(&text);
            let organization = &self.person.organization;
            let sealed = self.bodies.seal(organization, &object, &kept.text).await;
            let sealed = sealed.map_err(failure)?;
            let mut expected = expected.clone();
            let (sends, judged) = (!planned.messages.is_empty(), planned.judged);
            if judged {
                expected.push(compared(calendar, name, previous.as_ref()));
            }
            let params = ObjectPutParams {
                calendar: calendar.to_string(),
                name: name.to_string(),
                object: object.to_sql(),
                uid: kept.uid.clone(),
                component: kept.component.to_string(),
                size: i64::try_from(kept.text.len()).unwrap_or(i64::MAX),
                starts_at: kept.starts_at,
                ends_at: kept.ends_at,
                recurring: kept.recurring,
                alarm: kept.alarm,
                facts: kept.facts.clone(),
                content: sealed.content.into(),
                sealed_key: sealed.sealed_key,
                expected,
                scheduling: planned.scheduling,
                messages: planned.messages,
                settles: planned.settles,
                person: sends.then(|| self.reader()),
            };
            let session = if sends { &self.host } else { &self.user };
            let error = match session.object_put(params).await {
                Ok(written) => {
                    if sends {
                        self.signal.ring();
                    }
                    let unchanged = text.unchanged && edited.is_none();
                    return Ok(Ok(stored(written, unchanged)));
                }
                Err(error) => CalendarError::from(error),
            };
            // Comparé à un texte changé depuis, sans que le client l'interdise : à refaire
            if judged && !own && round < ROUNDS && error.refusal() == Some("CALENDAR_CHANGED") {
                continue;
            }
            let content = Privilege::WriteContent;
            return Ok(Err(self.refusal(
                error,
                path,
                content,
                WriteRefusal::NoParent,
            )?));
        }
    }

    async fn delete_object(
        &self,
        path: &ResourcePath,
        (calendar, name): (&str, &str),
        expected: Vec<ExpectedEntry>,
        reply: bool,
    ) -> Written<()> {
        let own = pinned(&expected, calendar, name);
        let mut round = 0;
        loop {
            round += 1;
            let there = self.replaced(calendar, name).await?;
            let (previous, old) = there.flatten().unzip();
            let planned = match &previous {
                Some(there) => self.plan(calendar, &there.object, old, None, false).await?,
                None => Ok(Planned::default()),
            };
            let mut planned = match planned {
                Ok(planned) => planned,
                // Une suppression n'est jamais refusée pour ce qu'elle devait annoncer
                Err(_) => {
                    tracing::warn!("réunion illisible supprimée sans message");
                    Planned::default()
                }
            };
            if !reply {
                let answer = Method::Reply.as_str();
                planned.messages.retain(|one| one.method != answer);
            }
            let mut expected = expected.clone();
            let (sends, judged) = (!planned.messages.is_empty(), planned.judged);
            if judged {
                expected.push(compared(calendar, name, previous.as_ref()));
            }
            let params = ObjectDeleteParams {
                calendar: calendar.to_string(),
                name: name.to_string(),
                expected,
                messages: planned.messages,
                person: sends.then(|| self.reader()),
            };
            let session = if sends { &self.host } else { &self.user };
            let error = match session.object_delete(params).await {
                Ok(_) => {
                    if sends {
                        self.signal.ring();
                    }
                    return Ok(Ok(()));
                }
                Err(error) => CalendarError::from(error),
            };
            if judged && !own && round < ROUNDS && error.refusal() == Some("CALENDAR_CHANGED") {
                continue;
            }
            return Ok(Err(self.refusal(
                error,
                path,
                Privilege::Unbind,
                WriteRefusal::NotFound,
            )?));
        }
    }

    /// Avant la suppression de son agenda, supprime une à une les réunions à venir ou en cours :
    /// les invités, ou l'organisateur, sont prévenus (RFC 6638 §3.2.3.2). Rend ce que l'agenda
    /// doit encore vérifier : le premier retrait a jugé la version attendue, puis l'a changée.
    async fn cancel_meetings(
        &self,
        path: &ResourcePath,
        calendar: &str,
        mut expected: Vec<ExpectedEntry>,
        reply: bool,
    ) -> Written<Vec<ExpectedEntry>> {
        let mut after = None;
        loop {
            let params = ObjectListParams {
                calendar: calendar.to_string(),
                after: after.take(),
                from: datetime(Timestamp::now()),
                person: Some(self.reader()),
                ..ObjectListParams::default()
            };
            let Some(page) = found(self.host.object_list(params).await)? else {
                return Ok(Ok(expected));
            };
            // Un agenda partagé est seulement masqué
            if page.level != AccessLevel::Owner {
                return Ok(Ok(expected));
            }
            after = page.items.last().map(|one| one.name.clone());
            for one in page.items.iter().filter(|one| one.schedule_seq.is_some()) {
                let expected = std::mem::take(&mut expected);
                let place = (calendar, one.name.as_str());
                match self.delete_object(path, place, expected, reply).await? {
                    // Supprimée entre-temps
                    Ok(()) | Err(WriteRefusal::NotFound) => {}
                    Err(refusal) => return Ok(Err(refusal)),
                }
            }
            if !page.more {
                return Ok(Ok(expected));
            }
        }
    }

    /// Refus d'une écriture de propriétés : celles que la base a jugées impossibles, ou le reste.
    fn property_refusal(
        &self,
        error: LyxalSurrealError,
        asked: properties::Asked,
        path: &ResourcePath,
        privilege: Privilege,
        missing: WriteRefusal,
    ) -> Result<WriteRefusal, DavFailure> {
        let error = CalendarError::from(error);
        // Le fuseau d'un agenda partagé reste à son propriétaire
        if error.refusal() == Some("CALENDAR_ACCESS_DENIED") {
            let mut refused = asked.refusals(std::iter::once("timezone"));
            for one in &mut refused {
                one.status = DavStatus::Forbidden;
            }
            return Ok(WriteRefusal::Properties(refused));
        }
        if error.refusal() == Some("CALENDAR_INVALID_PARAMETERS") {
            let fields = details(&error).and_then(|details| details.get("fields")?.as_object());
            let fields = fields.into_iter().flat_map(|fields| fields.keys());
            let refused = asked.refusals(fields.map(String::as_str));
            if !refused.is_empty() {
                return Ok(WriteRefusal::Properties(refused));
            }
        }
        self.refusal(error, path, privilege, missing)
    }
}

/// État rendu après une écriture. `ETag` tu si le texte rangé n'est pas celui reçu (RFC 4791
/// §5.3.4) : le logiciel relit alors l'objet.
fn stored(written: ObjectWritten, unchanged: bool) -> Stored {
    let etag = ETag::strong(format!("{}-{}", written.epoch, written.seq));
    Stored {
        created: written.created,
        etag: etag.filter(|_| unchanged),
        schedule_tag: written
            .schedule_seq
            .and_then(|seq| ETag::strong(format!("{}-{seq}", written.epoch))),
    }
}

fn names(entry: &ExpectedEntry, calendar: &str, name: &str) -> bool {
    entry.calendar == calendar && entry.name.as_deref() == Some(name)
}

/// Le logiciel n'écrit que sur la version qu'il a lue. Un `Schedule-Tag` seul n'y suffit pas : une
/// réponse arrivée depuis fait recommencer la comparaison.
fn pinned(expected: &[ExpectedEntry], calendar: &str, name: &str) -> bool {
    let mut named = expected.iter().filter(|one| names(one, calendar, name));
    named.any(|one| one.seq.is_some() || one.absent == Some(true) || one.modified_at.is_some())
}

/// L'objet tel qu'il a été comparé : les messages ne valent que pour lui.
fn compared(calendar: &str, name: &str, previous: Option<&CalendarObject>) -> ExpectedEntry {
    ExpectedEntry {
        calendar: calendar.to_string(),
        name: Some(name.to_string()),
        absent: previous.is_none().then_some(true),
        seq: previous.map(|previous| previous.seq),
        ..ExpectedEntry::default()
    }
}

fn details(error: &CalendarError) -> Option<&serde_json::Value> {
    match error {
        CalendarError::Surreal(error) => match error.as_ref() {
            LyxalSurrealError::Call(LyxalCallError::Business(refusal)) => Some(&refusal.details),
            _ => None,
        },
        _ => None,
    }
}

fn denied<T>(path: &ResourcePath, privilege: Privilege) -> Written<T> {
    Ok(Err(WriteRefusal::Denied(vec![(path.clone(), privilege)])))
}

/// Le type annoncé est celui d'un agenda, ou rien n'est annoncé.
fn is_calendar(content_type: Option<&str>) -> bool {
    content_type.is_none_or(|kind| {
        let kind = kind.split(';').next().unwrap_or_default();
        kind.trim().eq_ignore_ascii_case(CONTENT_TYPE)
    })
}

/// Objets d'une page de `max_bytes`.
fn page(max_bytes: usize) -> usize {
    (max_bytes / OBJECT_WEIGHT).clamp(1, PAGE)
}

#[async_trait]
impl DavStore for CalendarDav {
    async fn read(
        &self,
        paths: &[ResourcePath],
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<Vec<Option<DavResource>>, DavFailure> {
        // Les premières adresses d'un même agenda ; le moteur demande la suite
        let Some(first) = paths.first() else {
            return Ok(Vec::new());
        };
        let calendar = match self.place(first) {
            Place::Nothing => return Ok(vec![None]),
            Place::Home => return Ok(vec![Some(self.describe_home())]),
            Place::Calendar(calendar) => {
                let calendar = self.calendar(calendar).await?;
                let one = calendar.map(|calendar| self.describe(&calendar, query));
                return Ok(vec![one.transpose()?]);
            }
            Place::Inbox => return Ok(vec![Some(self.describe_inbox(query).await?)]),
            Place::Outbox => return Ok(vec![Some(self.describe_box(OUTBOX)?)]),
            Place::Message(_) => return self.messages(paths, max_bytes).await,
            Place::Object(calendar, _) => calendar,
        };
        let names = paths.iter().map_while(|path| match self.place(path) {
            Place::Object(other, name) if other == calendar => Some(name.to_string()),
            _ => None,
        });
        let names: Vec<_> = names.take(page(max_bytes)).collect();
        let count = names.len();
        let Some(found) = self.objects(calendar, names, false, None).await? else {
            return Ok(vec![None; count]);
        };
        let describe = |one: &FoundObject| {
            let object = one.object.as_ref();
            let object =
                object.map(|one| self.describe_object(calendar, (&found.epoch, found.level), one));
            object.transpose()
        };
        found.items.iter().map(describe).collect()
    }

    async fn contents(
        &self,
        paths: &[ResourcePath],
        max_bytes: usize,
    ) -> Result<Vec<ContentRead>, DavFailure> {
        let mut read = Vec::with_capacity(paths.len());
        let mut left = max_bytes;
        while let Some(path) = paths.get(read.len()) {
            let calendar = match self.place(path) {
                Place::Object(calendar, _) => calendar,
                Place::Message(name) => {
                    let one = self.message(name, left).await?;
                    if let ContentRead::Found(content) = &one {
                        left = left.saturating_sub(content.bytes.len());
                    }
                    let cut = matches!(one, ContentRead::TooLong(_));
                    read.push(one);
                    if cut {
                        break;
                    }
                    continue;
                }
                _ => {
                    read.push(ContentRead::Absent);
                    continue;
                }
            };
            let rest = paths.iter().skip(read.len());
            let names = rest.map_while(|path| match self.place(path) {
                Place::Object(other, name) if other == calendar => Some(name.to_string()),
                _ => None,
            });
            let names: Vec<_> = names.take(PAGE).collect();
            let count = names.len();
            let Some(found) = self.objects(calendar, names, true, Some(left)).await? else {
                read.resize_with(read.len() + count, || ContentRead::Absent);
                continue;
            };
            let cut = found
                .items
                .last()
                .is_some_and(|one| one.too_long == Some(true));
            if found.items.len() > count || (found.items.len() < count && !cut) {
                return Err(DavFailure::Store);
            }
            for one in found.items {
                let Some(object) = &one.object else {
                    read.push(ContentRead::Absent);
                    continue;
                };
                if one.too_long == Some(true) {
                    let length = usize::try_from(object.size).map_err(|_| DavFailure::Store)?;
                    read.push(ContentRead::TooLong(length));
                    return Ok(read);
                }
                let (mut object, bytes) = self.open(one, found.level, &found.addresses).await?;
                left = left.saturating_sub(bytes.len());
                object.size = i64::try_from(bytes.len()).unwrap_or(i64::MAX);
                let seen = (found.epoch.as_str(), found.level);
                let resource = self.describe_object(calendar, seen, &object)?;
                read.push(ContentRead::Found(Box::new(Content { resource, bytes })));
            }
        }
        Ok(read)
    }

    async fn candidates(
        &self,
        collection: &ResourcePath,
        scope: &CalendarScope,
        after: Option<&str>,
        _: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<MemberPage, DavFailure> {
        let calendar = match self.place(collection) {
            Place::Calendar(calendar) => calendar,
            // Tous : le moteur juge chaque texte
            Place::Inbox => return self.arrivals(after, max_bytes).await,
            _ => return Ok(MemberPage::default()),
        };
        let period = scope.period.as_ref();
        let params = ObjectListParams {
            from: period.and_then(|period| period.start).and_then(datetime),
            until: period.and_then(|period| period.end).and_then(datetime),
            components: scope.component.clone().map(|component| vec![component]),
            ..ObjectListParams::default()
        };
        self.list(calendar, after, params, max_bytes).await
    }

    async fn calendar_owner(&self, calendar: &ResourcePath) -> Result<Vec<Address>, DavFailure> {
        let Place::Calendar(calendar) = self.place(calendar) else {
            return Err(DavFailure::Store);
        };
        let params = ScheduleContextParams {
            person: self.reader(),
            calendar: Some(calendar.to_string()),
        };
        let found = self.host.schedule_context(params).await.map_err(failure)?;
        Ok(addresses(&found.addresses))
    }

    async fn busy_people(
        &self,
        _outbox: &ResourcePath,
        organizer: &Address,
        guests: &[Address],
    ) -> Result<Option<Vec<Option<BusyPerson>>>, DavFailure> {
        self.colleagues(organizer, guests).await
    }

    async fn propose(&self, _outbox: &ResourcePath, asked: &str) -> Result<Proposed, DavFailure> {
        self.proposal(asked).await
    }

    async fn busy_availability(
        &self,
        _outbox: &ResourcePath,
        availability: &str,
    ) -> Result<Option<String>, DavFailure> {
        self.working_hours(availability).await
    }

    async fn busy_texts(
        &self,
        _outbox: &ResourcePath,
        calendar: &str,
        period: (Timestamp, Timestamp),
        after: Option<&str>,
        max_bytes: usize,
    ) -> Result<BusyPage, DavFailure> {
        self.occupied(calendar, period, after, max_bytes).await
    }

    async fn compute(&self, work: Box<dyn FnOnce() + Send>) -> Result<(), DavFailure> {
        let done = tokio::task::spawn_blocking(work).await;
        done.map_err(|_| DavFailure::Store)
    }

    async fn members(
        &self,
        collection: &ResourcePath,
        after: Option<&str>,
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<MemberPage, DavFailure> {
        let calendar = match self.place(collection) {
            Place::Home => {
                let calendars = self.user.home_open(CalendarHomeParams::default()).await;
                let calendars = calendars.map_err(failure)?.into_iter();
                let mut all = Vec::new();
                all.push((INBOX.to_string(), self.describe_inbox(query).await?));
                all.push((OUTBOX.to_string(), self.describe_box(OUTBOX)?));
                for calendar in calendars {
                    let member = self.describe(&calendar, query)?;
                    all.push((calendar.calendar, member));
                }
                all.sort_by(|(one, _), (other, _)| one.cmp(other));
                let next = |name: &str| after.is_none_or(|after| name > after);
                let mut members = Vec::new();
                let mut total = 0;
                for (_, member) in all.into_iter().filter(|(name, _)| next(name)) {
                    total += member.weight();
                    if !members.is_empty() && total > max_bytes {
                        return Ok(MemberPage {
                            members,
                            more: true,
                        });
                    }
                    members.push(member);
                }
                return Ok(MemberPage {
                    members,
                    more: false,
                });
            }
            Place::Calendar(calendar) => calendar,
            Place::Inbox => return self.arrivals(after, max_bytes).await,
            Place::Object(..) | Place::Message(_) | Place::Outbox | Place::Nothing => {
                return Ok(MemberPage::default())
            }
        };
        let all = ObjectListParams::default();
        self.list(calendar, after, all, max_bytes).await
    }

    async fn changes(
        &self,
        collection: &ResourcePath,
        since: Option<&str>,
        limit: usize,
        _: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<Option<SyncPage>, DavFailure> {
        let Place::Calendar(calendar) = self.place(collection) else {
            return Ok(None);
        };
        let token = match since.map(StoreToken::parse) {
            None => None,
            Some(Some(token)) => Some(token),
            Some(None) => return Ok(None),
        };
        let Some(level) = self.calendar(calendar).await?.map(|one| one.level) else {
            return Ok(None);
        };
        // Jeton reçu à un autre niveau : tout est à relire
        let stale = |token: &StoreToken| {
            token.epoch != {
                let base = base_epoch(token.epoch.clone());
                seen_epoch((&base, level))
            }
        };
        if token.as_ref().is_some_and(stale) {
            return Ok(None);
        }
        let initial = token.as_ref().is_none_or(|token| token.initial);
        let params = ChangesParams {
            calendar: calendar.to_string(),
            epoch: token.as_ref().map(|token| base_epoch(token.epoch.clone())),
            since: token.as_ref().map(|token| token.seq),
            until: token.as_ref().and_then(|token| token.until),
            initial: Some(initial),
            limit: i64::try_from(limit.clamp(1, page(max_bytes))).ok(),
            person: Some(self.reader()),
        };
        let found = match self.host.changes(params).await.map_err(CalendarError::from) {
            Ok(found) => found,
            Err(error) => {
                return match error.refusal() {
                    Some("CALENDAR_SYNC_TOKEN_EXPIRED" | "CALENDAR_NOT_FOUND") => Ok(None),
                    _ => Err(failure(error)),
                }
            }
        };
        let token = StoreToken {
            until: found.more.then_some(found.until),
            initial,
            ..StoreToken::new(&seen_epoch((&found.epoch, found.level)), found.seq)
        };
        let changes = found.changes.iter().map(|change| {
            let object = change.object.as_ref();
            let object =
                object.map(|one| self.describe_object(calendar, (&found.epoch, found.level), one));
            Ok(SyncChange {
                path: self.object_path(calendar, &change.name)?,
                resource: object.transpose()?,
            })
        });
        Ok(Some(SyncPage {
            changes: changes.collect::<Result<_, DavFailure>>()?,
            token: token.to_string(),
            more: found.more,
        }))
    }

    async fn principal(&self, query: &PropertyQuery) -> Result<Vec<DavProperty>, DavFailure> {
        self.describe_person(query).await
    }

    /// Les personnes sont cherchées par le site de l'hôte.
    fn searchable(&self) -> Vec<(XmlName, &'static str)> {
        Vec::new()
    }

    async fn search(
        &self,
        _: &PrincipalSearch,
        _: &PropertyQuery,
        _: usize,
        _: usize,
    ) -> Result<MemberPage, DavFailure> {
        Ok(MemberPage {
            members: Vec::new(),
            more: false,
        })
    }

    async fn put(
        &self,
        path: &ResourcePath,
        content: &[u8],
        content_type: Option<&str>,
        expected: &[ExpectedState],
    ) -> Written<Stored> {
        let place = match self.place(path) {
            Place::Object(calendar, name) => (calendar, name),
            Place::Home | Place::Calendar(_) | Place::Inbox | Place::Outbox => {
                return Ok(Err(WriteRefusal::NotAllowed))
            }
            // Le serveur seul y dépose
            Place::Message(_) => return denied(path, Privilege::Bind),
            Place::Nothing => return Ok(Err(WriteRefusal::NoParent)),
        };
        if !is_calendar(content_type) {
            return Ok(Err(WriteRefusal::Condition(
                DavCondition::SupportedCalendarData,
            )));
        }
        let Some(expected) = self.expected(expected) else {
            return Ok(Err(WriteRefusal::Changed));
        };
        let text = CalendarText::read(content.to_vec()).await;
        match text.ok_or(DavFailure::Store)? {
            Ok(text) => self.store(path, place, text, expected).await,
            Err(condition) => Ok(Err(WriteRefusal::Condition(condition))),
        }
    }

    async fn delete(
        &self,
        path: &ResourcePath,
        expected: &[ExpectedState],
        reply: bool,
    ) -> Written<()> {
        let Some(expected) = self.expected(expected) else {
            return Ok(Err(WriteRefusal::Changed));
        };
        let calendar = match self.place(path) {
            Place::Nothing => return Ok(Err(WriteRefusal::NotFound)),
            Place::Home | Place::Inbox | Place::Outbox => return denied(path, Privilege::Unbind),
            Place::Message(name) => return self.dismiss(path, name).await,
            Place::Object(calendar, name) => {
                return self
                    .delete_object(path, (calendar, name), expected, reply)
                    .await
            }
            Place::Calendar(calendar) => calendar.to_string(),
        };
        let expected = match self
            .cancel_meetings(path, &calendar, expected, reply)
            .await?
        {
            Ok(expected) => expected,
            Err(refusal) => return Ok(Err(refusal)),
        };
        let params = CalendarDeleteParams {
            calendar,
            if_empty: false,
            expected,
        };
        Ok(match self.user.collection_delete(params).await {
            Ok(_) => Ok(()),
            Err(error) => {
                Err(self.refusal(error, path, Privilege::Unbind, WriteRefusal::NotFound)?)
            }
        })
    }

    async fn relocate(
        &self,
        relocation: &Relocation,
        expected: &[ExpectedState],
    ) -> Written<Stored> {
        let (from, to) = (&relocation.from, &relocation.to);
        let copy = relocation.mode != RelocationMode::Move;
        let source = match self.place(from) {
            Place::Nothing => return Ok(Err(WriteRefusal::NotFound)),
            Place::Object(calendar, name) => (calendar, name),
            // Ni le dossier, ni un agenda entier, ni une invitation ne se copient ou ne changent
            // d'adresse
            _ if copy => return denied(to, Privilege::Bind),
            _ => return denied(from, Privilege::Unbind),
        };
        let target = match self.place(to) {
            Place::Object(calendar, name) => (calendar, name),
            Place::Nothing => return Ok(Err(WriteRefusal::NoParent)),
            _ => return denied(to, Privilege::Bind),
        };
        let Some(mut expected) = self.expected(expected) else {
            return Ok(Err(WriteRefusal::Changed));
        };
        if !copy {
            let params = ObjectMoveParams {
                calendar: source.0.to_string(),
                name: source.1.to_string(),
                to_calendar: target.0.to_string(),
                to_name: target.1.to_string(),
                overwrite: relocation.overwrite,
                expected,
            };
            return Ok(match self.user.object_move(params).await {
                Ok(written) => Ok(stored(written, true)),
                Err(error) => {
                    // L'agenda introuvable est celui d'arrivée si `field` le dit
                    let error = CalendarError::from(error);
                    let arrival = details(&error).is_some_and(|all| all.get("field").is_some());
                    let (path, privilege, missing) = if arrival {
                        (to, Privilege::Bind, WriteRefusal::NoParent)
                    } else if error.refusal() == Some("CALENDAR_ACCESS_DENIED") {
                        (from, Privilege::Unbind, WriteRefusal::NotFound)
                    } else {
                        (to, Privilege::Bind, WriteRefusal::NotFound)
                    };
                    Err(self.refusal(error, path, privilege, missing)?)
                }
            });
        }
        let Some(((epoch, level), object, bytes)) = self.text(source.0, source.1).await? else {
            return Ok(Err(WriteRefusal::NotFound));
        };
        if !relocation.overwrite {
            if self.object(target.0, target.1).await?.is_some() {
                return Ok(Err(WriteRefusal::Exists));
            }
            // Relu par la base dans l'écriture : un objet créé entre-temps n'est pas remplacé
            expected.push(ExpectedEntry {
                calendar: target.0.to_string(),
                name: Some(target.1.to_string()),
                absent: Some(true),
                ..ExpectedEntry::default()
            });
        }
        // La copie est celle du texte lu ici
        let read = ExpectedEntry {
            calendar: source.0.to_string(),
            name: Some(source.1.to_string()),
            seq: Some(object.seq),
            epoch: Some(epoch),
            ..ExpectedEntry::default()
        };
        if level.writes() {
            expected.push(read);
        } else {
            // Un lecteur seul ne voit pas la fiche de l'objet dans son écriture : jugée ici
            let of_source =
                |entry: &ExpectedEntry| entry.calendar == read.calendar && entry.name == read.name;
            let holds = |entry: &ExpectedEntry| {
                entry.absent != Some(true)
                    && entry.seq.is_none_or(|seq| Some(seq) == read.seq)
                    && entry
                        .schedule_seq
                        .is_none_or(|seq| Some(seq) == object.schedule_seq)
                    && (entry.epoch.is_none() || entry.epoch == read.epoch)
                    && entry.modified_at.is_none_or(|at| at == object.modified_at)
            };
            if !expected.iter().filter(|one| of_source(one)).all(holds) {
                return Ok(Err(WriteRefusal::Changed));
            }
            expected.retain(|entry| !of_source(entry));
        }
        match CalendarText::read(bytes).await.ok_or(DavFailure::Store)? {
            Ok(text) => self.store(to, target, text, expected).await,
            Err(condition) => Ok(Err(WriteRefusal::Condition(condition))),
        }
    }

    async fn create_collection(
        &self,
        collection: &NewCollection,
        expected: &[ExpectedState],
    ) -> Written<()> {
        let path = &collection.path;
        let calendar = match self.place(path) {
            Place::Calendar(calendar) => calendar,
            Place::Home | Place::Inbox | Place::Outbox => return Ok(Err(WriteRefusal::Exists)),
            Place::Message(_) => return denied(path, Privilege::Bind),
            Place::Object(calendar, _) => {
                return Ok(Err(match self.calendar(calendar).await? {
                    Some(_) => WriteRefusal::Condition(DavCondition::CalendarLocation),
                    None => WriteRefusal::NoParent,
                }))
            }
            Place::Nothing => return Ok(Err(WriteRefusal::NoParent)),
        };
        // Rien d'autre qu'un agenda dans ce dossier
        if !matches!(collection.types.as_slice(), [kind] if kind.is(&XmlNamespace::CalDav, "calendar"))
        {
            return Ok(Err(WriteRefusal::Properties(vec![PropertyRefusal {
                name: XmlName::new(XmlNamespace::Dav, "resourcetype"),
                status: DavStatus::Forbidden,
                condition: Some(DavCondition::ValidResourceType),
            }])));
        }
        let Some(expected) = self.expected(expected) else {
            return Ok(Err(WriteRefusal::Changed));
        };
        let draft = Draft::create(&collection.properties);
        let (params, asked) = match draft.into_create(calendar, expected) {
            Ok(ready) => ready,
            Err(refused) => return Ok(Err(WriteRefusal::Properties(refused))),
        };
        Ok(match self.user.collection_create(params).await {
            Ok(_) => Ok(()),
            Err(error) => {
                let (bind, missing) = (Privilege::Bind, WriteRefusal::NoParent);
                Err(self.property_refusal(error, asked, path, bind, missing)?)
            }
        })
    }

    async fn update_properties(
        &self,
        path: &ResourcePath,
        changes: &[PropertyChange],
        expected: &[ExpectedState],
    ) -> Written<()> {
        let calendar = match self.place(path) {
            Place::Calendar(calendar) => self.calendar(calendar).await?,
            Place::Nothing => None,
            Place::Inbox => return self.settle(changes).await,
            Place::Home | Place::Message(_) | Place::Outbox => {
                return denied(path, Privilege::WriteProperties)
            }
            Place::Object(calendar, name) => {
                return match self.object(calendar, name).await? {
                    Some(_) => denied(path, Privilege::WriteProperties),
                    None => Ok(Err(WriteRefusal::NotFound)),
                }
            }
        };
        let Some(calendar) = calendar else {
            return Ok(Err(WriteRefusal::NotFound));
        };
        let Some(mut expected) = self.expected(expected) else {
            return Ok(Err(WriteRefusal::Changed));
        };
        // Les propriétés inconnues sont remplacées ensemble : la liste lue ici doit encore valoir
        expected.push(ExpectedEntry {
            calendar: calendar.calendar.clone(),
            modified_at: Some(calendar.modified_at),
            ..ExpectedEntry::default()
        });
        let draft = Draft::update(&calendar, changes);
        let (params, asked) = match draft.into_update(&calendar.calendar, expected) {
            Ok(ready) => ready,
            Err(refused) => return Ok(Err(WriteRefusal::Properties(refused))),
        };
        Ok(match self.user.collection_update(params).await {
            Ok(_) => Ok(()),
            Err(error) => {
                let (write, missing) = (Privilege::WriteProperties, WriteRefusal::NotFound);
                Err(self.property_refusal(error, asked, path, write, missing)?)
            }
        })
    }
}
