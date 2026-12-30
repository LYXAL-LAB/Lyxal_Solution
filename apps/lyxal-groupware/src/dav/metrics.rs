// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures et journal des requêtes DAV : méthode, **modèle** de route, statut, durée et tailles.
//! Jamais l'adresse, le nom, l'identifiant ni l'adresse IP.

use crate::error::DAV_UNAVAILABLE;
use axum::http::Method;
use lyxal_dav::webdav::DavFailure;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

/// Modèle de l'adresse demandée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Route {
    /// `/.well-known/caldav` et `/.well-known/carddav`.
    WellKnown,
    /// `/dav/`.
    Root,
    /// Personne.
    Principal,
    /// Dossier personnel d'un service.
    Home,
    /// Agenda ou carnet.
    Collection,
    /// Ce qu'il contient.
    Object,
    /// Fichier remis à importer.
    Import,
    /// Suivi d'un import.
    ImportStatus,
    /// Toute autre adresse, ou requête refusée avant de la lire.
    Other,
}

impl Route {
    fn as_str(self) -> &'static str {
        match self {
            Self::WellKnown => "well_known",
            Self::Root => "root",
            Self::Principal => "principal",
            Self::Home => "home",
            Self::Collection => "collection",
            Self::Object => "object",
            Self::Import => "import",
            Self::ImportStatus => "import_status",
            Self::Other => "other",
        }
    }
}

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
    requests: BTreeMap<(&'static str, Route, u16), Requests>,
    /// Connexions par issue, limites atteintes, octets.
    events: BTreeMap<&'static str, u64>,
}

/// Mesures DAV du nœud.
#[derive(Default)]
pub(super) struct DavMetrics(Mutex<Counters>);

impl DavMetrics {
    pub(super) fn count(&self, event: &'static str, n: u64) {
        let mut counters = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        *counters.events.entry(event).or_default() += n;
    }

    pub(super) fn snapshot(&self) -> BTreeMap<String, u64> {
        let counters = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let requests = counters
            .requests
            .iter()
            .flat_map(|((method, route, status), requests)| {
                let name = format!("requests.{method}.{}.{status}", route.as_str());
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
pub(super) struct Record {
    metrics: Arc<DavMetrics>,
    method: &'static str,
    started: Instant,
    pub(super) route: Route,
    /// `0` tant qu'aucune réponse n'est choisie.
    pub(super) status: u16,
    pub(super) code: Option<&'static str>,
    pub(super) received: u64,
    pub(super) sent: u64,
    /// Réponse coupée avant la fin.
    pub(super) interrupted: bool,
}

impl Record {
    pub(super) fn new(metrics: Arc<DavMetrics>, method: &Method) -> Self {
        Self {
            metrics,
            method: method_name(method),
            started: Instant::now(),
            route: Route::Other,
            status: 0,
            code: None,
            received: 0,
            sent: 0,
            interrupted: false,
        }
    }

    /// Réponse coupée par cet échec.
    pub(super) fn fail(&mut self, failure: DavFailure) {
        self.code = Some(DAV_UNAVAILABLE.code);
        if failure == DavFailure::Memory {
            self.metrics.count("limited.memory", 1);
        }
    }
}

impl Drop for Record {
    fn drop(&mut self) {
        let elapsed = self.started.elapsed();
        {
            let mut counters = self
                .metrics
                .0
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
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
                    route = self.route.as_str(),
                    status = self.status,
                    code = self.code,
                    milliseconds = elapsed.as_millis() as u64,
                    received = self.received,
                    sent = self.sent,
                    interrupted = self.interrupted,
                    "requête DAV"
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
