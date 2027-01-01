// SPDX-License-Identifier: AGPL-3.0-only

//! Écoute HTTPS de l'hôte (README, §4 duodecies) : **un** worker supervisé
//! (`lyxal_mail:mail.https`, `Required`) pour les adresses de `[mta_sts]`, `[dav]` et `[jmap]`, liées
//! au démarrage avant toute installation. Une adresse commune à plusieurs sections n'est liée qu'une
//! fois (AG15).
//!
//! Une connexion suit le chemin des écoutes de courrier (`super::accept`) : en-tête PROXY exigé
//! depuis les réseaux déclarés, listes, limites par réseau, budget mémoire, puis TLS et la pile
//! HTTP de l'hôte (`lyxal_host::http::serve_connection`).
//!
//! Chaque **requête** choisit ensuite son site par le nom demandé, qui doit être celui de la
//! poignée de main (SNI). La règle est contrôlée à chaque requête et non une fois par connexion :
//! en HTTP/2, une connexion peut en porter pour plusieurs noms. Nom absent, répété, différent
//! entre l'adresse et `Host`, différent du SNI ou inconnu : `404`, sans dire lequel. DAV et JMAP
//! peuvent partager un nom : les adresses de JMAP (`crate::jmap::serves`) les départagent.
//!
//! Les adresses `dav.redirect_bind` sont en HTTP clair : elles renvoient vers HTTPS et ne lisent
//! jamais un mot de passe.

use super::accept::Admission;
use super::bind::{apply_connection_options, bind_one};
use super::listener::{accept_any, is_transient};
use super::metrics::{ListenerMetrics, ListenerSnapshot, Refusal};
use super::proxy;
use super::tls::ListenerTls;
use super::Acceptance;
use super::PolicyService;
use crate::config::{GroupwareConfig, TlsMinVersion};
use crate::dav::{self, DavSite};
use crate::error::GroupwareError;
use crate::jmap::{self, JmapSite};
use crate::web::{Answers, Link, Upgraded};
use async_trait::async_trait;
use axum::extract::{Request, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Router;
use hyper_util::server::graceful::GracefulShutdown;
use lyxal_host::http::{serve_connection, ConnectionLimits};
use lyxal_host::net::{log_network, normalize_ip, IpNetwork};
use lyxal_mail::net::ConnectionLimiter;
use lyxal_runtime::worker::{
    LyxalWorker, RestartPolicy, WorkerContext, WorkerCriticality, WorkerDescriptor, WorkerId,
    WorkerRestartBackoff,
};
use lyxal_runtime::{ModuleId, RuntimeError};
use proxy_header::io::ProxiedStream;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

/// Délai d'écriture d'une connexion (client qui ne lit plus).
const WRITE_IDLE: Duration = Duration::from_secs(30);
/// Une réponse longue dont la connexion ne demande plus la suite depuis ce délai est abandonnée.
/// En HTTP/2, le client peut cesser de lire une réponse et garder la connexion vivante : le délai
/// d'écriture ne court alors pas.
const STALLED: Duration = Duration::from_secs(60);
/// Intervalle de ce contrôle.
const STALL_CHECK: Duration = Duration::from_secs(5);
/// Recul après une erreur d'acceptation.
const ACCEPT_BACKOFF: Duration = Duration::from_millis(50);

/// Ce que sert une adresse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    /// HTTPS : au moins un de ces sites.
    Sites(Served),
    /// HTTP clair : renvoi vers HTTPS.
    Redirect,
}

/// Sites servis à une adresse en HTTPS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Served {
    mta_sts: bool,
    dav: bool,
    jmap: bool,
}

/// Adresses de l'écoute HTTPS, liées au démarrage.
#[derive(Default)]
pub struct HttpsSockets {
    sockets: Vec<TcpListener>,
    /// Rôle et réseaux des répartiteurs de chaque socket, dans le même ordre.
    roles: Vec<(Role, Vec<IpNetwork>)>,
}

impl HttpsSockets {
    /// Lie les adresses des sections actives. Une adresse indisponible arrête le démarrage.
    pub fn bind(config: &GroupwareConfig) -> Result<Self, GroupwareError> {
        let mut wanted: Vec<(SocketAddr, Role, &[IpNetwork])> = Vec::new();
        let (mta_sts, dav, jmap) = (&config.mta_sts, &config.dav, &config.jmap);
        let none = Served::default();
        let sections = [
            (
                Served {
                    mta_sts: mta_sts.enabled,
                    ..none
                },
                &mta_sts.bind,
                &mta_sts.proxy_networks,
            ),
            (
                Served {
                    dav: dav.enabled,
                    ..none
                },
                &dav.bind,
                &dav.proxy_networks,
            ),
            (
                Served {
                    jmap: jmap.enabled,
                    ..none
                },
                &jmap.bind,
                &jmap.proxy_networks,
            ),
        ];
        for (site, bind, networks) in sections {
            for address in bind.iter().filter(|_| site != none) {
                let known = wanted.iter_mut().find(|(bound, ..)| bound == address);
                if let Some((_, Role::Sites(served), _)) = known {
                    served.mta_sts |= site.mta_sts;
                    served.dav |= site.dav;
                    served.jmap |= site.jmap;
                    continue;
                }
                wanted.push((*address, Role::Sites(site), networks));
            }
        }
        if dav.enabled {
            let clear = dav.redirect_bind.iter();
            wanted.extend(
                clear.map(|address| (*address, Role::Redirect, dav.proxy_networks.as_slice())),
            );
        }
        let all: Vec<_> = wanted.iter().map(|(address, ..)| *address).collect();
        let mut bound = Self::default();
        for (address, role, networks) in wanted {
            bound.sockets.push(bind_one(address, &all)?);
            bound.roles.push((role, networks.to_vec()));
        }
        Ok(bound)
    }

    /// Aucune adresse : toutes les sections sont coupées.
    pub fn is_empty(&self) -> bool {
        self.sockets.is_empty()
    }

    fn addresses(&self, serves: impl Fn(Role) -> bool) -> Vec<SocketAddr> {
        self.sockets
            .iter()
            .zip(&self.roles)
            .filter(|(_, (role, _))| serves(*role))
            .filter_map(|(socket, _)| socket.local_addr().ok())
            .collect()
    }

    /// Adresses liées qui servent la politique MTA-STS.
    pub fn mta_sts_addrs(&self) -> Vec<SocketAddr> {
        self.addresses(|role| matches!(role, Role::Sites(served) if served.mta_sts))
    }

    /// Adresses liées qui servent DAV.
    pub fn dav_addrs(&self) -> Vec<SocketAddr> {
        self.addresses(|role| matches!(role, Role::Sites(served) if served.dav))
    }

    /// Adresses liées qui servent JMAP.
    pub fn jmap_addrs(&self) -> Vec<SocketAddr> {
        self.addresses(|role| matches!(role, Role::Sites(served) if served.jmap))
    }

    /// Adresses liées en HTTP clair.
    pub fn redirect_addrs(&self) -> Vec<SocketAddr> {
        self.addresses(|role| role == Role::Redirect)
    }
}

/// Sites servis.
pub(crate) struct Sites {
    pub(crate) policy: PolicyService,
    /// Site DAV, si `[dav]` est actif.
    pub(crate) dav: Option<Arc<DavSite>>,
    /// Site JMAP, si `[jmap]` est actif.
    pub(crate) jmap: Option<Arc<JmapSite>>,
}

/// Ce que chaque connexion utilise.
struct Shared {
    tls: ListenerTls,
    proxy_timeout: Duration,
    acceptance: Arc<Acceptance>,
    limiter: ConnectionLimiter,
    metrics: ListenerMetrics,
    sites: Sites,
}

/// Mesures de l'écoute HTTPS, de DAV et de JMAP.
#[derive(Clone)]
pub struct HttpsMetrics(Arc<Shared>);

/// Mesures de l'écoute HTTPS, pour `/metrics`.
#[derive(Debug, serde::Serialize)]
pub struct HttpsSnapshot {
    pub listener: ListenerSnapshot,
    /// Requêtes DAV par méthode, par modèle de route et par statut, connexions par issue,
    /// limites, octets, durée ; aucune adresse, aucun compte. Absent sans `[dav]`.
    pub dav: Option<std::collections::BTreeMap<String, u64>>,
    /// Requêtes JMAP, de même. Absent sans `[jmap]`.
    pub jmap: Option<std::collections::BTreeMap<String, u64>>,
}

impl HttpsMetrics {
    /// Mesures du nœud.
    pub fn snapshot(&self) -> HttpsSnapshot {
        HttpsSnapshot {
            listener: self.0.metrics.snapshot(
                "https",
                self.0.limiter.in_use(),
                self.0.limiter.max(),
            ),
            dav: self.0.sites.dav.as_ref().map(|site| site.snapshot()),
            jmap: self.0.sites.jmap.as_ref().map(|site| site.snapshot()),
        }
    }
}

/// Worker `lyxal_mail:mail.https` de l'écoute.
pub struct HttpsWorker {
    descriptor: WorkerDescriptor,
    bound: HttpsSockets,
    drain: Duration,
    shared: Arc<Shared>,
}

impl HttpsWorker {
    /// Worker des sockets `bound`, certificats `store` de l'hôte, limites `acceptance` communes
    /// aux écoutes de courrier.
    pub(crate) fn new(
        config: &GroupwareConfig,
        bound: HttpsSockets,
        store: Arc<lyxal_crypto::TlsCertificateStore>,
        acceptance: Arc<Acceptance>,
        sites: Sites,
    ) -> Result<Self, GroupwareError> {
        let module = ModuleId::new(lyxal_mail::MODULE_ID);
        let name = "mail.https";
        let drain = config.drain();
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description(
                "Écoute HTTPS : politiques MTA-STS, agendas et contacts (DAV), courrier (JMAP)",
            )
            .with_criticality(WorkerCriticality::Required)
            .with_restart_policy(RestartPolicy::OnFailure {
                max_retries: 5,
                backoff: WorkerRestartBackoff::default(),
            })
            .with_shutdown_timeout(drain + Duration::from_secs(5));
        // Un expéditeur MTA-STS parle HTTP/1.1 et n'annonce souvent aucun ALPN
        let alpn: &[&[u8]] = if sites.dav.is_some() || sites.jmap.is_some() {
            &[b"h2", b"http/1.1"]
        } else {
            &[]
        };
        Ok(Self {
            descriptor,
            bound,
            drain,
            shared: Arc::new(Shared {
                tls: ListenerTls::new(
                    store,
                    "https",
                    alpn,
                    TlsMinVersion::Tls12,
                    config.handshake_timeout(),
                )?,
                proxy_timeout: config.proxy_header_timeout(),
                acceptance,
                limiter: ConnectionLimiter::new(config.limits.max_connections),
                metrics: ListenerMetrics::default(),
                sites,
            }),
        })
    }

    /// Mesures de l'écoute.
    pub fn metrics(&self) -> HttpsMetrics {
        HttpsMetrics(self.shared.clone())
    }
}

impl Shared {
    fn refused(&self, ip: IpAddr, refusal: Refusal) {
        self.metrics.refused(refusal);
        tracing::info!(
            reason = refusal.as_str(),
            network = %log_network(ip),
            "écoute HTTPS : connexion refusée"
        );
    }

    /// Une connexion, de l'en-tête PROXY à sa fermeture.
    async fn serve(
        self: Arc<Self>,
        role: Role,
        networks: Vec<IpNetwork>,
        stream: TcpStream,
        peer: SocketAddr,
        stopping: CancellationToken,
    ) {
        apply_connection_options(&stream);
        let peer = SocketAddr::new(normalize_ip(peer.ip()), peer.port());
        let (stream, remote) = if networks.iter().any(|n| n.contains(peer.ip())) {
            match proxy::read_header(stream, self.proxy_timeout).await {
                Ok((stream, Some(addresses))) => {
                    self.metrics.proxied();
                    (stream, addresses.remote)
                }
                Ok((stream, None)) => (stream, peer),
                Err(error) => {
                    tracing::debug!(%error, "écoute HTTPS : en-tête PROXY refusé");
                    return self.refused(peer.ip(), Refusal::ProxyHeader);
                }
            }
        } else {
            (ProxiedStream::unproxied(stream), peer)
        };
        // Refus sans poignée de main, comme une écoute de courrier à TLS implicite
        let Admission {
            open: _open,
            memory: _memory,
        } = match self.acceptance.admit(remote.ip()) {
            Ok(admission) => admission,
            Err(reason) => return self.refused(remote.ip(), Refusal::Polite(reason)),
        };
        let connection = Connection {
            role,
            sni: None,
            link: Link {
                remote: remote.ip(),
                close: stopping.child_token(),
                answers: Answers::default(),
                upgraded: Upgraded::default(),
            },
            shared: self.clone(),
        };
        if role == Role::Redirect {
            self.metrics.accepted();
            return connection.run(stream, remote).await;
        }
        match self.tls.accept(stream).await {
            Ok((stream, info)) => {
                self.metrics.accepted();
                let sni = info.server_name.as_deref().map(canonical);
                Connection { sni, ..connection }.run(stream, remote).await;
            }
            Err(error) => {
                self.metrics.tls_handshake_failed();
                tracing::debug!(network = %log_network(remote.ip()), %error, "écoute HTTPS : poignée de main TLS en échec");
            }
        }
    }
}

/// Une connexion ouverte.
#[derive(Clone)]
struct Connection {
    role: Role,
    /// Nom de la poignée de main.
    sni: Option<String>,
    /// Fermée après les réponses en cours à l'arrêt du nœud, ou après un mot de passe refusé.
    link: Link,
    shared: Arc<Shared>,
}

impl Connection {
    async fn run<S>(self, stream: S, remote: SocketAddr)
    where
        S: AsyncRead + AsyncWrite + Send + Unpin + 'static,
    {
        let link = self.link.clone();
        let router = Router::new().fallback(route).with_state(self);
        serve(stream, remote, router, link.clone()).await;
        // Un WebSocket prend la suite, dans cette même tâche
        if let Some(upgraded) = link.upgraded.take() {
            upgraded.await;
        }
    }
}

/// Sert `router` sur une connexion jusqu'à sa fermeture.
pub(crate) async fn serve<S>(stream: S, remote: SocketAddr, router: Router, link: Link)
where
    S: AsyncRead + AsyncWrite + Send + Unpin + 'static,
{
    let graceful = GracefulShutdown::new();
    let limits = ConnectionLimits::exposed(WRITE_IDLE);
    let served = serve_connection(stream, remote, router, limits, graceful.watcher());
    let served = async {
        let mut served = std::pin::pin!(served);
        tokio::select! {
            () = &mut served => return,
            () = link.close.cancelled() => {}
        }
        tokio::join!(served, graceful.shutdown());
    };
    // Hyper ne ferme pas une requête HTTP/2 seule : la connexion finit ses autres réponses, puis
    // se ferme
    let stalled = async {
        loop {
            tokio::time::sleep(STALL_CHECK).await;
            if link.answers.abandon(STALLED) {
                link.close.cancel();
                return tokio::time::sleep(WRITE_IDLE).await;
            }
        }
    };
    tokio::select! {
        () = served => {}
        () = stalled => {}
    }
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

/// Autorité demandée (nom, et port s'il est écrit) : celle de l'adresse (HTTP/2, ou forme absolue
/// de HTTP/1.1) et celle de `Host`, qui doivent nommer le même hôte si les deux sont là.
fn requested_authority(request: &Request) -> Option<String> {
    let mut hosts = request.headers().get_all(header::HOST).iter();
    let host = match (hosts.next(), hosts.next()) {
        (Some(host), None) => Some(host.to_str().ok()?),
        (None, _) => None,
        (Some(_), Some(_)) => return None,
    };
    match (request.uri().authority(), host) {
        (Some(uri), Some(host)) => {
            (canonical(uri.as_str()) == canonical(host)).then(|| uri.to_string())
        }
        (Some(uri), None) => Some(uri.to_string()),
        (None, host) => host.map(str::to_string),
    }
}

/// Site d'une requête.
async fn route(State(connection): State<Connection>, request: Request) -> Response {
    let sites = &connection.shared.sites;
    let served = match connection.role {
        Role::Redirect => {
            return match &sites.dav {
                Some(site) => dav::redirect(site, request.uri().path()),
                None => StatusCode::NOT_FOUND.into_response(),
            }
        }
        Role::Sites(served) => served,
    };
    let not_found = || StatusCode::NOT_FOUND.into_response();
    let Some(authority) = requested_authority(&request) else {
        return not_found();
    };
    let host = canonical(&authority);
    if connection.sni.as_ref() != Some(&host) {
        return not_found();
    }
    if let Some(site) = sites.jmap.as_ref().filter(|_| served.jmap) {
        if host == site.host() && jmap::serves(request.uri().path()) {
            return site.respond(request, &connection.link).await;
        }
    }
    match &sites.dav {
        Some(site) if served.dav && host == site.host() => {
            let site = site.clone();
            site.respond(request, &authority, &connection.link).await
        }
        _ if served.mta_sts && host.starts_with("mta-sts.") => {
            sites
                .policy
                .respond(request.method(), request.uri().path(), &host)
                .await
        }
        _ => not_found(),
    }
}

#[async_trait]
impl LyxalWorker for HttpsWorker {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        let sockets = &self.bound.sockets;
        if sockets.is_empty() {
            return Err(RuntimeError::WorkerFailed {
                worker: self.descriptor.id.to_string(),
                message: "écoute HTTPS sans socket".into(),
            });
        }
        tracing::info!(
            mta_sts = ?self.bound.mta_sts_addrs(),
            dav = ?self.bound.dav_addrs(),
            jmap = ?self.bound.jmap_addrs(),
            redirect = ?self.bound.redirect_addrs(),
            "écoute HTTPS démarrée"
        );
        let stopping = CancellationToken::new();
        let mut connections = JoinSet::new();
        let mut next = 0;
        loop {
            tokio::select! {
                biased;
                () = ctx.cancellation.cancelled() => break,
                Some(joined) = connections.join_next(), if !connections.is_empty() => {
                    if joined.is_err_and(|error| error.is_panic()) {
                        self.shared.metrics.session_failed();
                        tracing::error!("écoute HTTPS : connexion interrompue par une panique");
                    }
                }
                (index, accepted) = accept_any(sockets, next) => match accepted {
                    Ok((stream, peer)) => {
                        next = (index + 1) % sockets.len();
                        let Some(place) = self.shared.limiter.try_acquire() else {
                            self.shared.refused(peer.ip(), Refusal::ListenerFull);
                            continue;
                        };
                        let Some((role, networks)) = self.bound.roles.get(index).cloned() else {
                            continue;
                        };
                        let served = self.shared.clone().serve(
                            role,
                            networks,
                            stream,
                            peer,
                            stopping.clone(),
                        );
                        connections.spawn(async move {
                            served.await;
                            drop(place);
                        });
                    }
                    Err(error) if is_transient(&error) => {}
                    Err(error) => {
                        self.shared.metrics.accept_error();
                        tracing::warn!(%error, "écoute HTTPS : erreur d'acceptation");
                        tokio::time::sleep(ACCEPT_BACKOFF).await;
                    }
                }
            }
        }
        // Arrêt : plus aucune acceptation (sockets gardées pour un redémarrage du worker),
        // requêtes en cours terminées dans le délai, puis connexions abandonnées
        stopping.cancel();
        let drained = async { while connections.join_next().await.is_some() {} };
        if tokio::time::timeout(self.drain, drained).await.is_err() {
            tracing::warn!("arrêt : requêtes HTTPS interrompues au délai de drainage");
        }
        connections.shutdown().await;
        tracing::info!("écoute HTTPS arrêtée");
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use axum::body::Body;

    #[test]
    fn names_are_compared_without_port_case_or_final_dot() {
        assert_eq!(canonical("MTA-STS.Exemple.FR."), "mta-sts.exemple.fr");
        assert_eq!(canonical("mta-sts.exemple.fr:443"), "mta-sts.exemple.fr");
        assert_eq!(canonical("mta-sts.exemple.fr"), "mta-sts.exemple.fr");
    }

    #[test]
    fn a_request_names_one_host() {
        let named = |uri: &str, hosts: &[&str]| {
            let mut request = Request::builder().uri(uri);
            for host in hosts {
                request = request.header("host", *host);
            }
            requested_authority(&request.body(Body::empty()).unwrap())
        };
        assert_eq!(named("/", &["a.test:8443"]).unwrap(), "a.test:8443");
        assert_eq!(named("https://a.test/", &[]).unwrap(), "a.test");
        assert_eq!(named("https://a.test/", &["A.test:443"]).unwrap(), "a.test");
        assert_eq!(named("https://a.test/", &["b.test"]), None);
        assert_eq!(named("/", &["a.test", "a.test"]), None);
        assert_eq!(named("/", &[]), None);
    }
}
