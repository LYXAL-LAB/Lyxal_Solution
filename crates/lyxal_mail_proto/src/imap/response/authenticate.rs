/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/authenticate.rs`,
// commit 3adead9) ; seul `PLAIN` est pris en charge (décision I5, écart X1) ; réponse initiale
// (`SASL-IR`) gardée dans un tampon effacé.

//! `AUTHENTICATE` (RFC 9051 §6.2.2, RFC 4959).

use crate::sasl::SaslData;

/// Mécanisme demandé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mechanism {
    /// `PLAIN` (RFC 4616).
    Plain,
    /// Tout autre mécanisme : refusé par la session (`NO`).
    Unsupported,
}

impl Mechanism {
    /// Mécanisme nommé, sans égard à la casse.
    pub fn parse(name: &[u8]) -> Self {
        if name.eq_ignore_ascii_case(b"PLAIN") {
            Mechanism::Plain
        } else {
            Mechanism::Unsupported
        }
    }

    /// Nom annoncé dans `AUTH=` (`PLAIN`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Mechanism::Plain => "PLAIN",
            Mechanism::Unsupported => "",
        }
    }
}

/// Arguments d'`AUTHENTICATE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Mécanisme.
    pub mechanism: Mechanism,
    /// Réponse initiale (`SASL-IR`, `=` pour une réponse vide), telle que reçue ; `None` : la
    /// session envoie la continuation `+` et lit la ligne suivante
    /// ([`crate::imap::Receiver::expect_line`]).
    pub initial_response: Option<SaslData>,
}
