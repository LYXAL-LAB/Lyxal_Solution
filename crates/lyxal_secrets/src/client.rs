//! Interface des autres modules de l'hôte : un module lit et écrit les valeurs de ses secrets
//! par la session système, en s'annonçant comme consommateur (la fiche peut restreindre ses
//! consommateurs). Chaque lecture passe par un ticket tracé au journal, sauf celle d'un
//! `managed_token` par son consommateur (comptée sur la fiche, résumé journalier au journal).

use lyxal_crypto::SecretBytes;
use lyxal_surreal::ToSql;
use std::fmt;

use crate::error::SecretsResult;
use crate::keys::MasterKeys;
use crate::models::{
    ManagedTokenDeleteParams, SealedVersion, SecretCreateParams, SecretGetParams, SecretPurged,
    SecretRecord, Stage, VersionAdded,
};
use crate::service::{PutValue, RevealRequest, RevealedValue, SecretsService};
use crate::store::SecretsStore;

/// Lecture d'une valeur par un module.
#[derive(Debug, Clone)]
pub struct ClientRead {
    /// Organisation (`auth_organization:<clé>`), absente pour l'installation.
    pub tenant: Option<String>,
    /// Chemin du secret.
    pub path: String,
    /// Étiquette de version (`current` par défaut).
    pub label: Option<String>,
}

/// Écriture d'une valeur par un module.
#[derive(Debug)]
pub struct ClientWrite {
    /// Organisation (`auth_organization:<clé>`), absente pour l'installation.
    pub tenant: Option<String>,
    /// Chemin du secret (la fiche doit exister).
    pub path: String,
    /// Valeur (effacée de la mémoire à la libération).
    pub value: SecretBytes,
    /// Étiquette posée sur la nouvelle version.
    pub stage: Stage,
}

/// Client du coffre-fort pour un module de l'hôte (session système).
#[derive(Clone)]
pub struct SecretsClient {
    service: SecretsService,
    consumer: String,
}

impl SecretsClient {
    /// Client du module `consumer` (son identifiant, ex. `lyxal_notification`), sur la session
    /// système de l'hôte.
    pub fn new(
        system: SecretsStore,
        master: Option<MasterKeys>,
        consumer: impl Into<String>,
    ) -> Self {
        Self {
            service: SecretsService::new(system.clone(), system, master),
            consumer: consumer.into(),
        }
    }

    /// Module annoncé comme consommateur.
    pub fn consumer(&self) -> &str {
        &self.consumer
    }

    /// Valeur d'un secret, par organisation et chemin.
    pub async fn read(&self, request: ClientRead) -> SecretsResult<RevealedValue> {
        let secret = self
            .service
            .store()
            .secret_get(SecretGetParams::by_path(request.tenant, request.path))
            .await?;
        self.service
            .reveal_as(
                RevealRequest {
                    secret: secret.id.to_sql(),
                    label: request.label,
                    number: None,
                },
                Some(self.consumer.clone()),
            )
            .await
    }

    /// Crée la fiche d'un `managed_token` (jeton écrit et renouvelé par ce module) : ce module
    /// pour seul consommateur, visibilité `restricted`, sans période de rotation. La valeur
    /// s'écrit ensuite par [`SecretsClient::write_managed_token`].
    pub async fn create_managed_token(
        &self,
        tenant: Option<String>,
        path: impl Into<String>,
        description: Option<String>,
    ) -> SecretsResult<SecretRecord> {
        let mut params = SecretCreateParams::new(tenant, path, "managed_token");
        params.consumers = vec![self.consumer.clone()];
        params.visibility = Some("restricted".to_string());
        params.description = description;
        Ok(self.service.store().secret_create(params).await?)
    }

    /// Nouvelle version d'un `managed_token` (renouvellement) : 2 versions gardées ; après la
    /// première, ni entrée de journal ni événement, l'écriture est comptée sur la fiche.
    pub async fn write_managed_token(
        &self,
        tenant: Option<String>,
        path: impl Into<String>,
        value: SecretBytes,
    ) -> SecretsResult<VersionAdded> {
        self.write(ClientWrite {
            tenant,
            path: path.into(),
            value,
            stage: Stage::Current,
        })
        .await
    }

    /// Prochaine version d'un `managed_token` scellée mais pas écrite : le module l'écrit par le
    /// contrat public `fn::secrets_version_add` dans sa propre transaction, sous sa propre garde
    /// (ex. réservation du renouvellement), pour qu'un écrivain en retard ne remplace jamais une
    /// valeur plus récente. `SECRETS_VERSION_CONFLICT` : une autre version a été écrite entre-temps
    /// (ne pas resceller sur le numéro suivant) ; `SECRETS_TENANT_KEY_CONFLICT` : resceller.
    pub async fn seal_managed_token(
        &self,
        tenant: Option<String>,
        path: impl Into<String>,
        value: &SecretBytes,
    ) -> SecretsResult<SealedVersion> {
        self.service.seal_managed(tenant, path.into(), value).await
    }

    /// Valeur en service d'un `managed_token`, sans ticket ni entrée de journal par lecture
    /// (lecture comptée sur la fiche au plus une fois par minute) ; un refus est journalisé.
    pub async fn read_managed_token(
        &self,
        tenant: Option<String>,
        path: impl Into<String>,
    ) -> SecretsResult<RevealedValue> {
        self.service
            .read_managed(tenant, path.into(), self.consumer.clone())
            .await
    }

    /// Supprime un `managed_token` après sa révocation chez le fournisseur : fiche et versions
    /// purgées aussitôt, sans protection contre la purge (point 5 du sous-plan §8.8 du plan des
    /// connecteurs) ; suppression et purge journalisées.
    pub async fn delete_managed_token(
        &self,
        tenant: Option<String>,
        path: impl Into<String>,
    ) -> SecretsResult<SecretPurged> {
        Ok(self
            .service
            .store()
            .managed_token_delete(ManagedTokenDeleteParams {
                secret: None,
                tenant,
                path: Some(path.into()),
                consumer: self.consumer.clone(),
            })
            .await?)
    }

    /// Nouvelle version d'un secret existant, par organisation et chemin.
    pub async fn write(&self, request: ClientWrite) -> SecretsResult<VersionAdded> {
        let secret = self
            .service
            .store()
            .secret_get(SecretGetParams::by_path(request.tenant, request.path))
            .await?;
        self.service
            .put(PutValue {
                secret: secret.id.to_sql(),
                value: request.value,
                expected_version: None,
                stage: request.stage,
            })
            .await
    }
}

impl fmt::Debug for SecretsClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SecretsClient")
            .field("consumer", &self.consumer)
            .finish()
    }
}
