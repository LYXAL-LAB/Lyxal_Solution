/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 9e) : porté de Stalwart `pop3`
// (`src/protocol/dot_stuffer.rs`, commit 3adead9 ; `MessageEnd` de `src/protocol/response.rs`).
// Changements : morceaux reçus un à un (flux du contenu déchiffré) au lieu de `ChainedBytes` ;
// compte préalable des octets bourrés (`wire_len`) retiré : la session annonce la taille
// rangée et écrit le message en flux ; filtre de `TOP` ([`TopFilter`]) écrit pour Lyxal, sur le
// flux (Stalwart coupait un message entier en mémoire par la position de ses en-têtes).

//! Bourrage des points d'un message envoyé par `RETR` ou `TOP` (RFC 1939 §3) : un point en
//! tête de ligne est doublé, un LF isolé devient CRLF, la réponse finit par `CRLF.CRLF`. Le
//! message passe par morceaux : la mémoire tenue ne dépend pas de sa taille.

use memchr::memchr_iter;

/// Lignes courtes d'affilée au-delà desquelles le bourrage passe à la copie octet par octet.
const DENSE_LINE_LEN: usize = 8;
const DENSE_STREAK: u32 = 8;
/// Ligne au-delà de laquelle la copie octet par octet repasse à la recherche des LF.
const SPARSE_LINE_LEN: usize = 64;

/// Fin d'un message envoyé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageEnd {
    /// Tel quel (CRLF ajouté si la dernière ligne n'en a pas).
    AsIs,
    /// Ligne vide ajoutée : `TOP` d'un message sans ligne vide après ses en-têtes.
    BlankLine,
}

/// Bourrage des points en flux.
#[derive(Debug, Clone)]
pub struct DotStuffer {
    last: u8,
}

impl Default for DotStuffer {
    fn default() -> Self {
        Self { last: b'\n' }
    }
}

impl DotStuffer {
    /// Ajoute à `buf` le morceau `bytes`, bourré.
    pub fn push(&mut self, buf: &mut Vec<u8>, bytes: &[u8]) {
        let mut offset = 0;
        while let Some(rest) = bytes.get(offset..).filter(|rest| !rest.is_empty()) {
            offset += self.copy_sparse(buf, rest);
            offset += self.copy_dense(buf, bytes.get(offset..).unwrap_or_default());
        }
    }

    /// Fin de la réponse : CRLF si la dernière ligne n'en a pas, ligne vide pour
    /// [`MessageEnd::BlankLine`], puis `.` seul.
    pub fn finish(self, buf: &mut Vec<u8>, end: MessageEnd) {
        if self.last != b'\n' {
            buf.extend_from_slice(b"\r\n");
        }
        if end == MessageEnd::BlankLine {
            buf.extend_from_slice(b"\r\n");
        }
        buf.extend_from_slice(b".\r\n");
    }

    fn copy_sparse(&mut self, buf: &mut Vec<u8>, bytes: &[u8]) -> usize {
        if self.last == b'\n' && bytes.first() == Some(&b'.') {
            buf.push(b'.');
        }
        let mut run_start = 0;
        let mut short_lines = 0;
        for pos in memchr_iter(b'\n', bytes) {
            let prev = pos
                .checked_sub(1)
                .and_then(|prev| bytes.get(prev))
                .copied()
                .unwrap_or(self.last);
            let is_bare = prev != b'\r';
            let is_dot = bytes.get(pos + 1) == Some(&b'.');
            if is_bare || is_dot {
                buf.extend_from_slice(bytes.get(run_start..pos).unwrap_or_default());
                if pos - run_start < DENSE_LINE_LEN {
                    short_lines += 1;
                    if short_lines == DENSE_STREAK {
                        self.last = prev;
                        return pos;
                    }
                } else {
                    short_lines = 0;
                }
                if is_bare {
                    buf.push(b'\r');
                }
                buf.push(b'\n');
                if is_dot {
                    buf.push(b'.');
                }
                run_start = pos + 1;
            }
        }
        buf.extend_from_slice(bytes.get(run_start..).unwrap_or_default());
        if let Some(&last) = bytes.last() {
            self.last = last;
        }
        bytes.len()
    }

    fn copy_dense(&mut self, buf: &mut Vec<u8>, bytes: &[u8]) -> usize {
        let mut line_start = 0;
        for (pos, &byte) in bytes.iter().enumerate() {
            if byte == b'\n' {
                if self.last != b'\r' {
                    buf.push(b'\r');
                }
                buf.push(b'\n');
                self.last = b'\n';
                if pos - line_start >= SPARSE_LINE_LEN {
                    return pos + 1;
                }
                line_start = pos + 1;
            } else {
                if byte == b'.' && self.last == b'\n' {
                    buf.push(b'.');
                }
                buf.push(byte);
                self.last = byte;
            }
        }
        bytes.len()
    }
}

/// Partie lue de la ligne en cours (recherche de la ligne vide qui clôt les en-têtes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Line {
    /// Rien encore.
    Empty,
    /// Un CR seul.
    Cr,
    /// Autre chose.
    Text,
}

/// Filtre de `TOP msg n` (RFC 1939 §7) : les en-têtes, la ligne vide qui les clôt, puis les
/// `n` premières lignes du corps ; le reste du message n'est pas lu.
#[derive(Debug, Clone)]
pub struct TopFilter {
    in_header: bool,
    line: Line,
    lines_left: u32,
    done: bool,
}

impl TopFilter {
    /// Filtre de `lines` lignes du corps.
    pub fn new(lines: u32) -> Self {
        Self {
            in_header: true,
            line: Line::Empty,
            lines_left: lines,
            done: false,
        }
    }

    /// Vrai quand tout ce qui doit être envoyé l'a été : la suite du message peut être
    /// abandonnée.
    pub fn is_done(&self) -> bool {
        self.done
    }

    /// Début de `chunk` à envoyer (le morceau entier tant que la coupure n'est pas atteinte).
    pub fn take<'a>(&mut self, chunk: &'a [u8]) -> &'a [u8] {
        if self.done {
            return &[];
        }
        for (pos, &byte) in chunk.iter().enumerate() {
            if self.in_header {
                if byte == b'\n' {
                    if self.line != Line::Text {
                        // Ligne vide : fin des en-têtes
                        self.in_header = false;
                        if self.lines_left == 0 {
                            self.done = true;
                            return &chunk[..=pos];
                        }
                    }
                    self.line = Line::Empty;
                } else {
                    self.line = match (self.line, byte) {
                        (Line::Empty, b'\r') => Line::Cr,
                        _ => Line::Text,
                    };
                }
            } else if byte == b'\n' {
                self.lines_left = self.lines_left.saturating_sub(1);
                if self.lines_left == 0 {
                    self.done = true;
                    return &chunk[..=pos];
                }
            }
        }
        chunk
    }

    /// Fin de la réponse : ligne vide ajoutée si le message n'avait que des en-têtes.
    pub fn end(&self) -> MessageEnd {
        if self.in_header {
            MessageEnd::BlankLine
        } else {
            MessageEnd::AsIs
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Bourrage de référence, octet par octet.
    fn reference(message: &[u8], end: MessageEnd) -> Vec<u8> {
        let mut out = Vec::new();
        let mut last = b'\n';
        for &byte in message {
            if byte == b'.' && last == b'\n' {
                out.push(b'.');
            }
            if byte == b'\n' && last != b'\r' {
                out.push(b'\r');
            }
            out.push(byte);
            last = byte;
        }
        if last != b'\n' {
            out.extend_from_slice(b"\r\n");
        }
        if end == MessageEnd::BlankLine {
            out.extend_from_slice(b"\r\n");
        }
        out.extend_from_slice(b".\r\n");
        out
    }

    fn stuffed(chunks: &[&[u8]], end: MessageEnd) -> Vec<u8> {
        let mut out = Vec::new();
        let mut stuffer = DotStuffer::default();
        for chunk in chunks {
            stuffer.push(&mut out, chunk);
        }
        stuffer.finish(&mut out, end);
        out
    }

    fn top(message: &[u8], lines: u32, chunk: usize) -> Vec<u8> {
        let mut filter = TopFilter::new(lines);
        let mut out = Vec::new();
        let mut stuffer = DotStuffer::default();
        for piece in message.chunks(chunk.max(1)) {
            let taken = filter.take(piece);
            stuffer.push(&mut out, taken);
            if filter.is_done() {
                break;
            }
        }
        stuffer.finish(&mut out, filter.end());
        out
    }

    #[test]
    fn dots_and_bare_line_feeds() {
        assert_eq!(
            stuffed(&[b".a\r\nb\n.c"], MessageEnd::AsIs),
            b"..a\r\nb\r\n..c\r\n.\r\n"
        );
        assert_eq!(
            stuffed(&[b"a\r", b"\n.", b"b\r\n"], MessageEnd::AsIs),
            b"a\r\n..b\r\n.\r\n"
        );
        assert_eq!(stuffed(&[], MessageEnd::AsIs), b".\r\n");
        assert_eq!(stuffed(&[b"x"], MessageEnd::BlankLine), b"x\r\n\r\n.\r\n");
        let dense = ".\n".repeat(40);
        assert_eq!(
            stuffed(&[dense.as_bytes()], MessageEnd::AsIs),
            reference(dense.as_bytes(), MessageEnd::AsIs)
        );
    }

    #[test]
    fn top_keeps_headers_and_the_first_lines() {
        let message = b"Subject: a\r\nFrom: b\r\n\r\nl1\r\n.l2\r\nl3\r\n";
        assert_eq!(top(message, 0, 3), b"Subject: a\r\nFrom: b\r\n\r\n.\r\n");
        assert_eq!(
            top(message, 2, 5),
            b"Subject: a\r\nFrom: b\r\n\r\nl1\r\n..l2\r\n.\r\n"
        );
        assert_eq!(top(message, 10, 1), reference(message, MessageEnd::AsIs));
        // En-têtes seuls : ligne vide ajoutée
        assert_eq!(top(b"Subject: a\r\n", 3, 4), b"Subject: a\r\n\r\n.\r\n");
        assert_eq!(top(b"Subject: a", 3, 4), b"Subject: a\r\n\r\n.\r\n");
        // LF isolés
        assert_eq!(top(b"S: a\n\nb\nc\n", 1, 2), b"S: a\r\n\r\nb\r\n.\r\n");
        // Ligne vide en tête : corps entier
        assert_eq!(top(b"\r\nb\r\nc\r\n", 1, 64), b"\r\nb\r\n.\r\n");
        let mut filter = TopFilter::new(0);
        assert_eq!(filter.take(b"A: b\r\n\r\nrest"), b"A: b\r\n\r\n");
        assert!(filter.is_done());
        assert_eq!(filter.take(b"more"), b"");
    }

    proptest! {
        /// Quel que soit le découpage, le bourrage en flux égale la référence ; défaire le
        /// bourrage rend le message (fins de ligne en CRLF).
        #[test]
        fn streaming_matches_the_reference(
            message in proptest::collection::vec(prop_oneof![Just(b'.'), Just(b'\r'), Just(b'\n'), Just(b'a'), any::<u8>()], 0..600),
            cut in 1usize..64,
        ) {
            let chunks: Vec<&[u8]> = message.chunks(cut).collect();
            let out = stuffed(&chunks, MessageEnd::AsIs);
            prop_assert_eq!(&out, &reference(&message, MessageEnd::AsIs));
            // Aucune ligne de la réponse n'est un point seul, sauf la dernière
            let body = &out[..out.len() - 3];
            prop_assert!(!body.windows(5).any(|w| w == b"\r\n.\r\n"));
            prop_assert!(!body.starts_with(b".\r\n"));
        }

        /// `TOP` en flux égale la coupure du message entier, quel que soit le découpage.
        #[test]
        fn top_does_not_depend_on_chunks(
            message in proptest::collection::vec(prop_oneof![Just(b'\r'), Just(b'\n'), Just(b'.'), Just(b'x')], 0..300),
            lines in 0u32..6,
            cut in 1usize..32,
        ) {
            prop_assert_eq!(top(&message, lines, cut), top(&message, lines, message.len().max(1)));
        }
    }
}
