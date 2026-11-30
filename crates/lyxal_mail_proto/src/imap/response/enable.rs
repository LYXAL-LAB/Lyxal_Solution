/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/enable.rs`,
// commit 3adead9) ; extensions activables du lot 8 seulement.

//! `ENABLE` (RFC 5161) et réponse `* ENABLED`.

use super::ImapResponse;

/// Extension activable par `ENABLE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enableable {
    /// `IMAP4rev2`.
    Imap4rev2,
    /// `CONDSTORE`.
    CondStore,
    /// `QRESYNC`.
    QResync,
    /// `UTF8=ACCEPT`.
    Utf8Accept,
}

impl Enableable {
    /// Extension nommée, sans égard à la casse ; `None` si elle est inconnue (ignorée, RFC 5161
    /// §3.1).
    pub fn parse(name: &[u8]) -> Option<Self> {
        if name.eq_ignore_ascii_case(b"IMAP4rev2") {
            Some(Self::Imap4rev2)
        } else if name.eq_ignore_ascii_case(b"CONDSTORE") {
            Some(Self::CondStore)
        } else if name.eq_ignore_ascii_case(b"QRESYNC") {
            Some(Self::QResync)
        } else if name.eq_ignore_ascii_case(b"UTF8=ACCEPT") {
            Some(Self::Utf8Accept)
        } else {
            None
        }
    }

    /// Nom de l'extension.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Imap4rev2 => "IMAP4rev2",
            Self::CondStore => "CONDSTORE",
            Self::QResync => "QRESYNC",
            Self::Utf8Accept => "UTF8=ACCEPT",
        }
    }
}

/// Arguments d'`ENABLE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Extensions connues demandées, sans doublon.
    pub capabilities: Vec<Enableable>,
}

/// Réponse `* ENABLED …`, écrite même vide (`enable-data = "ENABLED" *(SP capability)`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// Extensions nouvellement activées.
    pub enabled: Vec<Enableable>,
}

impl ImapResponse for Response {
    fn serialize_into(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(b"* ENABLED");
        for capability in &self.enabled {
            buf.push(b' ');
            buf.extend_from_slice(capability.as_str().as_bytes());
        }
        buf.extend_from_slice(b"\r\n");
    }
}
