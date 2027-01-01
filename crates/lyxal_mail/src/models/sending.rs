// SPDX-License-Identifier: AGPL-3.0-only

//! Identités et envois JMAP d'un compte (`fn::mail_identity_*`, `fn::mail_jmap_submission_*`,
//! sous-lot 12f).

use lyxal_surreal::SurrealValue;

use super::submission::{DsnNotify, RecipientState};
use super::types::{MailDatetime, MailRecordId, MailValue};

/// Adresse affichée d'une identité (réponse, copie cachée).
#[derive(Clone, PartialEq, Eq, SurrealValue)]
pub struct IdentityAddress {
    /// Nom.
    pub name: Option<String>,
    /// Adresse.
    pub email: String,
}

impl std::fmt::Debug for IdentityAddress {
    /// Sans nom ni adresse.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IdentityAddress").finish_non_exhaustive()
    }
}

/// Paramètres de `fn::mail_identity_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct IdentityListParams {
    /// Compte (`mail_account:<clé>` ; absent : celui de la session).
    pub account: Option<String>,
    /// Clés demandées (1 à 500 ; absent : toutes).
    pub identities: Option<Vec<String>>,
    /// Place des identités rendues au plus ; au-delà : aucune.
    pub max_bytes: i64,
}

/// Identité d'envoi.
#[derive(Clone, SurrealValue)]
pub struct IdentityRow {
    /// Clé.
    pub id: String,
    /// Adresse d'envoi.
    pub address: String,
    /// Nom affiché.
    pub name: String,
    /// Adresses de réponse.
    pub reply_to: Vec<IdentityAddress>,
    /// Copies cachées proposées.
    pub bcc: Vec<IdentityAddress>,
    /// Signature en texte.
    pub text_signature: String,
    /// Signature en HTML.
    pub html_signature: String,
    /// Identité tenue par le serveur : elle ne se détruit pas.
    pub automatic: bool,
}

impl std::fmt::Debug for IdentityRow {
    /// Sans adresse, nom ni signature.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IdentityRow")
            .field("id", &self.id)
            .field("automatic", &self.automatic)
            .finish_non_exhaustive()
    }
}

/// Résultat de `fn::mail_identity_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct IdentityRows {
    /// Identités.
    pub identities: Vec<IdentityRow>,
    /// Place des identités du compte : signatures, et 1 Kio par identité et par adresse.
    pub bytes: i64,
    /// Place au-delà de celle demandée : aucune identité n'est rendue.
    pub more: bool,
    /// Clés inconnues dans ce compte.
    pub missing: Vec<String>,
    /// État (`Identity`), lu avec elles.
    pub state: i64,
}

/// Paramètres de `fn::mail_identity_create`.
#[derive(Clone, SurrealValue)]
pub struct IdentityCreateParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// État exigé.
    pub if_state: Option<i64>,
    /// Adresse d'envoi.
    pub address: String,
    /// Nom affiché.
    pub name: Option<String>,
    /// Adresses de réponse.
    pub reply_to: Option<Vec<IdentityAddress>>,
    /// Copies cachées proposées.
    pub bcc: Option<Vec<IdentityAddress>>,
    /// Signature en texte.
    pub text_signature: Option<String>,
    /// Signature en HTML.
    pub html_signature: Option<String>,
}

/// Paramètres de `fn::mail_identity_update` : un champ absent est gardé, une liste vide efface.
#[derive(Clone, SurrealValue)]
pub struct IdentityUpdateParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// État exigé.
    pub if_state: Option<i64>,
    /// Identité (clé).
    pub identity: String,
    /// Nom affiché.
    pub name: Option<String>,
    /// Adresses de réponse.
    pub reply_to: Option<Vec<IdentityAddress>>,
    /// Copies cachées proposées.
    pub bcc: Option<Vec<IdentityAddress>>,
    /// Signature en texte.
    pub text_signature: Option<String>,
    /// Signature en HTML.
    pub html_signature: Option<String>,
}

/// Paramètres de `fn::mail_identity_delete`.
#[derive(Debug, Clone, SurrealValue)]
pub struct IdentityDeleteParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// État exigé.
    pub if_state: Option<i64>,
    /// Identité (clé).
    pub identity: String,
}

/// Identité créée ou modifiée.
#[derive(Debug, Clone, SurrealValue)]
pub struct IdentityWritten {
    /// Identité après l'écriture.
    pub identity: IdentityRow,
    /// État avant l'écriture.
    pub old_state: i64,
    /// État après.
    pub new_state: i64,
}

/// Identité ou envoi retiré.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SendingDestroyed {
    /// Retiré.
    pub destroyed: bool,
    /// État avant l'écriture.
    pub old_state: i64,
    /// État après.
    pub new_state: i64,
}

/// État d'annulation d'un envoi (`undoStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum SubmissionUndo {
    /// Peut être annulé.
    Pending,
    /// Trop tard.
    Final,
    /// Annulé.
    Canceled,
}

/// Paramètres de `fn::mail_jmap_submission_list` et `_recipients`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapSubmissionListParams {
    /// Compte (`mail_account:<clé>` ; absent : celui de la session).
    pub account: Option<String>,
    /// Envois (`mail_submission:<clé>`, 1 à 500 ; absent : tous, jusqu'à `limit`).
    pub submissions: Option<Vec<String>>,
    /// Envois rendus au plus (501 au plus).
    pub limit: Option<i64>,
}

/// Envoi JMAP, sans ses destinataires.
#[derive(Clone, SurrealValue)]
pub struct JmapSubmission {
    /// Envoi.
    pub id: MailRecordId,
    /// Message envoyé.
    pub email_id: String,
    /// Son fil au moment de l'envoi.
    pub thread: String,
    /// Identité (clé).
    pub sender_identity: String,
    /// Adresse de retour ; vide : expéditeur vide.
    pub sender: String,
    /// Paramètres de l'adresse de retour, tels que demandés.
    pub parameters: Option<MailValue>,
    /// Départ demandé.
    pub send_at: MailDatetime,
    /// Annulation.
    pub undo: SubmissionUndo,
    /// Destinataires.
    pub recipient_count: i64,
}

impl std::fmt::Debug for JmapSubmission {
    /// Sans adresse.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JmapSubmission")
            .field("id", &self.id)
            .field("undo", &self.undo)
            .finish_non_exhaustive()
    }
}

/// Résultat de `fn::mail_jmap_submission_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapSubmissions {
    /// Envois.
    pub submissions: Vec<JmapSubmission>,
    /// État (`EmailSubmission`), lu avec eux.
    pub state: i64,
}

/// Paramètres de `fn::mail_jmap_submission_recipients`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapRecipientsParams {
    /// Compte (`mail_account:<clé>` ; absent : celui de la session).
    pub account: Option<String>,
    /// Envois (`mail_submission:<clé>`), 5 000 destinataires au plus en tout.
    pub submissions: Vec<String>,
}

/// Destinataire d'un envoi JMAP et son dernier résultat.
#[derive(Clone, SurrealValue)]
pub struct JmapRecipient {
    /// Adresse.
    pub address: String,
    /// Avis demandés.
    pub notify: Option<Vec<DsnNotify>>,
    /// Destinataire d'origine.
    pub orcpt: Option<String>,
    /// État.
    pub state: RecipientState,
    /// Code de la réponse.
    pub code: Option<i64>,
    /// Code étendu.
    pub enhanced: Option<String>,
    /// Texte de la réponse, assaini.
    pub text: Option<String>,
}

impl std::fmt::Debug for JmapRecipient {
    /// Sans adresse ni texte.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JmapRecipient")
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

/// Destinataires d'un envoi.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapRecipients {
    /// Envoi.
    pub id: MailRecordId,
    /// Destinataires, dans l'ordre du dépôt.
    pub recipients: Vec<JmapRecipient>,
}

/// Résultat de `fn::mail_jmap_submission_recipients`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapRecipientsPage {
    /// Envois trouvés.
    pub submissions: Vec<JmapRecipients>,
}

/// Critères et clés de tri d'un envoi.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapSubmissionKeys {
    /// Envoi (clé).
    pub id: String,
    /// Message envoyé.
    pub email_id: String,
    /// Fil.
    pub thread: String,
    /// Identité (clé).
    pub sender_identity: String,
    /// Départ demandé.
    pub send_at: MailDatetime,
    /// Annulation.
    pub undo: SubmissionUndo,
}

/// Résultat de `fn::mail_jmap_submission_query`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapSubmissionQuery {
    /// Envois du compte.
    pub submissions: Vec<JmapSubmissionKeys>,
    /// État (`EmailSubmission`), lu avec eux.
    pub state: i64,
}

/// Paramètres de `fn::mail_jmap_submission_delete`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapSubmissionDeleteParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// État exigé.
    pub if_state: Option<i64>,
    /// Envoi (`mail_submission:<clé>`).
    pub submission: String,
}
