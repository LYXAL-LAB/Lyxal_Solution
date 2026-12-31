// SPDX-License-Identifier: AGPL-3.0-only

//! Mots de passe d'application, communs à tous les protocoles de l'hôte (plans du lot 6, §8, et
//! du lot 8, §5.2, de `lyxal_mail` ; décisions E14, E30,
//! I6, I7) : l'hôte construit **un** service des mots de passe d'application de `lyxal_auth`
//! (`AppPasswordService`, sur sa session système et la **clé applicative** partagée avec
//! `lyxal-server`, lue de `LYXAL_GROUPWARE__CRYPTO__APPLICATION_KEY` seulement).
//!
//! [`AppLogins`] vérifie un mot de passe et rend une [`UserSession`]. Le courrier (dépôt, IMAP,
//! POP3, ManageSieve) le reçoit par le contrat `lyxal_mail::login`, dont l'authentificateur
//! n'est qu'une enveloppe ; DAV et JMAP l'appellent directement (`crate::web`).
//!
//! Une session ouvre un client SurrealDB **au nom de l'utilisateur** : session neuve sur la
//! des connexions sans compte de l'hôte (`lyxal_host::persons`), rendue seulement une fois le jeton
//! d'accès accepté (accès `lyxal_auth_<emplacement>`), comme les routes de `lyxal-server` ; un
//! jeton renouvelé ouvre une autre session. Les fonctions des modules s'y exécutent sous les
//! droits de l'utilisateur, recalculés par la base ; le jeton est renouvelé (`AppPasswordService::renew`) avant son expiration, et
//! les permissions du protocole sont contrôlées de nouveau à chaque renouvellement. Le protocole
//! de la session est contrôlé par `lyxal_auth` contre ceux choisis à la création du mot de passe
//! (`AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED`) ; ce refus, comme celui d'un mot de passe qui n'a
//! plus aucun droit (`AUTH_APP_PASSWORD_NO_PERMISSION`), devient `LoginRefusal::Forbidden` :
//! même réponse qu'un mauvais mot de passe pour le client, mesure à part.

use crate::config::{GroupwareConfig, ENV_PREFIX};
use crate::error::GroupwareError;
use async_trait::async_trait;
use lyxal_auth::models::{ClientInfo, SessionCaller, SessionIssued};
use lyxal_auth::{
    AppPasswordAttempt, AppPasswordLogin, AppPasswordService, AppProtocol, AuthError, AuthStore,
    SessionVerifier, SigningKeyService,
};
use lyxal_crypto::{SecretString, StaticKeyResolver};
use lyxal_host::database::Database;
use lyxal_host::persons::{PersonSession, PersonSessionError, PersonSessions};
use lyxal_mail::login::{
    required_permission, LoginAttempt, LoginRefusal, MailAuthenticator, MailUser,
};
use lyxal_mail::net::MailProtocol;
use lyxal_mail::MailStore;
use lyxal_surreal::{SurrealPool, ToSql};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Un jeton d'accès est renouvelé quand il lui reste moins que cette durée.
const RENEW_MARGIN: Duration = Duration::from_secs(60);

type Service = AppPasswordService<StaticKeyResolver>;

/// Vérification des mots de passe d'application du nœud, commune à ses protocoles.
#[derive(Clone)]
pub struct AppLogins {
    service: Arc<Service>,
    sessions: Arc<SessionVerifier<StaticKeyResolver>>,
    persons: PersonSessions,
}

/// Vérification du nœud si une écoute `submission`, `imap`, `pop3` ou `managesieve` est déclarée
/// ou si `[dav]` ou `[jmap]` est actif ; démarrage refusé sans la clé applicative
/// (`GROUPWARE_APPLICATION_KEY_MISSING`, décisions E30 et I6).
pub fn app_logins(
    config: &GroupwareConfig,
    database: &Database,
) -> Result<Option<AppLogins>, GroupwareError> {
    if !config.has_submission_listener()
        && !config.has_imap_listener()
        && !config.has_pop3_listener()
        && !config.has_managesieve_listener()
        && !config.dav.enabled
        && !config.jmap.enabled
    {
        return Ok(None);
    }
    let crypto = lyxal_host::services::application_crypto(&config.crypto, ENV_PREFIX)?
        .ok_or(GroupwareError::ApplicationKeyMissing)?;
    let store = AuthStore::new(database.clone());
    let keys = Arc::new(SigningKeyService::new(store.clone(), crypto));
    let namespace = &config.database.namespace;
    let name = &config.database.database;
    let sessions =
        SessionVerifier::new(store.clone(), keys.clone(), namespace.clone(), name.clone());
    let service = AppPasswordService::new(store, keys, namespace.clone(), name.clone());
    tracing::info!(
        "mots de passe d'application vérifiés par lyxal_auth (dépôt, IMAP, POP3, ManageSieve, DAV, JMAP)"
    );
    Ok(Some(AppLogins {
        service: Arc::new(service),
        sessions: Arc::new(sessions),
        persons: database.persons().clone(),
    }))
}

impl AppLogins {
    /// Session SurrealDB de la personne d'un jeton d'accès de `lyxal-server`. Seule une session
    /// ouverte par la personne elle-même, dans une organisation, est admise : un mot de passe
    /// d'application n'y suffit pas.
    pub(crate) async fn interactive(
        &self,
        token: &SecretString,
    ) -> Result<(SessionCaller, SurrealPool), LoginRefusal> {
        let failure = "vérification d'un jeton d'accès en échec";
        let caller = self.sessions.authenticate(token).await;
        let caller = caller.map_err(|error| refused(&error, failure))?;
        let person = caller.identity.is_some() && caller.organization.is_some();
        if caller.kind != "interactive" || !person {
            return Err(LoginRefusal::Forbidden);
        }
        let client = self.persons.open(token.expose_secret()).await;
        Ok((caller, client.map_err(not_opened)?.into()))
    }

    /// Vérifie `attempt` ; la session doit porter **au moins une** des permissions
    /// `permissions`.
    ///
    /// Un conflit de transaction (connexions simultanées d'un même mot de passe : Thunderbird en
    /// ouvre plusieurs) est rejoué par le store de `lyxal_auth` à chaque appel
    /// (`lyxal_surreal::ConflictReplay`).
    pub async fn open(
        &self,
        attempt: AppPasswordAttempt,
        permissions: &[&'static str],
    ) -> Result<UserSession, LoginRefusal> {
        let login = self.service.authenticate(attempt).await.map_err(|error| {
            refused(
                &error,
                "vérification d'un mot de passe d'application en échec",
            )
        })?;
        if !permitted(&login, permissions) {
            return Err(LoginRefusal::Forbidden);
        }
        Ok(UserSession {
            service: self.service.clone(),
            persons: self.persons.clone(),
            renew_at: renew_at(&login),
            login,
            permissions: permissions.to_vec(),
            opened: None,
        })
    }
}

/// Session d'un utilisateur : jeton d'accès, et client SurrealDB à son nom, ouvert au premier
/// usage.
pub struct UserSession {
    service: Arc<Service>,
    persons: PersonSessions,
    login: AppPasswordLogin,
    /// Permissions du protocole, contrôlées de nouveau à chaque renouvellement.
    permissions: Vec<&'static str>,
    /// Quand renouveler le jeton d'accès.
    renew_at: Instant,
    /// Client authentifié par ce jeton.
    opened: Option<PersonSession>,
}

/// Quand renouveler un jeton reçu à l'instant.
fn renew_at(login: &AppPasswordLogin) -> Instant {
    let valid_for = Duration::from_secs(u64::try_from(login.expires_in).unwrap_or(0));
    Instant::now() + valid_for.saturating_sub(RENEW_MARGIN)
}

impl UserSession {
    /// Identité, organisation et permissions de la session.
    pub fn session(&self) -> &SessionIssued {
        &self.login.session
    }

    /// Mot de passe d'application de la session : `auth_app_password:<clé>`.
    pub(crate) fn app_password(&self) -> String {
        self.login.app_password.to_sql()
    }

    /// Client SurrealDB au nom de l'utilisateur, jeton renouvelé avant son expiration. Un
    /// renouvellement en échec sera refait au prochain appel ; la session périmée n'est jamais
    /// rendue.
    pub async fn client(&mut self) -> Result<SurrealPool, LoginRefusal> {
        if Instant::now() >= self.renew_at {
            return self.renewed().await;
        }
        if let Some(session) = self.opened.as_ref().filter(|session| !session.is_lost()) {
            return Ok(session.clone().into());
        }
        match self.connect().await {
            // La base refuse aussi le jeton d'un accès révoqué : le renouvellement les distingue
            Err(LoginRefusal::Unavailable) => self.renewed().await,
            connected => connected,
        }
    }

    /// Oublie le client, que le prochain appel rouvrira : une attente ne garde pas de place parmi
    /// les sessions des personnes.
    pub(crate) fn release(&mut self) {
        self.opened = None;
    }

    /// Comme [`Self::client`], avec un jeton neuf : les droits de la personne ont pu changer.
    pub(crate) async fn renewed(&mut self) -> Result<SurrealPool, LoginRefusal> {
        self.login =
            self.service.renew(&self.login).await.map_err(|error| {
                refused(&error, "renouvellement du jeton d'une session en échec")
            })?;
        if !permitted(&self.login, &self.permissions) {
            return Err(LoginRefusal::Forbidden);
        }
        self.renew_at = renew_at(&self.login);
        self.connect().await
    }

    async fn connect(&mut self) -> Result<SurrealPool, LoginRefusal> {
        // La place de la session remplacée sert à la nouvelle
        self.opened = None;
        let token = self.login.access_token.expose_secret();
        let session = self.persons.open(token).await.map_err(not_opened)?;
        self.opened = Some(session.clone());
        Ok(session.into())
    }
}

/// Session SurrealDB non ouverte : panne, ou nœud sans place libre.
fn not_opened(error: PersonSessionError) -> LoginRefusal {
    tracing::warn!(%error, "session SurrealDB de l'utilisateur refusée");
    match error {
        PersonSessionError::Full => LoginRefusal::Full,
        PersonSessionError::Refused(_)
        | PersonSessionError::Unavailable(_)
        | PersonSessionError::Timeout => LoginRefusal::Unavailable,
    }
}

/// Authentificateur des protocoles du courrier.
pub fn mail_authenticator(logins: &AppLogins) -> Arc<dyn MailAuthenticator> {
    Arc::new(GroupwareAuthenticator(logins.clone()))
}

/// Mots de passe d'application remis au courrier par le contrat `lyxal_mail::login`.
struct GroupwareAuthenticator(AppLogins);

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

/// Refus traduit ; une panne est écrite au journal.
fn refused(error: &AuthError, failure: &'static str) -> LoginRefusal {
    let refused = refusal(error);
    if refused == LoginRefusal::Unavailable {
        tracing::warn!(code = %error.code(), "{failure}");
    }
    refused
}

/// Vrai si la session porte au moins une des permissions exigées par le protocole.
fn permitted(login: &AppPasswordLogin, permissions: &[&str]) -> bool {
    login
        .session
        .permissions
        .iter()
        .any(|granted| permissions.contains(&granted.as_str()))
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
        // Mot de passe trop long : refusé avant tout essai
        let password = SecretString::new(text.to_string()).map_err(|_| LoginRefusal::Invalid)?;
        let mut session = self
            .0
            .open(
                AppPasswordAttempt {
                    username: attempt.credentials.authcid().to_string(),
                    password,
                    protocol,
                    client: ClientInfo {
                        ip: Some(attempt.client.to_string()),
                        user_agent: None,
                    },
                    client_name: attempt.client_name.clone(),
                    secure: true,
                },
                &[permission],
            )
            .await?;
        session.client().await?;
        Ok(Box::new(GroupwareUser(session)))
    }
}

/// Utilisateur d'une session de courrier.
struct GroupwareUser(UserSession);

#[async_trait]
impl MailUser for GroupwareUser {
    async fn store(&mut self) -> Result<MailStore, LoginRefusal> {
        Ok(MailStore::new(self.0.client().await?))
    }
}
