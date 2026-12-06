// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture d'un fichier gzip (RFC 1952) dans des bornes : un seul membre, en-tête contrôlé,
//! DEFLATE par le décompresseur de [`crate::extract`] (`miniz_oxide`), sortie bornée, CRC-32 et
//! taille de la fin vérifiés. Écrit pour Lyxal OS (sous-lot 7a) : remplace
//! `flate2::read::GzDecoder` de Stalwart `smtp-report`, sans dépendance nouvelle. Écriture d'un
//! membre ([`gzip`], sous-lot 7c) : DEFLATE de `miniz_oxide`, même CRC-32.

use crate::extract::inflate::{Decompress, Status};

use super::ReportError;

const RESERVED_FLAGS: u8 = 0xE0;
const FHCRC: u8 = 0x02;
const FEXTRA: u8 = 0x04;
const FNAME: u8 = 0x08;
const FCOMMENT: u8 = 0x10;
const TRAILER_LEN: usize = 8;
const CHUNK: usize = 64 * 1024;

/// Niveau de compression DEFLATE de l'écriture (celui de `gzip` par défaut).
const LEVEL: u8 = 6;

/// Fichier gzip d'un seul membre (RFC 1952) : en-tête sans nom, sans date (`MTIME` nul) ni
/// option, système « inconnu » (255) ; sortie déterministe pour un même document.
pub(super) fn gzip(data: &[u8]) -> Vec<u8> {
    let deflated = miniz_oxide::deflate::compress_to_vec(data, LEVEL);
    let mut out = Vec::with_capacity(deflated.len() + 18);
    out.extend_from_slice(&[0x1F, 0x8B, 8, 0, 0, 0, 0, 0, 0, 255]);
    out.extend_from_slice(&deflated);
    out.extend_from_slice(&crc32(data).to_le_bytes());
    // ISIZE : taille d'origine modulo 2^32 (RFC 1952 §2.3.1).
    out.extend_from_slice(&((data.len() as u64 & 0xFFFF_FFFF) as u32).to_le_bytes());
    out
}

/// Décompresse le premier membre de `data`, sans jamais garder plus de `max_output` octets.
///
/// # Errors
///
/// [`ReportError::Decompress`] pour un en-tête, un flux, un CRC-32 ou une taille faux ;
/// [`ReportError::TooLarge`] au-delà de `max_output`.
pub(super) fn gunzip(data: &[u8], max_output: usize) -> Result<Vec<u8>, ReportError> {
    let body_start = header_len(data)?;
    let body = data.get(body_start..).ok_or(ReportError::Decompress)?;
    let (output, consumed) = inflate(body, max_output)?;
    let trailer_end = consumed
        .checked_add(TRAILER_LEN)
        .ok_or(ReportError::Decompress)?;
    let trailer = body
        .get(consumed..trailer_end)
        .ok_or(ReportError::Decompress)?;
    let crc = u32::from_le_bytes([trailer[0], trailer[1], trailer[2], trailer[3]]);
    let size = u32::from_le_bytes([trailer[4], trailer[5], trailer[6], trailer[7]]);
    // ISIZE : taille d'origine modulo 2^32 (RFC 1952 §2.3.1).
    let expected_size = (output.len() as u64 & 0xFFFF_FFFF) as u32;
    if crc != crc32(&output) || size != expected_size {
        return Err(ReportError::Decompress);
    }
    Ok(output)
}

fn header_len(data: &[u8]) -> Result<usize, ReportError> {
    let fixed = data.get(..10).ok_or(ReportError::Decompress)?;
    if fixed[0] != 0x1F || fixed[1] != 0x8B || fixed[2] != 8 || fixed[3] & RESERVED_FLAGS != 0 {
        return Err(ReportError::Decompress);
    }
    let flags = fixed[3];
    let mut at = 10usize;
    if flags & FEXTRA != 0 {
        let len = data.get(at..at + 2).ok_or(ReportError::Decompress)?;
        at += 2 + usize::from(u16::from_le_bytes([len[0], len[1]]));
    }
    for flag in [FNAME, FCOMMENT] {
        if flags & flag != 0 {
            let rest = data.get(at..).ok_or(ReportError::Decompress)?;
            let end = memchr::memchr(0, rest).ok_or(ReportError::Decompress)?;
            at += end + 1;
        }
    }
    if flags & FHCRC != 0 {
        at += 2;
    }
    if at > data.len() {
        return Err(ReportError::Decompress);
    }
    Ok(at)
}

/// Décompresse un flux DEFLATE brut sans garder plus de `max_output` octets ; rend la sortie et
/// le nombre d'octets lus.
///
/// # Errors
///
/// [`ReportError::Decompress`] pour un flux illisible ou tronqué ; [`ReportError::TooLarge`]
/// au-delà de `max_output`.
pub(super) fn inflate(data: &[u8], max_output: usize) -> Result<(Vec<u8>, usize), ReportError> {
    let mut decompress = Decompress::new();
    let mut output = Vec::new();
    let mut chunk = vec![0u8; CHUNK];
    loop {
        let consumed =
            usize::try_from(decompress.total_in()).map_err(|_| ReportError::Decompress)?;
        let input = data.get(consumed..).ok_or(ReportError::Decompress)?;
        let before = decompress.total_out();
        let status = decompress
            .decompress(input, &mut chunk)
            .map_err(|_| ReportError::Decompress)?;
        let written = usize::try_from(decompress.total_out().saturating_sub(before))
            .map_err(|_| ReportError::Decompress)?;
        if output.len().saturating_add(written) > max_output {
            return Err(ReportError::TooLarge);
        }
        output.extend_from_slice(chunk.get(..written).ok_or(ReportError::Decompress)?);
        match status {
            Status::StreamEnd => {
                let consumed =
                    usize::try_from(decompress.total_in()).map_err(|_| ReportError::Decompress)?;
                return Ok((output, consumed));
            }
            Status::Ok => {}
            Status::BufError => {
                if written == 0 {
                    return Err(ReportError::Decompress);
                }
            }
        }
    }
}

/// CRC-32 de la RFC 1952 (polynôme réfléchi `0xEDB88320`), par table calculée à la compilation.
pub(super) fn crc32(data: &[u8]) -> u32 {
    const TABLE: [u32; 256] = {
        let mut table = [0u32; 256];
        let mut n = 0;
        while n < 256 {
            let mut c = n as u32;
            let mut k = 0;
            while k < 8 {
                c = if c & 1 != 0 {
                    0xEDB8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
                k += 1;
            }
            table[n] = c;
            n += 1;
        }
        table
    };
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc = TABLE[((crc ^ u32::from(byte)) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
pub(super) mod tests {
    use super::*;
    use miniz_oxide::deflate::compress_to_vec;

    /// Fichier gzip d'un membre, pour les essais.
    pub(in crate::report) fn gzip(data: &[u8], name: Option<&str>) -> Vec<u8> {
        let flags = if name.is_some() { FNAME } else { 0 };
        let mut out = vec![0x1F, 0x8B, 8, flags, 0, 0, 0, 0, 0, 3];
        if let Some(name) = name {
            out.extend_from_slice(name.as_bytes());
            out.push(0);
        }
        out.extend_from_slice(&compress_to_vec(data, 6));
        out.extend_from_slice(&crc32(data).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out
    }

    #[test]
    fn crc32_matches_the_reference_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn a_member_is_read_and_checked() {
        let data = b"<feedback></feedback>".repeat(100);
        let packed = gzip(&data, Some("report.xml"));
        assert_eq!(gunzip(&packed, 1 << 20).unwrap(), data);
        let mut wrong = packed.clone();
        let at = wrong.len() - 6;
        wrong[at] ^= 1;
        assert_eq!(gunzip(&wrong, 1 << 20), Err(ReportError::Decompress));
        assert_eq!(gunzip(&packed[..12], 1 << 20), Err(ReportError::Decompress));
        assert_eq!(gunzip(b"PK\x03\x04", 1 << 20), Err(ReportError::Decompress));
    }

    #[test]
    fn a_written_member_is_read_back() {
        let data = b"{\"report-id\":\"x\"}".repeat(500);
        let packed = super::gzip(&data);
        assert_eq!(&packed[..4], &[0x1F, 0x8B, 8, 0]);
        assert!(packed.len() < data.len());
        assert_eq!(gunzip(&packed, 1 << 20).unwrap(), data);
        assert_eq!(super::gzip(&data), packed);
        assert_eq!(gunzip(&super::gzip(b""), 16).unwrap(), b"");
    }

    #[test]
    fn a_bomb_stops_at_the_output_bound() {
        let data = vec![0u8; 4 << 20];
        let packed = gzip(&data, None);
        assert_eq!(gunzip(&packed, 1 << 20), Err(ReportError::TooLarge));
    }
}
