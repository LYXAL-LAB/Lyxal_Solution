//! Points d'arrivée des webhooks côté hôte (plan §9.1, §8.6) : [`Webhooks`].
//!
//! * **Création** au nom de l'appelant (`fn::connect_webhook_create` : droits, connecteur
//!   permis, déclencheur, configuration) : clé de l'adresse tirée par `OsRng` (256 bits), seule
//!   son empreinte SHA-256 est rangée en base ; secret de signature selon le déclencheur —
//!   `generated` (tiré par Lyxal), `supplied` (saisi : secret d'une application Slack, d'un
//!   point Stripe créé à la main), `provider` (rendu une seule fois par le fournisseur à la
//!   création du point chez lui, Stripe) — rangé dans `lyxal_secrets` (`{ secret, key }`, sorte
//!   `signing_key`, `lyxal_connect` seul consommateur) ; abonnement chez le fournisseur créé
//!   par le schéma du déclencheur ([`crate::subscriptions`]) au nom de l'appelant. Tout échec
//!   retire le point d'arrivée et détruit son secret. L'adresse est rendue, et le secret tiré
//!   par Lyxal d'un point manuel (à coller chez l'expéditeur), **une seule fois**.
//! * **Suppression** au nom de l'appelant : point retiré (`404` aussitôt), abonnement supprimé
//!   chez le fournisseur au mieux (au nom de l'auteur du point), secret détruit aussitôt
//!   (`fn::connect_webhook_secret_destroy`, décision du CTO) ; en échec, la tâche
//!   `connect.purge` reprend la destruction.
//! * **Renouvellement** (tâche `connect.webhook_renew`) : abonnement prolongé ou recréé avant
//!   son échéance, ou à la demande du fournisseur (cycle de vie Microsoft).
//! * **Suppression d'une connexion** (décision du CTO, [`Webhooks::teardown_connection`]) : les
//!   abonnements de ses points d'arrivée sont supprimés chez le fournisseur **d'abord**, au mieux,
//!   avec le jeton encore en place ; puis [`crate::Connections`] révoque le jeton et détruit les
//!   secrets.
//!
//! Chaque suppression d'un abonnement chez le fournisseur est notée au journal
//! (`fn::connect_webhook_remote_delete_record`) et comptée ([`crate::WebhookStats`], sonde) ; un
//! échec n'empêche jamais le retrait.

use std::fmt;
use std::sync::Arc;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use lyxal_crypto::{sha256_hex, SecretString};
use lyxal_secrets::models::{SecretCreateParams, Stage};
use lyxal_secrets::{ClientRead, ClientWrite, SecretsClient, SecretsStore};
use lyxal_surreal::{SurrealValue, ToSql};
use rand_core::{OsRng, RngCore};
use serde_json::Value;

use crate::client::ConnectClient;
use crate::credentials::{signing_address_key, signing_secret, signing_secret_value};
use crate::error::{ConnectError, ConnectResult, SECRET_UNAVAILABLE};
use crate::models::{
    RemoteDeleteOutcome, RemoteDeleteParams, RenewDueItem, RenewedParams, Subscriber,
    TeardownListParams, WebhookCallPrepared, WebhookCreateParams, WebhookCreated, WebhookRefParams,
    WebhookSystemParams, WebhookTeardownParams, WebhookView,
};
use crate::store::ConnectStore;
use crate::subscriptions::{self, SubscriptionOutcome, SUBSCRIPTION_FAILED};
use crate::tokens::{datetime_from_unix, now_unix};
use crate::webhook::{WebhookReceiver, WEBHOOK_PATH};
use crate::MODULE_ID;

/// Paramètres invalides (secret de signature exigé ou refusé par le déclencheur).
const INVALID_PARAMETERS: &str = "CONNECT_INVALID_PARAMETERS";

/// Demande de création d'un point d'arrivée.
#[derive(Default)]
pub struct WebhookRequest {
    /// Organisation (`auth_organization:<clé>` ; aucune : application de l'installation).
    pub tenant: Option<String>,
    /// Connexion (abonnement, point manuel).
    pub connection: Option<String>,
    /// Application (webhook d'application).
    pub app: Option<String>,
    /// Connecteur de réception seule (webhook générique).
    pub connector: Option<String>,
    /// Déclencheur des données du connecteur.
    pub trigger: String,
    /// Configuration du déclencheur.
    pub config: Option<Value>,
    /// Abonné (module et référence).
    pub subscriber: Option<Subscriber>,
    /// Secret de signature saisi (déclencheur `supplied`, ou `provider` sans création par l'API).
    pub signing_secret: Option<SecretString>,
    /// Langue des erreurs.
    pub language: Option<String>,
}

impl fmt::Debug for WebhookRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WebhookRequest")
            .field("tenant", &self.tenant)
            .field("connection", &self.connection)
            .field("app", &self.app)
            .field("connector", &self.connector)
            .field("trigger", &self.trigger)
            .field(
                "signing_secret",
                &self.signing_secret.as_ref().map(|_| "[REDACTED]"),
            )
            .finish_non_exhaustive()
    }
}

/// Point d'arrivée créé : rendu une seule fois avec son adresse (et le secret tiré par Lyxal
/// d'un point manuel, à coller chez l'expéditeur).
pub struct WebhookCreatedOutcome {
    /// Point d'arrivée (après l'abonnement chez le fournisseur).
    pub webhook: WebhookView,
    /// Adresse publique (`<public_base_url>/api/v1/connect/webhooks/<clé>`).
    pub url: SecretString,
    /// Secret de signature tiré par Lyxal, pour un point manuel seulement.
    pub signing_secret: Option<SecretString>,
}

impl fmt::Debug for WebhookCreatedOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WebhookCreatedOutcome")
            .field("webhook", &self.webhook.id)
            .field("url", &"[REDACTED]")
            .field(
                "signing_secret",
                &self.signing_secret.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

/// Points d'arrivée côté hôte, sur la session système.
#[derive(Clone)]
pub struct Webhooks {
    system: ConnectStore,
    vault: SecretsStore,
    secrets: SecretsClient,
    client: Option<Arc<ConnectClient>>,
    public_base_url: Option<String>,
    receiver: Option<Arc<WebhookReceiver>>,
}

impl fmt::Debug for Webhooks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Webhooks").finish_non_exhaustive()
    }
}

/// Texte aléatoire de 256 bits (base64url), tiré par `OsRng`.
fn random_text() -> ConnectResult<SecretString> {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    SecretString::new(URL_SAFE_NO_PAD.encode(bytes))
        .map_err(|_| ConnectError::refused(SECRET_UNAVAILABLE, "valeur tirée trop longue"))
}

fn secret_error(error: &lyxal_secrets::SecretsError) -> ConnectError {
    ConnectError::refused(SECRET_UNAVAILABLE, error.code())
}

impl Webhooks {
    /// Service sur la session système `system` (store de `lyxal_connect` et `vault` de
    /// `lyxal_secrets`), le client du coffre-fort du module, l'exécution des opérations (pour
    /// les abonnements ; sans elle, seuls les points sans abonnement sont créés) et l'adresse
    /// publique de la console (`public_base_url` ; sans elle, aucun point d'arrivée n'est créé
    /// ni aucun abonnement renouvelé, la suppression reste possible).
    pub fn new(
        system: ConnectStore,
        vault: SecretsStore,
        secrets: SecretsClient,
        client: Option<Arc<ConnectClient>>,
        public_base_url: Option<String>,
    ) -> Self {
        Self {
            system,
            vault,
            secrets,
            client,
            public_base_url: public_base_url.map(|url| url.trim_end_matches('/').to_string()),
            receiver: None,
        }
    }

    /// Même service, qui fait oublier au récepteur du nœud le secret d'un point retiré.
    pub fn with_receiver(mut self, receiver: Arc<WebhookReceiver>) -> Self {
        self.receiver = Some(receiver);
        self
    }

    /// Vrai si l'adresse publique est connue (création et renouvellement possibles).
    pub fn addressable(&self) -> bool {
        self.public_base_url.is_some()
    }

    fn address(&self, key: &SecretString) -> ConnectResult<SecretString> {
        let base = self.public_base_url.as_deref().ok_or_else(|| {
            ConnectError::refused(SUBSCRIPTION_FAILED, "adresse publique de l'hôte absente")
        })?;
        SecretString::new(format!("{base}{WEBHOOK_PATH}{}", key.expose_secret()))
            .map_err(|_| ConnectError::refused(SECRET_UNAVAILABLE, "adresse trop longue"))
    }

    fn client(&self) -> ConnectResult<&Arc<ConnectClient>> {
        self.client.as_ref().ok_or_else(|| {
            ConnectError::refused(
                SUBSCRIPTION_FAILED,
                "exécution des opérations désactivée (clé de l'exécutant absente)",
            )
        })
    }

    /// Crée un point d'arrivée au nom de l'appelant (`caller`).
    pub async fn create(
        &self,
        caller: &ConnectStore,
        request: WebhookRequest,
    ) -> ConnectResult<WebhookCreatedOutcome> {
        let key = random_text()?;
        let created = caller
            .webhook_create(WebhookCreateParams {
                tenant: request.tenant.clone(),
                connection: request.connection.clone(),
                app: request.app.clone(),
                connector: request.connector.clone(),
                trigger: request.trigger.clone(),
                key_hash: sha256_hex(key.expose_secret().as_bytes()),
                config: request.config.clone().map(SurrealValue::into_value),
                subscriber: request.subscriber.clone(),
                language: request.language.clone(),
            })
            .await?;
        match self.finish(&created, &key, request.signing_secret).await {
            Ok(outcome) => Ok(outcome),
            Err(error) => {
                self.abandon(&created).await;
                Err(error)
            }
        }
    }

    /// Secret rangé et abonnement créé chez le fournisseur ; l'appelant retire le point en échec.
    async fn finish(
        &self,
        created: &WebhookCreated,
        key: &SecretString,
        supplied: Option<SecretString>,
    ) -> ConnectResult<WebhookCreatedOutcome> {
        let id = created.id.to_sql();
        let subscription = created.subscription.is_some();
        let (secret, returned) = match (created.secret.as_str(), supplied) {
            ("supplied" | "provider", Some(secret)) => (Some(secret), false),
            ("supplied", None) => {
                return Err(ConnectError::refused(
                    INVALID_PARAMETERS,
                    "secret de signature exigé par le déclencheur",
                ))
            }
            ("provider", None) => (None, false),
            (_, Some(_)) => {
                return Err(ConnectError::refused(
                    INVALID_PARAMETERS,
                    "le secret de ce déclencheur est tiré par Lyxal",
                ))
            }
            (_, None) => (Some(random_text()?), !subscription),
        };
        let address = self.address(key)?;
        let now = now_unix();
        let (secret, outcome) = match secret {
            Some(secret) => {
                self.store_secret(created, &secret, key).await?;
                // Abonnement après le rangement : le fournisseur peut appeler l'adresse
                // pendant sa création (poignée de main de Microsoft, message sync de Google)
                let outcome = match (subscription, created.secret.as_str()) {
                    (true, "provider") | (false, _) => None,
                    (true, _) => Some(
                        self.subscribe(&id, address.expose_secret(), Some(&secret), now)
                            .await?,
                    ),
                };
                (secret, outcome)
            }
            None => {
                // Secret rendu par le fournisseur (Stripe) : point créé chez lui d'abord
                let outcome = self
                    .subscribe(&id, address.expose_secret(), None, now)
                    .await?;
                let Some(secret) = outcome
                    .provider_secret
                    .as_ref()
                    .map(crate::credentials::copy)
                    .transpose()?
                else {
                    return Err(ConnectError::refused(
                        SUBSCRIPTION_FAILED,
                        "secret du point d'arrivée absent",
                    ));
                };
                if let Err(error) = self.store_secret(created, &secret, key).await {
                    self.remove_remote(&id, outcome.subscription_id.clone())
                        .await;
                    return Err(error);
                }
                (secret, Some(outcome))
            }
        };
        let webhook = match outcome {
            Some(outcome) => {
                let recorded = self.record(&id, &outcome).await;
                if recorded.is_err() {
                    self.remove_remote(&id, outcome.subscription_id.clone())
                        .await;
                }
                recorded?
            }
            None => {
                self.system
                    .webhook_get(WebhookRefParams {
                        webhook: id,
                        language: None,
                    })
                    .await?
            }
        };
        Ok(WebhookCreatedOutcome {
            webhook,
            url: address,
            signing_secret: returned.then_some(secret),
        })
    }

    /// Fiche `signing_key` (`lyxal_connect` seul consommateur, `restricted`) et sa valeur.
    async fn store_secret(
        &self,
        created: &WebhookCreated,
        secret: &SecretString,
        key: &SecretString,
    ) -> ConnectResult<()> {
        let tenant = created.tenant.as_ref().map(ToSql::to_sql);
        let mut fiche =
            SecretCreateParams::new(tenant.clone(), created.secret_path.clone(), "signing_key");
        fiche.consumers = vec![MODULE_ID.to_string()];
        fiche.visibility = Some("restricted".to_string());
        fiche.description = Some(format!(
            "Secret de signature d'un webhook {} ({})",
            created.connector, created.trigger
        ));
        self.vault
            .secret_create(fiche)
            .await
            .map_err(|error| secret_error(&lyxal_secrets::SecretsError::from(error)))?;
        self.secrets
            .write(ClientWrite {
                tenant,
                path: created.secret_path.clone(),
                value: signing_secret_value(secret, key)?,
                stage: Stage::Current,
            })
            .await
            .map_err(|error| secret_error(&error))?;
        Ok(())
    }

    /// Abonnement créé chez le fournisseur, au nom de l'auteur du point d'arrivée.
    async fn subscribe(
        &self,
        webhook: &str,
        address: &str,
        secret: Option<&SecretString>,
        now: i64,
    ) -> ConnectResult<SubscriptionOutcome> {
        let client = self.client()?;
        let prepared = self
            .system
            .webhook_call_prepare(WebhookSystemParams {
                webhook: webhook.to_string(),
                language: None,
            })
            .await?;
        subscriptions::create(
            client,
            &prepared.call,
            &prepared.webhook,
            address,
            secret,
            now,
        )
        .await
    }

    /// Abonnement noté sur le point d'arrivée (`fn::connect_webhook_renewed`).
    async fn record(
        &self,
        webhook: &str,
        outcome: &SubscriptionOutcome,
    ) -> ConnectResult<WebhookView> {
        Ok(self
            .system
            .webhook_renewed(RenewedParams {
                webhook: webhook.to_string(),
                expires_at: outcome.expires_at.and_then(datetime_from_unix),
                subscription_id: outcome.subscription_id.clone(),
                subscription_resource: outcome.resource.clone(),
                language: None,
            })
            .await?)
    }

    /// Abonnement d'un point d'arrivée supprimé au mieux chez le fournisseur.
    async fn remove_remote(&self, webhook: &str, subscription_id: Option<String>) -> bool {
        self.remove_remote_with(webhook, subscription_id, false)
            .await
    }

    /// Abonnement supprimé au mieux chez le fournisseur, avec le contexte de l'auteur (point
    /// d'arrivée retiré, connexion active) ou celui de la suppression d'une connexion
    /// (`teardown`) ; issue notée au journal et comptée, jamais rendue en erreur. Vrai si
    /// l'abonnement est supprimé (ou déjà absent chez le fournisseur).
    async fn remove_remote_with(
        &self,
        webhook: &str,
        subscription_id: Option<String>,
        teardown: bool,
    ) -> bool {
        let result = async {
            let client = self.client()?;
            let prepared: WebhookCallPrepared = if teardown {
                self.system
                    .webhook_teardown_prepare(WebhookTeardownParams {
                        webhook: webhook.to_string(),
                        teardown: true,
                    })
                    .await?
            } else {
                self.system
                    .webhook_call_prepare(WebhookSystemParams {
                        webhook: webhook.to_string(),
                        language: None,
                    })
                    .await?
            };
            let mut target = prepared.webhook;
            if subscription_id.is_some() {
                target.subscription_id = subscription_id;
            }
            subscriptions::delete(client, &prepared.call, &target).await
        }
        .await;
        let (outcome, code) = match &result {
            Ok(()) => (RemoteDeleteOutcome::Removed, None),
            Err(error) => {
                tracing::warn!(code = %error.code(), "abonnement d'un point d'arrivée non supprimé chez le fournisseur");
                (RemoteDeleteOutcome::Failed, Some(error.code()))
            }
        };
        if let Some(receiver) = &self.receiver {
            receiver.stats().record_remote_delete(result.is_ok());
        }
        if let Err(error) = self
            .system
            .webhook_remote_delete_record(RemoteDeleteParams {
                webhook: webhook.to_string(),
                outcome,
                code,
            })
            .await
        {
            tracing::warn!(code = %ConnectError::from(error).code(), "issue de la suppression d'un abonnement non journalisée");
        }
        result.is_ok()
    }

    /// Suppression d'une connexion (décision du CTO) : abonnements de ses points d'arrivée
    /// supprimés chez le fournisseur, au mieux, **avant** la révocation du jeton et la
    /// destruction des secrets (connexion déjà supprimée en base, secrets encore en place).
    /// Rend le nombre d'abonnements supprimés et en échec ; un échec est journalisé et compté,
    /// jamais bloquant.
    pub async fn teardown_connection(&self, connection: &str) -> (u32, u32) {
        let listed = match self
            .system
            .webhook_teardown_list(TeardownListParams {
                connection: connection.to_string(),
            })
            .await
        {
            Ok(listed) => listed,
            Err(error) => {
                tracing::warn!(code = %ConnectError::from(error).code(), "abonnements d'une connexion supprimée non listés");
                return (0, 0);
            }
        };
        let (mut removed, mut failed) = (0, 0);
        for item in &listed.items {
            if self
                .remove_remote_with(&item.webhook.to_sql(), None, true)
                .await
            {
                removed += 1;
            } else {
                failed += 1;
            }
        }
        (removed, failed)
    }

    /// Point d'arrivée en échec retiré par la session système, secret détruit.
    async fn abandon(&self, created: &WebhookCreated) {
        let id = created.id.to_sql();
        if let Err(error) = self
            .system
            .webhook_delete(WebhookRefParams {
                webhook: id.clone(),
                language: None,
            })
            .await
        {
            tracing::warn!(code = %ConnectError::from(error).code(), "point d'arrivée en échec non retiré");
            return;
        }
        // Échec journalisé ; la tâche connect.purge reprend la destruction
        let _ = self.destroy_secret(&id).await;
    }

    async fn destroy_secret(&self, webhook: &str) -> ConnectResult<WebhookView> {
        if let Some(receiver) = &self.receiver {
            receiver.forget(webhook);
        }
        self.system
            .webhook_secret_destroy(WebhookSystemParams {
                webhook: webhook.to_string(),
                language: None,
            })
            .await
            .map_err(|error| {
                let error = ConnectError::from(error);
                tracing::warn!(code = %error.code(), "secret d'un point d'arrivée retiré non détruit");
                error
            })
    }

    /// Retire un point d'arrivée au nom de l'appelant : abonnement supprimé au mieux chez le
    /// fournisseur, secret de signature détruit aussitôt. Un refus du coffre-fort est rendu (le
    /// point est retiré, `connect.purge` reprend la destruction).
    pub async fn delete(&self, caller: &ConnectStore, webhook: &str) -> ConnectResult<WebhookView> {
        let deleted = caller
            .webhook_delete(WebhookRefParams {
                webhook: webhook.to_string(),
                language: None,
            })
            .await?;
        let id = deleted.id.to_sql();
        if deleted.subscription_id.is_some() {
            self.remove_remote(&id, None).await;
        }
        self.destroy_secret(&id).await
    }

    /// Renouvelle l'abonnement d'un point d'arrivée (tâche `connect.webhook_renew`).
    pub async fn renew(&self, item: &RenewDueItem) -> ConnectResult<WebhookView> {
        let client = self.client()?;
        let webhook = item.webhook.to_sql();
        let prepared = self
            .system
            .webhook_call_prepare(WebhookSystemParams {
                webhook: webhook.clone(),
                language: None,
            })
            .await?;
        let read = self
            .secrets
            .read(ClientRead {
                tenant: item.tenant.as_ref().map(ToSql::to_sql),
                path: prepared.webhook.secret_path.clone(),
                label: None,
            })
            .await
            .map_err(|error| secret_error(&error))?;
        let secret = signing_secret(&read.value)?;
        let address = self.address(&signing_address_key(&read.value)?)?;
        let outcome = subscriptions::renew(
            client,
            &prepared.call,
            &prepared.webhook,
            address.expose_secret(),
            &secret,
            now_unix(),
        )
        .await?;
        self.record(&webhook, &outcome).await
    }
}
