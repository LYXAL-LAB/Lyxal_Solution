/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10d) : porté de Stalwart `managesieve` (`src/core/mod.rs`,
// commit 3adead9 : commandes et leurs noms). Changements : `AUTHENTICATE` réservé à `PLAIN`
// par la session (les mécanismes à jeton de Stalwart ne sont pas offerts) ; nom de chaque
// commande pour les mesures ; bornes de Lyxal (plan du lot 10, §4.6) ; récepteur propre au
// protocole ([`receiver`]) au lieu du récepteur IMAP réemployé par Stalwart.

//! Syntaxe ManageSieve côté serveur (sous-lot 10d du lot 10 ; RFC 5804) : récepteur des
//! commandes ([`receiver`] : chaînes entre guillemets, littéraux `{n+}` et `{n}`, ligne de
//! réponse SASL) et écriture des réponses ([`response`] : `OK`, `NO`, `BYE`, codes de la RFC
//! 5804 §1.3, chaînes et littéraux du serveur, capacités).
//!
//! Commandes : `AUTHENTICATE`, `STARTTLS`, `LOGOUT`, `CAPABILITY`, `HAVESPACE`, `PUTSCRIPT`,
//! `LISTSCRIPTS`, `SETACTIVE`, `GETSCRIPT`, `DELETESCRIPT`, `RENAMESCRIPT`, `CHECKSCRIPT`,
//! `NOOP`, `UNAUTHENTICATE`.
//!
//! Le module ne décide d'aucune règle de session (état, TLS exigé, droits, taille d'un script) :
//! tout cela appartient à `lyxal_mail::managesieve`.

pub mod receiver;
pub mod response;

pub use receiver::{
    Argument, ArgumentKind, Ingested, ReceiveError, ReceiveFailure, Received, Receiver, Request,
};
pub use response::{Capabilities, ResponseCode, Status};

/// Ligne de commande au plus, en octets, littéraux exclus (plan du lot 10, §4.6 : 8 Kio).
pub const MAX_LINE_BYTES: usize = 8 * 1024;

/// Commande entière au plus avant l'authentification, littéraux compris (plan du lot 10, §4.6 :
/// 4 Kio). Un littéral qui la dépasse ferme la connexion (il ne peut pas être refusé sans être
/// lu, et rien ne justifie de le lire avant l'authentification).
pub const UNAUTHENTICATED_COMMAND_BYTES: usize = 4 * 1024;

/// Arguments au plus d'une commande (la plus longue en a deux ; `NOOP` et `AUTHENTICATE`, deux
/// aussi).
pub const MAX_ARGUMENTS: usize = 4;

/// Commande ManageSieve (RFC 5804 §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Command {
    /// `AUTHENTICATE mechanism [initial-response]` (§2.1).
    Authenticate,
    /// `STARTTLS` (§2.2).
    StartTls,
    /// `LOGOUT` (§2.3).
    Logout,
    /// `CAPABILITY` (§2.4).
    Capability,
    /// `HAVESPACE name size` (§2.5).
    HaveSpace,
    /// `PUTSCRIPT name script` (§2.6).
    PutScript,
    /// `LISTSCRIPTS` (§2.7).
    ListScripts,
    /// `SETACTIVE name` (§2.8 ; `""` désactive).
    SetActive,
    /// `GETSCRIPT name` (§2.9).
    GetScript,
    /// `DELETESCRIPT name` (§2.10).
    DeleteScript,
    /// `RENAMESCRIPT old new` (§2.11).
    RenameScript,
    /// `CHECKSCRIPT script` (§2.12).
    CheckScript,
    /// `NOOP [tag]` (§2.13).
    Noop,
    /// `UNAUTHENTICATE` (§2.14).
    Unauthenticate,
}

impl Command {
    /// Commande nommée (`name` déjà en majuscules).
    pub fn parse(name: &[u8]) -> Option<Self> {
        Some(match name {
            b"AUTHENTICATE" => Self::Authenticate,
            b"STARTTLS" => Self::StartTls,
            b"LOGOUT" => Self::Logout,
            b"CAPABILITY" => Self::Capability,
            b"HAVESPACE" => Self::HaveSpace,
            b"PUTSCRIPT" => Self::PutScript,
            b"LISTSCRIPTS" => Self::ListScripts,
            b"SETACTIVE" => Self::SetActive,
            b"GETSCRIPT" => Self::GetScript,
            b"DELETESCRIPT" => Self::DeleteScript,
            b"RENAMESCRIPT" => Self::RenameScript,
            b"CHECKSCRIPT" => Self::CheckScript,
            b"NOOP" => Self::Noop,
            b"UNAUTHENTICATE" => Self::Unauthenticate,
            _ => return None,
        })
    }

    /// Nom de la commande (mesures, journal ; jamais ses arguments).
    pub fn name(self) -> &'static str {
        match self {
            Self::Authenticate => "AUTHENTICATE",
            Self::StartTls => "STARTTLS",
            Self::Logout => "LOGOUT",
            Self::Capability => "CAPABILITY",
            Self::HaveSpace => "HAVESPACE",
            Self::PutScript => "PUTSCRIPT",
            Self::ListScripts => "LISTSCRIPTS",
            Self::SetActive => "SETACTIVE",
            Self::GetScript => "GETSCRIPT",
            Self::DeleteScript => "DELETESCRIPT",
            Self::RenameScript => "RENAMESCRIPT",
            Self::CheckScript => "CHECKSCRIPT",
            Self::Noop => "NOOP",
            Self::Unauthenticate => "UNAUTHENTICATE",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_parses_its_own_name() {
        for command in [
            Command::Authenticate,
            Command::StartTls,
            Command::Logout,
            Command::Capability,
            Command::HaveSpace,
            Command::PutScript,
            Command::ListScripts,
            Command::SetActive,
            Command::GetScript,
            Command::DeleteScript,
            Command::RenameScript,
            Command::CheckScript,
            Command::Noop,
            Command::Unauthenticate,
        ] {
            assert_eq!(Command::parse(command.name().as_bytes()), Some(command));
        }
        assert_eq!(Command::parse(b"LOGIN"), None);
    }
}
