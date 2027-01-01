// SPDX-License-Identifier: AGPL-3.0-only

//! Authentification commune aux protocoles du courrier (plan du lot 8, §5.2, décision I6) :
//! dépôt authentifié (ports 587 et 465, lot 6), IMAP (ports 143 et 993, lot 8), POP3 (ports
//! 110 et 995, sous-lot 9e) et ManageSieve (port 4190, sous-lot 10d).
//!
//! `lyxal_mail` ne dépend pas de `lyxal_auth` : l'hôte fournit la vérification des mots de passe
//! d'application ([`MailAuthenticator`] : service de `lyxal_auth`, droits recalculés par la
//! base). Un seul authentificateur par hôte, partagé par toutes ses écoutes ; la permission
//! exigée est donnée par le protocole de la tentative ([`required_permission`]).
//!
//! L'utilisateur rendu ([`MailUser`]) donne un store SurrealDB **à son nom** (décisions E14 et
//! I7) : toutes les lectures et écritures de sa boîte passent par lui, sous les permissions de
//! table et `fn::mail_can`, sans règle recopiée ici.

use async_trait::async_trait;
use lyxal_mail_proto::sasl::Credentials;
use std::net::IpAddr;

use crate::net::MailProtocol;
use crate::store::MailStore;

/// Permission qui donne le droit d'envoyer sous ses adresses (dépôt authentifié).
pub const SEND_PERMISSION: &str = "mail.send";
/// Permission qui donne accès à sa boîte (IMAP, POP3) et à ses filtres Sieve (ManageSieve,
/// question Q7 du lot 10).
pub const MAILBOX_PERMISSION: &str = "mail.mailbox.access";

/// Permission exigée d'un mot de passe d'application pour le protocole `protocol` ; `None` pour
/// un protocole sans authentification par mot de passe d'application (réception SMTP). Le
/// protocole lui-même (`smtp` pour le dépôt, `managesieve` pour ManageSieve) est contrôlé par
/// `lyxal_auth` contre ceux choisis à la création du mot de passe, avant toute session ; l'hôte
/// traduit ce refus en [`LoginRefusal::Forbidden`].
pub fn required_permission(protocol: MailProtocol) -> Option<&'static str> {
    match protocol {
        MailProtocol::Submission => Some(SEND_PERMISSION),
        MailProtocol::Imap | MailProtocol::Pop3 | MailProtocol::ManageSieve => {
            Some(MAILBOX_PERMISSION)
        }
        MailProtocol::Smtp => None,
    }
}

/// Tentative d'authentification présentée par une session.
#[derive(Debug)]
pub struct LoginAttempt {
    /// Identifiant (adresse de connexion du compte) et mot de passe d'application ; le mot de
    /// passe est effacé à la libération et masqué dans le `Debug`.
    pub credentials: Credentials,
    /// Adresse IP réelle du client (après PROXY).
    pub client: IpAddr,
    /// Protocole de la session : donne la permission exigée.
    pub protocol: MailProtocol,
    /// Nom du logiciel (commande `ID` d'IMAP), 64 caractères au plus, sans caractère de
    /// contrôle ; journal des connexions de `lyxal_auth`.
    pub client_name: Option<String>,
}

/// Texte rendu quand le nœud n'a plus de place ([`LoginRefusal::Full`]).
pub(crate) const TOO_MANY_SESSIONS: &str =
    "Too many open sessions on this server, try again later.";

/// Refus d'une authentification. Aucune donnée du client n'y figure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LoginRefusal {
    /// Identifiant ou mot de passe faux, révoqué ou expiré.
    Invalid,
    /// Mot de passe juste, mais accès refusé : protocole non permis au mot de passe, ou
    /// permission du protocole absente (aucun détail rendu au client : même réponse
    /// qu'[`Self::Invalid`], mesures séparées).
    Forbidden,
    /// Adresse du client bloquée par `lyxal_auth` après trop d'échecs (fermeture).
    Locked,
    /// Base ou service de clés indisponible (à réessayer).
    Unavailable,
    /// Le nœud n'a plus de place pour la session d'une personne (à réessayer).
    Full,
}

impl LoginRefusal {
    /// Nom du motif (mesures, journal).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Invalid => "invalid",
            Self::Forbidden => "forbidden",
            Self::Locked => "locked",
            Self::Unavailable => "unavailable",
            Self::Full => "full",
        }
    }
}

/// Vérification des mots de passe d'application, fournie par l'hôte (service de `lyxal_auth`).
#[async_trait]
pub trait MailAuthenticator: Send + Sync {
    /// Vérifie une tentative ; rend l'utilisateur authentifié, avec la permission du protocole
    /// de la tentative ([`required_permission`]), sinon [`LoginRefusal::Forbidden`].
    async fn authenticate(&self, attempt: LoginAttempt) -> Result<Box<dyn MailUser>, LoginRefusal>;
}

/// Utilisateur authentifié d'une session.
#[async_trait]
pub trait MailUser: Send + Sync {
    /// Store au nom de l'utilisateur (client SurrealDB authentifié par son jeton d'accès) ; le
    /// jeton est renouvelé quand il expire pendant la session (droits recalculés par la base).
    /// Session révoquée ou expirée : [`LoginRefusal::Invalid`] ; permission retirée :
    /// [`LoginRefusal::Forbidden`].
    async fn store(&mut self) -> Result<MailStore, LoginRefusal>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_protocol_names_its_permission() {
        assert_eq!(
            required_permission(MailProtocol::Submission),
            Some("mail.send")
        );
        assert_eq!(
            required_permission(MailProtocol::Imap),
            Some("mail.mailbox.access")
        );
        assert_eq!(
            required_permission(MailProtocol::Pop3),
            Some("mail.mailbox.access")
        );
        assert_eq!(
            required_permission(MailProtocol::ManageSieve),
            Some("mail.mailbox.access")
        );
        assert_eq!(required_permission(MailProtocol::Smtp), None);
        assert_eq!(LoginRefusal::Locked.as_str(), "locked");
    }
}
