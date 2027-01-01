// SPDX-License-Identifier: AGPL-3.0-only

//! Serveur de courrier de Lyxal OS (module du Noyau Technique, licence `AGPL-3.0-only`).
//!
//! Les règles (domaines, comptes, adresses, dossiers, messages, quotas, droits) vivent dans les
//! fonctions SurrealQL `fn::mail_*`, installées par `lyxal_runtime` depuis `manifest.toml`. Ce
//! crate fournit :
//!
//! * les appels typés de ces fonctions ([`MailStore`], contrats dans [`models`]) ;
//! * le dépôt d'un message brut ([`MailIngest`] : lecture MIME par `lyxal_mail_proto`,
//!   écriture chiffrée par `lyxal_storage`, inscription) et sa lecture, entière ou par plage
//!   ([`MailContent`]) ;
//! * la remise d'un message reçu par SMTP ([`MailIngest::receive`], lot 5) : empreinte
//!   d'idempotence ([`delivery_key`]), ordre des inscriptions par compte dans le nœud et
//!   écriture groupée ([`AccountQueue`]) ;
//! * la maintenance ([`MailMaintenance`], exécutée par `lyxal_scheduler` sur l'hôte) ;
//! * le module [`MailModule`] et sa sonde [`MailHealthCheck`] ;
//! * le contrat réseau des sessions ([`net`], lot 3) : ce que l'hôte `lyxal-groupware` remet à
//!   un protocole pour chaque connexion acceptée. Les protocoles arrivent aux lots 5 à 12 ;
//! * le résolveur DNS du courrier ([`dns`], lot 5) et les contrôles d'authenticité ([`auth`],
//!   lot 5 : SPF, DKIM, DMARC, nom inverse, en-tête `Authentication-Results`) ;
//! * le serveur JMAP en lecture ([`jmap`], sous-lot 12c), sans HTTP ;
//! * la réception SMTP ([`smtp`], lot 5 : session du port 25, liste de blocage, bannissement)
//!   et la chaîne de remise ([`DeliveryPipeline`] : antivirus → anti-spam → filtres → index →
//!   chiffrement) ;
//! * l'étape anti-spam de la remise ([`spam`], lot 11, sous-lot 11c : moteur
//!   `lyxal_mail_proto::spam`, questions DNS par le résolveur du nœud, verdict par organisation,
//!   en-têtes `X-Spam-*`) ;
//! * les rapports DMARC et TLS reçus sur les adresses de rapport des domaines ([`report`],
//!   sous-lot 7a : lecture bornée par `lyxal_mail_proto::report`, inscription, compteurs) et le
//!   registre du nœud des connexions TLS de l'envoi pour les rapports à émettre (sous-lot 7b) ;
//! * les politiques TLS de l'envoi ([`tls_policy`], sous-lot 7b : MTA-STS, types d'échec de la
//!   RFC 8460).
//!
//! Provenance : voir `SOURCES.md` (code porté de Stalwart, transposé de Mox, écrit depuis les
//! RFC).

#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// `LyxalSurrealError` (erreur commune de `lyxal_surreal`) est rendue par les appels typés ;
// même règle que `lyxal_storage` : réduire cette erreur serait un changement de contrat.
#![allow(clippy::result_large_err)]

/// Identifiant du module (`id` de `manifest.toml`).
pub const MODULE_ID: &str = "lyxal_mail";

pub mod auth;
pub mod changes;
pub mod content;
pub mod delivery;
pub mod dkim;
pub mod dns;
pub mod dsn;
pub mod error;
pub mod grant;
pub mod imap;
pub mod ingest;
pub mod jmap;
pub mod login;
pub mod maintenance;
pub mod managesieve;
pub mod mime;
pub mod models;
pub mod module;
pub mod net;
pub mod outbound;
pub mod pop3;
pub mod push;
pub mod report;
pub mod search;
pub mod sieve;
pub mod smtp;
pub mod spam;
pub mod store;
pub mod submission;
pub mod tls_policy;

pub use content::{MailContent, OpenedContent};
pub use delivery::{
    delivery_key, AccountQueue, DeliveredMessage, DeliveryOutcome, DeliveryPipeline, QueueStats,
    MAX_BATCH,
};
pub use error::{MailError, MailResult};
pub use grant::{AccountGrant, MailboxGrant};
pub use ingest::{Delivery, MailIngest, ReceivedDelivery, MAIL_BUCKET};
pub use jmap::MailJmap;
pub use maintenance::{MailMaintenance, MaintenanceReport};
pub use mime::DeliveryFlags;
pub use module::{MailHealthCheck, MailModule, RequiredHost, REQUIRED_HOST_ABSENCE_LIMIT};
pub use push::{
    AppPasswordRevokedConsumer, PushParts, PushService, PushSettings, PushTransport, PushWorker,
    APP_PASSWORD_REVOKED_HANDLER, APP_PASSWORD_REVOKED_SUBSCRIPTION,
};
pub use report::{
    OutboundReportPoster, ReportIdentity, ReportIngest, ReportLedger, ReportLedgerWorker,
    ReportOutcome, ReportPoster, ReportSendReport, ReportSender, ReportTarget,
};
pub use search::{SearchIndex, SearchIndexWorker, SearchKeys, SearchSettings, SearchTerms};
pub use sieve::{AbsenceSkip, RejectOutcome, SieveEngine, SieveMetrics, SieveSettings, SkipReason};
pub use spam::{
    RetrainReport, SpamEngine, SpamEvidence, SpamLearning, SpamMetrics, SpamServices, SpamSettings,
    SpamTrainWorker, SpamTrainer, TrainReport,
};
pub use store::MailStore;
