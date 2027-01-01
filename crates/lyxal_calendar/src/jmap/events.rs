// SPDX-License-Identifier: AGPL-3.0-only

//! `CalendarEvent/get` et `/changes` (§5.7 et §5.8).

use super::{
    ids::{changed_id, event_id, key, named},
    json_of, method_error, unreadable, CalendarScope,
};
use crate::{
    event::{look_at, Kept, Look, Personal, Setting},
    models::{
        AccountCalendar, AccountChanges, AccountChangesParams, CalendarMark, CalendarRecordId,
        EventFindParams, EventRef, FoundCalendar, FoundEvent, ObjectScanParams,
    },
    schedule::{addresses, parsed},
    view::Reader,
    CalendarError,
};
use jiff::Timestamp;
use lyxal_dav::{
    jscalendar::{instants, is_event_property, keep_dates, restrict, RecurrenceKey},
    json::{JsonLimits, Object},
    text::reading_weight,
    tz::Zone,
    Address, Budget,
};
use lyxal_jmap::{
    error::{MethodError, MethodErrorKind},
    fields::Fields,
    method::{ChangesArguments, ChangesResponse, GetArguments, GetResponse, UpdatedProperties},
    service::Meter,
    state::{mark, ItemsState, Received},
    types::{Id, UtcDate},
};
use lyxal_surreal::ToSql;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    ops::Range,
    sync::{atomic::Ordering::Relaxed, Arc},
};

const EVENT: &str = "VEVENT";
const OVERRIDES: &str = "recurrenceOverrides";
const INSTANTS: [&str; 2] = ["utcStart", "utcEnd"];
/// Propriétés d'un `CalendarEvent` qui ne sont pas à JSCalendar (§5 et §5.1).
const OWN: [&str; 11] = [
    "baseEventId",
    "calendarIds",
    "hideAttendees",
    "id",
    "isDraft",
    "isOrigin",
    "mayInviteOthers",
    "mayInviteSelf",
    "useDefaultAlerts",
    INSTANTS[0],
    INSTANTS[1],
];

const DEFAULT_CHANGES: i64 = 500;
/// Borne de `fn::calendar_account_changes`.
const MAX_CHANGES: i64 = 5_000;
/// Place d'un changement, reçu de la base puis en JSON.
const CHANGE_BYTES: u64 = 256;
/// Fiches et octets de texte d'un appel à la base.
const TEXTS: usize = 500;
const TEXT_BYTES: u32 = 4 * 1024 * 1024;
/// Place des textes d'un appel : scellés, puis ouverts.
const PAGE_BYTES: u64 = 2 * TEXT_BYTES as u64;
/// Place, par excès, des événements convertis ensemble ; un plus gros l'est seul.
const CONVERTED_BYTES: u64 = 4 * 1024 * 1024;
/// Calcul des dates permis à une requête, comme à une recherche.
const WORK: u64 = 20_000_000;
const DATES: u32 = 20_000;

/// Ce qu'un client veut de chaque événement.
struct Wanted {
    /// Absentes : toutes celles par défaut.
    properties: Option<BTreeSet<String>>,
    /// Exceptions d'une série : date d'origine à partir de, et avant.
    from: Option<Timestamp>,
    until: Option<Timestamp>,
    reduce_participants: bool,
    /// Fuseau des événements qui n'en ont pas.
    zone: Zone,
}

impl Wanted {
    fn asks(&self, name: &str) -> bool {
        let properties = self.properties.as_ref();
        properties.is_some_and(|all| all.contains(name))
    }
}

/// Événement demandé, avec les dates demandées.
struct Asked {
    object: CalendarRecordId,
    ids: Vec<(Id, Option<RecurrenceKey>)>,
}

/// Événement à rendre.
struct Opened {
    ids: Vec<(Id, Option<RecurrenceKey>)>,
    id: Id,
    calendar: Id,
    text: Vec<u8>,
    personal: Option<Vec<u8>>,
    setting: Setting,
}

impl Opened {
    /// Place de sa lecture et de celle de `dates` de ses dates : chacune peut en être une copie.
    fn weight(&self, dates: usize) -> u64 {
        let own = self.personal.as_deref().map_or(0, reading_weight);
        (reading_weight(&self.text) + own) * (2 + dates as u64)
    }
}

/// Dates d'un même événement, converties ensemble.
type Job = (Arc<Opened>, Range<usize>);

/// Ce que rend un groupe.
struct Converted {
    found: Vec<Value>,
    missing: Vec<Id>,
    /// Textes qui ne se lisent pas.
    unreadable: u64,
    budget: Budget,
}

impl CalendarScope {
    /// État des événements à l'ouverture du compte : un changement survenu depuis sera rendu par
    /// `/changes`.
    pub(super) fn event_state(&self) -> ItemsState {
        let calendars = self.account.calendars.iter();
        let marks = calendars.map(|one| (mark_of(one), Received::at(one.seq)));
        ItemsState {
            personal: self.account.personal,
            marks: marks.collect(),
        }
    }

    pub(super) async fn event_get(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let limits = &self.opened.calendars.limits;
        let get = GetArguments::read(&mut fields, limits)?;
        let from = date(&mut fields, "recurrenceOverridesAfter");
        let until = date(&mut fields, "recurrenceOverridesBefore");
        let reduce_participants = fields.value("reduceParticipants").unwrap_or(false);
        let zone = zone(&mut fields);
        let get = fields.arguments(Some(get))?;
        let properties: Option<BTreeSet<String>> =
            get.properties.map(|all| all.into_iter().collect());
        let wanted = Wanted {
            properties,
            from,
            until,
            reduce_participants,
            zone,
        };
        let asked = wanted.properties.iter().flatten();
        let with_instants = INSTANTS.iter().any(|name| wanted.asks(name));
        if !asked.clone().all(|one| is_known(one)) || (with_instants && wanted.asks(OVERRIDES)) {
            return Err(MethodError::invalid_arguments(["properties"]));
        }
        let ids = match get.ids {
            Some(ids) => ids,
            None => self.all_events(limits.max_objects_in_get, meter).await?,
        };
        let wanted = Arc::new(wanted);
        let (mut list, mut not_found) = (Vec::with_capacity(ids.len()), Vec::new());
        let asked = grouped(ids, &mut not_found);
        let mut rest = asked.as_slice();
        // Un budget pour toute la requête : une seule série ne peut occuper le nœud
        let mut budget = Budget::new(WORK, DATES);
        while !rest.is_empty() {
            // Les événements trouvés de cette page gardent leur place dans `meter`
            meter.take(PAGE_BYTES)?;
            let page = &rest[..rest.len().min(TEXTS)];
            let (opened, read) = self.open_events(page, &wanted.zone, &mut not_found).await?;
            rest = &rest[read..];
            for jobs in groups(opened) {
                let start = meter.used();
                meter.take(
                    jobs.iter()
                        .map(|(one, dates)| one.weight(dates.len()))
                        .sum(),
                )?;
                let wanted = wanted.clone();
                let work = move || convert(&jobs, &wanted, budget);
                let done = meter.blocking(start, work).await?;
                if done.budget.is_exhausted() {
                    return Err(MethodErrorKind::RequestTooLarge.into());
                }
                budget = done.budget;
                if done.unreadable > 0 {
                    let unreadable = &self.opened.calendars.unreadable;
                    unreadable.fetch_add(done.unreadable, Relaxed);
                    tracing::warn!("JMAP : événement rangé illisible en JSCalendar");
                }
                not_found.extend(done.missing);
                for event in done.found {
                    meter.hold(&event)?;
                    list.push(event);
                }
            }
            meter.give_back(PAGE_BYTES);
        }
        GetResponse {
            account_id: Some(self.account.id.clone()),
            state: Some(self.event_state().write()),
            list,
            not_found,
        }
        .into_value()
    }

    /// Tous les événements du compte, `max` au plus.
    async fn all_events(&self, max: usize, meter: &mut Meter) -> Result<Vec<Id>, MethodError> {
        if self.account.calendars.is_empty() {
            return Ok(Vec::new());
        }
        let mut params = ObjectScanParams {
            calendars: self.calendar_ids(),
            limit: Some(i64::try_from(max).unwrap_or(i64::MAX)),
            person: Some(self.opened.person.named()),
            ..ObjectScanParams::default()
        };
        meter.take(PAGE_BYTES)?;
        // Modifié entre deux pages, un événement revient : le dernier lu vaut
        let mut all: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
        loop {
            let scan = self
                .opened
                .calendars
                .store
                .object_scan(params.clone())
                .await;
            let scan = scan.map_err(method_error)?;
            for row in &scan.items {
                let ids = match &row.instances {
                    None => vec![key(&row.id)?],
                    Some(dates) => {
                        let ids = dates.iter().map(|date| {
                            let date = date.parse().map_err(|_| unreadable("date"))?;
                            event_id(&row.id, Some(date))
                        });
                        ids.collect::<Result<_, _>>()?
                    }
                };
                all.insert(key(&row.id)?, ids);
            }
            if all.values().map(Vec::len).sum::<usize>() > max {
                return Err(MethodErrorKind::RequestTooLarge.into());
            }
            params.after = scan.next;
            if params.after.is_none() {
                break;
            }
        }
        meter.give_back(PAGE_BYTES);
        Ok(all.into_values().flatten().collect())
    }

    /// Lit et ouvre le début de `page` ; rend aussi combien d'événements ont été lus.
    async fn open_events(
        &self,
        page: &[Asked],
        zone: &Zone,
        not_found: &mut Vec<Id>,
    ) -> Result<(Vec<Opened>, usize), MethodError> {
        let inner = &self.opened.calendars;
        let params = EventFindParams {
            objects: page.iter().map(|one| one.object.clone()).collect(),
            content: true,
            max_bytes: Some(TEXT_BYTES.into()),
            person: Some(self.opened.person.named()),
        };
        let (found, own) =
            futures::join!(inner.store.object_find(params), self.opened.own_addresses());
        let (found, own) = (found.map_err(method_error)?, own?);
        let mut items = found.items;
        items.retain(|one| one.too_long.is_none());
        // Un événement tient dans un appel : ne rien lire est une panne, pas une fin
        if items.is_empty() {
            return Err(method_error(CalendarError::Interrupted));
        }
        let (read, now) = (items.len(), Timestamp::now());
        let mut opened = Vec::with_capacity(read);
        // Les adresses d'un agenda sont partagées par ses événements
        let mut readers: HashMap<String, Reader> = HashMap::new();
        for (asked, item) in page.iter().zip(items) {
            let mut places = found.calendars.iter();
            let place = places.find(|one| item.collection.as_ref() == Some(&one.id));
            // D'un autre compte, ou autre chose qu'un événement : inconnu
            let place = place.filter(|one| self.held(&one.id).is_some());
            let is_event = item
                .object
                .as_ref()
                .is_some_and(|one| one.component == EVENT);
            let Some(place) = place.filter(|_| is_event) else {
                not_found.extend(asked.ids.iter().map(|(id, _)| id.clone()));
                continue;
            };
            let draft = item.object.as_ref().and_then(|one| one.draft) == Some(true);
            let reader = readers.entry(place.id.to_sql());
            let reader = reader.or_insert_with(|| reader_of(place, own)).clone();
            let setting = Setting {
                owner: reader.owner.clone(),
                reader,
                zone: zone.clone(),
                draft,
                now,
            };
            opened.push(
                self.open_event(asked, item, setting, key(&place.id)?)
                    .await?,
            );
        }
        Ok((opened, read))
    }

    async fn open_event(
        &self,
        asked: &Asked,
        item: FoundEvent,
        setting: Setting,
        calendar: Id,
    ) -> Result<Opened, MethodError> {
        let (bodies, tenant) = (&self.opened.calendars.bodies, &self.opened.person.tenant);
        let sealed = item.content.zip(item.sealed_key);
        let (content, sealed_key) = sealed.ok_or_else(|| unreadable("texte d'un événement"))?;
        let text = bodies.open(tenant, &asked.object, &content, &sealed_key);
        let text = text.await.map_err(method_error)?;
        let personal = match item.personal {
            Some(own) => {
                let opened = bodies.open(tenant, &own.id, &own.content, &own.sealed_key);
                Some(opened.await.map_err(method_error)?)
            }
            None => None,
        };
        Ok(Opened {
            ids: asked.ids.clone(),
            id: key(&asked.object)?,
            calendar,
            text,
            personal,
            setting,
        })
    }

    pub(super) async fn event_changes(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let arguments = ChangesArguments::read(&mut fields)?;
        let arguments = fields.arguments(Some(arguments))?;
        let unknown = || MethodError::from(MethodErrorKind::CannotCalculateChanges);
        let mut state = ItemsState::read(&arguments.since_state).ok_or_else(unknown)?;
        let mut response = ChangesResponse {
            account_id: self.account.id.clone(),
            new_state: arguments.since_state.clone(),
            old_state: arguments.since_state,
            has_more_changes: false,
            created: Vec::new(),
            updated: Vec::new(),
            destroyed: Vec::new(),
            updated_properties: UpdatedProperties::NotApplicable,
        };
        // Numéros lus à l'ouverture du compte, droits compris : rien n'a avancé depuis
        let now = self.event_state();
        if state == now {
            return json_of(&response);
        }
        // État d'un autre compte
        if state.personal.is_some() != now.personal.is_some() {
            return Err(unknown());
        }
        let calendars = self.account.calendars.iter();
        let names: BTreeMap<String, &CalendarRecordId> =
            calendars.map(|one| (mark_of(one), &one.id)).collect();
        // Agenda supprimé, fermé, d'une autre époque ou autrement ouvert : ses événements ne se disent
        // plus un à un
        if state.marks.keys().any(|mark| !names.contains_key(mark)) {
            return Err(unknown());
        }
        let (mut known, mut initial) = (Vec::new(), Vec::new());
        for (mark, id) in &names {
            match state.marks.get(mark) {
                Some(Received { since, base }) => known.push(CalendarMark {
                    id: (*id).clone(),
                    since: *since,
                    base: *base,
                }),
                None => initial.push((*id).clone()),
            }
        }
        let limit = arguments.max_changes.map_or(DEFAULT_CHANGES, |max| {
            i64::try_from(max).map_or(MAX_CHANGES, |max| max.min(MAX_CHANGES))
        });
        meter.take(CHANGE_BYTES * limit.unsigned_abs())?;
        let params = AccountChangesParams {
            calendars: known,
            initial,
            personal: state.personal,
            limit: Some(limit),
            person: Some(self.opened.person.named()),
        };
        let changes = self.opened.calendars.store.account_changes(params).await;
        let changes = changes.map_err(|error| {
            if error.is_business_code("CALENDAR_NOT_FOUND") {
                return unknown();
            }
            method_error(error)
        })?;
        for (mark, id) in names {
            let received = state.marks.entry(mark).or_insert(Received::at(0));
            if let Some(reached) = changes.reached.iter().find(|one| one.id == *id) {
                received.since = reached.seq;
            }
            if !changes.more {
                received.base = received.since;
            }
        }
        state.personal = state.personal.map(|_| changes.personal);
        let AccountChanges {
            created,
            updated,
            destroyed,
            ..
        } = &changes;
        let ids = |events: &[EventRef]| -> Result<Vec<Id>, MethodError> {
            events.iter().map(changed_id).collect()
        };
        response.created = ids(created)?;
        response.updated = ids(updated)?;
        response.destroyed = ids(destroyed)?;
        response.new_state = state.write();
        response.has_more_changes = changes.more;
        json_of(&response)
    }
}

/// Marque d'un agenda. Ce qu'une personne voit des événements dépend aussi de son droit d'y écrire : en
/// changer les rend tous à relire.
fn mark_of(calendar: &AccountCalendar) -> String {
    let writes = if calendar.level.writes() { "w" } else { "r" };
    mark(&[&calendar.id.to_sql(), &calendar.epoch, writes])
}

/// Date facultative, à la seconde ou plus fine.
fn date(fields: &mut Fields, name: &str) -> Option<Timestamp> {
    let date = fields.nullable::<UtcDate>(name)?.get();
    let rest = i32::try_from(date.nanosecond()).ok();
    let at = rest.and_then(|rest| Timestamp::new(date.unix_timestamp(), rest).ok());
    if at.is_none() {
        fields.reject(name);
    }
    at
}

/// Argument `timeZone` : un nom de la base IANA, `Etc/UTC` par défaut.
pub(super) fn zone(fields: &mut Fields) -> Zone {
    let Some(name) = fields.value::<String>("timeZone") else {
        return Zone::Utc;
    };
    Zone::iana(&name).unwrap_or_else(|| {
        fields.reject("timeZone");
        Zone::Utc
    })
}

fn is_known(property: &str) -> bool {
    OWN.contains(&property) || is_event_property(property)
}

/// Ce que la personne voit d'un agenda.
fn reader_of(place: &FoundCalendar, own: &Arc<[Address]>) -> Reader {
    let mut reader = Reader {
        level: place.level,
        own: own.clone(),
        owner: addresses(&place.addresses).into(),
    };
    if reader.is_owner() {
        reader.owner = own.clone();
    }
    reader
}

/// Dates demandées, par événement, dans l'ordre de la demande.
fn grouped(ids: Vec<Id>, not_found: &mut Vec<Id>) -> Vec<Asked> {
    let mut all: Vec<Asked> = Vec::new();
    let mut ranks: HashMap<String, usize> = HashMap::new();
    for id in ids {
        let Some((object, instance)) = named(&id) else {
            not_found.push(id);
            continue;
        };
        let rank = *ranks.entry(object.to_sql()).or_insert(all.len());
        match all.get_mut(rank) {
            Some(asked) => asked.ids.push((id, instance)),
            None => all.push(Asked {
                object,
                ids: vec![(id, instance)],
            }),
        }
    }
    all
}

/// Partage ces événements et leurs dates en groupes de [`CONVERTED_BYTES`] au plus.
fn groups(opened: Vec<Opened>) -> Vec<Vec<Job>> {
    let mut all: Vec<Vec<Job>> = Vec::new();
    let mut bytes = u64::MAX;
    for one in opened {
        let one = Arc::new(one);
        let single = one.weight(1) - one.weight(0);
        let room = CONVERTED_BYTES.saturating_sub(one.weight(0)) / single;
        let most = usize::try_from(room).unwrap_or(usize::MAX).max(1);
        let mut start = 0;
        while start < one.ids.len() {
            let end = one.ids.len().min(start + most);
            let weight = one.weight(end - start);
            let job = (one.clone(), start..end);
            bytes = bytes.saturating_add(weight);
            match all.last_mut().filter(|_| bytes <= CONVERTED_BYTES) {
                Some(group) => group.push(job),
                None => {
                    all.push(vec![job]);
                    bytes = weight;
                }
            }
            start = end;
        }
    }
    all
}

fn convert(jobs: &[Job], wanted: &Wanted, budget: Budget) -> Converted {
    let mut done = Converted {
        found: Vec::new(),
        missing: Vec::new(),
        unreadable: 0,
        budget,
    };
    for (one, dates) in jobs {
        let ids = &one.ids[dates.clone()];
        let looks = looks(one, ids, wanted, &mut done.budget);
        if done.budget.is_exhausted() {
            return done;
        }
        let Some(looks) = looks else {
            done.unreadable += 1;
            done.missing.extend(ids.iter().map(|(id, _)| id.clone()));
            continue;
        };
        for ((id, _), look) in ids.iter().zip(looks) {
            match look {
                Some(look) => done.found.push(rendered(look, one, id, wanted)),
                None => done.missing.push(id.clone()),
            }
        }
    }
    done
}

/// Ce que la personne voit de ces dates, réduit comme le client le veut ; `None` : texte illisible.
fn looks(
    one: &Opened,
    ids: &[(Id, Option<RecurrenceKey>)],
    wanted: &Wanted,
    budget: &mut Budget,
) -> Option<Vec<Option<Look>>> {
    let personal = match &one.personal {
        Some(own) => Personal::parse(own)?,
        None => Personal::default(),
    };
    let kept = Kept {
        calendar: parsed(&one.text)?,
        personal,
    };
    let keys: Vec<_> = ids.iter().map(|(_, key)| *key).collect();
    let with_icalendar = wanted.asks("iCalendar");
    let mut looks = look_at(&kept, &keys, &one.setting, with_icalendar, budget).ok()?;
    if wanted.reduce_participants {
        let (reader, limits) = (&one.setting.reader, JsonLimits::default());
        let reduce = |object: &mut Object| reader.keep_concerned(object);
        for look in looks.iter_mut().flatten() {
            look.event = restrict(&look.event, reduce, &limits, budget).ok()?;
        }
    }
    Some(looks)
}

/// Objet rendu.
fn rendered(look: Look, one: &Opened, id: &Id, wanted: &Wanted) -> Value {
    let Look {
        mut event,
        is_origin,
        is_date,
    } = look;
    if wanted.from.is_some() || wanted.until.is_some() {
        keep_dates(&mut event, &wanted.zone, wanted.from, wanted.until);
    }
    // Sur demande seulement
    if INSTANTS.iter().any(|name| wanted.asks(name)) {
        if let Some((start, end)) = instants(&event, &wanted.zone) {
            event.insert(INSTANTS[0].into(), start.into());
            event.insert(INSTANTS[1].into(), end.into());
        }
    }
    let base = is_date.then_some(&one.id);
    event.insert("id".into(), json!(id));
    event.insert("baseEventId".into(), json!(base));
    event.insert("calendarIds".into(), json!({ one.calendar.as_str(): true }));
    event.insert("isOrigin".into(), is_origin.into());
    event.insert("isDraft".into(), one.setting.draft.into());
    event.entry("useDefaultAlerts").or_insert(false.into());
    if let Some(asked) = &wanted.properties {
        event.retain(|name, _| name == "id" || asked.contains(name));
        if is_date {
            for name in ["recurrenceRule", OVERRIDES] {
                if asked.contains(name) {
                    event.insert(name.into(), Value::Null);
                }
            }
        }
    }
    Value::Object(event)
}
