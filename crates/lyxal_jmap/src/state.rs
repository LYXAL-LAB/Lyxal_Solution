// SPDX-License-Identifier: AGPL-3.0-only

//! États d'un compte qui réunit plusieurs collections (carnets, agendas), opaques pour le client. Une
//! seule écriture par état : tout autre texte est refusé, et le client relit tout.
//!
//! * [`ItemsState`], des objets rangés : `1`, ou `1-<numéro>` si la personne a ses propres valeurs,
//!   puis, par collection, `.<marque>-<numéro>`, ou `.<marque>-<numéro>-<départ>` au milieu d'une
//!   suite de pages ;
//! * [`SeenState`], des collections : `1` puis, par collection, `.<identifiant>~<empreinte>` de ce que
//!   la personne en voit.

use crate::{
    method::{ChangesArguments, ChangesResponse, UpdatedProperties},
    types::{Id, MAX_SAFE_INTEGER},
};
use lyxal_crypto::blake3_hex;
use std::{collections::BTreeMap, fmt::Write};

const VERSION: &str = "1";
/// Longueur d'une marque de collection, en chiffres hexadécimaux.
const MARK: usize = 12;
/// Longueur de l'empreinte de ce qu'une personne voit d'une collection.
const SEEN: usize = 8;

/// Ce que le client a d'une collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Received {
    /// Numéro reçu.
    pub since: i64,
    /// Numéro au début de la suite de pages ; égal à `since` hors d'une suite.
    pub base: i64,
}

impl Received {
    /// Tout jusqu'à ce numéro.
    pub fn at(seq: i64) -> Self {
        Self {
            since: seq,
            base: seq,
        }
    }
}

/// État des objets d'un compte.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ItemsState {
    /// Numéro des valeurs propres à la personne, si le compte en a.
    pub personal: Option<i64>,
    /// Par marque de collection.
    pub marks: BTreeMap<String, Received>,
}

/// Marque d'une collection : ce dont elle est faite la rend inconnue s'il change.
pub fn mark(made_of: &[&str]) -> String {
    short(&made_of.join("\n"), MARK)
}

/// Empreinte courte d'un texte.
fn short(text: &str, length: usize) -> String {
    let mut hash = blake3_hex(text.as_bytes());
    hash.truncate(length);
    hash
}

impl ItemsState {
    /// Texte de l'état.
    pub fn write(&self) -> String {
        let mut text = VERSION.to_string();
        if let Some(personal) = self.personal {
            // Écrire dans un texte n'échoue pas
            let _ = write!(text, "-{personal}");
        }
        for (mark, Received { since, base }) in &self.marks {
            let _ = write!(text, ".{mark}-{since}");
            if base != since {
                let _ = write!(text, "-{base}");
            }
        }
        text
    }

    /// État de ce texte ; `None` s'il n'est pas écrit ainsi.
    pub fn read(text: &str) -> Option<Self> {
        let mut parts = text.split('.');
        let personal = match parts.next()?.split_once('-') {
            Some((_, personal)) => Some(number(personal)?),
            None => None,
        };
        let marks = parts.map(|entry| {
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
        let marks = marks.collect::<Option<_>>()?;
        let state = Self { personal, marks };
        (state.write() == text).then_some(state)
    }
}

/// État des collections d'un compte : par identifiant, empreinte de ce que la personne en voit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SeenState(BTreeMap<Id, String>);

impl SeenState {
    /// `seen` : la collection telle que le client la reçoit, en JSON.
    pub fn insert(&mut self, id: Id, seen: &str) {
        self.0.insert(id, short(seen, SEEN));
    }

    /// Texte de l'état.
    pub fn write(&self) -> String {
        let mut text = VERSION.to_string();
        for (id, seen) in &self.0 {
            let _ = write!(text, ".{id}~{seen}");
        }
        text
    }

    /// État de ce texte ; `None` s'il n'est pas écrit ainsi.
    pub fn read(text: &str) -> Option<Self> {
        let all = text.split('.').skip(1).map(|entry| {
            let (id, seen) = entry.split_once('~')?;
            Some((Id::new(id)?, seen.to_string()))
        });
        let state = Self(all.collect::<Option<_>>()?);
        (state.write() == text).then_some(state)
    }

    /// Réponse de `/changes` depuis cet état jusqu'à `now`, page comprise : l'état atteint ne dit que
    /// ce qui a été rendu.
    pub fn changes(
        self,
        now: &Self,
        account_id: Id,
        arguments: ChangesArguments,
    ) -> ChangesResponse {
        let Self(before) = self;
        let mut reached = Self(before.clone());
        let gone = before.keys().filter(|id| !now.0.contains_key(id));
        let changed = now.0.iter();
        let changed = changed.filter(|(id, seen)| before.get(id) != Some(seen));
        let changes = gone.map(|id| (id, None));
        let changes = changes.chain(changed.map(|(id, seen)| (id, Some(seen))));
        let most = arguments.max_changes.unwrap_or(u64::MAX);
        let most = usize::try_from(most).unwrap_or(usize::MAX);
        let (mut created, mut updated, mut destroyed) = (Vec::new(), Vec::new(), Vec::new());
        for (id, seen) in changes.take(most) {
            let known = match seen {
                Some(seen) => reached.0.insert(id.clone(), seen.clone()),
                None => reached.0.remove(id),
            };
            let list = match (seen, known) {
                (None, _) => &mut destroyed,
                (Some(_), Some(_)) => &mut updated,
                (Some(_), None) => &mut created,
            };
            list.push(id.clone());
        }
        ChangesResponse {
            account_id,
            old_state: arguments.since_state,
            new_state: reached.write(),
            has_more_changes: reached != *now,
            created,
            updated,
            destroyed,
            updated_properties: UpdatedProperties::NotApplicable,
        }
    }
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
    fn a_state_of_items_reads_back_one_way_only() {
        let mut state = ItemsState {
            personal: None,
            marks: BTreeMap::from([
                ("aaaaaaaaaaaa".to_string(), Received::at(12)),
                ("bbbbbbbbbbbb".to_string(), Received { since: 9, base: 0 }),
            ]),
        };
        let text = state.write();
        assert_eq!(text, "1.aaaaaaaaaaaa-12.bbbbbbbbbbbb-9-0");
        assert_eq!(ItemsState::read(&text), Some(state.clone()));
        state.personal = Some(0);
        let text = state.write();
        assert_eq!(text, "1-0.aaaaaaaaaaaa-12.bbbbbbbbbbbb-9-0");
        assert_eq!(ItemsState::read(&text), Some(state));
        assert_eq!(ItemsState::read("1"), Some(ItemsState::default()));
        for wrong in [
            "",
            "2",
            "2-1",
            "1-",
            "1-01",
            "1--1",
            "1-1-1",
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
            assert_eq!(ItemsState::read(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_state_of_collections_reads_back_one_way_only() {
        let mut state = SeenState::default();
        assert_eq!(SeenState::read(&state.write()), Some(state.clone()));
        state.insert(Id::new("b").unwrap(), "{}");
        state.insert(Id::new("a-_").unwrap(), "{}");
        let text = state.write();
        assert_eq!(SeenState::read(&text), Some(state));
        for wrong in ["", "1.a", "1.é~00", "1.b~0.a~0", "2", "1-1"] {
            assert_eq!(SeenState::read(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn pages_of_changes_lead_to_the_present() {
        let state = |all: &[(&str, &str)]| {
            let mut state = SeenState::default();
            for (id, seen) in all {
                state.insert(Id::new(*id).unwrap(), seen);
            }
            state
        };
        let now = state(&[("b", "2"), ("c", "1"), ("d", "1")]);
        let mut since = state(&[("a", "1"), ("b", "1"), ("c", "1")]);
        let mut pages = Vec::new();
        loop {
            let arguments = ChangesArguments {
                since_state: since.write(),
                max_changes: Some(1),
            };
            let page = since.changes(&now, Id::new("x").unwrap(), arguments);
            pages.push([&page.created, &page.updated, &page.destroyed].map(Vec::len));
            since = SeenState::read(&page.new_state).unwrap();
            if !page.has_more_changes {
                break;
            }
        }
        assert_eq!(pages, [[0, 0, 1], [0, 1, 0], [1, 0, 0]]);
        assert_eq!(since, now);
    }
}
