// SPDX-License-Identifier: AGPL-3.0-only

//! Une requête à un service push (RFC 8030) : corps chiffré, en-tête VAPID, un seul essai par
//! `lyxal_outbound` (nom résolu et contrôlé à chaque envoi, réseaux internes refusés, aucune
//! redirection).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use lyxal_crypto::{webpush_encrypt, CryptoError};
use lyxal_outbound::auth::vapid;
use lyxal_outbound::header::{HeaderMap, HeaderName, HeaderValue, AUTHORIZATION};
use lyxal_outbound::{Body, BodyRead, Destination, Effect, Failure, HttpSettings, HttpVersion};
use lyxal_outbound::{Method, OutboundError, OutboundRequest, RetryPolicy};
use zeroize::Zeroizing;

use super::services::ServiceId;
use super::vapid::VapidKey;
use super::{PushService, Target};

/// Durée de garde par le service push d'un message non remis, en secondes.
const TTL_SECONDS: u32 = 86_400;
/// Durée d'une requête au plus.
pub(super) const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// Message chiffré pour un appareil.
pub(crate) struct Letter {
    url: Zeroizing<String>,
    body: Vec<u8>,
    /// Réveiller l'appareil tout de suite, plutôt qu'à son prochain réveil.
    prompt: bool,
}

impl Letter {
    /// Chiffre `text` pour l'appareil.
    ///
    /// # Errors
    ///
    /// Clés de l'appareil inutilisables.
    pub(super) fn seal(target: &Target, text: &[u8], prompt: bool) -> Result<Self, CryptoError> {
        Ok(Self {
            url: target.url.clone(),
            body: webpush_encrypt(&target.keys.p256dh, &target.keys.auth, text)?,
            prompt,
        })
    }

    pub(super) fn url(&self) -> &str {
        &self.url
    }
}

/// Réponse d'un service push.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Answer {
    /// Pris en charge.
    Accepted,
    /// L'abonnement n'existe plus.
    Gone,
    /// Refusé, ou adresse interdite.
    Refused,
    /// Trop d'envois : attendre.
    Slow(Option<Duration>),
    /// En panne ou injoignable.
    Down(Option<Duration>),
}

fn classify(status: u16, wait: Option<Duration>) -> Answer {
    match status {
        200..=299 => Answer::Accepted,
        404 | 410 => Answer::Gone,
        429 => Answer::Slow(wait),
        500.. => Answer::Down(wait),
        _ => Answer::Refused,
    }
}

impl PushService {
    /// Réglages du client HTTP.
    pub fn http_settings() -> HttpSettings {
        HttpSettings {
            connect_timeout: Duration::from_secs(5),
            request_timeout: REQUEST_TIMEOUT,
            max_response_bytes: 4_096,
            retry: RetryPolicy::NONE,
            version: HttpVersion::Http1,
            system_proxy: false,
        }
    }

    /// Envoie une fois. Aucune erreur ne dit où.
    pub(super) async fn post(&self, letter: Letter, key: &VapidKey) -> Answer {
        match self.request(letter, key).await {
            Ok(answer) => answer,
            Err(error) => {
                tracing::debug!(failure = ?error.failure, "notification JMAP non remise");
                match error.failure {
                    Failure::Forbidden | Failure::Invalid => Answer::Refused,
                    _ => Answer::Down(None),
                }
            }
        }
    }

    async fn request(&self, letter: Letter, key: &VapidKey) -> Result<Answer, OutboundError> {
        let (_, url) = self.0.services.find(&letter.url)?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let now = now.map_or(0, |now| i64::try_from(now.as_secs()).unwrap_or(0));
        let authorization = vapid::authorization(&key.signing, &url, &self.0.contact, now)?;
        let urgency = if letter.prompt { "normal" } else { "low" };
        let headers = HeaderMap::from_iter([
            (AUTHORIZATION, authorization),
            (
                HeaderName::from_static("content-encoding"),
                HeaderValue::from_static("aes128gcm"),
            ),
            (HeaderName::from_static("ttl"), TTL_SECONDS.into()),
            (
                HeaderName::from_static("urgency"),
                HeaderValue::from_static(urgency),
            ),
        ]);
        let body = Body::bytes(HeaderValue::from_static("application/json"), letter.body);
        let names = self.0.services.names();
        let destination = Destination::UserChosen {
            url: &letter.url,
            hosts: names.rule(),
            allowed_hosts: &[],
        };
        let request = OutboundRequest::new("mail.jmap_push", Method::POST, destination)
            .headers(headers)
            .effect(Effect::Write)
            .body(body)
            .read(BodyRead::Lenient)
            .max_attempts(1);
        let response = self.0.client.send(request).await?;
        Ok(classify(response.status, response.retry_after))
    }

    /// Service d'un message ; `None` : adresse qui n'est plus permise.
    pub(super) fn service_of(&self, letter: &Letter) -> Option<ServiceId> {
        self.0.services.find(letter.url()).ok().map(|(id, _)| id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_status_says_what_to_do_next() {
        let wait = Some(Duration::from_secs(9));
        for (status, answer) in [
            (201, Answer::Accepted),
            (202, Answer::Accepted),
            (301, Answer::Refused),
            (400, Answer::Refused),
            (401, Answer::Refused),
            (403, Answer::Refused),
            (404, Answer::Gone),
            (410, Answer::Gone),
            (413, Answer::Refused),
            (429, Answer::Slow(wait)),
            (500, Answer::Down(wait)),
            (503, Answer::Down(wait)),
        ] {
            assert_eq!(classify(status, wait), answer, "{status}");
        }
    }
}
