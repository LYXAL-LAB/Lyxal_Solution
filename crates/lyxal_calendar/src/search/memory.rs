// SPDX-License-Identifier: AGPL-3.0-only

//! Ce qu'une recherche garde en mémoire, et ce que cela pèse.

use super::{EventOrder, EventSort, SearchError};
use crate::{models::EventRow, object::timestamp, CalendarError};
use jiff::Timestamp;
use lyxal_dav::jscalendar::RecurrenceKey;
use surrealdb::types::RecordIdKey;

/// Place en mémoire d'une recherche.
pub trait Room: Send + Sized + 'static {
    /// Prend `bytes` octets de plus.
    ///
    /// # Errors
    ///
    /// [`SearchError::NoRoom`] ou [`SearchError::Busy`].
    fn take(&mut self, bytes: u64) -> Result<(), SearchError>;

    /// Confie tout ce qui a été pris à un calcul, qui peut survivre à la recherche.
    fn hand_over(&mut self) -> Self;

    /// Reprend ce que [`Self::hand_over`] a confié.
    fn take_back(&mut self, held: Self);
}

/// Place d'une page d'événements lue de la base, ou des textes ouverts ensemble ; une fois tout lu,
/// place du tri et du résultat.
pub const FIXED_BYTES: u64 = 12 * 1024 * 1024;

/// Place d'une réponse gardée, avec son identifiant mais sans sa clé de tri ni son contenu : 64
/// octets dans un arbre rempli à moitié au moins, et deux allocations.
const FOUND_BYTES: u64 = 192;
/// Place d'une date et d'un texte d'une liste, sans ses octets.
const DATE_BYTES: usize = 32;
const TEXT_BYTES: usize = 40;

/// Réponse : l'ordre de ses champs est celui du résultat.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Hit {
    pub(super) key: Box<[u8]>,
    /// Fiche, sans sa table.
    pub(super) id: String,
    pub(super) instance: Option<RecurrenceKey>,
}

impl Hit {
    /// Octets à réserver pour la garder.
    pub(super) fn bytes(&self) -> u64 {
        FOUND_BYTES + self.key.len() as u64
    }
}

/// Événement que ce qui est en clair n'écarte pas.
pub(super) enum Kept {
    /// Trouvé : seules ses réponses sont gardées.
    Found(Vec<Hit>),
    /// Au texte de trancher.
    Unsure(Box<EventRow>),
}

impl Kept {
    /// Octets à réserver pour le garder.
    pub(super) fn bytes(&self) -> u64 {
        match self {
            Self::Found(hits) => FOUND_BYTES + hits.iter().map(Hit::bytes).sum::<u64>(),
            Self::Unsure(row) => FOUND_BYTES + weight(row),
        }
    }
}

/// Identifiant d'un événement, sans sa table : toujours un texte.
pub(super) fn name(row: &EventRow) -> Result<String, CalendarError> {
    match &row.id.key {
        RecordIdKey::String(name) => Ok(name.clone()),
        _ => Err(CalendarError::Interrupted),
    }
}

fn weight(row: &EventRow) -> u64 {
    let dates = row.exact.as_ref().map_or(0, Vec::capacity) * DATE_BYTES;
    let instances = row.instances.iter().flatten();
    let instances = instances.map(|one| TEXT_BYTES + one.capacity());
    let bytes = row.uid.capacity() + row.privacy.capacity() + dates + instances.sum::<usize>();
    (size_of::<EventRow>() + bytes) as u64
}

/// Ce que les tris comparent, en octets dont l'ordre est celui demandé : par tri, 0 sans valeur,
/// sinon 1 puis la valeur ; octets inversés si le tri est descendant.
pub(super) fn sort_key(row: &EventRow, start: Option<Timestamp>, sort: &[EventSort]) -> Box<[u8]> {
    let mut bytes = Vec::new();
    for sort in sort {
        let from = bytes.len();
        match sort.by {
            EventOrder::Id => match &row.id.key {
                RecordIdKey::String(name) => text(name, &mut bytes),
                _ => bytes.push(0),
            },
            EventOrder::Uid => text(&row.uid, &mut bytes),
            EventOrder::Start => date(start, &mut bytes),
            EventOrder::Created => date(row.event_created.as_ref().and_then(timestamp), &mut bytes),
            EventOrder::Updated => date(row.event_updated.as_ref().and_then(timestamp), &mut bytes),
        }
        if sort.descending {
            bytes[from..].iter_mut().for_each(|byte| *byte = !*byte);
        }
    }
    bytes.into()
}

fn date(at: Option<Timestamp>, bytes: &mut Vec<u8>) {
    let Some(at) = at else {
        return bytes.push(0);
    };
    bytes.push(1);
    // Signe inversé : une date d'avant 1970 vient avant
    let order = at.as_nanosecond() ^ i128::MIN;
    bytes.extend(order.to_be_bytes());
}

/// Clos par un zéro : `a` vient avant `ab`, quel que soit le tri suivant.
fn text(text: &str, bytes: &mut Vec<u8>) {
    bytes.push(1);
    bytes.extend(text.bytes().filter(|byte| *byte != 0));
    bytes.push(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::CalendarRecordId;

    fn row(id: &str, uid: &str, created: Option<&str>) -> EventRow {
        let at = || "2027-01-01T00:00:00Z".parse().unwrap();
        EventRow {
            id: CalendarRecordId::new("calendar_object", id),
            collection: CalendarRecordId::new("calendar_collection", "a"),
            uid: uid.into(),
            starts_at: at(),
            ends_at: at(),
            recurring: false,
            exact: None,
            instances: None,
            privacy: "public".into(),
            event_created: created.map(|at| at.parse().unwrap()),
            event_updated: None,
            size: 1,
            seq: 1,
        }
    }

    #[test]
    fn a_key_orders_as_its_values() {
        let by = |by, descending| EventSort { by, descending };
        let old = Some("1950-01-01T00:00:00Z");
        let new = Some("2020-01-01T00:00:00Z");
        let texts = ["", "a", "a b", "ab", "b"];
        let uids = texts.map(|one| (row("a", one, None), None));
        let ids = texts.map(|one| (row(one, "a", None), None));
        let created = [None, old, new].map(|one| (row("a", "a", one), None));
        let starts = [None, old, new].map(|one| one.map(|at| at.parse().unwrap()));
        let starts = starts.map(|one| (row("a", "a", None), one));
        for (rows, order) in [
            (&uids[..], EventOrder::Uid),
            (&ids[..], EventOrder::Id),
            (&created[..], EventOrder::Created),
            (&starts[..], EventOrder::Start),
        ] {
            for pair in rows.windows(2) {
                let keys = |descending| {
                    let key = |(row, start): &_| sort_key(row, *start, &[by(order, descending)]);
                    [key(&pair[0]), key(&pair[1])]
                };
                let [one, other] = keys(false);
                assert!(one < other, "{one:?} {other:?}");
                let [one, other] = keys(true);
                assert!(one > other, "{one:?} {other:?}");
            }
        }
        // Le second tri ne compte qu'à égalité du premier
        let sort = [by(EventOrder::Uid, true), by(EventOrder::Created, false)];
        let key = |uid, created| sort_key(&row("a", uid, created), None, &sort);
        assert!(key("ab", new) < key("a", old));
        assert!(key("a", old) < key("a", new));
    }
}
