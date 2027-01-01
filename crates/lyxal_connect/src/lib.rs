#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! `lyxal_connect` : connecteurs vers les services extérieurs (Google, Microsoft, Slack, Stripe,
//! HTTP générique…) — catalogue de paquets de connecteurs (opérations déclarées, cas
//! particuliers en SurrealQL), installation à l'activation, publication à chaud, applications
//! OAuth, connexions par organisation, parcours d'autorisation, renouvellement réservé des
//! jetons, webhooks entrants, déclencheurs par interrogation.
//!
//! Le métier lié aux données vit dans les fonctions SurrealQL `fn::connect_*` (installées par
//! `lyxal_runtime` depuis `manifest.toml`). Un connecteur est un **paquet** `connectors/<id>/`
//! (décisions L33 à L35) : en-tête `connector.json`, opérations déclarées par service
//! (`services/<service>.json`, lues par les fonctions pures du module
//! `fn::connect_declared_request` et `fn::connect_declared_response`), et fonctions propres
//! pour les cas particuliers (`functions/*.surql`, `fn::connect_op_<id>_v<majeure>_*`). Ce crate
//! fournit :
//!
//! * [`ConnectStore`] : un appel typé d'une ligne par fonction publique ;
//! * [`ConnectorPackage`] : le contrôle d'un paquet (disposition, JSON fermé, déclarations) et
//!   [`ConnectorChecker`] celui de ses fichiers SurrealQL sur liste blanche (le seul endroit de
//!   ces règles : CI, enregistrement, installation, publication) ;
//! * [`PackageRegistry`] : enregistrement des paquets au catalogue à la release (rien
//!   d'installé, décision L36) ; [`DefinitionInstaller`] : installation à l'activation et
//!   publication à chaud dans une seule transaction, version et empreinte gardées ;
//! * [`ConnectClient`] : exécution d'une opération (préparation, fonctions du connecteur,
//!   transport par `lyxal_outbound`, classes traduites en codes `CONNECT_*`, pagination par
//!   `next`), essai d'une connexion et opération « qui suis-je » ; [`Catalog`] : profils
//!   d'exécution et recherche dans le catalogue ;
//! * [`ConnectorRunner`] : appel des fonctions d'un connecteur sous l'accès sans droits
//!   `lyxal_connect_runner`, avec un délai d'instruction, et contrôle de la description de
//!   requête rendue ([`RequestDescription`]) ;
//! * [`OAuthFlow`] : parcours d'autorisation OAuth (PKCE S256, témoin de navigateur, échange du
//!   code par `lyxal_outbound`, jetons rangés dans `lyxal_secrets` en `managed_token`) ;
//! * [`TokenSource`] : jetons d'accès (cache par nœud, renouvellement réservé à génération) ;
//! * [`Connections`] : connexions par clé, Basic, Bearer, compte de service ou parties d'un jeton
//!   de session (valeur rangée dans `lyxal_secrets`), révocation ou déconnexion chez le
//!   fournisseur au mieux, suppression et destruction du secret ;
//! * [`session`] : gabarit de l'en-tête du jeton (`token_template`) et jeton de session (appel
//!   de connexion déclaré, composé des parties saisies ; jeton gardé en mémoire par nœud) ;
//! * [`WebhookReceiver`] : réception des webhooks (débit, adresse opaque, poignées de main,
//!   vérification par le schéma nommé du déclencheur, boîte d'arrivée dédoublonnée) ;
//!   [`Webhooks`] : création et suppression des points d'arrivée (secret de signature dans
//!   `lyxal_secrets`, détruit aussitôt), abonnements chez les fournisseurs
//!   ([`subscriptions`] : canal Google, abonnement Microsoft Graph, point d'arrivée Stripe) ;
//! * [`Triggers`] et [`PollHandler`] : déclencheurs par interrogation (abonnements, tâche
//!   `connect.poll` : réservation à génération, opération de liste par [`ConnectClient`], page
//!   par page, nouveautés rangées dans la boîte d'arrivée et signalées) ;
//! * [`tasks`] : tâches `connect.refresh`, `connect.webhook_renew` et
//!   `connect.catalog_install` (handlers) et planifications ;
//! * [`ConnectMetrics`] : mesures du nœud (appels, durées, renouvellements, webhooks, passes)
//!   exportées par l'hôte, et [`UsageLedger`] / [`UsageWorker`] : compteurs par organisation
//!   cumulés en mémoire et écrits une fois par minute dans `connect_usage` ;
//! * [`ConnectHealthCheck`] : sonde (résumé, mode strict de la base, sans `INFO FOR DB`) ;
//! * [`ConnectModule`] : le module pour `lyxal_runtime`.
//!
//! Tout appel HTTP sortant passe par `lyxal_outbound` : adresses fixes des points OAuth,
//! destinations déclarées par les données d'un connecteur, ou choisie (connecteur HTTP générique,
//! contrôle SSRF complet).

// `LyxalSurrealError` (erreur commune de `lyxal_surreal`) est rendue par les fonctions de ce
// crate ; même règle que `lyxal_infra` et `lyxal_storage`.
#![allow(clippy::result_large_err)]

pub mod address;
pub mod body_key;
pub mod catalog;
pub mod checker;
pub mod client;
pub mod composite;
pub mod connections;
mod credentials;
pub mod encoder;
pub mod endpoints;
pub mod error;
pub mod health;
pub mod installer;
pub mod models;
pub mod module;
mod multipart;
pub mod oauth;
pub mod package;
pub mod polling;
pub mod redact;
mod redirect;
pub mod request;
pub mod response;
pub mod runner;
pub mod schemes;
pub mod session;
pub mod signing;
pub mod store;
pub mod subscriptions;
pub mod tasks;
pub mod token_params;
pub mod tokens;
pub mod usage;
pub mod webhook;
pub mod webhooks;

pub use catalog::{Catalog, Profile, RateLevel, RateSpec};
pub use checker::{ConnectorChecker, Violation};
pub use client::{
    Account, CallTimings, ClientParts, ConnectClient, DefinitionRef, ExecuteError, ExecuteOutput,
    ExecuteRequest, TestOutcome, MAX_PAGES,
};
pub use connections::{
    AppInstallationConnectionParams, Connections, ServiceAccountConnectionParams,
};
pub use credentials::StaticCredentials;
pub use endpoints::{Endpoints, OAuthPoint};
pub use error::{ConnectError, ConnectResult};
pub use health::{ConnectHealthCheck, CONNECT_TABLES};
pub use installer::{
    DefinitionInstaller, InstallOutcome, PackageOutcome, PackageRegistry, RegisterCounts,
    ReinstallCounts,
};
pub use module::{
    release_packages, ConnectModule, EmbeddedPackage, ABBY, ACTIVECAMPAIGN, ACUITY, AGORAPULSE,
    AIRCALL, AIRTABLE, ALGOLIA, ALMA, ANKORSTORE, ANNUAIRE_ADMINISTRATION, API_CARTO, API_GEO,
    ASANA, ATTIO, AVIS_VERIFIES, AXONAUT, BACK_MARKET, BAMBOOHR, BASEROW, BATCH, BDNB, BEDS24,
    BITBUCKET, BITLY, BOAMP, BODACC, BOX, BOXTAL, BREVO, BRIDGE, BUFFER, CALENDLY, CAL_COM,
    CHARGEBEE, CHIFT, CHORUS_PRO, CLICKUP, CLOSE, CLOUDBEDS, COLISSIMO, CONFLUENCE, CRISP,
    CUSTOMER_IO, DASHDOC, DATA_ADEME, DATA_ECONOMIE, DATA_FAIR, DATA_LAPOSTE, DENDREO, DISCORD,
    DOCUSEAL, DOCUSIGN, DOLIBARR, DROPBOX, DROPBOX_SIGN, DROPCONTACT, EBAY, EDUSIGN, EVOLIZ,
    FACTORIAL, FATHOM, FIGMA, FINTECTURE, FOLK, FRESHDESK, FRESHSERVICE, FRONT, GEOPLATEFORME,
    GITHUB, GITLAB, GOCARDLESS, GOODFLAG, GOOGLE, GRIST, GUESTY, HELLOASSO, HIBOB, HOSTAWAY, HTTP,
    HUBRISE, HUBSPOT, HUNTER, IADVIZE, INFOMANIAK, INFO_FINANCIERE, INNOVORDER, INPI_RNE, INQOM,
    INSEE_MELODI, INSEE_METADONNEES, INSEE_SERIES, INSEE_SIRENE, INTERCOM, JIRA, JOTFORM,
    JOURNAL_OFFICIEL, JOURS_FERIES, JUDILIBRE, KIZEO_FORMS, KLAVIYO, LA_BONNE_ALTERNANCE,
    LA_GROWTH_MACHINE, LEARNING360, LEGIFRANCE, LEMLIST, LENGOW, LIGHTSPEED_RESTAURANT,
    LIGHTSPEED_RETAIL, LINEAR, LIVESTORM, LUCCA, MAGENTO, MAILCHIMP, MAILERLITE, MAILGUN, MAILJET,
    MAPOTEMPO, MENTION, MEWS, MICROSOFT, MIRO, MOLLIE, MONDAY, MON_ENTREPRISE, MOODLE, MYUNISOFT,
    NOCRM, NOTION, OCTOPUSH, ODOO, OPENDATASOFT, OPEN_URSSAF, OVHCLOUD, PANDADOC, PARTOO, PAYFIT,
    PAYPAL, PAYPLUG, PDFMONKEY, PENNYLANE, PERSONIO, PINTEREST, PIPEDRIVE, POSTHOG, PRESTASHOP,
    PROCORE, QONTO, QUICKBOOKS, RECHERCHE_ENTREPRISES, RECRUITEE, RELEASE_CONNECTORS, RINGOVER,
    RNB, SAGE_ACCOUNTING, SAGE_ACTIVE, SALESFORCE, SAMSARA, SCALEWAY, SELLSY, SENDCLOUD, SENDGRID,
    SHIPPO, SHOPIFY, SLACK, SMARTSHEET, SMSMODE, SPENDESK, SQUARE, STANCER, STRIPE, SUMUP,
    SURVEYMONKEY, SWAN, SYNCHROTEAM, SYSTEME_IO, TALEEZ, TALLY, TEAMTAILOR, TEST_AUTH,
    TEST_DISCOVERY, TEST_ECHO, TEST_GRAPHQL, TEST_OPENAPI, TEST_REGION, TEST_SHOP, TEST_STONE,
    THEFORK, TODOIST, TRELLO, TRUSTPILOT, TWILIO, TYPEFORM, UNIVERSIGN, UPS,
    URSSAF_TIERS_PRESTATION, VOSFACTURES, WEBFLOW, WEBHOOK, WEBSTAT, WEDOF, WEEZEVENT,
    WELCOME_TO_THE_JUNGLE, WHATSAPP, WOOCOMMERCE, WORDPRESS, WORKABLE, XERO, YOUSIGN, YUMAN,
    ZENDESK, ZOHO_CRM, ZOOM,
};
pub use oauth::{
    CallbackOutcome, CallbackRequest, OAuthFlow, StartRequest, Started, CALLBACK_PATH,
};
pub use package::{ConnectorPackage, GENERATION_FILES};
pub use polling::{PollCounts, PollHandler, Triggers, PAGES_PER_PASS, POLL_TASK};
pub use request::{RequestBody, RequestDescription, RequestRules};
pub use runner::{ConnectorRunner, RunnerKey, RUNNER_ACCESS};
pub use schemes::Schemes;
pub use store::ConnectStore;
pub use tasks::{CatalogInstallHandler, PurgeHandler, RefreshHandler, WebhookRenewHandler};
pub use tokens::{AccessToken, RefreshOutcome, TokenSettings, TokenSource};
pub use usage::{
    CallOutcome, CallSeries, ConnectMetrics, ConnectMetricsSnapshot, FlushReport, LedgerMetrics,
    PollMetrics, RefreshMetrics, UsageLedger, UsageWorker, WebhookMetrics,
};
pub use webhook::{
    Incoming, Opened, RateLimits, Reply, WebhookCounts, WebhookReceiver, WebhookStats, WEBHOOK_PATH,
};
pub use webhooks::{
    CleanupCounts, PreviousCounts, WebhookCreatedOutcome, WebhookRequest, WebhookRotateOutcome,
    WebhookRotateRequest, WebhookUrlRevealed, Webhooks,
};

/// Consommateur annoncé à `lyxal_secrets` (fiches des secrets des connexions et des applications).
pub const SECRETS_CONSUMER: &str = MODULE_ID;

/// Identifiant du module (égal à `id` de `manifest.toml`).
pub const MODULE_ID: &str = "lyxal_connect";
