//! Module `lyxal_notification` : implémentation `LyxalModule` (planification de la purge par
//! `lyxal_scheduler` à l'installation), consommateur des événements `auth.*` et des rappels d'agenda, workers d'envoi, de
//! diffusion et d'étapes (attentes confiées au planificateur), sonde de santé, liens de
//! désabonnement, aperçu des étapes, retours des fournisseurs et essai des intégrations.
//!
//! L'envoi passe par les intégrations du module (fournisseur par canal et par portée), dont les
//! identifiants sont lus dans `lyxal_secrets` : il demande la clé applicative
//! (`LYXAL__CRYPTO__APPLICATION_KEY`, secrets scellés des messages) et la clé maîtresse du
//! coffre-fort (`LYXAL__SECRETS__MASTER_KEY`). Sans l'une des deux : aucun e-mail n'est envoyé,
//! les abonnements à ces événements sont suspendus (les événements attendent en file) et la
//! sonde le signale. Sans intégration e-mail, les e-mails attendent en file (sonde « dégradé »)
//! jusqu'à ce qu'un administrateur de la plateforme crée celle de l'installation. Les diffusions
//! sont toujours découpées en déclenchements. Les liens de désabonnement en un clic demandent la
//! clé applicative (clé de signature dérivée par HKDF) et l'adresse publique de l'hôte
//! (`LYXAL__NOTIFICATION__PUBLIC_URL`). SMS, messageries d'équipe et adresses web : un
//! worker par canal, sous les mêmes conditions que l'e-mail ; les adresses de messagerie et web
//! sont scellées par les routes de l'hôte avec la clé applicative ; les retours de livraison des
//! SMS sont demandés à l'adresse publique de l'hôte. Fil dans l'application : le worker
//! du canal `in_app` (sans fournisseur, sans clé) et le temps réel (`FeedHub`, requête
//! `LIVE SELECT` tenue par un worker supervisé) tournent toujours. Notifications push :
//! un worker du canal `push` (Web Push, FCM, APNs) sous les mêmes conditions que l'e-mail ; les
//! appareils sont inscrits par les routes de l'hôte, qui scellent leur jeton avec la clé
//! applicative.

use crate::config::AppConfig;
use crate::error::ServerError;
use crate::modules::notification_feed::{FeedHub, FeedHubWorker, FeedSettings};
use crate::modules::secrets::SecretsHost;
use lyxal_crypto::{CryptoEngine, StaticKeyResolver};
use lyxal_event::EventSubscription;
use lyxal_host::database::Database;
use lyxal_notification::outbound_client;
use lyxal_notification::{
    BroadcastWorkerSettings, ChannelDispatcher, ChatSender, EmailDispatcher, EmailProviders,
    NotificationBroadcastWorker, NotificationChannelWorker, NotificationConsumer,
    NotificationEmailWorker, NotificationHealthCheck, NotificationModule, NotificationPushWorker,
    NotificationStepWorker, NotificationStore, PushApi, PushDispatcher, SecretCodec,
    SendWorkerSettings, SmsApi, StepWorkerSettings, TextChannel, UnsubscribeLinks, AUTH_HANDLER,
    AUTH_SUBSCRIPTIONS, CALENDAR_HANDLER, CALENDAR_SUBSCRIPTION, CONSUMER_MODULE, SECRETS_CONSUMER,
};
use lyxal_runtime::{LyxalModule, LyxalRuntime};
use std::sync::Arc;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

pub const MODULE_ID: &str = lyxal_notification::MODULE_ID;

/// Tentatives de livraison d'un événement consommé avant lettre morte.
const EVENT_MAX_ATTEMPTS: u32 = 10;

/// Ce que les routes `/notification/*` reçoivent de l'hôte : la session système, les liens de
/// désabonnement s'ils sont configurés, l'envoi par les intégrations (retours des fournisseurs,
/// essai) si le coffre-fort a sa clé maîtresse, le scellement des adresses de messagerie et web
/// si la clé applicative est configurée, et l'adresse publique de l'hôte (signature des retours
/// Twilio), et le temps réel du fil dans l'application ; l'envoi push (essai d'une intégration
/// push) si le coffre-fort a sa clé maîtresse.
#[derive(Clone)]
pub struct NotificationHost {
    pub store: NotificationStore,
    pub links: Option<Arc<UnsubscribeLinks>>,
    pub dispatcher: Option<EmailDispatcher>,
    pub channels: Option<ChannelDispatcher>,
    /// Envoi des notifications push (Web Push, FCM, APNs).
    pub push: Option<PushDispatcher>,
    pub codec: Option<SecretCodec<StaticKeyResolver>>,
    pub public_url: Option<String>,
    /// Répartition des changements du fil vers les flux SSE (route `/notification/feed/stream`).
    pub feed: Option<FeedHub>,
}

/// Services du module enregistrés auprès du runtime.
pub struct NotificationServices {
    /// Envoi configuré (clé applicative et clé maîtresse du coffre-fort).
    pub delivery: bool,
    /// Routes de l'hôte.
    pub host: NotificationHost,
}

/// Module sur la session système de l'hôte (planification de la purge à l'installation).
pub fn module(client: &Surreal<Any>) -> Arc<dyn LyxalModule> {
    Arc::new(NotificationModule::new(client.clone()))
}

fn configuration_error(field: &str, error: impl std::fmt::Display) -> ServerError {
    ServerError::Configuration {
        message: format!("{field} : {error}"),
    }
}

/// Liens de désabonnement : clé applicative et adresse publique requises ; une adresse invalide
/// arrête le démarrage.
pub fn unsubscribe_links(config: &AppConfig) -> Result<Option<Arc<UnsubscribeLinks>>, ServerError> {
    let material = crate::crypto::application_key_material(&config.crypto)?;
    match (material, config.notification.public_url.as_deref()) {
        (Some(material), Some(public_url)) => UnsubscribeLinks::new(public_url, &material)
            .map(|links| Some(Arc::new(links)))
            .map_err(|e| configuration_error("notification.public_url", e)),
        (material, public_url) => {
            tracing::warn!(
                application_key = material.is_some(),
                public_url = public_url.is_some(),
                "liens de désabonnement désactivés : LYXAL__CRYPTO__APPLICATION_KEY et LYXAL__NOTIFICATION__PUBLIC_URL requis"
            );
            Ok(None)
        }
    }
}

/// Attentes des parcours, diffusions, sonde et, si la clé applicative et la clé maîtresse du
/// coffre-fort sont configurées, consommateur des événements `auth.*` et worker d'envoi par les
/// intégrations (avec les liens de désabonnement s'ils sont configurés).
pub async fn register_services(
    runtime: &LyxalRuntime,
    database: &Database,
    config: &AppConfig,
    crypto: Option<Arc<CryptoEngine<StaticKeyResolver>>>,
    secrets: &SecretsHost,
) -> Result<NotificationServices, ServerError> {
    let store = NotificationStore::new(database.clone());
    runtime.register_worker(Arc::new(NotificationStepWorker::new(
        store.clone(),
        StepWorkerSettings::default(),
    )?))?;
    runtime.register_worker(Arc::new(NotificationBroadcastWorker::new(
        store.clone(),
        BroadcastWorkerSettings::default(),
    )?))?;
    // Fil dans l'application : ni fournisseur ni secret, toujours servi
    runtime.register_worker(Arc::new(
        NotificationChannelWorker::<StaticKeyResolver>::in_app(
            store.clone(),
            SendWorkerSettings::default(),
        )?,
    ))?;
    let feed = FeedHub::new(FeedSettings::default());
    // Requête `LIVE SELECT` du fil : tenue et vérifiée sur la connexion fixe de la session
    // système, jamais sur un client du tour
    runtime.register_worker(Arc::new(FeedHubWorker::new(
        feed.clone(),
        database.fixed().clone(),
    )?))?;
    let links = unsubscribe_links(config)?;
    let providers = Arc::new(
        EmailProviders::new().map_err(|e| configuration_error("fournisseurs d'e-mail", e))?,
    );
    // Identifiants lus par la session système, le module annoncé comme consommateur
    let dispatcher = secrets
        .has_master_key()
        .then(|| EmailDispatcher::new(providers, secrets.client(SECRETS_CONSUMER)));
    let public_url = config.notification.public_url.clone();
    let sms = Arc::new(SmsApi::new().map_err(|e| configuration_error("fournisseurs de SMS", e))?);
    let chat_client = outbound_client().map_err(|e| configuration_error("messageries", e))?;
    let chat = Arc::new(
        ChatSender::new(chat_client).map_err(|e| configuration_error("messageries", e.detail))?,
    );
    let channels = secrets.has_master_key().then(|| {
        ChannelDispatcher::new(
            sms,
            chat,
            secrets.client(SECRETS_CONSUMER),
            public_url.as_deref(),
        )
    });
    let push_client = outbound_client().map_err(|e| configuration_error("services push", e))?;
    let push_api = Arc::new(
        PushApi::new(Arc::new(push_client)).map_err(|e| configuration_error("services push", e))?,
    );
    let push = secrets
        .has_master_key()
        .then(|| PushDispatcher::new(push_api, secrets.client(SECRETS_CONSUMER)));
    let codec = crypto.map(SecretCodec::new);
    let delivery = match (
        codec.clone(),
        dispatcher.clone(),
        channels.clone(),
        push.clone(),
    ) {
        (Some(codec), Some(dispatcher), Some(channels), Some(push)) => {
            runtime
                .register_event_consumer(Arc::new(NotificationConsumer::new(
                    store.clone(),
                    codec.clone(),
                )))
                .await;
            let worker = NotificationEmailWorker::new(
                store.clone(),
                codec.clone(),
                dispatcher,
                SendWorkerSettings::default(),
            )?;
            let worker = match &links {
                Some(links) => worker.with_unsubscribe_links(links.clone()),
                None => worker,
            };
            runtime.register_worker(Arc::new(worker))?;
            // Un worker par canal de texte : SMS, messagerie, adresse web
            for channel in [TextChannel::Sms, TextChannel::Chat, TextChannel::Webhook] {
                let worker = NotificationChannelWorker::new(
                    channel,
                    store.clone(),
                    codec.clone(),
                    channels.clone(),
                    SendWorkerSettings::default(),
                )?;
                let worker = match &links {
                    Some(links) => worker.with_unsubscribe_links(links.clone()),
                    None => worker,
                };
                runtime.register_worker(Arc::new(worker))?;
            }
            // Notifications push : un worker pour Web Push, FCM et APNs
            runtime.register_worker(Arc::new(NotificationPushWorker::new(
                store.clone(),
                codec.clone(),
                push,
                SendWorkerSettings::default(),
            )?))?;
            true
        }
        (codec, dispatcher, _, _) => {
            tracing::warn!(
                application_key = codec.is_some(),
                secrets_master_key = dispatcher.is_some(),
                "envoi des notifications désactivé : LYXAL__CRYPTO__APPLICATION_KEY et LYXAL__SECRETS__MASTER_KEY requis"
            );
            false
        }
    };
    runtime
        .health_registry()
        .register_check(Arc::new(NotificationHealthCheck::new(
            store.clone(),
            delivery,
        )))?;
    Ok(NotificationServices {
        delivery,
        host: NotificationHost {
            store,
            links,
            dispatcher,
            channels,
            push,
            codec,
            public_url,
            feed: Some(feed),
        },
    })
}

/// Après l'installation des modules : abonnements aux événements `auth.*` et aux rappels d'agenda, actifs si l'envoi est
/// configuré, suspendus sinon.
pub async fn reconcile_subscriptions(
    runtime: &LyxalRuntime,
    enabled: bool,
) -> Result<(), ServerError> {
    let event_store = runtime.event_store().ok_or(ServerError::Runtime(
        lyxal_runtime::RuntimeError::StoreMissing {
            component: "event_store",
        },
    ))?;
    let accounts = AUTH_SUBSCRIPTIONS.map(|(name, event_type)| (name, event_type, AUTH_HANDLER));
    let (name, event_type) = CALENDAR_SUBSCRIPTION;
    let reminders = [(name, event_type, CALENDAR_HANDLER)];
    for (name, event_type, handler) in accounts.into_iter().chain(reminders) {
        event_store
            .register_subscription(&EventSubscription {
                id: None,
                name: name.to_string(),
                target_module: CONSUMER_MODULE.to_string(),
                host: super::HOST_ID.to_string(),
                event_pattern: event_type.to_string(),
                handler_name: handler.to_string(),
                is_active: enabled,
                max_attempts: EVENT_MAX_ATTEMPTS,
                created_at: None,
            })
            .await
            .map_err(|error| ServerError::Database {
                message: format!("abonnement {name} : {error}"),
            })?;
    }
    Ok(())
}
