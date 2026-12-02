// SPDX-License-Identifier: AGPL-3.0-only

//! Texte des pièces jointes d'un message (plan du lot 9, §4, sous-lot 9c), rangé dans le champ
//! `a` ([`Field::Attachment`]).
//!
//! Chaque pièce jointe donne d'abord les mots de son **nom de fichier** ; puis, selon sa sorte :
//!
//! * partie texte (`text/plain`, `text/csv`…) : son texte décodé ; RTF (`text/rtf` ou nom en
//!   `.rtf`) : lu par [`crate::extract`] ;
//! * partie HTML : ramenée au texte par `mail-parser` (balises retirées) ;
//! * partie binaire d'un format lu (PDF, Office Open XML, OpenDocument, EPUB, RTF) : texte rendu
//!   par [`crate::extract`] dans les bornes ; un autre format (image, son, archive) n'est pas lu ;
//! * message joint : sujet, corps et pièces jointes, de proche en proche (profondeur bornée par
//!   la lecture MIME).
//!
//! Comptes ([`AttachmentCounts`]) : **lues** (texte rendu), **non lues** (format non lu, ou
//! bornes atteintes avant la lecture : nombre de pièces, texte du message, décompression,
//! échéance), **illisibles** (format lu mais document refusé : chiffré, trop grand, abîmé), dont
//! **PDF chiffrés** (question Q5 du plan : comptés pour décider après les essais réels).
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart (`email/src/message/index/attachment.rs` :
//! indices de type et de nom, budget de texte et de décompression du message, langue détectée
//! par pièce), sans code repris ni `catch_unwind` : la lecture ne s'arrête que par ses bornes.

use std::time::{Duration, Instant};

use mail_parser::{MessagePart, MessageRef, PartKind};

use super::{Builder, Field, Language};
use crate::extract::{Error, Extractor, Format, Hints, Limits};

/// Pièces jointes lues au plus par message (au-delà : comptées non lues).
pub const DEFAULT_MAX_ATTACHMENTS: usize = 64;
/// Temps au plus de la lecture des pièces jointes d'un message, compté depuis le début du
/// découpage (ajout de Lyxal : sous le délai de 5 s du découpage d'un message par
/// `lyxal_mail`, pour que le corps reste toujours indexé).
pub const DEFAULT_ATTACHMENT_TIME: Duration = Duration::from_secs(3);

/// Bornes de la lecture des pièces jointes d'un message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttachmentLimits {
    /// Bornes d'un document ; `max_total_bytes` borne aussi la décompression de tout le message
    /// (budget partagé par ses pièces jointes).
    pub extract: Limits,
    /// Pièces jointes lues au plus ; `0` : aucune (noms et comptes seulement).
    pub max_attachments: usize,
    /// Temps au plus, depuis le début du découpage du message.
    pub time: Duration,
}

impl Default for AttachmentLimits {
    fn default() -> Self {
        Self {
            extract: Limits::default(),
            max_attachments: DEFAULT_MAX_ATTACHMENTS,
            time: DEFAULT_ATTACHMENT_TIME,
        }
    }
}

/// Comptes des pièces jointes d'un message.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttachmentCounts {
    /// Texte rendu (même vide ou tronqué).
    pub read: u32,
    /// Format non lu, ou bornes atteintes avant la lecture.
    pub unread: u32,
    /// Format lu mais document refusé (chiffré, trop grand, abîmé).
    pub unreadable: u32,
    /// Dont PDF chiffrés.
    pub encrypted: u32,
}

/// Lecture des pièces jointes d'un message, dans ses budgets.
pub(super) struct AttachmentReader {
    limits: AttachmentLimits,
    deadline: Instant,
    extractor: Option<Extractor>,
    text: String,
    seen: usize,
    remaining_decompressed: u64,
    pub(super) counts: AttachmentCounts,
}

impl AttachmentReader {
    pub(super) fn new(limits: AttachmentLimits, started: Instant) -> Self {
        Self {
            limits,
            deadline: started + limits.time,
            extractor: None,
            text: String::new(),
            seen: 0,
            remaining_decompressed: limits.extract.max_total_bytes,
            counts: AttachmentCounts::default(),
        }
    }

    /// Pièces jointes du message `root` et de ses messages joints.
    pub(super) fn read(&mut self, builder: &mut Builder, root: MessageRef<'_>) {
        let mut stack = vec![root];
        while let Some(message) = stack.pop() {
            for part in message.attachments() {
                self.part(builder, &part, &mut stack);
            }
        }
    }

    fn part<'m>(
        &mut self,
        builder: &mut Builder,
        part: &MessagePart<'m>,
        stack: &mut Vec<MessageRef<'m>>,
    ) {
        if let Some(name) = part.attachment_name() {
            builder.text(Field::Attachment, name);
        }
        self.seen += 1;
        if self.seen > self.limits.max_attachments {
            self.counts.unread += 1;
            return;
        }
        match part.kind() {
            PartKind::Message(inner) => {
                if let Some(subject) = inner.subject() {
                    builder.text(Field::Attachment, subject);
                }
                for body in inner.text_bodies() {
                    self.index(builder, &body);
                }
                self.counts.read += 1;
                stack.push(inner);
            }
            PartKind::Text if !is_rtf(part) => {
                if !self.admit(builder, part) {
                    return;
                }
                match part.text() {
                    Some(text) => {
                        self.index(builder, &text);
                        self.counts.read += 1;
                    }
                    None => self.counts.unread += 1,
                }
            }
            PartKind::Html => {
                if !self.admit(builder, part) {
                    return;
                }
                if let Some(html) = part.text() {
                    self.index(builder, &mail_parser::html_to_text(&html));
                }
                self.counts.read += 1;
            }
            PartKind::Text | PartKind::Binary | PartKind::InlineBinary => {
                let hints = hints(part);
                if hints.may_be_supported() {
                    self.document(builder, part, hints);
                } else {
                    self.counts.unread += 1;
                }
            }
            PartKind::Multipart => {}
        }
    }

    /// Budgets communs avant de lire une partie texte ou HTML : texte restant, échéance et
    /// taille d'entrée (les mêmes que pour un document) ; la partie refusée est comptée.
    fn admit(&mut self, builder: &mut Builder, part: &MessagePart<'_>) -> bool {
        if builder.budget == 0 || Instant::now() >= self.deadline {
            builder.truncated = true;
            self.counts.unread += 1;
            return false;
        }
        if part.decoded_len() > self.limits.extract.max_input_bytes {
            self.counts.unreadable += 1;
            return false;
        }
        true
    }

    /// Document d'un format lu par [`crate::extract`].
    fn document(&mut self, builder: &mut Builder, part: &MessagePart<'_>, hints: Hints<'_>) {
        let rtf = hints.format() == Some(Format::Rtf) || is_rtf(part);
        if builder.budget == 0
            || (self.remaining_decompressed == 0 && !rtf)
            || Instant::now() >= self.deadline
        {
            builder.truncated = true;
            self.counts.unread += 1;
            return;
        }
        if part.decoded_len() > self.limits.extract.max_input_bytes {
            self.counts.unreadable += 1;
            return;
        }
        let data = part.decoded();
        let defaults = self.limits.extract;
        let extractor = self
            .extractor
            .get_or_insert_with(|| Extractor::new(defaults));
        let limits = extractor.limits_mut();
        limits.max_output_bytes = defaults.max_output_bytes.min(builder.budget);
        limits.max_total_bytes = defaults.max_total_bytes.min(self.remaining_decompressed);
        self.text.clear();
        match extractor.extract_until(&data, hints, &mut self.text, Some(self.deadline)) {
            Ok(extraction) => {
                self.remaining_decompressed = self
                    .remaining_decompressed
                    .saturating_sub(extraction.bytes_decompressed);
                if extraction.truncated {
                    builder.truncated = true;
                }
                self.counts.read += 1;
                let text = std::mem::take(&mut self.text);
                self.index(builder, &text);
                self.text = text;
            }
            Err(failure) => {
                self.remaining_decompressed = self
                    .remaining_decompressed
                    .saturating_sub(failure.bytes_decompressed);
                match failure.error {
                    Error::Encrypted => {
                        self.counts.unreadable += 1;
                        self.counts.encrypted += 1;
                    }
                    Error::TooLarge => self.counts.unreadable += 1,
                    // Format annoncé mais contenu illisible ; sinon simplement pas un format lu
                    Error::Unsupported if hints.format().is_some() || rtf => {
                        self.counts.unreadable += 1
                    }
                    Error::Unsupported => self.counts.unread += 1,
                }
            }
        }
    }

    /// Texte d'une pièce jointe dans `a`, racines dans la langue de la pièce si elle est sûre.
    fn index(&self, builder: &mut Builder, text: &str) {
        if text.is_empty() {
            return;
        }
        let message = builder.language;
        builder.language = Language::detect(text).or(message);
        builder.text(Field::Attachment, text);
        builder.language = message;
    }
}

/// Indices de lecture d'une partie : type déclaré et nom de fichier.
fn hints<'m>(part: &MessagePart<'m>) -> Hints<'m> {
    let mut hints = Hints::new();
    if let Some(content_type) = part.content_type() {
        hints = hints.with_media_type_parts(
            content_type.ctype(),
            content_type.subtype().unwrap_or_default(),
        );
    }
    if let Some(name) = part.attachment_name() {
        hints = hints.with_file_name(name);
    }
    hints
}

/// Partie en RTF : type `text/rtf` (`text/richtext` n'en est pas), ou nom de fichier en `.rtf`
/// quel que soit le type déclaré (une pièce RTF annoncée `text/plain`).
fn is_rtf(part: &MessagePart<'_>) -> bool {
    part.content_type().is_some_and(|content_type| {
        content_type.ctype().eq_ignore_ascii_case("text")
            && content_type
                .subtype()
                .is_some_and(|subtype| subtype.eq_ignore_ascii_case("rtf"))
    }) || hints(part).format() == Some(Format::Rtf)
}
