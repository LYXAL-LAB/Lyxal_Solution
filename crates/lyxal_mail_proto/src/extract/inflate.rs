// SPDX-License-Identifier: AGPL-3.0-only

//! Décompression DEFLATE brute en flux, par `miniz_oxide` (plan du lot 9, §4) : remplace la
//! dépendance `flate2` de Stalwart `text-extract` par une crate déjà dans l'arbre, avec la même
//! forme d'appel (`total_in`, `total_out`, `reset`, `decompress`). Écrit pour Lyxal OS.
//!
//! Aucune borne ici : chaque appelant donne un tampon de sortie borné par son budget (taille
//! d'une partie, total décompressé) et s'arrête quand il est plein.

use miniz_oxide::inflate::stream::{inflate, InflateState};
use miniz_oxide::{DataFormat, MZError, MZFlush, MZStatus};

/// Issue d'un appel à [`Decompress::decompress`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Status {
    /// Des octets ont été lus ou écrits ; le flux continue.
    Ok,
    /// Aucun progrès possible sans plus d'entrée ou de place en sortie.
    BufError,
    /// Fin du flux DEFLATE atteinte.
    StreamEnd,
}

/// Données DEFLATE illisibles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Corrupt;

/// Décompresseur DEFLATE brut (sans en-tête zlib), réutilisable après [`Decompress::reset`].
pub(crate) struct Decompress {
    state: Box<InflateState>,
    total_in: u64,
    total_out: u64,
}

impl Decompress {
    /// Décompresseur neuf.
    pub(crate) fn new() -> Self {
        Self {
            state: InflateState::new_boxed(DataFormat::Raw),
            total_in: 0,
            total_out: 0,
        }
    }

    /// Remet le décompresseur à zéro pour un nouveau flux.
    pub(crate) fn reset(&mut self) {
        self.state.reset(DataFormat::Raw);
        self.total_in = 0;
        self.total_out = 0;
    }

    /// Octets lus depuis le dernier [`Decompress::reset`].
    pub(crate) fn total_in(&self) -> u64 {
        self.total_in
    }

    /// Octets écrits depuis le dernier [`Decompress::reset`].
    pub(crate) fn total_out(&self) -> u64 {
        self.total_out
    }

    /// Décompresse `input` dans `output` aussi loin que possible.
    pub(crate) fn decompress(
        &mut self,
        input: &[u8],
        output: &mut [u8],
    ) -> Result<Status, Corrupt> {
        let result = inflate(&mut self.state, input, output, MZFlush::None);
        self.total_in = self
            .total_in
            .saturating_add(u64::try_from(result.bytes_consumed).unwrap_or(u64::MAX));
        self.total_out = self
            .total_out
            .saturating_add(u64::try_from(result.bytes_written).unwrap_or(u64::MAX));
        match result.status {
            Ok(MZStatus::StreamEnd) => Ok(Status::StreamEnd),
            Ok(MZStatus::Ok) => Ok(Status::Ok),
            Ok(MZStatus::NeedDict) => Err(Corrupt),
            Err(MZError::Buf) => Ok(Status::BufError),
            Err(_) => Err(Corrupt),
        }
    }
}

impl Default for Decompress {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use miniz_oxide::deflate::compress_to_vec;

    #[test]
    fn a_raw_stream_is_inflated_in_pieces_and_corruption_is_reported() {
        let text = "texte répété ".repeat(500);
        let packed = compress_to_vec(text.as_bytes(), 6);
        let mut inflater = Decompress::new();
        let mut out = Vec::new();
        let mut rest: &[u8] = &packed;
        let mut chunk = [0u8; 97];
        loop {
            let before = inflater.total_in();
            let written_before = inflater.total_out();
            let status = inflater.decompress(rest, &mut chunk).expect("flux valide");
            let consumed = usize::try_from(inflater.total_in() - before).expect("taille");
            let written = usize::try_from(inflater.total_out() - written_before).expect("taille");
            out.extend_from_slice(&chunk[..written]);
            rest = &rest[consumed..];
            if status == Status::StreamEnd {
                break;
            }
        }
        assert_eq!(out, text.as_bytes());
        inflater.reset();
        assert_eq!(inflater.total_out(), 0);
        let mut small = [0u8; 16];
        assert!(inflater.decompress(&[0xff; 32], &mut small).is_err());
    }
}
