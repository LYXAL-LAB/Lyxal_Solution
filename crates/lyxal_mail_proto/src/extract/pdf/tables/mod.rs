/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 9c du programme courrier) : porté de Stalwart `text-extract`
// (`src/pdf/tables/mod.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::extract`, syntaxe de l'édition 2021, essais de Stalwart retirés.

mod cid;
mod cid_data;
mod cmap_data;
mod cmaps;
mod encoding;
mod encoding_data;
mod font_data;
mod fonts;
mod glyph_data;
mod glyphs;
mod names;
mod normalize;
mod presentation_data;

pub(crate) use self::cid::CidCollection;
pub(crate) use self::cmaps::{CmapDecoder, CodeRange, PredefinedCmap};
pub(crate) use self::encoding::{pdfdoc_char, BaseEncoding};
pub(crate) use self::fonts::StandardFont;
pub(crate) use self::glyphs::{
    glyph_name_code, glyph_unicode, zapf_dingbats_unicode, CodeRadix, GlyphCode,
};
pub(crate) use self::normalize::{combining_accent, presentation_form};
