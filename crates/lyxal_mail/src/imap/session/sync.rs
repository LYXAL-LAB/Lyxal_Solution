// SPDX-License-Identifier: AGPL-3.0-only

//! Synchronisation rapide (plan du lot 8, §11 ; RFC 7162 ; sous-lot 8d) : `CONDSTORE` (activé par
//! `ENABLE`, `SELECT … (CONDSTORE)`, `STATUS … (HIGHESTMODSEQ)`, `FETCH … MODSEQ`,
//! `CHANGEDSINCE`, `UNCHANGEDSINCE`), `QRESYNC` (`ENABLE QRESYNC`, `SELECT … (QRESYNC (…))`,
//! `UID FETCH … (CHANGEDSINCE m VANISHED)`) et le repli quand les pierres tombales sont purgées
//! (§11.3).
//!
//! Les changements viennent de `fn::mail_message_changes({ mailbox, since })`, lus page par page
//! sous la session de l'utilisateur ; seuls les UID sont gardés, dans des ensembles compressés.
//! `MAIL_CHANGES_TOO_OLD` (plancher du compte dépassé) n'est jamais rendu au logiciel : les UID
//! qu'il connaît (ou `1:<UIDNEXT-1>`) moins les UID présents sont annoncés effacés (la RFC 7162
//! permet d'annoncer des UID qui n'ont jamais existé), puis les drapeaux de tous les messages
//! demandés.
//!
//! `seq-match-data` (RFC 7162 §3.2.5.2) n'est pas exploité : il sert à un serveur qui ne garde pas
//! l'historique des effacements ; ici, les pierres tombales, ou à défaut la liste exacte des UID
//! présents, donnent une réponse exacte. Ses deux ensembles sont contrôlés par la syntaxe (même
//! nombre d'éléments).

use lyxal_mail_proto::imap::response::expunge::Vanished;
use lyxal_mail_proto::imap::response::fetch::{Arguments, Attribute};
use lyxal_mail_proto::imap::response::select::QResync;
use lyxal_mail_proto::imap::response::ImapResponse;
use lyxal_mail_proto::imap::{ResponseCode, Sequence, StatusResponse};
use roaring::RoaringBitmap;

use super::{Flow, ImapSession};
use crate::error::MailError;
use crate::imap::selected::uid_of;
use crate::models::{MailboxRefParams, MessageChangesParams};
use crate::store::MailStore;

/// Changements lus par page.
const CHANGES_PAGE: i64 = 5_000;

/// Changements d'un dossier depuis un numéro : UID créés ou modifiés, UID effacés.
pub(super) struct ChangedUids {
    pub(super) changed: RoaringBitmap,
    pub(super) removed: RoaringBitmap,
}

/// Tous les changements du dossier `mailbox` depuis `since` (pages suivies jusqu'à la fin) ;
/// `None` si les effacements de cette période sont purgés (`MAIL_CHANGES_TOO_OLD`).
pub(super) async fn changes_since(
    store: &MailStore,
    mailbox: &str,
    since: i64,
) -> Result<Option<ChangedUids>, MailError> {
    let mut found = ChangedUids {
        changed: RoaringBitmap::new(),
        removed: RoaringBitmap::new(),
    };
    let mut since = since;
    loop {
        let params = MessageChangesParams {
            mailbox: Some(mailbox.to_string()),
            since,
            limit: Some(CHANGES_PAGE),
            ..MessageChangesParams::default()
        };
        let page = match store.message_changes(params).await.map_err(MailError::from) {
            Ok(page) => page,
            Err(error) if error.code() == "MAIL_CHANGES_TOO_OLD" => return Ok(None),
            Err(error) => return Err(error),
        };
        found
            .changed
            .extend(page.changed.iter().filter_map(|row| uid_of(row.uid)));
        found.removed.extend(
            page.removed
                .iter()
                .filter(|entry| entry.kind == "message")
                .filter_map(|entry| entry.uid.and_then(uid_of)),
        );
        if !page.more || page.highest_modseq <= since {
            // Un message modifié puis effacé dans la période n'est qu'effacé
            found.changed -= &found.removed;
            return Ok(Some(found));
        }
        since = page.highest_modseq;
    }
}

/// `UIDNEXT` d'un dossier (lu en base : la vue ne le garde pas).
async fn uid_next(store: &MailStore, mailbox: &str) -> Result<u32, MailError> {
    let mailbox = store
        .mailbox_get(MailboxRefParams {
            mailbox: mailbox.to_string(),
        })
        .await?;
    Ok(u32::try_from(mailbox.uid_next).unwrap_or(u32::MAX))
}

/// UID d'un ensemble, `*` valant `max` (UID absents compris : pour `VANISHED`).
fn uid_range(set: &Sequence, max: u32) -> RoaringBitmap {
    let mut uids = RoaringBitmap::new();
    if let Some(ranges) = set.resolve(max) {
        for (start, end) in ranges {
            if start <= max {
                uids.insert_range(start..=end.min(max));
            }
        }
    }
    uids
}

impl ImapSession {
    /// Active `CONDSTORE` ; la première fois, dans l'état sélectionné, annonce le
    /// `HIGHESTMODSEQ` du dossier (RFC 7162 §3.1).
    pub(super) fn enable_condstore(&mut self) {
        if self.condstore {
            return;
        }
        self.condstore = true;
        if let Some(view) = &self.selected {
            self.io
                .push(&StatusResponse::ok("Highest modseq.").with_code(
                    ResponseCode::HighestModseq(u64::try_from(view.modseq).unwrap_or(0)),
                ));
        }
    }

    fn push_vanished_earlier(&mut self, uids: &RoaringBitmap) {
        if !uids.is_empty() {
            Vanished {
                earlier: true,
                uids: uids.iter().collect(),
            }
            .serialize_into(&mut self.io.out);
        }
    }

    /// `FETCH … (CHANGEDSINCE m [VANISHED])` (RFC 7162 §3.1.4.1, §3.2.6) : messages de
    /// `targets` modifiés depuis `since` ; avec `VANISHED`, annonce d'abord les UID de l'ensemble
    /// effacés depuis `since`. Pierres tombales purgées : tous les messages de `targets`, et
    /// `VANISHED` = UID de l'ensemble (jusqu'à `UIDNEXT - 1`) moins les UID présents.
    pub(super) async fn changed_targets(
        &mut self,
        store: &MailStore,
        mailbox: &str,
        arguments: &Arguments,
        targets: RoaringBitmap,
        since: u64,
    ) -> Result<RoaringBitmap, MailError> {
        let since = i64::try_from(since).unwrap_or(i64::MAX);
        match changes_since(store, mailbox, since).await? {
            Some(found) => {
                if arguments.include_vanished {
                    let mut vanished = uid_range(&arguments.sequence_set, u32::MAX);
                    vanished &= &found.removed;
                    self.push_vanished_earlier(&vanished);
                }
                Ok(targets & found.changed)
            }
            None => {
                if arguments.include_vanished {
                    let uid_next = uid_next(store, mailbox).await?;
                    let mut vanished =
                        uid_range(&arguments.sequence_set, uid_next.saturating_sub(1));
                    if let Some(view) = &self.selected {
                        vanished -= &view.uids;
                    }
                    self.push_vanished_earlier(&vanished);
                }
                Ok(targets)
            }
        }
    }

    /// `SELECT … (QRESYNC (v m [uids [seq-match]]))` avec la bonne `UIDVALIDITY` (RFC 7162
    /// §3.2.5) : `VANISHED (EARLIER)` des UID effacés depuis `m` (restreints aux UID connus du
    /// logiciel), puis `FETCH (UID FLAGS MODSEQ)` des messages modifiés depuis `m` (mêmes
    /// restrictions). `Err(Ok(erreur))` : la sélection échoue ; `Err(Err(flux))` : fin de la
    /// session.
    pub(super) async fn qresync_select(
        &mut self,
        tag: &str,
        store: &MailStore,
        qresync: &QResync,
        uid_next: u32,
    ) -> Result<(), Result<MailError, Flow>> {
        let Some(view) = &self.selected else {
            return Ok(());
        };
        let mailbox = view.id.clone();
        let present = view.uids.clone();
        let known = qresync
            .known_uids
            .as_ref()
            .map(|set| uid_range(set, uid_next.saturating_sub(1)));
        let since = i64::try_from(qresync.modseq).unwrap_or(i64::MAX);
        let (mut vanished, mut changed) =
            match changes_since(store, &mailbox, since).await.map_err(Ok)? {
                Some(found) => (found.removed, found.changed & &present),
                None => {
                    // §11.3 : UID connus (ou tous ceux qui ont pu exister) moins les UID présents
                    let mut gone = RoaringBitmap::new();
                    if uid_next > 1 {
                        gone.insert_range(1..uid_next);
                    }
                    (gone - &present, present.clone())
                }
            };
        if let Some(known) = &known {
            vanished &= known;
            changed &= known;
        }
        self.push_vanished_earlier(&vanished);
        let arguments = Arguments {
            sequence_set: Sequence::Number { value: 1 },
            attributes: vec![Attribute::Uid, Attribute::Flags, Attribute::ModSeq],
            changed_since: None,
            include_vanished: false,
            is_uid: true,
        };
        let mut expunge_issued = false;
        match self
            .fetch_uids(
                tag,
                store,
                &mailbox,
                &changed,
                false,
                &arguments,
                &mut expunge_issued,
            )
            .await
        {
            Some(Flow::Continue) => Ok(()),
            Some(flow) => Err(Err(flow)),
            // Refus déjà écrit (réponse étiquetée) : la sélection est annulée sans autre réponse
            None => Err(Err(Flow::Continue)),
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use lyxal_mail_proto::imap::parse_sequence_set;

    #[test]
    fn uid_ranges_cover_absent_uids_up_to_the_bound() {
        let set = parse_sequence_set(b"1:3,7:*").expect("ensemble");
        let uids: Vec<u32> = uid_range(&set, 9).iter().collect();
        assert_eq!(uids, [1, 2, 3, 7, 8, 9]);
        // `12:*` vaut `*:12` (RFC 9051 §9) : borné à 9
        let set = parse_sequence_set(b"12:*").expect("ensemble");
        assert_eq!(uid_range(&set, 9).iter().collect::<Vec<_>>(), [9]);
        let set = parse_sequence_set(b"12,14").expect("ensemble");
        assert!(uid_range(&set, 9).is_empty());
    }
}
