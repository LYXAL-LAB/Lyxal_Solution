/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `common/src/scripts/functions/{text,array,sniff}.rs` (`levenshtein_distance`,
// `cosine_similarity`, `SniffPrefix`) (commit 3adead9, option AGPL de la double licence) ;
// préfixe décodé par `mail_parser::Encoding::decode` au lieu d'`encodify`.

use ahash::AHashMap;
use mail_parser::{Encoding, MessagePart};
use std::borrow::Cow;

const MAX_PRESIZE: usize = 2048;
const SNIFF_WINDOW: usize = 64 * 1024;
const SNIFF_MIN: usize = 8 * 1024;
const OLE2_MAGIC: &[u8] = &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
const ZIP_MAGIC: &[u8; 4] = b"PK\x03\x04";
const OOXML_SCAN: usize = 49 + 3 * (6000 + 4 + 26) + 26 + 8;
const ZSTD_SKIPPABLE: u32 = 0x184D_2A50;
const ZSTD_SKIPPABLE_MASK: u32 = 0xFFFF_FFF0;
const HTML_SIGNATURE_LEN: usize = b"<!DOCTYPE HTML".len() + 1;
const XML_SIGNATURE_LEN: usize = b"<?xml".len();

/// Distance d'édition entre deux textes (caractères).
pub(crate) fn levenshtein_distance(a: &str, b: &str) -> usize {
    let mut result = 0;
    if a == b {
        return result;
    }
    let length_a = a.chars().count();
    let length_b = b.chars().count();
    if length_a == 0 {
        return length_b;
    } else if length_b == 0 {
        return length_a;
    }
    let mut cache: Vec<usize> = (1..).take(length_a).collect();
    let mut distance_a;
    let mut distance_b;
    for (index_b, code_b) in b.chars().enumerate() {
        result = index_b;
        distance_a = index_b;
        for (code_a, slot) in a.chars().zip(cache.iter_mut()) {
            distance_b = if code_a == code_b {
                distance_a
            } else {
                distance_a + 1
            };
            distance_a = *slot;
            result = if distance_a > result {
                if distance_b > result {
                    result + 1
                } else {
                    distance_b
                }
            } else if distance_b > distance_a {
                distance_a + 1
            } else {
                distance_b
            };
            *slot = result;
        }
    }
    result
}

/// Similarité cosinus de deux sacs de mots.
pub(crate) fn cosine_similarity(a: &[&str], b: &[&str]) -> f64 {
    let mut word_freq: AHashMap<&str, [u64; 2]> =
        AHashMap::with_capacity(a.len().max(b.len()).min(MAX_PRESIZE));
    for (idx, items) in [a, b].into_iter().enumerate() {
        for item in items {
            if let Some(count) = word_freq.entry(item).or_insert([0, 0]).get_mut(idx) {
                *count += 1;
            }
        }
    }
    let mut dot_product = 0u64;
    let mut magnitude_a = 0u64;
    let mut magnitude_b = 0u64;
    for [count_a, count_b] in word_freq.values() {
        dot_product += count_a * count_b;
        magnitude_a += count_a * count_a;
        magnitude_b += count_b * count_b;
    }
    if magnitude_a != 0 && magnitude_b != 0 {
        dot_product as f64 / (magnitude_a as f64).sqrt() / (magnitude_b as f64).sqrt()
    } else {
        0.0
    }
}

/// Début décodé d'une partie, assez long pour reconnaître son type réel.
pub(crate) fn sniff_prefix<'m>(part: &MessagePart<'m>) -> Cow<'m, [u8]> {
    let Some((window, _)) = part
        .raw_body()
        .split_at_checked(SNIFF_WINDOW)
        .filter(|(_, rest)| !rest.is_empty())
    else {
        return part.decoded();
    };
    let prefix: Cow<'_, [u8]> = match part.encoding() {
        Encoding::None => Cow::Borrowed(window),
        Encoding::Base64 => Cow::Owned(Encoding::Base64.decode(window).into_owned()),
        Encoding::QuotedPrintable => {
            let lines = window
                .iter()
                .rposition(|&byte| byte == b'\n')
                .and_then(|end| window.get(..=end))
                .unwrap_or_default();
            Cow::Owned(Encoding::QuotedPrintable.decode(lines).into_owned())
        }
    };
    if is_enough_to_sniff(&prefix) {
        prefix
    } else {
        part.decoded()
    }
}

fn is_enough_to_sniff(prefix: &[u8]) -> bool {
    let Some(&[b0, b1, b2, b3, b4, b5, b6, b7]) = prefix.first_chunk::<8>() else {
        return false;
    };
    let magic = [b0, b1, b2, b3];
    if prefix.len() < SNIFF_MIN
        || prefix.starts_with(OLE2_MAGIC)
        || u32::from_le_bytes(magic) & ZSTD_SKIPPABLE_MASK == ZSTD_SKIPPABLE
        || ([b4, b5, b6, b7] == *b"ftyp" && u32::from_be_bytes(magic) as usize > prefix.len())
    {
        false
    } else if magic == *ZIP_MAGIC {
        prefix
            .get(18..22)
            .and_then(|size| size.try_into().ok())
            .is_some_and(|size: [u8; 4]| {
                (u32::from_le_bytes(size) as usize).saturating_add(OOXML_SCAN) < prefix.len()
            })
    } else {
        let text = trim_blanks(prefix);
        text.len() >= HTML_SIGNATURE_LEN && trim_byte_order_marks(text).len() >= XML_SIGNATURE_LEN
    }
}

fn trim_blanks(bytes: &[u8]) -> &[u8] {
    let blanks = bytes
        .iter()
        .take_while(|byte| matches!(byte, 0x09 | 0x0A | 0x0C | 0x0D | 0x20))
        .count();
    bytes.get(blanks..).unwrap_or_default()
}

fn trim_byte_order_marks(mut bytes: &[u8]) -> &[u8] {
    loop {
        bytes = match bytes {
            [0xEF, 0xBB, 0xBF, rest @ ..] => rest,
            [0xFE, 0xFF, _, ..] | [0xFF, 0xFE, _, ..] => bytes.get(2..).unwrap_or_default(),
            _ => return bytes,
        };
    }
}
