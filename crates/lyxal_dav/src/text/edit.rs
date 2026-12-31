// SPDX-License-Identifier: AGPL-3.0-only

//! Édition ciblée du texte source : les lignes que l'on ne désigne pas gardent leurs octets
//! (écrit pour Lyxal).

use super::{write::render_param, Caret, ContentLine, Head, LineId, Param, Source};
use crate::{DavFormatError, Limits, MalformedReason};
use std::collections::BTreeMap;

/// Modification d'une ligne logique d'un [`Source`].
#[derive(Debug, Clone)]
pub struct Edit {
    line: LineId,
    action: Action,
}

#[derive(Debug, Clone)]
enum Action {
    Replace(ContentLine),
    RemoveThrough(LineId),
    InsertAfter(ContentLine),
    InsertBefore(ContentLine),
    SetParam(Param),
    RemoveParam(String),
}

impl Edit {
    /// Remplace une ligne.
    pub fn replace(line: LineId, content: ContentLine) -> Self {
        Self::new(line, Action::Replace(content))
    }

    /// Retire une ligne.
    pub fn remove(line: LineId) -> Self {
        Self::remove_lines(line, line)
    }

    /// Retire les lignes de `first` à `last` comprises.
    pub(crate) fn remove_lines(first: LineId, last: LineId) -> Self {
        Self::new(first, Action::RemoveThrough(last))
    }

    /// Ajoute une ligne après une autre. Plusieurs ajouts au même endroit gardent leur ordre.
    pub fn insert_after(line: LineId, content: ContentLine) -> Self {
        Self::new(line, Action::InsertAfter(content))
    }

    /// Ajoute une ligne avant une autre. Plusieurs ajouts au même endroit gardent leur ordre.
    pub(crate) fn insert_before(line: LineId, content: ContentLine) -> Self {
        Self::new(line, Action::InsertBefore(content))
    }

    /// Donne sa valeur à un paramètre : remplacé à sa place s'il existe, ajouté sinon. Le nom, les
    /// autres paramètres et la valeur de la ligne ne changent pas. Se cumule sur une même ligne.
    pub fn set_param(line: LineId, param: Param) -> Self {
        Self::new(line, Action::SetParam(param))
    }

    /// Retire un paramètre, sans casse ; sans effet s'il est absent.
    pub fn remove_param(line: LineId, name: impl Into<String>) -> Self {
        Self::new(line, Action::RemoveParam(name.into()))
    }

    fn new(line: LineId, action: Action) -> Self {
        Self { line, action }
    }
}

/// Changements regroupés d'une ligne.
#[derive(Default)]
struct Change {
    body: Option<Body>,
    params: Vec<ParamEdit>,
    inserts: Vec<ContentLine>,
    before: Vec<ContentLine>,
}

enum Body {
    Replace(ContentLine),
    RemoveThrough(LineId),
}

struct ParamEdit {
    name: String,
    rendered: Option<String>,
}

fn group(edits: Vec<Edit>, caret: Caret) -> Result<BTreeMap<LineId, Change>, DavFormatError> {
    let mut changes: BTreeMap<LineId, Change> = BTreeMap::new();
    for edit in edits {
        let change = changes.entry(edit.line).or_default();
        let body = match edit.action {
            Action::InsertAfter(content) => {
                change.inserts.push(content);
                continue;
            }
            Action::InsertBefore(content) => {
                change.before.push(content);
                continue;
            }
            Action::SetParam(param) => {
                change.params.push(ParamEdit {
                    rendered: Some(render_param(&param, caret)?),
                    name: param.name().to_string(),
                });
                continue;
            }
            Action::RemoveParam(name) => {
                change.params.push(ParamEdit {
                    name,
                    rendered: None,
                });
                continue;
            }
            Action::Replace(content) => Body::Replace(content),
            Action::RemoveThrough(last) => Body::RemoveThrough(last),
        };
        if change.body.replace(body).is_some() {
            return Err(DavFormatError::EditOverlap);
        }
    }
    for (line, change) in &changes {
        let removed_through = match &change.body {
            Some(Body::RemoveThrough(last)) => Some(*last),
            Some(Body::Replace(_)) => None,
            None => continue,
        };
        // Un ajout reste possible près d'une ligne remplacée, pas d'une ligne retirée.
        let inserts = !change.inserts.is_empty() || !change.before.is_empty();
        if !change.params.is_empty() || (removed_through.is_some() && inserts) {
            return Err(DavFormatError::EditOverlap);
        }
        if let Some(last) = removed_through {
            if last < *line {
                return Err(DavFormatError::EditOutOfRange);
            }
            let after = (
                std::ops::Bound::Excluded(*line),
                std::ops::Bound::Included(last),
            );
            if last > *line && changes.range(after).next().is_some() {
                return Err(DavFormatError::EditOverlap);
            }
        }
    }
    Ok(changes)
}

impl Source {
    /// Texte après les éditions. À relire par l'appelant : le format n'est pas contrôlé ici.
    pub(crate) fn edited(
        &self,
        edits: Vec<Edit>,
        limits: &Limits,
        caret: Caret,
    ) -> Result<String, DavFormatError> {
        let changes = group(edits, caret)?;
        let text = self.as_str();
        let newline = self.newline();
        let mut out = String::with_capacity(text.len() + 128 * changes.len());
        let mut copied = 0usize;
        for (line, change) in changes {
            let span = self.span(line).ok_or(DavFormatError::EditOutOfRange)?;
            out.push_str(text.get(copied..span.start).unwrap_or_default());
            copied = span.next;
            for content in &change.before {
                content.fold_into(&mut out, newline);
                out.push_str(newline.as_str());
            }
            match change.body {
                Some(Body::RemoveThrough(last)) => {
                    copied = self.span(last).ok_or(DavFormatError::EditOutOfRange)?.next;
                    continue;
                }
                Some(Body::Replace(content)) => {
                    content.fold_into(&mut out, newline);
                    out.push_str(text.get(span.end..span.next).unwrap_or_default());
                }
                None if change.params.is_empty() => {
                    out.push_str(text.get(span.start..span.next).unwrap_or_default());
                }
                None => {
                    self.with_params(line, &change.params, limits)?
                        .fold_into(&mut out, newline);
                    out.push_str(text.get(span.end..span.next).unwrap_or_default());
                }
            }
            // Dernière ligne sans fin de ligne : il en faut une avant l'ajout.
            if !change.inserts.is_empty() && span.end == span.next {
                out.push_str(newline.as_str());
            }
            for content in &change.inserts {
                content.fold_into(&mut out, newline);
                out.push_str(newline.as_str());
            }
        }
        out.push_str(text.get(copied..).unwrap_or_default());
        Ok(out)
    }

    fn with_params(
        &self,
        line: LineId,
        edits: &[ParamEdit],
        limits: &Limits,
    ) -> Result<ContentLine, DavFormatError> {
        let mut content = self
            .unfolded(line)
            .ok_or(DavFormatError::EditOutOfRange)?
            .into_owned();
        for edit in edits {
            let head = Head::split(&content, limits)?.ok_or(DavFormatError::malformed(
                MalformedReason::InvalidLine,
                self.number(line),
            ))?;
            content = head.with_param(&edit.name, edit.rendered.as_deref());
        }
        ContentLine::received(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "A;X=1:un\r\n deux\r\nB:2\r\n\r\nC:3\r\nD:4";

    fn source(text: &str) -> Source {
        Source::scan(text, &Limits::default(), &mut Vec::new()).unwrap()
    }

    fn line(name: &str, value: &str) -> ContentLine {
        ContentLine::compose(name, &[], value, Caret::Encoded).unwrap()
    }

    fn edit(text: &str, edits: Vec<Edit>) -> Result<String, DavFormatError> {
        source(text).edited(edits, &Limits::default(), Caret::Encoded)
    }

    #[test]
    fn untouched_lines_keep_their_bytes() {
        assert_eq!(edit(TEXT, vec![]).unwrap(), TEXT);
        assert_eq!(
            edit(
                TEXT,
                vec![
                    Edit::insert_after(LineId(3), line("E", "5")),
                    Edit::replace(LineId(1), line("B", "deux")),
                    Edit::insert_after(LineId(1), line("B1", "x")),
                    Edit::insert_after(LineId(1), line("B2", "y")),
                    Edit::remove(LineId(2)),
                ]
            )
            .unwrap(),
            "A;X=1:un\r\n deux\r\nB:deux\r\nB1:x\r\nB2:y\r\n\r\nD:4\r\nE:5\r\n"
        );
    }

    #[test]
    fn parameter_edits_add_up_on_a_line() {
        assert_eq!(
            edit(
                "A;X=1;Y=2:v\nB:2\n",
                vec![
                    Edit::set_param(LineId(0), Param::new("X", "9")),
                    Edit::set_param(LineId(0), Param::new("Z", "a;b")),
                    Edit::remove_param(LineId(0), "y"),
                ]
            )
            .unwrap(),
            "A;X=9;Z=\"a;b\":v\nB:2\n"
        );
    }

    #[test]
    fn overlapping_and_foreign_edits_are_refused() {
        let overlap = [
            vec![
                Edit::remove(LineId(1)),
                Edit::replace(LineId(1), line("B", "x")),
            ],
            vec![
                Edit::remove_lines(LineId(0), LineId(2)),
                Edit::replace(LineId(1), line("B", "x")),
            ],
            vec![
                Edit::remove(LineId(1)),
                Edit::insert_after(LineId(1), line("B", "x")),
            ],
            vec![
                Edit::replace(LineId(1), line("B", "x")),
                Edit::set_param(LineId(1), Param::new("X", "1")),
            ],
        ];
        for edits in overlap {
            assert_eq!(edit(TEXT, edits), Err(DavFormatError::EditOverlap));
        }
        for edits in [
            vec![Edit::remove(LineId(4))],
            vec![Edit::remove_lines(LineId(1), LineId(9))],
            vec![Edit::remove_lines(LineId(1), LineId(0))],
        ] {
            assert_eq!(edit(TEXT, edits), Err(DavFormatError::EditOutOfRange));
        }
    }
}
