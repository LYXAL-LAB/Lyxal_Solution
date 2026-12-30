// SPDX-License-Identifier: AGPL-3.0-only

//! Objet session (RFC 8620 §2) et capacités du cœur, de WebSocket (RFC 8887 §3) et de VAPID
//! (RFC 9749 §3).

use std::collections::BTreeMap;
use std::fmt;

use serde::Serialize;
use serde_json::Value;

use super::method::COLLATION;
use super::request::CoreLimits;
use super::types::Id;

/// Capacité du cœur.
pub const CORE: &str = "urn:ietf:params:jmap:core";
/// Capacité WebSocket.
pub const WEBSOCKET: &str = "urn:ietf:params:jmap:websocket";
/// Capacité VAPID.
pub const WEBPUSH_VAPID: &str = "urn:ietf:params:jmap:webpush-vapid";

/// Capacité `urn:ietf:params:jmap:core`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreCapability {
    /// Bornes.
    #[serde(flatten)]
    pub limits: CoreLimits,
    /// Ordres des textes servis.
    pub collation_algorithms: [&'static str; 1],
}

impl CoreCapability {
    /// Capacité de ces bornes.
    pub fn new(limits: CoreLimits) -> Self {
        Self {
            limits,
            collation_algorithms: [COLLATION],
        }
    }
}

/// Capacité `urn:ietf:params:jmap:websocket`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebSocketCapability {
    /// Adresse `wss://`.
    pub url: String,
    /// Les notifications passent aussi par WebSocket.
    pub supports_push: bool,
}

/// Capacité `urn:ietf:params:jmap:webpush-vapid`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VapidCapability {
    /// Clé publique P-256 non compressée, en base64url sans remplissage.
    pub application_server_key: String,
}

/// Compte visible de la personne.
#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    /// Nom affiché.
    pub name: String,
    /// Compte propre à la personne.
    pub is_personal: bool,
    /// Compte en lecture seule.
    pub is_read_only: bool,
    /// Capacités du compte et leurs limites propres.
    pub account_capabilities: BTreeMap<&'static str, Value>,
}

/// Objet session.
#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    /// Capacités du serveur.
    pub capabilities: BTreeMap<&'static str, Value>,
    /// Comptes.
    pub accounts: BTreeMap<Id, Account>,
    /// Compte par défaut de chaque capacité.
    pub primary_accounts: BTreeMap<&'static str, Id>,
    /// Nom de connexion.
    pub username: String,
    /// Adresse des requêtes.
    pub api_url: String,
    /// Gabarit de téléchargement : `{accountId}`, `{blobId}`, `{type}`, `{name}`.
    pub download_url: String,
    /// Gabarit de téléversement : `{accountId}`.
    pub upload_url: String,
    /// Gabarit d'EventSource : `{types}`, `{closeafter}`, `{ping}`.
    pub event_source_url: String,
    /// État de cet objet, repris dans chaque réponse.
    pub state: String,
}

impl fmt::Debug for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Account").finish_non_exhaustive()
    }
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session")
            .field("accounts", &self.accounts.len())
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ecrit_l_objet_session() {
        // RFC 8620 §2.1, réduit à un compte
        let id = Id::new("A13824").unwrap();
        let session = Session {
            capabilities: BTreeMap::from([
                (
                    CORE,
                    serde_json::to_value(CoreCapability::new(CoreLimits::default())).unwrap(),
                ),
                (
                    WEBSOCKET,
                    // RFC 8887 §3
                    serde_json::to_value(WebSocketCapability {
                        url: "wss://server.example.com/jmap/ws/".into(),
                        supports_push: true,
                    })
                    .unwrap(),
                ),
                (
                    WEBPUSH_VAPID,
                    serde_json::to_value(VapidCapability {
                        application_server_key: "BA1Hxzyi".into(),
                    })
                    .unwrap(),
                ),
            ]),
            accounts: BTreeMap::from([(
                id.clone(),
                Account {
                    name: "john@example.com".into(),
                    is_personal: true,
                    is_read_only: false,
                    account_capabilities: BTreeMap::from([(CORE, json!({}))]),
                },
            )]),
            primary_accounts: BTreeMap::from([(CORE, id)]),
            username: "john@example.com".into(),
            api_url: "https://jmap.example.com/api/".into(),
            download_url: "https://jmap.example.com/{accountId}/{blobId}/{name}?accept={type}"
                .into(),
            upload_url: "https://jmap.example.com/upload/{accountId}/".into(),
            event_source_url:
                "https://jmap.example.com/?types={types}&closeafter={closeafter}&ping={ping}".into(),
            state: "75128aab4b1b".into(),
        };
        assert!(!format!("{session:?}").contains("john"));
        assert_eq!(
            serde_json::to_value(&session).unwrap(),
            json!({
                "capabilities": {
                    "urn:ietf:params:jmap:core": {
                        "maxSizeUpload": 50000000, "maxConcurrentUpload": 4,
                        "maxSizeRequest": 10000000, "maxConcurrentRequests": 4,
                        "maxCallsInRequest": 16, "maxObjectsInGet": 500, "maxObjectsInSet": 500,
                        "collationAlgorithms": ["i;ascii-casemap"]
                    },
                    "urn:ietf:params:jmap:websocket": {
                        "url": "wss://server.example.com/jmap/ws/", "supportsPush": true
                    },
                    "urn:ietf:params:jmap:webpush-vapid": {"applicationServerKey": "BA1Hxzyi"}
                },
                "accounts": {"A13824": {
                    "name": "john@example.com", "isPersonal": true, "isReadOnly": false,
                    "accountCapabilities": {"urn:ietf:params:jmap:core": {}}
                }},
                "primaryAccounts": {"urn:ietf:params:jmap:core": "A13824"},
                "username": "john@example.com",
                "apiUrl": "https://jmap.example.com/api/",
                "downloadUrl": "https://jmap.example.com/{accountId}/{blobId}/{name}?accept={type}",
                "uploadUrl": "https://jmap.example.com/upload/{accountId}/",
                "eventSourceUrl":
                    "https://jmap.example.com/?types={types}&closeafter={closeafter}&ping={ping}",
                "state": "75128aab4b1b"
            })
        );
    }
}
