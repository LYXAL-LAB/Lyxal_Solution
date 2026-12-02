// SPDX-License-Identifier: AGPL-3.0-only

//! `SORT` et `UID SORT` (RFC 5256 §3), `SORT=DISPLAY` (RFC 5957), `ESORT` (RFC 5267 §3) :
//! arguments lus et réponses `* SORT` ou `* ESEARCH`.
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart `imap-proto` (`Sort`, `Comparator` de
//! `protocol/search.rs`), sans code repris : la réponse `ESEARCH` est celle de `SEARCH`
//! ([`super::search::Response`]), écrite dans l'ordre du tri.

use super::push_int;
use super::search::{Response as SearchResponse, ResultOption, SearchKey};

/// Critère de tri (RFC 5256 §3, RFC 5957 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortCriterion {
    /// `ARRIVAL` : date interne.
    Arrival,
    /// `CC` : partie locale de la première adresse de `Cc`.
    Cc,
    /// `DATE` : date de `Date` (date interne à défaut).
    Date,
    /// `FROM` : partie locale de la première adresse de `From`.
    From,
    /// `SIZE` : taille.
    Size,
    /// `SUBJECT` : sujet de base.
    Subject,
    /// `TO` : partie locale de la première adresse de `To`.
    To,
    /// `DISPLAYFROM` (RFC 5957).
    DisplayFrom,
    /// `DISPLAYTO` (RFC 5957).
    DisplayTo,
}

impl SortCriterion {
    /// Critère nommé, sans égard à la casse ; `None` s'il est inconnu.
    pub fn parse(name: &[u8]) -> Option<Self> {
        [
            (&b"ARRIVAL"[..], SortCriterion::Arrival),
            (b"CC", SortCriterion::Cc),
            (b"DATE", SortCriterion::Date),
            (b"FROM", SortCriterion::From),
            (b"SIZE", SortCriterion::Size),
            (b"SUBJECT", SortCriterion::Subject),
            (b"TO", SortCriterion::To),
            (b"DISPLAYFROM", SortCriterion::DisplayFrom),
            (b"DISPLAYTO", SortCriterion::DisplayTo),
        ]
        .into_iter()
        .find_map(|(candidate, criterion)| {
            name.eq_ignore_ascii_case(candidate).then_some(criterion)
        })
    }
}

/// Critère et sens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Comparator {
    /// Critère.
    pub criterion: SortCriterion,
    /// `REVERSE` devant le critère.
    pub reverse: bool,
}

/// Arguments de `SORT`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Critères de tri, dans l'ordre (le premier l'emporte), au moins un.
    pub comparators: Vec<Comparator>,
    /// Options de `RETURN` (RFC 5267 §3), sans doublon ; vide avec `is_esearch` : `ALL`.
    pub result_options: Vec<ResultOption>,
    /// Critères de recherche (comme `SEARCH`).
    pub criteria: SearchKey,
    /// Réponse `ESEARCH` (`RETURN` donné).
    pub is_esearch: bool,
    /// Forme `UID SORT`.
    pub is_uid: bool,
}

/// Réponse à `SORT` : `* SORT …` ou, avec `RETURN`, `* ESEARCH …` (RFC 5267 §3.2 : `MIN` et
/// `MAX` sont le premier et le dernier dans l'ordre du tri ; `ALL` suit l'ordre du tri).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// Forme `UID SORT`.
    pub is_uid: bool,
    /// Réponse `ESEARCH`.
    pub is_esearch: bool,
    /// Numéros ou UID dans l'ordre du tri (`ALL`, ou liste de `SORT`).
    pub ids: Vec<u32>,
    /// `MIN`.
    pub min: Option<u32>,
    /// `MAX`.
    pub max: Option<u32>,
    /// `COUNT`.
    pub count: Option<u32>,
    /// `MODSEQ` le plus haut des messages trouvés (critère `MODSEQ` donné, RFC 7162 §3.1.5).
    pub highest_modseq: Option<u64>,
}

impl Response {
    /// Écrit la réponse ; `tag` : étiquette de la commande (corrélateur de `ESEARCH`).
    pub fn serialize_into(&self, buf: &mut Vec<u8>, tag: &str) {
        if self.is_esearch {
            SearchResponse {
                is_uid: self.is_uid,
                is_esearch: true,
                ids: self.ids.clone(),
                min: self.min,
                max: self.max,
                count: self.count,
                highest_modseq: self.highest_modseq,
            }
            .serialize_into(buf, tag);
            return;
        }
        buf.extend_from_slice(b"* SORT");
        for id in &self.ids {
            buf.push(b' ');
            push_int(buf, *id);
        }
        if let Some(modseq) = self.highest_modseq {
            buf.extend_from_slice(b" (MODSEQ ");
            push_int(buf, modseq);
            buf.push(b')');
        }
        buf.extend_from_slice(b"\r\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_and_esort_responses_keep_the_sort_order() {
        let mut buf = Vec::new();
        Response {
            is_uid: false,
            is_esearch: false,
            ids: vec![5, 3, 4],
            min: None,
            max: None,
            count: None,
            highest_modseq: Some(9),
        }
        .serialize_into(&mut buf, "a");
        assert_eq!(buf, b"* SORT 5 3 4 (MODSEQ 9)\r\n");
        buf.clear();
        Response {
            is_uid: true,
            is_esearch: true,
            ids: vec![7, 2, 3, 4, 1],
            min: Some(7),
            max: Some(1),
            count: Some(5),
            highest_modseq: None,
        }
        .serialize_into(&mut buf, "b");
        assert_eq!(
            buf,
            b"* ESEARCH (TAG \"b\") UID MIN 7 MAX 1 ALL 7,2:4,1 COUNT 5\r\n".as_slice()
        );
        assert_eq!(
            SortCriterion::parse(b"displayFrom"),
            Some(SortCriterion::DisplayFrom)
        );
        assert_eq!(SortCriterion::parse(b"REVERSE"), None);
    }
}
