// SPDX-License-Identifier: AGPL-3.0-only
//
// Modèle : Stalwart 1.1.1 (commit 3adead9), crates/calcard/src/icalendar/parser.rs. Lecture
// réécrite pour Lyxal ligne par ligne : positions, bornes et diagnostics.

//! Lecture bornée d'un texte iCalendar.

use super::{
    model::{Calendar, Component, ComponentId, Entry},
    names::{ComponentKind, Property, ValueType},
    value::Value,
};
use crate::{
    text::{decode, split_values, Caret, Edit, Head, InvalidUtf8, LineId, Param, Source},
    DavFormatError, Diagnostic, DiagnosticKind, Limit, Limits, MalformedReason, Parsed,
};
use std::mem::{discriminant, Discriminant};

/// Lit un objet d'agenda. Un repli placé dans un caractère est déplacé après lui et signalé ; tout
/// autre octet qui n'est pas de l'UTF-8 est refusé.
pub fn parse_calendar(input: &[u8], limits: &Limits) -> Result<Parsed<Calendar>, DavFormatError> {
    parse_with(input, limits, InvalidUtf8::Reject)
}

/// Lit un import. Comme [`parse_calendar`], mais les octets qui ne sont pas de l'UTF-8 sont remplacés par
/// U+FFFD et signalés : le texte source est alors le texte remplacé.
pub fn parse_calendar_import(
    input: &[u8],
    limits: &Limits,
) -> Result<Parsed<Calendar>, DavFormatError> {
    parse_with(input, limits, InvalidUtf8::Replace)
}

impl Calendar {
    /// Applique des éditions au texte reçu et relit le résultat. Les lignes que rien ne désigne
    /// gardent leurs octets ; l'agenda d'origine ne change pas.
    pub fn apply(
        &self,
        edits: Vec<Edit>,
        limits: &Limits,
    ) -> Result<Parsed<Calendar>, DavFormatError> {
        let text = self.source.edited(edits, limits, Caret::Encoded)?;
        parse_calendar(text.as_bytes(), limits)
    }
}

fn parse_with(
    input: &[u8],
    limits: &Limits,
    invalid: InvalidUtf8,
) -> Result<Parsed<Calendar>, DavFormatError> {
    let mut diagnostics = Vec::new();
    let text = decode(input, limits, invalid, &mut diagnostics)?;
    let source = Source::scan(&text, limits, &mut diagnostics)?;
    let mut reader = Reader {
        source: &source,
        limits,
        diagnostics,
        components: Vec::new(),
        roots: Vec::new(),
        open: Vec::new(),
        total_values: 0,
    };
    for line in source.line_ids() {
        reader.line(line)?;
    }
    let (components, roots, mut diagnostics) = reader.finish()?;
    // Relevés du découpage et de la lecture mêlés : remis dans l'ordre du texte.
    diagnostics.sort_by_key(|diagnostic| diagnostic.line);
    Ok(Parsed {
        value: Calendar {
            components,
            roots,
            source,
        },
        diagnostics,
    })
}

/// Composant ouvert et propriétés uniques déjà vues.
struct Open {
    id: ComponentId,
    seen: Vec<Discriminant<Property>>,
}

struct Reader<'s> {
    source: &'s Source,
    limits: &'s Limits,
    diagnostics: Vec<Diagnostic>,
    components: Vec<Component>,
    roots: Vec<ComponentId>,
    open: Vec<Open>,
    total_values: usize,
}

type Finished = (Vec<Component>, Vec<ComponentId>, Vec<Diagnostic>);

impl Reader<'_> {
    fn report(&mut self, kind: DiagnosticKind, line: LineId) {
        self.diagnostics.push(Diagnostic {
            kind,
            line: self.source.number(line),
        });
    }

    fn malformed(&self, reason: MalformedReason, line: LineId) -> DavFormatError {
        DavFormatError::malformed(reason, self.source.number(line))
    }

    fn begin_of(&self, id: ComponentId) -> LineId {
        let component = usize::try_from(id.0).ok();
        let component = component.and_then(|index| self.components.get(index));
        component.map_or(LineId(0), |component| component.begin)
    }

    fn component(&mut self, id: ComponentId) -> Option<&mut Component> {
        self.components.get_mut(usize::try_from(id.0).ok()?)
    }

    fn line(&mut self, line: LineId) -> Result<(), DavFormatError> {
        let content = self.source.unfolded(line).unwrap_or_default();
        let Some(head) = Head::split(&content, self.limits)? else {
            self.report(DiagnosticKind::InvalidLine, line);
            return Ok(());
        };
        if head.name().eq_ignore_ascii_case("BEGIN") {
            return self.begin(ComponentKind::parse(head.value().trim()), line);
        }
        if head.name().eq_ignore_ascii_case("END") {
            return self.end(&ComponentKind::parse(head.value().trim()), line);
        }
        if self.open.is_empty() {
            self.report(DiagnosticKind::InvalidLine, line);
            return Ok(());
        }
        let entry = self.entry(&head, content.len(), line)?;
        self.push(entry, line)
    }

    fn begin(&mut self, kind: ComponentKind, line: LineId) -> Result<(), DavFormatError> {
        if self.components.len() >= self.limits.max_components {
            return Err(DavFormatError::too_large(Limit::Components));
        }
        if self.open.len() >= self.limits.max_component_depth {
            return Err(DavFormatError::too_large(Limit::ComponentDepth));
        }
        // Celui qui le contiendrait n'a pas de fin (RFC 5545 §3.4 et §3.6)
        let misplaced = match kind {
            ComponentKind::VCalendar => true,
            _ => self.open.len() > 1 && kind.starts_an_object(),
        };
        if let Some(open) = self.open.last().filter(|_| misplaced) {
            let begin = self.begin_of(open.id);
            return Err(self.malformed(MalformedReason::UnterminatedComponent, begin));
        }
        let id = u32::try_from(self.components.len())
            .map(ComponentId)
            .map_err(|_| DavFormatError::too_large(Limit::Components))?;
        match self.open.last().map(|open| open.id) {
            Some(parent) => {
                if let Some(parent) = self.component(parent) {
                    parent.children.push(id);
                }
            }
            None if kind == ComponentKind::VCalendar => self.roots.push(id),
            None => return Err(DavFormatError::NotCalendar),
        }
        self.components.push(Component {
            kind,
            entries: Vec::new(),
            children: Vec::new(),
            begin: line,
            end: line,
        });
        self.open.push(Open {
            id,
            seen: Vec::new(),
        });
        Ok(())
    }

    fn end(&mut self, kind: &ComponentKind, line: LineId) -> Result<(), DavFormatError> {
        let unexpected = self.malformed(MalformedReason::UnexpectedEnd, line);
        let id = self.open.pop().ok_or(unexpected)?.id;
        let component = self.component(id).ok_or(unexpected)?;
        if !component.kind.as_str().eq_ignore_ascii_case(kind.as_str()) {
            return Err(unexpected);
        }
        component.end = line;
        let without_uid = matches!(
            component.kind,
            ComponentKind::VEvent
                | ComponentKind::VTodo
                | ComponentKind::VJournal
                | ComponentKind::VFreeBusy
        ) && component
            .text(&Property::Uid)
            .is_none_or(|uid| uid.trim().is_empty());
        let begin = component.begin;
        if without_uid {
            self.report(DiagnosticKind::MissingUid, begin);
        }
        Ok(())
    }

    fn push(&mut self, entry: Entry, line: LineId) -> Result<(), DavFormatError> {
        let limit = self.limits.max_entries_per_component;
        let Some(open) = self.open.last_mut() else {
            return Ok(());
        };
        let duplicate = entry.name.is_single() && {
            let name = discriminant(&entry.name);
            let seen = open.seen.contains(&name);
            if !seen {
                open.seen.push(name);
            }
            seen
        };
        let method = entry.name == Property::Method;
        let id = open.id;
        if let Some(component) = self.component(id) {
            if component.entries.len() >= limit {
                return Err(DavFormatError::too_large(Limit::EntriesPerComponent));
            }
            component.entries.push(entry);
        }
        if duplicate {
            self.report(DiagnosticKind::DuplicateSingleProperty, line);
        } else if method {
            self.report(DiagnosticKind::MethodPresent, line);
        }
        Ok(())
    }

    fn entry(
        &mut self,
        head: &Head<'_>,
        length: usize,
        line: LineId,
    ) -> Result<Entry, DavFormatError> {
        let name = Property::parse(head.name());
        let params = head.params(self.limits, Caret::Encoded)?;
        for param in &params {
            self.count(1 + param.values().len())?;
        }
        let raw = head.value();
        let content = Content::of(&name, &params);
        let binary = matches!(content, Content::Typed(ValueType::Binary))
            || raw
                .get(..5)
                .is_some_and(|scheme| scheme.eq_ignore_ascii_case("data:"));
        if !binary && length > self.limits.max_text_line_bytes {
            return Err(DavFormatError::too_large(Limit::LineBytes));
        }
        let values = match content {
            Content::Typed(kind) => self.values(kind, name.separator(), raw, line)?,
            Content::Unknown => {
                self.count(1)?;
                vec![Value::Raw(raw.into())]
            }
            Content::UnknownEncoding => {
                self.count(1)?;
                self.report(DiagnosticKind::InvalidValue, line);
                vec![Value::Raw(raw.into())]
            }
        };
        Ok(Entry {
            name,
            params,
            values,
            line: Some(line),
        })
    }

    fn values(
        &mut self,
        kind: ValueType,
        separator: Option<char>,
        raw: &str,
        line: LineId,
    ) -> Result<Vec<Value>, DavFormatError> {
        // Presque toujours une seule valeur : pas de réserve pour quatre.
        let mut values = Vec::with_capacity(1);
        // Une anomalie par sorte et par ligne : une liste de 5 000 dates fausses n'en rend qu'une.
        let mut anomaly = None;
        let mut read = |reader: &mut Self, raw: &str| {
            if values.len() >= reader.limits.max_values_per_entry {
                return Err(DavFormatError::too_large(Limit::ValuesPerEntry));
            }
            reader.count(1)?;
            let (value, diagnostic) = Value::read(kind, raw);
            anomaly = anomaly.or(diagnostic);
            values.push(value);
            Ok(())
        };
        match separator.filter(|_| kind != ValueType::Binary) {
            Some(separator) => {
                for raw in split_values(raw, separator) {
                    read(self, raw)?;
                }
            }
            None => read(self, raw)?,
        }
        if let Some(kind) = anomaly {
            self.report(kind, line);
        }
        Ok(values)
    }

    fn count(&mut self, values: usize) -> Result<(), DavFormatError> {
        self.total_values = self.total_values.saturating_add(values);
        if self.total_values > self.limits.max_total_values {
            return Err(DavFormatError::too_large(Limit::TotalValues));
        }
        Ok(())
    }

    fn finish(self) -> Result<Finished, DavFormatError> {
        if let Some(open) = self.open.last() {
            let line = self.begin_of(open.id);
            return Err(self.malformed(MalformedReason::UnterminatedComponent, line));
        }
        let Some(&root) = self.roots.first() else {
            return Err(DavFormatError::NotCalendar);
        };
        if self.components.len() == self.roots.len() {
            return Err(self.malformed(MalformedReason::NoComponent, self.begin_of(root)));
        }
        Ok((self.components, self.roots, self.diagnostics))
    }
}

/// Façon de lire la valeur d'une propriété.
enum Content {
    Typed(ValueType),
    /// `VALUE` inconnu : valeur gardée telle quelle.
    Unknown,
    /// `ENCODING` autre que `BASE64` et `8BIT`.
    UnknownEncoding,
}

impl Content {
    fn of(name: &Property, params: &[Param]) -> Self {
        let find = |name: &str| {
            let param = params.iter().find(|param| param.is(name))?;
            param.values().first()
        };
        if let Some(encoding) = find("ENCODING") {
            if encoding.eq_ignore_ascii_case("BASE64") || encoding.eq_ignore_ascii_case("B") {
                return Self::Typed(ValueType::Binary);
            }
            if !encoding.eq_ignore_ascii_case("8BIT") {
                return Self::UnknownEncoding;
            }
        }
        match find("VALUE") {
            Some(kind) => ValueType::parse(kind).map_or(Self::Unknown, Self::Typed),
            None => Self::Typed(name.default_type()),
        }
    }
}
