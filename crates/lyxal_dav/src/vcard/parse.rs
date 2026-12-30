// SPDX-License-Identifier: AGPL-3.0-only
//
// Modèle : Stalwart 1.1.1 (commit 3adead9), crates/calcard/src/vcard/parser.rs (paramètres sans
// nom, base64 et QUOTED-PRINTABLE sans repli). Lecture réécrite pour Lyxal ligne par ligne :
// positions, bornes et diagnostics.

//! Lecture bornée d'un fichier de cartes.

use super::{
    date::{basic_offset, PartialDate},
    encoding, media,
    model::{Entry, Vcard},
    names::{Dialect, Property, ValueType},
    value::{is_uri, unescape_uri, Binary, Value},
};
use crate::{
    text::{decode, Caret, Edit, Head, InvalidUtf8, LineId, Param, Source},
    DavFormatError, Diagnostic, DiagnosticKind, Limit, Limits, MalformedReason, Parsed,
};
use std::borrow::Cow;

/// Lit une carte ou plusieurs (2.1, 3.0, 4.0). Un repli placé dans un caractère est déplacé après
/// lui et signalé ; tout autre octet qui n'est pas de l'UTF-8 est refusé.
pub fn parse_vcards(input: &[u8], limits: &Limits) -> Result<Parsed<Vec<Vcard>>, DavFormatError> {
    let mut diagnostics = Vec::new();
    let text = decode(input, limits, InvalidUtf8::Reject, &mut diagnostics)?;
    parse_text(&text, limits, diagnostics)
}

/// Lit un import. Comme [`parse_vcards`], mais une ligne qui n'est pas en UTF-8 est convertie
/// depuis le jeu que nomme son `CHARSET` ; à défaut, les octets invalides sont remplacés par
/// U+FFFD. Les deux cas sont signalés : le texte source est alors le texte converti.
pub fn parse_vcards_import(
    input: &[u8],
    limits: &Limits,
) -> Result<Parsed<Vec<Vcard>>, DavFormatError> {
    if input.len() > limits.max_input_bytes {
        return Err(DavFormatError::too_large(Limit::InputBytes));
    }
    let mut diagnostics = Vec::new();
    let input = encoding::transcode(input, &mut diagnostics);
    let text = decode(&input, limits, InvalidUtf8::Replace, &mut diagnostics)?;
    parse_text(&text, limits, diagnostics)
}

impl Vcard {
    /// Applique des éditions au texte reçu et relit le résultat. Les lignes que rien ne désigne
    /// gardent leurs octets ; la carte d'origine ne change pas.
    ///
    /// Une carte 2.1, ou dont une valeur continue sur des lignes non repliées, est refusée
    /// ([`DavFormatError::Unwritable`]) : elle se convertit d'abord ([`Vcard::render`]).
    pub fn apply(
        &self,
        edits: Vec<Edit>,
        limits: &Limits,
    ) -> Result<Parsed<Vcard>, DavFormatError> {
        if self.needs_rewriting() {
            return Err(DavFormatError::Unwritable);
        }
        let text = self.source.edited(edits, limits, caret(self.dialect))?;
        let mut parsed = parse_vcards(text.as_bytes(), limits)?;
        match (parsed.value.pop(), parsed.value.is_empty()) {
            (Some(value), true) => Ok(Parsed {
                value,
                diagnostics: parsed.diagnostics,
            }),
            _ => Err(DavFormatError::NotVcard),
        }
    }
}

/// L'accent circonflexe ne code rien avant la 4.0 (RFC 6868).
pub(super) fn caret(dialect: Dialect) -> Caret {
    match dialect {
        Dialect::V4 => Caret::Encoded,
        Dialect::Legacy | Dialect::V3 => Caret::Literal,
    }
}

fn parse_text(
    text: &str,
    limits: &Limits,
    mut diagnostics: Vec<Diagnostic>,
) -> Result<Parsed<Vec<Vcard>>, DavFormatError> {
    let source = Source::scan(text, limits, &mut diagnostics)?;
    let mut reader = Reader {
        source: &source,
        limits,
        diagnostics,
        next: LineId(0),
        total_values: 0,
    };
    let mut cards = Vec::new();
    while let Some(line) = reader.advance() {
        match boundary(&reader.content(line), limits)? {
            Some(Boundary::Begin(true)) => {
                if cards.len() >= limits.max_components {
                    return Err(DavFormatError::too_large(Limit::Components));
                }
                cards.push(reader.card(line)?);
            }
            Some(Boundary::Begin(false)) => return Err(DavFormatError::NotVcard),
            Some(Boundary::End(_)) => {
                return Err(reader.malformed(MalformedReason::UnexpectedEnd, line));
            }
            None => reader.report(DiagnosticKind::InvalidLine, line),
        }
    }
    let mut diagnostics = reader.diagnostics;
    // Relevés du découpage et de la lecture mêlés : remis dans l'ordre du texte.
    diagnostics.sort_by_key(|diagnostic| diagnostic.line);
    let value = match <[Card; 1]>::try_from(cards) {
        // Une seule carte garde tout le texte reçu.
        Ok([card]) => vec![card.with_source(source)],
        Err(cards) => cards
            .into_iter()
            .map(|card| card.cut_from(&source))
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default(),
    };
    if value.is_empty() {
        return Err(DavFormatError::NotVcard);
    }
    Ok(Parsed { value, diagnostics })
}

/// Carte lue, dont les positions sont celles du fichier.
struct Card {
    dialect: Dialect,
    entries: Vec<Entry>,
    begin: LineId,
    end: LineId,
}

impl Card {
    fn with_source(self, source: Source) -> Vcard {
        Vcard {
            dialect: self.dialect,
            entries: self.entries,
            begin: self.begin,
            source,
        }
    }

    fn cut_from(mut self, source: &Source) -> Option<Vcard> {
        let section = source.section(self.begin, self.end)?;
        let shift = |line: LineId| LineId(line.0.saturating_sub(self.begin.0));
        for entry in &mut self.entries {
            entry.lines = entry.lines.map(|(first, last)| (shift(first), shift(last)));
        }
        self.begin = LineId(0);
        Some(self.with_source(section))
    }
}

/// `BEGIN` ou `END`, et vrai si c'est celui d'une carte.
enum Boundary {
    Begin(bool),
    End(bool),
}

fn boundary(content: &str, limits: &Limits) -> Result<Option<Boundary>, DavFormatError> {
    let Some(head) = Head::split(content, limits)? else {
        return Ok(None);
    };
    let is_card = head.value().trim().eq_ignore_ascii_case("VCARD");
    let name = split_group(head.name()).1;
    Ok(if name.eq_ignore_ascii_case("BEGIN") {
        Some(Boundary::Begin(is_card))
    } else if name.eq_ignore_ascii_case("END") {
        Some(Boundary::End(is_card))
    } else {
        None
    })
}

/// Sépare `item1.TEL`.
pub(super) fn split_group(name: &str) -> (Option<&str>, &str) {
    match name.rsplit_once('.') {
        Some((group, name)) => (Some(group), name),
        None => (None, name),
    }
}

/// Encodage d'une valeur.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Encoding {
    None,
    Base64,
    QuotedPrintable,
    Unknown,
}

impl Encoding {
    fn of(params: &[Param]) -> Self {
        let param = params.iter().find(|param| param.is("ENCODING"));
        let Some(name) = param.and_then(|param| param.values().first()) else {
            return Self::None;
        };
        match name.trim().to_ascii_uppercase().as_str() {
            "B" | "BASE64" => Self::Base64,
            "QUOTED-PRINTABLE" => Self::QuotedPrintable,
            "7BIT" | "8BIT" => Self::None,
            _ => Self::Unknown,
        }
    }
}

struct Reader<'s> {
    source: &'s Source,
    limits: &'s Limits,
    diagnostics: Vec<Diagnostic>,
    /// Ligne à lire.
    next: LineId,
    total_values: usize,
}

impl<'s> Reader<'s> {
    /// Ligne suivante, sans la consommer.
    fn peek(&self) -> Option<LineId> {
        self.source.span(self.next).map(|_| self.next)
    }

    fn advance(&mut self) -> Option<LineId> {
        let line = self.peek()?;
        self.next = LineId(line.0.saturating_add(1));
        Some(line)
    }

    fn report(&mut self, kind: DiagnosticKind, line: LineId) {
        self.diagnostics.push(Diagnostic {
            kind,
            line: self.source.number(line),
        });
    }

    fn malformed(&self, reason: MalformedReason, line: LineId) -> DavFormatError {
        DavFormatError::malformed(reason, self.source.number(line))
    }

    fn content(&self, line: LineId) -> Cow<'s, str> {
        self.source.unfolded(line).unwrap_or_default()
    }

    fn count(&mut self, values: usize) -> Result<(), DavFormatError> {
        self.total_values = self.total_values.saturating_add(values);
        if self.total_values > self.limits.max_total_values {
            return Err(DavFormatError::too_large(Limit::TotalValues));
        }
        Ok(())
    }

    /// Version annoncée par la carte ouverte à `begin` : elle peut l'être après des propriétés
    /// qui en dépendent.
    fn dialect(&mut self, begin: LineId) -> Result<Dialect, DavFormatError> {
        let mut version = None;
        for line in (self.next.0..).map(LineId) {
            if self.source.span(line).is_none() {
                break;
            }
            let content = self.content(line);
            if matches!(boundary(&content, self.limits)?, Some(Boundary::End(_))) {
                break;
            }
            if let Some(head) = Head::split(&content, self.limits)? {
                if head.name().eq_ignore_ascii_case("VERSION") {
                    version = Some(head.value().trim().to_string());
                    break;
                }
            }
        }
        Ok(match version.as_deref() {
            Some("2.1") => {
                self.report(DiagnosticKind::LegacyVcard, begin);
                Dialect::Legacy
            }
            Some("3.0") => Dialect::V3,
            Some("4.0") => Dialect::V4,
            _ => {
                self.report(DiagnosticKind::UnknownVersion, begin);
                Dialect::V3
            }
        })
    }

    fn card(&mut self, begin: LineId) -> Result<Card, DavFormatError> {
        let dialect = self.dialect(begin)?;
        let mut entries: Vec<Entry> = Vec::new();
        let mut has_invalid_line = false;
        let end = loop {
            let unterminated = self.malformed(MalformedReason::UnterminatedComponent, begin);
            let line = self.advance().ok_or(unterminated)?;
            let content = if dialect == Dialect::Legacy {
                self.unfolded_legacy(line)
            } else {
                self.content(line)
            };
            match boundary(&content, self.limits)? {
                Some(Boundary::End(true)) => break line,
                Some(Boundary::End(false)) => {
                    return Err(self.malformed(MalformedReason::UnexpectedEnd, line));
                }
                Some(Boundary::Begin(_)) => return Err(unterminated),
                None => {}
            }
            let Some(entry) = self.entry(content, line, dialect)? else {
                self.report(DiagnosticKind::InvalidLine, line);
                has_invalid_line = true;
                continue;
            };
            if entries.len() >= self.limits.max_entries_per_component {
                return Err(DavFormatError::too_large(Limit::EntriesPerComponent));
            }
            entries.push(entry);
        };
        // Une ligne invalide que rien n'en sépare plus serait lue comme la suite d'un base64.
        for entry in entries.iter_mut().filter(|_| has_invalid_line) {
            entry.is_open |= Encoding::of(&entry.params) == Encoding::Base64;
        }
        self.check(&entries, begin);
        Ok(Card {
            dialect,
            entries,
            begin,
            end,
        })
    }

    /// Relève ce que la norme exige d'une carte entière.
    fn check(&mut self, entries: &[Entry], begin: LineId) {
        let mut seen: Vec<&Property> = Vec::new();
        for entry in entries {
            // Des formes d'une même propriété en plusieurs langues partagent un `ALTID`.
            if !entry.name.is_single() || entry.param("ALTID").is_some() {
                continue;
            }
            if seen.contains(&&entry.name) {
                let line = entry.line().unwrap_or(begin);
                self.report(DiagnosticKind::DuplicateSingleProperty, line);
            } else {
                seen.push(&entry.name);
            }
        }
        for (name, kind) in [
            (Property::Uid, DiagnosticKind::MissingUid),
            (Property::Fn, DiagnosticKind::MissingDisplayName),
        ] {
            let mut named = entries.iter().filter(|entry| entry.name == name);
            if !named.any(|entry| entry.text().is_some()) {
                self.report(kind, begin);
            }
        }
    }

    /// Dépli de la 2.1 (celui de la RFC 822) : seule la fin de ligne disparaît, l'espace qui la
    /// suit appartient au texte.
    fn unfolded_legacy(&self, line: LineId) -> Cow<'s, str> {
        let raw = self
            .source
            .span(line)
            .and_then(|span| self.source.as_str().get(span.start..span.end))
            .unwrap_or_default();
        if !raw.contains('\n') {
            return Cow::Borrowed(raw);
        }
        Cow::Owned(
            raw.split('\n')
                .map(|part| part.trim_end_matches('\r'))
                .collect(),
        )
    }

    /// Ligne suivante, si elle touche `line` : aucune ligne vide entre les deux.
    fn adjacent(&self, line: LineId) -> Option<LineId> {
        let next = self.peek()?;
        let touches = self.source.span(line)?.next == self.source.span(next)?.start;
        touches.then_some(next)
    }

    /// `None` si la ligne n'est pas une propriété.
    fn entry(
        &mut self,
        content: Cow<'s, str>,
        line: LineId,
        dialect: Dialect,
    ) -> Result<Option<Entry>, DavFormatError> {
        let Some(head) = Head::split(&content, self.limits)? else {
            return Ok(None);
        };
        let params = normalize(head.params(self.limits, caret(dialect))?);
        for param in &params {
            self.count(1 + param.values().len())?;
        }
        let encoding = Encoding::of(&params);
        let mut is_open = false;
        let (content, last) = match encoding {
            Encoding::QuotedPrintable => {
                let (content, last, cut) = self.quoted_lines(line)?;
                is_open = cut;
                (content, last)
            }
            Encoding::Base64 => self.base64_lines(content.clone(), line)?,
            Encoding::None | Encoding::Unknown => (content.clone(), line),
        };
        let Some(head) = Head::split(&content, self.limits)? else {
            return Ok(None);
        };
        let (group, name) = split_group(head.name());
        let name = Property::parse(name);
        if name == Property::Agent && head.value().trim().is_empty() {
            if let Some((value, last)) = self.nested_card(line)? {
                return Ok(Some(Entry {
                    group: group.map(str::to_string),
                    name,
                    params,
                    value,
                    lines: Some((line, last)),
                    is_open,
                }));
            }
        }
        let raw = head.value();
        let binary = encoding == Encoding::Base64
            || raw
                .get(..5)
                .is_some_and(|scheme| scheme.eq_ignore_ascii_case("data:"));
        let limit = if binary {
            self.limits.max_line_bytes
        } else {
            self.limits.max_text_line_bytes
        };
        if content.len() > limit {
            return Err(DavFormatError::too_large(Limit::LineBytes));
        }
        let value = self.value(&name, &params, encoding, raw, dialect, line)?;
        Ok(Some(Entry {
            group: group.map(str::to_string),
            name,
            params,
            value,
            lines: Some((line, last)),
            is_open,
        }))
    }

    /// Ligne QUOTED-PRINTABLE et sa suite : un `=` en fin de ligne la continue sur la suivante,
    /// avec ou sans repli. Rend aussi vrai si la dernière en attendait une autre.
    fn quoted_lines(
        &mut self,
        first: LineId,
    ) -> Result<(Cow<'s, str>, LineId, bool), DavFormatError> {
        let mut text = String::new();
        let mut line = first;
        let mut soft = true;
        loop {
            let raw = self.source.raw_lines(line, line).unwrap_or_default();
            for part in raw.lines() {
                // Une espace en tête après une coupure `=` met en page, sans plus (exemple de la
                // 2.1) ; après un repli simple, elle est du texte.
                let part = if soft { part.trim_start() } else { part };
                let trimmed = part.trim_end();
                soft = trimmed.ends_with('=');
                text.push_str(trimmed.strip_suffix('=').unwrap_or(part));
                if text.len() > self.limits.max_text_line_bytes {
                    return Err(DavFormatError::too_large(Limit::LineBytes));
                }
            }
            let next = self.adjacent(line).filter(|_| soft);
            let Some(next) = next else { break };
            if boundary(&self.content(next), self.limits)?.is_some() {
                break;
            }
            self.advance();
            line = next;
        }
        Ok((Cow::Owned(text), line, soft))
    }

    /// Ligne en base64 et sa suite : la 2.1 permet des lignes sans repli, jusqu'à une ligne vide.
    fn base64_lines(
        &mut self,
        content: Cow<'s, str>,
        first: LineId,
    ) -> Result<(Cow<'s, str>, LineId), DavFormatError> {
        let mut text = content;
        let mut line = first;
        while let Some(next) = self.adjacent(line) {
            let part = self.content(next);
            // Une propriété a toujours un `:`, le base64 jamais.
            let continues = part.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=' | b' ' | b'\t')
            });
            if !continues {
                break;
            }
            if text.len() + part.len() > self.limits.max_line_bytes {
                return Err(DavFormatError::too_large(Limit::LineBytes));
            }
            text.to_mut().push_str(&part);
            self.advance();
            line = next;
        }
        Ok((text, line))
    }

    /// Carte imbriquée d'un `AGENT` de la 2.1, gardée en texte. `None` si la ligne suivante n'en
    /// ouvre pas une.
    fn nested_card(&mut self, agent: LineId) -> Result<Option<(Value, LineId)>, DavFormatError> {
        let Some(first) = self.peek() else {
            return Ok(None);
        };
        let mut depth = 0usize;
        while let Some(line) = self.peek() {
            match boundary(&self.content(line), self.limits)? {
                Some(Boundary::Begin(true)) => depth += 1,
                Some(Boundary::End(true)) if depth > 0 => depth -= 1,
                _ if depth == 0 => return Ok(None),
                _ => {}
            }
            self.advance();
            if depth == 0 {
                self.count(1)?;
                let raw = self.source.raw_lines(first, line).unwrap_or_default();
                if raw.len() > self.limits.max_line_bytes {
                    return Err(DavFormatError::too_large(Limit::LineBytes));
                }
                let text = raw.trim_end().replace("\r\n", "\n");
                return Ok(Some((Value::Text(text), line)));
            }
        }
        Err(self.malformed(MalformedReason::UnterminatedComponent, agent))
    }

    fn value(
        &mut self,
        name: &Property,
        params: &[Param],
        encoding: Encoding,
        raw: &str,
        dialect: Dialect,
        line: LineId,
    ) -> Result<Value, DavFormatError> {
        let find = |name: &str| {
            let param = params.iter().find(|param| param.is(name))?;
            param.values().first().map(String::as_str)
        };
        let kind = match find("VALUE") {
            Some(kind) => ValueType::parse(kind.trim()),
            None => Some(name.default_type(dialect)),
        };
        let types = params.iter().filter(|param| param.is("TYPE"));
        let media = types
            .flat_map(Param::values)
            .find_map(|token| media::from_token(name, token))
            .or_else(|| find("MEDIATYPE").map(str::to_string));
        let decoded;
        let raw = match encoding {
            Encoding::Base64 => {
                self.count(1)?;
                return Ok(Binary::new(media.as_deref(), raw).map_or_else(
                    || self.unreadable(raw, DiagnosticKind::InvalidValue, line),
                    Value::Binary,
                ));
            }
            Encoding::Unknown => {
                self.count(1)?;
                return Ok(self.unreadable(raw, DiagnosticKind::InvalidValue, line));
            }
            Encoding::QuotedPrintable => {
                let (bytes, valid) = encoding::quoted_printable(raw);
                let (text, guessed) = encoding::text_of(bytes, find("CHARSET"));
                if !valid {
                    self.report(DiagnosticKind::InvalidValue, line);
                }
                if guessed {
                    self.report(DiagnosticKind::GuessedCharset, line);
                }
                decoded = text.replace("\r\n", "\n");
                decoded.as_str()
            }
            Encoding::None => raw,
        };
        let Some(kind) = kind else {
            // `VALUE` inconnu : valeur gardée telle quelle.
            self.count(1)?;
            return Ok(Value::Raw(raw.to_string()));
        };
        if matches!(
            kind,
            ValueType::Text | ValueType::PhoneNumber | ValueType::LanguageTag | ValueType::VCard
        ) {
            let mut values = 0usize;
            return Value::read_text(raw, name.shape(dialect), dialect, |count| {
                values += count;
                if values > self.limits.max_values_per_entry {
                    return Err(DavFormatError::too_large(Limit::ValuesPerEntry));
                }
                self.count(count)
            });
        }
        self.count(1)?;
        Ok(match kind {
            ValueType::Uri | ValueType::Binary => {
                // Une photo en `data:` se lit dans toute version, une adresse sans `VALUE` aussi.
                let uri = unescape_uri(raw);
                if let Some(binary) = Binary::from_data_uri(&uri).filter(|_| name.is_media()) {
                    Value::Binary(binary)
                } else if kind == ValueType::Uri || is_uri(&uri) {
                    Value::Uri(uri.into_owned())
                } else {
                    Binary::new(media.as_deref(), raw).map_or_else(
                        || self.unreadable(raw, DiagnosticKind::InvalidValue, line),
                        Value::Binary,
                    )
                }
            }
            ValueType::Date
            | ValueType::DateAndOrTime
            | ValueType::DateTime
            | ValueType::Timestamp
                if PartialDate::parse(raw).is_none() =>
            {
                self.unreadable(raw, DiagnosticKind::InvalidDateValue, line)
            }
            // `TZ:Europe/Paris` dans une 3.0 : un texte, sans `VALUE=text`.
            ValueType::UtcOffset if basic_offset(raw).is_none() => {
                self.report(DiagnosticKind::InvalidValue, line);
                Value::Text(crate::text::unescape_text(raw))
            }
            _ => Value::Raw(raw.to_string()),
        })
    }

    fn unreadable(&mut self, raw: &str, kind: DiagnosticKind, line: LineId) -> Value {
        self.report(kind, line);
        Value::Raw(raw.to_string())
    }
}

/// Donne un nom aux paramètres que la 2.1 écrit sans le leur (`TEL;HOME;VOICE:`), et sépare les
/// valeurs d'un `TYPE="voice,home"`.
fn normalize(params: Vec<Param>) -> Vec<Param> {
    let mut named: Vec<Param> = Vec::with_capacity(params.len());
    let mut types: Vec<String> = Vec::new();
    // Place du `TYPE` qui réunit les valeurs sans nom : celle de la première.
    let mut place = None;
    for param in params {
        if param.is("TYPE") {
            let values = param.values().iter().flat_map(|value| value.split(','));
            let values = values.map(|value| value.trim().to_string()).collect();
            named.push(Param::with_values(param.name(), values));
        } else if param.is("VALUE") && param.values().iter().any(|value| is_name(value, "URL")) {
            named.push(Param::new("VALUE", "uri"));
        } else if !param.values().is_empty() {
            named.push(param);
        } else {
            match param.name().to_ascii_uppercase().as_str() {
                "" | "INLINE" => {}
                "QUOTED-PRINTABLE" | "BASE64" | "7BIT" | "8BIT" => {
                    named.push(Param::new("ENCODING", param.name()));
                }
                "URL" => named.push(Param::new("VALUE", "uri")),
                "CONTENT-ID" | "CID" => named.push(Param::new("VALUE", param.name())),
                _ => {
                    place.get_or_insert(named.len());
                    types.push(param.name().to_string());
                }
            }
        }
    }
    if let Some(place) = place {
        named.insert(place, Param::with_values("TYPE", types));
    }
    named.retain(|param| {
        !(param.is("VALUE") && param.values().iter().any(|v| is_name(v, "INLINE")))
    });
    named
}

fn is_name(value: &str, name: &str) -> bool {
    value.trim().eq_ignore_ascii_case(name)
}
