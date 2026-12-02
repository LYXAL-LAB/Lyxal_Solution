// SPDX-License-Identifier: AGPL-3.0-only

//! `FETCH` et `UID FETCH` (plan du lot 8, §9, décisions I15 et I30) : métadonnées lues en base
//! par lots (projections `flags`, `summary` ou `full` de `fn::mail_message_list`), `ENVELOPE` et
//! `BODYSTRUCTURE` sans lire le fichier, octets lus par plage du fichier chiffré et écrits en
//! flux (seuls les segments utiles sont déchiffrés), `BINARY` décodé dans une mémoire réservée
//! et bornée (`imap.max_binary_bytes`), `\Seen` posé par lot ; `MODSEQ`, `CHANGEDSINCE` et
//! `VANISHED` (RFC 7162, sous-lot 8d).
//!
//! Un segment altéré ou un flux interrompu ferme la connexion au milieu de la réponse : une
//! réponse tronquée n'est jamais annoncée complète (règle 11 de `lyxal_crypto`).

use futures::StreamExt;
use lyxal_mail_proto::imap::response::fetch::{
    self as fetch_response, Arguments, Attribute, DataItem, Rfc822Kind, Section,
};
use lyxal_mail_proto::imap::response::ObjectId;
use lyxal_mail_proto::imap::{Command, ResponseCode, StatusResponse};
use lyxal_mail_proto::mime::{parse as parse_mime, BodyPart, MimeLimits};
use lyxal_storage::ByteRange;
use roaring::RoaringBitmap;
use std::collections::HashMap;
use std::ops::Range;
use time::OffsetDateTime;

use super::write::{retry_writes, uid_list, WRITE_BATCH};
use super::{ErrorContext, Flow, ImapSession};
use crate::error::MailError;
use crate::imap::selected::{uid_of, FlagState};
use crate::imap::structure::{self, SectionTarget, TransferEncoding};
use crate::models::{FlagsSetParams, Message, MessageFlagsRow, MessageListParams, MessageTarget};
use crate::net::{MemoryClass, MemoryReservation};
use crate::store::MailStore;
use crate::OpenedContent;
use lyxal_surreal::ToSql;

/// UID par appel de `fn::mail_message_list` en liste d'UID épars.
const MAX_UID_LIST: usize = 1_000;
/// Messages par appel des projections `summary` et `full`.
const MAX_FULL_PAGE: u32 = 1_000;

/// Projection lue pour un `FETCH`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Projection {
    Flags,
    Summary,
    Full,
}

impl Projection {
    fn of(attributes: &[Attribute]) -> Self {
        attributes
            .iter()
            .map(|attribute| match attribute {
                Attribute::Flags | Attribute::Uid | Attribute::ModSeq => Projection::Flags,
                Attribute::InternalDate
                | Attribute::Rfc822Size
                | Attribute::EmailId
                | Attribute::ThreadId
                | Attribute::Rfc822 => Projection::Summary,
                Attribute::BodySection { sections, .. } if sections.is_empty() => {
                    Projection::Summary
                }
                _ => Projection::Full,
            })
            .max()
            .unwrap_or(Projection::Flags)
    }

    fn name(self) -> &'static str {
        match self {
            Projection::Flags => "flags",
            Projection::Summary => "summary",
            Projection::Full => "full",
        }
    }
}

/// Fiche lue d'un message : drapeaux, et le message entier pour `summary` et `full`.
struct Row {
    id: String,
    flags: FlagState,
    /// `MODSEQ` de la fiche.
    modseq: i64,
    message: Option<Message>,
    /// `\Seen` posé par cette lecture : `FLAGS` ajouté à la réponse.
    seen_set: bool,
}

/// Morceau de la réponse d'un message.
enum Piece {
    Inline(Vec<u8>),
    /// En-tête de littéral, puis octets lus en flux.
    Stream {
        prefix: Vec<u8>,
        len: u64,
        content: Option<OpenedContent>,
    },
}

/// Refus de toute la commande, avant d'écrire la réponse du message en cours.
enum Refusal {
    Response(StatusResponse),
    Error(MailError),
}

impl From<MailError> for Refusal {
    fn from(error: MailError) -> Self {
        Self::Error(error)
    }
}

/// Marge réservée pour l'en-tête d'un élément écrit autour d'un contenu (`BINARY[1.2]<0>
/// ~{n}`, nom de section, champs choisis).
const ITEM_OVERHEAD: u64 = 1024;

/// Budget épuisé : refus de la commande (`NO [LIMIT]`, comme `APPEND`), jamais de réponse
/// tronquée.
fn memory_exhausted() -> Refusal {
    Refusal::Response(
        StatusResponse::no("Server memory exhausted, try again later.")
            .with_code(ResponseCode::Limit),
    )
}

/// Mémoire de la réponse d'un message (décision I30, budget du lot 3, classe « lecture ») :
/// chaque tampon gardé (octets lus, décodés, éléments écrits en attente) y est réservé
/// **avant** d'être rempli et tant qu'il vit ; la réservation est rendue quand la réponse du
/// message est écrite (ou refusée). Plusieurs éléments d'une commande, ou plusieurs
/// connexions, ne peuvent donc pas réserver deux fois le même budget.
struct ResponseMemory {
    reservation: MemoryReservation,
    held: u64,
}

impl ResponseMemory {
    /// Réserve `bytes` octets de plus ; budget épuisé : `NO [LIMIT]`.
    fn hold(&mut self, bytes: u64) -> Result<(), Refusal> {
        let wanted = self.held.saturating_add(bytes);
        if self.reservation.try_reserve_within_limit(wanted).is_err() {
            return Err(memory_exhausted());
        }
        self.held = wanted;
        Ok(())
    }

    /// Rend `bytes` octets (tampon libéré).
    fn release(&mut self, bytes: u64) {
        self.held = self.held.saturating_sub(bytes);
        self.reservation.shrink_to(self.held);
    }

    /// Ajuste une réservation de `reserved` octets à la taille réelle `actual` du tampon.
    fn adjust(&mut self, reserved: u64, actual: u64) -> Result<(), Refusal> {
        if actual > reserved {
            self.hold(actual - reserved)
        } else {
            self.release(reserved - actual);
            Ok(())
        }
    }

    /// Élément écrit et gardé jusqu'à l'envoi ; `contents` : taille du contenu qu'il recopie
    /// (réservée avant l'écriture), 0 pour un élément de métadonnées.
    fn piece(&mut self, item: &DataItem<'_>, contents: u64) -> Result<Piece, Refusal> {
        let estimate = if contents == 0 {
            0
        } else {
            contents.saturating_add(ITEM_OVERHEAD)
        };
        self.hold(estimate)?;
        let mut buf = Vec::with_capacity(usize::try_from(estimate).unwrap_or(0));
        item.serialize(&mut buf);
        self.adjust(estimate, buf.capacity() as u64)?;
        Ok(Piece::Inline(buf))
    }
}

/// Numéro de modification rangé → `mod-sequence-value`.
fn modseq_value(modseq: i64) -> u64 {
    u64::try_from(modseq).unwrap_or(0)
}

fn offset_date_time(date: &crate::models::MailDatetime) -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(date.timestamp()).unwrap_or(OffsetDateTime::UNIX_EPOCH)
}

/// `BODY[section]<origine> NIL` (section sans contenu lisible).
fn nil_section(sections: &[Section], origin: Option<u32>) -> Vec<u8> {
    let mut buf = Vec::new();
    fetch_response::write_body_section_prefix(&mut buf, sections, origin, 0);
    // L'en-tête `{0}` écrit ci-dessus est remplacé par `NIL`
    if let Some(position) = buf.iter().rposition(|&byte| byte == b'{') {
        buf.truncate(position);
    }
    buf.extend_from_slice(b"NIL");
    buf
}

/// Partiel `<origine.longueur>` appliqué à une plage.
fn partial_range(range: Range<u64>, partial: Option<(u32, u32)>) -> Range<u64> {
    match partial {
        None => range,
        Some((origin, length)) => {
            let start = range.start.saturating_add(u64::from(origin)).min(range.end);
            let end = start.saturating_add(u64::from(length)).min(range.end);
            start..end
        }
    }
}

fn partial_slice(bytes: &[u8], partial: Option<(u32, u32)>) -> &[u8] {
    let range = partial_range(0..bytes.len() as u64, partial);
    let start = usize::try_from(range.start).unwrap_or(bytes.len());
    let end = usize::try_from(range.end).unwrap_or(bytes.len());
    &bytes[start..end]
}

impl ImapSession {
    /// `FETCH` / `UID FETCH`.
    pub(super) async fn fetch(&mut self, tag: &str, mut arguments: Arguments) -> Flow {
        // RFC 7162 §3.2.6 : VANISHED exige `ENABLE QRESYNC`
        if arguments.include_vanished && !self.qresync {
            self.finish(tag, StatusResponse::bad("QRESYNC must be enabled first."));
            return Flow::Continue;
        }
        // `MODSEQ` et `CHANGEDSINCE` activent CONDSTORE ; `CHANGEDSINCE` implique `MODSEQ`
        if arguments.changed_since.is_some() || arguments.attributes.contains(&Attribute::ModSeq) {
            self.enable_condstore();
            if !arguments.attributes.contains(&Attribute::ModSeq) {
                arguments.attributes.push(Attribute::ModSeq);
            }
        }
        let Some(view) = &self.selected else {
            self.finish(tag, StatusResponse::bad("No mailbox selected."));
            return Flow::Continue;
        };
        let mut targets = view.resolve(&arguments.sequence_set, arguments.is_uid);
        let mailbox = view.id.clone();
        let set_seen = arguments.sets_seen() && !view.read_only;
        let store = match self.user_store(tag).await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        if let Some(since) = arguments.changed_since {
            match self
                .changed_targets(&store, &mailbox, &arguments, targets, since)
                .await
            {
                Ok(changed) => targets = changed,
                Err(error) => {
                    self.finish_error(tag, &error, ErrorContext::Mailbox);
                    return Flow::Continue;
                }
            }
        }
        let mut expunge_issued = false;
        let flow = self
            .fetch_uids(
                tag,
                &store,
                &mailbox,
                &targets,
                set_seen,
                &arguments,
                &mut expunge_issued,
            )
            .await;
        if !matches!(flow, Some(Flow::Continue)) {
            return flow.unwrap_or(Flow::Continue);
        }
        self.fetch_done(tag, &arguments, expunge_issued)
    }

    /// Réponses `FETCH` des UID `targets` (croissants), par lots de lecture. `Some(Flow::Continue)`
    /// : tous servis ; `None` : commande finie par un refus (réponse étiquetée écrite) ; autre
    /// flux : fin de la session.
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn fetch_uids(
        &mut self,
        tag: &str,
        store: &MailStore,
        mailbox: &str,
        targets: &RoaringBitmap,
        set_seen: bool,
        arguments: &Arguments,
        expunge_issued: &mut bool,
    ) -> Option<Flow> {
        let projection = Projection::of(&arguments.attributes);
        let batch = match projection {
            Projection::Flags => self.shared.config.fetch_batch,
            _ => self.shared.config.fetch_batch.min(MAX_FULL_PAGE),
        };
        let mut chunk = Vec::new();
        let mut iter = targets.iter().peekable();
        loop {
            // Lot : `batch` UID au plus ; une liste d'UID épars en compte 1 000 au plus
            chunk.clear();
            let mut contiguous = true;
            while chunk.len() < batch as usize {
                let Some(&uid) = iter.peek() else {
                    break;
                };
                let follows = chunk
                    .last()
                    .is_none_or(|&last: &u32| Some(uid) == last.checked_add(1));
                if (!contiguous || !follows) && chunk.len() >= MAX_UID_LIST {
                    break;
                }
                contiguous &= follows;
                chunk.push(uid);
                iter.next();
            }
            if chunk.is_empty() {
                break;
            }
            let flow = self
                .fetch_chunk(
                    tag,
                    store,
                    mailbox,
                    &chunk,
                    contiguous,
                    projection,
                    set_seen,
                    arguments,
                    expunge_issued,
                )
                .await;
            if !matches!(flow, Some(Flow::Continue)) {
                return flow;
            }
        }
        Some(Flow::Continue)
    }

    fn fetch_done(&mut self, tag: &str, arguments: &Arguments, expunge_issued: bool) -> Flow {
        // Effacements annoncés seulement après une commande UID (RFC 9051 §7.5.1)
        self.write_updates(arguments.is_uid);
        let command = Command::Fetch(arguments.is_uid);
        let response = if expunge_issued {
            StatusResponse::ok("Some messages were expunged.")
                .with_code(ResponseCode::ExpungeIssued)
        } else {
            StatusResponse::completed(command)
        };
        self.finish(tag, response);
        Flow::Continue
    }

    /// Fiches d'un lot d'UID croissants.
    async fn load_rows(
        &mut self,
        store: &MailStore,
        mailbox: &str,
        chunk: &[u32],
        contiguous: bool,
        projection: Projection,
    ) -> Result<HashMap<u32, Row>, MailError> {
        let (Some(&first), Some(&last)) = (chunk.first(), chunk.last()) else {
            return Ok(HashMap::new());
        };
        let mut params = MessageListParams {
            mailbox: mailbox.to_string(),
            limit: Some(chunk.len() as i64),
            fields: Some(projection.name().to_string()),
            ..MessageListParams::default()
        };
        if contiguous {
            params.uid_min = Some(i64::from(first));
            params.uid_max = Some(i64::from(last));
        } else {
            params.uids = Some(uid_list(chunk));
        }
        let mut rows = HashMap::with_capacity(chunk.len());
        match projection {
            Projection::Flags => {
                for row in store.message_list_flags(params).await?.items {
                    if let Some(uid) = uid_of(row.uid) {
                        rows.insert(
                            uid,
                            Row {
                                id: row.id.to_sql(),
                                flags: FlagState::from(&row),
                                modseq: row.modseq,
                                message: None,
                                seen_set: false,
                            },
                        );
                    }
                }
            }
            Projection::Summary | Projection::Full => {
                for message in store.message_list(params).await?.items {
                    if let Some(uid) = uid_of(message.uid) {
                        rows.insert(
                            uid,
                            Row {
                                id: message.id.to_sql(),
                                flags: FlagState {
                                    seen: message.seen,
                                    answered: message.answered,
                                    flagged: message.flagged,
                                    deleted: message.deleted,
                                    draft: message.draft,
                                    keywords: message.keywords.clone(),
                                },
                                modseq: message.modseq,
                                message: Some(message),
                                seen_set: false,
                            },
                        );
                    }
                }
            }
        }
        Ok(rows)
    }

    /// Un lot : lecture, `\Seen` posé, réponses. `Some(Flow::Continue)` : lot servi ; `None` :
    /// commande finie par un refus (réponse écrite) ; autre flux : fin de la session.
    #[allow(clippy::too_many_arguments)]
    async fn fetch_chunk(
        &mut self,
        tag: &str,
        store: &MailStore,
        mailbox: &str,
        chunk: &[u32],
        contiguous: bool,
        projection: Projection,
        set_seen: bool,
        arguments: &Arguments,
        expunge_issued: &mut bool,
    ) -> Option<Flow> {
        let mut rows = match self
            .load_rows(store, mailbox, chunk, contiguous, projection)
            .await
        {
            Ok(rows) => rows,
            Err(error) => {
                self.finish_error(tag, &error, ErrorContext::Mailbox);
                return None;
            }
        };
        if set_seen {
            let unseen: Vec<u32> = chunk
                .iter()
                .copied()
                .filter(|uid| rows.get(uid).is_some_and(|row| !row.flags.seen))
                .collect();
            // Une écriture vise 500 messages au plus (`fn::mail_message_write_report`), quelle
            // que soit la taille du lot de lecture (`imap.fetch_batch`, jusqu'à 5 000)
            for part in unseen.chunks(WRITE_BATCH) {
                let params = FlagsSetParams {
                    selection: MessageTarget::Uids {
                        mailbox: mailbox.to_string(),
                        uids: uid_list(part),
                    },
                    add: Some(vec!["$seen".to_string()]),
                    ..FlagsSetParams::default()
                };
                let metrics = self.shared.metrics.clone();
                let attempts = self.shared.config.write_attempts;
                match retry_writes(&metrics, attempts, || {
                    store.message_flags_set(params.clone())
                })
                .await
                {
                    Ok(result) => {
                        for updated in &result.updated {
                            self.seen_set(&mut rows, updated);
                        }
                    }
                    Err(error) => {
                        self.finish_error(tag, &MailError::from(error), ErrorContext::Mailbox);
                        return None;
                    }
                }
            }
        }
        // Mot-clé pas encore annoncé : `* FLAGS` avant la première réponse qui le porte
        if arguments.attributes.contains(&Attribute::Flags) || set_seen {
            if let Some(view) = self.selected.as_mut() {
                let keywords: Vec<String> = rows
                    .values()
                    .flat_map(|row| row.flags.keywords.iter().cloned())
                    .collect();
                view.announce_keywords(&mut self.io.out, &keywords);
            }
        }
        let mut served = 0;
        for &uid in chunk {
            let Some(row) = rows.remove(&uid) else {
                if !arguments.is_uid {
                    *expunge_issued = true;
                }
                continue;
            };
            let Some(sequence) = self
                .selected
                .as_ref()
                .and_then(|view| view.sequence_of(uid))
            else {
                continue;
            };
            // Réponse du message gardée en réserve jusqu'à son écriture
            let mut memory = self.response_memory();
            let pieces = match self.prepare(store, uid, &row, arguments, &mut memory).await {
                Ok(pieces) => pieces,
                Err(Refusal::Response(response)) => {
                    self.finish(tag, response);
                    return None;
                }
                // Message effacé ailleurs entre la lecture de sa fiche et celle de son contenu :
                // ignoré (UID), ou `OK [EXPUNGEISSUED]` à la fin (RFC 9051 §7.4.1)
                Err(Refusal::Error(error)) if error.code() == "MAIL_MESSAGE_NOT_FOUND" => {
                    if !arguments.is_uid {
                        *expunge_issued = true;
                    }
                    continue;
                }
                Err(Refusal::Error(error)) => {
                    self.finish_error(tag, &error, ErrorContext::Mailbox);
                    return None;
                }
            };
            let written = self.write_message(sequence, pieces).await;
            drop(memory);
            if let Err(flow) = written {
                return Some(flow);
            }
            served += 1;
        }
        self.shared.metrics.read(served);
        Some(Flow::Continue)
    }

    fn seen_set(&mut self, rows: &mut HashMap<u32, Row>, updated: &MessageFlagsRow) {
        let Some(uid) = uid_of(updated.uid) else {
            return;
        };
        if let Some(row) = rows.get_mut(&uid) {
            row.flags = FlagState::from(updated);
            row.modseq = updated.modseq;
            row.seen_set = true;
        }
        if let Some(view) = self.selected.as_mut() {
            view.note_reported(uid, updated.modseq);
        }
    }

    /// Structure d'un message : celle de la base, sinon calculée sur le contenu tel qu'il est
    /// rangé (niveaux de chiffrement B et C : rien de tel au sous-lot 8c, le contrat ne le
    /// suppose pas).
    async fn root_part(
        &mut self,
        store: &MailStore,
        row: &Row,
        memory: &mut ResponseMemory,
    ) -> Result<Option<BodyPart>, Refusal> {
        let Some(message) = &row.message else {
            return Ok(None);
        };
        if let Some(part) = message.structure.as_ref().and_then(structure::body_part) {
            return Ok(Some(part));
        }
        let size = u64::try_from(message.size).unwrap_or(u64::MAX);
        let raw = self.read_range(store, &row.id, 0..size, memory).await?;
        let part = parse_mime(&raw, &MimeLimits::default())
            .ok()
            .map(|parsed| parsed.structure);
        drop(raw);
        memory.release(size);
        Ok(part)
    }

    /// Mémoire d'une réponse, prise sur le budget du nœud (classe « lecture »).
    fn response_memory(&self) -> ResponseMemory {
        let budget = &self.shared.budget;
        ResponseMemory {
            reservation: budget.reservation(MemoryClass::Read, budget.limit()),
            held: 0,
        }
    }

    /// Octets d'une plage lus en mémoire (en-têtes choisis, `BINARY`) : au plus
    /// `imap.max_binary_bytes`, réservés dans `memory` avant la lecture. L'appelant rend
    /// `range.end - range.start` octets quand il libère le tampon.
    async fn read_range(
        &mut self,
        store: &MailStore,
        id: &str,
        range: Range<u64>,
        memory: &mut ResponseMemory,
    ) -> Result<Vec<u8>, Refusal> {
        let len = range.end.saturating_sub(range.start);
        if len > self.shared.config.max_binary_bytes {
            return Err(Refusal::Response(
                StatusResponse::no("Content too large to decode.").with_code(ResponseCode::Limit),
            ));
        }
        memory.hold(len)?;
        if len == 0 {
            return Ok(Vec::new());
        }
        Ok(self
            .shared
            .content
            .read(
                store,
                id,
                Some(ByteRange::FromTo(range.start, range.end - 1)),
            )
            .await?)
    }

    /// Ouvre le flux d'une plage, avant d'écrire quoi que ce soit du message.
    async fn stream_piece(
        &mut self,
        store: &MailStore,
        id: &str,
        prefix: Vec<u8>,
        range: Range<u64>,
    ) -> Result<Piece, Refusal> {
        let len = range.end - range.start;
        let content = if len == 0 {
            None
        } else {
            let opened = self
                .shared
                .content
                .open(
                    store,
                    id,
                    Some(ByteRange::FromTo(range.start, range.end - 1)),
                )
                .await?;
            if opened.range != range {
                return Err(Refusal::Error(MailError::Unavailable(
                    "plage servie différente de la plage demandée".to_string(),
                )));
            }
            Some(opened)
        };
        Ok(Piece::Stream {
            prefix,
            len,
            content,
        })
    }

    /// Partie décodée pour `BINARY` (taille gardée pour `BINARY.SIZE`).
    async fn decoded_part(
        &mut self,
        store: &MailStore,
        uid: u32,
        row: &Row,
        root: Option<&BodyPart>,
        sections: &[u32],
        memory: &mut ResponseMemory,
    ) -> Result<Option<Vec<u8>>, Refusal> {
        // Le tampon rendu reste réservé dans `memory` à sa capacité : l'appelant la rend quand
        // il le libère
        let size = row
            .message
            .as_ref()
            .and_then(|message| u64::try_from(message.size).ok())
            .unwrap_or(0);
        if sections.is_empty() {
            let whole = self.read_range(store, &row.id, 0..size, memory).await?;
            memory.adjust(size, whole.capacity() as u64)?;
            return Ok(Some(whole));
        }
        let Some(part) = root.and_then(|root| structure::locate(root, sections)) else {
            return Ok(None);
        };
        let Some(encoding) = TransferEncoding::of(part) else {
            return Err(Refusal::Response(
                StatusResponse::no("Unknown content transfer encoding.")
                    .with_code(ResponseCode::UnknownCte),
            ));
        };
        let Some(position) = part.position else {
            return Ok(None);
        };
        if position.end_offset > size || position.body_offset > position.end_offset {
            return Ok(None);
        }
        let body = self
            .read_range(
                store,
                &row.id,
                position.body_offset..position.end_offset,
                memory,
            )
            .await?;
        // Tampon décodé réservé à sa capacité avant d'être rempli ; le corps encodé est rendu
        // dès qu'il n'est plus utile
        let read = position.end_offset - position.body_offset;
        let bound = encoding.decoded_capacity(&body) as u64;
        memory.hold(bound)?;
        let decoded = encoding.decode(&body);
        drop(body);
        memory.release(read);
        memory.adjust(bound, decoded.capacity() as u64)?;
        if let Some(view) = self.selected.as_mut() {
            view.remember_binary_size(uid, sections.to_vec(), decoded.len() as u64);
        }
        Ok(Some(decoded))
    }

    /// Prépare la réponse d'un message : tout ce qui peut échouer (lecture, décodage,
    /// ouverture des flux, mémoire) est fait avant d'écrire sa première ligne. Les éléments
    /// gardés jusqu'à l'envoi restent réservés dans `memory`, que l'appelant garde jusqu'à
    /// ce que la réponse soit écrite.
    async fn prepare(
        &mut self,
        store: &MailStore,
        uid: u32,
        row: &Row,
        arguments: &Arguments,
        memory: &mut ResponseMemory,
    ) -> Result<Vec<Piece>, Refusal> {
        let is_utf8 = self.ctx.is_utf8();
        let mut pieces = Vec::new();
        // Élément de métadonnées (petit, réservé après son écriture)
        let inline = |memory: &mut ResponseMemory, item: DataItem<'_>| memory.piece(&item, 0);
        // Drapeaux changés par la lecture (`\Seen`) : RFC 7162 §3.2.4, la réponse porte le
        // MODSEQ en CONDSTORE et l'UID en QRESYNC, quels que soient les éléments demandés
        // (le changement est noté annoncé, aucune relecture ne le redira)
        let wants_uid = arguments.is_uid
            || arguments.attributes.contains(&Attribute::Uid)
            || (row.seen_set && self.qresync);
        if wants_uid {
            pieces.push(inline(memory, DataItem::Uid(uid))?);
        }
        if row.seen_set && !arguments.attributes.contains(&Attribute::Flags) {
            pieces.push(inline(memory, DataItem::Flags(&row.flags.flags()))?);
        }
        if row.seen_set && self.condstore && !arguments.attributes.contains(&Attribute::ModSeq) {
            pieces.push(inline(memory, DataItem::ModSeq(modseq_value(row.modseq)))?);
        }
        let needs_root = arguments.attributes.iter().any(|attribute| {
            matches!(
                attribute,
                Attribute::Body
                    | Attribute::BodyStructure
                    | Attribute::Binary { .. }
                    | Attribute::BinarySize { .. }
                    | Attribute::Rfc822Header
                    | Attribute::Rfc822Text
            ) || matches!(attribute, Attribute::BodySection { sections, .. } if !sections.is_empty())
        });
        let root = if needs_root {
            self.root_part(store, row, memory).await?
        } else {
            None
        };
        let message = row.message.as_ref();
        let size = message
            .and_then(|message| u64::try_from(message.size).ok())
            .unwrap_or(0);
        for attribute in &arguments.attributes {
            match attribute {
                Attribute::Uid => {}
                Attribute::ModSeq => {
                    pieces.push(inline(memory, DataItem::ModSeq(modseq_value(row.modseq)))?);
                }
                Attribute::Flags => {
                    pieces.push(inline(memory, DataItem::Flags(&row.flags.flags()))?);
                }
                Attribute::InternalDate => {
                    if let Some(message) = message {
                        pieces.push(inline(
                            memory,
                            DataItem::InternalDate(offset_date_time(&message.received_at)),
                        )?);
                    }
                }
                Attribute::Rfc822Size => {
                    pieces.push(inline(memory, DataItem::Rfc822Size(size))?);
                }
                Attribute::EmailId => {
                    if let Some(id) = message.and_then(|message| ObjectId::new(&message.email_id)) {
                        pieces.push(inline(memory, DataItem::EmailId(&id))?);
                    }
                }
                Attribute::ThreadId => {
                    let id = message.and_then(|message| ObjectId::new(&message.thread));
                    pieces.push(inline(memory, DataItem::ThreadId(id.as_ref()))?);
                }
                Attribute::Envelope => {
                    let envelope = message
                        .and_then(|message| {
                            message
                                .envelope
                                .as_ref()
                                .map(|stored| structure::envelope(stored, message.sent_offset))
                        })
                        .unwrap_or_default();
                    pieces.push(inline(
                        memory,
                        DataItem::Envelope {
                            envelope: &envelope,
                            is_utf8,
                        },
                    )?);
                }
                Attribute::Body | Attribute::BodyStructure => match &root {
                    Some(part) => pieces.push(inline(
                        memory,
                        DataItem::BodyStructure {
                            part,
                            extensible: *attribute == Attribute::BodyStructure,
                            is_utf8,
                        },
                    )?),
                    None => {
                        return Err(Refusal::Response(
                            StatusResponse::no("Message structure unavailable.")
                                .with_code(ResponseCode::Unavailable),
                        ))
                    }
                },
                Attribute::Rfc822 => {
                    let mut prefix = Vec::new();
                    fetch_response::write_rfc822_prefix(&mut prefix, Rfc822Kind::Full, size);
                    pieces.push(self.stream_piece(store, &row.id, prefix, 0..size).await?);
                }
                Attribute::Rfc822Header | Attribute::Rfc822Text => {
                    let (section, kind) = if *attribute == Attribute::Rfc822Header {
                        (Section::Header, Rfc822Kind::Header)
                    } else {
                        (Section::Text, Rfc822Kind::Text)
                    };
                    let range = match structure::section_target(root.as_ref(), size, &[section]) {
                        Some(SectionTarget::Range(range)) => range,
                        _ => 0..0,
                    };
                    let mut prefix = Vec::new();
                    fetch_response::write_rfc822_prefix(&mut prefix, kind, range.end - range.start);
                    pieces.push(self.stream_piece(store, &row.id, prefix, range).await?);
                }
                Attribute::BodySection {
                    sections, partial, ..
                } => {
                    let origin = partial.map(|(origin, _)| origin);
                    match structure::section_target(root.as_ref(), size, sections) {
                        None => pieces.push(Piece::Inline(nil_section(sections, origin))),
                        Some(SectionTarget::Range(range)) => {
                            let range = partial_range(range, *partial);
                            let mut prefix = Vec::new();
                            fetch_response::write_body_section_prefix(
                                &mut prefix,
                                sections,
                                origin,
                                range.end - range.start,
                            );
                            pieces.push(self.stream_piece(store, &row.id, prefix, range).await?);
                        }
                        Some(SectionTarget::HeaderFields { range, not, fields }) => {
                            let read = range.end.saturating_sub(range.start);
                            let header = self.read_range(store, &row.id, range, memory).await?;
                            // Champs choisis réservés à leur capacité avant d'être écrits
                            let bound = structure::header_fields_capacity(header.len()) as u64;
                            memory.hold(bound)?;
                            let chosen = structure::header_fields(&header, not, &fields);
                            drop(header);
                            memory.release(read);
                            let kept = chosen.capacity() as u64;
                            memory.adjust(bound, kept)?;
                            let contents = partial_slice(&chosen, *partial);
                            let piece = memory.piece(
                                &DataItem::BodySection {
                                    sections,
                                    origin,
                                    contents,
                                },
                                contents.len() as u64,
                            )?;
                            drop(chosen);
                            memory.release(kept);
                            pieces.push(piece);
                        }
                    }
                }
                Attribute::Binary {
                    sections, partial, ..
                } => {
                    let origin = partial.map(|(origin, _)| origin);
                    match self
                        .decoded_part(store, uid, row, root.as_ref(), sections, memory)
                        .await?
                    {
                        Some(decoded) => {
                            let contents = partial_slice(&decoded, *partial);
                            let piece = memory.piece(
                                &DataItem::Binary {
                                    sections,
                                    origin,
                                    contents,
                                },
                                contents.len() as u64,
                            )?;
                            let kept = decoded.capacity() as u64;
                            drop(decoded);
                            memory.release(kept);
                            pieces.push(piece);
                        }
                        None => {
                            let mut buf = Vec::new();
                            fetch_response::write_binary_prefix(
                                &mut buf, sections, origin, 0, false,
                            );
                            if let Some(position) = buf.iter().rposition(|&byte| byte == b'{') {
                                buf.truncate(position);
                            }
                            buf.extend_from_slice(b"NIL");
                            pieces.push(Piece::Inline(buf));
                        }
                    }
                }
                Attribute::BinarySize { sections } => {
                    let known = self
                        .selected
                        .as_ref()
                        .and_then(|view| view.binary_size(uid, sections));
                    let decoded_size = match known {
                        Some(known) => Some(known),
                        None => self
                            .decoded_part(store, uid, row, root.as_ref(), sections, memory)
                            .await?
                            .map(|decoded| {
                                let len = decoded.len() as u64;
                                let kept = decoded.capacity() as u64;
                                drop(decoded);
                                memory.release(kept);
                                len
                            }),
                    };
                    pieces.push(inline(
                        memory,
                        DataItem::BinarySize {
                            sections,
                            size: decoded_size.unwrap_or(0),
                        },
                    )?);
                }
            }
        }
        Ok(pieces)
    }

    /// Écrit la réponse d'un message ; les octets des flux sont copiés tels qu'ils arrivent
    /// (contre-pression : un logiciel lent ralentit la lecture du stockage). Un flux en erreur
    /// ou de longueur fausse ferme la connexion.
    async fn write_message(&mut self, sequence: u32, pieces: Vec<Piece>) -> Result<(), Flow> {
        fetch_response::write_open(&mut self.io.out, sequence);
        for (position, piece) in pieces.into_iter().enumerate() {
            if position > 0 {
                fetch_response::write_separator(&mut self.io.out);
            }
            match piece {
                // Grand élément (contenu décodé, champs choisis) : envoyé tel quel, sans
                // grossir le tampon de sortie de la connexion au-delà de sa réserve
                Piece::Inline(bytes) if bytes.len() >= super::FLUSH_THRESHOLD => {
                    if let Err(error) = self.io.write_raw(&bytes).await {
                        return Err(Flow::Fail(error));
                    }
                }
                Piece::Inline(bytes) => self.io.out.extend_from_slice(&bytes),
                Piece::Stream {
                    prefix,
                    len,
                    content,
                } => {
                    self.io.out.extend_from_slice(&prefix);
                    let Some(mut opened) = content else {
                        continue;
                    };
                    let mut written = 0u64;
                    while let Some(chunk) = opened.content.next().await {
                        let chunk = match chunk {
                            Ok(chunk) => chunk,
                            Err(error) => {
                                tracing::warn!(code = %error.code(), "lecture d'un message interrompue : connexion fermée");
                                return Err(Flow::Close);
                            }
                        };
                        written += chunk.len() as u64;
                        if written > len {
                            return Err(Flow::Close);
                        }
                        if let Err(error) = self.io.write_raw(&chunk).await {
                            return Err(Flow::Fail(error));
                        }
                    }
                    if written != len {
                        tracing::warn!("contenu plus court que sa taille : connexion fermée");
                        return Err(Flow::Close);
                    }
                }
            }
        }
        fetch_response::write_close(&mut self.io.out);
        self.io.flush_if_large().await.map_err(Flow::Fail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_follows_the_items() {
        assert_eq!(
            Projection::of(&[Attribute::Flags, Attribute::Uid]),
            Projection::Flags
        );
        assert_eq!(
            Projection::of(&[Attribute::Flags, Attribute::InternalDate]),
            Projection::Summary
        );
        assert_eq!(Projection::of(&[Attribute::Envelope]), Projection::Full);
        assert_eq!(
            Projection::of(&[Attribute::BodySection {
                peek: true,
                sections: Vec::new(),
                partial: None
            }]),
            Projection::Summary
        );
    }

    #[test]
    fn partials_and_nil_sections() {
        assert_eq!(partial_range(10..20, Some((5, 100))), 15..20);
        assert_eq!(partial_range(10..20, Some((50, 1))), 20..20);
        assert_eq!(partial_slice(b"abcdef", Some((1, 2))), b"bc");
        assert_eq!(
            nil_section(&[Section::Part { num: 3 }], None),
            b"BODY[3] NIL"
        );
    }
}
