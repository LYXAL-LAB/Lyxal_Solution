#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! `lyxal_outbound` : la seule façon, dans Lyxal OS, d'appeler un service extérieur en HTTP
//! (décisions L1 à L7 du plan des connecteurs). Bibliothèque Rust sans base de données, sans
//! table, sans fonction SurrealQL et sans code d'erreur : chaque module traduit les classes en
//! ses propres codes (`NOTIFICATION_*`, `INFRA_*`, `CONNECT_*`).
//!
//! * Trois régimes de destination ([`Destination`]) : fixe dans le code ([`FixedUrl`]), déclarée
//!   par une définition de connecteur, choisie par une personne (contrôle SSRF complet :
//!   [`forbidden_ip`], résolution vérifiée et épinglée) ;
//! * TLS par `lyxal_crypto::tls_client_config` seulement ; aucune redirection ; délais ; réponse
//!   bornée, `gzip` décodé dans la même limite ;
//! * débit ([`RateLimiter`]), reprises et `outcome_unknown` ([`RetryPolicy`], [`Effect`]),
//!   annulation ;
//! * authentification sans état ([`Auth`], [`auth::oauth2`], [`auth::github_app`],
//!   [`auth::session`], [`auth::sigv4`], [`auth::http_signature`], [`auth::vapid`]) ; secrets en
//!   [`lyxal_crypto::SecretString`], en-têtes sensibles, jamais journalisés.

pub mod auth;
pub mod client;
pub mod destination;
mod encoding;
pub mod error;
pub mod limiter;
pub mod resolve;
pub mod settings;

pub use auth::{
    basic_header, bearer_header, jws_compact, sensitive_header, Auth, HttpSignature,
    SigV4Credentials,
};
pub use client::{
    AttemptObserver, Body, BodyRead, Classifier, Effect, OutboundClient, OutboundRequest,
    OutboundResponse, WaitHeader, WaitUnit,
};
pub use destination::{Destination, FixedUrl, HostRule};
pub use error::{ErrorClass, Failure, OutboundError};
pub use limiter::RateLimiter;
pub use resolve::{forbidden_ip, HostResolver, StaticResolver, SystemResolver};
pub use settings::{HttpSettings, HttpVersion, RetryPolicy, MAX_RESPONSE_BYTES_LIMIT};

pub use reqwest::header;
pub use reqwest::{Method, Url};
pub use tokio_util::sync::CancellationToken;
