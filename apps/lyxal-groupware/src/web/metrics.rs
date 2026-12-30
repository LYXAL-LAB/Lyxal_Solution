// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures et journal des requêtes d'un site : méthode, **modèle** de route, statut, durée et tailles.
//! Jamais l'adresse, le nom, l'identifiant ni l'adresse IP.

use super::body::Cut;
use axum::http::Method;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

/// Nom d'une méthode connue ; toute autre est `OTHER` (nombre de mesures borné).
fn method_name(method: &Method) -> &'static str {
    const KNOWN: [&str; 16] = [
        "OPTIONS",
        "PROPFIND",
        "REPORT",
        "GET",
        "HEAD",
        "PUT",
        "DELETE",
        "POST",
        "PROPPATCH",
        "MKCOL",
        "MKCALENDAR",
        "COPY",
        "MOVE",
        "ACL",
        "LOCK",
        "UNLOCK",
    ];
    KNOWN
        .into_iter()
        .find(|known| *known == method.as_str())
        .unwrap_or("OTHER")
}

#[derive(Default)]
struct Requests {
    count: u64,
    micros: u64,
}

#[derive(Default)]
struct Counters {
    /// Par méthode, route et statut ; statut `0` : client parti avant la réponse.
    requests: BTreeMap<(&'static str, &'static str, u16), Requests>,
    /// Connexions par issue, limites atteintes, octets.
    events: BTreeMap<&'static str, u64>,
}

/// Mesures d'un site du nœud.
pub(crate) struct WebMetrics {
    /// Nom du site au journal.
    site: &'static str,
    /// Code d'une réponse coupée.
    unavailable: &'static str,
    counters: Mutex<Counters>,
}

impl WebMetrics {
    /// Mesures du site `site`, dont une panne porte le code `unavailable`.
    pub(crate) fn new(site: &'static str, unavailable: &'static str) -> Self {
        Self {
            site,
            unavailable,
            counters: Mutex::default(),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Counters> {
        self.counters.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn count(&self, event: &'static str, n: u64) {
        let mut counters = self.lock();
        *counters.events.entry(event).or_default() += n;
    }

    pub(crate) fn snapshot(&self) -> BTreeMap<String, u64> {
        let counters = self.lock();
        let requests = counters
            .requests
            .iter()
            .flat_map(|((method, route, status), requests)| {
                let name = format!("requests.{method}.{route}.{status}");
                [
                    (format!("{name}.micros"), requests.micros),
                    (name, requests.count),
                ]
            });
        let events = counters
            .events
            .iter()
            .map(|(event, count)| (event.to_string(), *count));
        requests.chain(events).collect()
    }
}

/// Une requête, comptée et écrite au journal à la fin de sa réponse, quelle qu'en soit l'issue.
pub(crate) struct Record {
    metrics: Arc<WebMetrics>,
    method: &'static str,
    started: Instant,
    /// Modèle de l'adresse demandée, jamais l'adresse.
    pub(crate) route: &'static str,
    /// `0` tant qu'aucune réponse n'est choisie.
    pub(crate) status: u16,
    pub(crate) code: Option<&'static str>,
    pub(crate) received: u64,
    pub(crate) sent: u64,
    /// Réponse coupée avant la fin.
    pub(crate) interrupted: bool,
}

impl Record {
    pub(crate) fn new(metrics: Arc<WebMetrics>, method: &Method) -> Self {
        Self {
            metrics,
            method: method_name(method),
            started: Instant::now(),
            route: "other",
            status: 0,
            code: None,
            received: 0,
            sent: 0,
            interrupted: false,
        }
    }

    /// Réponse coupée par cet échec.
    pub(crate) fn fail(&mut self, cut: Cut) {
        self.code = Some(self.metrics.unavailable);
        if cut == Cut::Memory {
            self.metrics.count("limited.memory", 1);
        }
    }
}

impl Drop for Record {
    fn drop(&mut self) {
        let elapsed = self.started.elapsed();
        {
            let mut counters = self.metrics.lock();
            let requests = counters
                .requests
                .entry((self.method, self.route, self.status))
                .or_default();
            requests.count += 1;
            requests.micros += u64::try_from(elapsed.as_micros()).unwrap_or(u64::MAX);
            *counters.events.entry("bytes.received").or_default() += self.received;
            *counters.events.entry("bytes.sent").or_default() += self.sent;
            if self.interrupted {
                *counters.events.entry("interrupted").or_default() += 1;
            }
        }
        macro_rules! log {
            ($level:ident) => {
                tracing::$level!(
                    method = self.method,
                    route = self.route,
                    status = self.status,
                    code = self.code,
                    milliseconds = elapsed.as_millis() as u64,
                    received = self.received,
                    sent = self.sent,
                    interrupted = self.interrupted,
                    "requête {}",
                    self.metrics.site
                )
            };
        }
        match self.status {
            500.. => log!(warn),
            400..=499 => log!(info),
            _ => log!(debug),
        }
    }
}
