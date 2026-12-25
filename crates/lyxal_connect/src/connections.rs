//! Connexions côté hôte (décision L24) : [`Connections`].
//!
//! * **Compte de service** (`oauth2_jwt_bearer`, plan §5.3) : [`Connections::create_service_account`]
//!   lit la clé JSON en Rust, remet l'adresse du compte et l'identifiant de la clé à
//!   `fn::connect_connection_create` et range la clé dans `lyxal_secrets` (sorte `private_key`) ; le
//!   jeton d'accès est demandé par [`crate::ConnectClient`] (assertion RS256) et gardé en mémoire.
//! * **Application GitHub** (`github_app_installation`, PR A7) :
//!   [`Connections::create_app_installation`] importe la clé privée de l'application par
//!   `lyxal_crypto` (PKCS#8 ou PKCS#1, gardée en PKCS#8 ; illisible : `CONNECT_APP_KEY_INVALID`), remet l'identifiant de l'application à
//!   `fn::connect_connection_create` (vérifié par le Core, gardé en clair ; l'installation est une
//!   étiquette d'adresse `config`) et range `{ app_id, private_key }` dans `lyxal_secrets` (sorte
//!   `private_key`) ; le jeton d'installation est demandé par [`crate::ConnectClient`].
//! * **Clé composée et AWS SigV4** (PR A7) : comme une clé (ci-dessous), parties ou clé d'accès
//!   rangées ensemble (sorte `api_key`) ; les noms des parties d'une clé composée sont comparés
//!   aux parties déclarées par `fn::connect_connection_create`, jamais leurs valeurs.
//! * **Création par clé, Basic ou Bearer** : `fn::connect_connection_create` au nom de l'appelant
//!   (droits, connecteur, moyen) crée la connexion `pending` et rend le chemin de son secret ; la
//!   valeur saisie est écrite dans `lyxal_secrets` par la session système (sorte ordinaire
//!   `api_key`, `password` ou `token`, journal complet, `lyxal_connect` seul consommateur). Une
//!   écriture du secret en échec retire la connexion. L'opération d'essai qui l'active arrive
//!   avec l'exécution des opérations (PR 3).
//! * **Application propre à une connexion** (connecteur HTTP générique, plan §5.2) :
//!   [`Connections::create_dedicated_app`] crée l'application au nom de l'appelant
//!   (`fn::connect_app_create` : droit `connect.app.manage`, adresses saisies vérifiées par le
//!   Core et les hôtes permis) et range son secret client (sorte `oauth_client`, `lyxal_connect`
//!   seul consommateur) ; la connexion est créée ensuite avec elle (`client_credentials`) ou au
//!   retour du parcours d'autorisation (`oauth2_code`). Elle est supprimée avec la connexion
//!   (`fn::connect_connection_secret_destroy`), et retirée si la connexion n'a pas pu être créée
//!   ([`Connections::discard_dedicated_app`]) ou, jamais servie, par la tâche `connect.purge`.
//! * **Clé de signature des requêtes d'une application** (lot M3, décision L50) :
//!   [`Connections::store_app_signing_key`] lit l'application au nom de l'appelant (droit
//!   `connect.app.manage`), importe la clé privée RSA par `lyxal_crypto` (PKCS#8 ou PKCS#1,
//!   gardée en PKCS#8 ; illisible : `CONNECT_SIGNING_KEY_INVALID`) et la range dans
//!   `lyxal_secrets` au chemin `signing_key_path` de l'application (sorte `signing_key`,
//!   `lyxal_connect` seul consommateur), puis note qu'elle est rangée
//!   (`fn::connect_app_signing_key_stored`). [`Connections::delete_app`] détruit la clé avant de
//!   supprimer l'application. La clé n'est jamais en base ni rendue.
//! * **Suppression d'une application partagée** : [`Connections::delete_app`] contrôle le droit
//!   de l'appelant, puis détruit en session système sa clé de signature et son secret client
//!   (`fn::connect_app_secret_destroy` : `CONNECT_APP_IN_USE` tant qu'une connexion non
//!   supprimée s'en sert ; fiche absente ou que `lyxal_connect` ne possède pas seul : laissée),
//!   puis supprime la ligne au nom de l'appelant. Chaque destruction **ferme d'abord
//!   l'application** (`disabled`) dans la transaction où elle contrôle qu'aucune connexion ne
//!   s'en sert (`fn::connect_app_close`) : entre la destruction et la suppression de la ligne,
//!   aucune connexion ne s'y rattache (`CONNECT_APP_DISABLED`, création comme conclusion d'un
//!   parcours OAuth), et une création simultanée entre en conflit d'écriture avec la fermeture
//!   (garde `connect_connection_app_guard` : la connexion écrit la ligne de l'application),
//!   rejoué par le store. Un échec de destruction est rendu ; l'application reste désactivée
//!   (`fn::connect_app_update` la rouvre) et la suppression est rejouable.
//! * **Révocation** : `fn::connect_connection_revoke` au nom de l'appelant, puis révocation au
//!   mieux chez le fournisseur (point de révocation de la définition, RFC 7009) ; l'issue est
//!   notée au journal (`fn::connect_connection_remote_revoke_record`), un échec n'empêche rien.
//! * **Suppression** : `fn::connect_connection_delete` au nom de l'appelant (points d'arrivée
//!   retirés, abonnements d'interrogation supprimés), puis, **décision du CTO**, abonnements de
//!   ses points d'arrivée supprimés chez le fournisseur au mieux (canal `watch` de Google,
//!   abonnement Microsoft Graph, point d'arrivée Stripe créé par l'API :
//!   [`crate::Webhooks::teardown_connection`], échec journalisé, compté et confié aux reprises de
//!   `connect_remote_cleanup`, jamais bloquant). S'il reste des suppressions à reprendre (plan
//!   §5.5, §15 point 4), le jeton est **gardé** (`fn::connect_connection_cleanup_hold` :
//!   ni révocation ni destruction, 7 jours au plus) et la tâche `connect.purge` révoque puis
//!   détruit à la fin des reprises ([`Connections::finish_held`]) ; sinon
//!   révocation du jeton au mieux, puis destruction du secret (`fn::connect_connection_secret_destroy`, session système) :
//!   purge immédiate d'un `managed_token` (jetons OAuth, décision L30) et d'un
//!   secret ordinaire (`fn::secrets_consumer_secret_destroy`, décision du CTO), ainsi
//!   que des secrets de signature de ses points d'arrivée, sans protection contre la purge ;
//!   destruction notée sur la connexion (`secret_destroyed_at`). En échec, la suppression est
//!   rejouable et la tâche `connect.purge` reprend le nettoyage.

use lyxal_crypto::{SecretBytes, SecretString};
use lyxal_outbound::auth::oauth2::{revoke, ClientAuth, OAuthClient};
use lyxal_outbound::OutboundClient;
use lyxal_secrets::models::SecretCreateParams;
use lyxal_secrets::{ClientRead, ClientWrite, SecretsClient, SecretsStore};
use lyxal_surreal::ToSql;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::credentials::{
    client_secret, client_secret_value, AppSigningKey, GithubAppKey, OAuthTokens,
    ServiceAccountKey, StaticCredentials, SECRET_UNAVAILABLE,
};
use crate::endpoints::Endpoints;
use crate::error::{ConnectError, ConnectResult};
use crate::models::{
    AppCreateParams, AppDeleted, AppInstallationParams, AppRefParams, AppView,
    ConnectionCreateParams, ConnectionRefParams, ConnectionView, DefinitionAuthParams,
    RemoteRevokeOutcome, RemoteRevokeParams, ServiceAccountParams, Visibility,
};
use crate::store::ConnectStore;
use crate::webhooks::Webhooks;
use crate::MODULE_ID;

/// Moyen d'authentification sans rapport avec les identifiants remis.
pub const AUTH_MODE_MISMATCH: &str = "CONNECT_INVALID_PARAMETERS";

/// Connexion à un compte de service (moyen `oauth2_jwt_bearer`, plan §5.3 et §12).
pub struct ServiceAccountConnectionParams {
    /// Organisation (`auth_organization:<clé>`).
    pub tenant: String,
    /// Connecteur (`google`).
    pub connector: String,
    /// Version majeure (la plus haute en service si absente).
    pub major: Option<i64>,
    /// Libellé.
    pub label: String,
    /// Visibilité (`private` par défaut).
    pub visibility: Option<Visibility>,
    /// Rôles (visibilité `roles`).
    pub roles: Option<Vec<String>>,
    /// Fichier de clé JSON du compte de service, tel que le fournisseur le donne (jamais affiché).
    pub key_json: SecretString,
    /// Parties des en-têtes secrets que le moyen joint à son jeton (`developer_token` de Google
    /// Ads, lot F6), rangées avec la clé ; toutes ou aucune, jamais affichées.
    pub parts: BTreeMap<String, SecretString>,
    /// Utilisateur incarné (délégation à l'échelle du domaine) ; absent : le compte lui-même.
    pub subject: Option<String>,
    /// Portées demandées, parmi celles du connecteur (ajoutées aux portées par défaut du moyen).
    pub scopes: Vec<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

impl std::fmt::Debug for ServiceAccountConnectionParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ServiceAccountConnectionParams")
            .field("tenant", &self.tenant)
            .field("connector", &self.connector)
            .field("key_json", &"[REDACTED]")
            .field("scopes", &self.scopes)
            .finish_non_exhaustive()
    }
}

/// Connexion à une installation d'application GitHub (moyen `github_app_installation`, PR A7).
pub struct AppInstallationConnectionParams {
    /// Organisation (`auth_organization:<clé>`).
    pub tenant: String,
    /// Connecteur.
    pub connector: String,
    /// Version majeure (la plus haute en service si absente).
    pub major: Option<i64>,
    /// Libellé.
    pub label: String,
    /// Visibilité (`private` par défaut).
    pub visibility: Option<Visibility>,
    /// Rôles (visibilité `roles`).
    pub roles: Option<Vec<String>>,
    /// Configuration non secrète : valeurs des étiquettes d'adresse (`installation_id`).
    pub config: Option<crate::models::ConnectValue>,
    /// Identifiant de l'application (numéro ou identifiant client).
    pub app_id: String,
    /// Clé privée de l'application (PEM PKCS#8), jamais affichée.
    pub private_key: SecretString,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

impl std::fmt::Debug for AppInstallationConnectionParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppInstallationConnectionParams")
            .field("tenant", &self.tenant)
            .field("connector", &self.connector)
            .field("app_id", &self.app_id)
            .field("private_key", &"[REDACTED]")
            .finish_non_exhaustive()
    }
}

/// Connexions côté hôte, sur la session système.
#[derive(Clone)]
pub struct Connections {
    system: ConnectStore,
    secrets: SecretsClient,
    vault: SecretsStore,
    http: Arc<OutboundClient>,
    endpoints: Endpoints,
    webhooks: Option<Webhooks>,
    client: Option<Arc<crate::client::ConnectClient>>,
}

impl Connections {
    /// Service sur la session système `system` (store de `lyxal_connect` et `vault` de
    /// `lyxal_secrets`), le client du coffre-fort du module et son client sortant.
    pub fn new(
        system: ConnectStore,
        vault: SecretsStore,
        secrets: SecretsClient,
        http: Arc<OutboundClient>,
        endpoints: Endpoints,
    ) -> Self {
        Self {
            system,
            secrets,
            vault,
            http,
            endpoints,
            webhooks: None,
            client: None,
        }
    }

    /// Même service, qui déconnecte au mieux chez le fournisseur une connexion `session`
    /// révoquée ou supprimée (décision L48) : le jeton de session n'existe que dans la mémoire
    /// de l'exécutant `client` de ce nœud. Sans lui, aucune déconnexion n'est faite : le jeton
    /// s'éteint à son échéance.
    pub fn with_client(mut self, client: Arc<crate::client::ConnectClient>) -> Self {
        self.client = Some(client);
        self
    }

    /// Même service, qui supprime chez le fournisseur les abonnements des points d'arrivée d'une
    /// connexion supprimée avant de révoquer son jeton (décision du CTO). Sans lui, ces
    /// abonnements restent chez le fournisseur jusqu'à leur échéance.
    pub fn with_webhooks(mut self, webhooks: Webhooks) -> Self {
        self.webhooks = Some(webhooks);
        self
    }

    /// Crée une connexion par clé, Basic ou Bearer au nom de l'appelant (`caller`) et range la
    /// valeur saisie : connexion `pending` (activée par l'opération d'essai, PR 3).
    pub async fn create_with_credentials(
        &self,
        caller: &ConnectStore,
        mut params: ConnectionCreateParams,
        credentials: StaticCredentials,
    ) -> ConnectResult<ConnectionView> {
        if !credentials.accepts(&params.auth_mode) {
            return Err(ConnectError::refused(
                AUTH_MODE_MISMATCH,
                "identifiants sans rapport avec le moyen d'authentification",
            ));
        }
        credentials.check_values(&params.auth_mode)?;
        params.credential_parts = credentials.part_names();
        let value = credentials.to_secret()?;
        let created = caller.connection_create(params).await?;
        let description = format!("Identifiants d'une connexion {}", created.connector);
        self.store_secret(created, credentials.kind(), value, description)
            .await
    }

    /// Crée une connexion à un compte de service (moyen `oauth2_jwt_bearer`, plan §5.3) au nom
    /// de l'appelant (`caller`) : la clé JSON est lue en Rust (type, adresse, identifiant,
    /// clé RSA importée par `lyxal_crypto` : `CONNECT_SERVICE_ACCOUNT_INVALID`), l'adresse et
    /// l'identifiant de la clé sont remis à `fn::connect_connection_create` (vérifiés par le
    /// Core, gardés en clair avec l'utilisateur incarné), puis la clé est rangée dans
    /// `lyxal_secrets` (sorte `private_key`, `lyxal_connect` seul consommateur), jamais en base.
    /// Connexion `pending`, activée par l'opération d'essai.
    pub async fn create_service_account(
        &self,
        caller: &ConnectStore,
        params: ServiceAccountConnectionParams,
    ) -> ConnectResult<ConnectionView> {
        let mut key = ServiceAccountKey::parse(&params.key_json)?;
        let parts = StaticCredentials::Composite(params.parts);
        parts.check_values("oauth2_jwt_bearer")?;
        let credential_parts = parts.part_names().filter(|names| !names.is_empty());
        if let StaticCredentials::Composite(parts) = parts {
            key.parts = parts;
        }
        // Taille contrôlée avant toute écriture ; la valeur rangée est refaite plus bas avec
        // l'adresse et l'identifiant rendus par le Core (jamais plus longs).
        key.to_secret()?;
        let created = caller
            .connection_create(ConnectionCreateParams {
                tenant: params.tenant,
                connector: params.connector,
                major: params.major,
                auth_mode: "oauth2_jwt_bearer".to_string(),
                label: params.label,
                visibility: params.visibility,
                roles: params.roles,
                service_account: Some(ServiceAccountParams {
                    client_email: key.client_email.clone(),
                    key_id: key.key_id.clone(),
                }),
                credential_parts,
                subject: params.subject,
                scopes: Some(params.scopes),
                language: params.language,
                ..Default::default()
            })
            .await?;
        // Adresse et identifiant de la clé tels que le Core les a validés et rangés sur la
        // connexion (`fn::connect_service_account_check`) : même contrat que l'appel direct.
        if let Some(account) = &created.service_account {
            key.client_email = account.client_email.clone();
            key.key_id = account.key_id.clone();
        }
        let value = key.to_secret()?;
        let description = format!(
            "Clé du compte de service d'une connexion {}",
            created.connector
        );
        self.store_secret(created, "private_key", value, description)
            .await
    }

    /// Crée une connexion à une installation d'application GitHub (moyen
    /// `github_app_installation`, PR A7) au nom de l'appelant (`caller`) : la clé privée est
    /// importée par `lyxal_crypto` en PKCS#8 ou PKCS#1 et gardée en PKCS#8
    /// (`CONNECT_APP_KEY_INVALID`), l'identifiant de l'application
    /// remis à `fn::connect_connection_create` (vérifié par le Core, droit
    /// `connect.connection.manage`) avec l'installation en étiquette d'adresse (`config`), puis
    /// `{ app_id, private_key }` est rangé dans `lyxal_secrets` (sorte `private_key`), jamais en
    /// base. Connexion `pending`, activée par l'opération d'essai.
    pub async fn create_app_installation(
        &self,
        caller: &ConnectStore,
        params: AppInstallationConnectionParams,
    ) -> ConnectResult<ConnectionView> {
        let mut key = GithubAppKey::parse(params.app_id, &params.private_key)?;
        key.to_secret()?;
        let created = caller
            .connection_create(ConnectionCreateParams {
                tenant: params.tenant,
                connector: params.connector,
                major: params.major,
                auth_mode: "github_app_installation".to_string(),
                label: params.label,
                visibility: params.visibility,
                roles: params.roles,
                config: params.config,
                app_installation: Some(AppInstallationParams {
                    app_id: key.app_id.clone(),
                }),
                language: params.language,
                ..Default::default()
            })
            .await?;
        // Identifiant tel que le Core l'a validé et rangé sur la connexion
        if let Some(app) = &created.app_installation {
            key.app_id = app.app_id.clone();
        }
        let value = key.to_secret()?;
        let description = format!(
            "Clé de l'application GitHub d'une connexion {}",
            created.connector
        );
        self.store_secret(created, "private_key", value, description)
            .await
    }

    /// Range le secret d'une connexion qui vient d'être créée (fiche `kind`, `lyxal_connect`
    /// seul consommateur, visibilité restreinte, puis valeur) ; un échec retire la connexion et
    /// détruit la fiche éventuellement créée (reprise par `connect.purge`).
    async fn store_secret(
        &self,
        created: ConnectionView,
        kind: &str,
        value: SecretBytes,
        description: String,
    ) -> ConnectResult<ConnectionView> {
        let tenant = Some(created.tenant.to_sql());
        let stored = async {
            let mut fiche =
                SecretCreateParams::new(tenant.clone(), created.secret_path.clone(), kind);
            fiche.consumers = vec![MODULE_ID.to_string()];
            fiche.visibility = Some("restricted".to_string());
            fiche.description = Some(description);
            self.vault
                .secret_create(fiche)
                .await
                .map_err(lyxal_secrets::SecretsError::from)?;
            self.secrets
                .write(ClientWrite {
                    tenant: tenant.clone(),
                    path: created.secret_path.clone(),
                    value,
                    stage: lyxal_secrets::models::Stage::Current,
                })
                .await
        }
        .await;
        if let Err(error) = stored {
            tracing::warn!(code = %error.code(), "identifiants d'une connexion non rangés");
            // Connexion sans secret : retirée (suppression par la session système), fiche
            // éventuellement créée détruite ; un échec reste à nettoyer par `connect.purge`
            match self
                .system
                .connection_delete(ConnectionRefParams {
                    connection: created.id.to_sql(),
                    language: None,
                })
                .await
            {
                Ok(deleted) => {
                    // Échec journalisé par destroy_secret, repris par connect.purge
                    let _ = self.destroy_secret(&deleted).await;
                }
                Err(cleanup) => {
                    tracing::warn!(code = %ConnectError::from(cleanup).code(), "connexion sans secret non retirée");
                }
            }
            return Err(ConnectError::refused(SECRET_UNAVAILABLE, error.code()));
        }
        Ok(created)
    }

    /// Crée l'application propre à une connexion d'un connecteur à adresse choisie (HTTP
    /// générique) au nom de l'appelant (`caller`) et range son secret client. Un connecteur à
    /// hôtes déclarés est refusé (l'application créée est retirée) ; un échec du rangement retire
    /// l'application et sa fiche.
    pub async fn create_dedicated_app(
        &self,
        caller: &ConnectStore,
        params: AppCreateParams,
        secret: &SecretString,
    ) -> ConnectResult<AppView> {
        let created = caller.app_create(params).await?;
        if !created.dedicated {
            // Application partagée créée par erreur : retirée, rien n'a été rangé
            if let Err(error) = self
                .system
                .app_delete(AppRefParams {
                    app: created.id.to_sql(),
                    language: None,
                })
                .await
            {
                tracing::warn!(code = %ConnectError::from(error).code(), "application partagée non retirée");
            }
            return Err(ConnectError::refused(
                AUTH_MODE_MISMATCH,
                "application propre réservée au connecteur à adresse choisie",
            ));
        }
        let tenant = created.tenant.as_ref().map(ToSql::to_sql);
        let stored = async {
            let mut fiche = SecretCreateParams::new(
                tenant.clone(),
                created.secret_path.clone(),
                "oauth_client",
            );
            fiche.consumers = vec![MODULE_ID.to_string()];
            fiche.visibility = Some("restricted".to_string());
            fiche.description = Some(format!(
                "Secret client de l'application d'une connexion {}",
                created.connector
            ));
            self.vault
                .secret_create(fiche)
                .await
                .map_err(lyxal_secrets::SecretsError::from)?;
            self.secrets
                .write(ClientWrite {
                    tenant: tenant.clone(),
                    path: created.secret_path.clone(),
                    value: client_secret_value(secret)
                        .map_err(|_| lyxal_secrets::SecretsError::ValueCorrupted)?,
                    stage: lyxal_secrets::models::Stage::Current,
                })
                .await
        }
        .await;
        if let Err(error) = stored {
            tracing::warn!(code = %error.code(), "secret client d'une application non rangé");
            // Échec journalisé par discard_dedicated_app ; reprise par connect.purge
            let _ = self.discard_dedicated_app(&created.id.to_sql()).await;
            return Err(ConnectError::refused(SECRET_UNAVAILABLE, error.code()));
        }
        Ok(created)
    }

    /// Retire une application propre à une connexion qu'aucune connexion non supprimée ne sert
    /// (connexion refusée, parcours non ouvert) : secret client détruit aussitôt, puis la ligne
    /// (`fn::connect_app_discard`, session système). Un échec est journalisé et rendu ; la tâche
    /// `connect.purge` reprend une application jamais servie après un jour.
    pub async fn discard_dedicated_app(&self, app: &str) -> ConnectResult<()> {
        self.system
            .app_discard(AppRefParams {
                app: app.to_string(),
                language: None,
            })
            .await
            .map(|_| ())
            .map_err(|error| {
                let error = ConnectError::from(error);
                tracing::warn!(code = %error.code(), "application propre non retirée");
                error
            })
    }

    /// Range la clé de signature des requêtes d'une application (lot M3, décision L50) au nom
    /// de l'appelant (`caller` : droit `connect.app.manage`, contrôlé par la lecture de
    /// l'application). La clé saisie (`private_key` : PEM PKCS#8 ou PKCS#1, RSA de 2048 à
    /// 4096 bits) est importée par `lyxal_crypto` et rangée en PKCS#8 dans `lyxal_secrets` au
    /// chemin `signing_key_path` de l'application (sorte `signing_key`, `lyxal_connect` seul
    /// consommateur), jamais en base ; une clé déjà rangée est remplacée (nouvelle version).
    ///
    /// Clé illisible : `CONNECT_SIGNING_KEY_INVALID`, rien n'est rangé ; application d'un
    /// connecteur qui ne signe pas ses requêtes : `CONNECT_INVALID_PARAMETERS` ; fiche du chemin
    /// qui n'est pas celle de `lyxal_connect`, ou coffre-fort en échec :
    /// `CONNECT_SECRET_UNAVAILABLE`.
    pub async fn store_app_signing_key(
        &self,
        caller: &ConnectStore,
        app: &str,
        private_key: &SecretString,
    ) -> ConnectResult<AppView> {
        let reference = || AppRefParams {
            app: app.to_string(),
            language: None,
        };
        let view = caller.app_get(reference()).await?;
        let Some(path) = view.signing_key_path.clone() else {
            return Err(ConnectError::refused(
                AUTH_MODE_MISMATCH,
                "connecteur sans signature des requêtes",
            ));
        };
        let value = AppSigningKey::parse(private_key)?.to_secret()?;
        let tenant = view.tenant.as_ref().map(ToSql::to_sql);
        let stored = async {
            let mut fiche = SecretCreateParams::new(tenant.clone(), path.clone(), "signing_key");
            fiche.consumers = vec![MODULE_ID.to_string()];
            fiche.visibility = Some("restricted".to_string());
            fiche.description = Some(format!(
                "Clé de signature des requêtes d'une application {}",
                view.connector
            ));
            if let Err(error) = self.vault.secret_create(fiche).await {
                let error = lyxal_secrets::SecretsError::from(error);
                if error.code() != "SECRETS_SECRET_EXISTS" {
                    return Err(error.code());
                }
                // Clé remplacée : la fiche du chemin doit être celle que ce module a créée,
                // jamais une fiche lisible par d'autres
                let existing = self
                    .vault
                    .secret_get(lyxal_secrets::models::SecretGetParams {
                        secret: None,
                        tenant: tenant.clone(),
                        path: Some(path.clone()),
                    })
                    .await
                    .map_err(|error| lyxal_secrets::SecretsError::from(error).code())?;
                if existing.kind != "signing_key"
                    || existing.visibility != "restricted"
                    || existing.consumers != [MODULE_ID]
                {
                    return Err("fiche étrangère au chemin de la clé".to_string());
                }
            }
            self.secrets
                .write(ClientWrite {
                    tenant: tenant.clone(),
                    path: path.clone(),
                    value,
                    stage: lyxal_secrets::models::Stage::Current,
                })
                .await
                .map(|_| ())
                .map_err(|error| error.code())
        }
        .await;
        if let Err(cause) = stored {
            tracing::warn!(code = %cause, "clé de signature d'une application non rangée");
            return Err(ConnectError::refused(SECRET_UNAVAILABLE, cause));
        }
        Ok(self.system.app_signing_key_stored(reference()).await?)
    }

    /// Supprime une application au nom de l'appelant (`caller` : droit `connect.app.manage`).
    /// Si sa clé de signature des requêtes est rangée, elle est d'abord détruite
    /// (`fn::connect_app_signing_key_destroy`, session système : `CONNECT_APP_IN_USE` tant
    /// qu'une connexion non supprimée s'en sert) ; son secret client est ensuite détruit dans
    /// `lyxal_secrets` (`fn::connect_app_secret_destroy`, session système, même refus ; fiche
    /// absente, ou que `lyxal_connect` ne possède pas seul : rien n'est détruit), puis
    /// l'application est supprimée (`fn::connect_app_delete`). La première destruction ferme
    /// l'application aux nouveaux usages (`disabled`) dans l'écriture qui contrôle qu'elle n'est
    /// pas servie : aucune connexion ne s'y rattache entre la destruction et la suppression de
    /// la ligne, et la création simultanée d'une connexion entre en conflit avec la fermeture
    /// (une seule des deux est validée). Un échec de destruction est rendu
    /// (`CONNECT_SECRET_UNAVAILABLE`) et l'application reste en place, désactivée
    /// (`fn::connect_app_update` la rouvre) : la suppression est rejouable. Une application
    /// propre à une connexion est refusée (`CONNECT_INVALID_PARAMETERS`) : elle part avec sa
    /// connexion.
    pub async fn delete_app(&self, caller: &ConnectStore, app: &str) -> ConnectResult<AppDeleted> {
        let reference = || AppRefParams {
            app: app.to_string(),
            language: None,
        };
        // Droit de l'appelant contrôlé avant toute destruction en session système
        let view = caller.app_get(reference()).await?;
        if view.signing_key_configured {
            self.system.app_signing_key_destroy(reference()).await?;
        }
        self.system.app_secret_destroy(reference()).await?;
        Ok(caller.app_delete(reference()).await?)
    }

    /// Révoque une connexion au nom de l'appelant, puis au mieux chez le fournisseur.
    pub async fn revoke(
        &self,
        caller: &ConnectStore,
        connection: &str,
    ) -> ConnectResult<ConnectionView> {
        let revoked = caller
            .connection_revoke(ConnectionRefParams {
                connection: connection.to_string(),
                language: None,
            })
            .await?;
        self.revoke_remote(&revoked).await;
        Ok(revoked)
    }

    /// Supprime une connexion au nom de l'appelant : abonnements de ses points d'arrivée
    /// supprimés chez le fournisseur au mieux (décision du CTO) ; s'il reste des suppressions à
    /// reprendre (échecs, ou reprises ouvertes au retrait d'un point), jeton gardé
    /// (`fn::connect_connection_cleanup_hold`, plan §5.5 : la connexion est rendue avec
    /// `cleanup_until`, la tâche `connect.purge` révoque puis détruit à la fin des reprises) ;
    /// sinon révocation au mieux chez le fournisseur (si elle n'a pas déjà été révoquée), puis
    /// destruction de son secret. Rejouable : une connexion déjà supprimée dont le secret n'est
    /// pas détruit (destruction précédente en échec) retente la suppression des abonnements, la
    /// garde, la révocation et la destruction ; la tâche `connect.purge` reprend aussi la
    /// destruction (sans révocation chez le fournisseur).
    pub async fn delete(
        &self,
        caller: &ConnectStore,
        connection: &str,
    ) -> ConnectResult<ConnectionView> {
        let before = caller
            .connection_get(ConnectionRefParams {
                connection: connection.to_string(),
                language: None,
            })
            .await?;
        let deleted = caller
            .connection_delete(ConnectionRefParams {
                connection: connection.to_string(),
                language: None,
            })
            .await?;
        // Abonnements chez le fournisseur d'abord, avec le jeton encore valable
        if let Some(webhooks) = &self.webhooks {
            let (removed, failed) = webhooks.teardown_connection(&deleted.id.to_sql()).await;
            if removed + failed > 0 {
                tracing::info!(removed, failed, connector = %deleted.connector, "abonnements d'une connexion supprimée chez le fournisseur");
            }
        }
        // Suppressions à reprendre : jeton gardé, ni révoqué ni détruit (plan §5.5)
        let held = self
            .system
            .connection_cleanup_hold(ConnectionRefParams {
                connection: deleted.id.to_sql(),
                language: None,
            })
            .await?;
        if held.cleanup_until.is_some() {
            tracing::info!(connector = %held.connector, "jeton d'une connexion supprimée gardé pour les reprises de suppression chez le fournisseur");
            return Ok(held);
        }
        // Suppression rejouée (secret encore en place) : la révocation est retentée, la
        // précédente a pu échouer faute de lire le secret
        if before.revoked_at.is_none() {
            self.revoke_remote(&deleted).await;
        }
        self.destroy_secret(&deleted).await
    }

    /// Fin d'une connexion supprimée au jeton gardé (tâche `connect.purge`, plan §5.5) : ses
    /// reprises de suppression chez le fournisseur sont finies, ou la garde (7 jours) est échue ;
    /// révocation au mieux chez le fournisseur (si elle n'a pas été révoquée avant sa
    /// suppression), puis destruction de ses secrets (les reprises restantes à l'échéance sont
    /// abandonnées). Un refus du coffre-fort est rendu ; la purge suivante reprend.
    pub async fn finish_held(&self, connection: &str) -> ConnectResult<ConnectionView> {
        let view = self
            .system
            .connection_get(ConnectionRefParams {
                connection: connection.to_string(),
                language: None,
            })
            .await?;
        if view.secret_destroyed_at.is_some() {
            return Ok(view);
        }
        if view.revoked_at.is_none() {
            self.revoke_remote(&view).await;
        }
        self.destroy_secret(&view).await
    }

    /// Destruction du secret d'une connexion supprimée (`fn::connect_connection_secret_destroy`,
    /// session système) : purge immédiate de son secret (`managed_token` ou secret ordinaire) et
    /// des secrets de ses points d'arrivée ; absent : rien à faire ; destruction notée sur la
    /// connexion. Un refus du
    /// coffre-fort laisse la connexion à nettoyer (`connect.purge` reprend) et est rendu.
    async fn destroy_secret(&self, connection: &ConnectionView) -> ConnectResult<ConnectionView> {
        self.system
            .connection_secret_destroy(ConnectionRefParams {
                connection: connection.id.to_sql(),
                language: None,
            })
            .await
            .map_err(|error| {
                let error = ConnectError::from(error);
                tracing::warn!(code = %error.code(), "secret d'une connexion supprimée non détruit");
                error
            })
    }

    /// Révocation au mieux chez le fournisseur (connexion OAuth à point de révocation déclaré,
    /// connexion `session` à déconnexion déclarée) ; l'issue est notée au journal, jamais rendue
    /// en erreur.
    async fn revoke_remote(&self, connection: &ConnectionView) {
        let outcome = match self.try_revoke_remote(connection).await {
            Ok(outcome) => (outcome, None),
            Err(error) => {
                tracing::warn!(code = %error.code(), connector = %connection.connector, "révocation chez le fournisseur en échec");
                (RemoteRevokeOutcome::Failed, Some(error.code()))
            }
        };
        if let Err(error) = self
            .system
            .connection_remote_revoke_record(RemoteRevokeParams {
                connection: connection.id.to_sql(),
                outcome: outcome.0,
                code: outcome.1,
            })
            .await
        {
            tracing::warn!(code = %ConnectError::from(error).code(), "issue de la révocation non journalisée");
        }
    }

    async fn try_revoke_remote(
        &self,
        connection: &ConnectionView,
    ) -> ConnectResult<RemoteRevokeOutcome> {
        if connection.auth_mode == "session" {
            return self.try_session_logout(connection).await;
        }
        if connection.auth_mode != "oauth2_code" {
            return Ok(RemoteRevokeOutcome::Unsupported);
        }
        let mode = self
            .system
            .definition_auth(DefinitionAuthParams {
                connector: connection.connector.clone(),
                major: connection.major,
                kind: "oauth2_code".to_string(),
                whoami: None,
                connection: Some(connection.id.to_sql()),
                app: None,
            })
            .await?;
        let auth = mode.auth.into_json_value();
        let Some(revoke_url) = auth.get("revoke_url").and_then(Value::as_str) else {
            return Ok(RemoteRevokeOutcome::Unsupported);
        };
        let Some(app) = connection.app.as_ref() else {
            return Ok(RemoteRevokeOutcome::Unsupported);
        };
        // Gabarit rempli par les étiquettes de la connexion (décision L42), hôte contrôlé ; ou
        // adresse saisie de l'application propre (HTTP générique), destination choisie
        let declared = revoke_url;
        let address = crate::address::values_of(mode.address.as_ref());
        let hosts = crate::address::host_list(&mode.hosts.into_json_value());
        let revoke_url = self.endpoints.oauth_point(
            declared,
            mode.destination == "user_chosen",
            &address,
            &hosts,
        )?;
        let app = self
            .system
            .app_get(AppRefParams {
                app: app.to_sql(),
                language: None,
            })
            .await?;
        let secret = self
            .secrets
            .read(ClientRead {
                tenant: app.tenant.as_ref().map(ToSql::to_sql),
                path: app.secret_path.clone(),
                label: None,
            })
            .await
            .map_err(|error| ConnectError::refused(SECRET_UNAVAILABLE, error.code()))?;
        // En-têtes secrets exigés par le point de révocation de cet hôte (`token_request`)
        let headers =
            crate::composite::token_headers(&auth, declared, &address, &hosts, &secret.value)?;
        let secret = client_secret(&secret.value)?;
        let read = self
            .secrets
            .read_managed_token(
                Some(connection.tenant.to_sql()),
                connection.secret_path.clone(),
            )
            .await
            .map_err(|error| ConnectError::refused(SECRET_UNAVAILABLE, error.code()))?;
        let tokens = OAuthTokens::from_secret(&read.value)?;
        let client = OAuthClient {
            client_id: &app.client_id,
            client_secret: Some(&secret),
            auth: match auth.get("client_auth").and_then(Value::as_str) {
                Some("client_secret_post") => ClientAuth::Post,
                _ => ClientAuth::Basic,
            },
            headers: &headers,
        };
        // Le jeton de renouvellement d'abord : sa révocation emporte les jetons d'accès (RFC 7009)
        let (token, hint) = match tokens.refresh_token.as_ref() {
            Some(refresh) => (refresh, "refresh_token"),
            None => (&tokens.access_token, "access_token"),
        };
        revoke(
            &self.http,
            revoke_url.destination(),
            &client,
            token,
            Some(hint),
        )
        .await
        .map_err(|error| {
            crate::endpoints::token_failure(&error, "CONNECT_REMOTE_REJECTED", "révocation refusée")
        })?;
        Ok(RemoteRevokeOutcome::Revoked)
    }

    /// Déconnexion d'une connexion `session` : appel déclaré par son moyen, fait par
    /// l'exécutant de ce nœud avec le jeton qu'il garde ; sans exécutant, sans déconnexion
    /// déclarée ou sans jeton gardé : rien à faire (`Unsupported`).
    async fn try_session_logout(
        &self,
        connection: &ConnectionView,
    ) -> ConnectResult<RemoteRevokeOutcome> {
        let Some(client) = &self.client else {
            return Ok(RemoteRevokeOutcome::Unsupported);
        };
        let mode = self
            .system
            .definition_auth(DefinitionAuthParams {
                connector: connection.connector.clone(),
                major: connection.major,
                kind: "session".to_string(),
                whoami: None,
                connection: Some(connection.id.to_sql()),
                app: None,
            })
            .await?;
        let done = client
            .session_logout(
                &connection.id.to_sql(),
                &mode.auth.into_json_value(),
                &crate::address::values_of(mode.address.as_ref()),
                &crate::address::host_list(&mode.hosts.into_json_value()),
            )
            .await?;
        Ok(if done {
            RemoteRevokeOutcome::Revoked
        } else {
            RemoteRevokeOutcome::Unsupported
        })
    }
}
