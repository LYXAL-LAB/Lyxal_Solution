//! Fournisseurs d'e-mail (décision K5) : SMTP (`lettre`) et API HTTP de Brevo, Mailgun, Postmark
//! et Resend (client sortant commun `lyxal_outbound`, décisions K10 et L3). [`EmailProviders`] choisit le fournisseur d'une
//! intégration et [`EmailDispatcher`] lit ses identifiants dans `lyxal_secrets` (chemin tracé,
//! module annoncé comme consommateur) avant l'envoi. Les identifiants restent en
//! [`SecretString`] : jamais journalisés, jamais dans un `Debug`, jamais écrits dans une table du
//! module.
//!
//! Classement d'un échec (`README.md`) : réponse 2xx acceptée ; 400, 401, 403, 422 et tout autre
//! refus du client définitifs (aucune bascule) ; 429, 5xx, réseau ou délai dépassé temporaires
//! (bascule vers l'intégration suivante, D3).
//!
//! Autres canaux : SMS par Brevo, Twilio et Vonage ([`SmsApi`]) ; messageries d'équipe et adresse
//! web par le client contrôlé ([`ChatSender`]) ; [`ChannelDispatcher`] lit les identifiants dans
//! `lyxal_secrets` (jeton du robot Telegram compris).
//!
//! Notifications push : Web Push, FCM et APNs ([`PushApi`]) ; [`PushDispatcher`] lit les
//! identifiants de l'intégration dans `lyxal_secrets` (clé VAPID, compte de service Google, clé
//! APNs) avant l'envoi.
//!
//! Tous les appels HTTP passent par le client sortant commun ([`OutboundClient`] de
//! `lyxal_outbound`, réglages [`HTTP_SETTINGS`]) : adresses fixes des API (régime « fixe »),
//! adresses des messageries, des adresses web et des services Web Push choisies par une personne
//! ou un navigateur (régime « choisie », contrôle SSRF), TLS par
//! `lyxal_crypto::tls_client_config` (§11.3, règle 10). Ses échecs, sans code, sont traduits ici
//! en codes `NOTIFICATION_*` ([`transport_error`]).

mod chat;
mod http;
mod push;
mod sms;
mod smtp;

use async_trait::async_trait;
use lyxal_crypto::{SecretBytes, SecretString};
use lyxal_outbound::{
    ErrorClass, Failure, HostResolver, HttpSettings, HttpVersion, OutboundClient, OutboundError,
    RetryPolicy, StaticResolver,
};
use lyxal_secrets::{ClientRead, SecretsClient};
use lyxal_surreal::ToSql;
use serde::Deserialize;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use crate::error::{NotificationError, NotificationResult};
use crate::models::{ClaimedIntegration, FailureClass, IntegrationSettings};
use crate::render::RenderedEmail;
use crate::webhook::{ProviderEvent, ProviderWebhook, WebhookError, WebhookRequest};

pub use self::chat::{
    chat_body, classify_webhook_status, signature, telegram_token, ChatSender, ChatService,
    ChatTarget, DELIVERY_HEADER, SIGNATURE_HEADER, TELEGRAM_API,
};
pub use self::http::ApiEndpoints;
pub use self::push::{
    apns_body, apns_refusal, apns_token, fcm_body, fcm_refusal, system_clock, vapid_token,
    DeviceRemoval, PushApi, PushClock, PushCredentials, PushEndpoints, PushFailure, PushMessage,
    PushService, PushTarget, APNS_PRODUCTION_URL, APNS_SANDBOX_URL, APNS_TOKEN_RENEWAL_SECONDS,
    FCM_SCOPE, FCM_SEND_URL, FCM_TOKEN_URL, MAX_PUSH_PAYLOAD_BYTES, PUSH_TTL_SECONDS,
    VAPID_LIFETIME_SECONDS, WEBPUSH_HOSTS,
};
pub use self::sms::{SmsApi, SmsCredentials, SmsEndpoints, SmsMessage, SmsProvider};
pub use self::smtp::{classify_smtp_code, SmtpProvider, SmtpSecurity};

/// Module annoncé à `lyxal_secrets` comme consommateur des identifiants.
pub const SECRETS_CONSUMER: &str = "lyxal_notification";

/// Délai d'une requête à un fournisseur (connexion, envoi et réponse ; commande SMTP).
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
/// Taille maximale d'une réponse lue.
pub const MAX_RESPONSE_BYTES: usize = 64 * 1024;
/// `User-Agent` des appels sortants.
pub const USER_AGENT: &str = "lyxal-notification";

/// Réglages du client sortant (K10) : connexion et requête de 10 s, réponse de 64 Kio au plus
/// (au-delà, lue comme absente), aucune reprise par le client (la file d'envoi reprend et bascule,
/// D3), HTTP/2 si le serveur l'accepte, mandataire du système pour les adresses fixes de
/// production (jamais pour une adresse choisie).
pub const HTTP_SETTINGS: HttpSettings = HttpSettings {
    connect_timeout: REQUEST_TIMEOUT,
    request_timeout: REQUEST_TIMEOUT,
    max_response_bytes: MAX_RESPONSE_BYTES,
    retry: RetryPolicy::NONE,
    version: HttpVersion::Auto,
    system_proxy: true,
};

fn client_error(error: OutboundError) -> NotificationError {
    NotificationError::Configuration(format!("client HTTP impossible ({})", error.detail))
}

/// Client sortant de production du module (noms résolus par le système).
pub fn outbound_client() -> NotificationResult<OutboundClient> {
    OutboundClient::new(USER_AGENT, HTTP_SETTINGS).map_err(client_error)
}

/// Réservé aux essais : client sortant dont les adresses choisies sont résolues par `resolver`,
/// boucle locale permise et appelée en HTTP (voir `OutboundClient::for_local_tests`).
pub fn outbound_client_for_local_tests(
    resolver: StaticResolver,
) -> NotificationResult<OutboundClient> {
    OutboundClient::for_local_tests(USER_AGENT, HTTP_SETTINGS, resolver).map_err(client_error)
}

/// Traduction d'un échec du client sortant (sans code) en code `NOTIFICATION_*` : destination
/// refusée `NOTIFICATION_DESTINATION_FORBIDDEN` (définitif) ; requête impossible
/// `NOTIFICATION_CONFIGURATION_INVALID` ; identifiants inutilisables
/// `NOTIFICATION_INTEGRATION_SECRET_INVALID` ; nom introuvable, délai, réseau
/// `NOTIFICATION_PROVIDER_UNAVAILABLE` (détail `unreachable` pour une connexion impossible ou
/// un échange interrompu).
pub(crate) fn transport_error(error: OutboundError, unreachable: &str) -> ProviderError {
    match error.failure {
        Failure::Forbidden => ProviderError {
            class: FailureClass::Permanent,
            code: "NOTIFICATION_DESTINATION_FORBIDDEN".to_string(),
            detail: error.detail.to_string(),
        },
        Failure::Invalid => ProviderError::configuration(error.detail),
        Failure::Credentials => ProviderError::secret(error.detail),
        Failure::Timeout => ProviderError::unavailable("délai dépassé"),
        Failure::Connect | Failure::Interrupted => ProviderError::unavailable(unreachable),
        Failure::Resolve | Failure::TooLarge | Failure::Unreadable | Failure::Cancelled => {
            ProviderError::unavailable(error.detail)
        }
    }
}

impl From<OutboundError> for ProviderError {
    fn from(error: OutboundError) -> Self {
        transport_error(error, "service injoignable")
    }
}

/// Classe d'une réponse refusée : 429 et 5xx temporaires, tout le reste définitif (400, 401,
/// 403, 422, autre 4xx, redirection non suivie).
pub(crate) fn classify_status(status: u16) -> ProviderError {
    let detail = format!("HTTP {status}");
    if ErrorClass::of_status(status).is_retryable() {
        ProviderError::unavailable(detail)
    } else {
        ProviderError::rejected(detail)
    }
}

/// Fournisseur d'une intégration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    /// Relais SMTP.
    Smtp,
    /// Brevo (API HTTP).
    Brevo,
    /// Mailgun (API HTTP).
    Mailgun,
    /// Postmark (API HTTP).
    Postmark,
    /// Resend (API HTTP).
    Resend,
}

impl Provider {
    /// Fournisseur d'après sa valeur en base.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "smtp" => Some(Self::Smtp),
            "brevo" => Some(Self::Brevo),
            "mailgun" => Some(Self::Mailgun),
            "postmark" => Some(Self::Postmark),
            "resend" => Some(Self::Resend),
            _ => None,
        }
    }

    /// Valeur en base.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Smtp => "smtp",
            Self::Brevo => "brevo",
            Self::Mailgun => "mailgun",
            Self::Postmark => "postmark",
            Self::Resend => "resend",
        }
    }
}

/// Identifiants d'une intégration, lus du coffre-fort (valeur JSON) : SMTP
/// `{ username, password }` (ou `{}` pour un relais sans authentification) ; Brevo, Mailgun,
/// Postmark, Resend `{ api_key }`.
pub enum Credentials {
    /// Relais SMTP sans authentification.
    None,
    /// Identifiant et mot de passe SMTP.
    Login {
        /// Identifiant.
        username: SecretString,
        /// Mot de passe.
        password: SecretString,
    },
    /// Clé d'API.
    ApiKey(SecretString),
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::None => "Credentials::None",
            Self::Login { .. } => "Credentials::Login([REDACTED])",
            Self::ApiKey(_) => "Credentials::ApiKey([REDACTED])",
        })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LoginValue {
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    password: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ApiKeyValue {
    api_key: String,
}

fn secret(text: String) -> Result<SecretString, ProviderError> {
    if text.is_empty() {
        return Err(ProviderError::secret("identifiant vide"));
    }
    SecretString::new(text).map_err(|_| ProviderError::secret("identifiant trop long"))
}

impl Credentials {
    /// Identifiants du fournisseur lus dans la valeur du coffre-fort ; une valeur d'une autre
    /// forme est refusée sans rien en dire.
    pub fn parse(provider: Provider, value: &SecretBytes) -> Result<Self, ProviderError> {
        let shape = || ProviderError::secret("forme des identifiants inattendue");
        match provider {
            Provider::Smtp => {
                let login: LoginValue =
                    serde_json::from_slice(value.expose_secret()).map_err(|_| shape())?;
                match (login.username, login.password) {
                    (Some(username), Some(password)) => Ok(Self::Login {
                        username: secret(username)?,
                        password: secret(password)?,
                    }),
                    (None, None) => Ok(Self::None),
                    _ => Err(shape()),
                }
            }
            _ => {
                let key: ApiKeyValue =
                    serde_json::from_slice(value.expose_secret()).map_err(|_| shape())?;
                Ok(Self::ApiKey(secret(key.api_key)?))
            }
        }
    }

    fn api_key(&self) -> Result<&SecretString, ProviderError> {
        match self {
            Self::ApiKey(key) => Ok(key),
            _ => Err(ProviderError::secret("clé d'API attendue")),
        }
    }
}

/// Message prêt à partir.
pub struct EmailMessage {
    /// Destinataire.
    pub to: String,
    /// Nom du destinataire.
    pub to_name: Option<String>,
    /// Lien de désabonnement en un clic : en-têtes `List-Unsubscribe` et
    /// `List-Unsubscribe-Post: List-Unsubscribe=One-Click` (RFC 8058) ; absent pour un parcours
    /// critique.
    pub list_unsubscribe: Option<String>,
    /// Message rendu.
    pub content: RenderedEmail,
}

impl fmt::Debug for EmailMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EmailMessage")
            .field("to", &"[REDACTED]")
            .field("list_unsubscribe", &self.list_unsubscribe.is_some())
            .field("content", &self.content)
            .finish()
    }
}

/// Envoi accepté par le fournisseur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderReceipt {
    /// Identifiant du message chez le fournisseur, sans chevrons (absent si la réponse
    /// acceptée ne l'a pas donné lisiblement).
    pub message_id: Option<String>,
    /// Code de réponse (SMTP ou HTTP).
    pub code: u16,
}

/// Échec d'envoi classé ; le détail ne contient ni contenu ni identifiant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderError {
    /// Classe.
    pub class: FailureClass,
    /// Code (SMTP à trois chiffres, ou `NOTIFICATION_*`).
    pub code: String,
    /// Détail court.
    pub detail: String,
}

impl ProviderError {
    /// Échec temporaire du fournisseur (réseau, 429, 5xx).
    pub fn unavailable(detail: impl Into<String>) -> Self {
        Self {
            class: FailureClass::Transient,
            code: "NOTIFICATION_PROVIDER_UNAVAILABLE".to_string(),
            detail: detail.into(),
        }
    }

    /// Refus définitif du fournisseur.
    pub fn rejected(detail: impl Into<String>) -> Self {
        Self {
            class: FailureClass::Permanent,
            code: "NOTIFICATION_PROVIDER_REJECTED".to_string(),
            detail: detail.into(),
        }
    }

    /// Réglage ou message refusé avant l'envoi.
    pub fn configuration(detail: impl Into<String>) -> Self {
        Self {
            class: FailureClass::Permanent,
            code: "NOTIFICATION_CONFIGURATION_INVALID".to_string(),
            detail: detail.into(),
        }
    }

    /// Identifiants illisibles ou absents du coffre-fort : temporaire (la tentative suivante
    /// passe à l'intégration éligible suivante, et un secret corrigé sert au tour d'après).
    pub fn secret(detail: impl Into<String>) -> Self {
        Self {
            class: FailureClass::Transient,
            code: "NOTIFICATION_INTEGRATION_SECRET_INVALID".to_string(),
            detail: detail.into(),
        }
    }
}

/// Portée d'une intégration : celle de l'installation (réglée par l'exploitant) ou celle d'une
/// organisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntegrationScope {
    /// Intégration de l'installation (sans organisation).
    Installation,
    /// Intégration d'une organisation.
    Organization,
}

impl IntegrationScope {
    /// Portée de l'intégration réservée.
    pub fn of(integration: &ClaimedIntegration) -> Self {
        if integration.tenant.is_some() {
            Self::Organization
        } else {
            Self::Installation
        }
    }
}

/// Fournisseur d'e-mail.
#[async_trait]
pub trait EmailProvider: Send + Sync {
    /// Envoie un message avec les réglages de l'intégration de portée `scope` et ses
    /// identifiants.
    async fn send(
        &self,
        scope: IntegrationScope,
        settings: &IntegrationSettings,
        message: &EmailMessage,
        credentials: &Credentials,
    ) -> Result<ProviderReceipt, ProviderError>;
}

/// Les cinq fournisseurs, avec leurs adresses d'API fixées dans le code.
pub struct EmailProviders {
    smtp: SmtpProvider,
    api: Arc<http::HttpApi>,
}

impl EmailProviders {
    /// Fournisseurs de production : API en HTTPS seulement, adresses fixes.
    pub fn new() -> NotificationResult<Self> {
        Ok(Self {
            smtp: SmtpProvider::new(REQUEST_TIMEOUT),
            api: Arc::new(http::HttpApi::new(
                ApiEndpoints::production()?,
                outbound_client()?,
            )),
        })
    }

    /// Réservé aux tests : API servies par de faux fournisseurs locaux sous `base`
    /// (`http://127.0.0.1:<port>`, boucle locale seulement : toute autre adresse est refusée) ;
    /// voir [`ApiEndpoints::local`].
    pub fn for_local_tests(base: &str) -> NotificationResult<Self> {
        Ok(Self {
            smtp: SmtpProvider::new(Duration::from_secs(5)),
            api: Arc::new(http::HttpApi::new(
                ApiEndpoints::local(base)?,
                outbound_client()?,
            )),
        })
    }

    /// Mêmes fournisseurs, noms des relais SMTP résolus par `resolver` (tests :
    /// [`StaticResolver`]).
    pub fn with_resolver(mut self, resolver: Arc<dyn HostResolver>) -> Self {
        self.smtp = self.smtp.with_resolver(resolver);
        self
    }

    /// Envoie par le fournisseur `provider` avec les réglages d'une intégration de portée
    /// `scope` (relais SMTP : boucle locale permise à l'installation seule).
    pub async fn send(
        &self,
        provider: Provider,
        scope: IntegrationScope,
        settings: &IntegrationSettings,
        message: &EmailMessage,
        credentials: &Credentials,
    ) -> Result<ProviderReceipt, ProviderError> {
        match provider {
            Provider::Smtp => self.smtp.send(scope, settings, message, credentials).await,
            Provider::Brevo => self.api.brevo(settings, message, credentials).await,
            Provider::Mailgun => self.api.mailgun(settings, message, credentials).await,
            Provider::Postmark => self.api.postmark(settings, message, credentials).await,
            Provider::Resend => self.api.resend(settings, message, credentials).await,
        }
    }
}

/// Envoi par une intégration : identifiants lus dans `lyxal_secrets` (session système de
/// l'hôte, `lyxal_notification` annoncé comme consommateur), puis fournisseur de l'intégration.
#[derive(Clone)]
pub struct EmailDispatcher {
    providers: Arc<EmailProviders>,
    secrets: SecretsClient,
}

impl EmailDispatcher {
    /// Envoi sur les fournisseurs `providers` et le client du coffre-fort `secrets`.
    pub fn new(providers: Arc<EmailProviders>, secrets: SecretsClient) -> Self {
        Self { providers, secrets }
    }

    /// Valeur d'un secret de l'intégration (portée de l'intégration, étiquette `current`).
    pub async fn read_secret(
        &self,
        integration: &ClaimedIntegration,
        path: &str,
    ) -> Result<SecretBytes, ProviderError> {
        read_integration_secret(&self.secrets, integration, path).await
    }

    /// Envoie un message par l'intégration.
    pub async fn send(
        &self,
        integration: &ClaimedIntegration,
        message: &EmailMessage,
    ) -> Result<ProviderReceipt, ProviderError> {
        let provider = Provider::parse(&integration.provider)
            .ok_or_else(|| ProviderError::configuration("fournisseur inconnu"))?;
        let path = integration
            .credentials_path
            .as_deref()
            .ok_or_else(|| ProviderError::secret("chemin des identifiants absent"))?;
        let value = self.read_secret(integration, path).await?;
        let credentials = Credentials::parse(provider, &value)?;
        drop(value);
        self.providers
            .send(
                provider,
                IntegrationScope::of(integration),
                &integration.settings,
                message,
                &credentials,
            )
            .await
    }

    /// Vérifie un retour reçu pour l'intégration avec son secret des retours (lu dans
    /// `lyxal_secrets`) et rend ses événements retenus ; `now` : heure du serveur en secondes Unix.
    pub async fn verify_webhook(
        &self,
        integration: &ClaimedIntegration,
        request: &WebhookRequest<'_>,
        now: i64,
    ) -> Result<Vec<ProviderEvent>, WebhookError> {
        let provider = Provider::parse(&integration.provider).ok_or(WebhookError::Secret)?;
        let path = integration
            .webhook_path
            .as_deref()
            .ok_or(WebhookError::Secret)?;
        let secret = self
            .read_secret(integration, path)
            .await
            .map_err(|_| WebhookError::Secret)?;
        ProviderWebhook::verify(provider, &secret, request, now)
    }

    /// Essai d'une intégration (D6) : un court e-mail en français et en anglais à `to`.
    pub async fn send_test(
        &self,
        integration: &ClaimedIntegration,
        to: &str,
    ) -> Result<ProviderReceipt, ProviderError> {
        let message = EmailMessage {
            to: to.to_string(),
            to_name: None,
            list_unsubscribe: None,
            content: RenderedEmail {
                subject: "Lyxal : e-mail d'essai / test email".to_string(),
                html: "<p>Cet e-mail d'essai confirme que l'intégration fonctionne.</p>\n<p lang=\"en\">This test email confirms that the integration works.</p>".to_string(),
                text: "Cet e-mail d'essai confirme que l'intégration fonctionne.\n\nThis test email confirms that the integration works.\n".to_string(),
            },
        };
        self.send(integration, &message).await
    }
}

/// Valeur d'un secret d'une intégration dans `lyxal_secrets` (portée de l'intégration, étiquette
/// `current`, chemin tracé ; `lyxal_notification` annoncé comme consommateur).
pub async fn read_integration_secret(
    secrets: &SecretsClient,
    integration: &ClaimedIntegration,
    path: &str,
) -> Result<SecretBytes, ProviderError> {
    secrets
        .read(ClientRead {
            tenant: integration.tenant.as_ref().map(ToSql::to_sql),
            path: path.to_string(),
            label: None,
        })
        .await
        .map(|revealed| revealed.value)
        .map_err(|error| ProviderError::secret(format!("lecture refusée ({})", error.code())))
}

/// Clé d'enregistrement d'une intégration (segment de l'adresse des retours de l'hôte).
pub fn integration_key(integration: &ClaimedIntegration) -> Option<String> {
    match &integration.id.key {
        surrealdb::types::RecordIdKey::String(key) => Some(key.clone()),
        surrealdb::types::RecordIdKey::Number(key) => Some(key.to_string()),
        _ => None,
    }
}

/// Envoi des SMS, des messages de messagerie et des appels d'adresse web : identifiants lus dans
/// `lyxal_secrets` (session système de l'hôte), adresses ouvertes en mémoire par le worker.
#[derive(Clone)]
pub struct ChannelDispatcher {
    sms: Arc<SmsApi>,
    chat: Arc<ChatSender>,
    secrets: SecretsClient,
    callback_base: Option<String>,
}

impl fmt::Debug for ChannelDispatcher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChannelDispatcher")
            .field("secrets", &self.secrets)
            .field("callback_base", &self.callback_base)
            .finish_non_exhaustive()
    }
}

impl ChannelDispatcher {
    /// Envoi par les API de SMS `sms`, les messageries `chat` et le coffre-fort `secrets` ;
    /// `public_url` : adresse publique de l'hôte (retours de livraison des SMS demandés message
    /// par message à `{public_url}/api/v1/notification/webhooks/{intégration}`).
    pub fn new(
        sms: Arc<SmsApi>,
        chat: Arc<ChatSender>,
        secrets: SecretsClient,
        public_url: Option<&str>,
    ) -> Self {
        Self {
            sms,
            chat,
            secrets,
            callback_base: public_url.map(|url| url.trim().trim_end_matches('/').to_string()),
        }
    }

    /// Adresse des retours d'une intégration qui a un secret des retours.
    pub fn callback_url(&self, integration: &ClaimedIntegration) -> Option<String> {
        integration.webhook_path.as_ref()?;
        Some(format!(
            "{}/api/v1/notification/webhooks/{}",
            self.callback_base.as_deref()?,
            integration_key(integration)?
        ))
    }

    /// Envoie un SMS à `to` (E.164) par l'intégration ; `unicode` : texte hors de l'alphabet GSM.
    pub async fn send_sms(
        &self,
        integration: &ClaimedIntegration,
        to: &str,
        text: &str,
        unicode: bool,
    ) -> Result<ProviderReceipt, ProviderError> {
        let provider = SmsProvider::parse(&integration.provider)
            .ok_or_else(|| ProviderError::configuration("fournisseur de SMS inconnu"))?;
        let path = integration
            .credentials_path
            .as_deref()
            .ok_or_else(|| ProviderError::secret("chemin des identifiants absent"))?;
        let value = read_integration_secret(&self.secrets, integration, path).await?;
        let credentials = SmsCredentials::parse(provider, &value)?;
        drop(value);
        let message = SmsMessage {
            to: to.to_string(),
            text: text.to_string(),
            unicode,
            status_callback: self.callback_url(integration),
        };
        self.sms
            .send(provider, &integration.settings, &message, &credentials)
            .await
    }

    /// Message à une adresse de messagerie : adresse de webhook ouverte en mémoire, ou salon
    /// Telegram (jeton du robot lu dans le coffre-fort).
    #[allow(clippy::too_many_arguments)]
    pub async fn send_chat(
        &self,
        integration: &ClaimedIntegration,
        service: ChatService,
        url: Option<&SecretString>,
        chat_id: Option<&str>,
        title: Option<&str>,
        text: &str,
        allowed_hosts: &[String],
    ) -> Result<ProviderReceipt, ProviderError> {
        if service == ChatService::Telegram {
            let path = integration
                .credentials_path
                .as_deref()
                .ok_or_else(|| ProviderError::secret("chemin du jeton du robot absent"))?;
            let value = read_integration_secret(&self.secrets, integration, path).await?;
            let token = telegram_token(&value)?;
            drop(value);
            let chat_id = chat_id.ok_or_else(|| missing("chat_id"))?;
            return self
                .chat
                .send_chat(
                    service,
                    ChatTarget::Telegram {
                        bot_token: &token,
                        chat_id,
                    },
                    title,
                    text,
                    allowed_hosts,
                )
                .await;
        }
        let url = url.ok_or_else(|| ProviderError::configuration("adresse absente"))?;
        self.chat
            .send_chat(
                service,
                ChatTarget::Webhook(url),
                title,
                text,
                allowed_hosts,
            )
            .await
    }

    /// Appel signé d'une adresse web.
    pub async fn call_webhook(
        &self,
        url: &SecretString,
        key: &lyxal_crypto::HmacKey,
        delivery_id: &str,
        body: &serde_json::Value,
        allowed_hosts: &[String],
        now: i64,
    ) -> Result<ProviderReceipt, ProviderError> {
        self.chat
            .call_webhook(url, key, delivery_id, body, allowed_hosts, now)
            .await
    }

    /// Vérifie un retour de livraison d'un SMS avec le secret des retours de l'intégration ;
    /// `now` : heure du serveur en secondes Unix.
    pub async fn verify_webhook(
        &self,
        integration: &ClaimedIntegration,
        request: &WebhookRequest<'_>,
        now: i64,
    ) -> Result<Vec<ProviderEvent>, WebhookError> {
        let provider = SmsProvider::parse(&integration.provider).ok_or(WebhookError::Secret)?;
        let path = integration
            .webhook_path
            .as_deref()
            .ok_or(WebhookError::Secret)?;
        let secret = read_integration_secret(&self.secrets, integration, path)
            .await
            .map_err(|_| WebhookError::Secret)?;
        ProviderWebhook::verify_sms(provider, &secret, request, now)
    }
}

/// Envoi des notifications push : identifiants lus dans `lyxal_secrets` (session système de
/// l'hôte, `lyxal_notification` annoncé comme consommateur), puis service push de l'intégration.
#[derive(Clone)]
pub struct PushDispatcher {
    api: Arc<PushApi>,
    secrets: SecretsClient,
}

impl fmt::Debug for PushDispatcher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PushDispatcher")
            .field("secrets", &self.secrets)
            .finish_non_exhaustive()
    }
}

impl PushDispatcher {
    /// Envoi par les services push `api` et le coffre-fort `secrets`.
    pub fn new(api: Arc<PushApi>, secrets: SecretsClient) -> Self {
        Self { api, secrets }
    }

    /// Identifiants de l'intégration lus dans le coffre-fort (chemin tracé).
    pub async fn credentials(
        &self,
        integration: &ClaimedIntegration,
    ) -> Result<PushCredentials, ProviderError> {
        let service = PushService::parse(&integration.provider)
            .ok_or_else(|| ProviderError::configuration("service push inconnu"))?;
        let path = integration
            .credentials_path
            .as_deref()
            .ok_or_else(|| ProviderError::secret("chemin des identifiants absent"))?;
        let value = read_integration_secret(&self.secrets, integration, path).await?;
        PushCredentials::parse(service, &value)
    }

    /// Envoie une notification à un appareil avec les identifiants `credentials` de
    /// l'intégration (lus une fois par étape et par intégration).
    pub async fn send(
        &self,
        integration: &ClaimedIntegration,
        credentials: &PushCredentials,
        target: &PushTarget<'_>,
        message: &PushMessage,
    ) -> Result<ProviderReceipt, PushFailure> {
        self.api
            .send(integration, credentials, target, message)
            .await
    }
}

impl fmt::Debug for EmailDispatcher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EmailDispatcher")
            .field("secrets", &self.secrets)
            .finish_non_exhaustive()
    }
}

/// Identifiant d'un message sans espaces ni chevrons (`<id@domaine>` → `id@domaine`) : même
/// forme à l'envoi et dans les retours.
pub fn normalize_message_id(value: &str) -> Option<String> {
    let trimmed = value
        .trim()
        .trim_start_matches('<')
        .trim_end_matches('>')
        .trim();
    if trimmed.is_empty() || trimmed.len() > 512 || trimmed.chars().any(char::is_control) {
        return None;
    }
    Some(trimmed.to_string())
}

/// Adresse sûre dans un en-tête : sans espace, chevron, guillemet ni caractère de contrôle.
pub(crate) fn header_address(address: &str) -> Result<&str, ProviderError> {
    if address.is_empty()
        || !address.contains('@')
        || address.chars().any(|c| {
            c.is_control() || c.is_whitespace() || matches!(c, '<' | '>' | '"' | ',' | ';')
        })
    {
        return Err(ProviderError::configuration("adresse invalide"));
    }
    Ok(address)
}

/// Nom affiché d'une adresse, entre guillemets (contrôles retirés, `"` et `\` échappés) :
/// `"Nom" <adresse>`, ou l'adresse seule.
pub(crate) fn mailbox(name: Option<&str>, address: &str) -> Result<String, ProviderError> {
    let address = header_address(address)?;
    let name = name
        .map(|n| n.chars().filter(|c| !c.is_control()).collect::<String>())
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty());
    Ok(match name {
        Some(name) => format!(
            "\"{}\" <{address}>",
            name.replace('\\', "\\\\").replace('"', "\\\"")
        ),
        None => address.to_string(),
    })
}

/// Lien de désabonnement sûr dans un en-tête (fait par `UnsubscribeLinks` : ASCII sans espace ni
/// chevron).
pub(crate) fn unsubscribe_header(url: &str) -> Result<&str, ProviderError> {
    if !url.is_ascii() || url.contains(|c: char| c.is_whitespace() || c == '<' || c == '>') {
        return Err(ProviderError::configuration(
            "lien de désabonnement invalide",
        ));
    }
    Ok(url)
}

/// Valeur d'erreur de configuration pour un réglage absent.
pub(crate) fn missing(field: &str) -> ProviderError {
    ProviderError::configuration(format!("réglage {field} absent"))
}

/// Adresse d'expédition d'une intégration e-mail.
pub(crate) fn from_address(settings: &IntegrationSettings) -> Result<&str, ProviderError> {
    settings
        .from_address
        .as_deref()
        .ok_or_else(|| missing("from_address"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(value: &str) -> SecretBytes {
        SecretBytes::new(value.as_bytes().to_vec()).expect("valeur")
    }

    #[test]
    fn credentials_are_read_by_provider_and_never_shown() {
        let login = Credentials::parse(
            Provider::Smtp,
            &bytes(r#"{"username":"relais","password":"motdepasse-tres-secret"}"#),
        )
        .expect("identifiants");
        assert!(matches!(login, Credentials::Login { .. }));
        assert!(!format!("{login:?}").contains("motdepasse"));
        assert!(matches!(
            Credentials::parse(Provider::Smtp, &bytes("{}")).expect("sans authentification"),
            Credentials::None
        ));
        let key = Credentials::parse(Provider::Brevo, &bytes(r#"{"api_key":"xkeysib-123"}"#))
            .expect("clé");
        assert!(!format!("{key:?}").contains("xkeysib"));
        for (provider, value) in [
            (Provider::Smtp, r#"{"username":"seul"}"#),
            (Provider::Brevo, r#"{"api_key":"k","extra":1}"#),
            (Provider::Resend, "pas du json"),
            (Provider::Postmark, r#"{"api_key":""}"#),
        ] {
            let error = Credentials::parse(provider, &bytes(value)).expect_err(value);
            assert_eq!(error.code, "NOTIFICATION_INTEGRATION_SECRET_INVALID");
            assert!(!error.detail.contains("xkeysib"));
        }
    }

    #[test]
    fn mailboxes_and_ids_are_safe_in_headers() {
        assert_eq!(
            mailbox(Some("Alpha \"BTP\"\r\nBcc: x"), "devis@alpha.test").expect("adresse"),
            "\"Alpha \\\"BTP\\\"Bcc: x\" <devis@alpha.test>"
        );
        assert_eq!(mailbox(None, "a@b.test").expect("adresse"), "a@b.test");
        assert!(mailbox(None, "a@b.test\r\nBcc: c@d.test").is_err());
        assert!(mailbox(None, "a@b.test, c@d.test").is_err());
        assert_eq!(
            normalize_message_id(" <abc@mg.test> ").as_deref(),
            Some("abc@mg.test")
        );
        assert_eq!(normalize_message_id("<>"), None);
        assert!(unsubscribe_header("https://lyxal.test/u?t=a b").is_err());
    }

    #[test]
    fn statuses_are_classified() {
        for status in [429, 500, 502, 503] {
            assert_eq!(
                classify_status(status).class,
                FailureClass::Transient,
                "{status}"
            );
        }
        for status in [301, 302, 400, 401, 403, 404, 413, 422] {
            assert_eq!(
                classify_status(status).class,
                FailureClass::Permanent,
                "{status}"
            );
        }
        assert_eq!(classify_status(422).code, "NOTIFICATION_PROVIDER_REJECTED");
        assert_eq!(
            classify_status(503).code,
            "NOTIFICATION_PROVIDER_UNAVAILABLE"
        );
    }

    #[test]
    fn transport_failures_keep_their_codes() {
        let failed = |failure| OutboundError::new(failure, "détail court");
        let forbidden = transport_error(failed(Failure::Forbidden), "x");
        assert_eq!(
            (forbidden.code.as_str(), forbidden.class),
            (
                "NOTIFICATION_DESTINATION_FORBIDDEN",
                FailureClass::Permanent
            )
        );
        assert_eq!(
            transport_error(failed(Failure::Invalid), "x").code,
            "NOTIFICATION_CONFIGURATION_INVALID"
        );
        assert_eq!(
            transport_error(failed(Failure::Credentials), "x").code,
            "NOTIFICATION_INTEGRATION_SECRET_INVALID"
        );
        let unreachable = transport_error(failed(Failure::Connect), "fournisseur injoignable");
        assert_eq!(
            (unreachable.code.as_str(), unreachable.detail.as_str()),
            (
                "NOTIFICATION_PROVIDER_UNAVAILABLE",
                "fournisseur injoignable"
            )
        );
        assert_eq!(
            transport_error(failed(Failure::Timeout), "x").detail,
            "délai dépassé"
        );
    }
}
