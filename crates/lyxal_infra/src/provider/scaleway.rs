//! Adaptateur Scaleway (`/domain/v2beta1`, plan §5.3), écrit d'après le SDK Go officiel
//! (`scaleway/scaleway-sdk-go`, `api/domain/v2beta1/domain_sdk.go`, `scw/errors.go`) :
//!
//! | Opération | Appel |
//! | :--- | :--- |
//! | `probe` | `GET /domain/v2beta1/dns-zones?project_id=…&page=…&page_size=100` (toutes les pages) |
//! | `zone` | `GET /domain/v2beta1/dns-zones?dns_zone=<zone>&project_id=…` (`status`, `ns`, `ns_default`) |
//! | `records` | `GET /domain/v2beta1/dns-zones/{zone}/records?page=…&page_size=1000` |
//! | `apply` | `PATCH /domain/v2beta1/dns-zones/{zone}/records` : `{ changes: [{ add: { records } }, { set: { id, records } }, { delete: { id } }], return_all_records: false, disallow_new_zone_creation: true }` |
//!
//! Clé dans l'en-tête `X-Auth-Token`. Noms relatifs à la zone (apex : nom vide). Un TXT est écrit
//! entre guillemets, découpé en chaînes de 255 octets ; les deux formes sont relues. MX et SRV
//! portent leur priorité dans `priority` et dans `data` ; les cibles sont écrites avec leur point
//! final. Chaque valeur écrite porte la marque `lyxal:<clé>` dans `comment`.

use async_trait::async_trait;
use lyxal_crypto::{SecretBytes, SecretString};
use lyxal_runtime::worker::CancellationToken;
use serde::Deserialize;
use serde_json::{json, Value};
use std::fmt;
use std::sync::Arc;

use super::canonical;
use super::http::{ApiCall, ApiClient, Method, RateLimiter};
use super::{AccountProbe, DnsCapabilities, DnsProvider, ProviderError, ProviderKind};
use super::{ProviderZone, ZoneRef, CODE_NOT_FOUND};
use crate::models::{
    ChangeAction, DiscoveredZone, ObservedRecord, ProviderZoneStatus, ScalewaySettings, SentChange,
};

const DNS_ZONES: [&str; 3] = ["domain", "v2beta1", "dns-zones"];
/// Taille d'une page de la liste des zones.
const ZONES_PAGE: usize = 100;
/// Taille d'une page de la liste des enregistrements.
const RECORDS_PAGE: usize = 1000;
/// Zones visibles gardées (contrat de `fn::infra_account_test_result`).
const MAX_ZONES: usize = 1000;
/// Lignes d'une zone acceptées (contrat de `fn::infra_zone_observe`).
const MAX_RECORDS: usize = 20_000;
/// Taille maximale d'un commentaire relu (contrat de `fn::infra_zone_observe`).
const MAX_COMMENT_CHARS: usize = 256;
/// Types écrits par Lyxal (V1, décision I15).
const TYPES: &[&str] = &["A", "AAAA", "CNAME", "MX", "TXT", "SRV", "CAA"];

/// Clé d'API Scaleway lue dans `lyxal_secrets` (valeur JSON
/// `{ "secret_key": "…", "access_key": "SCW…" }`, champs inconnus refusés). Jamais sérialisée,
/// jamais affichée (`Debug` masqué).
pub(crate) struct ScalewayCredentials {
    secret_key: SecretString,
    access_key: Option<String>,
}

impl fmt::Debug for ScalewayCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScalewayCredentials")
            .field("secret_key", &"[REDACTED]")
            .field(
                "access_key",
                &self.access_key.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCredentials {
    secret_key: String,
    #[serde(default)]
    access_key: Option<String>,
}

impl ScalewayCredentials {
    /// Lecture de la valeur du coffre-fort ; mal formée : `INFRA_CREDENTIALS_UNAVAILABLE` (sans
    /// rien de la valeur dans le détail).
    pub(crate) fn from_json(value: SecretBytes) -> Result<Self, ProviderError> {
        let raw: RawCredentials = serde_json::from_slice(value.expose_secret()).map_err(|_| {
            ProviderError::credentials("clé Scaleway : JSON attendu { secret_key, access_key }")
        })?;
        let key = &raw.secret_key;
        if key.is_empty() || key.len() > 256 || !key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(ProviderError::credentials(
                "clé Scaleway : secret_key mal formée",
            ));
        }
        // Chaîne lue déplacée (jamais copiée) dans SecretString, effacée à la libération
        let secret_key = SecretString::new(raw.secret_key)
            .map_err(|_| ProviderError::credentials("clé Scaleway illisible"))?;
        Ok(Self {
            secret_key,
            access_key: raw.access_key,
        })
    }
}

/// Adaptateur DNS d'un compte Scaleway.
pub(crate) struct ScalewayDns {
    http: Arc<ApiClient>,
    limiter: Arc<RateLimiter>,
    credentials: ScalewayCredentials,
    project_id: Option<String>,
    cancellation: CancellationToken,
}

impl ScalewayDns {
    pub(crate) fn new(
        http: Arc<ApiClient>,
        limiter: Arc<RateLimiter>,
        credentials: ScalewayCredentials,
        settings: &ScalewaySettings,
        cancellation: CancellationToken,
    ) -> Self {
        Self {
            http,
            limiter,
            credentials,
            project_id: settings.project_id.map(|id| id.to_string()),
            cancellation,
        }
    }

    async fn send(&self, call: ApiCall<'_>) -> Result<Vec<u8>, ProviderError> {
        self.http
            .call(
                self.http.endpoints().scaleway(),
                &self.limiter,
                &self.credentials.secret_key,
                call,
                &self.cancellation,
            )
            .await
    }

    async fn call(&self, call: ApiCall<'_>) -> Result<Value, ProviderError> {
        let operation = call.operation;
        let body = self.send(call).await?;
        serde_json::from_slice(&body)
            .map_err(|_| ProviderError::invalid_response(format!("{operation} : JSON illisible")))
    }

    fn project_query(&self) -> Vec<(&'static str, String)> {
        self.project_id
            .iter()
            .map(|id| ("project_id", id.clone()))
            .collect()
    }

    async fn zones_page(
        &self,
        mut query: Vec<(&'static str, String)>,
        page: usize,
    ) -> Result<ZonesPage, ProviderError> {
        query.push(("page", page.to_string()));
        query.push(("page_size", ZONES_PAGE.to_string()));
        let value = self
            .call(ApiCall {
                method: Method::Get,
                path: &DNS_ZONES,
                query,
                body: None,
                operation: "dns-zones",
            })
            .await?;
        serde_json::from_value(value)
            .map_err(|_| ProviderError::invalid_response("dns-zones : réponse inattendue"))
    }

    async fn all_records(&self, zone: &ZoneRef) -> Result<Vec<ObservedRecord>, ProviderError> {
        let path = [
            DNS_ZONES[0],
            DNS_ZONES[1],
            DNS_ZONES[2],
            zone.name.as_str(),
            "records",
        ];
        let mut records = Vec::new();
        let mut page = 1;
        loop {
            let value = self
                .call(ApiCall {
                    method: Method::Get,
                    path: &path,
                    query: vec![
                        ("page", page.to_string()),
                        ("page_size", RECORDS_PAGE.to_string()),
                    ],
                    body: None,
                    operation: "records",
                })
                .await?;
            let list: RecordsPage = serde_json::from_value(value)
                .map_err(|_| ProviderError::invalid_response("records : réponse inattendue"))?;
            let count = list.records.len();
            records.extend(list.records.iter().map(|r| observed(&zone.name, r)));
            if records.len() > MAX_RECORDS {
                return Err(ProviderError::invalid_response(
                    "records : plus de 20 000 lignes",
                ));
            }
            if count == 0 || records.len() >= list.total_count || count < RECORDS_PAGE {
                return Ok(records);
            }
            page += 1;
        }
    }
}

#[derive(Deserialize)]
struct ZonesPage {
    #[serde(default)]
    total_count: usize,
    #[serde(default)]
    dns_zones: Vec<ApiZone>,
}

#[derive(Deserialize)]
struct ApiZone {
    domain: String,
    #[serde(default)]
    subdomain: String,
    #[serde(default)]
    ns: Vec<String>,
    #[serde(default)]
    ns_default: Vec<String>,
    #[serde(default)]
    status: String,
}

impl ApiZone {
    fn name(&self) -> String {
        if self.subdomain.is_empty() {
            canonical::name(&self.domain)
        } else {
            canonical::name(&format!("{}.{}", self.subdomain, self.domain))
        }
    }
}

#[derive(Deserialize)]
struct RecordsPage {
    #[serde(default)]
    total_count: usize,
    #[serde(default)]
    records: Vec<ApiRecord>,
}

#[derive(Deserialize)]
struct ApiRecord {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    r#type: String,
    #[serde(default)]
    data: String,
    #[serde(default)]
    ttl: u32,
    #[serde(default)]
    priority: u32,
    #[serde(default)]
    comment: Option<String>,
}

fn zone_status(status: &str) -> ProviderZoneStatus {
    match status {
        "active" => ProviderZoneStatus::Active,
        "pending" => ProviderZoneStatus::Pending,
        "locked" => ProviderZoneStatus::Locked,
        _ => ProviderZoneStatus::Error,
    }
}

/// Nom complet d'un nom relatif à la zone (apex : nom vide ou `@`).
fn fqdn(zone: &str, name: &str) -> String {
    let name = name.trim();
    if name.is_empty() || name == "@" {
        canonical::name(zone)
    } else if name.ends_with('.') {
        canonical::name(name)
    } else {
        canonical::name(&format!("{name}.{zone}"))
    }
}

/// Nom relatif à la zone d'un nom complet (apex : nom vide).
fn relative(zone: &str, fqdn: &str) -> String {
    let zone = canonical::name(zone);
    let fqdn = canonical::name(fqdn);
    if fqdn == zone {
        String::new()
    } else {
        fqdn.strip_suffix(&format!(".{zone}"))
            .map(str::to_string)
            .unwrap_or(fqdn)
    }
}

/// Ligne lue, en forme canonique.
fn observed(zone: &str, record: &ApiRecord) -> ObservedRecord {
    let kind = record.r#type.trim().to_ascii_uppercase();
    let words = record.data.split_whitespace().count();
    let presented = match kind.as_str() {
        "TXT" => canonical::txt_unquote(&record.data),
        "MX" if words == 1 => format!("{} {}", record.priority, record.data),
        "SRV" if words == 3 => format!("{} {}", record.priority, record.data),
        _ => record.data.clone(),
    };
    ObservedRecord {
        provider_id: record.id.chars().take(128).collect(),
        fqdn: fqdn(zone, &record.name),
        value: canonical::value(&kind, &presented),
        r#type: kind,
        ttl: i64::from(record.ttl),
        comment: record
            .comment
            .as_ref()
            .filter(|c| !c.is_empty())
            .map(|c| c.chars().take(MAX_COMMENT_CHARS).collect()),
    }
}

/// Valeur à écrire chez Scaleway (`data`, `priority`) d'une valeur canonique.
fn written(kind: &str, value: &str) -> (String, u32) {
    let parts: Vec<&str> = value.split(' ').collect();
    match kind {
        "TXT" => (canonical::txt_quote(value), 0),
        "CNAME" => (format!("{value}."), 0),
        "MX" | "SRV" => {
            let priority = parts.first().and_then(|p| p.parse().ok()).unwrap_or(0);
            (format!("{value}."), priority)
        }
        _ => (value.to_string(), 0),
    }
}

fn record_body(zone: &str, change: &SentChange) -> Value {
    let (data, priority) = written(&change.r#type, &change.value);
    json!({
        "name": relative(zone, &change.fqdn),
        "type": change.r#type,
        "data": data,
        "ttl": change.ttl,
        "priority": priority,
        "comment": change.comment,
    })
}

/// Corps de la modification groupée (jamais `clear`, jamais de création de zone).
fn changes_body(zone: &str, changes: &[SentChange]) -> Value {
    let changes: Vec<Value> = changes
        .iter()
        .map(|change| match change.action {
            ChangeAction::Set => json!({ "set": {
                "id": change.provider_id,
                "records": [record_body(zone, change)],
            }}),
            ChangeAction::Delete => json!({ "delete": { "id": change.provider_id } }),
            _ => json!({ "add": { "records": [record_body(zone, change)] } }),
        })
        .collect();
    json!({
        "changes": changes,
        "return_all_records": false,
        "disallow_new_zone_creation": true,
    })
}

/// Identifiant d'un ajout retrouvé parmi des lignes lues (nom, type, valeur et marque).
fn find_added<'a>(rows: &'a [ObservedRecord], change: &SentChange) -> Option<&'a str> {
    rows.iter()
        .find(|row| {
            row.fqdn == change.fqdn
                && row.r#type == change.r#type
                && row.value == change.value
                && row.comment.as_deref() == Some(change.comment.as_str())
        })
        .map(|row| row.provider_id.as_str())
}

#[async_trait]
impl DnsProvider for ScalewayDns {
    fn kind(&self) -> ProviderKind {
        ProviderKind::Scaleway
    }

    fn capabilities(&self) -> DnsCapabilities {
        DnsCapabilities {
            comment: true,
            batch: true,
            types: TYPES,
            txt_chunk: canonical::TXT_CHUNK_BYTES,
        }
    }

    async fn probe(&self) -> Result<AccountProbe, ProviderError> {
        let mut zones = Vec::new();
        let mut page = 1;
        loop {
            let list = self.zones_page(self.project_query(), page).await?;
            let count = list.dns_zones.len();
            zones.extend(list.dns_zones.iter().map(|zone| DiscoveredZone {
                name: zone.name(),
                status: zone.status.clone(),
            }));
            if count == 0
                || zones.len() >= list.total_count
                || count < ZONES_PAGE
                || zones.len() >= MAX_ZONES
            {
                zones.truncate(MAX_ZONES);
                return Ok(AccountProbe { zones });
            }
            page += 1;
        }
    }

    async fn zone(&self, zone: &ZoneRef) -> Result<ProviderZone, ProviderError> {
        let mut query = self.project_query();
        query.push(("dns_zone", zone.name.clone()));
        let list = self.zones_page(query, 1).await?;
        let wanted = canonical::name(&zone.name);
        let found = list
            .dns_zones
            .into_iter()
            .find(|candidate| candidate.name() == wanted)
            .ok_or_else(|| {
                ProviderError::new(
                    super::ProviderErrorClass::Permanent,
                    CODE_NOT_FOUND,
                    "dns-zones : zone absente du compte",
                )
            })?;
        let servers = if found.ns.is_empty() {
            &found.ns_default
        } else {
            &found.ns
        };
        Ok(ProviderZone {
            status: zone_status(&found.status),
            nameservers: servers.iter().map(|ns| canonical::name(ns)).collect(),
        })
    }

    async fn records(&self, zone: &ZoneRef) -> Result<Vec<ObservedRecord>, ProviderError> {
        self.all_records(zone).await
    }

    async fn apply(
        &self,
        zone: &ZoneRef,
        changes: &[SentChange],
    ) -> Result<Vec<Option<String>>, ProviderError> {
        if changes.is_empty() {
            return Ok(Vec::new());
        }
        let path = [
            DNS_ZONES[0],
            DNS_ZONES[1],
            DNS_ZONES[2],
            zone.name.as_str(),
            "records",
        ];
        let body = serde_json::to_vec(&changes_body(&zone.name, changes))
            .map_err(|_| ProviderError::invalid_response("records : corps illisible"))?;
        let body = self
            .send(ApiCall {
                method: Method::Patch,
                path: &path,
                query: Vec::new(),
                body: Some(body),
                operation: "records.patch",
            })
            .await?;
        // Écriture acceptée (2xx) : une réponse illisible ne la défait pas, les identifiants des
        // ajouts sont alors cherchés par relecture
        let returned: RecordsPage = serde_json::from_slice(&body).unwrap_or(RecordsPage {
            total_count: 0,
            records: Vec::new(),
        });
        let returned: Vec<ObservedRecord> = returned
            .records
            .iter()
            .map(|r| observed(&zone.name, r))
            .collect();
        let mut ids: Vec<Option<String>> = changes
            .iter()
            .map(|change| match change.action {
                ChangeAction::Add => find_added(&returned, change).map(str::to_string),
                _ => None,
            })
            .collect();
        // Ajouts absents de la réponse : relecture de la zone (identifiants retrouvés par la
        // marque lyxal: et la valeur exacte)
        let missing = changes
            .iter()
            .zip(&ids)
            .any(|(change, id)| change.action == ChangeAction::Add && id.is_none());
        if missing {
            match self.all_records(zone).await {
                Ok(rows) => {
                    for (change, id) in changes.iter().zip(ids.iter_mut()) {
                        if change.action == ChangeAction::Add && id.is_none() {
                            *id = find_added(&rows, change).map(str::to_string);
                        }
                    }
                }
                // Écriture faite, relecture en échec : identifiants laissés inconnus (issue
                // incertaine de ces ajouts, retrouvés par leur marque à la passe suivante)
                Err(error) => tracing::warn!(
                    code = error.code,
                    status = error.status,
                    "relecture après une écriture acceptée en échec"
                ),
            }
        }
        Ok(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(text: &str) -> SecretBytes {
        SecretBytes::new(text.as_bytes().to_vec()).expect("valeur")
    }

    #[test]
    fn credentials_are_read_strictly_and_never_shown() {
        let credentials = ScalewayCredentials::from_json(secret(
            r#"{ "secret_key": "11111111-2222-3333-4444-555555555555", "access_key": "SCWXXXXXXXXXXXXXXXXX" }"#,
        ))
        .expect("clé");
        let shown = format!("{credentials:?}");
        assert!(
            !shown.contains("1111") && !shown.contains("SCWX"),
            "{shown}"
        );
        assert!(shown.contains("[REDACTED]"));
        for refused in [
            r#"{ "secret_key": "k", "extra": 1 }"#,
            r#"{ "access_key": "SCW" }"#,
            r#"{ "secret_key": "" }"#,
            r#"{ "secret_key": "a b" }"#,
            "secret",
        ] {
            let error = ScalewayCredentials::from_json(secret(refused)).expect_err(refused);
            assert_eq!(error.code, "INFRA_CREDENTIALS_UNAVAILABLE");
            assert!(!error.detail.contains("secret\""), "{}", error.detail);
        }
    }

    #[test]
    fn names_are_relative_to_the_zone() {
        assert_eq!(fqdn("exemple.fr", ""), "exemple.fr");
        assert_eq!(fqdn("exemple.fr", "@"), "exemple.fr");
        assert_eq!(fqdn("exemple.fr", "_dmarc"), "_dmarc.exemple.fr");
        assert_eq!(fqdn("exemple.fr", "WWW"), "www.exemple.fr");
        assert_eq!(relative("exemple.fr", "exemple.fr"), "");
        assert_eq!(
            relative("exemple.fr", "a._domainkey.exemple.fr"),
            "a._domainkey"
        );
    }

    #[test]
    fn values_are_written_and_read_back_in_canonical_form() {
        let dkim = format!("v=DKIM1; k=rsa; p={}", "B".repeat(392));
        for (kind, value) in [
            ("A", "192.0.2.10"),
            ("AAAA", "2001:db8::5"),
            ("CNAME", "pages.example.net"),
            ("MX", "10 mx.exemple.fr"),
            ("SRV", "10 5 5060 sip.exemple.fr"),
            ("CAA", "0 issue \"letsencrypt.org\""),
            ("TXT", "v=spf1 a:mx.exemple.fr -all"),
            ("TXT", dkim.as_str()),
        ] {
            let (data, priority) = written(kind, value);
            let record = ApiRecord {
                id: "id".into(),
                name: "x".into(),
                r#type: kind.into(),
                data,
                ttl: 300,
                priority,
                comment: Some("lyxal:k".into()),
            };
            let row = observed("exemple.fr", &record);
            assert_eq!(row.value, value, "{kind}");
            assert_eq!(row.fqdn, "x.exemple.fr");
        }
        // MX écrit par une personne sans priorité dans data
        let record = ApiRecord {
            id: "h".into(),
            name: String::new(),
            r#type: "mx".into(),
            data: "mx.exemple.fr.".into(),
            ttl: 300,
            priority: 20,
            comment: None,
        };
        let row = observed("exemple.fr", &record);
        assert_eq!(
            (row.r#type.as_str(), row.value.as_str()),
            ("MX", "20 mx.exemple.fr")
        );
        assert_eq!(row.comment, None);
    }

    #[test]
    fn the_batch_never_clears_nor_creates_a_zone() {
        let change = |action, id: Option<&str>| SentChange {
            change: lyxal_surreal::RecordId::new("infra_change", "c"),
            action,
            record: lyxal_surreal::RecordId::new("infra_record", "r"),
            provider_id: id.map(str::to_string),
            fqdn: "www.exemple.fr".into(),
            r#type: "A".into(),
            value: "192.0.2.1".into(),
            ttl: 300,
            comment: "lyxal:r".into(),
        };
        let body = changes_body(
            "exemple.fr",
            &[
                change(ChangeAction::Add, None),
                change(ChangeAction::Set, Some("p1")),
                change(ChangeAction::Delete, Some("p2")),
            ],
        );
        assert_eq!(body["disallow_new_zone_creation"], true);
        assert_eq!(body["return_all_records"], false);
        assert_eq!(body["changes"][0]["add"]["records"][0]["name"], "www");
        assert_eq!(
            body["changes"][0]["add"]["records"][0]["comment"],
            "lyxal:r"
        );
        assert_eq!(body["changes"][1]["set"]["id"], "p1");
        assert_eq!(body["changes"][2]["delete"]["id"], "p2");
        assert!(!body.to_string().contains("clear"));
    }
}
