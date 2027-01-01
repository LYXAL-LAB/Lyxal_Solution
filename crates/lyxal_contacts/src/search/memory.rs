// SPDX-License-Identifier: AGPL-3.0-only

//! Ce qu'une recherche garde en mémoire, et ce que cela pèse.

use super::{CardOrder, CardSort, SearchError};
use crate::{
    models::{ContactsDatetime, LightCard},
    text::timestamp,
};
use lyxal_dav::query::fold;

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

/// Place d'une page de fiches lue de la base, ou des textes ouverts ensemble ; une fois tout lu, place
/// du tri et du résultat.
pub const FIXED_BYTES: u64 = 12 * 1024 * 1024;

/// Place d'une fiche gardée, avec son identifiant mais sans sa clé de tri ni son contenu : 48 octets
/// dans un arbre rempli à moitié au moins, et deux allocations.
pub(super) const FOUND_BYTES: u64 = 160;
/// Place d'un texte d'une liste, sans ses octets.
const TEXT_BYTES: usize = 40;

/// Octets d'une fiche gardée pour que son texte tranche.
pub(super) fn weight(card: &LightCard) -> u64 {
    let names = [&card.given, &card.surname, &card.organization];
    let names = names.into_iter().flatten().map(String::capacity);
    let lists = card.emails.iter().chain(&card.members);
    let lists = lists.map(|one| TEXT_BYTES + one.capacity());
    let texts = [&card.uid, &card.kind, &card.display_name];
    let texts = texts.into_iter().map(String::capacity);
    let bytes: usize = names.chain(lists).chain(texts).sum();
    (size_of::<LightCard>() + bytes) as u64
}

/// Ce que les tris comparent d'une fiche, en octets dont l'ordre est celui demandé : par tri, 0 sans
/// valeur, sinon 1 puis la valeur ; octets inversés si le tri est descendant.
pub(super) fn sort_key(card: &LightCard, sort: &[CardSort]) -> Box<[u8]> {
    let mut bytes = Vec::new();
    for sort in sort {
        let start = bytes.len();
        match sort.by {
            CardOrder::Created => date(card.created.as_ref(), &mut bytes),
            CardOrder::Updated => date(card.updated.as_ref(), &mut bytes),
            CardOrder::Given => name(card.given.as_deref(), &mut bytes),
            CardOrder::Surname => name(card.surname.as_deref(), &mut bytes),
        }
        if sort.descending {
            bytes[start..].iter_mut().for_each(|byte| *byte = !*byte);
        }
    }
    bytes.into()
}

fn date(at: Option<&ContactsDatetime>, bytes: &mut Vec<u8>) {
    let Some(at) = at.and_then(timestamp) else {
        return bytes.push(0);
    };
    bytes.push(1);
    // Signe inversé : une date d'avant 1970 vient avant
    let order = at.as_nanosecond() ^ i128::MIN;
    bytes.extend(order.to_be_bytes());
}

/// Sans casse ni accents, clos par un zéro : `Al` vient avant `Alba`, quel que soit le tri suivant.
fn name(name: Option<&str>, bytes: &mut Vec<u8>) {
    let Some(name) = name else {
        return bytes.push(0);
    };
    bytes.push(1);
    bytes.extend(fold(name).bytes().filter(|byte| *byte != 0));
    bytes.push(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ContactsRecordId;

    fn card(given: Option<&str>, surname: Option<&str>, created: Option<&str>) -> LightCard {
        LightCard {
            id: ContactsRecordId::new("contacts_card", "a"),
            book: ContactsRecordId::new("contacts_book", "a"),
            uid: "a".into(),
            kind: "individual".into(),
            display_name: String::new(),
            given: given.map(str::to_string),
            surname: surname.map(str::to_string),
            organization: None,
            emails: Vec::new(),
            members: Vec::new(),
            created: created.map(|at| at.parse().unwrap()),
            updated: None,
            size: 1,
        }
    }

    #[test]
    fn a_key_orders_as_its_values() {
        let by = |by, descending| CardSort { by, descending };
        let names = [
            None,
            Some(""),
            Some("Al"),
            Some("ÂL B"),
            Some("alba"),
            Some("Zoé"),
        ];
        let dates = [
            None,
            Some("1950-01-01T00:00:00Z"),
            Some("2020-01-01T00:00:00Z"),
            Some("2020-01-01T00:00:01Z"),
        ];
        let names = names.map(|one| card(None, one, None));
        let dates = dates.map(|one| card(None, None, one));
        for (cards, order) in [
            (&names[..], CardOrder::Surname),
            (&dates[..], CardOrder::Created),
        ] {
            for pair in cards.windows(2) {
                let keys =
                    |descending| [0, 1].map(|n| sort_key(&pair[n], &[by(order, descending)]));
                let [one, other] = keys(false);
                assert!(one < other, "{one:?} {other:?}");
                let [one, other] = keys(true);
                assert!(one > other, "{one:?} {other:?}");
            }
        }
        // Le second tri ne compte qu'à égalité du premier
        let sort = [by(CardOrder::Surname, true), by(CardOrder::Given, false)];
        let key = |given, surname| sort_key(&card(given, surname, None), &sort);
        assert!(key(Some("z"), Some("Alba")) < key(Some("a"), Some("Al")));
        assert!(key(Some("a"), Some("AL")) < key(Some("b"), Some("al")));
    }
}
