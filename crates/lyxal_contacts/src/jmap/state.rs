// SPDX-License-Identifier: AGPL-3.0-only

//! États JMAP, opaques pour le client. Une seule écriture par état : tout autre texte est refusé, et
//! le client relit tout.
//!
//! * `ContactCard` : `1` puis, par carnet, `.<marque>-<numéro>`, ou `.<marque>-<numéro>-<départ>` au
//!   milieu d'une suite de pages. La marque vient du carnet et de son époque : un carnet qui change
//!   d'époque devient inconnu ;
//! * `AddressBook` : `1` puis, par carnet, `.<identifiant>~<empreinte>` de ce que la personne en voit.

use crate::models::{AccountBook, ContactsRecordId};
use lyxal_crypto::blake3_hex;
use lyxal_jmap::types::{Id, MAX_SAFE_INTEGER};
use lyxal_surreal::ToSql;
use std::{collections::BTreeMap, fmt::Write};

const VERSION: &str = "1";
/// Longueur d'une marque de carnet, en chiffres hexadécimaux.
const MARK: usize = 12;
/// Longueur de l'empreinte de ce qu'une personne voit d'un carnet.
const SEEN: usize = 8;

/// Ce que le client a d'un carnet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Received {
    /// Numéro reçu.
    pub(super) since: i64,
    /// Numéro au début de la suite de pages ; égal à `since` hors d'une suite.
    pub(super) base: i64,
}

impl Received {
    pub(super) fn at(seq: i64) -> Self {
        Self {
            since: seq,
            base: seq,
        }
    }
}

/// État des fiches d'un compte, par marque de carnet.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct CardState(pub(super) BTreeMap<String, Received>);

/// Marque d'un carnet à son époque.
pub(super) fn card_mark(book: &ContactsRecordId, epoch: &str) -> String {
    short(&format!("{}\n{epoch}", book.to_sql()), MARK)
}

pub(super) fn mark(book: &AccountBook) -> String {
    card_mark(&book.id, &book.epoch)
}

/// Empreinte courte d'un texte.
fn short(text: &str, length: usize) -> String {
    let mut hash = blake3_hex(text.as_bytes());
    hash.truncate(length);
    hash
}

impl CardState {
    pub(super) fn write(&self) -> String {
        let mut text = VERSION.to_string();
        for (mark, Received { since, base }) in &self.0 {
            // Écrire dans un texte n'échoue pas
            let _ = write!(text, ".{mark}-{since}");
            if base != since {
                let _ = write!(text, "-{base}");
            }
        }
        text
    }

    pub(super) fn read(text: &str) -> Option<Self> {
        let marks = entries(text)?.map(|entry| {
            let (mark, numbers) = entry.split_once('-')?;
            let received = match numbers.split_once('-') {
                None => Received::at(number(numbers)?),
                Some((since, base)) => Received {
                    since: number(since)?,
                    base: number(base)?,
                },
            };
            Some((mark.to_string(), received))
        });
        let state = Self(marks.collect::<Option<_>>()?);
        (state.write() == text).then_some(state)
    }
}

/// État des carnets d'un compte : par identifiant, empreinte de ce que la personne en voit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct BookState(pub(super) BTreeMap<Id, String>);

impl BookState {
    /// `seen` : carnet tel que le client le reçoit, en JSON.
    pub(super) fn insert(&mut self, id: Id, seen: &str) {
        self.0.insert(id, short(seen, SEEN));
    }

    pub(super) fn write(&self) -> String {
        let mut text = VERSION.to_string();
        for (id, seen) in &self.0 {
            let _ = write!(text, ".{id}~{seen}");
        }
        text
    }

    pub(super) fn read(text: &str) -> Option<Self> {
        let books = entries(text)?.map(|entry| {
            let (id, seen) = entry.split_once('~')?;
            Some((Id::new(id)?, seen.to_string()))
        });
        let state = Self(books.collect::<Option<_>>()?);
        (state.write() == text).then_some(state)
    }
}

/// Carnets d'un état de cette version.
fn entries(text: &str) -> Option<impl Iterator<Item = &str>> {
    let mut parts = text.split('.');
    (parts.next() == Some(VERSION)).then_some(parts)
}

fn number(text: &str) -> Option<i64> {
    let read: u64 = text.parse().ok()?;
    i64::try_from(read.min(MAX_SAFE_INTEGER)).ok()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn a_card_state_reads_back_one_way_only() {
        let state = CardState(BTreeMap::from([
            ("aaaaaaaaaaaa".to_string(), Received::at(12)),
            ("bbbbbbbbbbbb".to_string(), Received { since: 9, base: 0 }),
        ]));
        let text = state.write();
        assert_eq!(text, "1.aaaaaaaaaaaa-12.bbbbbbbbbbbb-9-0");
        assert_eq!(CardState::read(&text), Some(state));
        assert_eq!(CardState::read("1"), Some(CardState::default()));
        for wrong in [
            "",
            "2",
            "1.",
            "1.a",
            "1.a-",
            "1.a-01",
            "1.a--1",
            "1.a-5-5",
            "1.b-1.a-1",
            "1.a-1.a-1",
            "1.a-1-0-0",
            "1.a-9007199254740992",
        ] {
            assert_eq!(CardState::read(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_book_state_reads_back_one_way_only() {
        let mut state = BookState::default();
        assert_eq!(BookState::read(&state.write()), Some(state.clone()));
        state.insert(Id::new("b").unwrap(), "{}");
        state.insert(Id::new("a-_").unwrap(), "{}");
        let text = state.write();
        assert_eq!(BookState::read(&text), Some(state));
        for wrong in ["", "1.a", "1.é~00", "1.b~0.a~0", "2"] {
            assert_eq!(BookState::read(wrong), None, "{wrong}");
        }
    }
}
