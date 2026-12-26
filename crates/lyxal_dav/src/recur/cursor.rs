// SPDX-License-Identifier: AGPL-3.0-only

//! Dates d'une règle, intervalle par intervalle (écrit pour Lyxal, sur le tableau de la
//! RFC 5545 §3.3.10).
//!
//! Le contenu d'un intervalle (une année, un mois, une semaine…) ne dépend que de son numéro :
//! commencer au dixième ou au millième donne les mêmes dates. L'avance directe vers une fenêtre
//! est donc un simple calcul de numéro, valable pour toutes les combinaisons ; seul `COUNT` exige
//! de repartir du début.
//!
//! Tout se calcule en heure locale (voir [`crate::civil`]) ; le fuseau s'applique ensuite.

use super::rule::{Frequency, Rule, Skip};
use crate::{
    civil::{self, DAY, HOUR},
    Budget,
};
use std::collections::BTreeSet;

/// Années où les règles sont développées.
const FIRST_YEAR: i64 = 1900;
const LAST_YEAR: i64 = 2200;

/// Première seconde où une règle est développée.
pub(crate) fn horizon_start() -> i64 {
    civil::days(FIRST_YEAR, 1, 1) * DAY
}

/// Première seconde où elle ne l'est plus.
pub(crate) fn horizon_end() -> i64 {
    civil::days(LAST_YEAR + 1, 1, 1) * DAY
}

/// Parcours des dates d'une règle, en ordre croissant, sans doublon, sans `COUNT` ni `UNTIL`.
pub(crate) struct Cursor<'r> {
    rule: &'r Rule,
    /// Début de la série.
    start: i64,
    start_day: i64,
    start_date: (i64, i64, i64),
    /// Dates voulues, bornes comprises.
    lower: i64,
    upper: i64,
    /// Intervalle suivant à lire.
    interval: i64,
    /// Jours de l'intervalle, triés.
    days: Vec<i64>,
    /// Heures de chaque jour de l'intervalle.
    hours: Vec<i64>,
    minutes: Vec<i64>,
    seconds: Vec<i64>,
    /// Rangs retenus par `BYSETPOS`, triés.
    picked: Option<Vec<usize>>,
    /// Prochain rang de l'intervalle, et leur nombre.
    index: usize,
    length: usize,
    last: Option<i64>,
    /// Dates en attente d'être triées, pour les seules règles qui en ont besoin
    /// ([`Self::next_sorted`]).
    pending: Option<BTreeSet<i64>>,
}

/// Ce que donne la lecture d'un intervalle.
enum Step {
    Filled,
    /// Rien avant cet intervalle.
    Jump(i64),
    /// Plus rien jusqu'à la borne haute.
    End,
}

impl<'r> Cursor<'r> {
    /// Dates de la règle entre `lower` et `upper`, jamais avant `start`.
    pub(crate) fn new(rule: &'r Rule, start: i64, lower: i64, upper: i64) -> Self {
        let or = |values: &[i64], default: i64| {
            if values.is_empty() {
                vec![default]
            } else {
                values.to_vec()
            }
        };
        let lower = lower.max(start);
        let mut cursor = Self {
            rule,
            start,
            start_day: start.div_euclid(DAY),
            start_date: civil::date(start.div_euclid(DAY)),
            lower,
            upper: upper.min(horizon_end() - 1),
            interval: 0,
            days: Vec::new(),
            hours: or(&rule.by_hour, start.rem_euclid(DAY) / HOUR),
            minutes: or(&rule.by_minute, start.rem_euclid(HOUR) / 60),
            seconds: or(&rule.by_second, start.rem_euclid(60)),
            picked: None,
            index: 0,
            length: 0,
            last: None,
            pending: None,
        };
        let overlapping = rule.skip == Skip::Forward
            && rule.frequency == Frequency::Monthly
            && rule.interval == 1;
        if overlapping {
            cursor.pending = Some(BTreeSet::new());
        }
        // Un de moins : un jour reporté au mois suivant (`SKIP=FORWARD`) vient du précédent.
        cursor.interval = (cursor.interval_of(lower) - 1).max(0);
        cursor
    }

    /// Date suivante ; `None` à la fin, ou si le budget est épuisé ([`Budget::is_exhausted`]).
    pub(crate) fn next(&mut self, budget: &mut Budget) -> Option<i64> {
        match self.pending.take() {
            None => self.next_in_order(self.upper, budget),
            Some(mut pending) => {
                let next = self.next_sorted(&mut pending, budget);
                self.pending = Some(pending);
                next
            }
        }
    }

    /// Un jour reporté au 1ᵉʳ du mois suivant se mêle, heure par heure, aux dates de ce mois : on
    /// lit un jour d'avance avant de rendre une date.
    fn next_sorted(&mut self, pending: &mut BTreeSet<i64>, budget: &mut Budget) -> Option<i64> {
        while pending
            .first()
            .zip(pending.last())
            .is_none_or(|(first, last)| *last < first + DAY)
        {
            match self.next_in_order(self.upper.saturating_add(DAY), budget) {
                Some(value) => pending.insert(value),
                None => break,
            };
        }
        if budget.is_exhausted() {
            return None;
        }
        pending.pop_first().filter(|value| *value <= self.upper)
    }

    /// Date suivante, dans l'ordre des intervalles.
    fn next_in_order(&mut self, upper: i64, budget: &mut Budget) -> Option<i64> {
        loop {
            while self.index < self.length {
                let rank = match &self.picked {
                    Some(picked) => picked.get(self.index).copied(),
                    None => Some(self.index),
                };
                self.index += 1;
                let value = self.item(rank?)?;
                if value < self.lower || self.last == Some(value) {
                    continue;
                }
                if value > upper || !budget.spend(1) {
                    return None;
                }
                self.last = Some(value);
                return Some(value);
            }
            if !budget.spend(1) {
                return None;
            }
            self.days.clear();
            self.picked = None;
            self.index = 0;
            self.length = 0;
            match self.read_interval(upper, budget) {
                Step::Filled => self.interval += 1,
                Step::Jump(interval) => {
                    self.interval = interval.max(self.interval + 1);
                    continue;
                }
                Step::End => return None,
            }
            self.length =
                self.days.len() * self.hours.len() * self.minutes.len() * self.seconds.len();
            if self.rule.by_position.is_empty() {
                // Une année peut porter des millions de secondes : on va droit à la première
                // utile.
                self.index = self.first_from(self.lower);
            } else {
                self.pick();
            }
        }
    }

    /// Numéro de l'intervalle qui contient l'heure `at`, ou du dernier avant elle.
    fn interval_of(&self, at: i64) -> i64 {
        let day = at.div_euclid(DAY);
        let (year, month, _) = civil::date(day);
        let elapsed = match self.rule.frequency {
            Frequency::Yearly => year - self.start_date.0,
            Frequency::Monthly => (year - self.start_date.0) * 12 + month - self.start_date.1,
            Frequency::Weekly => (day - self.week_of_start()).div_euclid(7),
            Frequency::Daily => day - self.start_day,
            Frequency::Hourly => at.div_euclid(HOUR) - self.start.div_euclid(HOUR),
            Frequency::Minutely => at.div_euclid(60) - self.start.div_euclid(60),
            Frequency::Secondly => at - self.start,
        };
        elapsed.div_euclid(self.rule.interval)
    }

    /// Premier intervalle qui commence à l'heure `at` ou après elle.
    fn interval_from(&self, at: i64) -> i64 {
        self.interval_of(at - 1) + 1
    }

    /// Premier jour de la semaine du début, selon `WKST`.
    fn week_of_start(&self) -> i64 {
        let day = self.start_day;
        day - (civil::weekday(day) - self.rule.week_start).rem_euclid(7)
    }

    fn read_interval(&mut self, upper: i64, budget: &mut Budget) -> Step {
        // Au-delà de 300 ans, seule la fin compte.
        let elapsed = self.interval.saturating_mul(self.rule.interval);
        let last_day = upper.div_euclid(DAY);
        match self.rule.frequency {
            Frequency::Yearly => {
                let year = self.start_date.0.saturating_add(elapsed);
                if year > LAST_YEAR || civil::days(year, 1, 1) > last_day {
                    return Step::End;
                }
                self.fill_year(year, budget);
            }
            Frequency::Monthly => {
                let months = (self.start_date.1 - 1).saturating_add(elapsed);
                let year = self.start_date.0.saturating_add(months.div_euclid(12));
                let month = months.rem_euclid(12) + 1;
                if year > LAST_YEAR || civil::days(year, month, 1) > last_day {
                    return Step::End;
                }
                if self.month_is_kept(month) {
                    self.fill_month(year, month, budget);
                }
                self.keep_days(|cursor, day| {
                    cursor.year_day_matches(day) && cursor.week_matches(day)
                });
            }
            Frequency::Weekly => {
                let first = self
                    .week_of_start()
                    .saturating_add(elapsed.saturating_mul(7));
                if first > last_day {
                    return Step::End;
                }
                let default = civil::weekday(self.start_day);
                self.days.extend((first..first + 7).filter(|day| {
                    let weekday = civil::weekday(*day);
                    if self.rule.by_day.is_empty() {
                        weekday == default
                    } else {
                        self.rule.by_day.contains(&(0, weekday))
                    }
                }));
                self.keep_days(Self::day_matches);
            }
            Frequency::Daily => {
                let day = self.start_day.saturating_add(elapsed);
                if day > last_day {
                    return Step::End;
                }
                if self.day_matches(day) {
                    self.days.push(day);
                }
            }
            Frequency::Hourly | Frequency::Minutely | Frequency::Secondly => {
                return self.read_instant(elapsed)
            }
        }
        Step::Filled
    }

    /// Intervalle plus court qu'un jour : une heure, une minute ou une seconde. Un jour, une heure
    /// ou une minute écartés le sont d'un coup.
    fn read_instant(&mut self, elapsed: i64) -> Step {
        let unit = match self.rule.frequency {
            Frequency::Hourly => HOUR,
            Frequency::Minutely => 60,
            _ => 1,
        };
        let at = (self.start.div_euclid(unit) * unit).saturating_add(elapsed.saturating_mul(unit));
        if at > self.upper {
            return Step::End;
        }
        let kept = |values: &[i64], value: i64| values.is_empty() || values.contains(&value);
        let day = at.div_euclid(DAY);
        let hour = at.rem_euclid(DAY) / HOUR;
        let minute = at.rem_euclid(HOUR) / 60;
        let second = at.rem_euclid(60);
        if !self.day_matches(day) {
            return Step::Jump(self.interval_from((day + 1) * DAY));
        }
        if !kept(&self.rule.by_hour, hour) {
            return Step::Jump(self.interval_from((at.div_euclid(HOUR) + 1) * HOUR));
        }
        self.hours.clear();
        self.hours.push(hour);
        if unit < HOUR {
            if !kept(&self.rule.by_minute, minute) {
                return Step::Jump(self.interval_from((at.div_euclid(60) + 1) * 60));
            }
            self.minutes.clear();
            self.minutes.push(minute);
        }
        if unit < 60 {
            if !kept(&self.rule.by_second, second) {
                return Step::Filled;
            }
            self.seconds.clear();
            self.seconds.push(second);
        }
        self.days.push(day);
        Step::Filled
    }

    fn fill_year(&mut self, year: i64, budget: &mut Budget) {
        let rule = self.rule;
        if !rule.by_week.is_empty() || !rule.by_year_day.is_empty() {
            let first = civil::days(year, 1, 1);
            let length = civil::days(year + 1, 1, 1) - first;
            budget.spend(64);
            if rule.by_week.is_empty() {
                self.days
                    .extend(rule.by_year_day.iter().filter_map(|&rank| {
                        let offset = if rank > 0 { rank - 1 } else { length + rank };
                        (0..length).contains(&offset).then_some(first + offset)
                    }));
            } else {
                self.days.extend(first..first + length);
            }
            // Le jour de la semaine que la règle ne dit pas est celui du début (RFC 5545
            // §3.3.10).
            let default = (!rule.by_week.is_empty()
                && rule.by_day.is_empty()
                && rule.by_month_day.is_empty()
                && rule.by_year_day.is_empty())
            .then(|| civil::weekday(self.start_day));
            self.keep_days(|cursor, day| {
                default.is_none_or(|weekday| civil::weekday(day) == weekday)
                    && cursor.month_is_kept(civil::date(day).1)
                    && cursor.month_day_matches(day)
                    && cursor.year_day_matches(day)
                    && cursor.week_matches(day)
                    && cursor.weekday_matches(day)
            });
            self.sort_days();
        } else if !rule.by_month.is_empty() {
            for &month in &rule.by_month {
                self.fill_month(year, month, budget);
            }
            self.sort_days();
        } else if !rule.by_month_day.is_empty() {
            for month in 1..=12 {
                self.fill_month(year, month, budget);
            }
            self.sort_days();
        } else if !rule.by_day.is_empty() {
            let first = civil::days(year, 1, 1);
            let last = civil::days(year + 1, 1, 1) - 1;
            self.fill_weekdays(first, last, budget);
        } else {
            let (_, month, day) = self.start_date;
            self.push_month_day(year, month, day);
        }
    }

    /// Jours d'un mois : `BYMONTHDAY`, sinon `BYDAY`, sinon le jour du début.
    fn fill_month(&mut self, year: i64, month: i64, budget: &mut Budget) {
        let rule = self.rule;
        let first = civil::days(year, month, 1);
        let last = first + civil::month_length(year, month) - 1;
        if !rule.by_month_day.is_empty() {
            let others = std::mem::take(&mut self.days);
            for &day in &rule.by_month_day {
                self.push_month_day(year, month, day);
            }
            budget.spend(cost(self.days.len()));
            self.keep_days(Self::weekday_matches);
            self.days.extend(others);
            self.sort_days();
        } else if rule.by_day.is_empty() {
            self.push_month_day(year, month, self.start_date.2);
        } else {
            self.fill_weekdays(first, last, budget);
        }
    }

    /// Jours de `BYDAY` entre deux jours ; un rang s'y compte depuis le premier, ou le dernier.
    fn fill_weekdays(&mut self, first: i64, last: i64, budget: &mut Budget) {
        let before = self.days.len();
        for &(rank, weekday) in &self.rule.by_day {
            let forward = first + (weekday - civil::weekday(first)).rem_euclid(7);
            let backward = last - (civil::weekday(last) - weekday).rem_euclid(7);
            match rank {
                0 => {
                    let mut day = forward;
                    while day <= last {
                        self.days.push(day);
                        day += 7;
                    }
                }
                _ => {
                    let day = if rank > 0 {
                        forward + (rank - 1) * 7
                    } else {
                        backward + (rank + 1) * 7
                    };
                    if (first..=last).contains(&day) {
                        self.days.push(day);
                    }
                }
            }
        }
        budget.spend(cost(self.days.len() - before));
        self.sort_days();
    }

    /// Ajoute un jour du mois ; `SKIP` décide d'un jour qui n'y existe pas.
    fn push_month_day(&mut self, year: i64, month: i64, day: i64) {
        let length = civil::month_length(year, month);
        let day = if day < 0 { length + 1 + day } else { day };
        let day = match self.rule.skip {
            Skip::Backward if day > length => length,
            Skip::Forward if day > length => length + 1,
            _ if (1..=length).contains(&day) => day,
            _ => return,
        };
        self.days.push(civil::days(year, month, 1) + day - 1);
    }

    fn sort_days(&mut self) {
        self.days.sort_unstable();
        self.days.dedup();
    }

    fn keep_days(&mut self, keep: impl Fn(&Self, i64) -> bool) {
        let mut days = std::mem::take(&mut self.days);
        days.retain(|day| keep(self, *day));
        self.days = days;
    }

    /// Tous les filtres d'un jour, pour les fréquences d'une semaine ou moins.
    fn day_matches(&self, day: i64) -> bool {
        (self.rule.by_month.is_empty() || self.month_is_kept(civil::date(day).1))
            && self.month_day_matches(day)
            && self.year_day_matches(day)
            && self.week_matches(day)
            && self.weekday_matches(day)
    }

    fn month_is_kept(&self, month: i64) -> bool {
        self.rule.by_month.is_empty() || self.rule.by_month.contains(&month)
    }

    fn month_day_matches(&self, day: i64) -> bool {
        let values = &self.rule.by_month_day;
        if values.is_empty() {
            return true;
        }
        let (year, month, number) = civil::date(day);
        let backward = number - 1 - civil::month_length(year, month);
        values.binary_search(&number).is_ok() || values.binary_search(&backward).is_ok()
    }

    fn year_day_matches(&self, day: i64) -> bool {
        let values = &self.rule.by_year_day;
        if values.is_empty() {
            return true;
        }
        let (year, ..) = civil::date(day);
        let forward = day - civil::days(year, 1, 1) + 1;
        let backward = day - civil::days(year + 1, 1, 1);
        values.binary_search(&forward).is_ok() || values.binary_search(&backward).is_ok()
    }

    /// Numéro de semaine selon `WKST` : la première a quatre jours au moins dans l'année.
    fn week_matches(&self, day: i64) -> bool {
        let values = &self.rule.by_week;
        if values.is_empty() {
            return true;
        }
        let week = day - (civil::weekday(day) - self.rule.week_start).rem_euclid(7);
        // L'année d'une semaine est celle de son quatrième jour.
        let (year, ..) = civil::date(week + 3);
        let first = self.first_week(year);
        let forward = (week - first) / 7 + 1;
        let backward = (week - self.first_week(year + 1)) / 7;
        values.binary_search(&forward).is_ok() || values.binary_search(&backward).is_ok()
    }

    /// Premier jour de la première semaine d'une année.
    fn first_week(&self, year: i64) -> i64 {
        let fourth = civil::days(year, 1, 4);
        fourth - (civil::weekday(fourth) - self.rule.week_start).rem_euclid(7)
    }

    /// `BYDAY` employé comme filtre. Un rang (`2MO`) se compte dans l'année pour une règle annuelle
    /// sans `BYMONTH`, sinon dans le mois (RFC 5545 §3.3.10).
    fn weekday_matches(&self, day: i64) -> bool {
        let values = &self.rule.by_day;
        if values.is_empty() {
            return true;
        }
        let weekday = civil::weekday(day);
        if values.binary_search(&(0, weekday)).is_ok() {
            return true;
        }
        if values.iter().all(|(rank, _)| *rank == 0) {
            return false;
        }
        let (year, month, _) = civil::date(day);
        let in_month = self.rule.frequency == Frequency::Monthly || !self.rule.by_month.is_empty();
        let (first, last) = if in_month {
            let first = civil::days(year, month, 1);
            (first, first + civil::month_length(year, month) - 1)
        } else {
            (civil::days(year, 1, 1), civil::days(year + 1, 1, 1) - 1)
        };
        let forward = (day - first) / 7 + 1;
        let backward = -((last - day) / 7) - 1;
        values.binary_search(&(forward, weekday)).is_ok()
            || values.binary_search(&(backward, weekday)).is_ok()
    }

    /// Date et heure d'un rang de l'intervalle.
    fn item(&self, rank: usize) -> Option<i64> {
        let (rank, second) = split(rank, &self.seconds)?;
        let (rank, minute) = split(rank, &self.minutes)?;
        let (rank, hour) = split(rank, &self.hours)?;
        let day = *self.days.get(rank)?;
        Some(day * DAY + hour * HOUR + minute * 60 + second)
    }

    /// Premier rang dont la date atteint `at`.
    fn first_from(&self, at: i64) -> usize {
        let (mut low, mut high) = (0, self.length);
        while low < high {
            let middle = low + (high - low) / 2;
            if self.item(middle).is_some_and(|value| value < at) {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        low
    }

    /// Applique `BYSETPOS`.
    fn pick(&mut self) {
        let length = self.length;
        let mut picked: Vec<usize> = self
            .rule
            .by_position
            .iter()
            .filter_map(|&position| {
                let offset = usize::try_from(position.unsigned_abs()).ok()?;
                if position > 0 {
                    offset.checked_sub(1).filter(|rank| *rank < length)
                } else {
                    length.checked_sub(offset)
                }
            })
            .collect();
        picked.sort_unstable();
        picked.dedup();
        self.length = picked.len();
        self.picked = Some(picked);
    }
}

fn split(rank: usize, values: &[i64]) -> Option<(usize, i64)> {
    let value = *values.get(rank.checked_rem(values.len())?)?;
    Some((rank / values.len(), value))
}

fn cost(days: usize) -> u64 {
    u64::try_from(days).unwrap_or(u64::MAX)
}
