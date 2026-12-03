// SPDX-License-Identifier: AGPL-3.0-only

//! Tri et fils (plan du lot 9, §5 ; sous-lot 9d) : `SORT`, `UID SORT`, `ESORT` (RFC 5267 §3 :
//! `RETURN (MIN MAX COUNT ALL SAVE)`), `SORT=DISPLAY` (RFC 5957), `THREAD` et `UID THREAD`
//! (`ORDEREDSUBJECT`, `REFERENCES` : RFC 5256).
//!
//! 1. **Recherche** : celle de `SEARCH` ([`ImapSession::matching`]), index plein texte compris,
//!    avec ses contrôles (un seul contrôle `fn::mail_can` du titulaire avant toute lecture de
//!    l'index, lectures de l'index sous la session système par le seul chemin de la recherche)
//!    et ses bornes ; `ALL` seul : les messages connus de la vue, sans parcours (les messages
//!    effacés entre-temps manquent aux projections et sont écartés) ;
//! 2. **Bornes** : au-delà de `imap.sort_max_messages` (`SORT`) ou `imap.thread_max_messages`
//!    (`THREAD`) messages trouvés, `NO [LIMIT]` sans rien lire ;
//! 3. **Clés** : projections `sort` et `thread` de `fn::mail_message_keys` (lecture propre,
//!    décision du CTO après le sous-lot 9d), au nom de l'utilisateur, 5 000 messages au plus par
//!    appel : par plage d'UID quand les trouvés sont denses (le quart au moins des messages
//!    connus de la plage ; une fiche lue par plage coûte environ quatre fois moins qu'une fiche
//!    lue par identifiant, banc du sous-lot 9f), par liste d'UID sinon ; seules les clés utiles
//!    sont gardées, en mémoire réservée sur le budget du nœud (`NO [LIMIT]` si elle manque) ;
//! 4. **Calcul** hors de la boucle asynchrone (`spawn_blocking`) : tri stable en Rust, égalité
//!    départagée par le numéro de séquence (RFC 5256 §3) ; fils par
//!    `lyxal_mail_proto::imap::thread`.
//!
//! Le délai de la recherche (`imap.search_timeout`) couvre toute la commande. Aucun critère ni
//! aucune clé n'est journalisé (décision I26).
//!
//! Écrit pour Lyxal OS, sans code repris.

use std::cmp::Ordering;

use lyxal_mail_proto::imap::response::search::ResultOption;
use lyxal_mail_proto::imap::response::sort::{
    Arguments as SortArguments, Comparator, Response as SortResponse, SortCriterion,
};
use lyxal_mail_proto::imap::response::thread::{
    Arguments as ThreadArguments, Response as ThreadResponse,
};
use lyxal_mail_proto::imap::thread::{ThreadMessage, ThreadTree, Threader};
use lyxal_mail_proto::imap::{Command, StatusResponse};
use roaring::RoaringBitmap;

use super::search::{Budget, Refusal};
use super::{Flow, ImapSession};
use crate::error::MailError;
use crate::grant::MailboxGrant;
use crate::models::{MailDatetime, MessageKeysParams, MessageSortRow, MessageThreadRow};
use crate::net::{MemoryClass, MemoryReservation};
use crate::store::MailStore;

/// Messages au plus par appel de `fn::mail_message_keys` (projections `sort` et `thread`) :
/// UID d'une liste, ou messages connus d'une plage.
const KEYS_PER_CALL: usize = 5_000;

/// Une plage est lue quand les trouvés font au moins `1 / RANGE_DENSITY` des messages connus
/// qu'elle couvre (fiche lue par plage environ quatre fois moins chère que par identifiant).
const RANGE_DENSITY: u64 = 4;

/// Octets comptés par message trié, en plus de ses textes (numéros, clés, vecteurs).
const SORT_ROW_BYTES: u64 = 64;

/// Texte du refus d'un tri ou d'un calcul de fils qui dépasse `imap.search_timeout`.
const TOO_LONG: &str = "Search took too long, narrow it down.";

/// Lecture des clés d'un lot de messages trouvés.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Read {
    /// Plage d'UID (`uid_min`, `uid_max`).
    Range(u32, u32),
    /// Liste d'UID.
    List(Vec<u32>),
}

/// Lectures des clés des messages trouvés (`found`, parmi les connus `known`) : lots de
/// [`KEYS_PER_CALL`] trouvés ; un lot dense (le quart au moins des messages connus qu'il couvre)
/// est lu par plages d'au plus [`KEYS_PER_CALL`] messages connus, un lot épars par sa liste.
fn plan_reads(found: &RoaringBitmap, known: &RoaringBitmap) -> Vec<Read> {
    let uids: Vec<u32> = found.iter().collect();
    let mut reads = Vec::new();
    for chunk in uids.chunks(KEYS_PER_CALL) {
        let (Some(&first), Some(&last)) = (chunk.first(), chunk.last()) else {
            continue;
        };
        let count = u64::try_from(chunk.len()).unwrap_or(u64::MAX);
        if count.saturating_mul(RANGE_DENSITY) < known.range_cardinality(first..=last) {
            reads.push(Read::List(chunk.to_vec()));
            continue;
        }
        // Plages successives d'au plus KEYS_PER_CALL messages connus
        let limit = u64::try_from(KEYS_PER_CALL).unwrap_or(u64::MAX);
        let mut start = first;
        let mut end = first;
        for &uid in chunk {
            if known.range_cardinality(start..=uid) > limit {
                reads.push(Read::Range(start, end));
                start = uid;
            }
            end = uid;
        }
        reads.push(Read::Range(start, end));
    }
    reads
}

/// Messages au plus d'une lecture par plage (`limit` de `fn::mail_message_keys`).
const KEYS_LIMIT: i64 = 5_000;

/// Suite d'une lecture par plage qui n'a pas tout rendu (`next`) : la plage n'a pas plus de
/// [`KEYS_PER_CALL`] messages connus, mais des messages arrivés depuis la photographie de la vue
/// sont lus jusqu'au bout plutôt que perdus.
fn next_read(
    mut current: MessageKeysParams,
    next: Option<&crate::models::MessagePageNext>,
) -> Option<MessageKeysParams> {
    let uid_min = next?.uid_min?;
    current.uid_max?;
    current.uid_min = Some(uid_min);
    Some(current)
}

/// Paramètres de `fn::mail_message_keys` d'une lecture (projection posée par le wrapper).
fn read_params(base: &MessageKeysParams, read: &Read) -> MessageKeysParams {
    match read {
        Read::Range(first, last) => MessageKeysParams {
            uid_min: Some(i64::from(*first)),
            uid_max: Some(i64::from(*last)),
            limit: Some(KEYS_LIMIT),
            ..base.clone()
        },
        Read::List(uids) => MessageKeysParams {
            uids: Some(uids.iter().map(|uid| i64::from(*uid)).collect()),
            ..base.clone()
        },
    }
}

/// Clé de tri d'un message pour un critère.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Number(i128),
    Text(Box<str>),
}

/// Message trié : UID et clés, dans l'ordre des critères.
struct SortEntry {
    uid: u32,
    keys: Vec<Key>,
}

/// Secondes d'une date (fils).
fn seconds(date: &MailDatetime) -> i64 {
    date.timestamp()
}

/// Nanosecondes d'une date (tri : deux messages arrivés dans la même seconde restent ordonnés).
fn nanos(date: &MailDatetime) -> i128 {
    i128::from(date.timestamp()) * 1_000_000_000 + i128::from(date.timestamp_subsec_nanos())
}

/// Clé d'un texte : absent ou vide, la chaîne vide (RFC 5256 §3). `ascii` : comparaison
/// `i;ascii-casemap` (RFC 4790 §9.2 : lettres ASCII ramenées en **majuscules**, donc rangées avant
/// `[`, `_` et les autres signes entre `Z` et `a` ; script `sort-subject` d'`imaptest`, sous-lot
/// 9f).
fn text_key(value: Option<&str>, ascii: bool) -> Key {
    let text = value.unwrap_or_default();
    Key::Text(if ascii {
        text.to_ascii_uppercase().into_boxed_str()
    } else {
        text.into()
    })
}

/// Clé d'un message pour un critère (sujet de base et parties locales comparés en
/// `i;ascii-casemap` ; noms affichés rangés en minuscules Unicode simples).
fn key_of(row: &MessageSortRow, criterion: SortCriterion) -> Key {
    let keys = &row.keys;
    match criterion {
        SortCriterion::Arrival => Key::Number(nanos(&row.received_at)),
        SortCriterion::Date => Key::Number(nanos(row.sent_at.as_ref().unwrap_or(&row.received_at))),
        SortCriterion::Size => Key::Number(i128::from(row.size)),
        SortCriterion::Subject => text_key(row.base_subject.as_deref(), true),
        SortCriterion::From => text_key(keys.sort_from.as_deref(), true),
        SortCriterion::To => text_key(keys.sort_to.as_deref(), true),
        SortCriterion::Cc => text_key(keys.sort_cc.as_deref(), true),
        SortCriterion::DisplayFrom => text_key(keys.sort_display_from.as_deref(), false),
        SortCriterion::DisplayTo => text_key(keys.sort_display_to.as_deref(), false),
    }
}

/// Octets comptés pour un message trié.
fn entry_bytes(entry: &SortEntry) -> u64 {
    let texts: usize = entry
        .keys
        .iter()
        .map(|key| match key {
            Key::Number(_) => 16,
            Key::Text(text) => 16 + text.len(),
        })
        .sum();
    SORT_ROW_BYTES + u64::try_from(texts).unwrap_or(u64::MAX)
}

/// Tri stable par les critères, puis par UID croissant (ordre des numéros de séquence).
fn sort_entries(entries: &mut [SortEntry], comparators: &[Comparator]) {
    entries.sort_by(|a, b| {
        for (position, comparator) in comparators.iter().enumerate() {
            let order = a.keys[position].cmp(&b.keys[position]);
            let order = if comparator.reverse {
                order.reverse()
            } else {
                order
            };
            if order != Ordering::Equal {
                return order;
            }
        }
        a.uid.cmp(&b.uid)
    });
}

/// Date d'envoi d'un message pour les fils (champ `Date`, date interne à défaut).
fn thread_date(row: &MessageThreadRow) -> i64 {
    seconds(row.sent_at.as_ref().unwrap_or(&row.received_at))
}

impl ImapSession {
    /// Réserve `bytes` octets de plus sur le budget du nœud, ou refuse (`NO [LIMIT]`). Le total
    /// demandé est tenu à part (`used`) : la réservation est arrondie au pas de 64 Kio, et
    /// ajouter à ce montant arrondi réserverait un pas entier de plus à chaque message.
    fn grow(memory: &mut MemoryReservation, used: &mut u64, bytes: u64) -> Result<(), Refusal> {
        *used = used.saturating_add(bytes);
        memory
            .try_reserve_within_limit(*used)
            .map_err(|_| Refusal::Limit("Server memory exhausted, try again later."))
    }

    /// Recherche commune au tri et aux fils, bornée à `max` messages trouvés ; rend le magasin
    /// de l'utilisateur, le dossier et les UID trouvés.
    async fn matching_bounded(
        &mut self,
        tag: &str,
        criteria: &lyxal_mail_proto::imap::response::search::SearchKey,
        max: u32,
        budget: &mut Budget,
    ) -> Result<(MailStore, String, RoaringBitmap, RoaringBitmap, bool), Refusal> {
        // `ALL` seul : les messages connus de la vue, sans parcours de la base
        let (found, modseq) = match (criteria, self.selected.as_ref()) {
            (lyxal_mail_proto::imap::response::search::SearchKey::All, Some(view)) => {
                (view.uids.clone(), false)
            }
            _ => self.matching(tag, criteria, budget).await?,
        };
        if found.len() > u64::from(max) {
            return Err(Refusal::Limit(
                "Sort or thread covers too many messages, narrow the search.",
            ));
        }
        let Some((mailbox, known)) = self
            .selected
            .as_ref()
            .map(|view| (view.id.clone(), view.uids.clone()))
        else {
            self.finish(tag, StatusResponse::bad("No mailbox selected."));
            return Err(Refusal::Flow(Flow::Continue));
        };
        let store = self.user_store(tag).await.map_err(Refusal::Flow)?;
        Ok((store, mailbox, found, known, modseq))
    }

    /// `SORT` / `UID SORT` (RFC 5256 §3, RFC 5267 §3, RFC 5957).
    pub(super) async fn sort(&mut self, tag: &str, arguments: SortArguments) -> Flow {
        let save = arguments.result_options.contains(&ResultOption::Save);
        let mut budget = Budget::new();
        let timeout = self.shared.config.search_timeout;
        let outcome =
            match tokio::time::timeout(timeout, self.sorted(tag, &arguments, &mut budget)).await {
                Ok(outcome) => outcome,
                Err(_) => Err(Refusal::Limit(TOO_LONG)),
            };
        match outcome {
            Ok((ordered, found, modseq)) => {
                self.searched(&budget);
                self.sort_respond(tag, &arguments, &ordered, found, modseq);
                Flow::Continue
            }
            Err(refusal) => self.refuse_search(tag, refusal, save),
        }
    }

    /// UID trouvés dans l'ordre du tri, leur ensemble, et `MODSEQ` de la réponse.
    async fn sorted(
        &mut self,
        tag: &str,
        arguments: &SortArguments,
        budget: &mut Budget,
    ) -> Result<(Vec<u32>, RoaringBitmap, Option<u64>), Refusal> {
        let max = self.shared.config.sort_max_messages;
        let (store, mailbox, found, known, modseq_wanted) = self
            .matching_bounded(tag, &arguments.criteria, max, budget)
            .await?;
        let comparators = arguments.comparators.clone();
        let mut memory = self
            .shared
            .budget
            .reservation(MemoryClass::Read, self.shared.budget.limit());
        let mut used = 0_u64;
        let count = usize::try_from(found.len()).unwrap_or(usize::MAX);
        Self::grow(
            &mut memory,
            &mut used,
            u64::try_from(count).unwrap_or(u64::MAX) * SORT_ROW_BYTES,
        )?;
        let mut entries: Vec<SortEntry> = Vec::with_capacity(count);
        let mut reads = plan_reads(&found, &known).into_iter();
        // Un seul contrôle du titulaire, puis clés lues sous la session système de l'hôte
        let base = MailboxGrant::check(&store, &mailbox).await?.keys();
        let system = self.shared.ingest.system();
        let mut params = reads.next().map(|read| read_params(&base, &read));
        while let Some(current) = params.take() {
            if budget.started.elapsed() > self.shared.config.search_timeout {
                return Err(Refusal::Limit(TOO_LONG));
            }
            let page = system
                .message_keys_sort(current.clone())
                .await
                .map_err(MailError::from)?;
            params = next_read(current, page.next.as_ref())
                .or_else(|| reads.next().map(|read| read_params(&base, &read)));
            for row in page.items {
                // Message effacé entre la recherche et la lecture : absent de la page ; message
                // de la plage qui n'est pas trouvé : écarté
                let Some(uid) = u32::try_from(row.uid)
                    .ok()
                    .filter(|uid| found.contains(*uid))
                else {
                    continue;
                };
                let entry = SortEntry {
                    uid,
                    keys: comparators
                        .iter()
                        .map(|comparator| key_of(&row, comparator.criterion))
                        .collect(),
                };
                Self::grow(
                    &mut memory,
                    &mut used,
                    entry_bytes(&entry).saturating_sub(SORT_ROW_BYTES),
                )?;
                entries.push(entry);
            }
        }
        let entries = tokio::task::spawn_blocking(move || {
            sort_entries(&mut entries, &comparators);
            entries
        })
        .await
        .map_err(|_| Refusal::Limit("Sort interrupted, try again later."))?;
        let ordered: Vec<u32> = entries.iter().map(|entry| entry.uid).collect();
        drop(entries);
        let present: RoaringBitmap = ordered.iter().copied().collect();
        let found = &found & &present;
        // RFC 7162 §3.1.5 et RFC 5267 : MODSEQ des seuls messages rendus
        let options = &arguments.result_options;
        let wants = |option: ResultOption| options.contains(&option);
        let only_bounds = arguments.is_esearch
            && !wants(ResultOption::All)
            && !wants(ResultOption::Count)
            && (wants(ResultOption::Min) || wants(ResultOption::Max));
        let returned: RoaringBitmap = if only_bounds {
            let mut bounds = RoaringBitmap::new();
            if wants(ResultOption::Min) {
                bounds.extend(ordered.first().copied());
            }
            if wants(ResultOption::Max) {
                bounds.extend(ordered.last().copied());
            }
            bounds
        } else {
            found.clone()
        };
        let modseq = self.modseq_of(tag, &returned, modseq_wanted).await?;
        Ok((ordered, found, modseq))
    }

    /// Réponse `SORT` ou `ESEARCH`, résultat gardé (`SAVE`), réponse étiquetée.
    fn sort_respond(
        &mut self,
        tag: &str,
        arguments: &SortArguments,
        ordered: &[u32],
        found: RoaringBitmap,
        modseq: Option<u64>,
    ) {
        let options = &arguments.result_options;
        let wants = |option: ResultOption| options.contains(&option);
        let Some(view) = self.selected.as_mut() else {
            self.finish(tag, StatusResponse::bad("No mailbox selected."));
            return;
        };
        let ids: Vec<u32> = if arguments.is_uid {
            ordered.to_vec()
        } else {
            ordered
                .iter()
                .filter_map(|uid| view.sequence_of(*uid))
                .collect()
        };
        // RFC 5267 §3.2 : MIN et MAX, premier et dernier dans l'ordre du tri
        let (min, max) = (ids.first().copied(), ids.last().copied());
        if wants(ResultOption::Save) {
            // RFC 5182 §2.4 : avec MIN ou MAX seuls, seuls ces messages sont gardés
            let only_bounds = !wants(ResultOption::All)
                && !wants(ResultOption::Count)
                && (wants(ResultOption::Min) || wants(ResultOption::Max));
            let saved = if only_bounds {
                let mut saved = RoaringBitmap::new();
                if wants(ResultOption::Min) {
                    saved.extend(ordered.first().copied());
                }
                if wants(ResultOption::Max) {
                    saved.extend(ordered.last().copied());
                }
                saved
            } else {
                found
            };
            view.save_search(saved);
        }
        let response = if !arguments.is_esearch {
            Some(SortResponse {
                is_uid: arguments.is_uid,
                is_esearch: false,
                ids,
                min: None,
                max: None,
                count: None,
                highest_modseq: modseq,
            })
        } else if options.len() == 1 && wants(ResultOption::Save) {
            // RFC 5182 §2.4 : `RETURN (SAVE)` seul ne rend aucune réponse ESEARCH
            None
        } else {
            let all = options.is_empty() || wants(ResultOption::All);
            Some(SortResponse {
                is_uid: arguments.is_uid,
                is_esearch: true,
                min: wants(ResultOption::Min).then_some(min).flatten(),
                max: wants(ResultOption::Max).then_some(max).flatten(),
                count: wants(ResultOption::Count)
                    .then(|| u32::try_from(ids.len()).unwrap_or(u32::MAX)),
                ids: if all { ids } else { Vec::new() },
                highest_modseq: modseq,
            })
        };
        if let Some(response) = response {
            response.serialize_into(&mut self.io.out, tag);
        }
        // Effacements annoncés seulement après une commande UID (RFC 9051 §7.5.1)
        self.write_updates(arguments.is_uid);
        self.finish(
            tag,
            StatusResponse::completed(Command::Sort(arguments.is_uid)),
        );
    }

    /// `THREAD` / `UID THREAD` (RFC 5256).
    pub(super) async fn thread(&mut self, tag: &str, arguments: ThreadArguments) -> Flow {
        let mut budget = Budget::new();
        let timeout = self.shared.config.search_timeout;
        let outcome =
            match tokio::time::timeout(timeout, self.threads(tag, &arguments, &mut budget)).await {
                Ok(outcome) => outcome,
                Err(_) => Err(Refusal::Limit(TOO_LONG)),
            };
        match outcome {
            Ok(threads) => {
                self.searched(&budget);
                ThreadResponse { threads }.serialize_into(&mut self.io.out);
                self.write_updates(arguments.is_uid);
                self.finish(
                    tag,
                    StatusResponse::completed(Command::Thread(arguments.is_uid)),
                );
                Flow::Continue
            }
            Err(refusal) => self.refuse_search(tag, refusal, false),
        }
    }

    /// Fils des messages trouvés, numérotés par séquence ou par UID.
    async fn threads(
        &mut self,
        tag: &str,
        arguments: &ThreadArguments,
        budget: &mut Budget,
    ) -> Result<Vec<ThreadTree>, Refusal> {
        let max = self.shared.config.thread_max_messages;
        let (store, mailbox, found, known, _) = self
            .matching_bounded(tag, &arguments.criteria, max, budget)
            .await?;
        let mut memory = self
            .shared
            .budget
            .reservation(MemoryClass::Read, self.shared.budget.limit());
        let mut used = 0_u64;
        let mut threader = Threader::new(arguments.algorithm);
        let mut reads = plan_reads(&found, &known).into_iter();
        // Un seul contrôle du titulaire, puis clés lues sous la session système de l'hôte
        let base = MailboxGrant::check(&store, &mailbox).await?.keys();
        let system = self.shared.ingest.system();
        let mut params = reads.next().map(|read| read_params(&base, &read));
        while let Some(current) = params.take() {
            if budget.started.elapsed() > self.shared.config.search_timeout {
                return Err(Refusal::Limit(TOO_LONG));
            }
            let page = system
                .message_keys_thread(current.clone())
                .await
                .map_err(MailError::from)?;
            params = next_read(current, page.next.as_ref())
                .or_else(|| reads.next().map(|read| read_params(&base, &read)));
            let Some(view) = self.selected.as_ref() else {
                return Err(Refusal::Limit("Mailbox closed."));
            };
            for row in &page.items {
                let Some(uid) = u32::try_from(row.uid)
                    .ok()
                    .filter(|uid| found.contains(*uid))
                else {
                    continue;
                };
                let id = if arguments.is_uid {
                    Some(uid)
                } else {
                    view.sequence_of(uid)
                };
                let Some(id) = id else {
                    continue;
                };
                let added = threader.push(ThreadMessage {
                    id,
                    message_id: row.message_id.as_deref(),
                    references: &row.references,
                    in_reply_to: row.in_reply_to.as_deref(),
                    base_subject: row.base_subject.as_deref(),
                    reply: row.subject_reply,
                    date: thread_date(row),
                });
                Self::grow(
                    &mut memory,
                    &mut used,
                    u64::try_from(added).unwrap_or(u64::MAX),
                )?;
            }
        }
        // Calcul : arbres d'au plus deux nœuds par message, comptés avant d'être faits
        Self::grow(
            &mut memory,
            &mut used,
            u64::try_from(threader.len()).unwrap_or(u64::MAX) * 2 * SORT_ROW_BYTES,
        )?;
        let threads = tokio::task::spawn_blocking(move || threader.finish())
            .await
            .map_err(|_| Refusal::Limit("Thread computation interrupted, try again later."))?
            .map_err(|_| Refusal::Limit("Threads too complex, narrow the search."))?;
        Ok(threads)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::SortKeyFields;
    use crate::net::MemoryBudget;

    #[test]
    fn many_small_entries_reserve_their_total_not_a_granule_each() {
        // 100 000 entrées de 16 octets : environ 1,6 Mo, sous un budget de 8 Mio
        let budget = MemoryBudget::new(8 * 1024 * 1024);
        let mut memory = budget.reservation(MemoryClass::Read, 8 * 1024 * 1024);
        let mut used = 0_u64;
        for _ in 0..100_000 {
            assert!(ImapSession::grow(&mut memory, &mut used, 16).is_ok());
        }
        assert_eq!(used, 1_600_000);
        assert!(memory.reserved() < 1_600_000 + 64 * 1024);
    }

    fn row(uid: i64, date: i64, size: i64, subject: &str, from: Option<&str>) -> MessageSortRow {
        MessageSortRow {
            uid,
            received_at: MailDatetime::from_timestamp(1_000 + uid, 0).unwrap_or_default(),
            sent_at: (date > 0).then(|| MailDatetime::from_timestamp(date, 0).unwrap_or_default()),
            size,
            base_subject: Some(subject.to_string()),
            keys: SortKeyFields {
                sort_from: from.map(str::to_string),
                ..SortKeyFields::default()
            },
        }
    }

    fn order(rows: &[MessageSortRow], comparators: &[Comparator]) -> Vec<u32> {
        let mut entries: Vec<SortEntry> = rows
            .iter()
            .map(|row| SortEntry {
                uid: u32::try_from(row.uid).unwrap_or(0),
                keys: comparators
                    .iter()
                    .map(|comparator| key_of(row, comparator.criterion))
                    .collect(),
            })
            .collect();
        sort_entries(&mut entries, comparators);
        entries.iter().map(|entry| entry.uid).collect()
    }

    fn by(criterion: SortCriterion, reverse: bool) -> Comparator {
        Comparator { criterion, reverse }
    }

    #[test]
    fn dense_results_are_read_by_ranges_and_sparse_ones_by_lists() {
        let known: RoaringBitmap = (1..=12_000).collect();
        // Tout le dossier : plages de 5 000
        let reads = plan_reads(&known, &known);
        assert_eq!(
            reads,
            [
                Read::Range(1, 5_000),
                Read::Range(5_001, 10_000),
                Read::Range(10_001, 12_000)
            ]
        );
        // Un message sur quatre : plages d'au plus 5 000 connus ; un sur cinq : listes
        let quarter: RoaringBitmap = (1..=12_000).filter(|uid| uid % 4 == 0).collect();
        let reads = plan_reads(&quarter, &known);
        assert_eq!(reads[0], Read::Range(4, 5_000));
        assert_eq!(reads[1], Read::Range(5_004, 10_000));
        assert!(reads.iter().all(|read| match read {
            Read::Range(first, last) => known.range_cardinality(*first..=*last) <= 5_000,
            Read::List(_) => false,
        }));
        let fifth: RoaringBitmap = (1..=12_000).filter(|uid| uid % 5 == 0).collect();
        assert!(matches!(&plan_reads(&fifth, &known)[0], Read::List(list) if list.len() == 2_400));
        // Trous du dossier : seuls les messages connus comptent
        let sparse_known: RoaringBitmap = (1..=4_000).map(|uid| uid * 10).collect();
        assert_eq!(
            plan_reads(&sparse_known, &sparse_known),
            [Read::Range(10, 40_000)]
        );
        assert!(plan_reads(&RoaringBitmap::new(), &known).is_empty());
        let base = MessageKeysParams {
            mailbox: "mail_mailbox:b".into(),
            account: "mail_account:a".into(),
            ..MessageKeysParams::default()
        };
        let params = read_params(&base, &Read::Range(4, 5_000));
        assert_eq!(
            (params.mailbox.as_str(), params.account.as_str()),
            ("mail_mailbox:b", "mail_account:a")
        );
        assert_eq!(
            (
                params.uid_min,
                params.uid_max,
                params.limit,
                params.uids.clone()
            ),
            (Some(4), Some(5_000), Some(5_000), None)
        );
        let next = crate::models::MessagePageNext {
            before: None,
            uid_min: Some(4_000),
        };
        assert_eq!(
            next_read(params.clone(), Some(&next)).and_then(|read| read.uid_min),
            Some(4_000)
        );
        assert!(next_read(params, None).is_none());
        let params = read_params(&base, &Read::List(vec![3, 9]));
        assert_eq!(
            (params.uid_min, params.limit, params.uids),
            (None, None, Some(vec![3, 9]))
        );
    }

    #[test]
    fn sort_follows_rfc_5256_section_3() {
        let rows = [
            row(1, 500, 30, "Pomme", Some("zoe")),
            row(2, 0, 10, "abricot", None),
            row(3, 200, 20, "pomme", Some("anne")),
            row(4, 200, 20, "Cerise", Some("anne")),
        ];
        // DATE : date de Date, date interne à défaut (UID 2 : 1 002 s) ; égalité : séquence
        assert_eq!(
            order(&rows, &[by(SortCriterion::Date, false)]),
            [3, 4, 1, 2]
        );
        assert_eq!(order(&rows, &[by(SortCriterion::Date, true)]), [2, 1, 3, 4]);
        // SUBJECT sans casse ASCII, puis REVERSE SIZE
        assert_eq!(
            order(
                &rows,
                &[
                    by(SortCriterion::Subject, false),
                    by(SortCriterion::Size, true)
                ]
            ),
            [2, 4, 1, 3]
        );
        // Clé absente : chaîne vide, en tête
        assert_eq!(
            order(&rows, &[by(SortCriterion::From, false)]),
            [2, 3, 4, 1]
        );
        assert_eq!(
            order(&rows, &[by(SortCriterion::Arrival, true)]),
            [4, 3, 2, 1]
        );
    }

    /// Mesure (plan du lot 9, §9.4 : `SORT (DATE) UTF-8 ALL` de 100 000 messages ≤ 3 s de bout
    /// en bout) : tri seul de 200 000 messages (borne `imap.sort_max_messages`) par date, puis
    /// par sujet et taille inversée. En profil optimisé :
    /// `cargo test -p lyxal_mail --release --lib -- --ignored --nocapture measure_sort`.
    #[test]
    #[ignore]
    fn measure_sort_of_200_000_messages() {
        let rows: Vec<MessageSortRow> = (1..=200_000_i64)
            .map(|uid| {
                row(
                    uid,
                    1_700_000_000 + (uid * 7_919) % 31_536_000,
                    1_000 + (uid * 37) % 9_000,
                    &format!("Sujet {}", uid % 997),
                    Some(&format!("exp{}", uid % 13)),
                )
            })
            .collect();
        for comparators in [
            vec![by(SortCriterion::Date, false)],
            vec![
                by(SortCriterion::Subject, false),
                by(SortCriterion::Size, true),
            ],
            vec![
                by(SortCriterion::From, false),
                by(SortCriterion::Date, true),
            ],
        ] {
            let mut timings = Vec::new();
            for _ in 0..5 {
                let started = std::time::Instant::now();
                let ordered = order(&rows, &comparators);
                timings.push(started.elapsed());
                assert_eq!(ordered.len(), rows.len());
            }
            timings.sort();
            println!(
                "{comparators:?} : 200 000 messages, médiane {:?}, pire {:?}",
                timings[2], timings[4]
            );
        }
    }
}
