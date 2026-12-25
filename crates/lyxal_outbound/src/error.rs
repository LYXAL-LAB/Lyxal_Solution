//! Erreurs d'un appel sortant, **sans code** (décision L4) : chaque module traduit la classe en
//! son propre code (`NOTIFICATION_*`, `INFRA_*`, `CONNECT_*`). Le détail est court, sans secret
//! ni adresse (au plus l'étape en échec).

use std::fmt;

/// Classe d'un échec : elle décide de la reprise et de la traduction par le module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorClass {
    /// Échec passager : réseau, délai, réponse interrompue, `5xx`.
    Transient,
    /// Débit dépassé (`429`).
    RateLimited,
    /// Authentification refusée (`401`, `403`) ou identifiants inutilisables.
    Auth,
    /// Refus définitif (autre `4xx`, redirection jamais suivie), ou réponse illisible.
    Permanent,
    /// Destination refusée (régime de destination, SSRF) : rien n'est parti.
    Forbidden,
    /// Requête impossible à construire : rien n'est parti.
    Invalid,
    /// Réponse plus grande que la limite.
    TooLarge,
    /// Arrêt demandé par le jeton d'annulation.
    Cancelled,
}

impl ErrorClass {
    /// Classe d'un statut HTTP hors `2xx` : `429` débit, `401` et `403` authentification, `5xx`
    /// passager, tout le reste (autre `4xx`, `3xx` jamais suivi) définitif.
    pub fn of_status(status: u16) -> Self {
        match status {
            429 => Self::RateLimited,
            401 | 403 => Self::Auth,
            500..=599 => Self::Transient,
            _ => Self::Permanent,
        }
    }

    /// Une nouvelle tentative peut réussir sans intervention humaine.
    pub fn is_retryable(self) -> bool {
        matches!(self, Self::Transient | Self::RateLimited)
    }
}

/// Étape en échec d'un appel qui n'a pas reçu de réponse complète.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Failure {
    /// Destination refusée avant toute résolution ou connexion.
    Forbidden,
    /// Requête impossible à construire (adresse, en-tête, corps, client).
    Invalid,
    /// Identifiants inutilisables (en-tête impossible, signature impossible).
    Credentials,
    /// Nom introuvable ou résolution trop longue.
    Resolve,
    /// Connexion impossible : rien n'est parti.
    Connect,
    /// Délai dépassé après l'envoi.
    Timeout,
    /// Échange ou réponse interrompu.
    Interrupted,
    /// Réponse plus grande que la limite.
    TooLarge,
    /// Réponse reçue en entier mais illisible : encodage de contenu inconnu, flux compressé
    /// abîmé.
    Unreadable,
    /// Arrêt demandé par le jeton d'annulation.
    Cancelled,
}

/// Échec d'un appel sortant. Un statut HTTP reçu n'est **pas** une erreur : la réponse est
/// rendue à l'appelant, qui la lit (`OutboundResponse::class`).
#[derive(Clone, PartialEq, Eq, thiserror::Error)]
#[error("{detail}")]
pub struct OutboundError {
    /// Étape en échec.
    pub failure: Failure,
    /// Statut HTTP déjà reçu (réponse trop grande, interrompue ou illisible).
    pub status: Option<u16>,
    /// Écriture partie dont l'issue est inconnue (délai, coupure, réponse illisible) : elle a pu
    /// être appliquée, elle n'est jamais rejouée.
    pub outcome_unknown: bool,
    /// Détail court, sans secret ni adresse.
    pub detail: &'static str,
}

impl fmt::Debug for OutboundError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OutboundError")
            .field("failure", &self.failure)
            .field("status", &self.status)
            .field("outcome_unknown", &self.outcome_unknown)
            .field("detail", &self.detail)
            .finish()
    }
}

impl OutboundError {
    /// Erreur de l'étape `failure`, issue certaine.
    pub fn new(failure: Failure, detail: &'static str) -> Self {
        Self {
            failure,
            status: None,
            outcome_unknown: false,
            detail,
        }
    }

    /// Destination refusée.
    pub fn forbidden(detail: &'static str) -> Self {
        Self::new(Failure::Forbidden, detail)
    }

    /// Requête impossible à construire.
    pub fn invalid(detail: &'static str) -> Self {
        Self::new(Failure::Invalid, detail)
    }

    /// Identifiants inutilisables.
    pub fn credentials(detail: &'static str) -> Self {
        Self::new(Failure::Credentials, detail)
    }

    /// Arrêt demandé.
    pub fn cancelled() -> Self {
        Self::new(Failure::Cancelled, "arrêt demandé")
    }

    /// Classe de l'échec.
    pub fn class(&self) -> ErrorClass {
        match self.failure {
            Failure::Forbidden => ErrorClass::Forbidden,
            Failure::Invalid => ErrorClass::Invalid,
            Failure::Credentials => ErrorClass::Auth,
            Failure::Resolve | Failure::Connect | Failure::Timeout | Failure::Interrupted => {
                ErrorClass::Transient
            }
            Failure::TooLarge => ErrorClass::TooLarge,
            Failure::Unreadable => ErrorClass::Permanent,
            Failure::Cancelled => ErrorClass::Cancelled,
        }
    }

    /// Rien n'est parti : la requête peut être refaite sans risque de double effet.
    pub fn is_unsent(&self) -> bool {
        matches!(
            self.failure,
            Failure::Forbidden
                | Failure::Invalid
                | Failure::Credentials
                | Failure::Resolve
                | Failure::Connect
        ) || (self.failure == Failure::Cancelled && !self.outcome_unknown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_are_classified() {
        assert_eq!(ErrorClass::of_status(429), ErrorClass::RateLimited);
        for status in [401, 403] {
            assert_eq!(ErrorClass::of_status(status), ErrorClass::Auth);
        }
        for status in [500, 502, 503, 599] {
            assert_eq!(ErrorClass::of_status(status), ErrorClass::Transient);
        }
        for status in [301, 302, 400, 404, 409, 413, 422] {
            assert_eq!(ErrorClass::of_status(status), ErrorClass::Permanent);
        }
        assert!(ErrorClass::RateLimited.is_retryable());
        assert!(!ErrorClass::Auth.is_retryable());
    }

    #[test]
    fn errors_say_whether_anything_left() {
        assert!(OutboundError::new(Failure::Connect, "x").is_unsent());
        assert!(!OutboundError::new(Failure::Timeout, "x").is_unsent());
        assert_eq!(OutboundError::credentials("x").class(), ErrorClass::Auth);
    }
}
