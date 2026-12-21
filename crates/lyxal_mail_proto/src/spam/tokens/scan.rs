/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `nlp/src/tokenizers/types/scan.rs` (commit 3adead9, option AGPL de la double licence) ; seule la
// lecture séquentielle est reprise (la variante SWAR `dispatch` et ses essais ne le sont pas).

use super::{StopChar, TokenType, ASCII_ALNUM, ASCII_SPACE};

pub(super) use sequential::scan_word;

#[inline(always)]
fn scalar_alnum_run(bytes: &[u8], mut pos: usize) -> (usize, u8) {
    let mut classes = 0;
    while let Some(&byte) = bytes.get(pos) {
        let class = ASCII_ALNUM[byte as usize];
        if class == 0 {
            break;
        }
        classes |= class;
        pos += 1;
    }
    (pos, classes)
}

#[inline(always)]
fn ascii_stop<'x>(byte: u8) -> StopChar<'x> {
    let is_space = ASCII_SPACE[byte as usize];
    (
        if is_space {
            TokenType::Space
        } else {
            TokenType::Punctuation(byte as char)
        },
        1,
        is_space,
    )
}

#[inline(always)]
fn non_ascii_stop<'x>(ch: char) -> StopChar<'x> {
    let is_space = ch.is_whitespace();
    (
        if is_space {
            TokenType::Space
        } else {
            TokenType::Other(ch)
        },
        ch.len_utf8(),
        is_space,
    )
}

mod sequential {
    use super::{
        super::{char_at, is_alphabetic, StopChar, CLASS_ALPHA},
        ascii_stop, non_ascii_stop, scalar_alnum_run,
    };

    #[inline(always)]
    pub(in super::super) fn scan_word(
        text: &str,
        mut pos: usize,
    ) -> (usize, u8, Option<StopChar<'_>>) {
        let bytes = text.as_bytes();
        let mut classes = 0;
        let stop = loop {
            let (end, run_classes) = scalar_alnum_run(bytes, pos);
            pos = end;
            classes |= run_classes;
            match bytes.get(pos) {
                None => break None,
                Some(&byte) if byte < 0x80 => break Some(ascii_stop(byte)),
                Some(_) => match char_at(text, pos) {
                    Some(ch) if is_alphabetic(ch as u32) => {
                        classes |= CLASS_ALPHA;
                        pos += ch.len_utf8();
                    }
                    Some(ch) => break Some(non_ascii_stop(ch)),
                    None => break None,
                },
            }
        };
        (pos, classes, stop)
    }
}
