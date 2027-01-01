// SPDX-License-Identifier: AGPL-3.0-only

//! Abonnements aux notifications, application fermée (`fn::mail_push_*`, RFC 8620 §7.2).

use surrealdb::types::{Object, SurrealValue, Value};

use super::types::{MailDatetime, MailRecordId, MailValue};

/// Abonnements d'une connexion : ceux que son mot de passe d'application a créés.
#[derive(Debug, Clone, SurrealValue)]
pub struct PushSubscriptionListParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// Mot de passe d'application (`auth_app_password:<clé>`).
    pub app_password: String,
}

/// Abonnement, sans adresse ni clés.
#[derive(Clone, SurrealValue)]
pub struct PushSubscriptionRow {
    /// Clé de la fiche.
    pub id: String,
    /// Appareil et logiciel, d'après le logiciel.
    pub device_client_id: String,
    /// Types voulus ; absent : tous.
    pub types: Option<Vec<String>>,
    /// Expiration.
    pub expires: MailDatetime,
    /// Code, seulement si le logiciel l'a renvoyé.
    pub code: Option<String>,
}

impl std::fmt::Debug for PushSubscriptionRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PushSubscriptionRow")
            .finish_non_exhaustive()
    }
}

/// Résultat de `fn::mail_push_subscription_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PushSubscriptionRows {
    /// Abonnements.
    pub subscriptions: Vec<PushSubscriptionRow>,
}

/// Paramètres de `fn::mail_push_subscription_create`.
#[derive(Clone, SurrealValue)]
pub struct PushSubscriptionCreateParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// Mot de passe d'application (`auth_app_password:<clé>`).
    pub app_password: String,
    /// Clé de la fiche, tirée au sort par l'appelant : l'enveloppe est scellée pour elle.
    pub id: String,
    /// Appareil et logiciel, d'après le logiciel.
    pub device_client_id: String,
    /// Types voulus ; absent : tous.
    pub types: Option<Vec<String>>,
    /// Adresse et clés, scellées.
    pub target: String,
    /// Clé publique VAPID donnée au logiciel.
    pub vapid_key: String,
    /// Sa version.
    pub vapid_version: i64,
    /// Code que l'appelant envoie, une seule fois.
    pub code: String,
    /// Expiration demandée ; absente : 7 jours.
    pub expires: Option<MailDatetime>,
}

impl std::fmt::Debug for PushSubscriptionCreateParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PushSubscriptionCreateParams")
            .finish_non_exhaustive()
    }
}

/// Abonnement créé.
#[derive(Debug, Clone, SurrealValue)]
pub struct PushSubscriptionCreated {
    /// Clé de la fiche.
    pub id: String,
    /// Expiration retenue.
    pub expires: MailDatetime,
}

/// Paramètres de `fn::mail_push_subscription_update`.
#[derive(Clone)]
pub struct PushSubscriptionUpdateParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// Mot de passe d'application (`auth_app_password:<clé>`).
    pub app_password: String,
    /// Clé de la fiche.
    pub id: String,
    /// Code renvoyé par le logiciel.
    pub code: Option<String>,
    /// Expiration : absente, inchangée ; `Some(None)`, 7 jours.
    pub expires: Option<Option<MailDatetime>>,
    /// Types : absents, inchangés ; `Some(None)`, tous.
    pub types: Option<Option<Vec<String>>>,
}

impl PushSubscriptionUpdateParams {
    /// Objet remis à la fonction : une clé absente y veut dire « inchangé », `NULL` « défaut ».
    pub(crate) fn into_params(self) -> MailValue {
        fn or_null<T: SurrealValue>(value: Option<T>) -> Value {
            value.map_or(Value::Null, SurrealValue::into_value)
        }
        let mut params = Object::new();
        params.insert("account", self.account);
        params.insert("app_password", self.app_password);
        params.insert("id", self.id);
        if let Some(code) = self.code {
            params.insert("code", code);
        }
        if let Some(expires) = self.expires {
            params.insert("expires", or_null(expires));
        }
        if let Some(types) = self.types {
            params.insert("types", or_null(types));
        }
        Value::Object(params)
    }
}

/// Résultat de `fn::mail_push_subscription_update`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PushSubscriptionUpdated {
    /// Expiration retenue.
    pub expires: MailDatetime,
    /// Code renvoyé, maintenant ou avant.
    pub verified: bool,
}

/// Paramètres de `fn::mail_push_subscription_delete`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PushSubscriptionRefParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// Mot de passe d'application (`auth_app_password:<clé>`).
    pub app_password: String,
    /// Clé de la fiche.
    pub id: String,
}

/// Paramètres de `fn::mail_push_sweep`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PushSweepParams {
    /// Suite : `next` de la page d'avant.
    pub after: Option<String>,
    /// Types servis par le nœud.
    pub served: Vec<String>,
    /// Abonnements lus au plus (1 000).
    pub limit: i64,
}

/// Page d'un balayage.
#[derive(Debug, Clone, SurrealValue)]
pub struct PushSweepPage {
    /// Comptes qui ont un abonnement vérifié.
    pub accounts: Vec<MailRecordId>,
    /// Parmi eux, ceux qui ont un envoi à faire.
    pub ready: Vec<MailRecordId>,
    /// Suite ; absente : fini.
    pub next: Option<String>,
}

/// Paramètres de `fn::mail_push_claim`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PushClaimParams {
    /// Comptes (100 au plus).
    pub accounts: Vec<MailRecordId>,
    /// Types servis par le nœud.
    pub served: Vec<String>,
    /// Clé publique VAPID du nœud.
    pub vapid_key: String,
    /// Sa version.
    pub vapid_version: i64,
    /// Envois réservés au plus.
    pub limit: i64,
}

/// Numéros d'un compte, par type JMAP.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
#[surreal(rename_all = "PascalCase")]
pub struct PushNumbers {
    /// Dossiers.
    pub mailbox: i64,
    /// Messages.
    pub email: i64,
    /// Fils.
    pub thread: i64,
    /// Messages remis.
    pub email_delivery: i64,
    /// Identités.
    pub identity: i64,
    /// Envois.
    pub email_submission: i64,
    /// Absence.
    pub vacation_response: i64,
    /// Scripts.
    pub sieve_script: i64,
    /// Octets pris, puis limite (-1 : aucune).
    pub quota: Vec<i64>,
}

/// Envoi réservé.
#[derive(Clone, SurrealValue)]
pub struct ClaimedPush {
    /// Clé de l'abonnement.
    pub id: String,
    /// Compte.
    pub account: MailRecordId,
    /// Organisation (contexte de l'enveloppe).
    pub tenant: MailRecordId,
    /// Rang de la réservation, à rendre avec l'issue.
    pub generation: i64,
    /// Adresse et clés, scellées.
    pub target: String,
    /// Types voulus ; absent : tous.
    pub types: Option<Vec<String>>,
    /// Numéros connus de l'appareil.
    pub sent: PushNumbers,
    /// Numéros du moment.
    pub now: PushNumbers,
}

impl std::fmt::Debug for ClaimedPush {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClaimedPush").finish_non_exhaustive()
    }
}

/// Compte dont un envoi attend.
#[derive(Debug, Clone, SurrealValue)]
pub struct LaterPush {
    /// Compte.
    pub account: MailRecordId,
    /// Millisecondes avant le prochain envoi possible.
    pub wait: i64,
}

/// Résultat de `fn::mail_push_claim`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PushClaim {
    /// Envois réservés pour deux minutes.
    pub claimed: Vec<ClaimedPush>,
    /// Comptes à reprendre.
    pub later: Vec<LaterPush>,
    /// Abonnements détruits : mot de passe ou clé VAPID qui ne valent plus.
    pub removed: i64,
    /// La clé VAPID du nœud a été remplacée.
    pub stale_key: bool,
}

/// Paramètres de `fn::mail_push_record`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PushRecordParams {
    /// Clé de l'abonnement.
    pub id: String,
    /// Réservation.
    pub generation: i64,
    /// `sent`, `retry`, `refused`, `unknown` ou `gone`.
    pub outcome: String,
    /// Numéros annoncés, avec `sent`.
    pub sent: Option<PushNumbers>,
    /// Attente demandée par le service, en secondes.
    pub retry_after: Option<i64>,
}

/// Résultat de `fn::mail_push_record`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct PushRecorded {
    /// Abonnement détruit.
    pub removed: bool,
}

/// Paramètres de `fn::mail_push_revoke`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PushRevokeParams {
    /// Mot de passe d'application révoqué (`auth_app_password:<clé>`).
    pub app_password: String,
}

/// Résultat de `fn::mail_push_revoke`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct PushRevoked {
    /// Abonnements détruits.
    pub removed: i64,
}

/// Résultat de `fn::mail_push_purge`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct PushPurged {
    /// Abonnements expirés ou jamais prouvés, retirés.
    pub purged: i64,
}
