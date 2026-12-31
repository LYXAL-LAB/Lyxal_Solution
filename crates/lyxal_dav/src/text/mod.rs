// SPDX-License-Identifier: AGPL-3.0-only

//! Texte des formats à lignes (RFC 5545 §3.1, RFC 6868), commun à iCalendar et à vCard : lignes
//! logiques, paramètres, valeurs échappées, texte source et édition ciblée.

mod edit;
mod head;
mod lines;
mod source;
mod value;
mod write;

pub use edit::Edit;
pub use head::Param;
pub use source::{LineId, Source};
pub use write::ContentLine;

pub(crate) use head::{decode_value, Caret, Head};
pub(crate) use lines::{boundary, unfolded, Boundary, RawLines};
pub(crate) use source::{decode, InvalidUtf8, Newline};
pub(crate) use value::{escape_text, split_values, unescape_text};
pub(crate) use write::{is_token, is_writable, push_line};
