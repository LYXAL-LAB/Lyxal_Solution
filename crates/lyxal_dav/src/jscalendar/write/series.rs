// SPDX-License-Identifier: AGPL-3.0-only

//! Dates d'un événement et de ses exceptions.

use super::{
    dates::{self, end_line, form, has_whole_days, local, zone, End, Form, DATES, RULE},
    elements::text,
    plan::Plan,
    render::{with_params, Kind, Result},
    wanted::{hints, Wanted, OVERRIDES},
};
use crate::{
    civil::DAY,
    ical::{Component, Entry, Property, Value},
    jscalendar::{
        draft::find,
        kept::ICALENDAR,
        trace::{SeriesTrace, Trace},
    },
    json::{first_token, ConvertError, JsonLimit, Object},
    recur::{rule::Rule, starts::RuleStarts},
    text::{ContentLine, LineId},
    tz::{time_zone_component, Zone},
    Budget,
};
use serde_json::Value as Json;
use std::collections::{BTreeMap, BTreeSet, HashMap};

const HIDDEN: &str = "SHOW-WITHOUT-TIME";
const EXCLUDED: &str = "excluded";

/// Écriture d'un événement, avec ses exceptions.
pub(super) struct Writer<'w, 'c> {
    pub plan: Plan<'c>,
    pub wanted: &'w Wanted<'w>,
    pub trace: &'w SeriesTrace,
    pub fixed: bool,
    /// Événement neuf : ses dates sont toujours écrites.
    pub new: bool,
    pub budget: &'w mut Budget,
    /// Dates d'exceptions vides que la règle donne déjà : rien ne les écrit.
    pub implied: BTreeSet<String>,
}

fn is_excluded(patch: &Object) -> bool {
    patch.contains_key(EXCLUDED)
}

fn all_same(names: &[&str], one: &Object, two: &Object) -> bool {
    names.iter().all(|name| one.get(*name) == two.get(*name))
}

fn is_time(entry: Option<&Entry>) -> bool {
    let value = entry.and_then(|entry| entry.values().first());
    matches!(value, Some(Value::DateTime(_)))
}

impl<'w> Writer<'w, '_> {
    fn spend(&mut self, units: usize) -> Result<()> {
        if self.budget.spend(units as u64) {
            Ok(())
        } else {
            Err(ConvertError::TooLarge {
                limit: JsonLimit::Work,
            })
        }
    }

    pub fn write(&mut self) -> Result<()> {
        let (old, new) = (self.wanted.old, &self.wanted.new);
        let names = self.wanted.changed();
        self.spend(names.len() + 1)?;
        self.privacy(old, new)?;
        let before = super::wanted::restricted(old, &names);
        let after = super::wanted::restricted(new, &names);
        let main = &self.trace.main;
        self.plan.component(Kind::Event, &before, &after, main)?;

        let moved = !all_same(&DATES, old, new);
        let ruled = old.get(RULE) != new.get(RULE);
        if self.fixed {
            let refused = DATES.iter().find(|name| old.get(**name) != new.get(**name));
            if let Some(name) = refused.or(ruled.then_some(&RULE)) {
                return Err(ConvertError::unwritable(name));
            }
        }
        let Some(component) = self.plan.get(main.id) else {
            return Err(ConvertError::unwritable("start"));
        };
        let has_patches = |object: &Object| Wanted::patches(object).next().is_some();
        let repeats = [old, new]
            .iter()
            .any(|object| object.contains_key(RULE) || has_patches(object));
        if new.contains_key("recurrenceId") && (new.contains_key(RULE) || has_patches(new)) {
            return Err(ConvertError::unwritable(RULE));
        }
        if !(moved || ruled || repeats || self.new) {
            return Ok(());
        }
        if !new.contains_key("start") {
            return if moved || ruled {
                Err(ConvertError::unwritable("start"))
            } else {
                Ok(())
            };
        }
        if self.fixed {
            return self.exceptions(component, &names, None);
        }
        let listed = old.get(OVERRIDES) != new.get(OVERRIDES);
        let line = component.entry(&Property::Dtstart);
        let zone = match text(new, "timeZone") {
            Some(name) => zone(name, None, "timeZone").map(|form| form.zone),
            None => Ok(Zone::Floating),
        };
        let known = line.map(|line| (line, zone.clone().unwrap_or(Zone::Utc)));
        let known = known.map(|(line, zone)| Form::of_line(line, zone));
        if !(moved || ruled || listed || self.new) {
            // Ses exceptions suivent la série, aux mêmes dates.
            let series = Series {
                form: known.unwrap_or_else(dates::floating),
                reformed: false,
                checked: false,
            };
            return self.exceptions(component, &names, Some(&series));
        }
        let kept = kept_zone(line, old, new);
        let form = match &known {
            Some(known) if !moved && !self.new => Form {
                date: known.date && (!repeats || has_whole_dates(new)),
                tzid: kept.map(str::to_string),
                zone: zone?,
            },
            _ => self.master_form(line, old, new, kept, repeats)?,
        };
        let same_zone = old.get("timeZone") == new.get("timeZone");
        let reformed = !same_zone || known.as_ref() != Some(&form);
        if moved || reformed || self.new {
            self.dates(component, main, old, new, &form)?;
        }
        if ruled || (reformed && new.contains_key(RULE)) {
            self.rule(component, old, new, &form)?;
        }
        if repeats {
            let start = old.get("start") != new.get("start");
            let series = Series {
                form,
                reformed,
                checked: start || ruled || reformed,
            };
            self.exceptions(component, &names, Some(&series))?;
        }
        Ok(())
    }

    /// Forme des dates de la série : des jours si toutes ses dates en sont.
    fn master_form(
        &self,
        line: Option<&Entry>,
        old: &Object,
        new: &Object,
        kept: Option<&str>,
        repeats: bool,
    ) -> Result<Form> {
        let hidden = |object: &Object| object.get("showWithoutTime") == Some(&Json::Bool(true));
        let was_hidden = !self.new && is_time(line) && hidden(old);
        let whole = !repeats || has_whole_dates(new);
        form(new, kept, !was_hidden && whole)
    }

    /// Écrit le début, la fin et l'affichage sans heure.
    fn dates(
        &mut self,
        component: &Component,
        trace: &Trace,
        old: &Object,
        new: &Object,
        form: &Form,
    ) -> Result<()> {
        let names = [Property::Dtstart, Property::Dtend, Property::Duration];
        let entries = component.entries().iter();
        let extra = entries.filter(|entry| names.contains(entry.name()));
        for entry in extra {
            if let Some(line) = entry.line().filter(|line| trace.extras.contains(line)) {
                self.plan.drop_line(entry, line);
            }
        }
        let start = text(new, "start").and_then(local);
        let start = start.ok_or_else(|| ConvertError::unwritable("start"))?;
        let [starts, ends, lengths] = names.map(|name| Plan::named(component, &name));
        let start = with_hint(new, "start", form.entry(Property::Dtstart, start));
        self.plan.set(component, &starts, vec![start])?;

        let end = component.entry(&Property::Dtend);
        let length = component.entry(&Property::Duration);
        let same = old.get("endTimeZone") == new.get("endTimeZone");
        let known = End {
            property: end.or(length).map(|entry| entry.name().clone()),
            tzid: end.and_then(|end| end.param("TZID")).filter(|_| same),
        };
        let entry = end_line(new, form, &known)?;
        let entry = entry.map(|entry| with_hint(new, "duration", entry));
        let is_end = |entry: &Entry| *entry.name() == Property::Dtend;
        let lines: Vec<LineId> = match &entry {
            Some(entry) if !is_end(entry) => lengths.into_iter().chain(ends).collect(),
            _ => ends.into_iter().chain(lengths).collect(),
        };
        self.plan
            .set(component, &lines, entry.into_iter().collect())?;

        let hidden = new.get("showWithoutTime") == Some(&Json::Bool(true)) && !form.date;
        let known = find(component, HIDDEN).and_then(Entry::line);
        let lines: Vec<LineId> = known.into_iter().collect();
        let entry = Entry::new(Property::parse(HIDDEN), Value::Text("TRUE".into()));
        let entries = if hidden { vec![entry] } else { Vec::new() };
        self.plan.set(component, &lines, entries)
    }

    fn rule(
        &mut self,
        component: &Component,
        old: &Object,
        new: &Object,
        form: &Form,
    ) -> Result<()> {
        let entry = match new.get(RULE).and_then(Json::as_object) {
            Some(rule) => {
                let start = text(new, "start").and_then(local);
                let start = start.ok_or_else(|| ConvertError::unwritable("start"))?;
                Some(with_hint(new, RULE, dates::rule(rule, start, form)?))
            }
            None => None,
        };
        let mut lines = Plan::named(component, &Property::Rrule);
        if !old.contains_key(RULE) && !old.contains_key(OVERRIDES) {
            // Des dates qui ne servaient à rien se remettraient à compter.
            for name in [Property::Exrule, Property::Rdate, Property::Exdate] {
                lines.extend(Plan::named(component, &name));
            }
        }
        self.plan
            .set(component, &lines, entry.into_iter().collect())
    }

    /// Confidentialité : la même pour toute la série.
    fn privacy(&mut self, old: &Object, new: &Object) -> Result<()> {
        if old.get("privacy") == new.get("privacy") {
            return Ok(());
        }
        let entry = class(new)?;
        for (rank, id) in self.trace.all.iter().enumerate() {
            let Some(component) = self.plan.get(Some(*id)) else {
                continue;
            };
            let lines = Plan::named(component, &Property::Class);
            for entry in component.entries_named(&Property::Class) {
                let line = entry.line();
                let main = [Some(&self.trace.main)].into_iter().flatten();
                let mut traces = main.chain(self.trace.exceptions.values());
                if line.is_some_and(|line| traces.any(|trace| trace.extras.contains(&line))) {
                    if let Some(line) = line {
                        self.plan.drop_line(entry, line);
                    }
                }
            }
            let first = rank == 0 || self.trace.main.id == Some(*id);
            let entries = entry.iter().filter(|_| first || !lines.is_empty());
            self.plan
                .set(component, &lines, entries.cloned().collect())?;
        }
        Ok(())
    }

    /// Exceptions, dates retirées et dates ajoutées. `series` : `None` si les dates sont figées.
    fn exceptions(
        &mut self,
        master: &Component,
        names: &BTreeSet<String>,
        series: Option<&Series>,
    ) -> Result<()> {
        let wanted = self.wanted;
        let (old, new) = (wanted.old, &wanted.new);
        let mut keys: BTreeSet<&String> = Wanted::patches(old).map(|(key, _)| key).collect();
        keys.extend(Wanted::patches(new).map(|(key, _)| key));
        let mut targets: BTreeMap<&str, Target> = BTreeMap::new();
        let reformed = series.is_some_and(|series| series.reformed);
        let checked = series.is_some_and(|series| series.checked);
        for key in keys {
            let (before, after) = (Wanted::patch(old, key), Wanted::patch(new, key));
            let known = self.trace.exceptions.get(key);
            let same = before == after;
            if same && known.is_none() && !checked {
                continue;
            }
            let exists = known.is_some();
            let target = match after {
                None => Target::Nothing,
                Some(patch) if is_excluded(patch) => Target::Excluded,
                Some(patch) if patch.is_empty() && !exists => Target::Date,
                Some(patch) => {
                    let has_length = !exists && same && !reformed;
                    if has_length && self.trace.added.iter().any(|(added, ..)| added == key) {
                        // Une période de `RDATE` dit déjà sa durée.
                        Target::Date
                    } else {
                        Target::Event(patch)
                    }
                }
            };
            if series.is_none() && !same {
                let kept = matches!(target, Target::Event(_)) && exists;
                if !kept {
                    return Err(ConvertError::unwritable(OVERRIDES));
                }
            }
            if let Some(trace) = known {
                match target {
                    Target::Event(patch) => {
                        self.exception(names, key, (before, patch), trace, series)?;
                    }
                    _ => {
                        if let Some(id) = trace.id {
                            self.plan.remove_component(id);
                        }
                    }
                }
            }
            if !same || checked {
                targets.insert(key, target);
            }
        }
        let Some(series) = series else {
            return Ok(());
        };
        if targets.is_empty() && !reformed {
            return Ok(());
        }
        self.date_lists(master, &targets, series)
    }

    /// Change une exception écrite.
    fn exception(
        &mut self,
        names: &BTreeSet<String>,
        key: &str,
        (before, after): (Option<&Object>, &Object),
        trace: &Trace,
        series: Option<&Series>,
    ) -> Result<()> {
        let names = self.wanted.changed_in(names, before, after);
        let reformed = series.filter(|series| series.reformed);
        if names.is_empty() && reformed.is_none() && before == Some(after) {
            return Ok(());
        }
        let mut names = names;
        if reformed.is_some() {
            names.extend(DATES.iter().map(|name| (*name).to_string()));
        }
        self.spend(names.len() + before.map_or(0, Object::len) + after.len())?;
        let (old, new) = self.wanted.occurrences(key, &names, before, after)?;
        let Some(component) = self.plan.get(trace.id) else {
            return Err(ConvertError::unwritable(OVERRIDES));
        };
        let moved = DATES.iter().any(|name| names.contains(*name)) && !all_same(&DATES, &old, &new);
        match series {
            None if moved => return Err(ConvertError::unwritable(OVERRIDES)),
            Some(series) if moved || series.reformed => {
                let line = component.entry(&Property::Dtstart);
                let kept = kept_zone(line, &old, &new);
                let same = new.get("timeZone") == self.wanted.new.get("timeZone");
                let kept = kept.or(series.form.tzid.as_deref().filter(|_| same));
                let hidden = old.get("showWithoutTime") == Some(&Json::Bool(true));
                let form = form(&new, kept, !(is_time(line) && hidden))?;
                self.dates(component, trace, &old, &new, &form)?;
            }
            _ => {}
        }
        if let Some(series) = reformed {
            let lines = Plan::named(component, &Property::RecurrenceId);
            let known = component.entry(&Property::RecurrenceId);
            let key = local(key).ok_or_else(|| ConvertError::invalid(OVERRIDES))?;
            let mut entry = series.form.entry(Property::RecurrenceId, key);
            for param in known.into_iter().flat_map(Entry::params) {
                if !["TZID", "VALUE"].iter().any(|name| param.is(name)) {
                    entry = entry.with_param(param.clone());
                }
            }
            let lines: Vec<LineId> = lines.into_iter().take(1).collect();
            self.plan.set(component, &lines, vec![entry])?;
        }
        self.plan.component(Kind::Event, &old, &new, trace)
    }

    /// Exception neuve : toute l'occurrence, lignes sans équivalent de la série comprises.
    fn new_exception(
        &mut self,
        master: &Component,
        key: &str,
        patch: &Object,
        series: &Series,
    ) -> Result<()> {
        let refused = || ConvertError::invalid(OVERRIDES);
        let names: BTreeSet<String> = self
            .wanted
            .new
            .keys()
            .cloned()
            .chain(patch.keys().map(|path| first_token(path)))
            .filter(|name| ![RULE, OVERRIDES].contains(&name.as_str()))
            .collect();
        self.spend(names.len() + patch.len())?;
        let (_, object) = self.wanted.occurrences(key, &names, None, patch)?;
        let same = object.get("timeZone") == self.wanted.new.get("timeZone");
        let form = form(&object, series.form.tzid.as_deref().filter(|_| same), true)?;
        let start = text(&object, "start").and_then(local).ok_or_else(refused)?;
        let origin = local(key).ok_or_else(refused)?;
        let mut head = Vec::new();
        if let Some(uid) = component_uid(master) {
            head.push(uid);
        }
        head.push(series.form.entry(Property::RecurrenceId, origin));
        head.push(form.entry(Property::Dtstart, start));
        head.extend(end_line(&object, &form, &End::default())?);
        if object.get("showWithoutTime") == Some(&Json::Bool(true)) && !form.date {
            let text = Value::Text("TRUE".into());
            head.push(Entry::new(Property::parse(HIDDEN), text));
        }
        head.extend(class(&self.wanted.new)?);
        let mut lines = Vec::new();
        self.plan
            .new_component(Kind::Event, head, &object, &mut lines)?;
        self.plan.insert_lines(master.end(), false, lines);
        Ok(())
    }

    /// `EXDATE`, `RDATE` et exceptions neuves.
    fn date_lists(
        &mut self,
        master: &Component,
        targets: &BTreeMap<&str, Target>,
        series: &Series,
    ) -> Result<()> {
        let live = targets.iter().filter(|(_, target)| target.is_date());
        let live: Vec<i64> = live.filter_map(|(key, _)| local(key)).collect();
        let given = self.given(&live, series)?;
        let is_given = |key: &str| local(key).is_some_and(|key| given.contains(&key));

        let excluded = |key: &str| matches!(targets.get(key), None | Some(Target::Excluded));
        let excluded = self.date_list(
            master,
            Property::Exdate,
            &self.trace.excluded,
            series,
            excluded,
        )?;
        let added = |key: &str| targets.get(key).is_none_or(Target::is_date);
        let added = self.date_list(master, Property::Rdate, &self.trace.added, series, added)?;

        let (mut removals, mut additions) = (Vec::new(), Vec::new());
        for (key, target) in targets {
            let at = local(key).ok_or_else(|| ConvertError::invalid(OVERRIDES))?;
            if matches!(target, Target::Excluded) && !excluded.contains(*key) {
                removals.push(at);
            }
            // Une exception déjà écrite hors de la règle le reste.
            let settled = !series.checked && self.trace.exceptions.contains_key(*key);
            if target.is_date() && !settled && !is_given(key) && !added.contains(*key) {
                additions.push(at);
            }
            if matches!(target, Target::Date) && is_given(key) {
                self.implied.insert((*key).to_string());
            }
            if let Target::Event(patch) = target {
                if !self.trace.exceptions.contains_key(*key) {
                    self.new_exception(master, key, patch, series)?;
                }
            }
        }
        // Sans règle ni date ajoutée, une exception du début n'aurait pas de série.
        let lone = !self.wanted.new.contains_key(RULE) && added.is_empty() && additions.is_empty();
        let needed = |(key, patch): (&String, &Object)| {
            !is_excluded(patch) && !(patch.is_empty() && self.implied.contains(key.as_str()))
        };
        if lone && Wanted::patches(&self.wanted.new).any(needed) {
            additions.extend(text(&self.wanted.new, "start").and_then(local));
        }
        for (name, dates) in [(Property::Exdate, removals), (Property::Rdate, additions)] {
            let mut dates = dates.into_iter();
            if let Some(first) = dates.next() {
                let entry = series.form.entry(name, first);
                let entry = dates.fold(entry, |entry, date| {
                    entry.with_value(series.form.value(date))
                });
                self.plan.insert(master, &entry)?;
            }
        }
        Ok(())
    }

    /// Retire d'une liste écrite les dates que `stays` écarte ; rend celles qui restent.
    fn date_list(
        &mut self,
        master: &Component,
        name: Property,
        known: &'w [(String, LineId, usize)],
        series: &Series,
        stays: impl Fn(&str) -> bool,
    ) -> Result<BTreeSet<&'w str>> {
        let mut lines: HashMap<LineId, Vec<(&str, usize)>> = HashMap::new();
        for (key, line, rank) in known {
            lines.entry(*line).or_default().push((key, *rank));
        }
        let mut left = BTreeSet::new();
        for entry in master.entries_named(&name) {
            let Some((line, values)) = entry
                .line()
                .and_then(|line| Some((line, lines.remove(&line)?)))
            else {
                continue;
            };
            let (kept, gone): (Vec<_>, Vec<_>) = values.iter().partition(|(key, _)| stays(key));
            left.extend(kept.iter().map(|(key, _)| *key));
            let rewritten = if series.reformed {
                let mut dates = kept.iter().filter_map(|(key, _)| local(key));
                let first = dates.next().map(|first| {
                    let entry = series.form.entry(name.clone(), first);
                    dates.fold(entry, |entry, date| {
                        entry.with_value(series.form.value(date))
                    })
                });
                Some(first)
            } else if gone.is_empty() {
                None
            } else {
                let ranks: Vec<usize> = gone.iter().map(|(_, rank)| *rank).collect();
                Some(entry.without_values(&ranks))
            };
            match rewritten {
                Some(Some(entry)) => self.plan.replace(line, entry),
                Some(None) => self.plan.remove(line),
                None => {}
            }
        }
        Ok(left)
    }

    /// Celles de ces dates que la série donne sans `RDATE`.
    fn given(&mut self, dates: &[i64], series: &Series) -> Result<BTreeSet<i64>> {
        let mut found = BTreeSet::new();
        let start = text(&self.wanted.new, "start").and_then(local);
        let start = start.ok_or_else(|| ConvertError::unwritable("start"))?;
        found.insert(start);
        let bounds = dates.iter().min().zip(dates.iter().max());
        let (Some((first, last)), Some(rule)) =
            (bounds, self.wanted.new.get(RULE).and_then(Json::as_object))
        else {
            return Ok(found);
        };
        let form = &series.form;
        let entry = dates::rule(rule, start, form)?;
        let rule = match entry.values().first() {
            Some(Value::Recur(text)) => Rule::parse(text).ok(),
            _ => None,
        };
        let floating = form.zone == Zone::Floating;
        let rule = rule.and_then(|(rule, _)| rule.for_start(form.date, floating, 0));
        let rule = rule.ok_or_else(|| ConvertError::unwritable(RULE))?;
        let known: BTreeSet<i64> = dates.iter().copied().collect();
        let mut starts = RuleStarts::new(&rule, start, &form.zone, *first, *last, self.budget);
        while let Some(date) = starts.next(self.budget) {
            if known.contains(&date) {
                found.insert(date);
            }
        }
        self.spend(0)?;
        Ok(found)
    }

    /// Définitions des fuseaux : ajoute celles qui manquent, retire celles qui ne servent plus.
    pub fn zones(&mut self) -> Result<()> {
        let (added, unused) = self.plan.zones();
        for id in unused {
            self.plan.remove_component(id);
        }
        let main = self.plan.get(self.trace.main.id);
        let Some(main) = main.filter(|_| !added.is_empty()) else {
            return Ok(());
        };
        let start = text(&self.wanted.new, "start").and_then(local);
        let start = crate::civil::timestamp(start.unwrap_or_default());
        for name in added {
            let Some(Zone::Iana(zone)) = Zone::iana(&name) else {
                continue;
            };
            let mut lines = Vec::new();
            let zone = time_zone_component(&name, &zone, start, None);
            draft_lines(&zone, &mut lines).ok_or_else(|| ConvertError::unwritable("timeZone"))?;
            self.plan.insert_lines(main.begin(), true, lines);
        }
        Ok(())
    }
}

/// Dates de la série voulue.
struct Series {
    form: Form,
    /// La forme change : toutes ses dates sont réécrites.
    reformed: bool,
    /// La règle ou le début change : rien ne dit plus quelles dates elle donne.
    checked: bool,
}

/// Ce que doit être une date.
enum Target<'w> {
    Nothing,
    Excluded,
    /// Date de la série, sans rien de propre.
    Date,
    Event(&'w Object),
}

impl Target<'_> {
    fn is_date(&self) -> bool {
        matches!(self, Self::Date | Self::Event(_))
    }
}

/// Une série qui n'a que des jours entiers.
fn has_whole_dates(object: &Object) -> bool {
    let midnight = |key: &String| local(key).is_some_and(|key| key.rem_euclid(DAY) == 0);
    let rule = object.get(RULE).and_then(Json::as_object);
    rule.is_none_or(has_whole_days) && Wanted::patches(object).all(|(key, _)| midnight(key))
}

/// `TZID` d'une ligne, si l'objet garde ce fuseau. Un fuseau sans nom est dit en `Etc/UTC`.
fn kept_zone<'e>(line: Option<&'e Entry>, old: &Object, new: &Object) -> Option<&'e str> {
    let name = text(new, "timeZone").filter(|_| old.get("timeZone") == new.get("timeZone"))?;
    let tzid = line?.param("TZID")?;
    zone(name, None, "timeZone")
        .is_ok_and(|form| form.zone != Zone::Utc)
        .then_some(tzid)
}

fn with_hint(object: &Object, name: &str, entry: Entry) -> Entry {
    let hint = hints(object.get(ICALENDAR)).and_then(|hints| hints.get(name));
    let params = hint.and_then(|hint| hint.get("parameters"));
    let mut params = params.and_then(Json::as_object).cloned();
    if let Some(params) = &mut params {
        params.remove("tzid");
    }
    with_params(entry, params.map(Json::from).as_ref())
}

fn component_uid(master: &Component) -> Option<Entry> {
    let uid = master.entry(&Property::Uid)?;
    Some(Entry::new(Property::Uid, uid.values().first()?.clone()))
}

fn class(object: &Object) -> Result<Option<Entry>> {
    let word = match text(object, "privacy") {
        None => return Ok(None),
        Some("public") => "PUBLIC",
        Some("private") => "PRIVATE",
        Some("secret") => "CONFIDENTIAL",
        Some(_) => return Err(ConvertError::unwritable("privacy")),
    };
    Ok(Some(Entry::new(Property::Class, Value::Text(word.into()))))
}

fn draft_lines(draft: &crate::ical::ComponentDraft, out: &mut Vec<ContentLine>) -> Option<()> {
    out.push(super::jcal::boundary("BEGIN", draft.kind.as_str())?);
    for entry in &draft.entries {
        out.push(entry.to_line().ok()?);
    }
    for child in &draft.children {
        draft_lines(child, out)?;
    }
    out.push(super::jcal::boundary("END", draft.kind.as_str())?);
    Some(())
}
