//! Consommateur des événements de `lyxal_auth` : `auth.verification.requested`,
//! `auth.recovery.requested`, `auth.invitation.created` (contrat décrit au `README.md`), et les
//! alertes de sécurité du double facteur (`auth.mfa.*`, `auth.passkey.clone_detected`,
//! `auth.password.changed`) et des mots de passe d'application (`auth.app_password.created`,
//! `auth.app_password.revoked` sauf révocation par le titulaire), sans secret, envoyées par le
//! parcours `auth_security_alert` ; et du rappel d'agenda `calendar.alarm.due`, envoyé par le
//! parcours `calendar_reminder`.
//!
//! Pour chaque événement : ouverture du secret sous le contexte du producteur (lié à
//! l'événement), rescellement sous le contexte de la file, puis `fn::notification_trigger`
//! idempotent par l'identifiant d'événement (livraison au moins une fois). Le destinataire est
//! un abonné créé ou mis à jour à la volée (décision B1) : `auth:<clé de l'identité>`, lié à son
//! compte, pour une personne qui en a un ; `email:<adresse>` pour une personne invitée sans
//! compte. Un secret illisible,
//! une charge utile invalide ou un parcours absent partent en lettre morte (`terminal: true`) ;
//! une base indisponible est rejouée (`terminal: false`).

use async_trait::async_trait;
use lyxal_crypto::KeyResolver;
use lyxal_event::{Event, Handler, HandlerContext, HandlerRegistry, LyxalEventError};
use lyxal_runtime::{EventConsumerModule, RuntimeError};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::error::{NotificationError, NotificationResult};
use crate::models::{
    MemberContactParams, NotificationDatetime, SubscriberInput, TriggerParams, TriggerTarget,
};
use crate::secret::SecretCodec;
use crate::store::NotificationStore;

/// Producteur des événements consommés.
pub const AUTH_PRODUCER: &str = "lyxal_auth";
/// Nom du handler (abonnements persistants).
pub const AUTH_HANDLER: &str = "notification.auth_messages";
/// Producteur des rappels d'agenda.
pub const CALENDAR_PRODUCER: &str = "lyxal_calendar";
/// Handler des rappels d'agenda.
pub const CALENDAR_HANDLER: &str = "notification.calendar_reminders";
/// Abonnement des rappels d'agenda : (nom, type d'événement).
pub const CALENDAR_SUBSCRIPTION: (&str, &str) =
    ("notification_calendar_alarm", CalendarAlarmDue::EVENT_TYPE);
/// Parcours des rappels d'agenda.
pub const CALENDAR_REMINDER_WORKFLOW: &str = "calendar_reminder";
/// Module consommateur.
pub const CONSUMER_MODULE: &str = "lyxal_notification";
/// Abonnements persistants : (nom, type d'événement).
pub const AUTH_SUBSCRIPTIONS: [(&str, &str); 11] = [
    (
        "notification_auth_verification",
        VerificationRequested::EVENT_TYPE,
    ),
    ("notification_auth_recovery", RecoveryRequested::EVENT_TYPE),
    (
        "notification_auth_invitation",
        InvitationCreated::EVENT_TYPE,
    ),
    ("notification_auth_mfa_enrolled", MfaEnrolled::EVENT_TYPE),
    ("notification_auth_mfa_removed", MfaRemoved::EVENT_TYPE),
    (
        "notification_auth_recovery_codes",
        RecoveryCodesGenerated::EVENT_TYPE,
    ),
    (
        "notification_auth_recovery_code_used",
        RecoveryCodeUsed::EVENT_TYPE,
    ),
    (
        "notification_auth_password_changed",
        PasswordChanged::EVENT_TYPE,
    ),
    (
        "notification_auth_passkey_clone",
        PasskeyCloneDetected::EVENT_TYPE,
    ),
    (
        "notification_auth_app_password_created",
        AppPasswordCreated::EVENT_TYPE,
    ),
    (
        "notification_auth_app_password_revoked",
        AppPasswordRevoked::EVENT_TYPE,
    ),
];

/// Parcours des alertes de sécurité.
pub const SECURITY_ALERT_WORKFLOW: &str = "auth_security_alert";

/// Champs communs des événements `auth.*` adressés à une personne.
#[derive(Clone, Serialize, Deserialize)]
pub struct AuthMessagePayload {
    /// Clé de l'organisation (absente pour l'installation).
    pub tenant: Option<String>,
    /// Identité concernée.
    pub identity_id: Option<String>,
    /// Adresse de destination.
    pub recipient_email: String,
    /// Langue (BCP 47).
    pub recipient_locale: Option<String>,
    /// Nom affiché.
    pub recipient_name: Option<String>,
    /// Fin de validité du code ou du lien (date ISO 8601).
    pub expires_at: String,
    /// Variables sensibles scellées (`enc:v2`).
    pub secret: String,
}

impl std::fmt::Debug for AuthMessagePayload {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthMessagePayload")
            .field("tenant", &self.tenant)
            .field("identity_id", &self.identity_id)
            .field("expires_at", &self.expires_at)
            .field("secret", &"[REDACTED]")
            .finish_non_exhaustive()
    }
}

/// `auth.verification.requested` : code ou lien de vérification d'adresse.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationRequested {
    /// Champs communs.
    #[serde(flatten)]
    pub message: AuthMessagePayload,
}

impl Event for VerificationRequested {
    const EVENT_TYPE: &'static str = "auth.verification.requested";
}

/// `auth.recovery.requested` : code ou lien de récupération de compte.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryRequested {
    /// Champs communs.
    #[serde(flatten)]
    pub message: AuthMessagePayload,
}

impl Event for RecoveryRequested {
    const EVENT_TYPE: &'static str = "auth.recovery.requested";
}

/// `auth.invitation.created` : lien d'acceptation d'une invitation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvitationCreated {
    /// Champs communs.
    #[serde(flatten)]
    pub message: AuthMessagePayload,
    /// Invitation.
    pub invitation_id: String,
    /// Organisation invitante.
    pub organization_name: String,
    /// Auteur de l'invitation.
    pub inviter_name: Option<String>,
}

impl Event for InvitationCreated {
    const EVENT_TYPE: &'static str = "auth.invitation.created";
}

/// Événement `auth.*` transformé en déclenchement.
pub trait AuthMessage: Event {
    /// Champs communs.
    fn message(&self) -> &AuthMessagePayload;
    /// Variables non sensibles du parcours.
    fn variables(&self) -> serde_json::Value;
}

impl AuthMessage for VerificationRequested {
    fn message(&self) -> &AuthMessagePayload {
        &self.message
    }
    fn variables(&self) -> serde_json::Value {
        compact(serde_json::json!({ "identity_id": self.message.identity_id }))
    }
}

impl AuthMessage for RecoveryRequested {
    fn message(&self) -> &AuthMessagePayload {
        &self.message
    }
    fn variables(&self) -> serde_json::Value {
        compact(serde_json::json!({ "identity_id": self.message.identity_id }))
    }
}

impl AuthMessage for InvitationCreated {
    fn message(&self) -> &AuthMessagePayload {
        &self.message
    }
    fn variables(&self) -> serde_json::Value {
        compact(serde_json::json!({
            "invitation_id": self.invitation_id,
            "organization_name": self.organization_name,
            "inviter_name": self.inviter_name
        }))
    }
}

/// Champs d'une alerte de sécurité (aucun secret) ; leur `Debug` ne montre ni l'adresse ni le
/// nom du destinataire.
#[derive(Clone, Serialize, Deserialize)]
pub struct SecurityAlertPayload {
    /// Identité concernée.
    pub identity_id: String,
    /// Adresse de destination.
    pub recipient_email: Option<String>,
    /// Langue (BCP 47).
    pub recipient_locale: Option<String>,
    /// Nom affiché.
    pub recipient_name: Option<String>,
    /// Méthode (`totp`, `passkey`, `all`).
    #[serde(default)]
    pub method: Option<String>,
    /// Nom de la passkey.
    #[serde(default)]
    pub label: Option<String>,
    /// Nom de l'appareil d'un mot de passe d'application.
    #[serde(default)]
    pub name: Option<String>,
    /// Motif (`owner`, `admin_reset` ; mots de passe d'application : `owner`, `admin`,
    /// `recovery`, `mfa_reset`, `membership_removed`).
    #[serde(default)]
    pub reason: Option<String>,
    /// Codes de secours restants.
    #[serde(default)]
    pub remaining: Option<i64>,
    /// Premier mot de passe (création du compte) : aucune alerte.
    #[serde(default)]
    pub first: Option<bool>,
}

impl std::fmt::Debug for SecurityAlertPayload {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecurityAlertPayload")
            .field("identity_id", &self.identity_id)
            .field(
                "recipient_email",
                &self.recipient_email.as_ref().map(|_| "[REDACTED]"),
            )
            .field("recipient_locale", &self.recipient_locale)
            .field(
                "recipient_name",
                &self.recipient_name.as_ref().map(|_| "[REDACTED]"),
            )
            .field("method", &self.method)
            .field("label", &self.label)
            .field("name", &self.name)
            .field("reason", &self.reason)
            .field("remaining", &self.remaining)
            .field("first", &self.first)
            .finish()
    }
}

/// Alerte de sécurité : nature transmise au gabarit (`payload.alert`).
pub trait SecurityAlert: Event {
    /// Nature (`mfa_enrolled`, `mfa_removed`, …).
    const ALERT: &'static str;
    /// Motif pour lequel aucune alerte n'est envoyée (action faite par le titulaire lui-même).
    const SILENT_REASON: Option<&'static str> = None;
    /// Champs de l'alerte.
    fn alert(&self) -> &SecurityAlertPayload;
}

macro_rules! security_alert {
    ($name:ident, $event:literal, $alert:literal, $doc:literal) => {
        security_alert!($name, $event, $alert, $doc, None);
    };
    ($name:ident, $event:literal, $alert:literal, $doc:literal, $silent:expr) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct $name {
            /// Champs de l'alerte.
            #[serde(flatten)]
            pub alert: SecurityAlertPayload,
        }

        impl Event for $name {
            const EVENT_TYPE: &'static str = $event;
        }

        impl SecurityAlert for $name {
            const ALERT: &'static str = $alert;
            const SILENT_REASON: Option<&'static str> = $silent;
            fn alert(&self) -> &SecurityAlertPayload {
                &self.alert
            }
        }
    };
}

security_alert!(
    MfaEnrolled,
    "auth.mfa.enrolled",
    "mfa_enrolled",
    "`auth.mfa.enrolled` : second facteur ajouté."
);
security_alert!(
    MfaRemoved,
    "auth.mfa.removed",
    "mfa_removed",
    "`auth.mfa.removed` : second facteur retiré (titulaire ou administrateur)."
);
security_alert!(
    RecoveryCodesGenerated,
    "auth.mfa.recovery_codes_generated",
    "recovery_codes_generated",
    "`auth.mfa.recovery_codes_generated` : nouveaux codes de secours."
);
security_alert!(
    RecoveryCodeUsed,
    "auth.mfa.recovery_code_used",
    "recovery_code_used",
    "`auth.mfa.recovery_code_used` : code de secours utilisé."
);
security_alert!(
    PasswordChanged,
    "auth.password.changed",
    "password_changed",
    "`auth.password.changed` : mot de passe changé."
);
security_alert!(
    PasskeyCloneDetected,
    "auth.passkey.clone_detected",
    "passkey_clone_detected",
    "`auth.passkey.clone_detected` : passkey possiblement clonée, refusée."
);
security_alert!(
    AppPasswordCreated,
    "auth.app_password.created",
    "app_password_created",
    "`auth.app_password.created` : mot de passe d'application créé."
);
security_alert!(
    AppPasswordRevoked,
    "auth.app_password.revoked",
    "app_password_revoked",
    "`auth.app_password.revoked` : mot de passe d'application révoqué (aucune alerte quand le titulaire l'a révoqué lui-même).",
    Some("owner")
);

/// Handler des alertes de sécurité : déclenchement idempotent du parcours
/// `auth_security_alert` (sans secret).
pub struct SecurityAlertHandler {
    store: NotificationStore,
}

impl SecurityAlertHandler {
    /// Handler sur le store de la session système de l'hôte.
    pub fn new(store: NotificationStore) -> Self {
        Self { store }
    }

    /// Déclenche l'alerte (idempotent par l'identifiant d'événement) ; rien pour le premier mot
    /// de passe d'un compte, pour une action du titulaire lui-même (`SILENT_REASON`) ni sans
    /// adresse de destination.
    pub async fn deliver<E: SecurityAlert>(
        &self,
        event: &E,
        event_id: &str,
    ) -> NotificationResult<()> {
        let alert = event.alert();
        let Some(email) = alert.recipient_email.as_deref() else {
            return Ok(());
        };
        if alert.first == Some(true) {
            return Ok(());
        }
        if E::SILENT_REASON.is_some() && alert.reason.as_deref() == E::SILENT_REASON {
            return Ok(());
        }
        self.store
            .trigger(TriggerParams {
                tenant: None,
                workflow_key: Some(SECURITY_ALERT_WORKFLOW.to_string()),
                trigger_event: None,
                idempotency_key: event_id.to_string(),
                event_id: Some(event_id.to_string()),
                to: TriggerTarget::Subscriber(auth_subscriber(
                    Some(&alert.identity_id),
                    email,
                    alert.recipient_locale.clone(),
                    alert.recipient_name.clone(),
                )),
                actor: None,
                exclude_actor: None,
                overrides: None,
                payload: compact(serde_json::json!({
                    "alert": E::ALERT,
                    "method": alert.method,
                    "label": alert.label.as_ref().or(alert.name.as_ref()),
                    "reason": alert.reason,
                    "remaining": alert.remaining
                })),
                secret: None,
                expires_at: None,
            })
            .await?;
        Ok(())
    }
}

#[async_trait]
impl<E: SecurityAlert> Handler<E> for SecurityAlertHandler {
    async fn handle(&self, event: E, ctx: &HandlerContext) -> Result<(), LyxalEventError> {
        let event_id = ctx.event_id.0.to_string();
        self.deliver(&event, &event_id)
            .await
            .map_err(|error| LyxalEventError::HandlerFailed {
                event_id: ctx.event_id.0,
                event_type: E::EVENT_TYPE.to_string(),
                error: format!("{} : {error}", error.code()),
                terminal: !error.is_retryable(),
            })
    }
}

/// Abonné d'un événement `auth.*` (décision B1) : `auth:<clé>` lié au compte quand l'identité est
/// connue, sinon `email:<adresse>` (personne invitée sans compte).
pub fn auth_subscriber(
    identity_id: Option<&str>,
    email: &str,
    locale: Option<String>,
    first_name: Option<String>,
) -> SubscriberInput {
    let identity = identity_id.and_then(|id| {
        id.strip_prefix("auth_identity:")
            .filter(|key| !key.is_empty() && !key.contains(':'))
    });
    SubscriberInput {
        subscriber_id: match identity {
            Some(key) => format!("auth:{key}"),
            None => format!("email:{}", email.trim().to_lowercase()),
        },
        email: Some(email.to_string()),
        locale,
        first_name,
        identity: identity.map(|key| format!("auth_identity:{key}")),
        ..SubscriberInput::default()
    }
}

/// Retire les valeurs absentes (`null` serait refusé par le schéma des variables).
fn compact(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            serde_json::Value::Object(map.into_iter().filter(|(_, v)| !v.is_null()).collect())
        }
        other => other,
    }
}

/// Handler commun aux événements `auth.*`.
pub struct AuthMessageHandler<R: KeyResolver> {
    store: NotificationStore,
    codec: SecretCodec<R>,
}

impl<R: KeyResolver> AuthMessageHandler<R> {
    /// Handler sur le store de la session système de l'hôte et le trousseau applicatif.
    pub fn new(store: NotificationStore, codec: SecretCodec<R>) -> Self {
        Self { store, codec }
    }

    /// Ouvre, rescelle et déclenche (idempotent par l'identifiant d'événement).
    pub async fn deliver<E: AuthMessage>(
        &self,
        event: &E,
        event_id: &str,
    ) -> NotificationResult<()> {
        let message = event.message();
        let tenant = message.tenant.as_deref();
        let opened = self.codec.open_event_secret(
            &message.secret,
            tenant,
            AUTH_PRODUCER,
            E::EVENT_TYPE,
            event_id,
        )?;
        let sealed = self.codec.seal_for_queue(&opened, tenant, event_id)?;
        drop(opened);
        let expires_at = NotificationDatetime::from_str(&message.expires_at)
            .map_err(|_| NotificationError::Secret("expires_at invalide".to_string()))?;
        self.store
            .trigger(TriggerParams {
                tenant: message
                    .tenant
                    .as_ref()
                    .map(|key| format!("auth_organization:{key}")),
                workflow_key: None,
                trigger_event: Some(E::EVENT_TYPE.to_string()),
                idempotency_key: event_id.to_string(),
                event_id: Some(event_id.to_string()),
                to: TriggerTarget::Subscriber(auth_subscriber(
                    message.identity_id.as_deref(),
                    &message.recipient_email,
                    message.recipient_locale.clone(),
                    message.recipient_name.clone(),
                )),
                actor: None,
                exclude_actor: None,
                overrides: None,
                payload: event.variables(),
                secret: Some(sealed),
                expires_at: Some(expires_at),
            })
            .await?;
        Ok(())
    }
}

#[async_trait]
impl<R, E> Handler<E> for AuthMessageHandler<R>
where
    R: KeyResolver + 'static,
    E: AuthMessage,
{
    async fn handle(&self, event: E, ctx: &HandlerContext) -> Result<(), LyxalEventError> {
        let event_id = ctx.event_id.0.to_string();
        self.deliver(&event, &event_id)
            .await
            .map_err(|error| LyxalEventError::HandlerFailed {
                event_id: ctx.event_id.0,
                event_type: E::EVENT_TYPE.to_string(),
                error: format!("{} : {error}", error.code()),
                terminal: !error.is_retryable(),
            })
    }
}

/// `calendar.alarm.due` : une alarme sonne pour une personne.
#[derive(Clone, Serialize, Deserialize)]
pub struct CalendarAlarmDue {
    /// Rappel : le même s'il est publié deux fois.
    pub alarm_id: String,
    /// Personne (`auth_identity:<clé>`).
    pub identity: String,
    /// Clé de l'organisation.
    pub tenant: String,
    /// Agenda.
    pub calendar_id: String,
    /// Événement ou tâche.
    pub object_id: String,
    /// Date de la série.
    pub occurrence: Option<String>,
    /// Instant de l'alarme.
    pub trigger_at: String,
    /// Début de l'événement.
    pub starts_at: Option<String>,
    /// Journée entière.
    pub all_day: bool,
    /// Fuseau de l'événement.
    pub timezone: Option<String>,
    /// Au-delà, le rappel n'est plus utile.
    pub expires_at: String,
    /// Titre et lieu scellés (`enc:v2`).
    pub secret: String,
}

impl std::fmt::Debug for CalendarAlarmDue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CalendarAlarmDue")
            .field("alarm_id", &self.alarm_id)
            .field("tenant", &self.tenant)
            .field("expires_at", &self.expires_at)
            .field("secret", &"[REDACTED]")
            .finish_non_exhaustive()
    }
}

impl Event for CalendarAlarmDue {
    const EVENT_TYPE: &'static str = "calendar.alarm.due";
}

/// Handler des rappels d'agenda : parcours `calendar_reminder` de la personne, une fois par
/// rappel et par personne.
pub struct CalendarReminderHandler<R: KeyResolver> {
    store: NotificationStore,
    codec: SecretCodec<R>,
}

impl<R: KeyResolver> CalendarReminderHandler<R> {
    /// Handler sur le store de la session système de l'hôte et le trousseau applicatif.
    pub fn new(store: NotificationStore, codec: SecretCodec<R>) -> Self {
        Self { store, codec }
    }

    /// Déclenche le parcours ; rien pour un rappel expiré ni pour une personne partie.
    pub async fn deliver(&self, due: &CalendarAlarmDue, event_id: &str) -> NotificationResult<()> {
        let expires_at = NotificationDatetime::from_str(&due.expires_at)
            .map_err(|_| NotificationError::Secret("expires_at invalide".to_string()))?;
        if expires_at <= NotificationDatetime::now() {
            return Ok(());
        }
        let organization = format!("auth_organization:{}", due.tenant);
        let params = MemberContactParams {
            tenant: organization.clone(),
            identity: due.identity.clone(),
        };
        let Some(contact) = self.store.member_contact(params).await?.contact else {
            return Ok(());
        };
        let tenant = Some(due.tenant.as_str());
        let event_type = CalendarAlarmDue::EVENT_TYPE;
        let opened = self.codec.open_event_secret(
            &due.secret,
            tenant,
            CALENDAR_PRODUCER,
            event_type,
            event_id,
        )?;
        let key = format!("calendar:{}:{}", due.alarm_id, contact.subscriber_id);
        let sealed = self.codec.seal_for_queue(&opened, tenant, &key)?;
        drop(opened);
        // Une journée est la même partout ; une heure se lit dans le fuseau de la personne
        let own = contact.timezone.clone().filter(|_| !due.all_day);
        let payload = serde_json::json!({
            "calendar_id": due.calendar_id,
            "object_id": due.object_id,
            "occurrence": due.occurrence,
            "starts_at": due.starts_at,
            "all_day": due.all_day,
            "timezone": own.or_else(|| due.timezone.clone()).unwrap_or_else(|| "UTC".to_string()),
        });
        self.store
            .trigger(TriggerParams {
                tenant: Some(organization),
                workflow_key: Some(CALENDAR_REMINDER_WORKFLOW.to_string()),
                trigger_event: None,
                idempotency_key: key,
                event_id: Some(event_id.to_string()),
                to: TriggerTarget::Subscriber(contact),
                actor: None,
                exclude_actor: None,
                overrides: None,
                payload: compact(payload),
                secret: Some(sealed),
                expires_at: Some(expires_at),
            })
            .await?;
        Ok(())
    }
}

#[async_trait]
impl<R: KeyResolver + 'static> Handler<CalendarAlarmDue> for CalendarReminderHandler<R> {
    async fn handle(
        &self,
        event: CalendarAlarmDue,
        ctx: &HandlerContext,
    ) -> Result<(), LyxalEventError> {
        let event_id = ctx.event_id.0.to_string();
        self.deliver(&event, &event_id)
            .await
            .map_err(|error| LyxalEventError::HandlerFailed {
                event_id: ctx.event_id.0,
                event_type: CalendarAlarmDue::EVENT_TYPE.to_string(),
                error: format!("{} : {error}", error.code()),
                terminal: !error.is_retryable(),
            })
    }
}

/// Consommateur des événements `auth.*` et des rappels d'agenda (enregistré par l'hôte quand la clé applicative est
/// configurée).
pub struct NotificationConsumer<R: KeyResolver> {
    store: NotificationStore,
    codec: SecretCodec<R>,
}

impl<R: KeyResolver> NotificationConsumer<R> {
    /// Consommateur sur le store de la session système de l'hôte et le trousseau applicatif.
    pub fn new(store: NotificationStore, codec: SecretCodec<R>) -> Self {
        Self { store, codec }
    }
}

impl<R: KeyResolver + 'static> EventConsumerModule for NotificationConsumer<R> {
    fn register_event_handlers(&self, registry: &mut HandlerRegistry) -> Result<(), RuntimeError> {
        let error = |e: LyxalEventError| RuntimeError::EventEngineError {
            message: e.to_string(),
        };
        registry
            .register::<VerificationRequested, _>(AuthMessageHandler::new(
                self.store.clone(),
                self.codec.clone(),
            ))
            .map_err(error)?;
        registry
            .register::<RecoveryRequested, _>(AuthMessageHandler::new(
                self.store.clone(),
                self.codec.clone(),
            ))
            .map_err(error)?;
        registry
            .register::<InvitationCreated, _>(AuthMessageHandler::new(
                self.store.clone(),
                self.codec.clone(),
            ))
            .map_err(error)?;
        let alerts = || SecurityAlertHandler::new(self.store.clone());
        registry
            .register::<MfaEnrolled, _>(alerts())
            .map_err(error)?;
        registry
            .register::<MfaRemoved, _>(alerts())
            .map_err(error)?;
        registry
            .register::<RecoveryCodesGenerated, _>(alerts())
            .map_err(error)?;
        registry
            .register::<RecoveryCodeUsed, _>(alerts())
            .map_err(error)?;
        registry
            .register::<PasswordChanged, _>(alerts())
            .map_err(error)?;
        registry
            .register::<PasskeyCloneDetected, _>(alerts())
            .map_err(error)?;
        registry
            .register::<AppPasswordCreated, _>(alerts())
            .map_err(error)?;
        registry
            .register::<AppPasswordRevoked, _>(alerts())
            .map_err(error)?;
        registry
            .register::<CalendarAlarmDue, _>(CalendarReminderHandler::new(
                self.store.clone(),
                self.codec.clone(),
            ))
            .map_err(error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_known_identity_is_the_auth_subscriber_otherwise_the_address() {
        let known = auth_subscriber(
            Some("auth_identity:abc"),
            "Claire@Exemple.fr",
            Some("fr".into()),
            Some("Claire".into()),
        );
        assert_eq!(known.subscriber_id, "auth:abc");
        assert_eq!(known.identity.as_deref(), Some("auth_identity:abc"));
        assert_eq!(known.email.as_deref(), Some("Claire@Exemple.fr"));
        let guest = auth_subscriber(None, " Invite@Exemple.fr ", None, None);
        assert_eq!(guest.subscriber_id, "email:invite@exemple.fr");
        assert_eq!(guest.identity, None);
        let malformed = auth_subscriber(Some("autre:x"), "a@exemple.fr", None, None);
        assert_eq!(malformed.subscriber_id, "email:a@exemple.fr");
    }
}
