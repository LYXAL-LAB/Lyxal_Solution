/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/search.rs`,
// commit 3adead9). Changements : critères en arbre borné ([`SearchKey`], plan §4.3) au lieu
// d'une liste à marqueurs `And`/`Or`/`Not`/`End` ; tri (`SORT`, écarté au lot 8, X3) et
// critères `UIDAFTER` / `UIDBEFORE` (`MESSAGELIMIT`, non annoncé) retirés ; dates en
// `time::Date` ; identifiants `EMAILID` / `THREADID` contrôlés (RFC 8474).

//! `SEARCH` (RFC 9051 §6.4.4 ; RFC 4731, RFC 5182, RFC 5032, RFC 7162, RFC 8474).

use time::Date;

use super::{push_int, quoted_string, serialize_sequence, ObjectId};
use crate::imap::{Flag, Sequence};

/// Arguments de `SEARCH`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Options de `RETURN` (RFC 4731), sans doublon ; vide avec `is_esearch` : `ALL`.
    pub result_options: Vec<ResultOption>,
    /// Critères : un `And` des critères de premier niveau (ou le critère seul).
    pub criteria: SearchKey,
    /// Réponse `ESEARCH` (`RETURN` donné, ou session IMAP4rev2).
    pub is_esearch: bool,
    /// Forme `UID SEARCH`.
    pub is_uid: bool,
}

/// Option de `RETURN`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultOption {
    /// `MIN`.
    Min,
    /// `MAX`.
    Max,
    /// `ALL`.
    All,
    /// `COUNT`.
    Count,
    /// `SAVE` (RFC 5182).
    Save,
}

/// Portée d'un critère `MODSEQ` sur les métadonnées d'un drapeau (RFC 7162 §3.1.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryType {
    /// `priv`.
    Private,
    /// `shared`.
    Shared,
    /// `all`.
    All,
}

/// Critère de recherche. Arbre borné : [`crate::imap::MAX_SEARCH_DEPTH`] niveaux,
/// [`crate::imap::MAX_SEARCH_KEYS`] nœuds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchKey {
    /// `ALL`.
    All,
    /// `ANSWERED`.
    Answered,
    /// `DELETED`.
    Deleted,
    /// `DRAFT`.
    Draft,
    /// `FLAGGED`.
    Flagged,
    /// `SEEN`.
    Seen,
    /// `UNANSWERED`.
    Unanswered,
    /// `UNDELETED`.
    Undeleted,
    /// `UNDRAFT`.
    Undraft,
    /// `UNFLAGGED`.
    Unflagged,
    /// `UNSEEN`.
    Unseen,
    /// `RECENT` (rev1 ; jamais vrai, décision I16).
    Recent,
    /// `NEW` (rev1 : `RECENT UNSEEN`).
    New,
    /// `OLD` (rev1 : `NOT RECENT`).
    Old,
    /// `KEYWORD flag`.
    Keyword(Flag),
    /// `UNKEYWORD flag`.
    Unkeyword(Flag),
    /// `BCC texte`.
    Bcc(String),
    /// `BODY texte`.
    Body(String),
    /// `CC texte`.
    Cc(String),
    /// `FROM texte`.
    From(String),
    /// `SUBJECT texte`.
    Subject(String),
    /// `TEXT texte`.
    Text(String),
    /// `TO texte`.
    To(String),
    /// `HEADER champ texte`.
    Header(String, String),
    /// `BEFORE date` (date de réception).
    Before(Date),
    /// `ON date`.
    On(Date),
    /// `SINCE date`.
    Since(Date),
    /// `SENTBEFORE date` (champ `Date`).
    SentBefore(Date),
    /// `SENTON date`.
    SentOn(Date),
    /// `SENTSINCE date`.
    SentSince(Date),
    /// `LARGER n`.
    Larger(u64),
    /// `SMALLER n`.
    Smaller(u64),
    /// `OLDER n` secondes (RFC 5032).
    Older(u32),
    /// `YOUNGER n` secondes (RFC 5032).
    Younger(u32),
    /// Ensemble de numéros de séquence (ou `$`).
    SequenceSet(Sequence),
    /// `UID ensemble`.
    Uid(Sequence),
    /// `MODSEQ [entrée portée] n` (RFC 7162).
    ModSeq {
        /// Numéro de modification minimal.
        modseq: u64,
        /// Entrée `/flags/<drapeau>` et sa portée.
        entry: Option<(Flag, EntryType)>,
    },
    /// `EMAILID id` (RFC 8474).
    EmailId(ObjectId),
    /// `THREADID id` (RFC 8474).
    ThreadId(ObjectId),
    /// Tous les critères (premier niveau, parenthèses).
    And(Vec<SearchKey>),
    /// `OR a b`.
    Or(Box<SearchKey>, Box<SearchKey>),
    /// `NOT a`.
    Not(Box<SearchKey>),
}

/// Réponse à `SEARCH` : `* SEARCH …` (rev1 sans `RETURN`) ou `* ESEARCH …` (RFC 4731).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// Forme `UID SEARCH` (`UID` dans `ESEARCH`).
    pub is_uid: bool,
    /// Réponse `ESEARCH`.
    pub is_esearch: bool,
    /// Numéros ou UID trouvés, croissants (`ALL`, ou liste de `SEARCH`).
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
            buf.extend_from_slice(b"* ESEARCH (TAG ");
            quoted_string(buf, tag);
            buf.push(b')');
            if self.is_uid {
                buf.extend_from_slice(b" UID");
            }
            if let Some(min) = self.min {
                buf.extend_from_slice(b" MIN ");
                push_int(buf, min);
            }
            if let Some(max) = self.max {
                buf.extend_from_slice(b" MAX ");
                push_int(buf, max);
            }
            if !self.ids.is_empty() {
                buf.extend_from_slice(b" ALL ");
                serialize_sequence(buf, &self.ids);
            }
            if let Some(count) = self.count {
                buf.extend_from_slice(b" COUNT ");
                push_int(buf, count);
            }
            if let Some(modseq) = self.highest_modseq {
                buf.extend_from_slice(b" MODSEQ ");
                push_int(buf, modseq);
            }
        } else {
            buf.extend_from_slice(b"* SEARCH");
            for id in &self.ids {
                buf.push(b' ');
                push_int(buf, *id);
            }
            if let Some(modseq) = self.highest_modseq {
                buf.extend_from_slice(b" (MODSEQ ");
                push_int(buf, modseq);
                buf.push(b')');
            }
        }
        buf.extend_from_slice(b"\r\n");
    }
}
