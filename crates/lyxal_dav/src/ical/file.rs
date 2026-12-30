// SPDX-License-Identifier: AGPL-3.0-only

//! Fichier d'agenda à importer (écrit pour Lyxal) : d'abord découpé sans être interprété, puis lu
//! un objet à la fois. Un élément mal formé ou trop gros est refusé seul, et la mémoire ne dépend
//! que du nombre d'éléments, jamais de leur contenu.

use super::{names::ComponentKind, parse::parse_calendar_import, split::split_by_uid};
use crate::{
    text::{boundary, unfolded, Boundary, Head, RawLines},
    DavFormatError, Limit, Limits,
};
use std::{
    collections::{BTreeSet, HashMap},
    fmt,
    ops::Range,
};

/// Fichier découpé : un objet par `UID`, série et exceptions ensemble, dans l'ordre du fichier.
pub struct CalendarFile {
    input: Vec<u8>,
    roots: Vec<Root>,
    objects: Vec<Vec<Part>>,
    methods: BTreeSet<String>,
}

/// Un `VCALENDAR` : ses propriétés, en suites de lignes voisines, et ses fuseaux.
#[derive(Default)]
struct Root {
    header: Vec<Range<usize>>,
    zones: HashMap<Vec<u8>, Range<usize>>,
}

/// Composant d'un objet, et le `VCALENDAR` d'où il vient.
struct Part {
    root: usize,
    range: Range<usize>,
}

/// N'écrit rien du fichier.
impl fmt::Debug for CalendarFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CalendarFile")
            .field("bytes", &self.input.len())
            .field("objects", &self.objects.len())
            .finish_non_exhaustive()
    }
}

/// Composant ouvert.
struct Open {
    kind: ComponentKind,
    start: usize,
    depth: usize,
    /// `UID`, ou `TZID` d'un fuseau.
    name: Option<String>,
}

/// Ce que le découpage a déjà vu.
struct Scan {
    file: CalendarFile,
    by_uid: HashMap<String, usize>,
    components: usize,
    max_components: usize,
    max_objects: usize,
}

impl CalendarFile {
    /// Découpe `input`. Refusé au-delà de `limits.max_input_bytes`, de `limits.max_components`
    /// (fuseaux compris) ou de `max_objects`, et sans aucun `VCALENDAR`.
    pub fn scan(
        input: Vec<u8>,
        limits: &Limits,
        max_objects: usize,
    ) -> Result<Self, DavFormatError> {
        if input.len() > limits.max_input_bytes {
            return Err(DavFormatError::too_large(Limit::InputBytes));
        }
        let mut scan = Scan {
            file: Self {
                input: Vec::new(),
                roots: Vec::new(),
                objects: Vec::new(),
                methods: BTreeSet::new(),
            },
            by_uid: HashMap::new(),
            components: 0,
            max_components: limits.max_components,
            max_objects,
        };
        let mut inside = false;
        let mut open: Option<Open> = None;
        for range in RawLines::new(&input) {
            let line = input.get(range.clone()).unwrap_or_default();
            match boundary(line) {
                Some(Boundary::Begin(kind)) => {
                    let kind = ComponentKind::parse(&String::from_utf8_lossy(kind));
                    if kind == ComponentKind::VCalendar {
                        scan.close(open.take(), range.start)?;
                        scan.count()?;
                        scan.file.roots.push(Root::default());
                        inside = true;
                    } else if !inside {
                        return Err(DavFormatError::NotCalendar);
                    } else if let Some(open) = open.as_mut().filter(|_| !starts_an_object(&kind)) {
                        open.depth += 1;
                    } else {
                        // L'élément précédent n'a pas de fin : il sera refusé, pas celui-ci
                        scan.close(open.take(), range.start)?;
                        open = Some(Open {
                            kind,
                            start: range.start,
                            depth: 1,
                            name: None,
                        });
                    }
                }
                Some(Boundary::End(kind)) => {
                    let kind = ComponentKind::parse(&String::from_utf8_lossy(kind));
                    if kind == ComponentKind::VCalendar {
                        scan.close(open.take(), range.start)?;
                        inside = false;
                    } else if let Some(one) = &mut open {
                        one.depth -= 1;
                        if one.depth == 0 || one.kind == kind {
                            scan.close(open.take(), range.end)?;
                        }
                    }
                }
                None => match &mut open {
                    Some(open) if open.depth == 1 && open.name.is_none() => {
                        let zone = open.kind == ComponentKind::VTimeZone;
                        open.name = property(line, if zone { "TZID" } else { "UID" });
                    }
                    Some(_) => {}
                    None if inside => scan.header(line, range),
                    None => {}
                },
            }
        }
        scan.close(open, input.len())?;
        if scan.file.roots.is_empty() {
            return Err(DavFormatError::NotCalendar);
        }
        scan.file.input = input;
        Ok(scan.file)
    }

    /// Nombre d'objets.
    pub fn len(&self) -> usize {
        self.objects.len()
    }

    /// Aucun objet.
    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }

    /// Valeurs de `METHOD`, en majuscules.
    pub fn methods(&self) -> impl Iterator<Item = &str> {
        self.methods.iter().map(String::as_str)
    }

    /// Composants de l'objet, tels que reçus et sans fuseaux ; aucun s'il n'existe pas.
    pub fn members(&self, index: usize) -> impl Iterator<Item = &[u8]> {
        let parts = self.objects.get(index).into_iter().flatten();
        parts.map(|part| self.bytes(&part.range))
    }

    /// Texte de l'objet, avec les seuls fuseaux qu'il nomme et sans `METHOD`
    /// ([`super::UidGroup::render`]) ; octets invalides remplacés. Refusé au-delà de `limits`.
    pub fn object(&self, index: usize, limits: &Limits) -> Result<String, DavFormatError> {
        let parts = self.objects.get(index).ok_or(DavFormatError::NotCalendar)?;
        let crlf = self.members(index).any(|part| part.ends_with(b"\r\n"));
        let mut text = Text {
            out: Vec::new(),
            newline: if crlf { b"\r\n" } else { b"\n" },
            max: limits.max_input_bytes,
        };
        for run in parts.chunk_by(|a, b| a.root == b.root) {
            let Some(root) = run.first().and_then(|part| self.roots.get(part.root)) else {
                continue;
            };
            text.add(b"BEGIN:VCALENDAR")?;
            let mut zones = BTreeSet::new();
            for part in run.iter().filter(|_| !root.zones.is_empty()) {
                let named = zone_names(&unfolded(self.bytes(&part.range)));
                zones.extend(named.iter().filter_map(|name| {
                    let zone = root.zones.get(name)?;
                    Some((zone.start, zone.end))
                }));
            }
            let zones = zones.into_iter().map(|(start, end)| start..end);
            for range in root.header.iter().cloned().chain(zones) {
                text.add(self.bytes(&range))?;
            }
            for part in run {
                text.add(self.bytes(&part.range))?;
            }
            text.add(b"END:VCALENDAR")?;
        }
        let calendar = parse_calendar_import(&text.out, limits)?.value;
        match split_by_uid(&calendar).as_slice() {
            [one] => one.render(limits),
            _ => Err(DavFormatError::NotCalendar),
        }
    }

    fn bytes(&self, range: &Range<usize>) -> &[u8] {
        self.input.get(range.clone()).unwrap_or_default()
    }
}

impl Scan {
    fn count(&mut self) -> Result<(), DavFormatError> {
        self.components += 1;
        if self.components > self.max_components {
            return Err(DavFormatError::too_large(Limit::Components));
        }
        Ok(())
    }

    /// Range le composant ouvert, qui finit à `end`.
    fn close(&mut self, open: Option<Open>, end: usize) -> Result<(), DavFormatError> {
        let Some(open) = open else {
            return Ok(());
        };
        self.count()?;
        let root = self.file.roots.len().saturating_sub(1);
        let range = open.start..end;
        let name = open.name.filter(|name| !name.trim().is_empty());
        if open.kind == ComponentKind::VTimeZone {
            // Deux fuseaux de même nom : le premier compte, comme à la lecture d'un objet
            if let (Some(root), Some(name)) = (self.file.roots.get_mut(root), name) {
                root.zones.entry(zone_key(name.as_bytes())).or_insert(range);
            }
            return Ok(());
        }
        let next = self.file.objects.len();
        let index = name.map_or(next, |uid| *self.by_uid.entry(uid).or_insert(next));
        if index == next {
            if next >= self.max_objects {
                return Err(DavFormatError::too_large(Limit::Components));
            }
            self.file.objects.push(Vec::new());
        }
        if let Some(parts) = self.file.objects.get_mut(index) {
            parts.push(Part { root, range });
        }
        Ok(())
    }

    /// Range une propriété du `VCALENDAR` ouvert.
    fn header(&mut self, line: &[u8], range: Range<usize>) {
        if let Some(method) = property(line, "METHOD") {
            // Une suite de méthodes différentes n'apprend rien de plus
            if self.file.methods.len() < 16 {
                let method = method.trim().chars().take(32).collect::<String>();
                self.file.methods.insert(method.to_ascii_uppercase());
            }
        }
        let Some(root) = self.file.roots.last_mut() else {
            return;
        };
        match root.header.last_mut() {
            Some(last) if last.end == range.start => last.end = range.end,
            _ => root.header.push(range),
        }
    }
}

/// Ces composants ne sont jamais dans un autre.
fn starts_an_object(kind: &ComponentKind) -> bool {
    matches!(
        kind,
        ComponentKind::VEvent
            | ComponentKind::VTodo
            | ComponentKind::VJournal
            | ComponentKind::VFreeBusy
            | ComponentKind::VTimeZone
    )
}

/// Valeur de la ligne si c'est la propriété `name`.
fn property(line: &[u8], name: &str) -> Option<String> {
    let (head, _) = line.split_at_checked(name.len())?;
    if !head.eq_ignore_ascii_case(name.as_bytes()) {
        return None;
    }
    let line = unfolded(line);
    let line = String::from_utf8_lossy(&line);
    let head = Head::split(line.trim_end(), &Limits::default()).ok()??;
    let named = head.name().eq_ignore_ascii_case(name);
    named.then(|| head.value().to_string())
}

/// Noms de fuseaux que citent les paramètres `TZID`.
fn zone_names(text: &[u8]) -> BTreeSet<Vec<u8>> {
    let mut names = BTreeSet::new();
    for at in memchr::memchr_iter(b'=', text) {
        let (before, rest) = text.split_at(at);
        let param = before.len().checked_sub(5).and_then(|at| before.get(at..));
        if !param.is_some_and(|param| param.eq_ignore_ascii_case(b";TZID")) {
            continue;
        }
        let rest = rest.get(1..).unwrap_or_default();
        let (rest, ends): (_, &[u8]) = match rest.strip_prefix(b"\"") {
            Some(quoted) => (quoted, b"\""),
            None => (rest, b";:,"),
        };
        let end = rest.iter().position(|b| ends.contains(b) || *b == b'\n');
        names.insert(zone_key(rest.get(..end.unwrap_or(0)).unwrap_or_default()));
    }
    names
}

/// Nom de fuseau, sans les échappements d'un texte ni les espaces de fin.
fn zone_key(name: &[u8]) -> Vec<u8> {
    let name = name.trim_ascii_end().iter();
    name.copied().filter(|&byte| byte != b'\\').collect()
}

/// Texte borné, aux fins de ligne du fichier.
struct Text {
    out: Vec<u8>,
    newline: &'static [u8],
    max: usize,
}

impl Text {
    fn add(&mut self, lines: &[u8]) -> Result<(), DavFormatError> {
        if self.out.len() + lines.len() + 2 > self.max {
            return Err(DavFormatError::too_large(Limit::InputBytes));
        }
        self.out.extend_from_slice(lines);
        if !lines.ends_with(b"\n") {
            self.out.extend_from_slice(self.newline);
        }
        Ok(())
    }
}
