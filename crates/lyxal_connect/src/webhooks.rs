//! Points d'arrivée des webhooks côté hôte : [`Webhooks`].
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
//! * **Réaffichage de l'adresse** (plan §5.4, [`Webhooks::reveal_url`]) au nom de l'appelant
//!   (`fn::connect_webhook_url_reveal` : droit, point actif, réaffichage compté et journalisé) :
//!   clé de l'adresse lue dans la fiche du secret en service (`lyxal_secrets`), avec le jeton de
//!   vérification d'une poignée de main `GET` (Meta) et le jeton reçu de Notion, à recopier chez
//!   le fournisseur.
//! * **Rotation sans coupure du secret** (plan §5.4, [`Webhooks::rotate`]) au nom de
//!   l'appelant : `fn::connect_webhook_rotate_begin` réserve le chemin du nouveau secret ; le
//!   nouveau secret (tiré par `OsRng`, saisi, ou rendu par le fournisseur) est rangé avec la clé
//!   de l'adresse ; l'abonnement chez le fournisseur le reçoit (recréé, ou modifié en place) ;
//!   `fn::connect_webhook_rotate_commit` bascule (l'ancien secret reste accepté pendant le
//!   chevauchement, puis `connect.purge` le détruit). Un abonnement recréé garde l'ancien chez le
//!   fournisseur jusqu'à la fin du chevauchement (décision du CTO du 2026-12-02 : ses renvois ne
//!   sont pas perdus) ; la tâche `connect.purge` le supprime alors au mieux
//!   ([`Webhooks::remove_previous_subscriptions`] : échec compté, repris à la purge suivante,
//!   abandonné au troisième), puis détruit l'ancien secret. Tout échec abandonne la rotation
//!   (`fn::connect_webhook_rotate_abort` : nouveau secret détruit, abonnement neuf supprimé au
//!   mieux) ; le secret en service est inchangé. Le secret tiré par Lyxal d'un point manuel est
//!   rendu **une seule fois**.
//! * **Issue inconnue d'une écriture en place** (crochet GitHub, webhook Brevo) : l'envoi du
//!   nouveau secret est marqué avant d'être fait (`fn::connect_webhook_rotate_remote_mark`) ; sur
//!   une issue inconnue (délai dépassé, échange interrompu, `5xx`), la même écriture idempotente
//!   est réémise une fois ; en échec, l'ancien secret est rendu au fournisseur, et la rotation
//!   n'est abandonnée (nouveau secret détruit) que si ce rendu est confirmé. Sinon la rotation
//!   bascule **à issue inconnue** (`settled: false` : ancien et nouveau secrets acceptés, ancien
//!   jamais détruit), comptée et journalisée (`webhook.rotate_unsettled`) ; la tâche
//!   `connect.webhook_renew` réécrit le nouveau secret ([`Webhooks::settle`]) jusqu'à la
//!   confirmation (`fn::connect_webhook_rotate_settled`). Un nouveau secret envoyé n'est jamais
//!   détruit tant que l'issue chez le fournisseur n'est pas connue (rotation laissée en
//!   attente, basculée à issue inconnue par la purge après 15 minutes).
//! * **Suppression d'une connexion** (décision du CTO, [`Webhooks::teardown_connection`]) : les
//!   abonnements de ses points d'arrivée (et l'ancien abonnement d'une rotation encore gardé)
//!   sont supprimés chez le fournisseur **d'abord**, au mieux, avec le jeton encore en place ;
//!   puis [`crate::Connections`] révoque le jeton et détruit les secrets.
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
use lyxal_surreal::{LyxalCallError, LyxalSurrealError, SurrealValue, ToSql};
use rand_core::{OsRng, RngCore};
use serde_json::Value;

use crate::client::ConnectClient;
use crate::credentials::{copy, SigningRecord};
use crate::error::{
    ConnectError, ConnectResult, DEFINITION_INVALID, SECRET_UNAVAILABLE, URL_UNAVAILABLE,
};
use crate::models::{
    PreviousDueParams, PreviousOutcome, PreviousRemovedParams, RemoteCleanupClaimParams,
    RemoteCleanupDueParams, RemoteCleanupItem, RemoteCleanupRecordParams, RemoteDeleteOutcome,
    RemoteDeleteParams, RenewDueItem, RenewedParams, Subscriber, TeardownListParams,
    WebhookCallPrepared, WebhookCallTarget, WebhookCreateParams, WebhookCreated, WebhookRefParams,
    WebhookRotateAbortParams, WebhookRotateBeginParams, WebhookRotateBegun,
    WebhookRotateCommitParams, WebhookSystemParams, WebhookTeardownParams, WebhookView,
};
use crate::store::ConnectStore;
use crate::subscriptions::{self, Rotated, SubscriptionOutcome, SUBSCRIPTION_FAILED};
use crate::tokens::{datetime_from_unix, now_unix};
use crate::webhook::verify::{encoded_secret_readable, public_key_readable};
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
    /// Jeton de vérification d'une poignée de main `GET` (Meta), tiré par Lyxal.
    pub verify_token: Option<SecretString>,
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
            .field(
                "verify_token",
                &self.verify_token.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

/// Adresse d'un point d'arrivée réaffichée ([`Webhooks::reveal_url`]).
pub struct WebhookUrlRevealed {
    /// Point d'arrivée.
    pub webhook: String,
    /// Adresse publique.
    pub url: SecretString,
    /// Jeton de vérification d'une poignée de main `GET` (Meta), à recopier chez le fournisseur.
    pub verify_token: Option<SecretString>,
    /// Jeton reçu à la poignée de main de Notion, à recopier dans Notion pour finir
    /// l'abonnement.
    pub verification_token: Option<SecretString>,
}

impl fmt::Debug for WebhookUrlRevealed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WebhookUrlRevealed")
            .field("webhook", &self.webhook)
            .field("url", &"[REDACTED]")
            .finish_non_exhaustive()
    }
}

/// Demande de rotation du secret de signature d'un point d'arrivée.
#[derive(Default)]
pub struct WebhookRotateRequest {
    /// Point d'arrivée.
    pub webhook: String,
    /// Chevauchement, en secondes (1 h à 7 jours, 24 h par défaut).
    pub overlap_seconds: Option<i64>,
    /// Nouveau secret saisi (déclencheur `supplied`, ou `provider` sans abonnement).
    pub signing_secret: Option<SecretString>,
    /// Langue des erreurs.
    pub language: Option<String>,
}

impl fmt::Debug for WebhookRotateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WebhookRotateRequest")
            .field("webhook", &self.webhook)
            .field("overlap_seconds", &self.overlap_seconds)
            .field(
                "signing_secret",
                &self.signing_secret.as_ref().map(|_| "[REDACTED]"),
            )
            .finish_non_exhaustive()
    }
}

/// Rotation faite : point d'arrivée après la bascule (`previous_valid_until` : fin du
/// chevauchement) et nouveau secret tiré par Lyxal d'un point manuel, rendu **une seule fois**.
pub struct WebhookRotateOutcome {
    /// Point d'arrivée après la bascule.
    pub webhook: WebhookView,
    /// Nouveau secret tiré par Lyxal, pour un point manuel seulement.
    pub signing_secret: Option<SecretString>,
}

impl fmt::Debug for WebhookRotateOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WebhookRotateOutcome")
            .field("webhook", &self.webhook.id)
            .field(
                "signing_secret",
                &self.signing_secret.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

/// Abonnement chez le fournisseur désigné (identifiant et ressource), pour le supprimer.
#[derive(Debug, Clone)]
struct RemoteRef {
    id: Option<String>,
    resource: Option<String>,
}

/// Reprises des suppressions chez le fournisseur traitées par une passe de la purge
/// ([`Webhooks::retry_remote_cleanups`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CleanupCounts {
    /// Supprimés chez le fournisseur (ou déjà absents) : reprise finie.
    pub removed: u32,
    /// En échec, reprises plus tard (recul exponentiel).
    pub failed: u32,
    /// Abandonnés (échéance de 7 jours) : événement `connect.webhook.remote_cleanup_failed`.
    pub abandoned: u32,
    /// Réservation perdue pendant l'essai : issue laissée au nœud qui la tient.
    pub fenced: u32,
    /// Connexions supprimées au jeton gardé dont les reprises sont finies : à révoquer puis
    /// détruire.
    pub released: Vec<String>,
}

/// Cible d'une reprise, vue comme le point d'arrivée d'un abonnement (données gardées du
/// déclencheur, configuration, identifiant chez le fournisseur).
struct RemoteCleanupTarget;

impl RemoteCleanupTarget {
    fn of(item: &RemoteCleanupItem) -> WebhookCallTarget {
        WebhookCallTarget {
            id: item.webhook.clone(),
            state: crate::models::WebhookState::Deleted,
            trigger: item.trigger.clone(),
            config: item.config.clone(),
            subscription_id: Some(item.subscription_id.clone()),
            subscription_resource: item.subscription_resource.clone(),
            expires_at: None,
            secret_path: String::new(),
        }
    }
}

/// Reprises essayées au plus par passe de la purge, par défaut.
const CLEANUPS_PER_RUN: i64 = 20;

/// Anciens abonnements des rotations traités par une passe de la purge
/// ([`Webhooks::remove_previous_subscriptions`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PreviousCounts {
    /// Supprimés chez le fournisseur (ou déjà absents).
    pub removed: u32,
    /// Échus chez le fournisseur : rien à supprimer.
    pub expired: u32,
    /// En échec, repris à la purge suivante.
    pub failed: u32,
    /// En échec pour la troisième fois : abandonnés, comptés.
    pub abandoned: u32,
    /// En échec sur un point retiré ou expiré : confiés aux reprises de `connect_remote_cleanup`.
    pub deferred: u32,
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

fn invalid_parameters(detail: &str) -> ConnectError {
    ConnectError::refused(INVALID_PARAMETERS, detail.to_string())
}

/// Un secret saisi pour une signature asymétrique doit être une clé publique lisible ; un
/// secret que le déclencheur déclare encodé (`secret_encoding`, Svix) doit se décoder.
fn check_supplied(
    verification: &str,
    encoding: Option<&str>,
    prefix: Option<&str>,
    secret: &SecretString,
) -> ConnectResult<()> {
    if !public_key_readable(verification, secret) {
        return Err(invalid_parameters("clé publique illisible"));
    }
    if !encoded_secret_readable(encoding, prefix, secret) {
        return Err(invalid_parameters("secret de signature mal encodé"));
    }
    Ok(())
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
        // Jeton de vérification d'une poignée de main GET (Meta), tiré par Lyxal, rendu une fois
        let verify_token = match created.handshake.as_deref() {
            Some("meta_hub_challenge") => Some(random_text()?),
            _ => None,
        };
        let (secret, returned) = match (created.secret.as_str(), supplied) {
            ("supplied" | "provider", Some(secret)) => {
                check_supplied(
                    &created.verification,
                    created.secret_encoding.as_deref(),
                    created.secret_prefix.as_deref(),
                    &secret,
                )?;
                (Some(secret), false)
            }
            ("supplied", None) => {
                return Err(invalid_parameters(
                    "secret de signature exigé par le déclencheur",
                ))
            }
            ("provider", None) => (None, false),
            ("handshake", None) => {
                // Secret envoyé par le fournisseur à sa poignée de main : fiche rangée sans lui
                self.store_record(
                    created,
                    &created.secret_path,
                    &SigningRecord {
                        secret: None,
                        key: copy(key)?,
                        verify_token: None,
                    },
                )
                .await?;
                let webhook = self
                    .system
                    .webhook_get(WebhookRefParams {
                        webhook: id,
                        language: None,
                    })
                    .await?;
                return Ok(WebhookCreatedOutcome {
                    webhook,
                    url: self.address(key)?,
                    signing_secret: None,
                    verify_token: None,
                });
            }
            (_, Some(_)) => {
                return Err(invalid_parameters(
                    "le secret de ce déclencheur est tiré par Lyxal ou le fournisseur",
                ))
            }
            (_, None) => (Some(random_text()?), !subscription),
        };
        let address = self.address(key)?;
        let now = now_unix();
        let record = |secret: &SecretString| -> ConnectResult<SigningRecord> {
            Ok(SigningRecord {
                secret: Some(copy(secret)?),
                key: copy(key)?,
                verify_token: verify_token.as_ref().map(copy).transpose()?,
            })
        };
        let (secret, outcome) = match secret {
            Some(secret) => {
                self.store_record(created, &created.secret_path, &record(&secret)?)
                    .await?;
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
                if let Err(error) = self
                    .store_record(created, &created.secret_path, &record(&secret)?)
                    .await
                {
                    self.remove_remote(&id, Some(RemoteRef::of(&outcome))).await;
                    return Err(error);
                }
                (secret, Some(outcome))
            }
        };
        let webhook = match outcome {
            Some(outcome) => {
                let recorded = self.record(&id, &outcome).await;
                if recorded.is_err() {
                    self.remove_remote(&id, Some(RemoteRef::of(&outcome))).await;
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
            verify_token,
        })
    }

    /// Fiche `signing_key` (`lyxal_connect` seul consommateur, `restricted`) au chemin `path`
    /// et sa valeur (secret de signature, clé de l'adresse, jeton de vérification).
    async fn store_record(
        &self,
        owner: &impl FicheOwner,
        path: &str,
        record: &SigningRecord,
    ) -> ConnectResult<()> {
        let tenant = owner.tenant_text();
        let mut fiche = SecretCreateParams::new(tenant.clone(), path.to_string(), "signing_key");
        fiche.consumers = vec![MODULE_ID.to_string()];
        fiche.visibility = Some("restricted".to_string());
        fiche.description = Some(format!(
            "Secret de signature d'un webhook {} ({})",
            owner.connector(),
            owner.trigger()
        ));
        self.vault
            .secret_create(fiche)
            .await
            .map_err(|error| secret_error(&lyxal_secrets::SecretsError::from(error)))?;
        self.secrets
            .write(ClientWrite {
                tenant,
                path: path.to_string(),
                value: record.value()?,
                stage: Stage::Current,
            })
            .await
            .map_err(|error| secret_error(&error))?;
        Ok(())
    }

    /// Fiche du secret en service d'un point d'arrivée.
    async fn read_record(
        &self,
        tenant: Option<String>,
        path: &str,
    ) -> ConnectResult<SigningRecord> {
        let read = self
            .secrets
            .read(ClientRead {
                tenant,
                path: path.to_string(),
                label: None,
            })
            .await
            .map_err(|error| secret_error(&error))?;
        SigningRecord::read(&read.value)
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

    /// Abonnement d'un point d'arrivée supprimé au mieux chez le fournisseur (`target` : un autre
    /// abonnement que celui noté sur le point, recréé ou remplacé), sans reprise.
    async fn remove_remote(&self, webhook: &str, target: Option<RemoteRef>) -> bool {
        self.remove_remote_with(webhook, target, false, false).await
    }

    /// Abonnement supprimé au mieux chez le fournisseur, avec le contexte de l'auteur (point
    /// d'arrivée retiré, connexion active) ou celui de la suppression d'une connexion
    /// (`teardown`) ; issue notée au journal et comptée, jamais rendue en erreur. `retry` (retrait
    /// d'un point, suppression d'une connexion) : un échec ouvre une reprise par la tâche
    /// `connect.purge` (plan §5.5), notée avant la destruction des secrets. Vrai si l'abonnement
    /// est supprimé (ou déjà absent chez le fournisseur).
    async fn remove_remote_with(
        &self,
        webhook: &str,
        other: Option<RemoteRef>,
        teardown: bool,
        retry: bool,
    ) -> bool {
        let designated = other.clone();
        let result = self.remote_delete(webhook, other, teardown).await;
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
                retry,
                subscription_id: designated.as_ref().and_then(|remote| remote.id.clone()),
                subscription_resource: designated.and_then(|remote| remote.resource),
            })
            .await
        {
            tracing::warn!(code = %ConnectError::from(error).code(), "issue de la suppression d'un abonnement non journalisée");
        }
        result.is_ok()
    }

    /// Ancien abonnement recréé par une rotation supprimé au mieux chez le fournisseur (fin du
    /// chevauchement, retrait du point, suppression de la connexion : `teardown`), sauf s'il est
    /// déjà échu (`expired`) ; issue notée par `fn::connect_webhook_previous_removed` (oublié ;
    /// en échec sur un point actif, essai compté, abandon au troisième ; sur un point retiré,
    /// confié aux reprises de `connect_remote_cleanup`) et comptée, jamais rendue en erreur. Rend
    /// l'issue notée (`None` : non notée).
    async fn remove_previous(
        &self,
        webhook: &str,
        previous: RemoteRef,
        expired: bool,
        teardown: bool,
    ) -> Option<String> {
        let (outcome, code) = if expired {
            (PreviousOutcome::Expired, None)
        } else {
            let result = self.remote_delete(webhook, Some(previous), teardown).await;
            if let Some(receiver) = &self.receiver {
                receiver.stats().record_remote_delete(result.is_ok());
            }
            match result {
                Ok(()) => (PreviousOutcome::Removed, None),
                Err(error) => {
                    tracing::warn!(code = %error.code(), "ancien abonnement d'une rotation non supprimé chez le fournisseur");
                    (PreviousOutcome::Failed, Some(error.code()))
                }
            }
        };
        match self
            .system
            .webhook_previous_removed(PreviousRemovedParams {
                webhook: webhook.to_string(),
                outcome,
                code,
            })
            .await
        {
            Ok(noted) => noted.outcome,
            Err(error) => {
                tracing::warn!(code = %ConnectError::from(error).code(), "issue de la suppression d'un ancien abonnement non notée");
                None
            }
        }
    }

    /// Fin du chevauchement des rotations (tâche `connect.purge`, décision du CTO du
    /// 2026-12-02) : anciens abonnements recréés dus (`fn::connect_webhook_previous_due` :
    /// chevauchement passé hors bascule à issue inconnue, ou point retiré dont la suppression a
    /// échoué) supprimés un à un au mieux chez le fournisseur, avant que `fn::connect_purge_due`
    /// détruise l'ancien secret. Un échec est journalisé et compté, repris à la purge suivante,
    /// abandonné au troisième ; jamais bloquant.
    pub async fn remove_previous_subscriptions(
        &self,
        limit: Option<i64>,
    ) -> ConnectResult<PreviousCounts> {
        let due = self
            .system
            .webhook_previous_due(PreviousDueParams {
                limit,
                language: None,
            })
            .await?;
        let mut counts = PreviousCounts::default();
        for item in &due.items {
            let noted = self
                .remove_previous(
                    &item.webhook.to_sql(),
                    RemoteRef {
                        id: Some(item.subscription_id.clone()),
                        resource: item.subscription_resource.clone(),
                    },
                    item.expired,
                    false,
                )
                .await;
            match noted.as_deref() {
                Some("removed") => counts.removed += 1,
                Some("expired") => counts.expired += 1,
                Some("abandoned") => counts.abandoned += 1,
                Some("deferred") => counts.deferred += 1,
                _ => counts.failed += 1,
            }
        }
        Ok(counts)
    }

    /// Abonnement d'un point d'arrivée (`other` : un autre que celui noté sur le point) supprimé
    /// chez le fournisseur, avec le contexte de l'auteur ou celui de la suppression d'une
    /// connexion (`teardown`).
    async fn remote_delete(
        &self,
        webhook: &str,
        other: Option<RemoteRef>,
        teardown: bool,
    ) -> ConnectResult<()> {
        {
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
            if let Some(other) = other {
                target.subscription_id = other.id;
                target.subscription_resource = other.resource;
            }
            subscriptions::delete(client, &prepared.call, &target).await
        }
    }

    /// Suppression d'une connexion (décision du CTO) : abonnements de ses points d'arrivée
    /// supprimés chez le fournisseur, au mieux, **avant** la révocation du jeton et la
    /// destruction des secrets (connexion déjà supprimée en base, secrets encore en place).
    /// L'ancien abonnement d'une rotation encore gardé (chevauchement) est supprimé aussi. Un
    /// échec est journalisé, compté et confié aux reprises de `connect_remote_cleanup` (plan
    /// §5.5) : le jeton est alors gardé ([`crate::Connections`]). Rend le nombre d'abonnements
    /// supprimés et en échec ; jamais bloquant.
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
            let webhook = item.webhook.to_sql();
            if self.remove_remote_with(&webhook, None, true, true).await {
                removed += 1;
            } else {
                failed += 1;
            }
            if let Some(id) = &item.previous_subscription_id {
                let previous = RemoteRef {
                    id: Some(id.clone()),
                    resource: item.previous_subscription_resource.clone(),
                };
                match self
                    .remove_previous(&webhook, previous, false, true)
                    .await
                    .as_deref()
                {
                    Some("removed") => removed += 1,
                    _ => failed += 1,
                }
            }
        }
        (removed, failed)
    }

    /// Reprise des suppressions chez le fournisseur restées en échec (tâche `connect.purge`, plan
    /// §5.5) : reprises échues abandonnées (`fn::connect_remote_cleanup_due`), puis reprises dues
    /// (`limit` au plus, 20 par défaut, 100 au plus) réservées sous bail à génération une à la
    /// fois, juste avant leur appel (`fn::connect_remote_cleanup_claim` : aucune réservation
    /// n'échoit en attendant son tour), supprimées chez le fournisseur avec le jeton de leur connexion
    /// ([`subscriptions::delete`] ; déjà absent : réussi), issue notée par
    /// `fn::connect_remote_cleanup_record` (recul exponentiel, abandon à l'échéance de 7 jours) et
    /// comptée. Rend les compteurs et les connexions supprimées au jeton gardé dont les reprises
    /// sont finies (à révoquer puis détruire par [`crate::Connections::finish_held`]).
    pub async fn retry_remote_cleanups(
        &self,
        node: &str,
        limit: Option<i64>,
    ) -> ConnectResult<CleanupCounts> {
        let due = self
            .system
            .remote_cleanup_due(RemoteCleanupDueParams {
                limit,
                language: None,
            })
            .await?;
        let mut counts = CleanupCounts {
            abandoned: u32::try_from(due.abandoned.max(0)).unwrap_or(u32::MAX),
            released: due.released.iter().map(ToSql::to_sql).collect(),
            ..CleanupCounts::default()
        };
        for _ in 0..limit.unwrap_or(CLEANUPS_PER_RUN).clamp(1, 100) {
            let claimed = self
                .system
                .remote_cleanup_claim(RemoteCleanupClaimParams {
                    node: node.to_string(),
                    lease: None,
                    language: None,
                })
                .await?;
            let Some(item) = claimed.item else { break };
            let item = &item;
            // Connexion ou version introuvable, destination refusée : essai compté sans appel
            let result = match (&item.call, &item.code) {
                (Some(call), None) => match self.client() {
                    Ok(client) => {
                        subscriptions::delete(client, call, &RemoteCleanupTarget::of(item))
                            .await
                            .map_err(|error| error.code())
                    }
                    Err(error) => Err(error.code()),
                },
                (_, code) => Err(code
                    .clone()
                    .unwrap_or_else(|| DEFINITION_INVALID.to_string())),
            };
            if let Some(receiver) = &self.receiver {
                receiver.stats().record_remote_delete(result.is_ok());
            }
            let (outcome, code) = match result {
                Ok(()) => (RemoteDeleteOutcome::Removed, None),
                Err(code) => {
                    tracing::warn!(code = %code, connector = %item.connector, "reprise d'une suppression chez le fournisseur en échec");
                    (RemoteDeleteOutcome::Failed, Some(code))
                }
            };
            match self
                .system
                .remote_cleanup_record(RemoteCleanupRecordParams {
                    cleanup: item.cleanup.to_sql(),
                    generation: item.generation,
                    outcome,
                    code,
                    language: None,
                })
                .await
            {
                Ok(recorded) => {
                    match recorded.outcome.as_str() {
                        "removed" => counts.removed += 1,
                        "abandoned" => counts.abandoned += 1,
                        _ => counts.failed += 1,
                    }
                    if recorded.released {
                        counts.released.push(recorded.connection.to_sql());
                    }
                }
                // Réservation perdue (échue ou reprise) : l'issue appartient à l'autre nœud
                Err(error) => {
                    let error = ConnectError::from(error);
                    tracing::warn!(code = %error.code(), "issue d'une reprise de suppression non notée");
                    counts.fenced += 1;
                }
            }
        }
        counts.released.sort();
        counts.released.dedup();
        Ok(counts)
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
    /// fournisseur (et l'ancien abonnement d'une rotation encore gardé pendant le chevauchement ;
    /// en échec, reprise ouverte et reprise par `connect.purge`, plan §5.5), secret de signature
    /// détruit aussitôt. Un refus du coffre-fort est rendu (le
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
            // En échec : reprise par la tâche connect.purge, ouverte avant la destruction du secret
            self.remove_remote_with(&id, None, false, true).await;
        }
        if let Some(previous) = &deleted.previous_subscription_id {
            let previous = RemoteRef {
                id: Some(previous.clone()),
                resource: deleted.previous_subscription_resource.clone(),
            };
            self.remove_previous(&id, previous, false, false).await;
        }
        self.destroy_secret(&id).await
    }

    /// Réaffiche l'adresse d'un point d'arrivée au nom de l'appelant (`caller`) : droit,
    /// point actif, réaffichage compté et journalisé par `fn::connect_webhook_url_reveal` ; clé
    /// lue dans la fiche du secret en service (illisible : `CONNECT_WEBHOOK_URL_UNAVAILABLE`).
    pub async fn reveal_url(
        &self,
        caller: &ConnectStore,
        webhook: &str,
    ) -> ConnectResult<WebhookUrlRevealed> {
        let revealed = caller
            .webhook_url_reveal(WebhookRefParams {
                webhook: webhook.to_string(),
                language: None,
            })
            .await?;
        let record = self
            .read_record(
                revealed.tenant.as_ref().map(ToSql::to_sql),
                &revealed.secret_path,
            )
            .await
            .map_err(|error| ConnectError::refused(URL_UNAVAILABLE, error.code()))?;
        let verification_token = match revealed.handshake.as_deref() {
            Some("notion_verification_token") => record.secret.as_ref().map(copy).transpose()?,
            _ => None,
        };
        Ok(WebhookUrlRevealed {
            webhook: revealed.id.to_sql(),
            url: self.address(&record.key)?,
            verify_token: record.verify_token.as_ref().map(copy).transpose()?,
            verification_token,
        })
    }

    /// Fait tourner sans coupure le secret de signature d'un point d'arrivée au nom de
    /// l'appelant (`caller`). Tout échec après la demande abandonne la rotation.
    pub async fn rotate(
        &self,
        caller: &ConnectStore,
        request: WebhookRotateRequest,
    ) -> ConnectResult<WebhookRotateOutcome> {
        let begun = caller
            .webhook_rotate_begin(WebhookRotateBeginParams {
                webhook: request.webhook.clone(),
                overlap_seconds: request.overlap_seconds,
                language: request.language.clone(),
            })
            .await?;
        let mut created_remote = None;
        let mut sent_in_place = false;
        match self
            .rotate_steps(
                &begun,
                request.signing_secret,
                &mut created_remote,
                &mut sent_in_place,
            )
            .await
        {
            Ok(outcome) => Ok(outcome),
            Err(error) => {
                let id = begun.id.to_sql();
                if let Some(remote) = created_remote {
                    self.remove_remote(&id, Some(remote)).await;
                }
                if sent_in_place {
                    // Nouveau secret peut-être appliqué chez le fournisseur : jamais détruit ;
                    // la purge bascule la rotation à issue inconnue après 15 minutes
                    tracing::warn!(code = %error.code(), connector = %begun.connector, "rotation laissée en attente : issue inconnue chez le fournisseur");
                } else if let Err(abort) = self
                    .system
                    .webhook_rotate_abort(WebhookRotateAbortParams {
                        webhook: id.clone(),
                        provider_unchanged: true,
                        language: None,
                    })
                    .await
                {
                    // La purge abandonne la rotation restée en attente après 15 minutes
                    tracing::warn!(code = %ConnectError::from(abort).code(), "rotation en échec non abandonnée");
                }
                if let Some(receiver) = &self.receiver {
                    receiver.forget(&id);
                }
                Err(error)
            }
        }
    }

    /// Étapes d'une rotation commencée : nouveau secret, abonnement chez le fournisseur,
    /// bascule. `created_remote` : abonnement neuf créé chez le fournisseur, à supprimer si la
    /// rotation échoue ensuite. `sent_in_place` : nouveau secret envoyé à un abonnement modifié
    /// en place sans confirmation que le fournisseur garde l'ancien (la rotation n'est alors
    /// jamais abandonnée).
    async fn rotate_steps(
        &self,
        begun: &WebhookRotateBegun,
        supplied: Option<SecretString>,
        created_remote: &mut Option<RemoteRef>,
        sent_in_place: &mut bool,
    ) -> ConnectResult<WebhookRotateOutcome> {
        let id = begun.id.to_sql();
        let tenant = begun.tenant.as_ref().map(ToSql::to_sql);
        let current = self.read_record(tenant, &begun.secret_path).await?;
        let subscription = begun.subscription.as_deref();
        let carried = subscription.is_some_and(subscriptions::carries_secret);
        let in_place = subscription.is_some_and(subscriptions::rewrites_in_place);
        let mut settled = true;
        let (secret, returned) = match (begun.secret.as_str(), supplied) {
            ("supplied", Some(secret)) => {
                check_supplied(
                    &begun.verification,
                    begun.secret_encoding.as_deref(),
                    begun.secret_prefix.as_deref(),
                    &secret,
                )?;
                (Some(secret), false)
            }
            ("provider", Some(secret)) if subscription.is_none() => (Some(secret), false),
            ("provider", None) if subscription.is_some() => (None, false),
            ("supplied" | "provider", None) => {
                return Err(invalid_parameters(
                    "nouveau secret de signature exigé par le déclencheur",
                ))
            }
            (_, Some(_)) => {
                return Err(invalid_parameters(
                    "le secret de ce déclencheur est tiré par Lyxal ou le fournisseur",
                ))
            }
            (_, None) => (Some(random_text()?), subscription.is_none()),
        };
        let record = |secret: &SecretString| -> ConnectResult<SigningRecord> {
            Ok(SigningRecord {
                secret: Some(copy(secret)?),
                key: copy(&current.key)?,
                verify_token: current.verify_token.as_ref().map(copy).transpose()?,
            })
        };
        let (secret, rotated) = match secret {
            Some(secret) => {
                // Rangé d'abord : la réception l'accepte dès maintenant (nouvel abonnement)
                self.store_record(begun, &begun.pending_secret_path, &record(&secret)?)
                    .await?;
                let rotated = if in_place {
                    let rotated = self
                        .rotate_in_place(&id, &current, &secret, sent_in_place)
                        .await?;
                    settled = rotated.is_some();
                    rotated
                } else if carried {
                    Some(self.rotate_remote(&id, &current.key, Some(&secret)).await?)
                } else {
                    None
                };
                (secret, rotated)
            }
            None => {
                // Secret rendu par le fournisseur : nouvel abonnement d'abord
                let rotated = self.rotate_remote(&id, &current.key, None).await?;
                *created_remote = Some(RemoteRef::of(&rotated.outcome));
                let secret = rotated
                    .outcome
                    .provider_secret
                    .as_ref()
                    .map(copy)
                    .transpose()?
                    .ok_or_else(|| {
                        ConnectError::refused(
                            SUBSCRIPTION_FAILED,
                            "secret du point d'arrivée absent",
                        )
                    })?;
                self.store_record(begun, &begun.pending_secret_path, &record(&secret)?)
                    .await?;
                (secret, Some(rotated))
            }
        };
        if let Some(rotated) = &rotated {
            if rotated.replaced {
                *created_remote = Some(RemoteRef::of(&rotated.outcome));
            }
        }
        let replaced = rotated.as_ref().is_some_and(|rotated| rotated.replaced);
        let commit = WebhookRotateCommitParams {
            webhook: id.clone(),
            expires_at: rotated
                .as_ref()
                .filter(|_| replaced)
                .and_then(|rotated| rotated.outcome.expires_at)
                .and_then(datetime_from_unix),
            subscription_id: rotated
                .as_ref()
                .filter(|_| replaced)
                .and_then(|rotated| rotated.outcome.subscription_id.clone()),
            subscription_resource: rotated
                .as_ref()
                .filter(|_| replaced)
                .and_then(|rotated| rotated.outcome.resource.clone()),
            settled: Some(settled),
            language: None,
        };
        let committed = match self.system.webhook_rotate_commit(commit).await {
            Ok(committed) => committed,
            Err(error) => {
                // Secret changé en place chez le fournisseur et bascule refusée par la fonction
                // (rien d'écrit) : l'ancien lui est rendu, la rotation n'est abandonnée que si ce
                // rendu est confirmé. Base injoignable (bascule peut-être écrite) : rien n'est
                // rendu, la rotation reste en attente et la purge la bascule à issue inconnue
                let refused = matches!(error, LyxalSurrealError::Call(LyxalCallError::Business(_)));
                if *sent_in_place && refused && self.restore_in_place(&id, &current).await {
                    *sent_in_place = false;
                }
                return Err(error.into());
            }
        };
        if !settled {
            tracing::warn!(connector = %begun.connector, "rotation basculée à issue inconnue chez le fournisseur : ancien et nouveau secrets acceptés");
        }
        *created_remote = None;
        if let Some(receiver) = &self.receiver {
            receiver.forget(&id);
        }
        // Ancien abonnement remplacé : gardé par la bascule (previous_subscription) jusqu'à la fin
        // du chevauchement, où connect.purge le supprime (décision du CTO du 2026-12-02)
        Ok(WebhookRotateOutcome {
            webhook: committed,
            signing_secret: returned.then_some(secret),
        })
    }

    /// Nouveau secret écrit en place chez le fournisseur (crochet GitHub, webhook Brevo), envoi
    /// marqué d'abord (`fn::connect_webhook_rotate_remote_mark`). `Some` : écriture confirmée ;
    /// `None` : issue inconnue (écriture réémise une fois sans confirmation, ancien secret non
    /// rendu à coup sûr), la rotation bascule avec les deux secrets acceptés ; erreur : le
    /// fournisseur garde à coup sûr l'ancien secret (`sent` remis à faux), ou l'envoi n'a pas eu
    /// lieu.
    async fn rotate_in_place(
        &self,
        webhook: &str,
        current: &SigningRecord,
        secret: &SecretString,
        sent: &mut bool,
    ) -> ConnectResult<Option<Rotated>> {
        self.system
            .webhook_rotate_remote_mark(WebhookSystemParams {
                webhook: webhook.to_string(),
                language: None,
            })
            .await?;
        *sent = true;
        let first = match self
            .rotate_remote(webhook, &current.key, Some(secret))
            .await
        {
            Ok(rotated) => return Ok(Some(rotated)),
            Err(error) if !subscriptions::outcome_unknown(&error) => {
                // Refus du fournisseur ou envoi impossible : rien d'appliqué
                *sent = false;
                return Err(error);
            }
            Err(error) => error,
        };
        // Écriture idempotente (même secret, même abonnement) : réémise une fois
        tracing::warn!(code = %first.code(), "nouveau secret envoyé au fournisseur, issue inconnue : écriture réémise");
        match self
            .rotate_remote(webhook, &current.key, Some(secret))
            .await
        {
            Ok(rotated) => return Ok(Some(rotated)),
            Err(again) => {
                tracing::warn!(code = %again.code(), "nouveau secret non confirmé par le fournisseur");
            }
        }
        if self.restore_in_place(webhook, current).await {
            *sent = false;
            return Err(ConnectError::refused(
                SUBSCRIPTION_FAILED,
                "nouveau secret non confirmé par le fournisseur, ancien secret rendu",
            ));
        }
        Ok(None)
    }

    /// Ancien secret rendu au fournisseur d'un abonnement modifié en place ; vrai si le
    /// fournisseur l'a confirmé.
    async fn restore_in_place(&self, webhook: &str, current: &SigningRecord) -> bool {
        let Some(old) = &current.secret else {
            return false;
        };
        match self.rotate_remote(webhook, &current.key, Some(old)).await {
            Ok(_) => true,
            Err(error) => {
                tracing::warn!(code = %error.code(), "ancien secret non rendu au fournisseur");
                false
            }
        }
    }

    /// Bascule à issue inconnue (tâche `connect.webhook_renew`) : le secret en service (nouveau
    /// secret de la rotation) est réécrit en place chez le fournisseur ; confirmé, l'issue est
    /// levée (`fn::connect_webhook_rotate_settled`) et l'ancien secret retrouve une fin de
    /// chevauchement ordinaire (une heure au moins). En échec, rien ne change : les deux secrets
    /// restent acceptés, la passe suivante recommence.
    pub async fn settle(&self, item: &RenewDueItem) -> ConnectResult<WebhookView> {
        let client = self.client()?;
        let webhook = item.webhook.to_sql();
        let prepared = self
            .system
            .webhook_call_prepare(WebhookSystemParams {
                webhook: webhook.clone(),
                language: None,
            })
            .await?;
        let trigger = prepared.webhook.trigger.clone().into_json_value();
        let in_place = trigger
            .get("subscription")
            .and_then(Value::as_str)
            .is_some_and(subscriptions::rewrites_in_place);
        if !in_place {
            return Err(ConnectError::refused(
                DEFINITION_INVALID,
                "abonnement non modifiable en place",
            ));
        }
        let record = self
            .read_record(
                item.tenant.as_ref().map(ToSql::to_sql),
                &prepared.webhook.secret_path,
            )
            .await?;
        let secret = record.signing_secret()?;
        let address = self.address(&record.key)?;
        subscriptions::rotate(
            client,
            &prepared.call,
            &prepared.webhook,
            address.expose_secret(),
            Some(&secret),
            now_unix(),
        )
        .await?;
        let settled = self
            .system
            .webhook_rotate_settled(WebhookSystemParams {
                webhook: webhook.clone(),
                language: None,
            })
            .await?;
        if let Some(receiver) = &self.receiver {
            receiver.forget(&webhook);
        }
        Ok(settled)
    }

    /// Abonnement chez le fournisseur recréé ou modifié avec le nouveau secret.
    async fn rotate_remote(
        &self,
        webhook: &str,
        key: &SecretString,
        secret: Option<&SecretString>,
    ) -> ConnectResult<Rotated> {
        let client = self.client()?;
        let address = self.address(key)?;
        let prepared = self
            .system
            .webhook_call_prepare(WebhookSystemParams {
                webhook: webhook.to_string(),
                language: None,
            })
            .await?;
        subscriptions::rotate(
            client,
            &prepared.call,
            &prepared.webhook,
            address.expose_secret(),
            secret,
            now_unix(),
        )
        .await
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
        let record = self
            .read_record(
                item.tenant.as_ref().map(ToSql::to_sql),
                &prepared.webhook.secret_path,
            )
            .await?;
        let secret = record.signing_secret()?;
        let address = self.address(&record.key)?;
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

impl RemoteRef {
    fn of(outcome: &SubscriptionOutcome) -> Self {
        Self {
            id: outcome.subscription_id.clone(),
            resource: outcome.resource.clone(),
        }
    }
}

/// Point d'arrivée propriétaire d'une fiche de secret (création, rotation).
trait FicheOwner {
    fn tenant_text(&self) -> Option<String>;
    fn connector(&self) -> &str;
    fn trigger(&self) -> &str;
}

impl FicheOwner for WebhookCreated {
    fn tenant_text(&self) -> Option<String> {
        self.tenant.as_ref().map(ToSql::to_sql)
    }
    fn connector(&self) -> &str {
        &self.connector
    }
    fn trigger(&self) -> &str {
        &self.trigger
    }
}

impl FicheOwner for WebhookRotateBegun {
    fn tenant_text(&self) -> Option<String> {
        self.tenant.as_ref().map(ToSql::to_sql)
    }
    fn connector(&self) -> &str {
        &self.connector
    }
    fn trigger(&self) -> &str {
        &self.trigger
    }
}
