// SPDX-License-Identifier: AGPL-3.0-only

//! Débuts donnés par une règle, `COUNT` et `UNTIL` appliqués (écrit pour Lyxal).

use super::{
    cursor::{horizon_start, Cursor},
    rule::{Rule, Until},
};
use crate::{civil::DAY, tz::Zone, Budget};

/// Débuts d'une règle dans une plage d'heures locales, en ordre croissant.
pub(crate) struct RuleStarts<'r> {
    cursor: Cursor<'r>,
    zone: &'r Zone,
    until: Option<Until>,
    lower: i64,
    /// Occurrences que `COUNT` permet encore.
    remaining: Option<u32>,
}

impl<'r> RuleStarts<'r> {
    /// Débuts entre `lower` et `upper`, bornes comprises. Avec `COUNT`, la série est comptée
    /// depuis son début ; un début que la règle ne donne pas est le premier compté.
    pub(crate) fn new(
        rule: &'r Rule,
        start: i64,
        zone: &'r Zone,
        lower: i64,
        upper: i64,
        budget: &mut Budget,
    ) -> Self {
        let lower = lower.max(horizon_start());
        let upper = upper.min(until_local(rule, zone).unwrap_or(i64::MAX));
        let remaining = rule.count.map(|count| {
            if contains(rule, start, budget) {
                count
            } else {
                count - 1
            }
        });
        let from = if rule.count.is_some() { start } else { lower };
        Self {
            cursor: Cursor::new(rule, start, from, upper),
            zone,
            until: rule.until,
            lower,
            remaining,
        }
    }

    /// Début suivant ; `None` à la fin, ou si le budget est épuisé.
    pub(crate) fn next(&mut self, budget: &mut Budget) -> Option<i64> {
        loop {
            if self.remaining == Some(0) {
                return None;
            }
            let local = self.cursor.next(budget)?;
            if let Some(remaining) = &mut self.remaining {
                *remaining -= 1;
            }
            let allowed = match self.until {
                Some(Until::Instant(until)) => self.zone.instant(local) <= until,
                Some(Until::Local(until)) => local <= until,
                None => true,
            };
            if allowed && local >= self.lower {
                return Some(local);
            }
        }
    }
}

/// Heure locale après laquelle `UNTIL` ne laisse plus rien, avec une marge pour les changements
/// d'heure.
fn until_local(rule: &Rule, zone: &Zone) -> Option<i64> {
    match rule.until? {
        Until::Instant(until) => Some(zone.local(until) + DAY),
        Until::Local(until) => Some(until),
    }
}

/// La règle donne-t-elle son propre début ?
pub(crate) fn contains(rule: &Rule, start: i64, budget: &mut Budget) -> bool {
    Cursor::new(rule, start, start, start)
        .next(budget)
        .is_some()
}

/// Dernier début d'une règle à l'heure `upper` ou avant elle.
pub(crate) fn last_start(
    rule: &Rule,
    start: i64,
    zone: &Zone,
    upper: i64,
    budget: &mut Budget,
) -> Option<i64> {
    let upper = upper.min(until_local(rule, zone).unwrap_or(i64::MAX));
    // Sans `COUNT`, on remonte par plages de plus en plus longues.
    let spans: &[i64] = if rule.count.is_some() {
        &[]
    } else {
        &[2, 40, 400, 4_000]
    };
    let lowers = spans
        .iter()
        .map(|days| upper.saturating_sub(days * DAY))
        .chain([start]);
    for lower in lowers {
        let mut starts = RuleStarts::new(rule, start, zone, lower, upper, budget);
        let mut last = None;
        while let Some(local) = starts.next(budget) {
            last = Some(local);
        }
        if last.is_some() || lower <= start || budget.is_exhausted() {
            return last;
        }
    }
    None
}
