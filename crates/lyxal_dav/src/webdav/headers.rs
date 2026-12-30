// SPDX-License-Identifier: AGPL-3.0-only

//! En-têtes d'une requête (RFC 4918 §10, RFC 8144 ; écrit pour Lyxal).

use super::{
    addressbook::CardData,
    condition::IfHeader,
    date,
    error::{DavHeader, DavRequestError},
    etag::{self, ETag, ETagCondition, ETagOutcome},
    path::{PathError, ResourcePath},
};
use crate::vcard::VcardVersion;
use jiff::Timestamp;

/// `Depth`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Depth {
    /// `0` : la ressource seule.
    Zero,
    /// `1` : la ressource et ses membres.
    One,
    /// `infinity` : tout ce qu'elle contient.
    Infinity,
}

impl Depth {
    pub(super) fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "0" => Some(Self::Zero),
            "1" => Some(Self::One),
            text => text
                .eq_ignore_ascii_case("infinity")
                .then_some(Self::Infinity),
        }
    }
}

/// Souhaits du client (`Prefer`, RFC 7240 et 8144). Un souhait inconnu est ignoré.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Prefer {
    /// `return` : le premier compte.
    pub returns: Option<ReturnPreference>,
    /// `depth-noroot` : les membres, sans la collection.
    pub depth_noroot: bool,
}

/// Valeur de `return`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReturnPreference {
    /// `minimal`, aussi demandé par `Brief: t` ou par l'ancienne forme `return-minimal`.
    Minimal,
    /// `representation`.
    Representation,
}

impl Prefer {
    fn add(&mut self, value: &str) {
        for wish in value.split(',') {
            // `wish; paramètre` : aucun de ceux-ci n'a de paramètre défini.
            let wish = wish.split(';').next().unwrap_or_default();
            let (name, value) = wish.split_once('=').unwrap_or((wish, ""));
            let value = value.trim().trim_matches('"').to_ascii_lowercase();
            let returns = match (name.trim().to_ascii_lowercase().as_str(), value.as_str()) {
                ("return", "minimal") | ("return-minimal", "") => ReturnPreference::Minimal,
                ("return", "representation") | ("return-representation", "") => {
                    ReturnPreference::Representation
                }
                ("depth-noroot", _) => {
                    self.depth_noroot = true;
                    continue;
                }
                _ => continue,
            };
            self.returns.get_or_insert(returns);
        }
    }
}

/// En-têtes de WebDAV d'une requête.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DavHeaders {
    /// `Depth`. Absent, sa valeur dépend de la méthode : `infinity` pour `PROPFIND`, `COPY` et
    /// `MOVE`, `0` pour `REPORT`.
    pub depth: Option<Depth>,
    /// `Destination`.
    pub destination: Option<ResourcePath>,
    /// `Overwrite` : faux pour `F`, vrai s'il est absent.
    pub overwrite: bool,
    /// `If`.
    pub condition: Option<IfHeader>,
    /// `If-Match`.
    pub if_match: Option<ETagCondition>,
    /// `If-None-Match`.
    pub if_none_match: Option<ETagCondition>,
    /// `If-Schedule-Tag-Match` (RFC 6638 §8.3) : une seule valeur.
    pub if_schedule_tag_match: Option<ETag>,
    /// `Schedule-Reply` (RFC 6638 §8.1) : faux si l'invité supprime sans répondre.
    pub schedule_reply: bool,
    /// `If-Modified-Since`, sans effet à côté d'`If-None-Match`. Une date illisible est ignorée,
    /// comme l'exige la RFC 9110 §13.1.3.
    pub if_modified_since: Option<Timestamp>,
    /// `If-Unmodified-Since`, sans effet à côté d'`If-Match` ; date illisible ignorée (§13.1.4).
    pub if_unmodified_since: Option<Timestamp>,
    /// `Prefer` et `Brief`.
    pub prefer: Prefer,
    /// `Accept`.
    pub accept: Option<String>,
    /// `Content-Type`.
    pub content_type: Option<String>,
    /// `Content-Range` est présent : un `PUT` partiel, refusé (RFC 9110 §14.5).
    pub partial: bool,
}

impl DavHeaders {
    /// Lit les en-têtes, nommés sans casse ; les autres sont ignorés. `authority` : nom de ce
    /// serveur vu par le client ([`ResourcePath::resolve`]).
    pub fn read<'h>(
        headers: impl IntoIterator<Item = (&'h str, &'h [u8])>,
        authority: &str,
    ) -> Result<Self, DavRequestError> {
        let mut depth = None;
        let mut destination = None;
        let mut overwrite = None;
        let mut condition = None;
        let mut prefer = Prefer::default();
        let mut brief = false;
        let (mut if_modified_since, mut if_unmodified_since) = (None, None);
        let mut if_schedule_tag_match = None;
        let mut schedule_reply = None;
        let mut content_type = None;
        let mut accept: Option<String> = None;
        let mut partial = false;
        let (mut if_match, mut if_none_match) = (String::new(), String::new());
        let (mut has_match, mut has_none_match) = (false, false);
        for (name, value) in headers {
            let text = std::str::from_utf8(value);
            match name.to_ascii_lowercase().as_str() {
                "depth" => single(
                    &mut depth,
                    DavHeader::Depth,
                    text.ok().and_then(Depth::parse),
                )?,
                "destination" => {
                    let path = match text.map(|text| ResourcePath::resolve(text, authority)) {
                        Ok(Err(PathError::OtherServer)) => {
                            return Err(DavRequestError::OtherServer)
                        }
                        Ok(Ok(path)) => Some(path),
                        _ => None,
                    };
                    single(&mut destination, DavHeader::Destination, path)?;
                }
                "overwrite" => single(
                    &mut overwrite,
                    DavHeader::Overwrite,
                    text.ok().and_then(flag),
                )?,
                "schedule-reply" => single(
                    &mut schedule_reply,
                    DavHeader::ScheduleReply,
                    text.ok().and_then(flag),
                )?,
                "if" => {
                    let bad = DavRequestError::Header(DavHeader::If);
                    let value = IfHeader::parse(text.map_err(|_| bad)?, authority)?;
                    single(&mut condition, DavHeader::If, Some(value))?;
                }
                "if-match" => {
                    has_match = true;
                    join(&mut if_match, DavHeader::IfMatch, text.ok())?;
                }
                "if-none-match" => {
                    has_none_match = true;
                    join(&mut if_none_match, DavHeader::IfNoneMatch, text.ok())?;
                }
                "if-schedule-tag-match" => {
                    let tag = text.ok().and_then(|text| ETag::read(text.trim()));
                    let tag = tag.filter(|(_, rest)| rest.is_empty()).map(|(tag, _)| tag);
                    single(
                        &mut if_schedule_tag_match,
                        DavHeader::IfScheduleTagMatch,
                        tag,
                    )?;
                }
                "if-modified-since" => {
                    if_modified_since = text.ok().and_then(date::parse);
                }
                "if-unmodified-since" => {
                    if_unmodified_since = text.ok().and_then(date::parse);
                }
                "accept" => {
                    let text = text.unwrap_or_default();
                    accept = Some(match accept {
                        Some(all) => format!("{all}, {text}"),
                        None => text.to_string(),
                    });
                }
                "content-type" => content_type = text.ok().map(str::to_string),
                "content-range" => partial = true,
                "prefer" => prefer.add(text.unwrap_or_default()),
                "brief" => brief |= text.is_ok_and(|text| text.trim().eq_ignore_ascii_case("t")),
                _ => {}
            }
        }
        if brief {
            prefer.returns.get_or_insert(ReturnPreference::Minimal);
        }
        let tags = |present: bool, value: &str, header| {
            present
                .then(|| ETagCondition::parse(value).ok_or(DavRequestError::Header(header)))
                .transpose()
        };
        Ok(Self {
            depth,
            destination,
            overwrite: overwrite.unwrap_or(true),
            condition,
            if_match: tags(has_match, &if_match, DavHeader::IfMatch)?,
            if_none_match: tags(has_none_match, &if_none_match, DavHeader::IfNoneMatch)?,
            if_schedule_tag_match,
            schedule_reply: schedule_reply.unwrap_or(true),
            if_modified_since,
            if_unmodified_since,
            prefer,
            accept,
            content_type,
            partial,
        })
    }

    /// Version des fiches que le client préfère.
    pub(super) fn vcard(&self) -> VcardVersion {
        CardData::accepted(self.accept.as_deref().unwrap_or_default())
    }

    /// Applique `If-Match` puis `If-None-Match` (RFC 9110 §13.2.2). `exists` : la ressource existe ;
    /// `current` : son `ETag`, si elle en a un ; `read` : la méthode est `GET` ou `HEAD`.
    pub fn check_etags(&self, exists: bool, current: Option<&ETag>, read: bool) -> ETagOutcome {
        etag::check(
            self.if_match.as_ref(),
            self.if_none_match.as_ref(),
            exists,
            current,
            read,
        )
    }
}

/// `T` ou `F`.
fn flag(text: &str) -> Option<bool> {
    match text.trim() {
        "T" | "t" => Some(true),
        "F" | "f" => Some(false),
        _ => None,
    }
}

/// En-tête unique : illisible ou répété, il est refusé.
fn single<T>(
    slot: &mut Option<T>,
    header: DavHeader,
    value: Option<T>,
) -> Result<(), DavRequestError> {
    match (value, &slot) {
        (Some(value), None) => {
            *slot = Some(value);
            Ok(())
        }
        _ => Err(DavRequestError::Header(header)),
    }
}

/// En-tête en liste : les lignes se suivent (RFC 9110 §5.3).
fn join(all: &mut String, header: DavHeader, value: Option<&str>) -> Result<(), DavRequestError> {
    let value = value.ok_or(DavRequestError::Header(header))?;
    if !all.is_empty() {
        all.push(',');
    }
    all.push_str(value);
    Ok(())
}
