// SPDX-License-Identifier: AGPL-3.0-only

//! Services des modules hébergés (décision M13 du lot 4) : coffre-fort (clé maîtresse et clés
//! des fichiers), supports de stockage et antivirus, planificateur (planificateur élu,
//! exécuteurs, registre des handlers), courrier (dépôt, lecture, maintenance) et leurs sondes.
//!
//! La maintenance de `lyxal_mail` est une tâche `handler` de `lyxal_scheduler`
//! (`mail.maintenance`, `seeds/groupware_tasks.surql`) : seul un nœud de cet hôte a son code, et
//! donc la réserve. Les tâches de `lyxal-server` (purge de `lyxal_auth`, nettoyage du stockage,
//! maintenance du coffre-fort) restent réservées par ses nœuds : sur une base partagée, ce sont
//! elles qui retirent les octets des fichiers supprimés du courrier et rescellent leurs clés.

use crate::calendar::{
    self, CalendarHost, CalendarMaintenanceHandler, CALENDAR_MAINTENANCE_EVERY,
    CALENDAR_MAINTENANCE_SCHEDULE, CALENDAR_MAINTENANCE_TASK,
};
use crate::config::{GroupwareConfig, ENV_PREFIX};
use crate::contacts::{
    self, ContactsHost, ContactsMaintenanceHandler, CONTACTS_MAINTENANCE_EVERY,
    CONTACTS_MAINTENANCE_SCHEDULE, CONTACTS_MAINTENANCE_TASK,
};
use crate::dav::DavService;
use crate::error::GroupwareError;
use crate::login::{app_logins, mail_authenticator, AppLogins};
use async_trait::async_trait;
use lyxal_calendar::{
    CalendarMaintenance, CalendarReminderWorker, CalendarScheduleWorker, CalendarStore,
    InvitationMail, MailOutcomeConsumer, ReceivedMailConsumer, ScheduleSignal,
};
use lyxal_contacts::{ContactsMaintenance, ContactsStore};
use lyxal_event::EventSubscription;
use lyxal_host::database::Database;
use lyxal_host::services::{master_keys, storage_backends, storage_scanner};
use lyxal_i18n::{I18nStore, Translator};
use lyxal_mail::auth::EmbeddedSuffixList;
use lyxal_mail::changes::{ChangeHub, ChangesWorker};
use lyxal_mail::dkim::{DkimKeyCache, DkimProvisioner, ProvisionReport};
use lyxal_mail::dns::{DnssecMode, DnssecProbeWorker, HickoryResolver, MailResolver};
use lyxal_mail::imap::{ImapHandler, ImapServices};
use lyxal_mail::managesieve::{ManageSieveHandler, ManageSieveServices};
use lyxal_mail::net::MemoryBudget;
use lyxal_mail::outbound::{OutboundDispatcher, OutboundMetrics, OutboundServices};
use lyxal_mail::pop3::{Pop3Handler, Pop3Services};
use lyxal_mail::smtp::{BlockList, BlockRefreshWorker, SmtpInboundHandler, SmtpServices};
use lyxal_mail::submission::SubmissionHandler;
use lyxal_mail::tls_policy::{
    OutboundPolicyFetcher, PolicyFetcher, StsCoverage, StsRefreshReport, StsRefresher,
};
use lyxal_mail::SieveEngine;
use lyxal_mail::{
    AppPasswordRevokedConsumer, PushParts, PushService, PushTransport, PushWorker,
    APP_PASSWORD_REVOKED_HANDLER, APP_PASSWORD_REVOKED_SUBSCRIPTION,
};
use lyxal_mail::{
    DeliveryPipeline, MailContent, MailError, MailHealthCheck, MailIngest, MailMaintenance,
    MailStore, MaintenanceReport, OutboundReportPoster, ReportLedger, ReportLedgerWorker,
    ReportPoster, ReportSendReport, ReportSender, RequiredHost, SearchIndex, SearchIndexWorker,
};
use lyxal_runtime::health::ModuleHealthCheck;
use lyxal_runtime::lock::SurrealLeaderLeaseManager;
use lyxal_runtime::presence::PresenceStore;
use lyxal_runtime::LyxalRuntime;
use lyxal_scheduler::models::{
    HealthParams, Overlap, ScheduleCreateParams, ScheduleSpec, SchedulerValue,
};
use lyxal_scheduler::{
    HandlerRegistry, RunContext, SchedulerClient, SchedulerEngine, SchedulerExecutorWorker,
    SchedulerHealthCheck, SchedulerLeaderWorker, SchedulerStore, TaskFailure, TaskHandler,
    TaskOutput,
};
use lyxal_secrets::{FileKeys, SecretsClient, SecretsHealthCheck, SecretsStore};
use lyxal_storage::models::EncryptedBucketExistsParams;
use lyxal_storage::{StorageHealthCheck, StorageService, StorageStore};
use std::sync::Arc;
use std::time::Duration;
use surrealdb::types::{Object, SurrealValue};

/// Essais d'un événement de révocation avant sa mise de côté.
const REVOKED_ATTEMPTS: u32 = 10;
/// Hôte qui exécute, sur la base partagée, le nettoyage du stockage et la maintenance du
/// coffre-fort (octets des messages effacés, rescellement des clés des fichiers).
pub const SERVER_HOST_ID: &str = "lyxal_server";
/// Éléments traités par paquet par la maintenance des agendas, des contacts et des clés DKIM.
const MAINTENANCE_BATCH: u32 = 200;
/// Éléments traités par paquet par la maintenance du courrier : chaque suppression coûte de 4 à
/// 30 ms sur disque, un paquet reste une transaction courte.
const MAIL_MAINTENANCE_BATCH: u32 = 100;

/// Tâche de fond de l'hôte : maintenance de `lyxal_mail`.
pub const MAIL_MAINTENANCE_TASK: &str = "mail.maintenance";
/// Planification de l'installation de la maintenance du courrier.
pub const MAIL_MAINTENANCE_SCHEDULE: &str = "mail-maintenance";
/// Intervalle entre deux passages de la maintenance du courrier.
const MAIL_MAINTENANCE_EVERY: Duration = Duration::from_secs(600);
/// Décalage aléatoire maximal de chaque échéance.
const JITTER: Duration = Duration::from_secs(30);
/// Tâche de fond de l'hôte : clés DKIM des domaines (création, activation par le DNS).
pub const MAIL_DKIM_TASK: &str = "mail.dkim_provision";
/// Planification de l'installation de `mail.dkim_provision`.
pub const MAIL_DKIM_SCHEDULE: &str = "mail-dkim-provision";
/// Intervalle entre deux passages de `mail.dkim_provision`.
const MAIL_DKIM_EVERY: Duration = Duration::from_secs(600);
/// Tâche de fond de l'hôte : relecture des politiques MTA-STS des domaines destinataires.
pub const MAIL_STS_REFRESH_TASK: &str = "mail.sts_refresh";
/// Planification de l'installation de `mail.sts_refresh`.
pub const MAIL_STS_REFRESH_SCHEDULE: &str = "mail-sts-refresh";
/// Intervalle entre deux passages de `mail.sts_refresh` (plan du lot 7, §14.2).
const MAIL_STS_REFRESH_EVERY: Duration = Duration::from_secs(3600);
/// Tâche de fond de l'hôte : envoi des rapports DMARC et TLS émis (sous-lot 7c).
pub const MAIL_REPORT_SEND_TASK: &str = "mail.report_send";
/// Planification de l'installation de `mail.report_send`.
pub const MAIL_REPORT_SEND_SCHEDULE: &str = "mail-report-send";
/// Intervalle entre deux passages de `mail.report_send` (plan du lot 7, §7.4).
const MAIL_REPORT_SEND_EVERY: Duration = Duration::from_secs(3600);
/// Tâche de fond de l'hôte : réentraînement anti-spam (lot 11, sous-lot 11d).
pub const MAIL_SPAM_RETRAIN_TASK: &str = "mail.spam_retrain";
/// Planification de l'installation de `mail.spam_retrain`.
pub const MAIL_SPAM_RETRAIN_SCHEDULE: &str = "mail-spam-retrain";
/// Intervalle entre deux passages de `mail.spam_retrain` (plan du lot 11, §4.4).
const MAIL_SPAM_RETRAIN_EVERY: Duration = Duration::from_secs(12 * 3600);

/// Services du courrier rendus à l'hôte (et aux protocoles des lots suivants).
#[derive(Clone)]
pub struct MailHost {
    /// Appels typés sur la session système de l'hôte.
    pub system: MailStore,
    /// Dépôt des messages (seul chemin d'écriture d'un message).
    pub ingest: MailIngest,
    /// Lecture des messages, entière ou par plage.
    pub content: MailContent,
    /// Index plein texte, s'il est actif sur ce nœud.
    pub search: Option<SearchIndex>,
    /// Stockage de l'hôte (session système, fichiers chiffrés) : contenus des envois déposés.
    pub storage: StorageService,
    /// Maintenance, exécutée par la tâche `mail.maintenance`.
    pub maintenance: MailMaintenance,
    /// Réception SMTP du nœud (écoutes `smtp`), si une écoute `smtp` est déclarée.
    pub smtp: Option<SmtpInboundHandler>,
    /// Dépôt authentifié du nœud (écoutes `submission`), si une écoute `submission` est déclarée.
    pub submission: Option<SubmissionHandler>,
    /// IMAP du nœud (écoutes `imap`), si une écoute `imap` est déclarée.
    pub imap: Option<ImapHandler>,
    /// POP3 du nœud (écoutes `pop3`), si une écoute `pop3` est déclarée.
    pub pop3: Option<Pop3Handler>,
    /// Antivirus des messages déposés par JMAP, s'il est configuré.
    pub scanner: Option<Arc<dyn lyxal_storage::ContentScanner>>,
    /// ManageSieve du nœud (écoutes `managesieve`), si une écoute `managesieve` est déclarée.
    pub managesieve: Option<ManageSieveHandler>,
    /// Liste de blocage du nœud, relue toutes les 30 s ; appliquée à l'acceptation de toutes
    /// les écoutes.
    pub blocks: BlockList,
    /// Mesures de l'envoi, si le worker d'envoi est actif (`outbound.enabled`).
    pub outbound: Option<Arc<OutboundMetrics>>,
    /// Registre des rapports à émettre (résultats TLS de l'envoi, résultats DMARC de la
    /// réception), si `[reports] enabled` et que ce nœud envoie ou reçoit au port 25.
    pub report_ledger: Option<ReportLedger>,
    /// Envoi des rapports émis (tâche `mail.report_send`), pour ses mesures, si `[reports]
    /// enabled` et que ce nœud a le DNS.
    pub report_sender: Option<ReportSender>,
    /// Changements des comptes, pour IMAP et JMAP.
    pub changes: ChangeHub,
    /// Contacts, pour JMAP.
    pub contacts: ContactsHost,
    /// Agendas, pour JMAP.
    pub calendars: CalendarHost,
    /// Mots de passe d'application (DAV), si un protocole du nœud en demande.
    pub logins: Option<AppLogins>,
    /// Anti-spam de la remise (lot 11, sous-lot 11c), pour ses mesures, si `[spam] enabled` et
    /// que ce nœud a le DNS.
    pub spam: Option<lyxal_mail::SpamEngine>,
    /// Notifications JMAP application fermée, si `[jmap] push`.
    pub push: Option<PushService>,
}

/// Services des modules hébergés à compléter après leur installation.
pub struct HostedServices {
    /// Courrier.
    pub mail: MailHost,
    /// Sonde du courrier (base, supports, clés), composée avec celle des écoutes.
    pub mail_probe: Arc<dyn ModuleHealthCheck>,
    /// Services DAV.
    pub dav: Vec<DavService>,
    calendar_mail: calendar::MailFollowers,
    app_passwords: Option<AppPasswordRevokedConsumer>,
    scheduler: SchedulerEngine,
    workers: u32,
    has_master_key: bool,
}

/// Enregistre auprès du runtime, avant l'installation des modules : sondes du coffre-fort et du
/// stockage, planificateur élu et sa sonde, handler de la maintenance du courrier ; rend les
/// services du courrier et sa sonde (à composer avec celle des écoutes). Les stores de la
/// session système reçoivent le pool `database` ; le bail du planificateur et la présence des
/// nœuds prennent sa connexion fixe.
pub fn register_services(
    runtime: &LyxalRuntime,
    database: &Database,
    config: &GroupwareConfig,
    budget: &MemoryBudget,
    dav: Option<Vec<DavService>>,
    push: Option<PushTransport>,
) -> Result<HostedServices, GroupwareError> {
    let master = master_keys(&config.secrets, ENV_PREFIX)?;
    match &master {
        Some(keys) => tracing::info!(
            master_key_id = %keys.active_id(),
            "coffre-fort : clé maîtresse chargée"
        ),
        None => tracing::warn!(
            "coffre-fort sans clé maîtresse : aucun message n'est déposé ni lu (LYXAL_GROUPWARE__SECRETS__MASTER_KEY et secrets.master_key_id requis, même clé que lyxal-server)"
        ),
    }
    let secrets_store = SecretsStore::new(database.clone());
    runtime
        .health_registry()
        .register_check(Arc::new(SecretsHealthCheck::new(
            secrets_store.clone(),
            master.clone(),
        )))?;
    // Clés DKIM et identifiants du relais : coffre-fort, consommateur lyxal_mail
    let mail_secrets = master.as_ref().map(|keys| {
        SecretsClient::new(
            secrets_store.clone(),
            Some(keys.clone()),
            lyxal_mail::MODULE_ID,
        )
    });

    let storage_store = StorageStore::new(database.clone());
    let backends = Arc::new(storage_backends(&config.storage)?);
    if backends.is_empty() {
        tracing::warn!(
            "aucun support de stockage : aucun message n'est déposé ni lu (LYXAL_GROUPWARE__STORAGE__DISK__ROOT ou LYXAL_GROUPWARE__STORAGE__S3__<NOM>__* requis)"
        );
    }
    let scanner = storage_scanner(&config.storage);
    let mut storage_probe = StorageHealthCheck::new(storage_store.clone(), backends.clone());
    let has_master_key = master.is_some();
    // Clés « fichiers » ouvertes gardées 60 s (lectures des messages, décision S13) ; aucun
    // antivirus sur les écritures du stockage : le message est analysé une fois, en tête de la
    // chaîne de remise (décision S9)
    let file_keys =
        FileKeys::new(secrets_store.clone(), master, lyxal_mail::MODULE_ID).with_cache();
    let storage = StorageService::new(storage_store.clone(), backends)
        .with_file_keys(file_keys.clone(), storage_store);
    if let Some(scanner) = &scanner {
        storage_probe = storage_probe.with_scanner(scanner.clone());
    }
    runtime
        .health_registry()
        .register_check(Arc::new(storage_probe))?;

    let system = MailStore::new(database.clone());
    let mut ingest = MailIngest::new(
        system.clone(),
        storage.clone(),
        config.mail.storage_backend.clone(),
    );
    // Index plein texte (lot 9b) : jetons écrits à la remise et au dépôt, worker du nœud pour le
    // reste ; recherche d'IMAP par l'index. Sans clé maîtresse, aucune clé de recherche ne
    // s'ouvre : index coupé (lecture bornée du lot 8)
    let search = if config.search.enabled && has_master_key {
        let index = SearchIndex::new(
            system.clone(),
            storage.clone(),
            file_keys.clone(),
            config.search.settings()?,
        );
        runtime.register_worker(Arc::new(SearchIndexWorker::new(index.clone())?))?;
        ingest = ingest.with_search(index.clone());
        tracing::info!("index plein texte du courrier actif (worker lyxal_mail:mail.search_index)");
        Some(index)
    } else {
        tracing::info!("index plein texte du courrier coupé (search.enabled ou clé maîtresse)");
        None
    };
    let blocks = BlockList::new();
    let mut probe = MailHealthCheck::new(system.clone(), storage.clone()).with_required_host(
        RequiredHost::new(PresenceStore::new(database.fixed().clone()), SERVER_HOST_ID),
    );
    // Résolveur DNS du nœud, partagé par la réception, l'envoi et les clés DKIM : construit
    // seulement si ce nœud reçoit (écoute smtp) ou envoie (outbound.enabled)
    let resolver: Option<Arc<dyn MailResolver>> =
        if config.has_smtp_listener() || config.outbound.enabled {
            let dns = config.dns.dns_config()?;
            Some(Arc::new(HickoryResolver::new(&dns).map_err(|error| {
                GroupwareError::DnsUnavailable {
                    message: error.to_string(),
                }
            })?))
        } else {
            None
        };
    // DNSSEC (sous-lot 7e, décision W2) : sonde du résolveur qui valide, au démarrage puis
    // toutes les 10 minutes ; « dégradé » et DANE suspendu tant qu'elle échoue
    if let Some(resolver) = &resolver {
        if config.dns.dnssec_mode()? == DnssecMode::TrustAd {
            runtime.register_worker(Arc::new(DnssecProbeWorker::new(resolver.clone())?))?;
            probe = probe.with_dnssec(resolver.clone());
            tracing::info!("DNSSEC : bit AD du résolveur cru, sonde lyxal_mail:mail.dnssec_probe");
        }
    }
    // Chaîne de remise du lot 5 : réception, route locale et avis de l'envoi
    let mut pipeline = DeliveryPipeline::new(ingest.clone());
    if let Some(scanner) = &scanner {
        pipeline = pipeline.with_scanner(scanner.clone());
    }
    // Rapports DMARC et TLS reçus (sous-lot 7a) : bornes de lecture de [reports]
    pipeline = pipeline.with_reports(lyxal_mail::ReportIngest::new(config.reports.limits()?));
    // Filtres Sieve à la réception (lot 10, sous-lot 10c) : port 25 et route locale
    match (config.sieve.enabled, &config.smtp.hostname) {
        (true, Some(hostname)) => {
            let engine = SieveEngine::new(system.clone(), config.sieve.settings()?, hostname)
                .map_err(|error| GroupwareError::Configuration {
                    message: error.to_string(),
                })?
                .with_memory(budget.clone());
            pipeline = pipeline.with_sieve(engine);
            tracing::info!("filtres Sieve à la réception actifs");
        }
        _ => tracing::info!(
            "filtres Sieve à la réception coupés (sieve.enabled, ou smtp.hostname absent)"
        ),
    }
    // Anti-spam (lot 11, sous-lot 11c) : port 25 et route locale ; questions DNS par le
    // résolveur du nœud, clé des listes DNS lue dans le coffre-fort
    let spam = match (config.spam.enabled, &resolver) {
        (true, Some(resolver)) => {
            let engine = lyxal_mail::SpamEngine::new(
                lyxal_mail::SpamServices {
                    store: system.clone(),
                    resolver: resolver.clone(),
                    secrets: mail_secrets.clone(),
                    budget: budget.clone(),
                    // Classifieur (sous-lot 11d) : clé et fichier de modèle scellés par le
                    // coffre-fort ; sans clé maîtresse, règles seules
                    learning: has_master_key.then(|| lyxal_mail::SpamLearning {
                        ingest: ingest.clone(),
                        files: file_keys.clone(),
                        node: runtime.node_id().as_ref().to_string(),
                    }),
                },
                config.spam.settings()?,
            )
            .map_err(|error| GroupwareError::Configuration {
                message: error.to_string(),
            })?;
            pipeline = pipeline.with_spam(engine.clone());
            probe = probe.with_spam(engine.clone());
            match engine.trainer() {
                Some(trainer) => {
                    runtime.register_worker(Arc::new(lyxal_mail::SpamTrainWorker::new(
                        trainer.clone(),
                    )?))?;
                    tracing::info!(
                        "anti-spam de la remise actif, avec classifieur (worker lyxal_mail:mail.spam_train)"
                    );
                }
                None => tracing::info!(
                    "anti-spam de la remise actif, règles seules (clé maîtresse absente : ni classifieur ni apprentissage)"
                ),
            }
            Some(engine)
        }
        _ => {
            tracing::info!("anti-spam de la remise coupé (spam.enabled, ou nœud sans DNS)");
            None
        }
    };
    // Rapports à émettre (sous-lots 7b et 7c) : registre du nœud, écrit chaque minute par son
    // worker, seulement si [reports] enabled et que ce nœud envoie ou reçoit au port 25
    let report_ledger = (config.reports.enabled && resolver.is_some()).then(ReportLedger::new);
    let smtp = match (config.smtp.smtp_config(), &resolver) {
        (Some(smtp_config), Some(resolver)) if config.has_smtp_listener() => {
            let resolver = resolver.clone();
            if let Some(scanner) = &scanner {
                probe = probe.with_scanner(scanner.clone());
            }
            probe = probe.with_dns_probe(resolver.clone(), smtp_config.hostname.clone());
            let handler = SmtpInboundHandler::new(
                smtp_config,
                SmtpServices {
                    store: system.clone(),
                    resolver,
                    pipeline: pipeline.clone(),
                    budget: budget.clone(),
                    blocks: blocks.clone(),
                    ledger: report_ledger.clone(),
                },
            )
            .map_err(|error| GroupwareError::Configuration {
                message: error.to_string(),
            })?;
            // Transferts d'alias non faits (limite de l'organisation) : sonde « dégradé »
            probe = probe.with_reception(handler.metrics());
            runtime.register_worker(Arc::new(BlockRefreshWorker::new(
                blocks.clone(),
                system.clone(),
            )?))?;
            Some(handler)
        }
        _ => None,
    };
    // Mots de passe d'application : une vérification pour tous les protocoles du nœud
    let logins = app_logins(config, database)?;
    let authenticator = logins.as_ref().map(mail_authenticator);
    let submission = crate::submission::submission_handler(
        config,
        database,
        &ingest,
        scanner.clone(),
        budget,
        &blocks,
        authenticator.as_ref(),
    )?;
    // Changements des comptes pour IMAP et JMAP : deux requêtes LIVE du nœud (connexion fixe),
    // réparties en mémoire
    let changes = ChangeHub::default();
    if authenticator.is_some() && (config.has_imap_listener() || config.jmap.enabled) {
        let worker = ChangesWorker::new(changes.clone(), database.fixed().clone())?;
        runtime.register_worker(Arc::new(worker))?;
        probe = probe.with_changes(changes.clone());
    }
    // Notifications JMAP application fermée : un service partagé par les méthodes et le worker
    let push = if config.jmap.enabled && config.jmap.push {
        let crypto = lyxal_host::services::application_crypto(&config.crypto, ENV_PREFIX)?
            .ok_or(GroupwareError::ApplicationKeyMissing)?;
        let secrets = mail_secrets
            .clone()
            .ok_or(GroupwareError::MasterKeyMissing)?;
        let transport = push.map_or_else(PushTransport::new, Ok);
        let transport = transport.map_err(|error| GroupwareError::Configuration {
            message: format!("[jmap] push : client HTTP sortant : {error}"),
        })?;
        let parts = PushParts {
            store: system.clone(),
            hub: changes.clone(),
            secrets,
            secrets_store: secrets_store.clone(),
            contact: config.jmap.push_contact.clone().unwrap_or_default(),
            hosts: config.jmap.push_hosts.clone(),
            filters: config.sieve.enabled,
            transport,
        };
        let push = PushService::new(parts, crypto);
        runtime.register_worker(Arc::new(PushWorker::new(push.clone())?))?;
        probe = probe.with_push(push.clone());
        tracing::info!(
            "notifications JMAP application fermée actives (worker lyxal_mail:mail.jmap_push)"
        );
        Some(push)
    } else {
        None
    };
    // Un mot de passe révoqué efface ses abonnements, que ce nœud envoie ou non
    let app_passwords = config
        .jmap
        .enabled
        .then(|| AppPasswordRevokedConsumer::new(system.clone()));
    // IMAP (lot 8) : session des écoutes imap, au nom de l'utilisateur
    let content = MailContent::new(storage.clone());
    let imap = match &authenticator {
        Some(authenticator) if config.has_imap_listener() => {
            let handler = ImapHandler::new(
                config.imap.imap_config(),
                ImapServices {
                    content: content.clone(),
                    ingest: ingest.clone(),
                    budget: budget.clone(),
                    authenticator: authenticator.clone(),
                    changes: changes.clone(),
                    search: search.clone(),
                },
            )
            .map_err(|error| GroupwareError::Configuration {
                message: error.to_string(),
            })?;
            tracing::info!(
                "IMAP actif (permission mail.mailbox.access ; notifications : worker lyxal_mail:mail.changes)"
            );
            Some(handler)
        }
        _ => None,
    };
    // POP3 (sous-lot 9e) : session des écoutes pop3, au nom de l'utilisateur ; photographie
    // lue sous la session système après le contrôle du titulaire
    let pop3 = match &authenticator {
        Some(authenticator) if config.has_pop3_listener() => {
            let handler = Pop3Handler::new(
                config.pop3.pop3_config(),
                Pop3Services {
                    content: content.clone(),
                    authenticator: authenticator.clone(),
                    system: system.clone(),
                },
            )
            .map_err(|error| GroupwareError::Configuration {
                message: error.to_string(),
            })?;
            tracing::info!("POP3 actif (permission mail.mailbox.access)");
            Some(handler)
        }
        _ => None,
    };
    // ManageSieve (sous-lot 10d) : session des écoutes managesieve, scripts lus et écrits au
    // nom de l'utilisateur
    let managesieve = match &authenticator {
        Some(authenticator) if config.has_managesieve_listener() => {
            let handler = ManageSieveHandler::new(
                config.managesieve.managesieve_config(),
                ManageSieveServices {
                    authenticator: authenticator.clone(),
                },
            )
            .map_err(|error| GroupwareError::Configuration {
                message: error.to_string(),
            })?;
            tracing::info!("ManageSieve actif (permission mail.mailbox.access)");
            Some(handler)
        }
        _ => None,
    };
    // Domaines sans politique MTA-STS publiable (pas de certificat) : sonde « dégradé »
    let sts_coverage = StsCoverage::default();
    probe = probe.with_sts_coverage(sts_coverage.clone());
    // Envoi (lot 6) : worker du nœud, TLS côté client de l'hôte, sonde ; MTA-STS (7b)
    let mut sts_refresher = None;
    let outbound = match (config.smtp.identity(), &resolver) {
        (Some((hostname, authserv_id)), Some(resolver)) if config.outbound.enabled => {
            let log_domains = config.observability.log_recipient_domain
                == crate::config::LogRecipientDomain::Full;
            let outbound_config = config.outbound.outbound_config(
                hostname,
                authserv_id,
                runtime.node_id().as_ref(),
                log_domains,
            )?;
            let sts_fetcher: Option<Arc<dyn PolicyFetcher>> = if outbound_config.mta_sts {
                Some(Arc::new(
                    OutboundPolicyFetcher::new(outbound_config.sts_fetch_timeout).map_err(
                        |error| GroupwareError::Configuration {
                            message: format!("lecteur des politiques MTA-STS : {error}"),
                        },
                    )?,
                ))
            } else {
                None
            };
            let worker = OutboundDispatcher::new(
                outbound_config,
                OutboundServices {
                    store: system.clone(),
                    storage: storage.clone(),
                    resolver: resolver.clone(),
                    tls: Some(Arc::new(crate::net::tls::HostTlsConnector::new()?)),
                    secrets: mail_secrets.clone(),
                    pipeline: pipeline.clone(),
                    organizational: Arc::new(EmbeddedSuffixList),
                    keys: Arc::new(DkimKeyCache::new()),
                    sts_fetcher,
                    ledger: report_ledger.clone(),
                },
            )?;
            let metrics = worker.metrics();
            match worker.sts() {
                Some(sts) => {
                    sts_refresher = Some(StsRefresher::new(sts, system.clone()));
                    tracing::info!(
                        "MTA-STS appliqué à l'envoi (politiques des domaines destinataires)"
                    );
                }
                None => tracing::info!(
                    "MTA-STS non appliqué à l'envoi (outbound.mta_sts, relais sortant ou TLS coupé)"
                ),
            }
            match (worker.dane(), config.dns.dnssec_mode()?) {
                (Some(_), DnssecMode::TrustAd) => tracing::info!(
                    "DANE appliqué à l'envoi quand le résolveur valide (TLSA des MX signés)"
                ),
                _ => tracing::info!(
                    "DANE non appliqué à l'envoi (dns.dnssec, outbound.dane, relais sortant ou TLS coupé)"
                ),
            }
            runtime.register_worker(Arc::new(worker))?;
            probe = probe.with_outbound(metrics.clone());
            tracing::info!("envoi du courrier actif sur ce nœud (worker lyxal_mail:mail.outbound)");
            Some(metrics)
        }
        _ => None,
    };
    // Envoi des rapports émis (sous-lot 7c) : tâche mail.report_send, sur un nœud qui a le DNS ;
    // adresses https: des rapports TLS servies par lyxal_outbound
    let report_sender = match (config.reports.identity()?, &resolver) {
        (Some(identity), Some(resolver)) => {
            let poster: Arc<dyn ReportPoster> =
                Arc::new(OutboundReportPoster::new().map_err(|error| {
                    GroupwareError::Configuration {
                        message: format!("envoi HTTPS des rapports TLS : {error}"),
                    }
                })?);
            Some(ReportSender::new(
                system.clone(),
                ingest.clone(),
                resolver.clone(),
                Arc::new(EmbeddedSuffixList),
                identity,
                Some(poster),
            ))
        }
        _ => None,
    };
    let bodies = lyxal_calendar::sealed_texts(&file_keys);
    let cards = lyxal_contacts::sealed_texts(&file_keys);
    let signal = ScheduleSignal::default();
    let dav = dav.unwrap_or_else(|| {
        vec![
            calendar::service(database, &bodies, &signal),
            contacts::service(database, &cards),
        ]
    });
    let calendar_store = CalendarStore::new(database.clone());
    runtime.register_worker(Arc::new(CalendarScheduleWorker::new(
        calendar_store.clone(),
        bodies.clone(),
        signal.clone(),
        // Invités d'ailleurs : par la file d'envoi du courrier, au nom de l'organisateur
        InvitationMail::new(
            system.clone(),
            ingest.clone(),
            Translator::new(I18nStore::new(database.clone())),
        ),
    )?))?;
    // La même clé applicative que l'hôte des notifications, qui ouvre le titre et le lieu
    match lyxal_host::services::application_crypto(&config.crypto, ENV_PREFIX)? {
        Some(crypto) => runtime.register_worker(Arc::new(CalendarReminderWorker::new(
            calendar_store.clone(),
            bodies.clone(),
            crypto,
        )?))?,
        None => tracing::info!("rappels des agendas éteints (crypto.application_key absente)"),
    }
    let calendar_mail = calendar::MailFollowers {
        outcomes: MailOutcomeConsumer::new(calendar_store.clone(), signal.clone()),
        received: ReceivedMailConsumer::new(
            calendar_store.clone(),
            bodies.clone(),
            system.clone(),
            content.clone(),
            signal,
        ),
    };
    let calendars = CalendarHost {
        store: calendar_store.clone(),
        bodies: bodies.clone(),
    };
    let contacts_store = ContactsStore::new(database.clone());
    let contacts = ContactsHost {
        store: contacts_store.clone(),
        bodies: cards.clone(),
    };
    let contacts_maintenance = ContactsMaintenance::new(contacts_store, cards, MAINTENANCE_BATCH);
    let calendar_maintenance = CalendarMaintenance::new(calendar_store, bodies, MAINTENANCE_BATCH);
    let spam_trainer = spam.as_ref().and_then(|engine| engine.trainer().cloned());
    let mail = MailHost {
        submission,
        ingest,
        content,
        search,
        storage,
        imap,
        pop3,
        scanner,
        managesieve,
        maintenance: MailMaintenance::new(system.clone(), MAIL_MAINTENANCE_BATCH)
            .with_file_keys(file_keys.clone()),
        system: system.clone(),
        smtp,
        blocks,
        outbound,
        report_ledger: report_ledger.clone(),
        report_sender: report_sender.clone(),
        changes,
        contacts,
        calendars,
        logins,
        spam,
        push,
    };
    if let Some(ledger) = report_ledger {
        runtime.register_worker(Arc::new(ReportLedgerWorker::new(
            system.clone(),
            ledger.clone(),
        )?))?;
        probe = probe.with_report_ledger(ledger);
        tracing::info!(
            "résultats TLS de l'envoi et DMARC de la réception collectés pour les rapports (worker lyxal_mail:mail.report_ledger)"
        );
    }
    // `lyxal-server` doit tourner sur la même base : sans lui, les octets des messages effacés et
    // le rescellement des clés attendent (sonde « dégradé » après 10 minutes sans nœud vivant)
    let mail_probe: Arc<dyn ModuleHealthCheck> = Arc::new(probe);

    let scheduler = SchedulerEngine::new(
        SchedulerStore::new(database.clone()),
        HandlerRegistry::new(),
        runtime.node_id().clone(),
        runtime.host_id().clone(),
    );
    runtime.register_worker(Arc::new(SchedulerLeaderWorker::new(
        scheduler.clone(),
        // Bail du planificateur : connexion fixe, comme les autres baux du runtime
        SurrealLeaderLeaseManager::new(database.fixed().clone()),
    )?))?;
    runtime
        .health_registry()
        .register_check(Arc::new(SchedulerHealthCheck::new(scheduler.clone())))?;
    let mut handlers = scheduler.handlers().clone();
    handlers
        .register(Arc::new(MailMaintenanceHandler {
            maintenance: mail.maintenance.clone(),
        }))
        .map_err(|error| install_error(error.code()))?;
    handlers
        .register(Arc::new(CalendarMaintenanceHandler(calendar_maintenance)))
        .map_err(|error| install_error(error.code()))?;
    handlers
        .register(Arc::new(ContactsMaintenanceHandler(contacts_maintenance)))
        .map_err(|error| install_error(error.code()))?;
    // Publication DNS des domaines par lyxal_infra ([dns.publish]) : sans elle, les clés DKIM
    // sont activées quand le résolveur du nœud montre l'enregistrement publié à la main
    let dns_publish = config.dns_publish(&dav);
    match &dns_publish {
        Some(_) => tracing::info!(
            "publication DNS des domaines de courrier par lyxal_infra active (MX, SPF, DMARC, DKIM, découverte des agendas et des contacts servis)"
        ),
        None => tracing::info!(
            "publication DNS des domaines de courrier coupée (dns.publish.enabled, ou smtp.hostname absent) : enregistrements à publier à la main"
        ),
    }
    handlers
        .register(Arc::new(DkimProvisionHandler {
            provisioner: mail_secrets.zip(resolver).map(|(secrets, resolver)| {
                let provisioner = DkimProvisioner::new(
                    system,
                    secrets_store,
                    secrets,
                    resolver,
                    MAINTENANCE_BATCH,
                )
                .with_sts_coverage(sts_coverage);
                match dns_publish {
                    Some(dns) => provisioner.with_dns(dns),
                    None => provisioner,
                }
            }),
        }))
        .map_err(|error| install_error(error.code()))?;
    handlers
        .register(Arc::new(StsRefreshHandler {
            refresher: sts_refresher,
        }))
        .map_err(|error| install_error(error.code()))?;
    handlers
        .register(Arc::new(ReportSendHandler {
            sender: report_sender,
        }))
        .map_err(|error| install_error(error.code()))?;
    handlers
        .register(Arc::new(SpamRetrainHandler {
            trainer: spam_trainer,
        }))
        .map_err(|error| install_error(error.code()))?;

    Ok(HostedServices {
        mail,
        dav,
        mail_probe,
        calendar_mail,
        app_passwords,
        scheduler,
        workers: config.scheduler.workers,
        has_master_key,
    })
}

/// Après l'installation des modules, avant tout démarrage : sans clé maîtresse du coffre-fort,
/// refuse de démarrer (`GROUPWARE_MASTER_KEY_MISSING`) si un bucket chiffré existe dans la base
/// (`fn::storage_encrypted_bucket_exists`, session système) : ses fichiers ne pourraient être ni
/// écrits ni lus. Une base sans bucket chiffré démarre sans clé (sonde « dégradé »).
pub async fn require_master_key(
    database: &Database,
    services: &HostedServices,
) -> Result<(), GroupwareError> {
    if services.has_master_key {
        return Ok(());
    }
    let found = StorageStore::new(database.clone())
        .encrypted_bucket_exists(EncryptedBucketExistsParams::default())
        .await
        .map_err(|error| GroupwareError::ModuleInstall {
            module: lyxal_storage::MODULE_ID.to_string(),
            message: format!("buckets chiffrés illisibles : {error}"),
        })?;
    if found.exists {
        return Err(GroupwareError::MasterKeyMissing);
    }
    Ok(())
}

/// Abonnement du courrier aux mots de passe d'application révoqués.
async fn follow_app_passwords(
    runtime: &LyxalRuntime,
    consumer: AppPasswordRevokedConsumer,
) -> Result<(), GroupwareError> {
    let failed = |message: String| GroupwareError::ModuleInstall {
        module: lyxal_mail::MODULE_ID.to_string(),
        message,
    };
    runtime.register_event_consumer(Arc::new(consumer)).await;
    let store = runtime
        .event_store()
        .ok_or_else(|| failed("moteur d'événements absent".to_string()))?;
    let (name, event_type) = APP_PASSWORD_REVOKED_SUBSCRIPTION;
    let subscription = EventSubscription {
        id: None,
        name: name.to_string(),
        target_module: lyxal_mail::MODULE_ID.to_string(),
        host: crate::modules::HOST_ID.to_string(),
        event_pattern: event_type.to_string(),
        handler_name: APP_PASSWORD_REVOKED_HANDLER.to_string(),
        is_active: true,
        max_attempts: REVOKED_ATTEMPTS,
        created_at: None,
    };
    let done = store.register_subscription(&subscription).await;
    done.map_err(|error| failed(format!("abonnement {name} : {error}")))?;
    Ok(())
}

fn install_error(detail: impl std::fmt::Display) -> GroupwareError {
    GroupwareError::ModuleInstall {
        module: crate::modules::HOST_ID.to_string(),
        message: format!("tâche de fond {MAIL_MAINTENANCE_TASK} : {detail}"),
    }
}

/// Après l'installation des modules : déclare la tâche de maintenance du courrier et sa
/// permission (`seeds/groupware_tasks.surql`), crée sa planification si elle est absente, puis un
/// exécuteur par file déclarée. Rejouable. `database` : session système de l'hôte (seeds
/// installés sur sa connexion fixe).
pub async fn complete_services(
    runtime: &LyxalRuntime,
    database: &Database,
    services: &HostedServices,
) -> Result<(), GroupwareError> {
    crate::modules::install_host_seeds(database.fixed()).await?;
    calendar::follow_mail(runtime, services.calendar_mail.clone()).await?;
    if let Some(consumer) = services.app_passwords.clone() {
        follow_app_passwords(runtime, consumer).await?;
    }
    let mut spec = ScheduleSpec::new("UTC");
    spec.every = vec![MAIL_MAINTENANCE_EVERY.into()];
    spec.jitter = Some(JITTER.into());
    let mut params =
        ScheduleCreateParams::new(MAIL_MAINTENANCE_SCHEDULE, MAIL_MAINTENANCE_TASK, spec);
    params.overlap = Some(Overlap::Skip);
    let client = SchedulerClient::new(SchedulerStore::new(database.clone()));
    let mut dkim_spec = ScheduleSpec::new("UTC");
    dkim_spec.every = vec![MAIL_DKIM_EVERY.into()];
    dkim_spec.jitter = Some(JITTER.into());
    let mut dkim = ScheduleCreateParams::new(MAIL_DKIM_SCHEDULE, MAIL_DKIM_TASK, dkim_spec);
    dkim.overlap = Some(Overlap::Skip);
    let mut sts_spec = ScheduleSpec::new("UTC");
    sts_spec.every = vec![MAIL_STS_REFRESH_EVERY.into()];
    sts_spec.jitter = Some(JITTER.into());
    let mut sts =
        ScheduleCreateParams::new(MAIL_STS_REFRESH_SCHEDULE, MAIL_STS_REFRESH_TASK, sts_spec);
    sts.overlap = Some(Overlap::Skip);
    let mut report_spec = ScheduleSpec::new("UTC");
    report_spec.every = vec![MAIL_REPORT_SEND_EVERY.into()];
    report_spec.jitter = Some(JITTER.into());
    let mut report_send = ScheduleCreateParams::new(
        MAIL_REPORT_SEND_SCHEDULE,
        MAIL_REPORT_SEND_TASK,
        report_spec,
    );
    report_send.overlap = Some(Overlap::Skip);
    let mut retrain_spec = ScheduleSpec::new("UTC");
    retrain_spec.every = vec![MAIL_SPAM_RETRAIN_EVERY.into()];
    retrain_spec.jitter = Some(JITTER.into());
    let mut spam_retrain = ScheduleCreateParams::new(
        MAIL_SPAM_RETRAIN_SCHEDULE,
        MAIL_SPAM_RETRAIN_TASK,
        retrain_spec,
    );
    spam_retrain.overlap = Some(Overlap::Skip);
    let mut calendar_spec = ScheduleSpec::new("UTC");
    calendar_spec.every = vec![CALENDAR_MAINTENANCE_EVERY.into()];
    calendar_spec.jitter = Some(JITTER.into());
    let mut calendar = ScheduleCreateParams::new(
        CALENDAR_MAINTENANCE_SCHEDULE,
        CALENDAR_MAINTENANCE_TASK,
        calendar_spec,
    );
    calendar.overlap = Some(Overlap::Skip);
    let mut contacts_spec = ScheduleSpec::new("UTC");
    contacts_spec.every = vec![CONTACTS_MAINTENANCE_EVERY.into()];
    contacts_spec.jitter = Some(JITTER.into());
    let mut contacts = ScheduleCreateParams::new(
        CONTACTS_MAINTENANCE_SCHEDULE,
        CONTACTS_MAINTENANCE_TASK,
        contacts_spec,
    );
    contacts.overlap = Some(Overlap::Skip);
    for (task, params) in [
        (MAIL_MAINTENANCE_TASK, params),
        (MAIL_DKIM_TASK, dkim),
        (MAIL_STS_REFRESH_TASK, sts),
        (MAIL_REPORT_SEND_TASK, report_send),
        (MAIL_SPAM_RETRAIN_TASK, spam_retrain),
        (CALENDAR_MAINTENANCE_TASK, calendar),
        (CONTACTS_MAINTENANCE_TASK, contacts),
    ] {
        match client.schedule(params).await {
            Ok(_) => tracing::info!(task, "tâche de fond planifiée"),
            Err(error) if error.is_code("SCHEDULER_SCHEDULE_EXISTS") => {}
            Err(error) => return Err(install_error(error.code())),
        }
    }
    let state = services
        .scheduler
        .store()
        .health(HealthParams::default())
        .await
        .map_err(|error| GroupwareError::ModuleInstall {
            module: lyxal_scheduler::MODULE_ID.to_string(),
            message: format!("files du planificateur illisibles : {error}"),
        })?;
    for queue in state.queues {
        runtime.register_worker(Arc::new(SchedulerExecutorWorker::new(
            services.scheduler.clone(),
            queue.name.clone(),
            services.workers,
        )?))?;
        tracing::info!(queue = %queue.name, workers = services.workers, "exécuteur du planificateur enregistré");
    }
    Ok(())
}

fn count(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

/// Handler de la tâche `mail.maintenance` : un passage de la maintenance du courrier.
struct MailMaintenanceHandler {
    maintenance: MailMaintenance,
}

#[async_trait]
impl TaskHandler for MailMaintenanceHandler {
    fn task(&self) -> &str {
        MAIL_MAINTENANCE_TASK
    }

    async fn run(&self, ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        match self.maintenance.run(&ctx.cancellation).await {
            Ok(report) => {
                let MaintenanceReport {
                    expired,
                    released,
                    tombstones,
                    deliveries,
                    sieve_seen,
                    spam_records,
                    quarantine,
                    accounts,
                    messages,
                    submissions,
                    queue_contents,
                    queue_records,
                    reports,
                    report_rows,
                    report_tallies,
                    uploads,
                    keys_resealed,
                    keys_released,
                    keys_failed,
                    push_subscriptions,
                } = report;
                let mut result = Object::new();
                for (name, value) in [
                    ("expired", expired),
                    ("released", released),
                    ("tombstones", tombstones),
                    ("deliveries", deliveries),
                    ("sieve_seen", sieve_seen),
                    ("spam_records", spam_records),
                    ("quarantine", quarantine),
                    ("accounts", accounts),
                    ("messages", messages),
                    ("submissions", submissions),
                    ("queue_contents", queue_contents),
                    ("queue_records", queue_records),
                    ("reports", reports),
                    ("report_rows", report_rows),
                    ("report_tallies", report_tallies),
                    ("uploads", uploads),
                    ("keys_resealed", keys_resealed),
                    ("keys_released", keys_released),
                    ("keys_failed", keys_failed),
                    ("push_subscriptions", push_subscriptions),
                ] {
                    result.insert(name, count(value).into_value());
                }
                if ctx.cancellation.is_cancelled() {
                    result.insert("interrupted", true.into_value());
                }
                Ok(TaskOutput::with_result(SchedulerValue::Object(result)))
            }
            Err(error) => Err(failure(&error)),
        }
    }
}

/// Handler de la tâche `mail.dkim_provision` : clés DKIM des domaines actifs (RSA 2 048 bits et
/// Ed25519), rangées dans le coffre-fort ; enregistrements des domaines (MX, SPF, DMARC, DKIM)
/// déclarés à `lyxal_infra` quand `[dns.publish]` est actif ; clés activées quand `lyxal_infra`
/// les dit publiées, sinon quand le résolveur du nœud montre l'enregistrement. Sans clé
/// maîtresse, rien n'est fait (aucune clé ne pourrait être rangée).
struct DkimProvisionHandler {
    provisioner: Option<DkimProvisioner>,
}

#[async_trait]
impl TaskHandler for DkimProvisionHandler {
    fn task(&self) -> &str {
        MAIL_DKIM_TASK
    }

    async fn run(&self, _ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        let mut result = Object::new();
        let Some(provisioner) = &self.provisioner else {
            result.insert("skipped", "master_key_missing".to_string().into_value());
            return Ok(TaskOutput::with_result(SchedulerValue::Object(result)));
        };
        let ProvisionReport {
            created,
            activated,
            activated_by_infra,
            pending,
            declared,
            released,
            failed,
            sts_uncovered,
        } = provisioner.run().await.map_err(|error| failure(&error))?;
        for (name, value) in [
            ("created", created),
            ("activated", activated),
            ("activated_by_infra", activated_by_infra),
            ("pending", pending),
            ("declared", declared),
            ("released", released),
            ("failed", failed),
            ("sts_uncovered", sts_uncovered),
        ] {
            result.insert(name, count(value).into_value());
        }
        Ok(TaskOutput::with_result(SchedulerValue::Object(result)))
    }
}

/// Handler de la tâche `mail.sts_refresh` : politiques MTA-STS des domaines destinataires
/// relues avant leur expiration, politiques expirées retirées (cache partagé de la base). Sur un
/// nœud qui n'envoie pas avec MTA-STS, rien n'est fait.
struct StsRefreshHandler {
    refresher: Option<StsRefresher>,
}

#[async_trait]
impl TaskHandler for StsRefreshHandler {
    fn task(&self) -> &str {
        MAIL_STS_REFRESH_TASK
    }

    async fn run(&self, _ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        let mut result = Object::new();
        let Some(refresher) = &self.refresher else {
            result.insert("skipped", "mta_sts_inactive".to_string().into_value());
            return Ok(TaskOutput::with_result(SchedulerValue::Object(result)));
        };
        let StsRefreshReport {
            refreshed,
            absent,
            failed,
            expired,
        } = refresher.run().await.map_err(|error| failure(&error))?;
        for (name, value) in [
            ("refreshed", refreshed),
            ("absent", absent),
            ("failed", failed),
            ("expired", expired),
        ] {
            result.insert(name, count(value).into_value());
        }
        Ok(TaskOutput::with_result(SchedulerValue::Object(result)))
    }
}

/// Handler de la tâche `mail.report_send` : rapports DMARC et TLS des jours clos écrits et
/// remis (file d'envoi, ou HTTPS pour TLS-RPT). Sans `[reports] enabled` ou sur un nœud sans
/// DNS, rien n'est fait. Le résultat ne porte que des nombres.
struct ReportSendHandler {
    sender: Option<ReportSender>,
}

#[async_trait]
impl TaskHandler for ReportSendHandler {
    fn task(&self) -> &str {
        MAIL_REPORT_SEND_TASK
    }

    async fn run(&self, ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        let mut result = Object::new();
        let Some(sender) = &self.sender else {
            result.insert("skipped", "reports_disabled".to_string().into_value());
            return Ok(TaskOutput::with_result(SchedulerValue::Object(result)));
        };
        let ReportSendReport {
            jobs,
            sent,
            skipped,
            failed,
            messages,
            posts,
            truncated,
        } = sender
            .run(&ctx.cancellation)
            .await
            .map_err(|error| failure(&error))?;
        for (name, value) in [
            ("jobs", jobs),
            ("sent", sent),
            ("skipped", skipped),
            ("failed", failed),
            ("messages", messages),
            ("posts", posts),
            ("truncated", truncated),
        ] {
            result.insert(name, count(value).into_value());
        }
        if ctx.cancellation.is_cancelled() {
            result.insert("interrupted", true.into_value());
        }
        Ok(TaskOutput::with_result(SchedulerValue::Object(result)))
    }
}

/// Handler de la tâche `mail.spam_retrain` : modèles anti-spam dont une étiquette a changé
/// réappris des échantillons gardés, fichiers des versions remplacées supprimés. Sans
/// classifieur sur ce nœud, rien n'est fait. Le résultat ne porte que des nombres.
struct SpamRetrainHandler {
    trainer: Option<lyxal_mail::SpamTrainer>,
}

#[async_trait]
impl TaskHandler for SpamRetrainHandler {
    fn task(&self) -> &str {
        MAIL_SPAM_RETRAIN_TASK
    }

    async fn run(&self, ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        let mut result = Object::new();
        let Some(trainer) = &self.trainer else {
            result.insert("skipped", "classifier_inactive".to_string().into_value());
            return Ok(TaskOutput::with_result(SchedulerValue::Object(result)));
        };
        let lyxal_mail::RetrainReport {
            retrained,
            samples,
            files_removed,
            failed,
        } = trainer
            .retrain_due(&ctx.cancellation)
            .await
            .map_err(|error| failure(&error))?;
        for (name, value) in [
            ("retrained", retrained),
            ("samples", samples),
            ("files_removed", files_removed),
            ("failed", failed),
        ] {
            result.insert(name, count(value as u64).into_value());
        }
        if ctx.cancellation.is_cancelled() {
            result.insert("interrupted", true.into_value());
        }
        Ok(TaskOutput::with_result(SchedulerValue::Object(result)))
    }
}

/// Échec rendu au planificateur : code et caractère « à réessayer » de l'erreur ; une panne
/// technique (base injoignable, réponse illisible) est toujours réessayée.
fn failure(error: &MailError) -> TaskFailure {
    TaskFailure {
        code: error.code(),
        message: error.to_string(),
        retryable: error.is_retryable() || !error.is_business(),
    }
}
