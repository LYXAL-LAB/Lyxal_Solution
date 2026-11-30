// SPDX-License-Identifier: AGPL-3.0-only

//! Vue du dossier sélectionné (plan du lot 8, §8, décision I8) : les UID connus du logiciel,
//! dans un ensemble compressé `RoaringBitmap` (numéro de séquence → UID par `select`, UID →
//! numéro par `rank`), le numéro de modification de référence, les effacements pas encore
//! annoncés et les changements de drapeaux à annoncer.
//!
//! Règles de la RFC 9051 §7.5.1 (sur le modèle de Stalwart `core/view.rs` et de Mox) : les
//! numéros de séquence ne changent qu'au moment où la session écrit l'`EXPUNGE` ; un effacement
//! n'est jamais annoncé pendant `FETCH`, `STORE` ou `SEARCH` non UID ; `EXISTS` ne décroît
//! jamais sans `EXPUNGE`.
//!
//! La vue est tenue à jour par `fn::mail_message_changes` (changements du dossier depuis le
//! numéro de référence, pierres tombales comprises), relue à `SELECT`, `NOOP`, `CHECK`, après
//! chaque écriture de la session, et quand le hub des notifications signale un changement du
//! compte (à la fin d'une commande ou pendant la veille). Une session `CONDSTORE` reçoit le
//! `MODSEQ` des drapeaux changés ; une session `QRESYNC` reçoit `VANISHED` au lieu d'`EXPUNGE`
//! (RFC 7162 §3.1, §3.2.10).
//!
//! Résultat gardé par `SEARCH … RETURN (SAVE)` (`SEARCHRES`, RFC 5182, sous-lot 8e) : les UID
//! trouvés, désignés ensuite par `$` ; vide à la sélection ; les messages effacés en sortent
//! (seuls les UID encore connus de la vue sont rendus).

use lyxal_mail_proto::imap::response::{push_int, serialize_sequence, ObjectId};
use lyxal_mail_proto::imap::{Flag, Keyword, ResponseCode, Sequence, StatusResponse};
use roaring::RoaringBitmap;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::models::{ChangedMessage, MessageChanges, MessageFlagsRow};

/// Tailles `BINARY.SIZE` gardées au plus pendant une sélection (§9.4).
pub(crate) const MAX_BINARY_SIZES: usize = 10_000;

/// Drapeaux d'un message, sous la forme d'IMAP.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct FlagState {
    pub(crate) seen: bool,
    pub(crate) answered: bool,
    pub(crate) flagged: bool,
    pub(crate) deleted: bool,
    pub(crate) draft: bool,
    pub(crate) keywords: Vec<String>,
}

impl FlagState {
    /// Liste des drapeaux (système puis mots-clés).
    pub(crate) fn flags(&self) -> Vec<Flag> {
        let mut flags = Vec::with_capacity(5 + self.keywords.len());
        for (set, flag) in [
            (self.seen, Flag::Seen),
            (self.answered, Flag::Answered),
            (self.flagged, Flag::Flagged),
            (self.deleted, Flag::Deleted),
            (self.draft, Flag::Draft),
        ] {
            if set {
                flags.push(flag);
            }
        }
        flags.extend(keyword_flags(&self.keywords));
        flags
    }
}

impl From<&MessageFlagsRow> for FlagState {
    fn from(row: &MessageFlagsRow) -> Self {
        Self {
            seen: row.seen,
            answered: row.answered,
            flagged: row.flagged,
            deleted: row.deleted,
            draft: row.draft,
            keywords: row.keywords.clone(),
        }
    }
}

impl From<&ChangedMessage> for FlagState {
    fn from(row: &ChangedMessage) -> Self {
        Self {
            seen: row.seen,
            answered: row.answered,
            flagged: row.flagged,
            deleted: row.deleted,
            draft: row.draft,
            keywords: row.keywords.clone(),
        }
    }
}

/// Mots-clés rangés → drapeaux d'IMAP (un mot-clé illisible comme atome est ignoré).
pub(crate) fn keyword_flags(keywords: &[String]) -> impl Iterator<Item = Flag> + '_ {
    keywords
        .iter()
        .filter_map(|keyword| Keyword::new(keyword).map(Flag::Keyword))
}

/// Ce que la session permet d'écrire avec les réponses non sollicitées.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) struct UpdateMode {
    /// Effacements annoncés (jamais pendant `FETCH`, `STORE` ou `SEARCH` non UID).
    pub(crate) allow_expunge: bool,
    /// `CONDSTORE` actif : `MODSEQ` joint aux drapeaux changés.
    pub(crate) condstore: bool,
    /// `QRESYNC` actif : `VANISHED` au lieu d'`EXPUNGE`.
    pub(crate) qresync: bool,
}

/// `* n FETCH (FLAGS (…) UID u [MODSEQ (m)])`.
pub(crate) fn write_flags_fetch(
    out: &mut Vec<u8>,
    sequence: u32,
    uid: u32,
    state: &FlagState,
    modseq: Option<i64>,
) {
    out.extend_from_slice(b"* ");
    push_int(out, sequence);
    out.extend_from_slice(b" FETCH (");
    Flag::write_fetch_item(out, state.flags().iter());
    out.extend_from_slice(b" UID ");
    push_int(out, uid);
    if let Some(modseq) = modseq {
        out.extend_from_slice(b" MODSEQ (");
        push_int(out, u64::try_from(modseq).unwrap_or(0));
        out.push(b')');
    }
    out.extend_from_slice(b")\r\n");
}

/// Intervalles fermés et croissants des UID d'un ensemble compressé.
pub(crate) fn bitmap_ranges(uids: &RoaringBitmap) -> Vec<(u32, u32)> {
    let mut ranges: Vec<(u32, u32)> = Vec::new();
    for uid in uids {
        match ranges.last_mut() {
            Some(last) if last.1.checked_add(1) == Some(uid) => last.1 = uid,
            _ => ranges.push((uid, uid)),
        }
    }
    ranges
}

/// UID d'un nombre rangé en entier signé ; `None` hors de 1 à 2^32 - 1.
pub(crate) fn uid_of(value: i64) -> Option<u32> {
    u32::try_from(value).ok().filter(|uid| *uid > 0)
}

/// Vue d'un dossier sélectionné.
#[derive(Debug)]
pub(crate) struct SelectedMailbox {
    /// Dossier (`mail_mailbox:<clé>`).
    pub(crate) id: String,
    /// `MAILBOXID` (RFC 8474), si la clé du dossier en est un valide.
    pub(crate) object_id: Option<ObjectId>,
    /// `EXAMINE` : aucune écriture, aucun `\Seen` posé.
    pub(crate) read_only: bool,
    /// `UIDVALIDITY`.
    pub(crate) uid_validity: u32,
    /// UID connus du logiciel (effacements non annoncés compris).
    pub(crate) uids: RoaringBitmap,
    /// Numéro de modification jusqu'auquel la vue est à jour.
    pub(crate) modseq: i64,
    /// Effacés en base, pas encore annoncés.
    pending_expunge: RoaringBitmap,
    /// Drapeaux changés par d'autres, avec leur numéro de modification, à annoncer (`FETCH`
    /// non sollicité).
    flag_updates: BTreeMap<u32, (FlagState, i64)>,
    /// Changements de cette session déjà annoncés (UID → numéro de modification), à ne pas
    /// annoncer une seconde fois à la relecture suivante.
    reported: HashMap<u32, i64>,
    /// Nombre de messages annoncé par le dernier `EXISTS`.
    announced: u64,
    /// Tailles décodées de `BINARY.SIZE` (UID, partie) → octets.
    binary_sizes: HashMap<(u32, Vec<u32>), u64>,
    /// Résultat gardé de la dernière recherche `SAVE` (`$`, RFC 5182), en UID.
    saved: RoaringBitmap,
    /// Mots-clés annoncés au logiciel par `FLAGS` (sélection, puis chaque mot-clé nouveau).
    keywords: BTreeSet<String>,
    /// Mots-clés nouveaux permis (`\*` de `PERMANENTFLAGS`).
    allow_new_keywords: bool,
}

impl SelectedMailbox {
    /// Vue neuve : `uids` lus au numéro de référence `modseq`.
    pub(crate) fn new(
        id: String,
        object_id: Option<ObjectId>,
        read_only: bool,
        uid_validity: u32,
        uids: RoaringBitmap,
        modseq: i64,
    ) -> Self {
        Self {
            announced: uids.len(),
            id,
            object_id,
            read_only,
            uid_validity,
            uids,
            modseq,
            pending_expunge: RoaringBitmap::new(),
            flag_updates: BTreeMap::new(),
            reported: HashMap::new(),
            binary_sizes: HashMap::new(),
            saved: RoaringBitmap::new(),
            keywords: BTreeSet::new(),
            allow_new_keywords: false,
        }
    }

    /// Mots-clés annoncés par la réponse de `SELECT`.
    pub(crate) fn set_keywords(&mut self, keywords: &[String], allow_new: bool) {
        self.keywords = keywords.iter().cloned().collect();
        self.allow_new_keywords = allow_new;
    }

    /// Un mot-clé pas encore annoncé (posé par cette session ou par une autre) : `* FLAGS` et
    /// `* OK [PERMANENTFLAGS]` d'abord (RFC 9051 §7.3.5 : un logiciel ne connaît un mot-clé que
    /// par `FLAGS`), avant toute réponse `FETCH` qui le porte.
    pub(crate) fn announce_keywords<'a>(
        &mut self,
        out: &mut Vec<u8>,
        keywords: impl IntoIterator<Item = &'a String>,
    ) {
        let mut grew = false;
        for keyword in keywords {
            if !self.keywords.contains(keyword) {
                self.keywords.insert(keyword.clone());
                grew = true;
            }
        }
        if !grew {
            return;
        }
        let mut flags = vec![
            Flag::Seen,
            Flag::Answered,
            Flag::Flagged,
            Flag::Deleted,
            Flag::Draft,
        ];
        let known: Vec<String> = self.keywords.iter().cloned().collect();
        flags.extend(keyword_flags(&known));
        out.extend_from_slice(b"* ");
        Flag::write_fetch_item(out, flags.iter());
        out.extend_from_slice(b"\r\n");
        if !self.read_only {
            StatusResponse::ok("Flags permitted.")
                .with_code(ResponseCode::PermanentFlags {
                    flags,
                    allow_new: self.allow_new_keywords,
                })
                .serialize_into(out);
        }
    }

    /// Octets de la vue (ensemble des UID, effacements en attente, résultat gardé), pour le
    /// budget mémoire.
    pub(crate) fn memory_bytes(&self) -> u64 {
        let bytes = self.uids.serialized_size()
            + self.pending_expunge.serialized_size()
            + self.saved.serialized_size();
        u64::try_from(bytes).unwrap_or(u64::MAX)
    }

    /// Nombre de messages connus du logiciel.
    pub(crate) fn exists(&self) -> u32 {
        u32::try_from(self.uids.len()).unwrap_or(u32::MAX)
    }

    /// Plus grand UID connu (`*` d'un ensemble d'UID).
    pub(crate) fn max_uid(&self) -> u32 {
        self.uids.max().unwrap_or(0)
    }

    /// Numéro de séquence d'un UID connu.
    pub(crate) fn sequence_of(&self, uid: u32) -> Option<u32> {
        if self.uids.contains(uid) {
            u32::try_from(self.uids.rank(uid)).ok()
        } else {
            None
        }
    }

    /// Garde le résultat d'une recherche (`SAVE`) : `$` désigne ensuite ces UID.
    pub(crate) fn save_search(&mut self, uids: RoaringBitmap) {
        self.saved = uids;
    }

    /// Résultat gardé, limité aux UID encore connus.
    pub(crate) fn saved_search(&self) -> RoaringBitmap {
        &self.saved & &self.uids
    }

    /// UID désignés par un ensemble (numéros de séquence, ou UID si `is_uid`), parmi ceux que
    /// connaît le logiciel ; `$` : le résultat gardé (RFC 5182 : des messages, numéros ou UID
    /// selon la commande).
    pub(crate) fn resolve(&self, set: &Sequence, is_uid: bool) -> RoaringBitmap {
        let mut targets = RoaringBitmap::new();
        for (start, end) in self.uid_ranges(set, is_uid) {
            targets.insert_range(start..=end);
        }
        targets &= &self.uids;
        targets
    }

    /// Intervalles d'UID fermés et croissants désignés par un ensemble : UID tels quels (absents
    /// compris, `*` valant le plus grand UID connu), ou numéros de séquence ramenés aux UID de
    /// leurs bornes (entre deux UID connus, la base n'a aucun message que la vue ignore : un
    /// message nouveau reçoit un UID plus grand que tous les autres) ; `$` : le résultat gardé.
    pub(crate) fn uid_ranges(&self, set: &Sequence, is_uid: bool) -> Vec<(u32, u32)> {
        let mut ranges = Vec::new();
        self.collect_ranges(set, is_uid, &mut ranges);
        ranges.sort_unstable();
        let mut merged: Vec<(u32, u32)> = Vec::with_capacity(ranges.len());
        for (start, end) in ranges {
            match merged.last_mut() {
                Some(last) if start <= last.1.saturating_add(1) => last.1 = last.1.max(end),
                _ => merged.push((start, end)),
            }
        }
        merged
    }

    fn collect_ranges(&self, set: &Sequence, is_uid: bool, ranges: &mut Vec<(u32, u32)>) {
        match set {
            Sequence::SavedSearch => ranges.extend(bitmap_ranges(&self.saved_search())),
            Sequence::List { items } if set.is_saved_search() => {
                for item in items {
                    self.collect_ranges(item, is_uid, ranges);
                }
            }
            _ if is_uid => ranges.extend(set.resolve(self.max_uid()).unwrap_or_default()),
            _ => {
                let count = self.exists();
                for (start, end) in set.resolve(count).unwrap_or_default() {
                    let start = start.max(1);
                    let end = end.min(count);
                    if start > end {
                        continue;
                    }
                    if let (Some(first), Some(last)) =
                        (self.uids.select(start - 1), self.uids.select(end - 1))
                    {
                        ranges.push((first, last));
                    }
                }
            }
        }
    }

    /// Note des changements écrits par cette session et déjà annoncés.
    pub(crate) fn note_reported(&mut self, uid: u32, modseq: i64) {
        self.reported.insert(uid, modseq);
    }

    /// Effacements faits par cette session, à annoncer.
    pub(crate) fn note_expunged(&mut self, uid: u32) {
        if self.uids.contains(uid) {
            self.pending_expunge.insert(uid);
        }
    }

    /// Applique une page de `fn::mail_message_changes`.
    pub(crate) fn apply(&mut self, changes: &MessageChanges) {
        for changed in &changes.changed {
            let Some(uid) = uid_of(changed.uid) else {
                continue;
            };
            if self.pending_expunge.contains(uid) {
                continue;
            }
            if self
                .reported
                .get(&uid)
                .is_some_and(|modseq| *modseq >= changed.modseq)
            {
                continue;
            }
            if self.uids.contains(uid) {
                self.flag_updates
                    .insert(uid, (FlagState::from(changed), changed.modseq));
            } else {
                self.uids.insert(uid);
            }
        }
        for removed in &changes.removed {
            if removed.kind != "message" {
                continue;
            }
            if let Some(uid) = removed.uid.and_then(uid_of) {
                if self.uids.contains(uid) {
                    self.pending_expunge.insert(uid);
                    self.flag_updates.remove(&uid);
                }
            }
        }
        self.modseq = self.modseq.max(changes.highest_modseq);
    }

    /// Relecture complète (pierres tombales purgées : `MAIL_CHANGES_TOO_OLD`) : les UID absents
    /// de `current` sont effacés, les nouveaux ajoutés.
    pub(crate) fn replace(&mut self, current: RoaringBitmap, modseq: i64) {
        let gone = &self.uids - &current;
        self.pending_expunge |= gone;
        let added = &current - &self.uids;
        self.uids |= added;
        self.modseq = modseq;
    }

    /// Changements lus avant toute annonce (fin de `SELECT`) : effacements retirés sans
    /// `EXPUNGE`, aucun drapeau à annoncer.
    pub(crate) fn absorb(&mut self) {
        let pending = std::mem::take(&mut self.pending_expunge);
        self.uids -= pending;
        self.flag_updates.clear();
        self.announced = self.uids.len();
    }

    /// Fin d'une relecture : les changements annoncés par la session sont oubliés.
    pub(crate) fn settle(&mut self) {
        self.reported.clear();
    }

    /// Écrit les réponses non sollicitées dues : effacements (si `mode.allow_expunge` ;
    /// `VANISHED` en `QRESYNC`, `EXPUNGE` sinon), `EXISTS`, puis les drapeaux changés (avec
    /// `MODSEQ` en `CONDSTORE`) ; rend le nombre d'effacements annoncés.
    pub(crate) fn write_updates(&mut self, out: &mut Vec<u8>, mode: UpdateMode) -> u64 {
        let mut expunged = 0;
        if mode.allow_expunge && !self.pending_expunge.is_empty() {
            let pending = std::mem::take(&mut self.pending_expunge);
            let mut vanished = Vec::new();
            for uid in &pending {
                if let Some(sequence) = self.sequence_of(uid) {
                    if mode.qresync {
                        vanished.push(uid);
                    } else {
                        out.extend_from_slice(b"* ");
                        push_int(out, sequence);
                        out.extend_from_slice(b" EXPUNGE\r\n");
                    }
                    self.uids.remove(uid);
                    self.binary_sizes.retain(|(known, _), _| *known != uid);
                    expunged += 1;
                }
            }
            if !vanished.is_empty() {
                out.extend_from_slice(b"* VANISHED ");
                serialize_sequence(out, &vanished);
                out.extend_from_slice(b"\r\n");
            }
            self.announced = self.announced.saturating_sub(expunged);
        }
        if self.uids.len() > self.announced {
            out.extend_from_slice(b"* ");
            push_int(out, self.uids.len());
            out.extend_from_slice(b" EXISTS\r\n");
            self.announced = self.uids.len();
        }
        let updates = std::mem::take(&mut self.flag_updates);
        let keywords: Vec<String> = updates
            .values()
            .flat_map(|(state, _)| state.keywords.iter().cloned())
            .collect();
        self.announce_keywords(out, &keywords);
        for (uid, (state, modseq)) in updates {
            if self.pending_expunge.contains(uid) {
                continue;
            }
            if let Some(sequence) = self.sequence_of(uid) {
                write_flags_fetch(out, sequence, uid, &state, mode.condstore.then_some(modseq));
            }
        }
        expunged
    }

    /// Taille décodée connue d'une partie.
    pub(crate) fn binary_size(&self, uid: u32, part: &[u32]) -> Option<u64> {
        self.binary_sizes.get(&(uid, part.to_vec())).copied()
    }

    /// Garde la taille décodée d'une partie (table bornée, vidée quand elle est pleine).
    pub(crate) fn remember_binary_size(&mut self, uid: u32, part: Vec<u32>, size: u64) {
        if self.binary_sizes.len() >= MAX_BINARY_SIZES {
            self.binary_sizes.clear();
        }
        self.binary_sizes.insert((uid, part), size);
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use crate::models::RemovedEntry;
    use lyxal_mail_proto::imap::parse_sequence_set;

    fn view(uids: &[u32]) -> SelectedMailbox {
        let mut view = SelectedMailbox::new(
            "mail_mailbox:b".into(),
            None,
            false,
            7,
            uids.iter().copied().collect(),
            10,
        );
        // Mot-clé des changements d'essai déjà annoncé par SELECT
        view.set_keywords(&["$label1".into()], true);
        view
    }

    const EXPUNGE: UpdateMode = UpdateMode {
        allow_expunge: true,
        condstore: false,
        qresync: false,
    };

    fn set(text: &str) -> Sequence {
        parse_sequence_set(text.as_bytes()).expect("ensemble")
    }

    fn uids(bitmap: RoaringBitmap) -> Vec<u32> {
        bitmap.iter().collect()
    }

    fn changed(uid: i64, modseq: i64) -> ChangedMessage {
        ChangedMessage {
            id: lyxal_surreal::RecordId::new("mail_message", "m"),
            mailbox: lyxal_surreal::RecordId::new("mail_mailbox", "b"),
            uid,
            modseq,
            seen: true,
            answered: false,
            flagged: false,
            deleted: false,
            draft: false,
            keywords: vec!["$label1".into()],
        }
    }

    fn removed(uid: i64, modseq: i64) -> RemovedEntry {
        RemovedEntry {
            kind: "message".into(),
            mailbox: "mail_mailbox:b".into(),
            uid: Some(uid),
            object: "mail_message:x".into(),
            modseq,
        }
    }

    #[test]
    fn sequence_numbers_and_uids_resolve_through_the_bitmap() {
        let view = view(&[3, 5, 9, 10]);
        assert_eq!(uids(view.resolve(&set("2:3"), false)), [5, 9]);
        assert_eq!(uids(view.resolve(&set("*"), false)), [10]);
        assert_eq!(uids(view.resolve(&set("1:*"), true)), [3, 5, 9, 10]);
        assert_eq!(uids(view.resolve(&set("6:*"), true)), [9, 10]);
        assert_eq!(uids(view.resolve(&set("20:*"), true)), [10]);
        assert_eq!(uids(view.resolve(&set("4,7"), true)), Vec::<u32>::new());
        assert_eq!(uids(view.resolve(&set("3:99"), false)), [9, 10]);
        assert_eq!(view.sequence_of(9), Some(3));
        assert_eq!(view.uid_ranges(&set("2:3"), false), [(5, 9)]);
        assert_eq!(view.uid_ranges(&set("1,4"), false), [(3, 3), (10, 10)]);
        assert_eq!(view.uid_ranges(&set("4:6"), true), [(4, 6)]);
    }

    #[test]
    fn new_keywords_are_announced_by_flags_once() {
        let mut view = view(&[1, 2]);
        let mut out = Vec::new();
        view.announce_keywords(&mut out, &["$label1".to_string()]);
        assert!(out.is_empty());
        view.announce_keywords(&mut out, &["$label1".to_string(), "$hello".to_string()]);
        let text = String::from_utf8(out).expect("texte");
        assert!(
            text.starts_with(
                "* FLAGS (\\Seen \\Answered \\Flagged \\Deleted \\Draft $hello $label1)\r\n"
            ),
            "{text}"
        );
        assert!(text.contains("[PERMANENTFLAGS ("), "{text}");
        let mut again = Vec::new();
        view.announce_keywords(&mut again, &["$hello".to_string()]);
        assert!(again.is_empty());
    }

    #[test]
    fn the_saved_search_is_designated_by_dollar_and_loses_expunged_messages() {
        let mut view = view(&[3, 5, 9, 10]);
        assert!(view.resolve(&set("$"), true).is_empty());
        view.save_search([5, 9, 10].into_iter().collect());
        assert_eq!(uids(view.resolve(&set("$"), false)), [5, 9, 10]);
        assert_eq!(uids(view.resolve(&set("$,1"), false)), [3, 5, 9, 10]);
        assert_eq!(view.uid_ranges(&set("$"), true), [(5, 5), (9, 10)]);
        view.note_expunged(9);
        view.write_updates(&mut Vec::new(), EXPUNGE);
        assert_eq!(uids(view.resolve(&set("$"), true)), [5, 10]);
        assert_eq!(
            bitmap_ranges(&[1, 2, 3, 7, 9, 10].into_iter().collect()),
            [(1, 3), (7, 7), (9, 10)]
        );
    }

    #[test]
    fn updates_follow_the_order_of_rfc_9051() {
        let mut view = view(&[1, 2, 3]);
        view.apply(&MessageChanges {
            changed: vec![changed(2, 11), changed(4, 12)],
            removed: vec![removed(1, 13)],
            highest_modseq: 13,
            more: false,
        });
        assert_eq!(view.modseq, 13);
        // FETCH non UID : aucun effacement, numéros inchangés
        let mut out = Vec::new();
        assert_eq!(view.write_updates(&mut out, UpdateMode::default()), 0);
        assert_eq!(
            String::from_utf8(out).expect("texte"),
            "* 4 EXISTS\r\n* 2 FETCH (FLAGS (\\Seen $label1) UID 2)\r\n"
        );
        let mut out = Vec::new();
        assert_eq!(view.write_updates(&mut out, EXPUNGE), 1);
        assert_eq!(String::from_utf8(out).expect("texte"), "* 1 EXPUNGE\r\n");
        assert_eq!(view.sequence_of(4), Some(3));
    }

    #[test]
    fn condstore_adds_modseq_and_qresync_announces_vanished() {
        let mut view = view(&[1, 2, 3, 4]);
        view.apply(&MessageChanges {
            changed: vec![changed(4, 14)],
            removed: vec![removed(1, 12), removed(3, 13)],
            highest_modseq: 14,
            more: false,
        });
        let mut out = Vec::new();
        let mode = UpdateMode {
            allow_expunge: true,
            condstore: true,
            qresync: true,
        };
        assert_eq!(view.write_updates(&mut out, mode), 2);
        assert_eq!(
            String::from_utf8(out).expect("texte"),
            "* VANISHED 1,3\r\n* 2 FETCH (FLAGS (\\Seen $label1) UID 4 MODSEQ (14))\r\n"
        );
        assert_eq!(view.exists(), 2);
    }

    #[test]
    fn own_changes_are_not_announced_twice_and_full_reloads_diff() {
        let mut view = view(&[1, 2]);
        view.note_reported(2, 11);
        view.apply(&MessageChanges {
            changed: vec![changed(2, 11)],
            removed: Vec::new(),
            highest_modseq: 11,
            more: false,
        });
        view.settle();
        let mut out = Vec::new();
        view.write_updates(&mut out, EXPUNGE);
        assert!(out.is_empty());
        view.replace([2, 5].into_iter().collect(), 20);
        let mut out = Vec::new();
        view.write_updates(&mut out, EXPUNGE);
        assert_eq!(
            String::from_utf8(out).expect("texte"),
            "* 1 EXPUNGE\r\n* 2 EXISTS\r\n"
        );
    }
}
