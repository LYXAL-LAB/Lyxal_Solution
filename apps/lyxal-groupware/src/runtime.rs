// SPDX-License-Identifier: AGPL-3.0-only

//! Assemblage du runtime de l'hôte : `LyxalRuntime` de l'hôte `lyxal_groupware` sur la base
//! partagée, socle sous bail, moteur d'événements de l'hôte (échecs d'envoi des invitations), services des
//! modules hébergés (coffre-fort, stockage, planificateur, courrier) et leurs sondes, écoutes
//! inscrites comme workers de `lyxal_mail`, modules installés depuis leurs manifestes embarqués,
//! refus de démarrer sans clé maîtresse si un bucket chiffré existe, tâche de maintenance du
//! courrier et exécuteurs du planificateur, puis démarrage.

use crate::config::GroupwareConfig;
use crate::dav::{DavService, DavSite, ImportWorker};
use crate::error::GroupwareError;
use crate::jmap::{JmapSite, OtherServices};
use crate::modules;
use crate::net::bind::BoundListener;
use crate::net::certificates::Certificates;
use crate::net::https::{HttpsSockets, HttpsWorker, Sites};
use crate::net::{MailNet, PolicyService};
use crate::services::{self, MailHost};
use lyxal_host::database::Database;
use lyxal_host::persons::PersonSessionsWorker;
use lyxal_mail::jmap::MailParts;
use lyxal_mail::net::{MailProtocol, MemoryBudget, SessionHandler};
use lyxal_mail::PushTransport;
use lyxal_runtime::lock::SurrealInstallationLeaseManager;
use lyxal_runtime::{
    EventEngineConfig, LyxalRuntime, ModuleId, RuntimeConfig, SurrealRuntimeStore,
};
use std::sync::Arc;
use std::time::Duration;

/// Runtime démarré, écoutes de l'hôte et services du courrier.
pub struct Started {
    pub runtime: Arc<LyxalRuntime>,
    pub mail: MailNet,
    /// Dépôt, lecture et maintenance des messages (session système de l'hôte).
    pub services: MailHost,
}

/// Session de chaque protocole : réception SMTP (lot 5) pour `smtp`, dépôt authentifié (lot 6)
/// pour `submission`, IMAP (lot 8) pour `imap`, POP3 (sous-lot 9e) pour `pop3`, ManageSieve
/// (sous-lot 10d) pour `managesieve` ; `None` si le service n'est pas construit sur ce nœud
/// (erreur de configuration de l'écoute).
fn hosted(services: &MailHost, protocol: MailProtocol) -> Option<Arc<dyn SessionHandler>> {
    match protocol {
        MailProtocol::Smtp => services
            .smtp
            .clone()
            .map(|smtp| Arc::new(smtp) as Arc<dyn SessionHandler>),
        MailProtocol::Submission => services
            .submission
            .clone()
            .map(|submission| Arc::new(submission) as Arc<dyn SessionHandler>),
        MailProtocol::Imap => services
            .imap
            .clone()
            .map(|imap| Arc::new(imap) as Arc<dyn SessionHandler>),
        MailProtocol::Pop3 => services
            .pop3
            .clone()
            .map(|pop3| Arc::new(pop3) as Arc<dyn SessionHandler>),
        MailProtocol::ManageSieve => services
            .managesieve
            .clone()
            .map(|managesieve| Arc::new(managesieve) as Arc<dyn SessionHandler>),
    }
}

/// Construit le runtime, installe le socle et les modules hébergés, inscrit les écoutes
/// `listeners` et l'écoute HTTPS `https` (déjà liées, servies avec les certificats
/// `certificates`), puis démarre le tout. `database` : session système de l'hôte ; les stores
/// des modules reçoivent le pool.
pub async fn start(
    config: &GroupwareConfig,
    database: &Database,
    listeners: Vec<BoundListener>,
    https: HttpsSockets,
    certificates: Option<Arc<Certificates>>,
) -> Result<Started, GroupwareError> {
    start_inner(
        config,
        database,
        listeners,
        (https, None, None),
        certificates,
        None,
    )
    .await
}

/// `start`, avec les seuls services DAV `dav` (essais).
pub async fn start_with_dav(
    config: &GroupwareConfig,
    database: &Database,
    listeners: Vec<BoundListener>,
    https: HttpsSockets,
    certificates: Option<Arc<Certificates>>,
    dav: Vec<DavService>,
) -> Result<Started, GroupwareError> {
    let https = (https, Some(dav), None);
    start_inner(config, database, listeners, https, certificates, None).await
}

/// `start`, avec les notifications JMAP envoyées par `push` (essais).
pub async fn start_with_push(
    config: &GroupwareConfig,
    database: &Database,
    listeners: Vec<BoundListener>,
    https: HttpsSockets,
    certificates: Option<Arc<Certificates>>,
    push: PushTransport,
) -> Result<Started, GroupwareError> {
    let https = (https, None, Some(push));
    start_inner(config, database, listeners, https, certificates, None).await
}

/// `start`, avec la session de chaque protocole donnée par `handler_for` (protocoles d'essai
/// des tests).
pub async fn start_with(
    config: &GroupwareConfig,
    database: &Database,
    listeners: Vec<BoundListener>,
    certificates: Option<Arc<Certificates>>,
    handler_for: &dyn Fn(MailProtocol) -> Option<Arc<dyn SessionHandler>>,
) -> Result<Started, GroupwareError> {
    start_inner(
        config,
        database,
        listeners,
        Default::default(),
        certificates,
        Some(handler_for),
    )
    .await
}

async fn start_inner(
    config: &GroupwareConfig,
    database: &Database,
    listeners: Vec<BoundListener>,
    (https, dav, push): (HttpsSockets, Option<Vec<DavService>>, Option<PushTransport>),
    certificates: Option<Arc<Certificates>>,
    handler_for: Option<&dyn Fn(MailProtocol) -> Option<Arc<dyn SessionHandler>>>,
) -> Result<Started, GroupwareError> {
    // Runtime, baux, moteur d'événements et installation : connexion fixe de la session système
    let client = database.fixed();
    let timeouts = &config.runtime;
    let host = modules::host_id()?;
    // Chef des événements propre à cet hôte (bail `event_stream_lease:lyxal_groupware`) ; ses
    // abonnements : `calendar::follow_mail`. `lyxal_event` est installé depuis son manifeste.
    let event_config = EventEngineConfig::new(&host).with_auto_init_schema(false);
    let runtime_config = RuntimeConfig::new(host)
        .with_install_timeout(Duration::from_secs(timeouts.module_install_timeout_seconds))
        .with_start_timeout(Duration::from_secs(timeouts.module_start_timeout_seconds))
        .with_stop_timeout(Duration::from_secs(timeouts.module_stop_timeout_seconds));
    let runtime = LyxalRuntime::new(runtime_config);
    let foundation = modules::install_foundation(client, runtime.node_id()).await?;
    let runtime = runtime
        .with_foundation_checksum(foundation.checksum)
        .with_event_config(event_config)
        .with_client(client.clone())
        .with_store(Arc::new(SurrealRuntimeStore::new(client.clone())))
        .with_installation_lease_manager(Arc::new(SurrealInstallationLeaseManager::new(
            client.clone(),
        )));

    // Sonde du socle, rattachée à `lyxal_core` : « dégradé » si un autre binaire l'a remplacé
    runtime.health_registry().register_check(Arc::new(
        runtime.foundation_health_check(ModuleId::new(lyxal_host::modules::FOUNDATION[0])),
    ))?;

    // Services des modules hébergés : coffre-fort, stockage, planificateur, courrier
    // Budget mémoire des connexions, partagé par l'acceptation et la réception SMTP
    let budget = MemoryBudget::new(config.limits.memory_budget_bytes);
    let mut services = services::register_services(&runtime, database, config, &budget, dav, push)?;

    // Écoutes : un worker par écoute, la relecture des certificats et la sonde de `lyxal_mail`
    // (service du courrier, puis écoutes)
    let mut mail = match handler_for {
        Some(handler_for) => MailNet::with_shared(
            config,
            listeners,
            certificates.clone(),
            budget.clone(),
            services.mail.blocks.clone(),
            handler_for,
        )?,
        None => MailNet::with_shared(
            config,
            listeners,
            certificates.clone(),
            budget.clone(),
            services.mail.blocks.clone(),
            &|protocol| hosted(&services.mail, protocol),
        )?,
    }
    .with_smtp_metrics(services.mail.smtp.clone())
    .with_submission_metrics(services.mail.submission.clone())
    .with_imap_metrics(services.mail.imap.clone())
    .with_pop3_metrics(services.mail.pop3.clone())
    .with_managesieve_metrics(services.mail.managesieve.clone())
    .with_outbound_metrics(services.mail.outbound.clone())
    .with_report_metrics(services.mail.report_sender.clone())
    .with_spam_metrics(services.mail.spam.clone())
    .with_push_metrics(services.mail.push.clone());
    // Écoute HTTPS (politiques MTA-STS, DAV, JMAP), sous les limites des écoutes de courrier
    if !https.is_empty() {
        let (worker, imports) = https_worker(
            config,
            https,
            std::mem::take(&mut services.dav),
            certificates,
            &services.mail,
            &mail,
            budget,
        )?;
        mail = mail.with_https_metrics(Some(worker.metrics()));
        runtime.register_worker(Arc::new(worker))?;
        if let Some(imports) = imports {
            runtime.register_worker(Arc::new(imports))?;
        }
    }
    // Connexions des sessions des personnes, sondées avec les modules
    runtime.register_worker(Arc::new(PersonSessionsWorker::new(
        ModuleId::new(lyxal_auth::MODULE_ID),
        database.persons().clone(),
    )?))?;
    for worker in mail.workers()? {
        runtime.register_worker(worker)?;
    }
    runtime.health_registry().register_check(Arc::new(
        mail.health_check()
            .with_service_probe(services.mail_probe.clone()),
    ))?;

    let report = runtime.install_packages(modules::packages()?).await?;
    if let Some(failure) = report.failed.first() {
        return Err(GroupwareError::ModuleInstall {
            module: failure.module_id.to_string(),
            message: failure.error.to_string(),
        });
    }
    if let Some(skipped) = report.not_attempted.first() {
        return Err(GroupwareError::ModuleInstall {
            module: skipped.module_id.to_string(),
            message: format!(
                "non installé : la dépendance {} a échoué",
                skipped.failed_dependency
            ),
        });
    }
    tracing::info!(
        installed = ?report.installed,
        already_installed = ?report.already_installed,
        "modules installés"
    );

    // Sans clé maîtresse, un bucket chiffré existant arrête tout : rien n'est démarré, les
    // écoutes liées sont refermées avec `mail`
    services::require_master_key(database, &services).await?;
    services::complete_services(&runtime, database, &services).await?;
    runtime.start_all().await?;
    Ok(Started {
        runtime: Arc::new(runtime),
        mail,
        services: services.mail,
    })
}

/// Worker de l'écoute HTTPS et ses sites, et celui des imports de fichiers.
fn https_worker(
    config: &GroupwareConfig,
    sockets: HttpsSockets,
    services: Vec<DavService>,
    certificates: Option<Arc<Certificates>>,
    host: &MailHost,
    net: &MailNet,
    budget: MemoryBudget,
) -> Result<(HttpsWorker, Option<ImportWorker>), GroupwareError> {
    let invalid = |message: &str| GroupwareError::Configuration {
        message: message.to_string(),
    };
    let store = certificates
        .ok_or_else(|| {
            invalid("[mta_sts], [dav] ou [jmap] actif : aucun certificat chargé (section [tls])")
        })?
        .store();
    let dav = if config.dav.enabled {
        let name = config
            .dav
            .host
            .as_deref()
            .ok_or_else(|| invalid("dav.host est obligatoire avec dav.enabled = true"))?;
        let logins = host
            .logins
            .clone()
            .ok_or(GroupwareError::ApplicationKeyMissing)?;
        let site = DavSite::new(&config.dav, name, logins, budget.clone(), services)
            .ok_or_else(|| invalid("service DAV : capacité annoncée illisible"))?;
        Some(Arc::new(site))
    } else {
        None
    };
    let jmap = if config.jmap.enabled {
        let name = config
            .jmap
            .host
            .as_deref()
            .ok_or_else(|| invalid("jmap.host est obligatoire avec jmap.enabled = true"))?;
        let logins = host
            .logins
            .clone()
            .ok_or(GroupwareError::ApplicationKeyMissing)?;
        let site = JmapSite::new(
            &config.jmap,
            name,
            logins,
            budget,
            MailParts {
                store: host.system.clone(),
                content: host.content.clone(),
                ingest: host.ingest.clone(),
                search: host.search.clone(),
                scanner: host.scanner.clone(),
                hostname: config
                    .smtp
                    .hostname
                    .clone()
                    .unwrap_or_else(|| name.to_owned()),
                filters: config.sieve.enabled,
                push: host.push.clone(),
            },
            OtherServices {
                contacts: config.jmap.contacts.then(|| host.contacts.clone()),
                calendars: config.jmap.calendars.then(|| host.calendars.clone()),
            },
            host.changes.clone(),
        );
        Some(Arc::new(site))
    } else {
        None
    };
    let imports = dav.as_ref().map(|site| site.import_worker());
    let imports = imports.transpose()?.flatten();
    let policy = PolicyService::new(host.system.clone(), config.mta_sts_mx());
    let sites = Sites { policy, dav, jmap };
    let worker = HttpsWorker::new(config, sockets, store, net.acceptance(), sites)?;
    Ok((worker, imports))
}
