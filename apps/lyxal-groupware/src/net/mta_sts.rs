// SPDX-License-Identifier: AGPL-3.0-only

//! Écoute HTTPS des politiques MTA-STS de nos domaines (plan du lot 7 de `lyxal_mail`, §5.4,
//! sous-lot 7b) : sockets liées au démarrage avant toute installation, servies par le worker
//! supervisé `lyxal_mail:mail.mta_sts` ; en-tête PROXY exigé depuis `[mta_sts] proxy_networks`
//! (jamais lu ailleurs), TLS sur le magasin `[tls]` sans ALPN, puis la pile HTTP de l'hôte
//! (`lyxal_host::http::serve_connection`). **Une seule route**, `GET /.well-known/mta-sts.txt` :
//! le nom demandé (`Host`) doit être celui de la poignée de main (SNI) et commencer par
//! `mta-sts.`, sinon `404` ; politique rendue par `fn::mail_sts_policy_serve` (session système),
//! gardée 60 s en mémoire ; domaine inconnu, désactivé ou en mode `none` : `404`. Aucun nom ni
//! adresse au journal.

use super::bind::apply_connection_options;
use super::listener::accept_any;
use super::proxy;
use super::tls::ListenerTls;
use crate::config::{GroupwareConfig, TlsMinVersion};
use crate::error::GroupwareError;
use async_trait::async_trait;
use axum::body::Body;
use axum::extract::State;
use axum::http::{header, HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use axum::Router;
use hyper_util::server::graceful::GracefulShutdown;
use lyxal_host::net::{log_network, normalize_ip, IpNetwork};
use lyxal_mail::models::StsServeParams;
use lyxal_mail::{MailError, MailStore};
use lyxal_runtime::worker::{
    LyxalWorker, RestartPolicy, WorkerContext, WorkerCriticality, WorkerDescriptor, WorkerId,
    WorkerRestartBackoff,
};
use lyxal_runtime::{ModuleId, RuntimeError};
use proxy_header::io::ProxiedStream;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

/// Chemin de la politique (RFC 8461 §3.2).
pub const POLICY_PATH: &str = "/.well-known/mta-sts.txt";
/// Durée de vie d'une réponse en mémoire.
const CACHE_TTL: Duration = Duration::from_secs(60);
/// Noms gardés en mémoire au plus (au-delà : mémoire vidée).
const CACHE_ENTRIES: usize = 10_000;
/// Connexions servies en même temps au plus (au-delà : fermées aussitôt).
const MAX_CONNECTIONS: usize = 1_024;
/// Délai d'écriture d'une connexion (client qui ne lit plus).
const WRITE_IDLE: Duration = Duration::from_secs(30);
/// Recul après une erreur d'acceptation.
const ACCEPT_BACKOFF: Duration = Duration::from_millis(50);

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
}

/// État d'une connexion : nom de la poignée de main et politiques.
#[derive(Clone)]
struct Connection {
    sni: Option<String>,
    service: PolicyService,
}

/// Nom en minuscules, sans point final ni port.
fn canonical(name: &str) -> String {
    let name = name.rsplit_once(':').map_or(name, |(host, port)| {
        if port.chars().all(|c| c.is_ascii_digit()) {
            host
        } else {
            name
        }
    });
    name.trim_end_matches('.').to_ascii_lowercase()
}

/// Nom demandé : autorité de l'adresse (HTTP/2), sinon en-tête `Host`.
fn requested_host(uri: &Uri, headers: &HeaderMap) -> Option<String> {
    uri.authority()
        .map(|authority| authority.host().to_string())
        .or_else(|| {
            headers
                .get(header::HOST)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string)
        })
        .map(|host| canonical(&host))
}

fn not_found() -> Response {
    StatusCode::NOT_FOUND.into_response()
}

async fn policy(
    State(connection): State<Connection>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    if method != Method::GET && method != Method::HEAD {
        return not_found();
    }
    let (Some(host), Some(sni)) = (requested_host(&uri, &headers), connection.sni.as_deref())
    else {
        return not_found();
    };
    if host != canonical(sni) || !host.starts_with("mta-sts.") {
        return not_found();
    }
    match connection.service.policy(&host).await {
        Ok(Some(body)) => (
            [(header::CONTENT_TYPE, "text/plain")],
            Body::from(body.to_string()),
        )
            .into_response(),
        Ok(None) => not_found(),
        Err(error) => {
            tracing::warn!(code = %error.code(), "politique MTA-STS illisible");
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
    }
}

/// Routeur d'une connexion dont la poignée de main a nommé `sni`.
pub fn router(service: PolicyService, sni: Option<String>) -> Router {
    Router::new()
        .route(POLICY_PATH, any(policy))
        .fallback(|| async { not_found() })
        .with_state(Connection { sni, service })
}

/// Lie les adresses de `[mta_sts]` (aucune si l'écoute est coupée). Une adresse indisponible
/// arrête le démarrage.
pub fn bind(config: &GroupwareConfig) -> Result<Vec<TcpListener>, GroupwareError> {
    if !config.mta_sts.enabled {
        return Ok(Vec::new());
    }
    config
        .mta_sts
        .bind
        .iter()
        .map(|address| super::bind::bind_one(*address, &config.mta_sts.bind))
        .collect()
}

/// Worker `lyxal_mail:mail.mta_sts` de l'écoute.
pub struct MtaStsWorker {
    descriptor: WorkerDescriptor,
    sockets: Vec<TcpListener>,
    drain: Duration,
    connections: Arc<Connections>,
}

/// Ce que chaque connexion utilise : TLS, réseaux des répartiteurs, politiques.
struct Connections {
    tls: ListenerTls,
    proxy_networks: Vec<IpNetwork>,
    proxy_timeout: Duration,
    service: PolicyService,
}

impl MtaStsWorker {
    /// Worker des sockets `sockets` (liées par [`bind`]), certificats `store` de l'hôte.
    pub fn new(
        config: &GroupwareConfig,
        sockets: Vec<TcpListener>,
        store: Arc<lyxal_crypto::TlsCertificateStore>,
        service: PolicyService,
    ) -> Result<Self, GroupwareError> {
        let module = ModuleId::new(lyxal_mail::MODULE_ID);
        let name = "mail.mta_sts";
        let drain = config.drain();
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description("Écoute HTTPS des politiques MTA-STS")
            .with_criticality(WorkerCriticality::Required)
            .with_restart_policy(RestartPolicy::OnFailure {
                max_retries: 5,
                backoff: WorkerRestartBackoff::default(),
            })
            .with_shutdown_timeout(drain + Duration::from_secs(5));
        Ok(Self {
            descriptor,
            sockets,
            drain,
            connections: Arc::new(Connections {
                // Aucun ALPN : HTTP/1.1, seul protocole d'un expéditeur MTA-STS
                tls: ListenerTls::new(
                    store,
                    "mta_sts",
                    &[],
                    TlsMinVersion::Tls12,
                    config.handshake_timeout(),
                )?,
                proxy_networks: config.mta_sts.proxy_networks.clone(),
                proxy_timeout: config.proxy_header_timeout(),
                service,
            }),
        })
    }

    /// Adresses effectivement liées.
    pub fn local_addrs(&self) -> Vec<SocketAddr> {
        self.sockets
            .iter()
            .filter_map(|socket| socket.local_addr().ok())
            .collect()
    }
}

impl Connections {
    /// Une connexion : PROXY depuis les réseaux déclarés, TLS, puis HTTP.
    async fn serve(
        &self,
        stream: TcpStream,
        peer: SocketAddr,
        watcher: hyper_util::server::graceful::Watcher,
    ) {
        apply_connection_options(&stream);
        let peer = SocketAddr::new(normalize_ip(peer.ip()), peer.port());
        let (stream, remote) = if self.proxy_networks.iter().any(|n| n.contains(peer.ip())) {
            match proxy::read_header(stream, self.proxy_timeout).await {
                Ok((stream, Some(addresses))) => (stream, addresses.remote),
                Ok((stream, None)) => (stream, peer),
                Err(error) => {
                    tracing::info!(network = %log_network(peer.ip()), %error, "MTA-STS : en-tête PROXY refusé");
                    return;
                }
            }
        } else {
            (ProxiedStream::unproxied(stream), peer)
        };
        let (stream, info) = match self.tls.accept(stream).await {
            Ok(accepted) => accepted,
            Err(error) => {
                tracing::debug!(network = %log_network(remote.ip()), %error, "MTA-STS : poignée de main TLS en échec");
                return;
            }
        };
        let router = router(self.service.clone(), info.server_name);
        lyxal_host::http::serve_connection(stream, remote, router, WRITE_IDLE, watcher).await;
    }
}

#[async_trait]
impl LyxalWorker for MtaStsWorker {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        if self.sockets.is_empty() {
            return Err(RuntimeError::WorkerFailed {
                worker: self.descriptor.id.to_string(),
                message: "écoute MTA-STS sans socket".into(),
            });
        }
        tracing::info!(
            addresses = ?self.local_addrs(),
            "écoute MTA-STS démarrée"
        );
        let graceful = GracefulShutdown::new();
        let places = Arc::new(Semaphore::new(MAX_CONNECTIONS));
        let mut connections = JoinSet::new();
        let mut next = 0;
        loop {
            tokio::select! {
                biased;
                () = ctx.cancellation.cancelled() => break,
                Some(_) = connections.join_next(), if !connections.is_empty() => {}
                (index, accepted) = accept_any(&self.sockets, next) => match accepted {
                    Ok((stream, peer)) => {
                        next = (index + 1) % self.sockets.len();
                        let Ok(place) = places.clone().try_acquire_owned() else {
                            drop(stream);
                            continue;
                        };
                        let watcher = graceful.watcher();
                        let shared = self.connections.clone();
                        connections.spawn(async move {
                            shared.serve(stream, peer, watcher).await;
                            drop(place);
                        });
                    }
                    Err(error) => {
                        tracing::debug!(%error, "MTA-STS : erreur d'acceptation");
                        tokio::time::sleep(ACCEPT_BACKOFF).await;
                    }
                }
            }
        }
        // Arrêt : plus aucune acceptation (sockets gardées pour un redémarrage du worker),
        // requêtes en cours terminées dans le délai, puis connexions abandonnées
        if tokio::time::timeout(self.drain, graceful.shutdown())
            .await
            .is_err()
        {
            tracing::warn!("arrêt : requêtes MTA-STS interrompues au délai de drainage");
        }
        connections.shutdown().await;
        tracing::info!("écoute MTA-STS arrêtée");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::canonical;

    #[test]
    fn names_are_compared_without_port_case_or_final_dot() {
        assert_eq!(canonical("MTA-STS.Exemple.FR."), "mta-sts.exemple.fr");
        assert_eq!(canonical("mta-sts.exemple.fr:443"), "mta-sts.exemple.fr");
        assert_eq!(canonical("mta-sts.exemple.fr"), "mta-sts.exemple.fr");
    }
}
