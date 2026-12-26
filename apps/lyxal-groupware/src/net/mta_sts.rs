// SPDX-License-Identifier: AGPL-3.0-only

//! Politiques MTA-STS de nos domaines (plan du lot 7 de `lyxal_mail`, §5.4, sous-lot 7b), site
//! de l'écoute HTTPS de l'hôte (`super::https`) pour les noms `mta-sts.<domaine>`. **Une seule
//! route**, `GET /.well-known/mta-sts.txt` : politique rendue par `fn::mail_sts_policy_serve`
//! (session système), gardée 60 s en mémoire ; domaine inconnu, désactivé ou en mode `none` :
//! `404`. Aucun nom ni adresse au journal.

use axum::body::Body;
use axum::http::{header, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use lyxal_mail::models::StsServeParams;
use lyxal_mail::{MailError, MailStore};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Chemin de la politique (RFC 8461 §3.2).
pub const POLICY_PATH: &str = "/.well-known/mta-sts.txt";
/// Durée de vie d'une réponse en mémoire.
const CACHE_TTL: Duration = Duration::from_secs(60);
/// Noms gardés en mémoire au plus (au-delà : mémoire vidée).
const CACHE_ENTRIES: usize = 10_000;

/// Politique rendue pour un nom : texte, ou `None` (rien de publié : `404`).
type Answer = Option<Arc<str>>;

/// Politiques servies : session système, MX publiés, mémoire de 60 s.
#[derive(Clone)]
pub struct PolicyService {
    store: MailStore,
    mx: Vec<String>,
    cache: Arc<Mutex<HashMap<String, (Instant, Answer)>>>,
}

impl PolicyService {
    /// Service de `store` ; `mx` : MX publiés (`[dns.publish] mx_hosts`, sinon `smtp.hostname`).
    pub fn new(store: MailStore, mx: Vec<String>) -> Self {
        Self {
            store,
            mx,
            cache: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Politique de `host` (`mta-sts.<domaine>`, en minuscules) ; `Err` : base en panne.
    pub async fn policy(&self, host: &str) -> Result<Answer, MailError> {
        if let Some((until, answer)) = self
            .cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(host)
        {
            if *until > Instant::now() {
                return Ok(answer.clone());
            }
        }
        let answer = match self
            .store
            .sts_policy_serve(StsServeParams {
                host: host.to_string(),
                mx: self.mx.clone(),
            })
            .await
        {
            Ok(served) => Some(Arc::from(served.body.as_str())),
            Err(error) => {
                let error = MailError::from(error);
                if error.code() != "MAIL_STS_NOT_PUBLISHED" {
                    return Err(error);
                }
                None
            }
        };
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        if cache.len() >= CACHE_ENTRIES {
            cache.clear();
        }
        cache.insert(
            host.to_string(),
            (Instant::now() + CACHE_TTL, answer.clone()),
        );
        Ok(answer)
    }

    /// Réponse à une requête pour `host` (nom contrôlé par l'écoute).
    pub(super) async fn respond(&self, method: &Method, path: &str, host: &str) -> Response {
        if path != POLICY_PATH || !matches!(*method, Method::GET | Method::HEAD) {
            return StatusCode::NOT_FOUND.into_response();
        }
        match self.policy(host).await {
            Ok(Some(body)) => (
                [(header::CONTENT_TYPE, "text/plain")],
                Body::from(body.to_string()),
            )
                .into_response(),
            Ok(None) => StatusCode::NOT_FOUND.into_response(),
            Err(error) => {
                tracing::warn!(code = %error.code(), "politique MTA-STS illisible");
                StatusCode::SERVICE_UNAVAILABLE.into_response()
            }
        }
    }
}
