// SPDX-License-Identifier: AGPL-3.0-only

//! Du JSON reçu au texte à ranger (§5.9 de `draft-ietf-jmap-calendars`), sans base ni réseau.
//!
//! Chaque modification s'applique à ce que la personne voit. Ce qui est à elle seule en est ensuite
//! séparé : le reste, avec les valeurs du propriétaire, retourne dans le texte.

use super::{
    personal::{is_personal, Personal, OVERRIDES},
    seen::{known, said_at, seen, Target},
    Change, EventChange, EventError,
};
use crate::view::Reader;
use jiff::Timestamp;
use lyxal_dav::{
    ical::Calendar,
    jscalendar::{has_icalendar, set_instants, write_event, EventView, RecurrenceKey},
    json::{apply_patch, JsonLimits, Object, ReadOptions, WriteOptions},
    tz::{Zone, ZoneResolver},
    Address, Budget, Limits,
};
use serde_json::{json, Value};
use std::sync::Arc;
use uuid::Uuid;

/// Version de JSCalendar que dit un événement neuf.
const VERSION: &str = "2.0";
/// Ce que le serveur seul dit d'un événement.
const SERVER: [&str; 6] = [
    "baseEventId",
    "calendarIds",
    "iCalendar",
    "id",
    "isOrigin",
    "method",
];
/// Ce qu'une occurrence ne peut pas dire autrement (§5.9).
const NEVER_BY_DATE: [&str; 11] = [
    "baseEventId",
    "calendarIds",
    "hideAttendees",
    "iCalendar",
    "id",
    "isDraft",
    "isOrigin",
    "mayInviteOthers",
    "mayInviteSelf",
    "utcEnd",
    "utcStart",
];
/// Invitations que les invités lancent : non offertes.
const OPEN_INVITATIONS: [&str; 3] = ["hideAttendees", "mayInviteOthers", "mayInviteSelf"];
const DRAFT: &str = "isDraft";
const ALERTS: &str = "alerts";
const ACKNOWLEDGED: &str = "acknowledged";
const ORGANIZER: &str = "organizerCalendarAddress";

type Result<T> = std::result::Result<T, EventError>;

/// Qui écrit, et où.
#[derive(Debug, Clone)]
pub(crate) struct Setting {
    pub(crate) reader: Reader,
    /// Adresses du propriétaire, la principale d'abord.
    pub(crate) owner: Arc<[Address]>,
    /// Fuseau de l'agenda.
    pub(crate) zone: Zone,
    /// L'événement est un brouillon.
    pub(crate) draft: bool,
    pub(crate) now: Timestamp,
}

/// Événement rangé, et ce que la personne y a posé.
#[derive(Clone)]
pub(crate) struct Kept {
    pub(crate) calendar: Calendar,
    pub(crate) personal: Personal,
}

/// Événement neuf.
#[derive(Clone)]
pub(super) struct Made {
    pub(super) event: Object,
    pub(super) draft: bool,
    pub(super) personal: Personal,
}

/// Suites de modifications.
pub(super) struct Applied {
    pub(super) kept: Kept,
    /// Le texte change.
    pub(super) text: bool,
    /// Les valeurs de la personne changent.
    pub(super) personal: bool,
    /// Ce n'est plus un brouillon.
    pub(super) published: bool,
    /// Plus rien ne reste.
    pub(super) empty: bool,
}

struct Opened<'a> {
    view: EventView<'a>,
    zones: ZoneResolver<'a>,
}

impl<'a> Opened<'a> {
    fn new(calendar: &'a Calendar, setting: &Setting, budget: &mut Budget) -> Result<Self> {
        let zones = ZoneResolver::for_calendar(calendar, &setting.zone);
        let view = EventView::read(calendar, &zones, budget, &ReadOptions::default())?.value;
        Ok(Self { view, zones })
    }

    fn find(&self, key: Option<RecurrenceKey>) -> Option<Target> {
        let rank = |wanted| {
            let mut objects = self.view.objects().iter();
            objects.position(|one| one.instance() == wanted)
        };
        match key {
            None => rank(None).map(Target::Whole),
            Some(key) => rank(Some(key))
                .map(Target::Whole)
                .or_else(|| Some(Target::Date(rank(None)?, key))),
        }
    }

    /// L'événement entier ; `None` : la série n'a pas cette date.
    fn full(&self, target: Target, budget: &mut Budget) -> Result<Option<Object>> {
        match target {
            Target::Whole(rank) => {
                let object = self.view.objects().get(rank);
                Ok(object.map(|one| one.public_object()))
            }
            Target::Date(rank, key) => {
                let found = self
                    .view
                    .occurrences_at(rank, &[key], &self.zones, budget)?;
                Ok(found.into_iter().next().flatten())
            }
        }
    }

    fn known(
        &self,
        rank: usize,
        keys: &[RecurrenceKey],
        budget: &mut Budget,
    ) -> Result<Vec<RecurrenceKey>> {
        Ok(known(&self.view, &self.zones, (rank, keys), budget)?)
    }

    /// Ce que la personne voit de `full` ; `None` : rien.
    fn seen(
        &self,
        target: Target,
        full: &Object,
        personal: &Personal,
        setting: &Setting,
        budget: &mut Budget,
    ) -> Result<Option<Object>> {
        let person = (&setting.reader, personal);
        let seen = seen(&self.view, &self.zones, (target, full), person, budget);
        Ok(seen?)
    }
}

/// Événement, ou occurrence, tel que la personne le voit.
pub(crate) struct Look {
    pub(crate) event: Object,
    /// `isOrigin` : le même pour tous ceux qui lisent l'agenda.
    pub(crate) is_origin: bool,
    /// Une date d'une série, et non un événement rangé.
    pub(crate) is_date: bool,
}

/// Ce que la personne voit de ces dates, dans leur ordre ; `None` : pas de telle date, ou rien à voir.
/// Le texte n'est lu qu'une fois. `with_icalendar` : pour le propriétaire seul, ce que JSCalendar ne
/// sait pas dire, sauf d'une date d'une série.
pub(crate) fn look(
    kept: &Kept,
    keys: &[Option<RecurrenceKey>],
    setting: &Setting,
    with_icalendar: bool,
    budget: &mut Budget,
) -> Result<Vec<Option<Look>>> {
    let opened = Opened::new(&kept.calendar, setting, budget)?;
    let targets: Vec<_> = keys.iter().map(|key| opened.find(*key)).collect();
    let mut dates = Vec::new();
    for target in targets.iter().flatten() {
        if let Target::Date(rank, key) = target {
            dates.push((*rank, *key));
        }
    }
    // Une date ne se cherche que dans la série : un seul rang
    let rank = dates.first().map_or(0, |(rank, _)| *rank);
    let dates: Vec<_> = dates.into_iter().map(|(_, key)| key).collect();
    let found = match dates.as_slice() {
        [] => Vec::new(),
        dates => opened
            .view
            .occurrences_at(rank, dates, &opened.zones, budget)?,
    };
    let mut found = found.into_iter();
    let with_icalendar = with_icalendar && setting.reader.is_owner();
    let looks = targets.into_iter().map(|target| {
        let Some(target) = target else {
            return Ok(None);
        };
        let is_date = matches!(target, Target::Date(..));
        let full = match target {
            Target::Date(..) => found.next().flatten(),
            Target::Whole(rank) if with_icalendar => {
                let object = opened.view.objects().get(rank);
                object.map(|one| one.object().clone())
            }
            Target::Whole(_) => opened.full(target, budget)?,
        };
        let Some(full) = full else {
            return Ok(None);
        };
        let seen = opened.seen(target, &full, &kept.personal, setting, budget)?;
        Ok(seen.map(|event| Look {
            event,
            is_origin: is_origin(&full, &setting.owner),
            is_date,
        }))
    });
    looks.collect()
}

/// Dates reçues sans leur série que cet objet porte, s'il ne porte rien d'autre.
pub(super) fn instances(
    calendar: &Calendar,
    setting: &Setting,
    budget: &mut Budget,
) -> Result<Vec<RecurrenceKey>> {
    let opened = Opened::new(calendar, setting, budget)?;
    let keys = opened.view.objects().iter().map(|one| one.instance());
    Ok(keys.collect::<Option<_>>().unwrap_or_default())
}

/// Complète un événement reçu à la création.
pub(super) fn make(mut event: Object, setting: &Setting, budget: &mut Budget) -> Result<Made> {
    // Nul à la création : absent
    event.retain(|_, value| !value.is_null());
    if event.get("@type").is_some_and(|kind| kind != "Event") {
        return Err(EventError::invalid("@type"));
    }
    let draft = match event.remove(DRAFT) {
        None => false,
        Some(Value::Bool(draft)) => draft,
        Some(_) => return Err(EventError::invalid(DRAFT)),
    };
    let given: Vec<String> = event.keys().cloned().collect();
    check_given(given.iter().map(String::as_str), &event)?;
    set_instants(&mut event, &setting.zone)?;
    event.insert("@type".into(), "Event".into());
    event.entry("version").or_insert_with(|| VERSION.into());
    event
        .entry("uid")
        .or_insert_with(|| Uuid::new_v4().to_string().into());
    let now = utc(setting.now);
    event.entry("created").or_insert_with(|| now.clone().into());
    check_wanted(&event, setting)?;
    organize(&mut event, setting)?;
    if is_origin(&event, &setting.owner) {
        let created = event.get("created").and_then(Value::as_str);
        if created.is_some_and(|created| created > now.as_str()) {
            event.insert("created".into(), now.clone().into());
        }
        event.insert("updated".into(), now.into());
    } else if !event.contains_key("updated") {
        // Seule l'origine de l'événement le date
        return Err(EventError::invalid("updated"));
    }
    let personal = match setting.reader.is_owner() {
        true => Personal::default(),
        false => Personal {
            updated: Some(utc(setting.now)),
            ..Personal::split(&mut event)
        },
    };
    personal.check(budget)?;
    Ok(Made {
        event,
        draft,
        personal,
    })
}

impl Made {
    /// Agenda de ce seul événement.
    pub(super) fn text(&self, budget: &mut Budget) -> Result<String> {
        Ok(write_event(&self.event, &WriteOptions::default(), budget)?)
    }

    /// Ajoute cette date à celles, reçues sans leur série, d'un objet du même `UID`.
    pub(super) fn join(
        &self,
        calendar: &Calendar,
        setting: &Setting,
        budget: &mut Budget,
    ) -> Result<Calendar> {
        let opened = Opened::new(calendar, setting, budget)?;
        let differs = |one: &Object| privacy(one) != privacy(&self.event);
        let mut others = opened.view.objects().iter();
        if others.any(|one| differs(one.object())) {
            return Err(EventError::invalid("privacy"));
        }
        Ok(opened.view.add_instance(&self.event, budget)?)
    }

    pub(super) fn instance(&self) -> Option<RecurrenceKey> {
        let origin = self.event.get("recurrenceId").and_then(Value::as_str);
        origin.and_then(RecurrenceKey::from_local)
    }
}

/// Applique des modifications, toutes ou aucune.
pub(super) fn apply(
    kept: Kept,
    changes: &[EventChange],
    setting: &Setting,
    budget: &mut Budget,
) -> Result<Applied> {
    let mut state = Applied {
        kept,
        text: false,
        personal: false,
        published: false,
        empty: false,
    };
    let mut dates = Vec::new();
    for EventChange { instance, change } in changes {
        // Une date reçue sans sa série change le texte, donc le rang des suivantes
        let calendar = state.kept.calendar.clone();
        let opened = Opened::new(&calendar, setting, budget)?;
        match opened.find(*instance).ok_or(EventError::NotFound)? {
            Target::Date(rank, key) => dates.push((rank, key, change)),
            target => state.change(&opened, target, change, setting, budget)?,
        }
        if state.empty {
            return Ok(state);
        }
    }
    if let Some((rank, ..)) = dates.first() {
        state.change_dates(*rank, &dates, setting, budget)?;
    }
    if state.text {
        let opened = Opened::new(&state.kept.calendar, setting, budget)?;
        let mut objects = opened
            .view
            .objects()
            .iter()
            .map(|one| privacy(one.object()));
        let first = objects.next();
        // Un même `uid` n'a qu'une confidentialité (§1.4.1)
        if objects.any(|one| Some(one) != first) {
            return Err(EventError::invalid("privacy"));
        }
    }
    if state.personal {
        state.kept.personal.updated = Some(utc(setting.now));
        state.kept.personal.check(budget)?;
    }
    Ok(state)
}

/// Événement tel que la personne le voulait, une fois séparé.
struct Split {
    common: Object,
    is_common: bool,
    personal: Personal,
    is_personal: bool,
}

impl Applied {
    /// Un événement, une série, ou une date reçue sans la sienne.
    fn change(
        &mut self,
        opened: &Opened<'_>,
        target: Target,
        change: &Change,
        setting: &Setting,
        budget: &mut Budget,
    ) -> Result<()> {
        let Target::Whole(rank) = target else {
            return Err(EventError::NotFound);
        };
        let object = opened.view.objects().get(rank);
        let instance = object.and_then(|object| object.instance());
        let patch = match change {
            Change::Patch(patch) => patch,
            Change::Destroy => {
                if !setting.reader.level.writes() {
                    return Err(EventError::Forbidden);
                }
                self.text = true;
                self.empty = opened.view.objects().len() == 1;
                if !self.empty {
                    let edits = opened.view.remove_instance(rank)?;
                    self.edit(edits)?;
                    let own = instance.and_then(|key| {
                        let dates = &mut self.kept.personal.dates;
                        dates.remove(&key.local())
                    });
                    self.personal |= own.is_some();
                }
                return Ok(());
            }
        };
        let full = opened.full(target, budget)?.ok_or(EventError::NotFound)?;
        let seen = opened.seen(target, &full, &self.kept.personal, setting, budget)?;
        let seen = seen.ok_or(EventError::NotFound)?;
        let mut patch = patch.clone();
        match patch.remove(DRAFT) {
            Some(Value::Bool(false) | Value::Null) if setting.draft => {
                if !setting.reader.level.writes() {
                    return Err(EventError::Forbidden);
                }
                self.published = true;
            }
            Some(Value::Bool(true)) if setting.draft => {}
            None | Some(Value::Bool(false) | Value::Null) => {}
            // Un événement ne redevient pas brouillon (§5.1)
            Some(_) => return Err(EventError::invalid(DRAFT)),
        }
        let patch = &patch;
        let wanted = patched(&seen, patch, setting)?;
        let mut split = split(&seen, wanted, setting);
        if !setting.reader.is_owner() {
            self.settle_dates(opened, rank, (&seen, &mut split), budget)?;
        }
        if split.is_personal {
            match instance {
                // Les autres dates reçues sans leur série ont les leurs
                Some(key) => self.kept.personal.set_at(key, &split.personal.base),
                None => self.kept.personal = split.personal,
            }
            self.personal = true;
        }
        if !split.is_common {
            // Ses rappels sont dans le texte de son propre agenda
            if setting.reader.is_owner() && split.common != seen {
                self.edit(opened.view.edits(rank, &split.common, budget)?)?;
                self.text = true;
            }
            return Ok(());
        }
        if !setting.reader.level.writes() {
            return Err(EventError::Forbidden);
        }
        let mut wanted = split.common;
        if !setting.reader.is_owner() {
            give_back(&full, &mut wanted);
        }
        date(&full, &mut wanted, patch.contains_key("sequence"), setting);
        self.edit(opened.view.edits(rank, &wanted, budget)?)?;
        self.text = true;
        Ok(())
    }

    /// Une date qui n'a plus rien de commun n'est plus une exception, sauf si elle ajoute une date.
    fn settle_dates(
        &mut self,
        opened: &Opened<'_>,
        rank: usize,
        (seen, split): (&Object, &mut Split),
        budget: &mut Budget,
    ) -> Result<()> {
        let Some(Value::Object(patches)) = split.common.get_mut(OVERRIDES) else {
            return Ok(());
        };
        let empty = patches.iter().filter(|(key, patch)| {
            let is_empty = patch.as_object().is_some_and(Object::is_empty);
            let old = said_at(seen, key).and_then(Value::as_object);
            // Déjà là parce que la personne y a posé quelque chose
            is_empty && old.is_none_or(|old| old.keys().all(|path| is_personal(path)))
        });
        let empty = empty.filter_map(|(key, _)| RecurrenceKey::from_local(key));
        let empty: Vec<_> = empty.collect();
        let object = opened.view.objects().get(rank);
        for key in opened.known(rank, &empty, budget)? {
            let key = key.local();
            // Une exception vide du texte y reste
            if object.is_none_or(|one| said_at(one.object(), &key).is_none()) {
                patches.remove(&key);
            }
        }
        let was_there = seen.contains_key(OVERRIDES);
        if patches.is_empty() && !was_there {
            split.common.remove(OVERRIDES);
        }
        let mut before = seen.clone();
        Personal::split(&mut before);
        if let Some(Value::Object(patches)) = before.get_mut(OVERRIDES) {
            patches.retain(|key, patch| {
                patch.as_object().is_some_and(|patch| !patch.is_empty())
                    || object.is_some_and(|one| said_at(one.object(), key).is_some())
            });
        }
        split.is_common = !same(&before, &split.common);
        Ok(())
    }

    /// Des dates d'une même série.
    fn change_dates(
        &mut self,
        rank: usize,
        dates: &[(usize, RecurrenceKey, &Change)],
        setting: &Setting,
        budget: &mut Budget,
    ) -> Result<()> {
        let calendar = self.kept.calendar.clone();
        let opened = Opened::new(&calendar, setting, budget)?;
        let is_owner = setting.reader.is_owner();
        let mut wanted: Vec<(RecurrenceKey, Option<Object>)> = Vec::new();
        // Rappels qui vont à la série (§6.2)
        let mut dismissed = Object::new();
        let object = opened.view.objects().get(rank);
        let object = object.ok_or(EventError::NotFound)?.object();
        for (_, key, change) in dates {
            let target = Target::Date(rank, *key);
            let full = opened.full(target, budget)?.ok_or(EventError::NotFound)?;
            let patch = match change {
                Change::Destroy if !setting.reader.level.writes() => {
                    return Err(EventError::Forbidden);
                }
                Change::Destroy => {
                    wanted.push((*key, None));
                    continue;
                }
                Change::Patch(patch) => patch,
            };
            let seen = opened.seen(target, &full, &self.kept.personal, setting, budget)?;
            let seen = seen.ok_or(EventError::NotFound)?;
            let mut one = patched(&seen, patch, setting)?;
            let said = match is_owner {
                true => said_at(object, &key.local()),
                false => self.kept.personal.dates.get(&key.local()),
            };
            let said = said.and_then(Value::as_object);
            dismiss(&seen, &mut one, said, &mut dismissed);
            let split = split(&seen, one, setting);
            if split.is_personal {
                self.kept.personal.set_at(*key, &split.personal.base);
                self.personal = true;
            }
            if split.is_common && !setting.reader.level.writes() {
                return Err(EventError::Forbidden);
            }
            let mut common = split.common;
            if !is_owner {
                give_back(&full, &mut common);
            }
            if split.is_common || (is_owner && common != seen) {
                // Seule la série est datée, chez son origine
                for name in ["updated", "sequence"] {
                    restore(&full, &mut common, name);
                }
                wanted.push((*key, Some(common)));
            }
        }
        if !is_owner && !dismissed.is_empty() {
            merge_alerts(&mut self.kept.personal.base, &dismissed);
            self.personal = true;
        }
        let own = if is_owner { dismissed } else { Object::new() };
        if wanted.is_empty() && own.is_empty() {
            return Ok(());
        }
        let changes: Vec<_> = wanted
            .iter()
            .map(|(key, one)| (*key, one.as_ref()))
            .collect();
        let zones = &opened.zones;
        let mut series = opened
            .view
            .with_occurrences(rank, &changes, zones, budget)?;
        merge_alerts(&mut series, &own);
        let old = object.clone();
        let mut common = (old.clone(), series.clone());
        Personal::split(&mut common.0);
        Personal::split(&mut common.1);
        if common.0 != common.1 {
            date(&old, &mut series, false, setting);
        }
        self.edit(opened.view.edits(rank, &series, budget)?)?;
        self.text = true;
        Ok(())
    }

    fn edit(&mut self, edits: Vec<lyxal_dav::text::Edit>) -> Result<()> {
        if edits.is_empty() {
            return Ok(());
        }
        let edited = self.kept.calendar.apply(edits, &Limits::default());
        self.kept.calendar = edited.map_err(lyxal_dav::json::ConvertError::from)?.value;
        Ok(())
    }
}

/// Applique un patch à ce que la personne voit.
fn patched(seen: &Object, patch: &Object, setting: &Setting) -> Result<Object> {
    let mut wanted = seen.clone();
    apply_patch(&mut wanted, patch, &JsonLimits::default())?;
    let paths = patch.keys().map(|path| first(path));
    if paths.clone().any(|name| name == DRAFT) {
        return Err(EventError::invalid(DRAFT));
    }
    check_given(paths, &wanted)?;
    set_instants(&mut wanted, &setting.zone)?;
    for name in ["@type", "uid", "recurrenceId", "recurrenceIdTimeZone"] {
        if wanted.get(name) != seen.get(name) {
            return Err(EventError::invalid(name));
        }
    }
    check_wanted(&wanted, setting)?;
    let had_people = has_people(seen);
    if !had_people {
        organize(&mut wanted, setting)?;
    }
    Ok(wanted)
}

/// `given` : propriétés que le client a écrites.
fn check_given<'g>(given: impl Iterator<Item = &'g str>, wanted: &Object) -> Result<()> {
    let given: Vec<&str> = given.collect();
    if let Some(name) = given.iter().find(|name| SERVER.contains(name)) {
        return Err(EventError::invalid(name));
    }
    for (utc, local) in [("utcStart", "start"), ("utcEnd", "duration")] {
        let is_set = wanted.get(utc).is_some_and(|value| !value.is_null());
        if is_set && given.contains(&local) {
            return Err(EventError::invalid(utc));
        }
    }
    let dates = wanted.get(OVERRIDES).and_then(Value::as_object);
    let paths = dates.into_iter().flat_map(|dates| dates.values());
    let paths = paths.filter_map(Value::as_object).flat_map(Object::keys);
    for path in paths {
        if NEVER_BY_DATE.contains(&first(path)) {
            return Err(EventError::invalid(OVERRIDES));
        }
    }
    Ok(())
}

fn check_wanted(wanted: &Object, setting: &Setting) -> Result<()> {
    if has_icalendar(wanted) {
        return Err(EventError::invalid("iCalendar"));
    }
    let says = |name: &&&str| wanted.get(**name) == Some(&Value::Bool(true));
    if let Some(name) = OPEN_INVITATIONS.iter().find(says) {
        return Err(EventError::invalid(name));
    }
    let public = |one: &Object| one.get("privacy").is_none_or(|said| said == "public");
    let dates = wanted.get(OVERRIDES).and_then(Value::as_object);
    let mut dates = dates.into_iter().flat_map(|dates| dates.values());
    // Seul le propriétaire cache un événement
    let is_public = public(wanted) && dates.all(|one| one.as_object().is_none_or(public));
    if !setting.reader.is_owner() && !is_public {
        return Err(EventError::invalid("privacy"));
    }
    Ok(())
}

fn first(path: &str) -> &str {
    path.split('/').next().unwrap_or_default()
}

fn split(seen: &Object, mut wanted: Object, setting: &Setting) -> Split {
    let mut before = seen.clone();
    let old = Personal::split(&mut before);
    if setting.reader.is_owner() {
        // Les siennes sont dans le texte
        let mut common = wanted.clone();
        Personal::split(&mut common);
        return Split {
            is_common: !same(&before, &common),
            common: wanted,
            personal: Personal::default(),
            is_personal: false,
        };
    }
    let personal = Personal::split(&mut wanted);
    Split {
        is_common: !same(&before, &wanted),
        is_personal: old != personal,
        common: wanted,
        personal,
    }
}

/// Mêmes événements, à la date de modification près : elle ne change pas seule.
fn same(one: &Object, other: &Object) -> bool {
    let fields = |object: &Object| object.iter().filter(|(name, _)| *name != "updated").count();
    let is_in =
        |(name, value): (&String, &Value)| name == "updated" || other.get(name) == Some(value);
    fields(one) == fields(other) && one.iter().all(is_in)
}

/// Remet dans l'événement les valeurs du propriétaire, que la personne n'a pas vues.
fn give_back(full: &Object, wanted: &mut Object) {
    let mut owner = full.clone();
    let owner = Personal {
        updated: None,
        ..Personal::split(&mut owner)
    };
    owner.join(wanted, |_| false);
    // Vu, `updated` pouvait être celui de la personne
    restore(full, wanted, "updated");
}

fn restore(full: &Object, wanted: &mut Object, name: &str) {
    match full.get(name) {
        Some(value) => wanted.insert(name.into(), value.clone()),
        None => wanted.remove(name),
    };
}

/// Date une modification, si l'événement vient d'ici.
fn date(old: &Object, wanted: &mut Object, is_given: bool, setting: &Setting) {
    if !is_origin(wanted, &setting.owner) {
        return;
    }
    wanted.insert("updated".into(), utc(setting.now).into());
    let sequence = |object: &Object| object.get("sequence").and_then(Value::as_u64).unwrap_or(0);
    let known = sequence(old);
    if !(is_given && sequence(wanted) > known) {
        wanted.insert("sequence".into(), known.saturating_add(1).into());
    }
}

/// Sans organisateur, ou organisé par le propriétaire de l'agenda.
pub(super) fn is_origin(event: &Object, owner: &[Address]) -> bool {
    let organizer = event.get(ORGANIZER).and_then(Value::as_str);
    organizer.is_none_or(|one| Address::from_mailto(one).is_some_and(|one| owner.contains(&one)))
}

fn has_people(event: &Object) -> bool {
    let people = event.get("participants").and_then(Value::as_object);
    people.is_some_and(|people| !people.is_empty())
}

/// Des participants ont besoin d'un organisateur : le propriétaire de l'agenda.
fn organize(event: &mut Object, setting: &Setting) -> Result<()> {
    if !has_people(event) || event.contains_key(ORGANIZER) {
        return Ok(());
    }
    let address = setting.owner.first();
    let address = address.ok_or_else(|| EventError::invalid("participants"))?;
    event.insert(
        ORGANIZER.into(),
        format!("mailto:{}", address.as_str()).into(),
    );
    Ok(())
}

fn privacy(event: &Object) -> &str {
    event
        .get("privacy")
        .and_then(Value::as_str)
        .unwrap_or("public")
}

/// Rappel vu, ou repoussé : c'est la série qui le retient, jamais une exception de plus (§6.2 et
/// §6.3). `said` : ce que l'exception de cette date dit déjà.
fn dismiss(seen: &Object, wanted: &mut Object, said: Option<&Object>, series: &mut Object) {
    let is_said = |id: &str| {
        let mut paths = said.into_iter().flat_map(Object::keys);
        paths.any(|path| {
            let mut path = path.split('/');
            path.next() == Some(ALERTS) && path.next().is_none_or(|one| one == id)
        })
    };
    let Some(Value::Object(alerts)) = wanted.get_mut(ALERTS) else {
        return;
    };
    let mut moved = Vec::new();
    for (id, alert) in alerts.iter_mut().filter(|(id, _)| !is_said(id)) {
        let Some(alert) = alert.as_object_mut() else {
            continue;
        };
        let old = seen.get(ALERTS).and_then(|alerts| alerts.get(id));
        match old.and_then(Value::as_object) {
            None => {
                let related = alert.get("relatedTo").and_then(Value::as_object);
                let mut related = related.into_iter().flat_map(|all| all.values());
                let is_snooze = related.any(|one| one.pointer("/relation/snooze").is_some());
                if is_snooze || alert.contains_key(ACKNOWLEDGED) {
                    series.insert(id.clone(), alert.clone().into());
                    moved.push(id.clone());
                }
            }
            Some(old) if old.get(ACKNOWLEDGED) != alert.get(ACKNOWLEDGED) => {
                let at = alert.get(ACKNOWLEDGED).cloned().unwrap_or(Value::Null);
                series.insert(id.clone(), json!({ACKNOWLEDGED: at}));
                restore(old, alert, ACKNOWLEDGED);
            }
            Some(_) => {}
        }
    }
    moved.iter().for_each(|id| {
        alerts.remove(id);
    });
    if alerts.is_empty() && !seen.contains_key(ALERTS) {
        wanted.remove(ALERTS);
    }
}

/// Pose sur la série les rappels que [`dismiss`] lui rend.
fn merge_alerts(series: &mut Object, dismissed: &Object) {
    if dismissed.is_empty() {
        return;
    }
    let alerts = series.entry(ALERTS).or_insert_with(|| json!({}));
    let Some(alerts) = alerts.as_object_mut() else {
        return;
    };
    for (id, said) in dismissed {
        let known = alerts.get_mut(id).and_then(Value::as_object_mut);
        match (known, said.get(ACKNOWLEDGED)) {
            (Some(known), Some(Value::Null)) => {
                known.remove(ACKNOWLEDGED);
            }
            (Some(known), Some(at)) => {
                known.insert(ACKNOWLEDGED.into(), at.clone());
            }
            (Some(_), None) => {}
            (None, _) => {
                alerts.insert(id.clone(), said.clone());
            }
        }
    }
}

/// Seconde entière, en UTC.
fn utc(at: Timestamp) -> String {
    at.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
}
