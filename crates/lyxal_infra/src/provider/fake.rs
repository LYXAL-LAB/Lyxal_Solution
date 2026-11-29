//! Faux fournisseur Scaleway pour les essais (fonction `test-provider`, jamais dans un binaire
//! livré) : un serveur HTTP de la boucle locale qui tient des zones, des adresses IP, des
//! serveurs et des groupes de sécurité en mémoire et répond comme les API décrites par le SDK Go :
//!
//! * `GET /domain/v2beta1/dns-zones` (filtres `project_id`, `dns_zone`, pagination) ;
//! * `GET /domain/v2beta1/dns-zones/{zone}/records` (pagination, `page_size` 1 000 au plus) ;
//! * `PATCH /domain/v2beta1/dns-zones/{zone}/records` : `add`, `set` et `delete` par `id` ou par
//!   `id_fields`, tout ou rien, `disallow_new_zone_creation` exigé ; rend les lignes ajoutées ;
//! * `GET /instance/v1/zones/{zone}/ips`, `…/servers`, `…/security_groups` (filtre `project`,
//!   pagination `per_page` 100 au plus) ;
//! * `PATCH /instance/v1/zones/{zone}/ips/{id}` : `{ reverse }` (`null` : nom par défaut) ; un nom
//!   refusé (`reject_reverse`, comme Scaleway quand le nom ne résout pas vers l'adresse) rend
//!   `400 invalid_arguments` ;
//! * `GET /ipam/v1/regions/{region}/ips` (filtres `project_id`, `is_ipv6`, pagination
//!   `page_size`), `GET` et `PATCH /ipam/v1/regions/{region}/ips/{id}` : `{ reverses }`.
//!
//! Il vérifie l'en-tête `X-Auth-Token`, note chaque requête reçue (méthode et chemin, pour
//! vérifier qu'aucun autre chemin n'est appelé), et joue des pannes à la demande : statut et type
//! d'erreur (`429` avec `Retry-After`, `500`, `401`…), refus en bloc d'une modification qui
//! contient une valeur donnée, latence, réponse sans les lignes ajoutées, coupure de la connexion
//! après une modification appliquée (issue inconnue du client).
//!
//! Le serveur tourne sur une tâche `tokio` des essais, arrêtée quand le faux est libéré.

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::sync::oneshot;

/// Ligne d'une zone du faux fournisseur (forme de l'API).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeRecord {
    /// Identifiant.
    pub id: String,
    /// Nom relatif à la zone (apex : vide).
    pub name: String,
    /// Type.
    pub r#type: String,
    /// Donnée, telle qu'écrite.
    pub data: String,
    /// Durée de vie.
    pub ttl: u32,
    /// Priorité (MX, SRV).
    pub priority: u32,
    /// Commentaire.
    pub comment: Option<String>,
}

impl FakeRecord {
    fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "type": self.r#type,
            "data": self.data,
            "ttl": self.ttl,
            "priority": self.priority,
            "comment": self.comment,
        })
    }
}

/// Panne jouée à la prochaine requête qui correspond.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeFailure {
    /// Méthode visée (`None` : toutes).
    pub method: Option<&'static str>,
    /// Statut HTTP rendu.
    pub status: u16,
    /// Type d'erreur Scaleway (`"denied_authentication"`, `"transient_state"`…).
    pub kind: Option<&'static str>,
    /// En-tête `Retry-After`, en secondes.
    pub retry_after: Option<u64>,
}

impl FakeFailure {
    /// `429` avec `Retry-After`.
    pub fn rate_limited(retry_after: u64) -> Self {
        Self {
            method: None,
            status: 429,
            kind: None,
            retry_after: Some(retry_after),
        }
    }

    /// `500` passager.
    pub fn server_error() -> Self {
        Self {
            method: None,
            status: 500,
            kind: None,
            retry_after: None,
        }
    }

    /// `401` : clé refusée.
    pub fn denied() -> Self {
        Self {
            method: None,
            status: 401,
            kind: Some("denied_authentication"),
            retry_after: None,
        }
    }

    /// Visant une seule méthode (`"GET"`, `"PATCH"`).
    pub fn on(mut self, method: &'static str) -> Self {
        self.method = Some(method);
        self
    }
}

/// Adresse IPv4 de l'API Instance du faux fournisseur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeInstanceIp {
    /// Identifiant.
    pub id: String,
    /// Adresse.
    pub address: String,
    /// Nom inverse (`None` : nom par défaut de l'hébergeur).
    pub reverse: Option<String>,
    /// Serveur qui la porte.
    pub server: Option<String>,
    /// Zone de disponibilité.
    pub zone: String,
}

/// Préfixe IPv6 de l'API IPAM du faux fournisseur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeIpamIp {
    /// Identifiant.
    pub id: String,
    /// Préfixe (`"2001:db8:1:2::/64"`).
    pub prefix: String,
    /// Région.
    pub region: String,
    /// Noms inverses : (nom, adresse).
    pub reverses: Vec<(String, String)>,
}

/// Serveur de l'API Instance du faux fournisseur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeServer {
    /// Identifiant.
    pub id: String,
    /// Nom.
    pub name: String,
    /// Adresses publiques.
    pub public_ips: Vec<String>,
    /// Groupe de sécurité.
    pub security_group: Option<String>,
}

#[derive(Debug, Default)]
struct Hosting {
    project_id: String,
    ips: Vec<FakeInstanceIp>,
    ipam: Vec<FakeIpamIp>,
    servers: Vec<FakeServer>,
    /// Groupes de sécurité : identifiant → `enable_default_security` (courrier bloqué).
    security_groups: BTreeMap<String, bool>,
    rejected_reverses: Vec<String>,
    reverse_patches: u64,
}

#[derive(Debug, Default)]
struct Zone {
    status: String,
    ns: Vec<String>,
    project_id: String,
    records: Vec<FakeRecord>,
}

#[derive(Debug, Default)]
struct FakeState {
    token: String,
    zones: BTreeMap<String, Zone>,
    next_id: u64,
    requests: Vec<String>,
    failures: VecDeque<FakeFailure>,
    reject_data: Option<String>,
    latency: Duration,
    hide_added: bool,
    patches: u64,
    cut_patches: u32,
    hosting: Hosting,
}

type Shared = Arc<Mutex<FakeState>>;

fn lock(state: &Shared) -> std::sync::MutexGuard<'_, FakeState> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Faux fournisseur Scaleway démarré sur la boucle locale.
pub struct FakeScaleway {
    address: SocketAddr,
    state: Shared,
    stop: Option<oneshot::Sender<()>>,
}

impl Drop for FakeScaleway {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}

fn error(status: u16, kind: &str, retry_after: Option<u64>) -> Response {
    let status = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let mut response = (
        status,
        Json(json!({ "type": kind, "message": format!("fake: {kind}") })),
    )
        .into_response();
    if let Some(seconds) = retry_after {
        response
            .headers_mut()
            .insert("retry-after", HeaderValue::from(seconds));
    }
    response
}

/// Contrôles communs : requête notée, latence, jeton, panne programmée.
async fn guard(
    state: &Shared,
    method: &Method,
    uri: &Uri,
    headers: &HeaderMap,
) -> Option<Response> {
    let latency = {
        let mut st = lock(state);
        st.requests.push(format!("{} {}", method, uri.path()));
        st.latency
    };
    if !latency.is_zero() {
        tokio::time::sleep(latency).await;
    }
    let mut st = lock(state);
    let token = headers.get("x-auth-token").and_then(|v| v.to_str().ok());
    if token != Some(st.token.as_str()) {
        return Some(error(401, "denied_authentication", None));
    }
    let position = st
        .failures
        .iter()
        .position(|f| f.method.is_none_or(|m| m == method.as_str()));
    if let Some(index) = position {
        let failure = st.failures.remove(index)?;
        let kind = failure.kind.unwrap_or(match failure.status {
            429 => "too_many_requests",
            500..=599 => "internal",
            _ => "invalid_request_error",
        });
        return Some(error(failure.status, kind, failure.retry_after));
    }
    None
}

fn page_params(
    query: &HashMap<String, String>,
    default_size: usize,
) -> Result<(usize, usize), Response> {
    let page = query.get("page").map_or(Ok(1), |p| p.parse::<usize>());
    let size = query
        .get("page_size")
        .map_or(Ok(default_size), |p| p.parse::<usize>());
    match (page, size) {
        (Ok(page), Ok(size)) if page >= 1 && (1..=1000).contains(&size) => Ok((page, size)),
        _ => Err(error(400, "invalid_arguments", None)),
    }
}

async fn list_zones(
    State(state): State<Shared>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    if let Some(refused) = guard(&state, &method, &uri, &headers).await {
        return refused;
    }
    let (page, size) = match page_params(&query, 20) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let st = lock(&state);
    let zones: Vec<Value> = st
        .zones
        .iter()
        .filter(|(_, z)| query.get("project_id").is_none_or(|p| *p == z.project_id))
        .filter(|(name, _)| query.get("dns_zone").is_none_or(|d| d == *name))
        .map(|(name, z)| {
            // Une zone de premier niveau (exemple.fr) ou une sous-zone (essai.exemple.fr)
            let (subdomain, domain) = match name.split_once('.') {
                Some((sub, rest)) if rest.contains('.') => (sub.to_string(), rest.to_string()),
                _ => (String::new(), name.clone()),
            };
            json!({
                "domain": domain,
                "subdomain": subdomain,
                "ns": z.ns,
                "ns_default": ["ns0.dom.scw.cloud", "ns1.dom.scw.cloud"],
                "ns_master": [],
                "status": z.status,
                "message": null,
                "project_id": z.project_id,
            })
        })
        .collect();
    let total = zones.len();
    let items: Vec<Value> = zones
        .into_iter()
        .skip((page - 1) * size)
        .take(size)
        .collect();
    Json(json!({ "total_count": total, "dns_zones": items })).into_response()
}

async fn list_records(
    State(state): State<Shared>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    Path(zone): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    if let Some(refused) = guard(&state, &method, &uri, &headers).await {
        return refused;
    }
    let (page, size) = match page_params(&query, 20) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let st = lock(&state);
    let Some(zone) = st.zones.get(&zone) else {
        return error(404, "not_found", None);
    };
    let items: Vec<Value> = zone
        .records
        .iter()
        .skip((page - 1) * size)
        .take(size)
        .map(FakeRecord::to_json)
        .collect();
    Json(json!({ "total_count": zone.records.len(), "records": items })).into_response()
}

fn parse_record(value: &Value) -> Option<FakeRecord> {
    Some(FakeRecord {
        id: String::new(),
        name: value.get("name")?.as_str()?.to_string(),
        r#type: value.get("type")?.as_str()?.to_string(),
        data: value.get("data")?.as_str()?.to_string(),
        ttl: u32::try_from(value.get("ttl")?.as_u64()?).ok()?,
        priority: value
            .get("priority")
            .and_then(Value::as_u64)
            .and_then(|p| u32::try_from(p).ok())
            .unwrap_or(0),
        comment: value
            .get("comment")
            .and_then(Value::as_str)
            .map(str::to_string),
    })
}

/// Rang de la ligne visée par `id` ou `id_fields` (nom, type, donnée et durée de vie).
fn target(records: &[FakeRecord], change: &Value) -> Option<usize> {
    if let Some(id) = change.get("id").and_then(Value::as_str) {
        return records.iter().position(|r| r.id == id);
    }
    let fields = change.get("id_fields")?;
    let name = fields.get("name")?.as_str()?;
    let kind = fields.get("type")?.as_str()?;
    let data = fields.get("data").and_then(Value::as_str);
    let ttl = fields.get("ttl").and_then(Value::as_u64);
    records.iter().position(|r| {
        r.name == name
            && r.r#type == kind
            && data.is_none_or(|d| d == r.data)
            && ttl.is_none_or(|t| u64::from(r.ttl) == t)
    })
}

async fn patch_records(
    State(state): State<Shared>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    Path(zone): Path<String>,
    body: Bytes,
) -> Response {
    if let Some(refused) = guard(&state, &method, &uri, &headers).await {
        return refused;
    }
    let Ok(request) = serde_json::from_slice::<Value>(&body) else {
        return error(400, "invalid_request_error", None);
    };
    let mut st = lock(&state);
    st.patches += 1;
    if request.get("disallow_new_zone_creation") != Some(&Value::Bool(true)) {
        return error(400, "invalid_arguments", None);
    }
    let reject = st.reject_data.clone();
    let hide_added = st.hide_added;
    let mut next_id = st.next_id;
    let Some(current) = st.zones.get(&zone) else {
        return error(404, "not_found", None);
    };
    // Tout ou rien : les changements sont joués sur une copie
    let mut records = current.records.clone();
    let mut added = Vec::new();
    let Some(changes) = request.get("changes").and_then(Value::as_array) else {
        return error(400, "invalid_arguments", None);
    };
    for change in changes {
        let Some(object) = change.as_object() else {
            return error(400, "invalid_arguments", None);
        };
        if object.len() != 1 || object.contains_key("clear") {
            return error(400, "invalid_arguments", None);
        }
        let new_records = |value: &Value| -> Option<Vec<FakeRecord>> {
            value
                .get("records")?
                .as_array()?
                .iter()
                .map(parse_record)
                .collect()
        };
        if let Some(add) = object.get("add") {
            let Some(list) = new_records(add) else {
                return error(400, "invalid_arguments", None);
            };
            for mut record in list {
                if reject.as_deref() == Some(record.data.as_str()) {
                    return error(400, "invalid_arguments", None);
                }
                next_id += 1;
                record.id = format!("scw-{next_id:06}");
                added.push(record.clone());
                records.push(record);
            }
        } else if let Some(set) = object.get("set") {
            let (Some(index), Some(list)) = (target(&records, set), new_records(set)) else {
                return error(400, "invalid_arguments", None);
            };
            let id = records[index].id.clone();
            records.remove(index);
            for (n, mut record) in list.into_iter().enumerate() {
                if reject.as_deref() == Some(record.data.as_str()) {
                    return error(400, "invalid_arguments", None);
                }
                // La première valeur garde l'identifiant de la ligne remplacée
                record.id = if n == 0 {
                    id.clone()
                } else {
                    next_id += 1;
                    format!("scw-{next_id:06}")
                };
                records.insert(index.min(records.len()), record);
            }
        } else if let Some(delete) = object.get("delete") {
            let Some(index) = target(&records, delete) else {
                return error(400, "invalid_arguments", None);
            };
            records.remove(index);
        } else {
            return error(400, "invalid_arguments", None);
        }
    }
    st.next_id = next_id;
    if let Some(zone) = st.zones.get_mut(&zone) {
        zone.records = records;
    }
    if st.cut_patches > 0 {
        st.cut_patches -= 1;
        drop(st);
        // Modification appliquée, connexion coupée avant la réponse : la tâche de la connexion
        // s'arrête (sans message du crochet de panique), le client ne reçoit rien
        std::panic::resume_unwind(Box::new("coupure simulée"));
    }
    let returned: Vec<Value> = if hide_added {
        Vec::new()
    } else {
        added.iter().map(FakeRecord::to_json).collect()
    };
    Json(json!({ "records": returned })).into_response()
}

fn instance_page(query: &HashMap<String, String>) -> Result<(usize, usize), Response> {
    let page = query.get("page").map_or(Ok(1), |p| p.parse::<usize>());
    let size = query.get("per_page").map_or(Ok(50), |p| p.parse::<usize>());
    match (page, size) {
        (Ok(page), Ok(size)) if page >= 1 && (1..=100).contains(&size) => Ok((page, size)),
        _ => Err(error(400, "invalid_arguments", None)),
    }
}

fn paged(items: Vec<Value>, page: usize, size: usize) -> Vec<Value> {
    items
        .into_iter()
        .skip((page - 1) * size)
        .take(size)
        .collect()
}

fn project_matches(query: &HashMap<String, String>, key: &str, project: &str) -> bool {
    query.get(key).is_none_or(|p| p == project)
}

async fn list_instance_ips(
    State(state): State<Shared>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    Path(zone): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    if let Some(refused) = guard(&state, &method, &uri, &headers).await {
        return refused;
    }
    let (page, size) = match instance_page(&query) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let st = lock(&state);
    let hosting = &st.hosting;
    if !project_matches(&query, "project", &hosting.project_id) {
        return Json(json!({ "ips": [] })).into_response();
    }
    let ips: Vec<Value> = hosting
        .ips
        .iter()
        .filter(|ip| ip.zone == zone)
        .map(|ip| {
            json!({
                "id": ip.id,
                "address": ip.address,
                "reverse": ip.reverse,
                "server": ip.server.as_ref().map(|id| json!({ "id": id, "name": "fake" })),
                "type": "routed_ipv4",
                "zone": ip.zone,
                "project": hosting.project_id,
            })
        })
        .collect();
    Json(json!({ "ips": paged(ips, page, size) })).into_response()
}

async fn patch_instance_ip(
    State(state): State<Shared>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    Path((zone, id)): Path<(String, String)>,
    body: Bytes,
) -> Response {
    if let Some(refused) = guard(&state, &method, &uri, &headers).await {
        return refused;
    }
    let Ok(request) = serde_json::from_slice::<Value>(&body) else {
        return error(400, "invalid_request_error", None);
    };
    let mut st = lock(&state);
    st.hosting.reverse_patches += 1;
    let reverse = match request.get("reverse") {
        Some(Value::Null) => None,
        Some(Value::String(name)) => Some(name.clone()),
        _ => return error(400, "invalid_arguments", None),
    };
    if reverse
        .as_ref()
        .is_some_and(|name| st.hosting.rejected_reverses.contains(name))
    {
        return error(400, "invalid_arguments", None);
    }
    let Some(ip) = st
        .hosting
        .ips
        .iter_mut()
        .find(|ip| ip.id == id && ip.zone == zone)
    else {
        return error(404, "not_found", None);
    };
    ip.reverse = reverse;
    let body = json!({ "ip": { "id": ip.id, "address": ip.address, "reverse": ip.reverse } });
    if st.cut_patches > 0 {
        st.cut_patches -= 1;
        drop(st);
        // Nom inverse écrit, connexion coupée avant la réponse : issue inconnue pour le client
        std::panic::resume_unwind(Box::new("coupure simulée"));
    }
    Json(body).into_response()
}

async fn list_servers(
    State(state): State<Shared>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    Path(zone): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    if let Some(refused) = guard(&state, &method, &uri, &headers).await {
        return refused;
    }
    let (page, size) = match instance_page(&query) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let st = lock(&state);
    let hosting = &st.hosting;
    if !project_matches(&query, "project", &hosting.project_id) {
        return Json(json!({ "servers": [] })).into_response();
    }
    let servers: Vec<Value> = hosting
        .servers
        .iter()
        .map(|server| {
            json!({
                "id": server.id,
                "name": server.name,
                "commercial_type": "DEV1-S",
                "state": "running",
                "zone": zone,
                "public_ips": server.public_ips.iter().map(|a| json!({
                    "id": format!("pip-{a}"),
                    "address": a,
                    "family": if a.contains(':') { "inet6" } else { "inet" },
                })).collect::<Vec<_>>(),
                "public_ip": null,
                "security_group": server.security_group.as_ref().map(|id| json!({ "id": id, "name": "fake" })),
            })
        })
        .collect();
    Json(json!({ "servers": paged(servers, page, size) })).into_response()
}

async fn list_security_groups(
    State(state): State<Shared>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    if let Some(refused) = guard(&state, &method, &uri, &headers).await {
        return refused;
    }
    let (page, size) = match instance_page(&query) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let st = lock(&state);
    let groups: Vec<Value> = st
        .hosting
        .security_groups
        .iter()
        .map(
            |(id, blocked)| json!({ "id": id, "name": "fake", "enable_default_security": blocked }),
        )
        .collect();
    Json(json!({ "security_groups": paged(groups, page, size) })).into_response()
}

fn ipam_json(ip: &FakeIpamIp, project: &str) -> Value {
    json!({
        "id": ip.id,
        "address": ip.prefix,
        "is_ipv6": true,
        "region": ip.region,
        "project_id": project,
        "reverses": ip.reverses.iter().map(|(hostname, address)| json!({ "hostname": hostname, "address": address })).collect::<Vec<_>>(),
    })
}

async fn list_ipam_ips(
    State(state): State<Shared>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    Path(region): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    if let Some(refused) = guard(&state, &method, &uri, &headers).await {
        return refused;
    }
    let (page, size) = match page_params(&query, 50) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let st = lock(&state);
    let hosting = &st.hosting;
    if !project_matches(&query, "project_id", &hosting.project_id)
        || query.get("is_ipv6").is_some_and(|v| v != "true")
    {
        return Json(json!({ "total_count": 0, "ips": [] })).into_response();
    }
    let ips: Vec<Value> = hosting
        .ipam
        .iter()
        .filter(|ip| ip.region == region)
        .map(|ip| ipam_json(ip, &hosting.project_id))
        .collect();
    let total = ips.len();
    Json(json!({ "total_count": total, "ips": paged(ips, page, size) })).into_response()
}

async fn get_ipam_ip(
    State(state): State<Shared>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    Path((region, id)): Path<(String, String)>,
) -> Response {
    if let Some(refused) = guard(&state, &method, &uri, &headers).await {
        return refused;
    }
    let st = lock(&state);
    match st
        .hosting
        .ipam
        .iter()
        .find(|ip| ip.id == id && ip.region == region)
    {
        Some(ip) => Json(ipam_json(ip, &st.hosting.project_id)).into_response(),
        None => error(404, "not_found", None),
    }
}

async fn patch_ipam_ip(
    State(state): State<Shared>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    Path((region, id)): Path<(String, String)>,
    body: Bytes,
) -> Response {
    if let Some(refused) = guard(&state, &method, &uri, &headers).await {
        return refused;
    }
    let Ok(request) = serde_json::from_slice::<Value>(&body) else {
        return error(400, "invalid_request_error", None);
    };
    let mut st = lock(&state);
    st.hosting.reverse_patches += 1;
    let Some(list) = request.get("reverses").and_then(Value::as_array) else {
        return error(400, "invalid_arguments", None);
    };
    let mut reverses = Vec::new();
    for entry in list {
        let (Some(hostname), Some(address)) = (
            entry.get("hostname").and_then(Value::as_str),
            entry.get("address").and_then(Value::as_str),
        ) else {
            return error(400, "invalid_arguments", None);
        };
        if st.hosting.rejected_reverses.iter().any(|r| r == hostname) {
            return error(400, "invalid_arguments", None);
        }
        reverses.push((hostname.to_string(), address.to_string()));
    }
    let project = st.hosting.project_id.clone();
    let Some(ip) = st
        .hosting
        .ipam
        .iter_mut()
        .find(|ip| ip.id == id && ip.region == region)
    else {
        return error(404, "not_found", None);
    };
    ip.reverses = reverses;
    Json(ipam_json(ip, &project)).into_response()
}

async fn fallback(State(state): State<Shared>, method: Method, uri: Uri) -> Response {
    lock(&state)
        .requests
        .push(format!("{} {}", method, uri.path()));
    error(404, "not_found", None)
}

impl FakeScaleway {
    /// Démarre le faux fournisseur ; `token` : clé secrète attendue dans `X-Auth-Token`.
    pub async fn start(token: &str) -> std::io::Result<Self> {
        let state: Shared = Arc::new(Mutex::new(FakeState {
            token: token.to_string(),
            ..FakeState::default()
        }));
        let app = Router::new()
            .route("/domain/v2beta1/dns-zones", get(list_zones))
            .route(
                "/domain/v2beta1/dns-zones/:zone/records",
                get(list_records).patch(patch_records),
            )
            .route("/instance/v1/zones/:zone/ips", get(list_instance_ips))
            .route(
                "/instance/v1/zones/:zone/ips/:id",
                axum::routing::patch(patch_instance_ip),
            )
            .route("/instance/v1/zones/:zone/servers", get(list_servers))
            .route(
                "/instance/v1/zones/:zone/security_groups",
                get(list_security_groups),
            )
            .route("/ipam/v1/regions/:region/ips", get(list_ipam_ips))
            .route(
                "/ipam/v1/regions/:region/ips/:id",
                get(get_ipam_ip).patch(patch_ipam_ip),
            )
            .fallback(fallback)
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let (stop, stopped) = oneshot::channel::<()>();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app)
                .with_graceful_shutdown(async {
                    let _ = stopped.await;
                })
                .await;
        });
        Ok(Self {
            address,
            state,
            stop: Some(stop),
        })
    }

    /// Adresse de base (`http://127.0.0.1:<port>`), pour `Endpoints::local`.
    pub fn base_url(&self) -> String {
        format!("http://{}", self.address)
    }

    /// Ajoute une zone (`status` : `active`, `pending`…) du projet `project_id`, servie par
    /// `ns0.dom.scw.cloud` et `ns1.dom.scw.cloud`.
    pub fn add_zone(&self, name: &str, status: &str, project_id: &str) {
        lock(&self.state).zones.insert(
            name.to_string(),
            Zone {
                status: status.to_string(),
                ns: vec!["ns0.dom.scw.cloud".into(), "ns1.dom.scw.cloud".into()],
                project_id: project_id.to_string(),
                records: Vec::new(),
            },
        );
    }

    /// Statut d'une zone changé.
    pub fn set_zone_status(&self, name: &str, status: &str) {
        if let Some(zone) = lock(&self.state).zones.get_mut(name) {
            zone.status = status.to_string();
        }
    }

    /// Ligne créée « à la main » (par une personne) ; rend son identifiant.
    pub fn insert(&self, zone: &str, name: &str, kind: &str, data: &str, ttl: u32) -> String {
        let mut st = lock(&self.state);
        st.next_id += 1;
        let id = format!("hum-{:06}", st.next_id);
        if let Some(zone) = st.zones.get_mut(zone) {
            zone.records.push(FakeRecord {
                id: id.clone(),
                name: name.to_string(),
                r#type: kind.to_string(),
                data: data.to_string(),
                ttl,
                priority: 0,
                comment: None,
            });
        }
        id
    }

    /// Ligne ajoutée telle quelle (identifiant, commentaire…).
    pub fn push(&self, zone: &str, record: FakeRecord) {
        if let Some(zone) = lock(&self.state).zones.get_mut(zone) {
            zone.records.push(record);
        }
    }

    /// Lignes d'une zone.
    pub fn records(&self, zone: &str) -> Vec<FakeRecord> {
        lock(&self.state)
            .zones
            .get(zone)
            .map(|z| z.records.clone())
            .unwrap_or_default()
    }

    /// Ligne supprimée « à la main ».
    pub fn remove(&self, zone: &str, id: &str) {
        if let Some(zone) = lock(&self.state).zones.get_mut(zone) {
            zone.records.retain(|r| r.id != id);
        }
    }

    /// Donnée d'une ligne modifiée « à la main ».
    pub fn modify(&self, zone: &str, id: &str, data: &str) {
        if let Some(zone) = lock(&self.state).zones.get_mut(zone) {
            for record in zone.records.iter_mut().filter(|r| r.id == id) {
                record.data = data.to_string();
            }
        }
    }

    /// Panne jouée à la prochaine requête qui correspond (dans l'ordre d'ajout).
    pub fn fail_next(&self, failure: FakeFailure) {
        lock(&self.state).failures.push_back(failure);
    }

    /// Toute modification groupée qui écrit cette donnée est refusée en bloc (`400`).
    pub fn reject_data(&self, data: Option<&str>) {
        lock(&self.state).reject_data = data.map(str::to_string);
    }

    /// Latence de chaque réponse.
    pub fn set_latency(&self, latency: Duration) {
        lock(&self.state).latency = latency;
    }

    /// Réponse de la modification groupée sans les lignes ajoutées (relecture nécessaire).
    pub fn hide_added(&self, hide: bool) {
        lock(&self.state).hide_added = hide;
    }

    /// Les `count` prochaines modifications (groupées, ou nom inverse d'une adresse IPv4) sont
    /// appliquées, puis la connexion est coupée avant la réponse (le client ne sait pas si elles
    /// ont été faites).
    pub fn cut_after_patch(&self, count: u32) {
        lock(&self.state).cut_patches = count;
    }

    /// Clé secrète attendue changée (clé révoquée).
    pub fn set_token(&self, token: &str) {
        lock(&self.state).token = token.to_string();
    }

    /// Requêtes reçues (`"GET /domain/v2beta1/dns-zones"`…).
    pub fn requests(&self) -> Vec<String> {
        lock(&self.state).requests.clone()
    }

    /// Modifications groupées reçues (refusées comprises).
    pub fn patches(&self) -> u64 {
        lock(&self.state).patches
    }

    /// Projet des adresses, serveurs et groupes de sécurité (filtres `project`, `project_id`).
    pub fn set_hosting_project(&self, project_id: &str) {
        lock(&self.state).hosting.project_id = project_id.to_string();
    }

    /// Adresse IPv4 ajoutée (API Instance) ou remplacée (même identifiant).
    pub fn put_ip(&self, ip: FakeInstanceIp) {
        let mut st = lock(&self.state);
        st.hosting.ips.retain(|existing| existing.id != ip.id);
        st.hosting.ips.push(ip);
    }

    /// Adresse IPv4 retirée.
    pub fn remove_ip(&self, id: &str) {
        lock(&self.state).hosting.ips.retain(|ip| ip.id != id);
    }

    /// Adresse IPv4 (API Instance).
    pub fn ip(&self, id: &str) -> Option<FakeInstanceIp> {
        lock(&self.state)
            .hosting
            .ips
            .iter()
            .find(|ip| ip.id == id)
            .cloned()
    }

    /// Nom inverse d'une adresse IPv4 changé « à la main » (`None` : nom par défaut).
    pub fn set_ip_reverse(&self, id: &str, reverse: Option<&str>) {
        if let Some(ip) = lock(&self.state)
            .hosting
            .ips
            .iter_mut()
            .find(|ip| ip.id == id)
        {
            ip.reverse = reverse.map(str::to_string);
        }
    }

    /// Préfixe IPv6 ajouté (API IPAM) ou remplacé (même identifiant).
    pub fn put_ipam(&self, ip: FakeIpamIp) {
        let mut st = lock(&self.state);
        st.hosting.ipam.retain(|existing| existing.id != ip.id);
        st.hosting.ipam.push(ip);
    }

    /// Préfixe IPv6 (API IPAM).
    pub fn ipam(&self, id: &str) -> Option<FakeIpamIp> {
        lock(&self.state)
            .hosting
            .ipam
            .iter()
            .find(|ip| ip.id == id)
            .cloned()
    }

    /// Serveur ajouté ou remplacé (même identifiant).
    pub fn put_server(&self, server: FakeServer) {
        let mut st = lock(&self.state);
        st.hosting
            .servers
            .retain(|existing| existing.id != server.id);
        st.hosting.servers.push(server);
    }

    /// Groupe de sécurité : `smtp_blocked` (Scaleway : `enable_default_security`).
    pub fn put_security_group(&self, id: &str, smtp_blocked: bool) {
        lock(&self.state)
            .hosting
            .security_groups
            .insert(id.to_string(), smtp_blocked);
    }

    /// Noms inverses refusés par l'hébergeur (le nom ne résout pas vers l'adresse).
    pub fn reject_reverse(&self, name: &str) {
        lock(&self.state)
            .hosting
            .rejected_reverses
            .push(name.to_string());
    }

    /// Écritures de nom inverse reçues (refusées comprises).
    pub fn reverse_patches(&self) -> u64 {
        lock(&self.state).hosting.reverse_patches
    }

    /// Journal des requêtes vidé.
    pub fn clear_requests(&self) {
        let mut st = lock(&self.state);
        st.requests.clear();
        st.patches = 0;
        st.hosting.reverse_patches = 0;
    }
}
