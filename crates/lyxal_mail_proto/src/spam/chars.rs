/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `common/src/scripts/functions/unicode.rs` (`CharUtils`) et `common/src/scripts/mod.rs`
// (`IsMixedCharset`) (commit 3adead9, option AGPL de la double licence).

//! Caractères invisibles et mélange d'écritures.

use unicode_security::mixed_script::AugmentedScriptSet;

pub(crate) trait CharUtils {
    fn is_zwsp(&self) -> bool;
    fn is_obscured(&self) -> bool;
}

impl CharUtils for char {
    fn is_zwsp(&self) -> bool {
        matches!(
            self,
            '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{FEFF}' | '\u{00AD}'
        )
    }

    fn is_obscured(&self) -> bool {
        matches!(
            self,
            '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202F}'
                | '\u{205F}'..='\u{206F}'
                | '\u{FEFF}'
        )
    }
}

pub(crate) trait IsMixedCharset {
    fn is_mixed_charset(&self) -> bool;
}

impl<T: AsRef<str>> IsMixedCharset for T {
    fn is_mixed_charset(&self) -> bool {
        let mut set: Option<AugmentedScriptSet> = None;

        for ch in self.as_ref().chars() {
            if !ch.is_ascii() && ch.is_alphabetic() {
                set.get_or_insert_default().intersect_with(ch.into());
            }
        }

        set.is_some_and(|set| set.is_empty())
    }
}
