// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture d'un événement donné en JSCalendar, pour JMAP (§5.9 de `draft-ietf-jmap-calendars`).
//!
//! Le texte rangé est relu, modifié et rangé par la même voie que CalDAV ([`crate::writer`]), sous
//! la session de l'hôte et au nom de la personne : la base juge ses droits à chaque appel.

mod personal;
mod prepare;
mod seen;

use crate::{
    models::*,
    object::CalendarText,
    schedule::{addresses, new_object, parsed},
    view::Reader,
    writer::{compared, ObjectWriter, PutOptions, There, Told, WriteError, ROUNDS},
    CalendarError, CalendarStore, ScheduleSignal,
};
use jiff::Timestamp;
use lyxal_dav::{
    ical::Calendar,
    jscalendar::RecurrenceKey,
    json::{ConvertError, Object},
    tz::Zone,
    webdav::DavCondition,
    Address, Budget, DavFormatError,
};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::{LyxalCallError, LyxalSurrealError, ToSql};
pub(crate) use personal::Personal;
pub(crate) use prepare::{look as look_at, Kept, Look, Setting};
use prepare::{Applied, Made};
pub(crate) use seen::{seen, Target};
use std::{fmt, sync::Arc};
use uuid::Uuid;

const EVENT: &str = "VEVENT";

/// Taille d'un nom reçu que l'erreur répète.
const MAX_PROPERTY_CHARS: usize = 128;

/// Événement refusé. Aucun ne contient de texte de l'événement.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum EventError {
    /// Événement, occurrence ou agenda inconnu, illisible ou secret.
    #[error("événement introuvable")]
    NotFound,
    /// La personne n'a pas le droit de faire cela.
    #[error("écriture interdite")]
    Forbidden,
    /// Un autre événement du compte porte cet `uid`.
    #[error("uid déjà pris")]
    Exists {
        /// Cet événement.
        object: CalendarRecordId,
    },
    /// Valeur fausse, interdite ou que le texte ne sait pas porter.
    #[error("propriété refusée")]
    Invalid {
        /// Nom de premier niveau, 128 caractères au plus ; vide : l'événement entier.
        property: String,
    },
    /// Événement trop grand, ou trop long à calculer.
    #[error("événement trop grand")]
    TooLarge,
    /// Volume ou nombre d'événements atteint.
    #[error("limite de volume atteinte")]
    Full,
    /// Trop d'invitations aujourd'hui.
    #[error("limite d'invitations atteinte")]
    TooManyMessages,
    /// Un participant à prévenir n'a pas d'adresse électronique.
    #[error("participant impossible à prévenir")]
    NoScheduleMethod,
    /// Écrit entre-temps par d'autres, à chaque reprise.
    #[error("événement modifié entre-temps")]
    Changed,
    /// Refus de la base ou panne.
    #[error(transparent)]
    Failed(CalendarError),
}

impl EventError {
    fn invalid(property: &str) -> Self {
        Self::Invalid {
            property: property.chars().take(MAX_PROPERTY_CHARS).collect(),
        }
    }
}

impl From<ConvertError> for EventError {
    fn from(error: ConvertError) -> Self {
        match error {
            ConvertError::TooLarge { .. }
            | ConvertError::Format(DavFormatError::TooLarge { .. }) => Self::TooLarge,
            ConvertError::Invalid(one)
            | ConvertError::Unwritable(one)
            | ConvertError::UnknownBlob(one) => Self::invalid(one.property()),
            _ => Self::Failed(CalendarError::Unreadable),
        }
    }
}

impl From<LyxalSurrealError> for EventError {
    fn from(error: LyxalSurrealError) -> Self {
        CalendarError::from(error).into()
    }
}

impl From<CalendarError> for EventError {
    fn from(error: CalendarError) -> Self {
        match error.refusal() {
            Some("CALENDAR_OBJECT_NOT_FOUND" | "CALENDAR_NOT_FOUND") => Self::NotFound,
            Some(
                "CALENDAR_ACCESS_DENIED"
                | "CALENDAR_PERMISSION_DENIED"
                | "CALENDAR_WRITE_FORBIDDEN",
            ) => Self::Forbidden,
            Some("CALENDAR_CHANGED") => Self::Changed,
            Some("CALENDAR_OBJECT_TOO_LARGE") => Self::TooLarge,
            Some("CALENDAR_QUOTA_EXCEEDED" | "CALENDAR_OBJECT_LIMIT") => Self::Full,
            Some("CALENDAR_MESSAGE_LIMIT") => Self::TooManyMessages,
            Some("CALENDAR_UID_EXISTS") => match twin(&error) {
                Some(object) => Self::Exists { object },
                None => Self::Forbidden,
            },
            _ => Self::Failed(error),
        }
    }
}

impl From<WriteError> for EventError {
    fn from(error: WriteError) -> Self {
        match error {
            WriteError::Unreachable => Self::NoScheduleMethod,
            WriteError::Failed { error, .. } => error.into(),
            WriteError::Condition(condition) => match condition {
                DavCondition::MaxResourceSize => Self::TooLarge,
                DavCondition::MaxAttendees => Self::invalid("participants"),
                DavCondition::SameOrganizer => Self::invalid("organizerCalendarAddress"),
                _ => Self::invalid(""),
            },
        }
    }
}

/// Objet que nomme `CALENDAR_UID_EXISTS`.
fn twin(error: &CalendarError) -> Option<CalendarRecordId> {
    let CalendarError::Surreal(error) = error else {
        return None;
    };
    let LyxalSurrealError::Call(LyxalCallError::Business(refusal)) = error.as_ref() else {
        return None;
    };
    CalendarRecordId::parse_simple(refusal.details.get("object")?.as_str()?).ok()
}

/// Personne qui écrit ; l'appelant a contrôlé qui elle est.
#[derive(Debug, Clone)]
pub struct EventPerson {
    /// Personne.
    pub identity: CalendarRecordId,
    /// Son organisation.
    pub tenant: CalendarRecordId,
}

impl EventPerson {
    fn reference(&self) -> PersonRef {
        PersonRef {
            identity: self.identity.to_sql(),
            tenant: self.tenant.to_sql(),
        }
    }
}

/// Ce qui arrive à un événement, ou à l'une de ses dates.
#[derive(Clone)]
pub enum Change {
    /// `PatchObject` de JMAP, sans `calendarIds`.
    Patch(Object),
    /// Suppression.
    Destroy,
}

/// N'écrit pas ce qui change.
impl fmt::Debug for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Patch(_) => "Patch",
            Self::Destroy => "Destroy",
        })
    }
}

/// Ce qui arrive à l'événement entier, ou à l'une de ses dates.
#[derive(Debug, Clone)]
pub struct EventChange {
    /// Date d'origine ; absente : l'événement entier.
    pub instance: Option<RecurrenceKey>,
    /// Ce qui lui arrive.
    pub change: Change,
}

/// Modification d'un événement et de ses dates, en une seule écriture.
#[derive(Debug, Clone)]
pub struct EventUpdate {
    /// Fiche.
    pub object: CalendarRecordId,
    /// Agenda d'arrivée, du même propriétaire.
    pub calendar: Option<CalendarRecordId>,
    /// Toutes ou aucune.
    pub changes: Vec<EventChange>,
    /// `sendSchedulingMessages`.
    pub notify: bool,
}

/// Événement après une écriture, tel que la personne le voit.
#[derive(Clone)]
pub struct EventSeen {
    /// Fiche.
    pub object: CalendarRecordId,
    /// Date d'origine.
    pub instance: Option<RecurrenceKey>,
    /// L'événement ; absent : supprimé.
    pub event: Option<Object>,
    /// `isDraft`.
    pub draft: bool,
}

/// N'écrit pas l'événement.
impl fmt::Debug for EventSeen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EventSeen")
            .field("object", &self.object)
            .field("instance", &self.instance)
            .finish_non_exhaustive()
    }
}

/// Écrit les événements d'un compte.
#[derive(Clone)]
pub struct EventWriter {
    store: CalendarStore,
    texts: SealedTexts,
    signal: ScheduleSignal,
}

/// Événement ouvert.
struct Open {
    object: CalendarObject,
    collection: CalendarRecordId,
    text: Vec<u8>,
    announced: Option<SealedBytes>,
    kept: Kept,
    /// Fiche des valeurs de la personne, et son numéro.
    own: Option<(CalendarRecordId, i64)>,
    setting: Setting,
}

impl Open {
    fn place(&self) -> CalendarPlace {
        CalendarPlace::Id(self.collection.clone())
    }
}

/// Ce qui reste à dire d'un événement une fois jugé.
struct Judged {
    applied: Applied,
    text: Option<CalendarText>,
}

/// Événement tel qu'il vient d'être rangé : il n'est pas relu.
struct Written {
    kept: Kept,
    setting: Setting,
}

type Result<T> = std::result::Result<T, EventError>;

impl EventWriter {
    /// `store` : session système de l'hôte. `signal` : celui du worker des invitations.
    pub fn new(store: CalendarStore, texts: SealedTexts, signal: ScheduleSignal) -> Self {
        Self {
            store,
            texts,
            signal,
        }
    }

    /// Range un événement neuf. `event` : sans `calendarIds`.
    ///
    /// Une date sans sa série rejoint celles, du même `uid`, que l'agenda a déjà.
    pub async fn create(
        &self,
        person: &EventPerson,
        calendar: &CalendarRecordId,
        event: Object,
        notify: bool,
    ) -> Result<EventSeen> {
        let writer = self.writer(person);
        let setting = self.setting(person, calendar, None, false).await?;
        if !setting.reader.level.writes() {
            return Err(EventError::Forbidden);
        }
        let judged = setting.clone();
        let (made, text) = blocking(move || {
            let budget = &mut Budget::default();
            let made = prepare::make(event, &judged, budget)?;
            let text = made.text(budget)?;
            Ok((made, checked(text.into_bytes())?))
        })
        .await?;
        let object = new_object();
        let name = format!("{}.ics", Uuid::new_v4());
        let options = PutOptions {
            notify: notify && !made.draft,
            strict: true,
            draft: made.draft.then_some(true),
            unique_uid: true,
            object: Some(object.clone()),
            ..PutOptions::default()
        };
        let place = CalendarPlace::Id(calendar.clone());
        let written = writer.put((&place, &name), &text, None, options).await;
        let instance = made.instance();
        let (object, put) = match written.map_err(EventError::from) {
            Ok(put) => (object, Some(put)),
            Err(EventError::Exists { object }) if instance.is_some() => {
                self.join(&writer, person, (calendar, &object), &made, notify)
                    .await?;
                (object, None)
            }
            Err(error) => return Err(error),
        };
        let is_personal = made.personal != Personal::default() && !setting.reader.is_owner();
        if is_personal {
            self.pose(person, &object, &made).await;
        }
        let written = put.filter(|_| !is_personal).map(|put| Written {
            kept: Kept {
                calendar: put.edited.unwrap_or(text).calendar,
                personal: Personal::default(),
            },
            setting: Setting {
                draft: made.draft,
                ..setting
            },
        });
        let keys = vec![instance];
        let seen = match written {
            Some(written) => look(object, written, keys).await?,
            None => self.seen(person, &object, keys).await?,
        };
        seen.into_iter().next().ok_or(EventError::Changed)
    }

    /// Valeurs personnelles d'un événement qui vient d'être rangé chez un autre. Leur refus ne le
    /// retire pas : l'événement relu les dit absentes.
    async fn pose(&self, person: &EventPerson, object: &CalendarRecordId, made: &Made) {
        let own = async {
            let open = self.open(person, object).await?;
            let personal = match made.instance() {
                // D'autres dates de cet objet ont déjà les leurs
                Some(key) => {
                    let mut personal = open.kept.personal.clone();
                    personal.set_at(key, &made.personal.base);
                    personal.updated.clone_from(&made.personal.updated);
                    personal
                }
                None => made.personal.clone(),
            };
            let values = self.values(person, &open, &personal).await?;
            self.set_values(person, object, values).await
        };
        if let Err(error) = own.await {
            let error: &dyn std::error::Error = &error;
            tracing::warn!(
                error,
                "valeurs personnelles d'un événement neuf non rangées"
            );
        }
    }

    /// Ajoute une date à un objet qui n'a que des dates du même `uid`.
    async fn join(
        &self,
        writer: &ObjectWriter,
        person: &EventPerson,
        (calendar, object): (&CalendarRecordId, &CalendarRecordId),
        made: &Made,
        notify: bool,
    ) -> Result<()> {
        for round in 1..=ROUNDS {
            let open = self.open(person, object).await?;
            let exists = || EventError::Exists {
                object: object.clone(),
            };
            if open.collection != *calendar || !self.is_open_to(&open) {
                return Err(exists());
            }
            if made.draft && !open.setting.draft {
                return Err(EventError::invalid("isDraft"));
            }
            let (stored, setting) = (open.kept.calendar.clone(), open.setting.clone());
            let made = made.clone();
            let joined = blocking(move || {
                let budget = &mut Budget::default();
                let keys = prepare::instances(&stored, &setting, budget)?;
                // Une série, ou cette date y est déjà
                if keys.is_empty() || made.instance().is_some_and(|key| keys.contains(&key)) {
                    return Ok(None);
                }
                let joined = made.join(&stored, &setting, budget)?;
                checked(joined.source().as_str().as_bytes().to_vec()).map(Some)
            });
            let text = joined.await?.ok_or_else(exists)?;
            let options = PutOptions {
                notify: notify && !open.setting.draft,
                strict: true,
                ..PutOptions::default()
            };
            match self.put(writer, &open, text, options).await {
                Err(EventError::Changed) if round < ROUNDS => {}
                other => return other.map(|_| ()),
            }
        }
        Err(EventError::Changed)
    }

    /// Modifie un événement et ses dates : toutes les modifications, ou aucune.
    pub async fn update(
        &self,
        person: &EventPerson,
        update: EventUpdate,
    ) -> Result<Vec<EventSeen>> {
        let writer = self.writer(person);
        let keys = update.changes.iter().map(|one| one.instance).collect();
        for round in 1..=ROUNDS {
            match self.try_update(&writer, person, &update).await {
                Err(EventError::Changed) if round < ROUNDS => {}
                Err(error) => return Err(error),
                Ok(Some(written)) => return look(update.object, written, keys).await,
                Ok(None) => return self.seen(person, &update.object, keys).await,
            }
        }
        Err(EventError::Changed)
    }

    /// Une tentative. `None` : supprimé, ou dans un autre agenda, à relire.
    async fn try_update(
        &self,
        writer: &ObjectWriter,
        person: &EventPerson,
        update: &EventUpdate,
    ) -> Result<Option<Written>> {
        let open = self.open(person, &update.object).await?;
        if !self.is_open_to(&open) {
            return Err(EventError::Forbidden);
        }
        let (kept, setting) = (open.kept.clone(), open.setting.clone());
        let changes = update.changes.clone();
        let judged = blocking(move || {
            let applied = prepare::apply(kept, &changes, &setting, &mut Budget::default())?;
            let text = applied.text && !applied.empty;
            let text = text.then(|| applied.kept.calendar.source().as_str().as_bytes().to_vec());
            let text = text.map(checked).transpose()?;
            Ok(Judged { applied, text })
        });
        let Judged { applied, text } = judged.await?;
        let is_draft = open.setting.draft && !applied.published;
        let notify = update.notify && !is_draft;
        if applied.empty {
            let there = self.there(writer, &open).await?;
            let (place, name) = (open.place(), open.object.name.clone());
            let expected = vec![compared(&place, &name, Some(&there))];
            let deleted = writer.delete((&place, &name), Some(&there), expected, (notify, true));
            deleted.await?;
            return Ok(None);
        }
        let values = match applied.personal {
            true => Some(self.values(person, &open, &applied.kept.personal).await?),
            false => None,
        };
        let to_calendar = update.calendar.as_ref();
        let to_calendar = to_calendar.filter(|one| **one != open.collection);
        let mut written = Written {
            kept: applied.kept,
            setting: Setting {
                draft: is_draft,
                ..open.setting.clone()
            },
        };
        if text.is_none() && to_calendar.is_none() && !applied.published {
            if let Some(values) = values {
                self.set_values(person, &update.object, values).await?;
            }
            return Ok(Some(written));
        }
        let text = match text {
            Some(text) => text,
            None => {
                let stored = open.text.clone();
                blocking(move || checked(stored)).await?
            }
        };
        let options = PutOptions {
            notify,
            strict: true,
            draft: applied.published.then_some(false),
            unique_uid: to_calendar.is_some(),
            to_calendar: to_calendar.cloned().map(CalendarPlace::Id),
            values,
            ..PutOptions::default()
        };
        let is_moved = options.to_calendar.is_some();
        written.kept.calendar = self.put(writer, &open, text, options).await?;
        Ok((!is_moved).then_some(written))
    }

    /// Range un texte à la place de celui qui a été lu, et de lui seul ; rend ce qui est rangé.
    async fn put(
        &self,
        writer: &ObjectWriter,
        open: &Open,
        text: CalendarText,
        mut options: PutOptions,
    ) -> Result<Calendar> {
        let there = self.there(writer, open).await?;
        let (place, name) = (open.place(), open.object.name.as_str());
        options.expected.push(compared(&place, name, Some(&there)));
        let put = writer.put((&place, name), &text, Some(&there), options);
        Ok(put.await?.edited.unwrap_or(text).calendar)
    }

    async fn there(&self, writer: &ObjectWriter, open: &Open) -> Result<There> {
        if !open.setting.reader.level.writes() {
            // La base refusera ; rien à comparer
            return Ok(There {
                object: open.object.clone(),
                text: open.text.clone(),
                told: Told::Same,
            });
        }
        let (object, text) = (open.object.clone(), open.text.clone());
        Ok(writer.there(object, text, open.announced.as_ref()).await?)
    }

    /// Un événement privé ne se modifie que chez soi (§5.4).
    fn is_open_to(&self, open: &Open) -> bool {
        open.setting.reader.is_owner() || open.object.privacy == "public"
    }

    fn writer(&self, person: &EventPerson) -> ObjectWriter {
        ObjectWriter {
            user: None,
            host: self.store.clone(),
            texts: self.texts.clone(),
            organization: person.tenant.clone(),
            person: person.reference(),
            signal: self.signal.clone(),
        }
    }

    async fn setting(
        &self,
        person: &EventPerson,
        calendar: &CalendarRecordId,
        level: Option<AccessLevel>,
        draft: bool,
    ) -> Result<Setting> {
        let context = self.store.schedule_context(ScheduleContextParams {
            person: person.reference(),
            calendar: Some(CalendarPlace::Id(calendar.clone())),
        });
        let context = context.await?;
        let level = level.or(context.level).ok_or(EventError::NotFound)?;
        let own = match level.writes() {
            // Tous les participants sont montrés à qui écrit
            true => Arc::default(),
            false => {
                let own = self.store.schedule_context(ScheduleContextParams {
                    person: person.reference(),
                    calendar: None,
                });
                addresses(&own.await?.addresses).into()
            }
        };
        let owner: Arc<[Address]> = addresses(&context.addresses).into();
        let zone = context.timezone.as_deref().and_then(Zone::iana);
        Ok(Setting {
            reader: Reader {
                level,
                own,
                owner: owner.clone(),
            },
            owner,
            zone: zone.unwrap_or(Zone::Utc),
            draft,
            now: Timestamp::now(),
        })
    }

    /// Événement que la personne voit, texte et valeurs ouverts.
    async fn open(&self, person: &EventPerson, object: &CalendarRecordId) -> Result<Open> {
        let found = self.store.object_find(EventFindParams {
            objects: vec![object.clone()],
            content: true,
            max_bytes: None,
            person: Some(person.reference()),
        });
        let mut found = found.await?;
        let one = found.items.pop().ok_or(EventError::NotFound)?;
        let (Some(collection), Some(row), Some(content), Some(sealed_key)) =
            (one.collection, one.object, one.content, one.sealed_key)
        else {
            return Err(EventError::NotFound);
        };
        if row.component != EVENT {
            return Err(EventError::NotFound);
        }
        let level = found.calendars.first().map(|one| one.level);
        let draft = row.draft == Some(true);
        let setting = self.setting(person, &collection, level, draft).await?;
        let texts = &self.texts;
        let text = texts.open(&person.tenant, object, &content, &sealed_key);
        let text = text.await.map_err(CalendarError::from)?;
        let mut personal = Personal::default();
        let mut own = None;
        if let Some(one) = one.personal {
            let opened = texts.open(&person.tenant, &one.id, &one.content, &one.sealed_key);
            let opened = opened.await.map_err(CalendarError::from)?;
            personal = Personal::parse(&opened).ok_or(CalendarError::Unreadable)?;
            own = Some((one.id, one.seq));
        }
        let stored = text.clone();
        let calendar = blocking(move || {
            let calendar: Option<Calendar> = parsed(&stored);
            Ok(calendar.ok_or(CalendarError::Unreadable)?)
        });
        Ok(Open {
            kept: Kept {
                calendar: calendar.await?,
                personal,
            },
            object: row,
            collection,
            text,
            announced: one.announced,
            own,
            setting,
        })
    }

    /// Valeurs de la personne, scellées pour sa fiche.
    async fn values(
        &self,
        person: &EventPerson,
        open: &Open,
        personal: &Personal,
    ) -> Result<PersonalValues> {
        let text = personal.text();
        let (id, expected) = match &open.own {
            Some((id, seq)) => (id.clone(), Some(*seq)),
            None => (new_personal(), None),
        };
        let sealed = self.texts.seal(&person.tenant, &id, &text);
        let sealed = sealed.await.map_err(CalendarError::from)?;
        Ok(PersonalValues {
            personal: id.to_sql(),
            expected,
            size: i64::try_from(text.len()).unwrap_or(i64::MAX),
            content: sealed.content.into(),
            sealed_key: sealed.sealed_key,
        })
    }

    async fn set_values(
        &self,
        person: &EventPerson,
        object: &CalendarRecordId,
        values: PersonalValues,
    ) -> Result<()> {
        let params = PersonalSetParams {
            object: object.to_sql(),
            values,
            person: Some(person.reference()),
        };
        self.store.personal_set(params).await?;
        Ok(())
    }

    /// L'événement et ces dates, relus après une écriture.
    async fn seen(
        &self,
        person: &EventPerson,
        object: &CalendarRecordId,
        keys: Vec<Option<RecurrenceKey>>,
    ) -> Result<Vec<EventSeen>> {
        let gone = |instance: &Option<RecurrenceKey>| EventSeen {
            object: object.clone(),
            instance: *instance,
            event: None,
            draft: false,
        };
        let open = match self.open(person, object).await {
            Err(EventError::NotFound) => return Ok(keys.iter().map(gone).collect()),
            other => other?,
        };
        let written = Written {
            kept: open.kept,
            setting: open.setting,
        };
        look(object.clone(), written, keys).await
    }
}

/// Ce que la personne voit de cet événement, et de ces dates.
async fn look(
    object: CalendarRecordId,
    written: Written,
    keys: Vec<Option<RecurrenceKey>>,
) -> Result<Vec<EventSeen>> {
    blocking(move || {
        let Written { kept, setting } = written;
        let budget = &mut Budget::default();
        let looks = prepare::look(&kept, &keys, &setting, false, budget)?;
        let seen = keys
            .into_iter()
            .zip(looks)
            .map(|(instance, look)| EventSeen {
                object: object.clone(),
                instance,
                event: look.map(|look| look.event),
                draft: setting.draft,
            });
        Ok(seen.collect())
    })
    .await
}

fn new_personal() -> CalendarRecordId {
    CalendarRecordId::new("calendar_personal", format!("p{}", Uuid::now_v7().simple()))
}

/// Texte produit, contrôlé comme un texte reçu.
fn checked(text: Vec<u8>) -> Result<CalendarText> {
    CalendarText::parse(text).map_err(|condition| WriteError::Condition(condition).into())
}

/// Travail hors de la boucle asynchrone.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    let done = tokio::task::spawn_blocking(work).await;
    done.map_err(|_| EventError::Failed(CalendarError::Interrupted))?
}
