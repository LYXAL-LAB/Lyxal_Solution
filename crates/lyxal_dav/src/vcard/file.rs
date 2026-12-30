// SPDX-License-Identifier: AGPL-3.0-only

//! Fichier de contacts à importer (écrit pour Lyxal) : découpé sans être interprété, chaque carte
//! est ensuite lue seule par [`super::parse_vcards_import`]. Une carte mal formée est refusée
//! seule.

use crate::{
    text::{boundary, Boundary, RawLines},
    DavFormatError, Limit, Limits,
};
use std::{fmt, ops::Range};

/// Fichier découpé, une carte après l'autre.
pub struct CardFile {
    input: Vec<u8>,
    cards: Vec<Range<usize>>,
}

/// N'écrit rien du fichier.
impl fmt::Debug for CardFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CardFile")
            .field("bytes", &self.input.len())
            .field("cards", &self.cards.len())
            .finish_non_exhaustive()
    }
}

impl CardFile {
    /// Découpe `input`. Une carte sans fin s'arrête à la suivante. Refusé au-delà de
    /// `limits.max_input_bytes` ou de `max_cards`, et sans aucune carte.
    pub fn scan(input: Vec<u8>, limits: &Limits, max_cards: usize) -> Result<Self, DavFormatError> {
        if input.len() > limits.max_input_bytes {
            return Err(DavFormatError::too_large(Limit::InputBytes));
        }
        let mut cards = Vec::new();
        let mut open = None;
        let mut close = |open: &mut Option<usize>, end: usize| {
            if let Some(start) = open.take() {
                if cards.len() >= max_cards {
                    return Err(DavFormatError::too_large(Limit::Components));
                }
                cards.push(start..end);
            }
            Ok(())
        };
        for range in RawLines::new(&input) {
            match boundary(input.get(range.clone()).unwrap_or_default()) {
                Some(Boundary::Begin(kind)) if kind.eq_ignore_ascii_case(b"VCARD") => {
                    close(&mut open, range.start)?;
                    open = Some(range.start);
                }
                Some(Boundary::End(kind)) if kind.eq_ignore_ascii_case(b"VCARD") => {
                    close(&mut open, range.end)?;
                }
                _ => {}
            }
        }
        close(&mut open, input.len())?;
        if cards.is_empty() {
            return Err(DavFormatError::NotVcard);
        }
        Ok(Self { input, cards })
    }

    /// Nombre de cartes ; jamais zéro.
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.cards.len()
    }

    /// Texte d'une carte, tel que reçu ; `None` si elle n'existe pas.
    pub fn card(&self, index: usize) -> Option<&[u8]> {
        self.input.get(self.cards.get(index)?.clone())
    }
}
