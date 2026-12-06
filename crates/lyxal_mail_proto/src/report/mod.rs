/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 7a du programme courrier) : porté de Stalwart `smtp-report`
// (`src/lib.rs` et choix des parties de `parse_rfc5322` dans `src/dmarc/parse.rs` et
// `src/tlsrpt/parse.rs`, commit 3adead9, option AGPL de la double licence) ; une seule fonction
// de lecture pour les deux sortes ; bornes du plan du lot 7 (§6.4) : parties candidates, taille
// d'une partie, taille et rapport de décompression, une seule entrée d'archive lue, échéance ;
// gzip lu par `gzip.rs` et ZIP par `crate::extract` au lieu de `flate2` et `zip`.

//! Rapports du courrier : rapports DMARC agrégés ([`dmarc`], RFC 7489 et RFC 9990) et rapports
//! TLS SMTP ([`tlsrpt`], RFC 8460). Reçus (sous-lot 7a) : lus d'un message entier par
//! [`read_message`] dans les bornes de [`ReportLimits`]. Émis (sous-lot 7c) : documents écrits
//! par [`dmarc::AggregateReport::to_xml`] et [`tlsrpt::TlsReport::to_json`], compressés par
//! [`write::gzip`], portés par le message de [`write::ReportMessage`].
//!
//! La lecture est synchrone et peut durer jusqu'à l'échéance de [`ReportLimits::max_read_time`] :
//! l'appelant asynchrone l'exécute hors de la boucle (`spawn_blocking`).

pub mod dmarc;
mod gzip;
pub mod tlsrpt;
pub mod write;

use mail_parser::{MessageParser, PartKind};
use std::time::{Duration, Instant};

use crate::extract::zip::{Archive, MemberData, ReadRanges};

/// Entrées au plus lues dans le répertoire d'une archive ZIP.
const MAX_ZIP_ENTRIES: usize = 16;
/// Imbrication MIME au plus lue dans un message de rapport.
const MAX_MIME_DEPTH: usize = 8;
/// Parties MIME au plus lues dans un message de rapport.
const MAX_MIME_PARTS: usize = 64;

/// Bornes de la lecture d'un rapport (plan du lot 7, §6.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportLimits {
    /// Taille d'une partie candidate, décodée de son encodage de transfert (10 Mio).
    pub max_part_bytes: usize,
    /// Taille du document décompressé (50 Mio).
    pub max_decompressed_bytes: usize,
    /// Rapport entre taille décompressée et taille compressée (200).
    pub max_ratio: usize,
    /// Lignes d'un rapport DMARC (100 000).
    pub max_dmarc_records: usize,
    /// Politiques d'un rapport TLS (1 000).
    pub max_tls_policies: usize,
    /// Détails d'échec d'une politique TLS (1 000).
    pub max_failure_details: usize,
    /// Imbrication des éléments XML ou JSON (32).
    pub max_xml_depth: usize,
    /// Longueur d'un texte, en octets (1 024).
    pub max_text_bytes: usize,
    /// Parties candidates essayées dans un message (4).
    pub max_candidate_parts: usize,
    /// Durée de la lecture (10 s).
    pub max_read_time: Duration,
}

impl Default for ReportLimits {
    fn default() -> Self {
        Self {
            max_part_bytes: 10 * 1024 * 1024,
            max_decompressed_bytes: 50 * 1024 * 1024,
            max_ratio: 200,
            max_dmarc_records: 100_000,
            max_tls_policies: 1_000,
            max_failure_details: 1_000,
            max_xml_depth: 32,
            max_text_bytes: 1_024,
            max_candidate_parts: 4,
            max_read_time: Duration::from_secs(10),
        }
    }
}

/// Échec de la lecture d'un rapport.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReportError {
    /// Le message n'est pas un message lisible.
    #[error("le message de rapport est illisible")]
    MailParse,
    /// Aucune partie du message ne ressemble à un rapport.
    #[error("aucun rapport dans le message")]
    NotFound,
    /// Document mal formé ou élément exigé absent (message du lecteur, sans donnée du rapport).
    #[error("rapport mal formé : {0}")]
    Parse(String),
    /// Archive gzip ou ZIP illisible.
    #[error("archive du rapport illisible")]
    Decompress,
    /// Partie ou document décompressé au-delà de sa borne de taille ou de rapport.
    #[error("rapport trop grand")]
    TooLarge,
    /// Borne de contenu dépassée (lignes, politiques, détails, profondeur, texte).
    #[error("borne du rapport dépassée : {0}")]
    Limits(&'static str),
    /// Échéance de la lecture dépassée.
    #[error("lecture du rapport trop longue")]
    Timeout,
}

impl ReportError {
    /// Raison courte et stable, pour les compteurs (`message`, `not_found`, `parse`,
    /// `decompress`, `too_large`, `limits`, `timeout`).
    pub fn reason(&self) -> &'static str {
        match self {
            ReportError::MailParse => "message",
            ReportError::NotFound => "not_found",
            ReportError::Parse(_) => "parse",
            ReportError::Decompress => "decompress",
            ReportError::TooLarge => "too_large",
            ReportError::Limits(_) => "limits",
            ReportError::Timeout => "timeout",
        }
    }
}

/// Sorte de rapport attendue à une adresse de rapports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportKind {
    /// Rapport DMARC agrégé.
    Dmarc,
    /// Rapport TLS SMTP.
    Tls,
}

/// Rapport lu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Report {
    /// Rapport DMARC agrégé.
    Dmarc(Box<dmarc::AggregateReport>),
    /// Rapport TLS SMTP.
    Tls(Box<tlsrpt::TlsReport>),
}

#[derive(Clone, Copy)]
enum Packing {
    Plain,
    Gzip,
    Zip,
}

/// Lit le rapport de sorte `kind` joint au message `raw`.
///
/// Les parties sont essayées dans l'ordre du message, [`ReportLimits::max_candidate_parts`] au
/// plus, quand leur type (DMARC : `gzip`, `x-gzip`, `zip`, `xml` ; TLS : `tlsrpt+gzip`,
/// `tlsrpt+zip`, `tlsrpt+json`) ou à défaut l'extension de leur nom (`.gz`, `.zip`, `.xml` ou
/// `.json`) les désigne ; la première lue est rendue. Une archive ZIP n'est lue que par une
/// entrée : la première au nom de l'extension attendue, sinon la première lisible.
///
/// # Errors
///
/// [`ReportError::MailParse`] pour un message illisible, [`ReportError::NotFound`] sans partie
/// candidate, [`ReportError::Timeout`] après l'échéance ; sinon l'erreur de la dernière partie
/// essayée.
pub fn read_message(
    raw: &[u8],
    kind: ReportKind,
    limits: &ReportLimits,
) -> Result<Report, ReportError> {
    let deadline = Instant::now() + limits.max_read_time;
    let message = MessageParser::new()
        .max_depth(MAX_MIME_DEPTH)
        .max_parts(MAX_MIME_PARTS)
        .parse(raw)
        .ok_or(ReportError::MailParse)?;
    let mut error = ReportError::NotFound;
    let mut candidates = 0usize;

    for part in message.root().parts() {
        if !matches!(
            part.kind(),
            PartKind::Text | PartKind::Binary | PartKind::InlineBinary
        ) {
            continue;
        }
        let subtype = part
            .content_type()
            .and_then(|content_type| content_type.subtype())
            .unwrap_or("");
        let extension = part
            .attachment_name()
            .and_then(|name| name.rsplit_once('.'))
            .map_or("", |(_, extension)| extension);
        let Some(packing) = packing(kind, subtype, extension) else {
            continue;
        };
        if candidates >= limits.max_candidate_parts {
            break;
        }
        candidates += 1;
        if Instant::now() >= deadline {
            return Err(ReportError::Timeout);
        }
        if part.decoded_len() > limits.max_part_bytes {
            error = ReportError::TooLarge;
            continue;
        }
        let content = part.decoded();
        match read_part(&content, packing, kind, limits, deadline) {
            Ok(report) => return Ok(report),
            Err(ReportError::Timeout) => return Err(ReportError::Timeout),
            Err(err) => error = err,
        }
    }
    Err(error)
}

/// Lit un document seul (XML pour DMARC, JSON pour TLS), sans enveloppe ni compression.
///
/// # Errors
///
/// Comme [`dmarc::AggregateReport::parse_xml`] et [`tlsrpt::TlsReport::parse_json`].
pub fn read_document(
    document: &[u8],
    kind: ReportKind,
    limits: &ReportLimits,
) -> Result<Report, ReportError> {
    let deadline = Instant::now() + limits.max_read_time;
    parse_document(document, kind, limits, deadline)
}

fn packing(kind: ReportKind, subtype: &str, extension: &str) -> Option<Packing> {
    let is = |value: &str, expected: &str| value.eq_ignore_ascii_case(expected);
    let by_subtype = match kind {
        ReportKind::Dmarc => {
            if is(subtype, "gzip") || is(subtype, "x-gzip") {
                Some(Packing::Gzip)
            } else if is(subtype, "zip") || is(subtype, "x-zip-compressed") {
                Some(Packing::Zip)
            } else if is(subtype, "xml") {
                Some(Packing::Plain)
            } else {
                None
            }
        }
        ReportKind::Tls => {
            if is(subtype, "tlsrpt+gzip") {
                Some(Packing::Gzip)
            } else if is(subtype, "tlsrpt+zip") {
                Some(Packing::Zip)
            } else if is(subtype, "tlsrpt+json") {
                Some(Packing::Plain)
            } else {
                None
            }
        }
    };
    by_subtype.or_else(|| {
        if is(extension, "gz") {
            Some(Packing::Gzip)
        } else if is(extension, "zip") {
            Some(Packing::Zip)
        } else if is(extension, document_extension(kind)) {
            Some(Packing::Plain)
        } else {
            None
        }
    })
}

fn document_extension(kind: ReportKind) -> &'static str {
    match kind {
        ReportKind::Dmarc => "xml",
        ReportKind::Tls => "json",
    }
}

fn read_part(
    content: &[u8],
    packing: Packing,
    kind: ReportKind,
    limits: &ReportLimits,
    deadline: Instant,
) -> Result<Report, ReportError> {
    let cap = limits
        .max_decompressed_bytes
        .min(content.len().saturating_mul(limits.max_ratio));
    match packing {
        Packing::Plain => {
            if content.len() > limits.max_decompressed_bytes {
                return Err(ReportError::TooLarge);
            }
            parse_document(content, kind, limits, deadline)
        }
        Packing::Gzip => {
            let document = gzip::gunzip(content, cap)?;
            parse_document(&document, kind, limits, deadline)
        }
        Packing::Zip => {
            let document = unzip(content, kind, limits)?;
            parse_document(&document, kind, limits, deadline)
        }
    }
}

fn unzip(content: &[u8], kind: ReportKind, limits: &ReportLimits) -> Result<Vec<u8>, ReportError> {
    let mut entries = Vec::new();
    let archive =
        Archive::open(content, &mut entries, MAX_ZIP_ENTRIES).ok_or(ReportError::Decompress)?;
    let extension = document_extension(kind).as_bytes();
    let wanted = |name: &[u8]| {
        name.len() > extension.len()
            && name[name.len() - extension.len() - 1] == b'.'
            && name[name.len() - extension.len()..].eq_ignore_ascii_case(extension)
    };
    let member = archive
        .members()
        .find(|member| member.is_readable() && wanted(member.name))
        .or_else(|| archive.members().find(|member| member.is_readable()))
        .ok_or(ReportError::Decompress)?;
    let mut claimed = ReadRanges::default();
    match archive
        .read(&member, &mut claimed)
        .ok_or(ReportError::Decompress)?
    {
        MemberData::Stored(body) => {
            if body.len() > limits.max_decompressed_bytes {
                return Err(ReportError::TooLarge);
            }
            Ok(body.to_vec())
        }
        MemberData::Deflated(body) => {
            let cap = limits
                .max_decompressed_bytes
                .min(body.len().saturating_mul(limits.max_ratio));
            gzip::inflate(body, cap).map(|(document, _)| document)
        }
    }
}

fn parse_document(
    document: &[u8],
    kind: ReportKind,
    limits: &ReportLimits,
    deadline: Instant,
) -> Result<Report, ReportError> {
    if Instant::now() >= deadline {
        return Err(ReportError::Timeout);
    }
    match kind {
        ReportKind::Dmarc => dmarc::AggregateReport::parse_xml(document, limits, Some(deadline))
            .map(|report| Report::Dmarc(Box::new(report))),
        ReportKind::Tls => tlsrpt::TlsReport::parse_json(document, limits)
            .map(|report| Report::Tls(Box::new(report))),
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
mod tests;
