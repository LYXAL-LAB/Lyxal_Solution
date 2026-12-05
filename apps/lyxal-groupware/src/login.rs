// SPDX-License-Identifier: AGPL-3.0-only

//! Mots de passe d'application des protocoles du courrier (plans du lot 6, §8, et du lot 8,
//! §5.2 ; décisions E14, E30, I6, I7) : l'hôte construit **un** service des mots de passe
//! d'application de `lyxal_auth` (`AppPasswordService`, sur sa session système et la **clé
//! applicative** partagée avec `lyxal-server`, lue de `LYXAL_GROUPWARE__CRYPTO__APPLICATION_KEY`
//! seulement), remis au dépôt authentifié (`submission`), à IMAP (`imap`), à POP3 (`pop3`) et à
//! ManageSieve (`managesieve`) par le contrat commun `lyxal_mail::login`.
//!
//! Une connexion réussie ouvre un client SurrealDB **au nom de l'utilisateur** : clone de la
//! connexion fixe de la session système, authentifié par le jeton d'accès rendu (accès
//! `lyxal_auth_<emplacement>`), comme les routes de `lyxal-server` ; le pool reste à la session
//! système. Les fonctions du courrier s'y exécutent sous les droits de l'utilisateur, recalculés
//! par la base ; le jeton est renouvelé (`AppPasswordService::renew`) avant son expiration, et
//! la permission du protocole est contrôlée de nouveau à chaque renouvellement. Le protocole de
//! la session est contrôlé par `lyxal_auth` contre ceux choisis à la création du mot de passe
//! (`AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED`) ; ce refus, comme celui d'un mot de passe qui n'a
//! plus aucun droit (`AUTH_APP_PASSWORD_NO_PERMISSION`), devient `LoginRefusal::Forbidden` :
//! même réponse qu'un mauvais mot de passe pour le client, mesure `auth_forbidden` à part.

use crate::config::{GroupwareConfig, ENV_PREFIX};
use crate::error::GroupwareError;
use async_trait::async_trait;
use lyxal_auth::models::ClientInfo;
use lyxal_auth::{
    AppPasswordAttempt, AppPasswordLogin, AppPasswordService, AppProtocol, AuthError, AuthStore,
    SigningKeyService,
};
use lyxal_crypto::{SecretString, StaticKeyResolver};
use lyxal_host::database::Database;
use lyxal_mail::login::{
    required_permission, LoginAttempt, LoginRefusal, MailAuthenticator, MailUser,
};
use lyxal_mail::net::MailProtocol;
use lyxal_mail::MailStore;
use lyxal_surreal::LyxalSurrealCall;
use std::sync::Arc;
use std::time::{Duration, Instant};
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

/// Un jeton d'accès est renouvelé quand il lui reste moins que cette durée.
const RENEW_MARGIN: Duration = Duration::from_secs(60);

type Service = AppPasswordService<StaticKeyResolver>;

/// Authentificateur du nœud si une écoute `submission`, `imap`, `pop3` ou `managesieve` est
/// déclarée ; démarrage refusé sans la clé applicative (`GROUPWARE_APPLICATION_KEY_MISSING`, décisions E30 et I6).
pub fn authenticator(
    config: &GroupwareConfig,
    database: &Database,
) -> Result<Option<Arc<dyn MailAuthenticator>>, GroupwareError> {
    if !config.has_submission_listener()
        && !config.has_imap_listener()
        && !config.has_pop3_listener()
        && !config.has_managesieve_listener()
    {
        return Ok(None);
    }
    let crypto = lyxal_host::services::application_crypto(&config.crypto, ENV_PREFIX)?
        .ok_or(GroupwareError::ApplicationKeyMissing)?;
    let store = AuthStore::new(database.clone());
    let keys = Arc::new(SigningKeyService::new(store.clone(), crypto));
    let service = Arc::new(AppPasswordService::new(
        store,
        keys,
        config.database.namespace.clone(),
        config.database.database.clone(),
    ));
    tracing::info!(
        "mots de passe d'application vérifiés par lyxal_auth (dépôt, IMAP, POP3, ManageSieve)"
    );
    Ok(Some(Arc::new(GroupwareAuthenticator {
        service,
        connection: database.fixed().clone(),
    })))
}

/// Vérification des mots de passe d'application par `lyxal_auth`.
struct GroupwareAuthenticator {
    service: Arc<Service>,
    /// Connexion fixe de la session système, clonée pour chaque utilisateur.
    connection: Surreal<Any>,
}

/// Protocole de `lyxal_auth` d'une session : contrôlé contre ceux du mot de passe, noté au
/// journal des connexions.
fn app_protocol(protocol: MailProtocol) -> Option<AppProtocol> {
    match protocol {
        MailProtocol::Submission => Some(AppProtocol::Smtp),
        MailProtocol::Imap => Some(AppProtocol::Imap),
        MailProtocol::Pop3 => Some(AppProtocol::Pop3),
        MailProtocol::ManageSieve => Some(AppProtocol::ManageSieve),
        MailProtocol::Smtp => None,
    }
}

/// Refus de `lyxal_auth` traduit pour la session : verrou de l'adresse, panne (base, clés),
/// mot de passe juste mais accès refusé (protocole non permis, plus aucun droit), ou
/// identifiants refusés.
fn refusal(error: &AuthError) -> LoginRefusal {
    let business = match error {
        AuthError::Rejected(_) => true,
        AuthError::Surreal(inner) => matches!(
            inner.as_ref(),
            lyxal_surreal::LyxalSurrealError::Call(lyxal_surreal::LyxalCallError::Business(_))
        ),
        AuthError::Crypto(_) | AuthError::InvalidParameter(_) | AuthError::Dns(_) => false,
    };
    match error.code().as_str() {
        "AUTH_TOO_MANY_ATTEMPTS" => LoginRefusal::Locked,
        "AUTH_SIGNING_KEY_UNAVAILABLE" => LoginRefusal::Unavailable,
        "AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED" | "AUTH_APP_PASSWORD_NO_PERMISSION"
            if business =>
        {
            LoginRefusal::Forbidden
        }
        _ if business => LoginRefusal::Invalid,
        _ => LoginRefusal::Unavailable,
    }
}

/// Vrai si la session porte la permission exigée par le protocole.
fn permitted(login: &AppPasswordLogin, permission: &str) -> bool {
    login
        .session
        .permissions
        .iter()
        .any(|granted| granted == permission)
}

#[async_trait]
impl MailAuthenticator for GroupwareAuthenticator {
    async fn authenticate(&self, attempt: LoginAttempt) -> Result<Box<dyn MailUser>, LoginRefusal> {
        let (Some(protocol), Some(permission)) = (
            app_protocol(attempt.protocol),
            required_permission(attempt.protocol),
        ) else {
            return Err(LoginRefusal::Forbidden);
        };
        // Un mot de passe d'application est en ASCII : autre chose ne peut pas correspondre
        let text = std::str::from_utf8(attempt.credentials.password())
            .map_err(|_| LoginRefusal::Invalid)?;
        // Mot de passe trop long : refusé avant tout essai. Un conflit de transaction (connexions
        // simultanées d'un même mot de passe d'application : Thunderbird en ouvre plusieurs) est
        // rejoué par le store de lyxal_auth à chaque appel (lyxal_surreal::ConflictReplay)
        let password = SecretString::new(text.to_string()).map_err(|_| LoginRefusal::Invalid)?;
        let result = self
            .service
            .authenticate(AppPasswordAttempt {
                username: attempt.credentials.authcid().to_string(),
                password,
                protocol,
                client: ClientInfo {
                    ip: Some(attempt.client.to_string()),
                    user_agent: None,
                },
                client_name: attempt.client_name.clone(),
                secure: true,
            })
            .await;
        let login = match result {
            Ok(login) => login,
            Err(error) => {
                let refused = refusal(&error);
                if refused == LoginRefusal::Unavailable {
                    tracing::warn!(code = %error.code(), "vérification d'un mot de passe d'application en échec");
                }
                return Err(refused);
            }
        };
        if !permitted(&login, permission) {
            return Err(LoginRefusal::Forbidden);
        }
        // Session à part, clonée de la connexion fixe : le pool reste à la session système
        let mut user = GroupwareUser {
            service: self.service.clone(),
            store: MailStore::new(self.connection.clone()),
            login,
            permission,
            renew_at: Instant::now(),
        };
        user.open().await?;
        Ok(Box::new(user))
    }
}

/// Utilisateur d'une session : jeton d'accès et client SurrealDB à son nom.
struct GroupwareUser {
    service: Arc<Service>,
    /// Store sur le client SurrealDB authentifié par le jeton de l'utilisateur.
    store: MailStore,
    login: AppPasswordLogin,
    /// Permission du protocole de la session, contrôlée à chaque renouvellement.
    permission: &'static str,
    renew_at: Instant,
}

impl GroupwareUser {
    /// Authentifie le client par le jeton courant ; note quand le renouveler.
    async fn open(&mut self) -> Result<(), LoginRefusal> {
        self.store
            .surreal_client()
            .authenticate(self.login.access_token.expose_secret().to_string())
            .await
            .map_err(|error| {
                tracing::warn!(error = %error, "session SurrealDB de l'utilisateur refusée");
                LoginRefusal::Unavailable
            })?;
        let valid_for = Duration::from_secs(u64::try_from(self.login.expires_in).unwrap_or(0));
        self.renew_at = Instant::now() + valid_for.saturating_sub(RENEW_MARGIN);
        Ok(())
    }
}

#[async_trait]
impl MailUser for GroupwareUser {
    async fn store(&mut self) -> Result<MailStore, LoginRefusal> {
        if Instant::now() >= self.renew_at {
            self.login = self.service.renew(&self.login).await.map_err(|error| {
                let refused = refusal(&error);
                if refused == LoginRefusal::Unavailable {
                    tracing::warn!(code = %error.code(), "renouvellement du jeton d'une session en échec");
                }
                refused
            })?;
            if !permitted(&self.login, self.permission) {
                return Err(LoginRefusal::Forbidden);
            }
            self.open().await?;
        }
        Ok(self.store.clone())
    }
}
