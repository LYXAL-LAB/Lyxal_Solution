//! Réglages d'un client sortant et règles de reprise (décision L6, règles I17 de `lyxal_infra`).

use std::time::Duration;

/// Plafond absolu de la taille d'une réponse lue (au-delà : lecture en flux vers
/// `lyxal_storage`, hors V1).
pub const MAX_RESPONSE_BYTES_LIMIT: usize = 32 * 1024 * 1024;

/// Version de HTTP d'un client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpVersion {
    /// HTTP/1.1 seulement (aucun ALPN annoncé).
    Http1,
    /// HTTP/2 si le serveur l'accepte (ALPN `h2`, `http/1.1`), sinon HTTP/1.1.
    Auto,
    /// HTTP/2 seulement (ALPN `h2` ; sans chiffrement sur la boucle locale des essais :
    /// connaissance préalable). APNs.
    Http2Only,
}

/// Reprises d'un appel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// Essais au plus (le premier compris ; 1 : aucune reprise).
    pub attempts: u32,
    /// Premier recul.
    pub base_delay: Duration,
    /// Plafond du recul.
    pub max_delay: Duration,
    /// Plafond de l'attente demandée par `Retry-After`.
    pub max_retry_after: Duration,
}

impl Default for RetryPolicy {
    /// Trois essais, recul de 1 s plafonné à 30 s, `Retry-After` respecté jusqu'à 60 s.
    fn default() -> Self {
        Self {
            attempts: 3,
            base_delay: Duration::from_secs(1),
            max_delay: Duration::from_secs(30),
            max_retry_after: Duration::from_secs(60),
        }
    }
}

impl RetryPolicy {
    /// Aucune reprise par le client (l'appelant reprend lui-même, par exemple par sa file).
    pub const NONE: Self = Self {
        attempts: 1,
        base_delay: Duration::from_secs(1),
        max_delay: Duration::from_secs(30),
        max_retry_after: Duration::from_secs(60),
    };

    /// Recul à gigue complète avant l'essai `attempt + 1` (`attempt` à partir de 1) : tiré entre
    /// zéro et `min(max_delay, base_delay × 2^(attempt-1))`.
    pub fn backoff(&self, attempt: u32) -> Duration {
        let factor = 2u32.saturating_pow(attempt.saturating_sub(1));
        let ceiling = self.base_delay.saturating_mul(factor).min(self.max_delay);
        let millis = u64::try_from(ceiling.as_millis()).unwrap_or(u64::MAX);
        Duration::from_millis(fastrand::u64(0..=millis))
    }

    /// Attente avant de reprendre : `Retry-After` reçu, borné, sinon recul.
    pub fn wait(&self, retry_after: Option<Duration>, attempt: u32) -> Duration {
        match retry_after {
            Some(wait) => wait.min(self.max_retry_after),
            None => self.backoff(attempt),
        }
    }
}

/// Réglages d'un client sortant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpSettings {
    /// Délai de connexion.
    pub connect_timeout: Duration,
    /// Délai d'une requête (connexion, envoi, réponse).
    pub request_timeout: Duration,
    /// Taille maximale d'une réponse lue (plafonnée à [`MAX_RESPONSE_BYTES_LIMIT`]).
    pub max_response_bytes: usize,
    /// Reprises.
    pub retry: RetryPolicy,
    /// Version de HTTP.
    pub version: HttpVersion,
    /// Adresses fixes de production : passer par le mandataire du système (`HTTPS_PROXY`) s'il
    /// est réglé. Jamais pour la boucle locale, ni pour une destination déclarée ou choisie
    /// (connexion à l'adresse vérifiée).
    pub system_proxy: bool,
}

impl Default for HttpSettings {
    /// Connexion 10 s, requête 30 s, réponse de 4 Mio au plus, reprises par défaut, HTTP/1.1,
    /// sans mandataire.
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(10),
            request_timeout: Duration::from_secs(30),
            max_response_bytes: 4 * 1024 * 1024,
            retry: RetryPolicy::default(),
            version: HttpVersion::Http1,
            system_proxy: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_after_is_bounded() {
        let policy = RetryPolicy::default();
        assert_eq!(
            policy.wait(Some(Duration::from_secs(600)), 1),
            Duration::from_secs(60)
        );
        assert_eq!(
            policy.wait(Some(Duration::from_secs(5)), 1),
            Duration::from_secs(5)
        );
    }

    #[test]
    fn backoff_is_full_jitter_and_capped() {
        let policy = RetryPolicy::default();
        for attempt in 1..=10 {
            let ceiling = Duration::from_secs(1)
                .saturating_mul(2u32.saturating_pow(attempt - 1))
                .min(Duration::from_secs(30));
            for _ in 0..50 {
                assert!(policy.backoff(attempt) <= ceiling);
            }
        }
    }
}
