//! Schémas spéciaux écrits une fois en Rust (décision L9) : la liste fermée de ce que
//! le binaire sait faire. Les données d'un connecteur les désignent par leur nom ; une définition
//! qui nomme un schéma absent d'ici est refusée à l'enregistrement
//! (`fn::connect_definition_register`, `CONNECT_DEFINITION_INVALID`). Ajouter une valeur = une
//! PR de `lyxal_connect` relue, jamais une publication à chaud.
//!
//! Exécutés par : OAuth et jetons ([`crate::oauth`], [`crate::tokens`]), moyens appliqués aux
//! requêtes et encodeurs ([`crate::client`], [`crate::encoder`]), signature des requêtes
//! ([`crate::signing`]), webhooks et abonnements ([`crate::webhook`], [`crate::subscriptions`]).

use lyxal_surreal::SurrealValue;

/// Moyens d'authentification (`kind` des données) : clé, Basic, Bearer, OAuth 2.0 (code,
/// `client_credentials`, compte de service), application GitHub, clé composée et AWS SigV4
/// (PR A7), jeton de session (lot M1).
pub const AUTH: &[&str] = &[
    "none",
    "api_key_header",
    "api_key_query",
    "api_key_form",
    "basic",
    "bearer",
    "oauth2_code",
    "oauth2_client_credentials",
    "oauth2_jwt_bearer",
    "github_app_installation",
    "composite_key",
    "aws_sigv4",
    "session",
];
/// Façons d'appliquer les identifiants à une requête (`apply` des données ; [`crate::client`]) :
/// les moyens qui obtiennent un jeton (`oauth2_*`, `github_app_installation`, `session`)
/// l'appliquent en `bearer` ; `composite_key`, `aws_sigv4` et `api_key_form` ne s'appliquent qu'à
/// leur propre moyen.
pub const APPLY: &[&str] = &[
    "none",
    "api_key_header",
    "api_key_query",
    "api_key_form",
    "basic",
    "bearer",
    "composite_key",
    "aws_sigv4",
];
/// Vérifications de la signature d'un webhook (`verification`, [`crate::webhook::verify`],
/// décision L43) : HMAC paramétré par la déclaration, signatures asymétriques (Ed25519, RS256)
/// à clé publique saisie, jeton partagé. Aucune valeur « sans vérification » : un webhook sans
/// signature ni jeton n'est jamais reçu.
pub const VERIFICATION: &[&str] = &["hmac", "ed25519", "rsa_sha256", "shared_token"];
/// Poignées de main d'un webhook (`handshake`) : `POST` (Slack, Microsoft, Google, Zoom,
/// Asana, Notion) ou `GET` (Meta, Dropbox, X).
pub const HANDSHAKE: &[&str] = &[
    "slack_url_verification",
    "ms_graph_validation_token",
    "google_channel_sync",
    "meta_hub_challenge",
    "dropbox_challenge",
    "zoom_url_validation",
    "asana_hook_secret",
    "twitter_crc",
    "notion_verification_token",
    "head_ok",
    "webhook_id_ping",
];
/// Poignées de main servies en `GET` (la réception accepte `GET` pour elles seulement).
pub const GET_HANDSHAKE: &[&str] = &["meta_hub_challenge", "dropbox_challenge", "twitter_crc"];
/// Encodeurs de corps nommés (`{ encoder, value }` d'une description de requête).
pub const ENCODER: &[&str] = &[
    "mime_base64url",
    "multipart_related",
    "multipart_form_data",
    "form_brackets",
];
/// Cycles de vie d'un abonnement chez le fournisseur (`subscription`,
/// [`crate::subscriptions`]) : canal `watch` de Google, abonnement de Microsoft Graph, point
/// d'arrivée Stripe créé par l'API (secret rendu une seule fois) ; pour le lot B (forme écrite
/// d'après la documentation des fournisseurs, confirmée à la PR B) : crochet de dépôt GitHub,
/// abonnement Shopify (GraphQL), webhook Brevo, abonnements Qonto et Pennylane.
pub const SUBSCRIPTION: &[&str] = &[
    "google_watch",
    "ms_graph_subscription",
    "stripe_webhook_endpoint",
    "github_hook",
    "shopify_webhook_subscription",
    "brevo_webhook",
    "qonto_webhook_subscription",
    "pennylane_webhook_subscription",
];
/// Signatures de chaque requête, en plus du jeton (`request_signature.scheme` d'un moyen,
/// [`crate::signing`], décision L50) : signature HTTP `rsa-sha256` du brouillon « Signing HTTP
/// Messages » (`lyxal_outbound::HttpSignature`), par la clé privée de l'application.
pub const SIGNATURE: &[&str] = &["http_signature_rsa_sha256"];

/// Schémas spéciaux connus du binaire, remis à `fn::connect_definition_register`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct Schemes {
    /// Moyens d'authentification.
    pub auth: Vec<String>,
    /// Façons d'appliquer les identifiants.
    pub apply: Vec<String>,
    /// Vérifications de signature.
    pub verification: Vec<String>,
    /// Poignées de main.
    pub handshake: Vec<String>,
    /// Encodeurs de corps.
    pub encoder: Vec<String>,
    /// Cycles de vie d'abonnement.
    pub subscription: Vec<String>,
    /// Signatures des requêtes.
    pub signature: Vec<String>,
}

impl Schemes {
    /// Schémas de ce binaire.
    pub fn binary() -> Self {
        let own = |list: &[&str]| list.iter().map(|s| (*s).to_string()).collect();
        Self {
            auth: own(AUTH),
            apply: own(APPLY),
            verification: own(VERIFICATION),
            handshake: own(HANDSHAKE),
            encoder: own(ENCODER),
            subscription: own(SUBSCRIPTION),
            signature: own(SIGNATURE),
        }
    }
}
