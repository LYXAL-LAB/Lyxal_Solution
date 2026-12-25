//! Encodage du contenu d'une réponse (`Content-Encoding`, RFC 9110 §8.4).
//!
//! Aucun encodage n'est demandé, mais certains services compressent sans y être invités
//! (Mailchimp). `gzip` (RFC 1952, un ou plusieurs membres) est décodé par `miniz_oxide`, sortie
//! bornée par la limite de réponse **décompressée** (une bombe s'arrête à la limite) et vérifiée
//! par le CRC-32 et la taille de chaque membre. Tout autre encodage est refusé : un corps
//! illisible n'est jamais rendu comme s'il était lu.

use miniz_oxide::inflate::stream::{inflate, InflateState};
use miniz_oxide::{DataFormat, MZError, MZFlush, MZStatus};
use reqwest::header::{HeaderMap, CONTENT_ENCODING};

/// Encodage reconnu d'une réponse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Encoding {
    /// Octets rendus tels quels.
    Identity,
    /// Contenu compressé en gzip.
    Gzip,
    /// Encodage inconnu, ou plusieurs encodages superposés.
    Unknown,
}

/// Contenu non rendu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DecodeError {
    /// Plus grand que la limite une fois décompressé.
    TooLarge,
    /// Flux gzip mal formé, tronqué ou à somme de contrôle fausse.
    Corrupt,
}

/// Encodage annoncé par les en-têtes d'une réponse.
pub(crate) fn encoding(headers: &HeaderMap) -> Encoding {
    let mut found = Encoding::Identity;
    for value in headers.get_all(CONTENT_ENCODING) {
        let Ok(text) = value.to_str() else {
            return Encoding::Unknown;
        };
        for name in text
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
        {
            if name.eq_ignore_ascii_case("identity") {
                continue;
            }
            let gzip = name.eq_ignore_ascii_case("gzip") || name.eq_ignore_ascii_case("x-gzip");
            if !gzip || found != Encoding::Identity {
                return Encoding::Unknown;
            }
            found = Encoding::Gzip;
        }
    }
    found
}

const fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut index = 0;
    while index < 256 {
        let mut value = index as u32;
        let mut bit = 0;
        while bit < 8 {
            value = if value & 1 == 1 {
                0xEDB8_8320 ^ (value >> 1)
            } else {
                value >> 1
            };
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
}

const CRC_TABLE: [u32; 256] = crc_table();

/// CRC-32 (IEEE 802.3) d'un membre gzip.
fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |crc, byte| {
        CRC_TABLE[((crc ^ u32::from(*byte)) & 0xFF) as usize] ^ (crc >> 8)
    })
}

/// Suite de `input` après l'en-tête d'un membre gzip (RFC 1952 §2.3).
fn member_data(input: &[u8]) -> Option<&[u8]> {
    const FHCRC: u8 = 0x02;
    const FEXTRA: u8 = 0x04;
    const FNAME: u8 = 0x08;
    const FCOMMENT: u8 = 0x10;
    let header = input.get(..10)?;
    let flags = header[3];
    if header[..3] != [0x1F, 0x8B, 0x08] || flags & 0xE0 != 0 {
        return None;
    }
    let mut rest = &input[10..];
    if flags & FEXTRA != 0 {
        let length = usize::from(u16::from_le_bytes(rest.get(..2)?.try_into().ok()?));
        rest = rest.get(2 + length..)?;
    }
    for flag in [FNAME, FCOMMENT] {
        if flags & flag != 0 {
            let end = rest.iter().position(|byte| *byte == 0)?;
            rest = &rest[end + 1..];
        }
    }
    if flags & FHCRC != 0 {
        rest = rest.get(2..)?;
    }
    Some(rest)
}

/// Contenu décompressé de `input`, `limit` octets au plus.
pub(crate) fn gunzip(input: &[u8], limit: usize) -> Result<Vec<u8>, DecodeError> {
    let mut output = Vec::new();
    let mut rest = input;
    let mut chunk = vec![0u8; 32 * 1024];
    while !rest.is_empty() {
        let mut data = member_data(rest).ok_or(DecodeError::Corrupt)?;
        let start = output.len();
        let mut state = InflateState::new_boxed(DataFormat::Raw);
        loop {
            let step = inflate(&mut state, data, &mut chunk, MZFlush::None);
            data = &data[step.bytes_consumed..];
            if output.len() + step.bytes_written > limit {
                return Err(DecodeError::TooLarge);
            }
            output.extend_from_slice(&chunk[..step.bytes_written]);
            match step.status {
                Ok(MZStatus::StreamEnd) => break,
                // Rien de lu ni d'écrit : flux tronqué
                Ok(_) | Err(MZError::Buf) if step.bytes_consumed + step.bytes_written > 0 => {}
                _ => return Err(DecodeError::Corrupt),
            }
        }
        let trailer = data.get(..8).ok_or(DecodeError::Corrupt)?;
        let word = |at: usize| {
            u32::from_le_bytes([
                trailer[at],
                trailer[at + 1],
                trailer[at + 2],
                trailer[at + 3],
            ])
        };
        let member = &output[start..];
        // Taille modulo 2^32 (RFC 1952) ; la limite de réponse est bien plus basse
        if word(0) != crc32(member) || u32::try_from(member.len()) != Ok(word(4)) {
            return Err(DecodeError::Corrupt);
        }
        rest = &data[8..];
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use miniz_oxide::deflate::compress_to_vec;
    use reqwest::header::HeaderValue;

    fn gzip(content: &[u8], flags: u8, extra: &[u8]) -> Vec<u8> {
        let mut out = vec![0x1F, 0x8B, 0x08, flags, 0, 0, 0, 0, 0, 0xFF];
        out.extend_from_slice(extra);
        out.extend(compress_to_vec(content, 6));
        out.extend(crc32(content).to_le_bytes());
        out.extend(u32::try_from(content.len()).expect("taille").to_le_bytes());
        out
    }

    #[test]
    fn crc32_matches_the_reference_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn members_are_decoded_and_bounded() {
        let content = br#"{"id":1}"#.repeat(20_000);
        assert_eq!(
            gunzip(&gzip(&content, 0, &[]), content.len()),
            Ok(content.clone())
        );
        // Limite sur la taille décompressée : le flux compressé est, lui, minuscule
        let bomb = gzip(&vec![0u8; 5_000_000], 0, &[]);
        assert!(bomb.len() < 10_000);
        assert_eq!(gunzip(&bomb, 1_000_000), Err(DecodeError::TooLarge));
        assert_eq!(gunzip(&bomb, 4_999_999), Err(DecodeError::TooLarge));
        // Champs facultatifs de l'en-tête (extra, nom, commentaire, CRC de l'en-tête)
        let named = gzip(b"abc", 0x1E, b"\x02\x00zzfichier\0note\0\x01\x02");
        assert_eq!(gunzip(&named, 10), Ok(b"abc".to_vec()));
        // Deux membres à la suite, puis un contenu vide
        let mut twice = gzip(b"abc", 0, &[]);
        twice.extend(gzip(b"def", 0, &[]));
        assert_eq!(gunzip(&twice, 10), Ok(b"abcdef".to_vec()));
        assert_eq!(gunzip(&gzip(b"", 0, &[]), 10), Ok(Vec::new()));
    }

    #[test]
    fn damaged_streams_are_refused() {
        let good = gzip(b"contenu lisible", 0, &[]);
        for end in 1..good.len() {
            assert_eq!(
                gunzip(&good[..end], 100),
                Err(DecodeError::Corrupt),
                "{end}"
            );
        }
        let mut sum = good.clone();
        let at = sum.len() - 8;
        sum[at] ^= 1;
        assert_eq!(gunzip(&sum, 100), Err(DecodeError::Corrupt));
        let mut trailing = good.clone();
        trailing.extend(b"reste");
        assert_eq!(gunzip(&trailing, 100), Err(DecodeError::Corrupt));
        assert_eq!(gunzip(b"{\"id\":1}", 100), Err(DecodeError::Corrupt));
    }

    #[test]
    fn encodings_are_read_from_the_headers() {
        let of = |values: &[&'static str]| {
            let mut headers = HeaderMap::new();
            for value in values {
                headers.append(CONTENT_ENCODING, HeaderValue::from_static(value));
            }
            encoding(&headers)
        };
        assert_eq!(of(&[]), Encoding::Identity);
        assert_eq!(of(&["identity"]), Encoding::Identity);
        assert_eq!(of(&["GZIP"]), Encoding::Gzip);
        assert_eq!(of(&["identity, x-gzip"]), Encoding::Gzip);
        for refused in [&["br"][..], &["deflate"], &["gzip, gzip"], &["gzip", "br"]] {
            assert_eq!(of(refused), Encoding::Unknown);
        }
    }
}
