//! Inventaire Scaleway, écrit d'après le SDK Go officiel
//! (`api/instance/v1/instance_sdk.go`, `api/ipam/v1/ipam_sdk.go`) :
//!
//! | Opération | Appel |
//! | :--- | :--- |
//! | `ips` (IPv4) | `GET /instance/v1/zones/{zone}/ips?project=…&page=…&per_page=50` |
//! | `ips` (IPv6) | `GET /ipam/v1/regions/{region}/ips?project_id=…&is_ipv6=true&page=…&page_size=50` |
//! | `set_reverse` (IPv4) | `PATCH /instance/v1/zones/{zone}/ips/{id}` : `{ "reverse": "<nom>" }`, `null` pour le nom par défaut |
//! | `set_reverse` (IPv6) | `GET` puis `PATCH /ipam/v1/regions/{region}/ips/{id}` : `{ "reverses": [{ "hostname", "address" }] }` (les noms des autres adresses du préfixe sont gardés) |
//! | `servers` | `GET /instance/v1/zones/{zone}/servers?…`, `GET /instance/v1/zones/{zone}/security_groups?…` |
//!
//! Zone et région : celles des réglages du compte (`default_zone`, `default_region`). Nom inverse
//! par défaut de l'hébergeur (absent, vide, ou `*.instances.scw.cloud`, `*.rev.poneytelecom.eu`) :
//! rendu `None`. Un préfixe IPv6 routé (`/64`) est suivi par l'adresse qu'un serveur y porte,
//! sinon par sa première adresse (`<préfixe>::1`). `smtp_blocked` : `enable_default_security`
//! du groupe de sécurité du serveur (un groupe inconnu compte comme bloquant). Rien d'autre n'est
//! écrit : ni serveur, ni groupe de sécurité, ni port 25 (ouverture par la console seulement).

use async_trait::async_trait;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use std::net::{Ipv4Addr, Ipv6Addr};

use super::ApiCall;
use super::ScalewayClient;
use crate::models::{IpVersion, ScalewaySettings};
use crate::provider::canonical;
use crate::provider::{HostingProvider, ProviderError, ProviderIp, ProviderIpRef, ProviderServer};
use lyxal_outbound::Method;

/// Taille d'une page des listes Instance et IPAM.
const PAGE: usize = 50;
/// Adresses gardées (contrat de `fn::infra_inventory_observe`).
const MAX_IPS: usize = 1000;
/// Serveurs gardés (contrat de `fn::infra_inventory_observe`).
const MAX_SERVERS: usize = 1000;
/// Pages lues au plus pour une liste (garde contre une pagination sans fin).
const MAX_PAGES: usize = 100;
/// Noms inverses par défaut de Scaleway (à confirmer aux essais réels).
const DEFAULT_REVERSE_SUFFIXES: &[&str] = &[".instances.scw.cloud", ".rev.poneytelecom.eu"];
/// Zone et région par défaut (réglages de création d'un compte).
const DEFAULT_ZONE: &str = "fr-par-1";
const DEFAULT_REGION: &str = "fr-par";

/// Adaptateur d'inventaire d'un compte Scaleway.
pub(crate) struct ScalewayHosting {
    client: ScalewayClient,
    project_id: Option<String>,
    zone: String,
    region: String,
}

#[derive(Deserialize)]
struct InstanceIps {
    #[serde(default)]
    ips: Vec<InstanceIp>,
}

#[derive(Deserialize)]
struct InstanceIp {
    id: String,
    #[serde(default)]
    address: Option<String>,
    #[serde(default)]
    reverse: Option<String>,
    #[serde(default)]
    server: Option<Reference>,
    #[serde(default)]
    zone: Option<String>,
}

#[derive(Deserialize)]
struct Reference {
    id: String,
}

#[derive(Deserialize)]
struct IpamIps {
    #[serde(default)]
    ips: Vec<IpamIp>,
}

#[derive(Deserialize)]
struct IpamIp {
    id: String,
    address: String,
    #[serde(default)]
    region: Option<String>,
    #[serde(default)]
    reverses: Vec<IpamReverse>,
}

#[derive(Debug, Clone, Deserialize)]
struct IpamReverse {
    #[serde(default)]
    hostname: String,
    #[serde(default)]
    address: Option<String>,
}

#[derive(Deserialize)]
struct InstanceServers {
    #[serde(default)]
    servers: Vec<InstanceServer>,
}

#[derive(Deserialize)]
struct InstanceServer {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    commercial_type: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    zone: Option<String>,
    #[serde(default)]
    public_ips: Vec<PublicIp>,
    #[serde(default)]
    public_ip: Option<PublicIp>,
    #[serde(default)]
    security_group: Option<Reference>,
}

#[derive(Deserialize)]
struct PublicIp {
    #[serde(default)]
    address: Option<String>,
}

#[derive(Deserialize)]
struct SecurityGroups {
    #[serde(default)]
    security_groups: Vec<SecurityGroup>,
}

fn blocked_by_default() -> bool {
    true
}

#[derive(Deserialize)]
struct SecurityGroup {
    id: String,
    /// Scaleway : vrai tant que le courrier sortant n'a pas été ouvert par la console.
    #[serde(default = "blocked_by_default")]
    enable_default_security: bool,
}

fn bounded(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

/// Nom inverse lu, en forme canonique ; nom par défaut de l'hébergeur (ou vide) : `None`.
pub(crate) fn reverse_name(value: Option<&str>) -> Option<String> {
    let name = canonical::name(value?);
    if name.is_empty()
        || DEFAULT_REVERSE_SUFFIXES
            .iter()
            .any(|suffix| name.ends_with(suffix))
    {
        return None;
    }
    Some(bounded(&name, 255))
}

/// Adresse IPv6 suivie d'un préfixe IPAM (`"2001:db8:1:2::/64"`) : l'adresse seule d'un
/// `/128`, sinon la première adresse du préfixe ; préfixe illisible : `None`.
pub(crate) fn ipv6_prefix(value: &str) -> Option<(Ipv6Addr, u8)> {
    let (address, length) = match value.split_once('/') {
        Some((address, length)) => (address, length.parse::<u8>().ok()?),
        None => (value, 128),
    };
    if length > 128 {
        return None;
    }
    let address = address.trim().parse::<Ipv6Addr>().ok()?;
    Some((address, length))
}

/// Vrai si `address` appartient au préfixe (`network`, `length`).
fn in_prefix(address: Ipv6Addr, network: Ipv6Addr, length: u8) -> bool {
    if length == 0 {
        return true;
    }
    let mask = u128::MAX << (128 - u32::from(length));
    (u128::from(address) & mask) == (u128::from(network) & mask)
}

/// Première adresse d'un préfixe (l'adresse seule d'un `/128`).
fn first_address(network: Ipv6Addr, length: u8) -> Ipv6Addr {
    if length >= 128 {
        return network;
    }
    let mask = if length == 0 {
        0
    } else {
        u128::MAX << (128 - u32::from(length))
    };
    Ipv6Addr::from((u128::from(network) & mask) | 1)
}

/// Adresse IPv4 canonique.
fn ipv4(value: &str) -> Option<String> {
    value
        .trim()
        .parse::<Ipv4Addr>()
        .ok()
        .map(|ip| ip.to_string())
}

/// Adresses publiques canoniques d'un serveur.
fn server_addresses(server: &InstanceServer) -> Vec<String> {
    let mut addresses: Vec<String> = server
        .public_ips
        .iter()
        .chain(server.public_ip.iter())
        .filter_map(|ip| ip.address.as_deref())
        .map(|address| canonical::value(if address.contains(':') { "AAAA" } else { "A" }, address))
        .collect();
    addresses.sort();
    addresses.dedup();
    addresses.truncate(64);
    addresses
}

impl ScalewayHosting {
    pub(crate) fn new(client: ScalewayClient, settings: &ScalewaySettings) -> Self {
        Self {
            client,
            project_id: settings.project_id.map(|id| id.to_string()),
            zone: settings
                .default_zone
                .clone()
                .unwrap_or_else(|| DEFAULT_ZONE.to_string()),
            region: settings
                .default_region
                .clone()
                .unwrap_or_else(|| DEFAULT_REGION.to_string()),
        }
    }

    /// Toutes les pages d'une liste (`items` : éléments d'une page lue) ; `size` : nom du
    /// paramètre de taille de page (`per_page` pour Instance, `page_size` pour IPAM).
    async fn pages<P: DeserializeOwned, T>(
        &self,
        path: &[&str],
        mut query: Vec<(&'static str, String)>,
        size: &'static str,
        operation: &'static str,
        max: usize,
        items: impl Fn(P) -> Vec<T>,
    ) -> Result<Vec<T>, ProviderError> {
        query.push((size, PAGE.to_string()));
        let mut all = Vec::new();
        for page in 1..=MAX_PAGES {
            let mut query = query.clone();
            query.push(("page", page.to_string()));
            let value = self
                .client
                .call(ApiCall {
                    method: Method::GET,
                    path,
                    query,
                    body: None,
                    operation,
                })
                .await?;
            let list: P = serde_json::from_value(value).map_err(|_| {
                ProviderError::invalid_response(format!("{operation} : réponse inattendue"))
            })?;
            let found = items(list);
            let count = found.len();
            all.extend(found);
            if all.len() > max {
                return Err(ProviderError::invalid_response(format!(
                    "{operation} : plus de {max} éléments"
                )));
            }
            if count < PAGE {
                return Ok(all);
            }
        }
        Err(ProviderError::invalid_response(format!(
            "{operation} : pagination sans fin"
        )))
    }

    fn instance_query(&self) -> Vec<(&'static str, String)> {
        self.project_id
            .iter()
            .map(|id| ("project", id.clone()))
            .collect()
    }

    async fn instance_ips(&self) -> Result<Vec<InstanceIp>, ProviderError> {
        let path = ["instance", "v1", "zones", self.zone.as_str(), "ips"];
        self.pages(
            &path,
            self.instance_query(),
            "per_page",
            "instance.ips",
            MAX_IPS,
            |list: InstanceIps| list.ips,
        )
        .await
    }

    async fn ipam_ips(&self) -> Result<Vec<IpamIp>, ProviderError> {
        let path = ["ipam", "v1", "regions", self.region.as_str(), "ips"];
        let mut query: Vec<(&'static str, String)> = self
            .project_id
            .iter()
            .map(|id| ("project_id", id.clone()))
            .collect();
        query.push(("is_ipv6", "true".to_string()));
        self.pages(
            &path,
            query,
            "page_size",
            "ipam.ips",
            MAX_IPS,
            |list: IpamIps| list.ips,
        )
        .await
    }

    async fn instance_servers(&self) -> Result<Vec<InstanceServer>, ProviderError> {
        let path = ["instance", "v1", "zones", self.zone.as_str(), "servers"];
        self.pages(
            &path,
            self.instance_query(),
            "per_page",
            "instance.servers",
            MAX_SERVERS,
            |list: InstanceServers| list.servers,
        )
        .await
    }

    async fn security_groups(&self) -> Result<Vec<SecurityGroup>, ProviderError> {
        let path = [
            "instance",
            "v1",
            "zones",
            self.zone.as_str(),
            "security_groups",
        ];
        self.pages(
            &path,
            self.instance_query(),
            "per_page",
            "instance.security_groups",
            MAX_SERVERS,
            |list: SecurityGroups| list.security_groups,
        )
        .await
    }

    async fn patch(
        &self,
        path: &[&str],
        body: Value,
        operation: &'static str,
    ) -> Result<(), ProviderError> {
        let body = serde_json::to_vec(&body).map_err(|_| {
            ProviderError::invalid_response(format!("{operation} : corps illisible"))
        })?;
        self.client
            .send(ApiCall {
                method: Method::PATCH,
                path,
                query: Vec::new(),
                body: Some(body),
                operation,
            })
            .await
            .map(|_| ())
    }
}

/// Adresse IPv6 suivie d'un préfixe IPAM et son nom inverse, d'après les serveurs connus.
fn ipam_entry(ip: &IpamIp, servers: &[(String, Vec<String>)]) -> Option<ProviderIp> {
    let (network, length) = ipv6_prefix(&ip.address)?;
    // Adresse qu'un serveur porte dans le préfixe, sinon la première du préfixe
    let held = servers.iter().find_map(|(id, addresses)| {
        addresses
            .iter()
            .filter_map(|a| a.parse::<Ipv6Addr>().ok())
            .find(|a| in_prefix(*a, network, length))
            .map(|a| (id.clone(), a))
    });
    let (server, address) = match held {
        Some((id, address)) => (Some(id), address),
        None => (None, first_address(network, length)),
    };
    let reverse = ip
        .reverses
        .iter()
        .find(|r| {
            r.address
                .as_deref()
                .and_then(|a| a.parse::<Ipv6Addr>().ok())
                .is_some_and(|a| a == address)
        })
        .and_then(|r| reverse_name(Some(&r.hostname)));
    Some(ProviderIp {
        provider_id: bounded(&ip.id, 128),
        address: address.to_string(),
        version: IpVersion::V6,
        provider_zone: None,
        region: ip.region.as_deref().map(|r| bounded(r, 32)),
        server,
        reverse,
    })
}

#[async_trait]
impl HostingProvider for ScalewayHosting {
    async fn ips(&self) -> Result<Vec<ProviderIp>, ProviderError> {
        let mut ips: Vec<ProviderIp> = self
            .instance_ips()
            .await?
            .into_iter()
            .filter_map(|ip| {
                // Adresses IPv4 seulement : les préfixes IPv6 routés sont lus dans IPAM
                let address = ipv4(ip.address.as_deref()?)?;
                Some(ProviderIp {
                    provider_id: bounded(&ip.id, 128),
                    address,
                    version: IpVersion::V4,
                    provider_zone: Some(bounded(ip.zone.as_deref().unwrap_or(&self.zone), 32)),
                    region: None,
                    server: ip.server.map(|s| bounded(&s.id, 128)),
                    reverse: reverse_name(ip.reverse.as_deref()),
                })
            })
            .collect();
        let ipam = self.ipam_ips().await?;
        if !ipam.is_empty() {
            let servers: Vec<(String, Vec<String>)> = self
                .instance_servers()
                .await?
                .iter()
                .map(|s| (bounded(&s.id, 128), server_addresses(s)))
                .collect();
            ips.extend(ipam.iter().filter_map(|ip| ipam_entry(ip, &servers)));
        }
        if ips.len() > MAX_IPS {
            return Err(ProviderError::invalid_response(
                "ips : plus de 1 000 adresses",
            ));
        }
        Ok(ips)
    }

    async fn set_reverse(
        &self,
        ip: &ProviderIpRef,
        reverse: Option<&str>,
    ) -> Result<(), ProviderError> {
        match ip.version {
            IpVersion::V4 => {
                let zone = ip.provider_zone.as_deref().unwrap_or(&self.zone);
                let path = [
                    "instance",
                    "v1",
                    "zones",
                    zone,
                    "ips",
                    ip.provider_id.as_str(),
                ];
                self.patch(&path, json!({ "reverse": reverse }), "instance.ips.patch")
                    .await
            }
            IpVersion::V6 => {
                let region = ip.region.as_deref().unwrap_or(&self.region);
                let path = [
                    "ipam",
                    "v1",
                    "regions",
                    region,
                    "ips",
                    ip.provider_id.as_str(),
                ];
                // Noms des autres adresses du préfixe gardés tels quels
                let current = self
                    .client
                    .call(ApiCall {
                        method: Method::GET,
                        path: &path,
                        query: Vec::new(),
                        body: None,
                        operation: "ipam.ips.get",
                    })
                    .await?;
                let current: IpamIp = serde_json::from_value(current).map_err(|_| {
                    ProviderError::invalid_response("ipam.ips.get : réponse inattendue")
                })?;
                let target = ip.address.parse::<Ipv6Addr>().ok();
                let mut reverses: Vec<Value> = current
                    .reverses
                    .iter()
                    .filter(|r| {
                        r.address
                            .as_deref()
                            .and_then(|a| a.parse::<Ipv6Addr>().ok())
                            != target
                    })
                    .map(|r| json!({ "hostname": r.hostname, "address": r.address }))
                    .collect();
                if let Some(name) = reverse {
                    reverses.push(json!({ "hostname": name, "address": ip.address }));
                }
                self.patch(&path, json!({ "reverses": reverses }), "ipam.ips.patch")
                    .await
            }
        }
    }

    async fn servers(&self) -> Result<Vec<ProviderServer>, ProviderError> {
        let servers = self.instance_servers().await?;
        let groups = self.security_groups().await?;
        Ok(servers
            .iter()
            .map(|server| {
                let group = server.security_group.as_ref();
                let smtp_blocked = group
                    .and_then(|g| groups.iter().find(|candidate| candidate.id == g.id))
                    .is_none_or(|g| g.enable_default_security);
                let state = bounded(&server.state, 32);
                ProviderServer {
                    provider_id: bounded(&server.id, 128),
                    name: bounded(&server.name, 255),
                    provider_zone: Some(bounded(server.zone.as_deref().unwrap_or(&self.zone), 32)),
                    state: if state.is_empty() {
                        "unknown".to_string()
                    } else {
                        state
                    },
                    commercial_type: bounded(&server.commercial_type, 64),
                    public_ips: server_addresses(server),
                    security_groups: group.map(|g| vec![bounded(&g.id, 128)]).unwrap_or_default(),
                    smtp_blocked,
                }
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_reverse_names_are_read_as_none() {
        assert_eq!(reverse_name(None), None);
        assert_eq!(reverse_name(Some("")), None);
        assert_eq!(
            reverse_name(Some("0b3a6f1e-3c1d.pub.instances.scw.cloud.")),
            None
        );
        assert_eq!(reverse_name(Some("51-15-1-2.rev.poneytelecom.eu")), None);
        assert_eq!(
            reverse_name(Some("SMTP.Exemple.FR.")).as_deref(),
            Some("smtp.exemple.fr")
        );
    }

    #[test]
    fn ipv6_prefixes_are_followed_by_one_address() {
        let (network, length) = ipv6_prefix("2001:DB8:1:2::/64").expect("préfixe");
        assert_eq!(length, 64);
        assert_eq!(
            first_address(network, length).to_string(),
            "2001:db8:1:2::1"
        );
        assert_eq!(
            first_address("2001:db8::5".parse().expect("adresse"), 128).to_string(),
            "2001:db8::5"
        );
        assert!(in_prefix(
            "2001:db8:1:2::abcd".parse().expect("adresse"),
            network,
            64
        ));
        assert!(!in_prefix(
            "2001:db8:1:3::1".parse().expect("adresse"),
            network,
            64
        ));
        assert!(ipv6_prefix("2001:db8::/129").is_none());
        assert!(ipv6_prefix("pas une adresse").is_none());
    }

    #[test]
    fn an_ipam_prefix_follows_the_address_of_its_server() {
        let ip = IpamIp {
            id: "ipam-1".into(),
            address: "2001:db8:1:2::/64".into(),
            region: Some("fr-par".into()),
            reverses: vec![
                IpamReverse {
                    hostname: "smtp.exemple.fr.".into(),
                    address: Some("2001:db8:1:2::25".into()),
                },
                IpamReverse {
                    hostname: "autre.exemple.fr".into(),
                    address: Some("2001:db8:1:2::1".into()),
                },
            ],
        };
        let servers = vec![("srv-1".to_string(), vec!["2001:db8:1:2::25".to_string()])];
        let held = ipam_entry(&ip, &servers).expect("adresse");
        assert_eq!(held.address, "2001:db8:1:2::25");
        assert_eq!(held.server.as_deref(), Some("srv-1"));
        assert_eq!(held.reverse.as_deref(), Some("smtp.exemple.fr"));
        let alone = ipam_entry(&ip, &[]).expect("adresse");
        assert_eq!(alone.address, "2001:db8:1:2::1");
        assert_eq!(alone.server, None);
        assert_eq!(alone.reverse.as_deref(), Some("autre.exemple.fr"));
        // Sans nom ni adresse dans l'affichage de mise au point
        let shown = format!("{held:?}");
        assert!(
            !shown.contains("2001") && !shown.contains("exemple"),
            "{shown}"
        );
    }

    #[test]
    fn servers_report_their_public_addresses_canonically() {
        let server: InstanceServer = serde_json::from_value(json!({
            "id": "srv-1",
            "name": "courrier-1",
            "commercial_type": "DEV1-S",
            "state": "running",
            "public_ips": [{ "address": "192.0.2.25" }, { "address": "2001:DB8:0:0::25" }],
            "public_ip": { "address": "192.0.2.25" },
            "security_group": { "id": "sg-1" }
        }))
        .expect("serveur");
        assert_eq!(server_addresses(&server), ["192.0.2.25", "2001:db8::25"]);
        let group: SecurityGroup = serde_json::from_value(json!({ "id": "sg-1" })).expect("groupe");
        assert!(group.enable_default_security);
    }
}
