/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 9c du programme courrier) : porté de Stalwart `text-extract`
// (`src/lib.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::extract`, syntaxe de l'édition 2021, essais de Stalwart retirés ; `flate2`
// remplacé par `miniz_oxide` (`inflate`) ; déchiffrement PDF non porté (`Error::Encrypted`) ;
// échéance de temps par appel (`Extractor::extract_until`) ; types publics documentés.

//! Texte des pièces jointes (plan du lot 9, §4, sous-lot 9c) : PDF, DOCX, XLSX, PPTX, ODT, ODS,
//! ODP, EPUB et RTF ramenés à du texte brut, pour l'index plein texte (champ `a` de
//! [`crate::text`]).
//!
//! Porté de Stalwart `text-extract` (décision R5), **sans réseau, sans base, sans chiffrement** :
//!
//! * **PDF chiffrés non lus** : le déchiffrement de Stalwart (`pdf/crypt` : RC4, AES-CBC, MD5,
//!   SHA-2) n'est pas porté, ces primitives n'existant qu'à travers `lyxal_crypto` (§11.3 des
//!   standards, question Q5) ; un PDF qui déclare `/Encrypt` est refusé par
//!   [`Error::Encrypted`] et compté par l'appelant.
//! * **Bornes** ([`Limits`], valeurs par défaut de Stalwart) : octets lus par document, texte
//!   produit, entrées et parties d'une archive, octets décompressés par partie et au total
//!   (rapport de décompression borné : une bombe s'arrête au budget), profondeur RTF, objets
//!   PDF ; au-delà, texte tronqué ([`Extraction::truncated`]) ou document refusé
//!   ([`Error::TooLarge`]). Une **échéance** ([`Extractor::extract_until`], ajout de Lyxal)
//!   arrête la lecture d'un document trop lent : texte rendu jusque-là, noté tronqué et
//!   [`Extraction::timed_out`].
//! * Aucun `panic!`, aucun `unwrap` ni indexation hors bornes dans la source (accès par `get`) ;
//!   aucune récursion non bornée ; aucun texte journalisé.
//!
//! Provenance et écarts : `SOURCES.md` ; mentions des projets tiers repris par Stalwart
//! (pdf.js, PDFBox, pdfminer.six, pypdf, hayro, lopdf, pdf_oxide, tables d'Adobe et d'Unicode) :
//! `LICENSES/text-extract-CREDITS.md`.

mod epub;
mod html;
pub(crate) mod inflate;
mod odf;
mod ooxml;
mod output;
mod package;
mod pdf;
mod rtf;
mod utf8;
mod xml;
pub(crate) mod zip;

use output::Output;
use package::Package;
use std::time::Instant;
use xml::stream::{Budget, Buffers};
use zip::{Archive, Entry, MemberData, ReadRanges};

const MIMETYPE: &[u8] = b"mimetype";
const MAX_MIMETYPE: usize = 128;

/// Format d'un document lu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    /// Traitement de texte Office Open XML (`.docx`, `.docm`, `.dotx`, `.dotm`).
    Docx,
    /// Tableur Office Open XML (`.xlsx`…).
    Xlsx,
    /// Présentation Office Open XML (`.pptx`…).
    Pptx,
    /// Texte OpenDocument (`.odt`, `.ott`).
    Odt,
    /// Tableur OpenDocument (`.ods`, `.ots`).
    Ods,
    /// Présentation OpenDocument (`.odp`, `.otp`).
    Odp,
    /// Livre EPUB.
    Epub,
    /// Rich Text Format.
    Rtf,
    /// PDF non chiffré.
    Pdf,
}

/// Indices sur un document : type MIME déclaré et nom de fichier (le format est reconnu d'après
/// le contenu ; les indices départagent et évitent de lire ce qui ne peut pas l'être).
#[derive(Debug, Clone, Copy, Default)]
pub struct Hints<'a> {
    media_type: Option<(&'a str, &'a str)>,
    file_name: Option<&'a str>,
}

/// Bornes de la lecture d'un document (valeurs par défaut de Stalwart, plan du lot 9, §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Octets au plus d'un document lu (au-delà : [`Error::TooLarge`]).
    pub max_input_bytes: usize,
    /// Octets de texte produits au plus (au-delà : texte tronqué).
    pub max_output_bytes: usize,
    /// Entrées au plus lues dans le répertoire d'une archive ZIP.
    pub max_entries: usize,
    /// Parties au plus lues dans une archive.
    pub max_parts: usize,
    /// Octets décompressés au plus par partie d'archive ou par flux PDF.
    pub max_part_bytes: u64,
    /// Octets décompressés au plus pour tout le document.
    pub max_total_bytes: u64,
    /// Profondeur au plus des groupes RTF.
    pub max_rtf_depth: usize,
    /// Objets au plus d'un PDF.
    pub max_pdf_objects: usize,
}

/// Résultat d'une lecture réussie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extraction {
    /// Format reconnu.
    pub format: Format,
    /// Texte coupé par une borne ou par l'échéance.
    pub truncated: bool,
    /// Lecture arrêtée par l'échéance (texte rendu jusque-là).
    pub timed_out: bool,
    /// Octets de texte écrits.
    pub bytes_written: usize,
    /// Octets décompressés.
    pub bytes_decompressed: u64,
}

/// Raison d'un document non lu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// Format non reconnu, ou document trop abîmé pour être lu.
    Unsupported,
    /// Document plus grand que [`Limits::max_input_bytes`].
    TooLarge,
    /// PDF chiffré (déchiffrement non porté, question Q5 du plan du lot 9).
    Encrypted,
}

/// Échec d'une lecture, avec les octets décompressés avant l'échec (budget de l'appelant).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Failure {
    /// Raison.
    pub error: Error,
    /// Octets décompressés avant l'échec.
    pub bytes_decompressed: u64,
}

/// Lecteur de documents, réutilisable : garde ses tampons d'un appel à l'autre (bornés après
/// chaque document).
#[derive(Default)]
pub struct Extractor {
    limits: Limits,
    entries: Vec<Entry>,
    claimed: ReadRanges,
    buffers: Buffers,
    ooxml: ooxml::Scratch,
    epub: epub::Scratch,
    rtf: rtf::Scratch,
    pdf: pdf::Scratch,
}

enum Container {
    Ooxml,
    Odf(Option<Format>),
    Epub,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_input_bytes: 64 << 20,
            max_output_bytes: 4 << 20,
            max_entries: 10_000,
            max_parts: 10_000,
            max_part_bytes: 64 << 20,
            max_total_bytes: 256 << 20,
            max_rtf_depth: 256,
            max_pdf_objects: 1 << 20,
        }
    }
}

impl<'a> Hints<'a> {
    /// Aucun indice.
    pub fn new() -> Self {
        Hints::default()
    }

    /// Type MIME déclaré (`type/sous-type`, paramètres ignorés).
    pub fn with_media_type(mut self, media_type: &'a str) -> Self {
        let essence = media_type
            .split_once(';')
            .map_or(media_type, |(essence, _)| essence)
            .trim();
        self.media_type = Some(essence.split_once('/').unwrap_or((essence, "")));
        self
    }

    /// Type MIME déclaré, en deux parties.
    pub fn with_media_type_parts(mut self, type_: &'a str, subtype: &'a str) -> Self {
        self.media_type = Some((type_, subtype));
        self
    }

    /// Nom de fichier déclaré.
    pub fn with_file_name(mut self, file_name: &'a str) -> Self {
        self.file_name = Some(file_name);
        self
    }

    /// Format annoncé par le type MIME, sinon par l'extension du nom.
    pub fn format(&self) -> Option<Format> {
        self.media_type_format().or_else(|| self.extension_format())
    }

    /// Faux si les indices disent sûrement un format non lu (image, son…) : le document n'est
    /// alors pas ouvert.
    pub fn may_be_supported(&self) -> bool {
        match self.media_type {
            None => self.file_name.is_none() || self.extension_format().is_some(),
            Some(_) => {
                self.media_type_format().is_some()
                    || self.extension_format().is_some()
                    || (self.is_generic_media_type() && !self.has_extension())
            }
        }
    }

    fn media_type_format(&self) -> Option<Format> {
        let (type_, subtype) = self.media_type?;
        if hashify::set_ignore_case!(type_.as_bytes(), b"text") {
            return hashify::map_ignore_case!(subtype.as_bytes(), Format,
                b"rtf" => Format::Rtf,
                b"pdf" => Format::Pdf,
                b"x-pdf" => Format::Pdf,
            )
            .copied();
        }
        if !hashify::set_ignore_case!(type_.as_bytes(), b"application") {
            return None;
        }
        hashify::map_ignore_case!(subtype.as_bytes(), Format,
            b"vnd.openxmlformats-officedocument.wordprocessingml.document" => Format::Docx,
            b"vnd.openxmlformats-officedocument.wordprocessingml.template" => Format::Docx,
            b"vnd.ms-word.document.macroenabled.12" => Format::Docx,
            b"vnd.ms-word.template.macroenabled.12" => Format::Docx,
            b"vnd.openxmlformats-officedocument.spreadsheetml.sheet" => Format::Xlsx,
            b"vnd.openxmlformats-officedocument.spreadsheetml.template" => Format::Xlsx,
            b"vnd.ms-excel.sheet.macroenabled.12" => Format::Xlsx,
            b"vnd.ms-excel.template.macroenabled.12" => Format::Xlsx,
            b"vnd.openxmlformats-officedocument.presentationml.presentation" => Format::Pptx,
            b"vnd.openxmlformats-officedocument.presentationml.slideshow" => Format::Pptx,
            b"vnd.openxmlformats-officedocument.presentationml.template" => Format::Pptx,
            b"vnd.ms-powerpoint.presentation.macroenabled.12" => Format::Pptx,
            b"vnd.ms-powerpoint.slideshow.macroenabled.12" => Format::Pptx,
            b"vnd.oasis.opendocument.text" => Format::Odt,
            b"vnd.oasis.opendocument.text-template" => Format::Odt,
            b"vnd.oasis.opendocument.spreadsheet" => Format::Ods,
            b"vnd.oasis.opendocument.spreadsheet-template" => Format::Ods,
            b"vnd.oasis.opendocument.presentation" => Format::Odp,
            b"vnd.oasis.opendocument.presentation-template" => Format::Odp,
            b"epub+zip" => Format::Epub,
            b"rtf" => Format::Rtf,
            b"x-rtf" => Format::Rtf,
            b"pdf" => Format::Pdf,
            b"x-pdf" => Format::Pdf,
            b"acrobat" => Format::Pdf,
            b"vnd.pdf" => Format::Pdf,
        )
        .copied()
    }

    fn is_generic_media_type(&self) -> bool {
        self.media_type.is_some_and(|(type_, subtype)| {
            hashify::set_ignore_case!(type_.as_bytes(), b"application")
                && hashify::set_ignore_case!(
                    subtype.as_bytes(),
                    b"octet-stream",
                    b"zip",
                    b"x-zip",
                    b"x-zip-compressed",
                    b"msword",
                    b"vnd.ms-excel",
                    b"vnd.ms-powerpoint",
                    b"vnd.ms-office",
                    b"force-download",
                    b"x-download",
                    b"download",
                    b"binary",
                    b"unknown",
                )
        })
    }

    fn has_extension(&self) -> bool {
        self.file_name.is_some_and(|name| {
            name.rsplit_once('.')
                .is_some_and(|(stem, _)| !stem.is_empty())
        })
    }

    fn extension_format(&self) -> Option<Format> {
        let (_, extension) = self.file_name?.rsplit_once('.')?;
        hashify::map_ignore_case!(extension.as_bytes().trim_ascii_end(), Format,
            b"docx" => Format::Docx,
            b"docm" => Format::Docx,
            b"dotx" => Format::Docx,
            b"dotm" => Format::Docx,
            b"xlsx" => Format::Xlsx,
            b"xlsm" => Format::Xlsx,
            b"xltx" => Format::Xlsx,
            b"xltm" => Format::Xlsx,
            b"pptx" => Format::Pptx,
            b"pptm" => Format::Pptx,
            b"ppsx" => Format::Pptx,
            b"ppsm" => Format::Pptx,
            b"potx" => Format::Pptx,
            b"potm" => Format::Pptx,
            b"odt" => Format::Odt,
            b"ott" => Format::Odt,
            b"ods" => Format::Ods,
            b"ots" => Format::Ods,
            b"odp" => Format::Odp,
            b"otp" => Format::Odp,
            b"epub" => Format::Epub,
            b"rtf" => Format::Rtf,
            b"pdf" => Format::Pdf,
        )
        .copied()
    }
}

impl Extractor {
    /// Lecteur sous ces bornes.
    pub fn new(limits: Limits) -> Self {
        Extractor {
            limits,
            ..Default::default()
        }
    }

    /// Bornes.
    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    /// Bornes, à régler entre deux documents (budget restant d'un message).
    pub fn limits_mut(&mut self) -> &mut Limits {
        &mut self.limits
    }

    /// Texte du document `data` ajouté à `out` (rien d'ajouté en cas d'échec).
    pub fn extract(
        &mut self,
        data: &[u8],
        hints: Hints<'_>,
        out: &mut String,
    ) -> Result<Extraction, Failure> {
        self.extract_until(data, hints, out, None)
    }

    /// Comme [`Extractor::extract`], arrêté à l'échéance `deadline` : texte rendu jusque-là,
    /// noté tronqué et [`Extraction::timed_out`] (contrôle de l'horloge au fil de la lecture).
    pub fn extract_until(
        &mut self,
        data: &[u8],
        hints: Hints<'_>,
        out: &mut String,
        deadline: Option<Instant>,
    ) -> Result<Extraction, Failure> {
        if data.len() > self.limits.max_input_bytes {
            return Err(Error::TooLarge.into());
        }
        let original_len = out.len();
        self.extract_into(data, hints, out, deadline)
            .inspect_err(|_| out.truncate(original_len))
    }

    fn extract_into(
        &mut self,
        data: &[u8],
        hints: Hints<'_>,
        out: &mut String,
        deadline: Option<Instant>,
    ) -> Result<Extraction, Failure> {
        let mut output = Output::new(out, self.limits.max_output_bytes, deadline);
        if rtf::is_rtf(data) {
            rtf::extract(data, &mut self.rtf, self.limits.max_rtf_depth, &mut output);
            return Ok(Extraction {
                format: Format::Rtf,
                truncated: output.is_full(),
                timed_out: output.timed_out(),
                bytes_written: output.written(),
                bytes_decompressed: 0,
            });
        }
        if pdf::is_pdf(data) {
            let summary = pdf::extract(data, &mut self.pdf, &self.limits, &mut output)?;
            return Ok(Extraction {
                format: Format::Pdf,
                truncated: output.is_full() || summary.truncated,
                timed_out: output.timed_out(),
                bytes_written: output.written(),
                bytes_decompressed: summary.used_bytes,
            });
        }

        let Extractor {
            limits,
            entries,
            claimed,
            buffers,
            ooxml,
            epub,
            ..
        } = self;
        let archive = Archive::open(data, entries, limits.max_entries).ok_or(Error::Unsupported)?;
        claimed.clear();
        let mut package = Package {
            archive: &archive,
            buffers,
            claimed,
            budget: Budget {
                part_bytes: limits.max_part_bytes,
                total_bytes: limits.max_total_bytes,
                parts: limits.max_parts,
                used_bytes: 0,
                used_parts: 0,
                truncated: archive.entries_truncated,
            },
        };
        let container = detect(&mut package, hints).ok_or(Error::Unsupported)?;
        let format = match container {
            Container::Ooxml => ooxml::extract(&mut package, ooxml, &mut output),
            Container::Odf(declared) => odf::extract(&mut package, declared, &mut output),
            Container::Epub => {
                epub::extract(&mut package, epub, &mut output);
                Some(Format::Epub)
            }
        }
        .ok_or(Failure {
            error: Error::Unsupported,
            bytes_decompressed: package.budget.used_bytes,
        })?;
        Ok(Extraction {
            format,
            truncated: output.is_full() || package.budget.truncated,
            timed_out: output.timed_out(),
            bytes_written: output.written(),
            bytes_decompressed: package.budget.used_bytes,
        })
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Failure {
            error,
            bytes_decompressed: 0,
        }
    }
}

fn detect(package: &mut Package<'_, '_>, hints: Hints<'_>) -> Option<Container> {
    let archive = package.archive;
    let declared =
        archive
            .find(MIMETYPE)
            .and_then(|member| match archive.read(&member, package.claimed)? {
                MemberData::Stored(value) if value.len() <= MAX_MIMETYPE => Some(value),
                _ => None,
            });
    if let Some(declared) = declared {
        if hashify::set!(declared.trim_ascii(), b"application/epub+zip") {
            return Some(Container::Epub);
        }
        if let Some(format) = odf::format_from_mimetype(declared) {
            return Some(Container::Odf(Some(format)));
        }
    }
    let has_odf_content = archive.contains(odf::CONTENT);
    let has_epub_container = archive.contains(epub::CONTAINER);
    if ooxml::is_package(package) {
        return Some(Container::Ooxml);
    }
    match (has_odf_content, has_epub_container) {
        (true, true) => Some(match hints.format() {
            Some(Format::Epub) => Container::Epub,
            _ => Container::Odf(None),
        }),
        (true, false) => Some(Container::Odf(None)),
        (false, true) => Some(Container::Epub),
        (false, false) => None,
    }
}

/// Texte d'un document lu par un lecteur neuf (voir [`Extractor::extract`]).
pub fn extract(
    data: &[u8],
    hints: Hints<'_>,
    limits: &Limits,
    out: &mut String,
) -> Result<Extraction, Failure> {
    Extractor::new(*limits).extract(data, hints, out)
}
