// SPDX-License-Identifier: AGPL-3.0-only

//! Flux EventSource (RFC 8620 §7.3) : une réponse sans fin, un événement `state` par changement.

use super::error::JmapError;
use super::push::{Cause, Opened, Place};
use super::{query_value, JmapSite};
use crate::web::body::{Cut, Rest};
use crate::web::metrics::WebMetrics;
use axum::body::Bytes;
use axum::http::{HeaderMap, Uri};
use futures::StreamExt;
use lyxal_jmap::push::{ping_event, state_event, EventSourceParameters};
use lyxal_mail::jmap::push::{Follower, PushEvent};
use lyxal_mail::net::AccountGuard;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

/// Sans signe de vie demandé, un commentaire vérifie quand même que le client est là.
const COMMENT_EVERY: Duration = Duration::from_secs(60);
/// Attente avant de se reconnecter, donnée au client, en millisecondes : tirée au hasard, pour
/// étaler le retour de tous les clients après un arrêt du nœud. Dite à l'arrêt seulement : `meli`
/// se reconnecte dès qu'il lit `retry`.
const RECONNECT_MILLIS: std::ops::RangeInclusive<u64> = 1_000..=15_000;

struct Events {
    follower: Follower,
    place: Place,
    close_after_state: bool,
    /// Secondes entre deux signes de vie, si le client en veut.
    ping: Option<u64>,
    beat: Instant,
    /// Rien ne suit.
    finished: bool,
    stop: CancellationToken,
    metrics: Arc<WebMetrics>,
}

/// Paramètres d'une adresse de flux.
pub(super) fn parameters(uri: &Uri) -> Result<EventSourceParameters, JmapError> {
    let query = uri.query().unwrap_or_default();
    let read = |name| query_value(query, name);
    let parameters =
        (|| EventSourceParameters::parse(&read("types")?, &read("closeafter")?, &read("ping")?))();
    parameters.ok_or(JmapError::Broken)
}

impl JmapSite {
    /// Début du flux, sa suite et la place du compte.
    pub(super) fn events(
        &self,
        opened: Opened,
        parameters: EventSourceParameters,
        headers: &HeaderMap,
        stop: CancellationToken,
    ) -> (Bytes, Rest, AccountGuard) {
        let mut follower = opened.follower;
        // Un identifiant illisible ne correspond à rien : tout est annoncé
        let known = headers
            .get("last-event-id")
            .filter(|known| !known.is_empty())
            .map(|known| known.to_str().unwrap_or("?"));
        // Position de départ : un client coupé avant le premier changement la redonne
        let first = match follower.enable(parameters.types, known) {
            Some(id) => format!("id: {id}\n\n"),
            None => ":\n\n".to_owned(),
        };
        let mut events = Events {
            follower,
            place: opened.place,
            close_after_state: parameters.close_after_state,
            ping: parameters.ping,
            beat: Instant::now(),
            finished: false,
            stop,
            metrics: self.metrics.clone(),
        };
        events.beat += events.interval();
        let rest = futures::stream::unfold(events, |mut events| async move {
            let text = events.next().await?;
            Some((text, events))
        });
        (first.into(), rest.boxed(), opened.guard)
    }
}

impl Events {
    fn interval(&self) -> Duration {
        self.ping.map_or(COMMENT_EVERY, Duration::from_secs)
    }

    /// Texte suivant ; `None` à la fin du flux.
    async fn next(&mut self) -> Option<Result<Bytes, Cut>> {
        if self.finished {
            return None;
        }
        let text = loop {
            tokio::select! {
                () = self.stop.cancelled() => {
                    self.place.end(Cause::Stopped);
                    self.finished = true;
                    break format!("retry: {}\n\n", fastrand::u64(RECONNECT_MILLIS));
                }
                event = self.follower.next() => match event {
                    PushEvent::Changed { change, id, waited } => {
                        let Ok(text) = state_event(&change, &id) else {
                            tracing::error!("JMAP : événement de changement non écrit");
                            return Some(Err(Cut::Failed));
                        };
                        JmapSite::told(&self.metrics, waited);
                        if self.close_after_state {
                            self.finished = true;
                            self.place.end(Cause::Finished);
                        }
                        break text;
                    }
                    PushEvent::Confirmed | PushEvent::Unconfirmed => {}
                    PushEvent::End(end) => {
                        self.place.end(end.into());
                        return None;
                    }
                },
                () = tokio::time::sleep_until(self.beat) => {
                    break self.ping.map_or_else(|| ":\n\n".to_owned(), ping_event);
                }
            }
        };
        self.beat = Instant::now() + self.interval();
        Some(Ok(text.into()))
    }
}
