//! Schémas spéciaux écrits une fois en Rust (décision L9, plan §7.3) : la liste fermée de ce que
//! le binaire sait faire. Les données d'un connecteur les désignent par leur nom ; une définition
//! qui nomme un schéma absent d'ici est refusée à l'enregistrement
//! (`fn::connect_definition_register`, `CONNECT_DEFINITION_INVALID`). Ajouter une valeur = une
//! PR de `lyxal_connect` relue, jamais une publication à chaud.
//!
//! Exécutés par : OAuth et jetons ([`crate::oauth`], [`crate::tokens`]), moyens appliqués aux
//! requêtes et encodeurs ([`crate::client`], [`crate::encoder`]), webhooks et abonnements
//! ([`crate::webhook`], [`crate::subscriptions`]).

use lyxal_surreal::SurrealValue;

/// Moyens d'authentification (`kind` et `apply` des données).
pub const AUTH: &[&str] = &[
    "none",
    "api_key_header",
    "api_key_query",
    "basic",
    "bearer",
    "oauth2_code",
    "oauth2_client_credentials",
    "oauth2_jwt_bearer",
];
/// Vérifications de la signature d'un webhook (`verification`, [`crate::webhook::verify`]).
/// Aucune valeur « sans vérification » : un webhook sans signature ni jeton n'est jamais reçu.
pub const VERIFICATION: &[&str] = &["stripe_v1", "slack_v0", "hmac_sha256_hex", "shared_token"];
/// Poignées de main d'un webhook (`handshake`).
pub const HANDSHAKE: &[&str] = &[
    "slack_url_verification",
    "ms_graph_validation_token",
    "google_channel_sync",
];
/// Encodeurs de corps nommés (`{ encoder, value }` d'une description de requête).
pub const ENCODER: &[&str] = &["mime_base64url", "multipart_related", "multipart_form_data"];
/// Cycles de vie d'un abonnement chez le fournisseur (`subscription`,
/// [`crate::subscriptions`]) : canal `watch` de Google, abonnement de Microsoft Graph, point
/// d'arrivée Stripe créé par l'API (secret rendu une seule fois).
pub const SUBSCRIPTION: &[&str] = &[
    "google_watch",
    "ms_graph_subscription",
    "stripe_webhook_endpoint",
];

/// Schémas spéciaux connus du binaire, remis à `fn::connect_definition_register`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct Schemes {
    /// Moyens d'authentification.
    pub auth: Vec<String>,
    /// Vérifications de signature.
    pub verification: Vec<String>,
    /// Poignées de main.
    pub handshake: Vec<String>,
    /// Encodeurs de corps.
    pub encoder: Vec<String>,
    /// Cycles de vie d'abonnement.
    pub subscription: Vec<String>,
}

impl Schemes {
    /// Schémas de ce binaire.
    pub fn binary() -> Self {
        let own = |list: &[&str]| list.iter().map(|s| (*s).to_string()).collect();
        Self {
            auth: own(AUTH),
            verification: own(VERIFICATION),
            handshake: own(HANDSHAKE),
            encoder: own(ENCODER),
            subscription: own(SUBSCRIPTION),
        }
    }
}
