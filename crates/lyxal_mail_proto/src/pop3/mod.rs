/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 9e) : porté de Stalwart `pop3` (`src/protocol/mod.rs`,
// commit 3adead9). Changements : commandes sans paramètres génériques ; `APOP` non porté
// (décision R8 : MD5 hors de `lyxal_crypto`) ; `DeleMany` (regroupement des `DELE` par la
// session de Stalwart) retiré ; mot de passe de `PASS` et réponse initiale d'`AUTH` dans des
// tampons effacés, jamais affichés ; `PLAIN` seul mécanisme reconnu (les autres sont refusés
// sans que leur nom soit gardé) ; nom de chaque commande pour les mesures.

//! Syntaxe POP3 côté serveur (sous-lot 9e du lot 9 ; RFC 1939, 2449, 2595 §4, 3206, 5034,
//! 6856) : récepteur des lignes de commande ([`request`]), écriture des réponses
//! ([`response`]) et bourrage des points en flux ([`dot_stuffer`]).
//!
//! Commandes : `USER`, `PASS`, `AUTH` (SASL commun, [`crate::sasl`], `PLAIN` seul), `STLS`,
//! `CAPA`, `STAT`, `LIST`, `UIDL`, `RETR`, `TOP`, `DELE`, `RSET`, `NOOP`, `QUIT`, `UTF8`.
//! **`APOP` n'est pas porté** (décision R8) : un mot de passe d'application haché ne peut pas
//! servir son empreinte MD5, et MD5 n'est pas offert par `lyxal_crypto`.
//!
//! Le module ne décide d'aucune règle de session (état, TLS exigé, droits) : tout cela
//! appartient à `lyxal_mail::pop3`.

pub mod dot_stuffer;
pub mod request;
pub mod response;

use std::fmt;

use zeroize::Zeroizing;

use crate::sasl::SaslData;

pub use dot_stuffer::{DotStuffer, MessageEnd, TopFilter};
pub use request::{Received, Receiver, RequestError};
pub use response::{Capabilities, ResponseCode};

/// Ligne de commande au plus, CRLF compris (RFC 2449 §4 : 255 octets pour une commande ; 512
/// pour tenir des identifiants longs, comme les réponses).
pub const MAX_LINE_BYTES: usize = 512;

/// Ligne `AUTH` ou ligne de l'échange SASL au plus, CRLF compris (RFC 5034 §4 : la borne de
/// 255 octets ne s'applique pas ; élément Base64 de [`crate::sasl::MAX_SASL_ELEMENT_BYTES`]
/// octets, commande et mécanisme compris).
pub const MAX_SASL_LINE_BYTES: usize = crate::sasl::MAX_SASL_ELEMENT_BYTES + 64;

/// Argument de `USER` ou de `PASS` au plus, en octets (RFC 4616 §2 : 255 octets).
pub const MAX_ARGUMENT_BYTES: usize = 255;

/// Mot de passe reçu par `PASS` : effacé à sa libération, jamais affiché.
#[derive(Clone, PartialEq, Eq)]
pub struct Password(Zeroizing<Vec<u8>>);

impl Password {
    /// Mot de passe reçu.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// Octets reçus (tampon effacé à sa libération).
    pub fn into_bytes(self) -> Zeroizing<Vec<u8>> {
        self.0
    }

    /// Octets reçus.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Password([REDACTED])")
    }
}

/// Mécanisme SASL demandé par `AUTH`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mechanism {
    /// `PLAIN` (RFC 4616).
    Plain,
    /// Tout autre mécanisme (non offert ; son nom n'est pas gardé).
    Unsupported,
}

impl Mechanism {
    /// Mécanisme nommé (sans égard à la casse).
    pub fn parse(name: &[u8]) -> Self {
        if name.eq_ignore_ascii_case(b"PLAIN") {
            Self::Plain
        } else {
            Self::Unsupported
        }
    }
}

/// Commande POP3 lue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// `USER name` (état d'autorisation).
    User {
        /// Identifiant (UTF-8, 255 octets au plus).
        name: String,
    },
    /// `PASS string` : tout le reste de la ligne est le mot de passe (RFC 1939 §7 : les
    /// espaces en font partie).
    Pass {
        /// Mot de passe (1 à 255 octets).
        password: Password,
    },
    /// `AUTH mechanism [initial-response]` (RFC 5034).
    Auth {
        /// Mécanisme demandé.
        mechanism: Mechanism,
        /// Réponse initiale (Base64, `=` pour la réponse vide).
        initial_response: Option<SaslData>,
    },
    /// `QUIT`.
    Quit,
    /// `STAT`.
    Stat,
    /// `LIST [msg]`.
    List {
        /// Numéro du message (1 et plus), ou tous.
        msg: Option<u32>,
    },
    /// `RETR msg`.
    Retr {
        /// Numéro du message.
        msg: u32,
    },
    /// `DELE msg`.
    Dele {
        /// Numéro du message.
        msg: u32,
    },
    /// `NOOP`.
    Noop,
    /// `RSET`.
    Rset,
    /// `TOP msg n`.
    Top {
        /// Numéro du message.
        msg: u32,
        /// Lignes du corps à rendre (0 : en-têtes seuls).
        lines: u32,
    },
    /// `UIDL [msg]`.
    Uidl {
        /// Numéro du message, ou tous.
        msg: Option<u32>,
    },
    /// `CAPA` (RFC 2449).
    Capa,
    /// `STLS` (RFC 2595 §4).
    Stls,
    /// `UTF8` (RFC 6856).
    Utf8,
}

impl Command {
    /// Nom de la commande (mesures, journal ; jamais ses arguments).
    pub fn name(&self) -> &'static str {
        match self {
            Self::User { .. } => "USER",
            Self::Pass { .. } => "PASS",
            Self::Auth { .. } => "AUTH",
            Self::Quit => "QUIT",
            Self::Stat => "STAT",
            Self::List { .. } => "LIST",
            Self::Retr { .. } => "RETR",
            Self::Dele { .. } => "DELE",
            Self::Noop => "NOOP",
            Self::Rset => "RSET",
            Self::Top { .. } => "TOP",
            Self::Uidl { .. } => "UIDL",
            Self::Capa => "CAPA",
            Self::Stls => "STLS",
            Self::Utf8 => "UTF8",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_are_never_shown() {
        let command = Command::Pass {
            password: Password::new(b"secret".to_vec()),
        };
        let shown = format!("{command:?}");
        assert!(!shown.contains("secret"), "{shown}");
        assert_eq!(command.name(), "PASS");
        assert_eq!(Mechanism::parse(b"plain"), Mechanism::Plain);
        assert_eq!(Mechanism::parse(b"CRAM-MD5"), Mechanism::Unsupported);
    }
}
