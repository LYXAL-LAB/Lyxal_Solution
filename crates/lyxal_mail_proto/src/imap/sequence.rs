/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/mod.rs`,
// `Sequence` ; `src/parser/mod.rs`, `parse_sequence_set`, commit 3adead9) ; seul le chemin
// rapide de la lecture est gardé (le chemin lent ne servait qu'à des messages d'erreur qui
// recopiaient l'entrée), nombre d'intervalles borné (plan §4.3), intervalles résolus pour la
// session, numéros lus en `nz-number` (`0` et zéros en tête refusés, Stalwart les lisait).

use super::error::{syntax, ImapParseError};
use super::limits::MAX_SEQUENCE_RANGES;

/// Ensemble de séquences (`sequence-set`, RFC 9051 §9) : numéros de séquence ou UID selon la
/// commande. `*` est représenté par une borne absente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sequence {
    /// Un numéro.
    Number {
        /// Numéro.
        value: u32,
    },
    /// Intervalle, bornes dans l'ordre reçu (`5:2` est permis) ; `None` : `*`.
    Range {
        /// Première borne.
        start: Option<u32>,
        /// Seconde borne.
        end: Option<u32>,
    },
    /// `$` : résultat sauvegardé par `SEARCH RETURN (SAVE)` (RFC 5182).
    SavedSearch,
    /// Liste d'éléments séparés par des virgules.
    List {
        /// Éléments.
        items: Vec<Sequence>,
    },
}

impl Sequence {
    /// Un numéro.
    pub fn number(value: u32) -> Sequence {
        Sequence::Number { value }
    }

    /// Un intervalle.
    pub fn range(start: Option<u32>, end: Option<u32>) -> Sequence {
        Sequence::Range { start, end }
    }

    /// Vrai si `value` appartient à l'ensemble, `*` valant `max_value` (le plus grand numéro
    /// ou UID du dossier). `$` n'appartient jamais : la session le remplace avant.
    pub fn contains(&self, value: u32, max_value: u32) -> bool {
        match self {
            Sequence::Number { value: number } => *number == value,
            Sequence::Range { start, end } => {
                let start = start.unwrap_or(max_value);
                let end = end.unwrap_or(max_value);
                value >= start.min(end) && value <= start.max(end)
            }
            Sequence::List { items } => items.iter().any(|item| item.contains(value, max_value)),
            Sequence::SavedSearch => false,
        }
    }

    /// Vrai si l'ensemble cite `$`.
    pub fn is_saved_search(&self) -> bool {
        match self {
            Sequence::SavedSearch => true,
            Sequence::List { items } => items.iter().any(Sequence::is_saved_search),
            _ => false,
        }
    }

    /// Intervalles fermés croissants, fusionnés, `*` valant `max_value` ; `None` si l'ensemble
    /// cite `$`.
    pub fn resolve(&self, max_value: u32) -> Option<Vec<(u32, u32)>> {
        let mut ranges = Vec::new();
        if !self.collect(max_value, &mut ranges) {
            return None;
        }
        ranges.sort_unstable();
        let mut merged: Vec<(u32, u32)> = Vec::with_capacity(ranges.len());
        for (start, end) in ranges {
            match merged.last_mut() {
                Some(last) if start <= last.1.saturating_add(1) => last.1 = last.1.max(end),
                _ => merged.push((start, end)),
            }
        }
        Some(merged)
    }

    fn collect(&self, max_value: u32, ranges: &mut Vec<(u32, u32)>) -> bool {
        match self {
            Sequence::Number { value } => ranges.push((*value, *value)),
            Sequence::Range { start, end } => {
                let start = start.unwrap_or(max_value);
                let end = end.unwrap_or(max_value);
                ranges.push((start.min(end), start.max(end)));
            }
            Sequence::List { items } => {
                return items.iter().all(|item| item.collect(max_value, ranges));
            }
            Sequence::SavedSearch => return false,
        }
        true
    }
}

/// `nz-number = digit-nz *DIGIT` (RFC 9051 §9) : `0` et les zéros en tête sont refusés, de
/// sorte que `0:*` ne couvre pas tout le dossier.
fn sequence_number(value: &[u8]) -> Option<(u32, &[u8])> {
    let digits = value
        .iter()
        .position(|ch| !ch.is_ascii_digit())
        .unwrap_or(value.len());
    let (number, tail) = value.split_at(digits);
    if !matches!(number.first(), Some(b'1'..=b'9')) || number.len() > 10 {
        return None;
    }
    let number = number
        .iter()
        .fold(0u64, |acc, ch| acc * 10 + u64::from(ch - b'0'));
    u32::try_from(number).ok().map(|number| (number, tail))
}

fn sequence_item(value: &[u8]) -> Option<(Sequence, &[u8])> {
    match value {
        [b'$', tail @ ..] => Some((Sequence::SavedSearch, tail)),
        [b'*', b':', b'*', tail @ ..] => Some((Sequence::range(None, None), tail)),
        [b'*', b':', tail @ ..] => {
            let (end, tail) = sequence_number(tail)?;
            Some((Sequence::range(None, Some(end)), tail))
        }
        [b'*', tail @ ..] => Some((Sequence::range(None, None), tail)),
        _ => {
            let (start, tail) = sequence_number(value)?;
            match tail {
                [b':', b'*', tail @ ..] => Some((Sequence::range(Some(start), None), tail)),
                [b':', tail @ ..] => {
                    let (end, tail) = sequence_number(tail)?;
                    Some((Sequence::range(Some(start), Some(end)), tail))
                }
                _ => Some((Sequence::Number { value: start }, tail)),
            }
        }
    }
}

/// Lit un ensemble de séquences ; au plus [`MAX_SEQUENCE_RANGES`] éléments.
pub fn parse_sequence_set(value: &[u8]) -> Result<Sequence, ImapParseError> {
    const INVALID: ImapParseError = syntax("Invalid sequence set.");
    let (first, tail) = sequence_item(value).ok_or(INVALID)?;
    let mut rest = match tail {
        [] => return Ok(first),
        [b',', rest @ ..] => rest,
        _ => return Err(INVALID),
    };
    let commas = rest.iter().filter(|&&ch| ch == b',').count();
    if commas + 2 > MAX_SEQUENCE_RANGES {
        return Err(ImapParseError::Limit("Too many sequence set ranges."));
    }
    let mut items = Vec::with_capacity(commas + 2);
    items.push(first);
    loop {
        let (item, tail) = sequence_item(rest).ok_or(INVALID)?;
        items.push(item);
        match tail {
            [b',', tail @ ..] => rest = tail,
            [] => return Ok(Sequence::List { items }),
            _ => return Err(INVALID),
        }
    }
}
