// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture et synchronisation JMAP d'un compte (`fn::mail_account_scope`, `fn::mail_jmap_states`,
//! `fn::mail_jmap_mailboxes`, `fn::mail_email_get`, `fn::mail_email_changes`,
//! `fn::mail_thread_changes`, `fn::mail_mailbox_changes`, `fn::mail_email_query`,
//! `fn::mail_email_query_changes`).

// `Value` : nommé par le code dérivé des types aplatis (`flatten`)
use std::collections::HashMap;

use lyxal_surreal::{SurrealValue, ToSql, Value};

use super::content::ContentLocation;
use super::message::{MessageEnvelope, SearchNode};
use super::search::AccountTexts;
use super::types::{MailDatetime, MailRecordId, MailValue};

/// Paramètres de `fn::mail_jmap_mailboxes`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapMailboxesParams {
    /// Compte (`mail_account:<clé>` ; absent : celui de la session).
    pub account: Option<String>,
    /// Dossiers rendus au plus (1 à 10 000) ; au-delà : aucun.
    pub limit: i64,
}

/// Paramètres de `fn::mail_account_scope` et de `fn::mail_jmap_states`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AccountScopeParams {
    /// Compte (`mail_account:<clé>` ; absent : celui de la session).
    pub account: Option<String>,
}

/// Résultat de `fn::mail_account_scope`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccountScope {
    /// Compte contrôlé.
    pub account: MailRecordId,
    /// Organisation du compte.
    pub tenant: MailRecordId,
    /// Adresse principale.
    pub name: Option<String>,
    /// Taille d'un message au plus, en octets.
    pub max_message_bytes: i64,
    /// La personne a le droit d'envoyer (`mail.send`).
    pub may_send: bool,
    /// Compte désactivé ou en suppression : lu, jamais changé.
    pub read_only: bool,
    /// Limite de l'organisation, pour un compte sans limite propre.
    pub default_quota_bytes: Option<i64>,
    /// Limites des scripts Sieve.
    pub sieve: SieveBounds,
}

/// Limites des scripts Sieve d'un compte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct SieveBounds {
    /// Scripts au plus.
    pub max_scripts: i64,
    /// Taille d'un script au plus, en octets.
    pub max_script_bytes: i64,
    /// Redirections par message au plus.
    pub max_redirects: i64,
}

/// Paramètres de `fn::mail_change_states`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ChangeStatesParams {
    /// Comptes à relire, 500 au plus.
    pub accounts: Vec<MailRecordId>,
}

/// États des messages d'un compte (`mail_account.states`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, SurrealValue)]
pub struct MailStates {
    /// Dossiers, compteurs compris.
    pub mailbox: i64,
    /// Messages.
    pub email: i64,
    /// Fils.
    pub thread: i64,
    /// Messages remis.
    pub delivery: i64,
}

/// Numéros et volume d'un compte, reçus d'une requête `LIVE` ou relus. Une fiche supprimée peut
/// arriver sans ses champs.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AccountChange {
    /// Numéro de modification du compte.
    #[surreal(default)]
    pub modseq: Option<i64>,
    /// États JMAP de ses messages.
    #[surreal(default)]
    pub states: Option<MailStates>,
    /// Octets pris.
    #[surreal(default)]
    pub used_bytes: Option<i64>,
    /// Limite propre au compte.
    #[surreal(default)]
    pub quota_bytes: Option<i64>,
}

/// Numéros des autres objets d'un compte (`mail_object_state`).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct ObjectChange {
    /// Identités d'envoi.
    #[surreal(default)]
    pub identity: Option<i64>,
    /// Envois.
    #[surreal(default)]
    pub submission: Option<i64>,
    /// Réponse d'absence.
    #[surreal(default)]
    pub vacation: Option<i64>,
    /// Scripts Sieve.
    #[surreal(default)]
    pub sieve: Option<i64>,
}

/// Compte reçu d'une requête `LIVE`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccountChangeRow {
    /// Compte.
    pub id: MailRecordId,
    /// Ses numéros.
    #[surreal(flatten)]
    pub change: AccountChange,
}

/// Fiche des autres objets d'un compte.
#[derive(Debug, Clone, SurrealValue)]
pub struct ObjectChangeRow {
    /// Fiche, à la clé du compte.
    pub id: MailRecordId,
    /// Ses numéros.
    #[surreal(flatten)]
    pub change: ObjectChange,
}

impl ObjectChangeRow {
    /// Compte de la fiche.
    pub fn account(&self) -> MailRecordId {
        MailRecordId::new("mail_account", self.id.key.clone())
    }
}

/// Résultat de `fn::mail_change_states`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ChangeStates {
    /// Comptes trouvés.
    pub accounts: Vec<AccountStatesRow>,
    /// Leurs autres objets, pour ceux qui en ont.
    pub objects: Vec<ObjectChangeRow>,
    /// Limites de leurs organisations.
    pub limits: Vec<TenantLimit>,
}

/// Compte relu par `fn::mail_change_states`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccountStatesRow {
    /// Compte.
    pub id: MailRecordId,
    /// Organisation.
    pub tenant: MailRecordId,
    /// Ses numéros.
    #[surreal(flatten)]
    pub change: AccountChange,
}

/// Limite de volume d'une organisation, pour ses comptes sans limite propre.
#[derive(Debug, Clone, SurrealValue)]
pub struct TenantLimit {
    /// Organisation.
    pub tenant: MailRecordId,
    /// Octets ; `None` : aucune limite.
    pub quota_bytes: Option<i64>,
}

/// États d'un compte relu.
#[derive(Debug, Clone, Default)]
pub(crate) struct AccountRead {
    pub change: AccountChange,
    pub objects: Option<ObjectChange>,
    /// Limite de son organisation.
    pub default_quota: Option<i64>,
}

impl ChangeStates {
    /// États de chaque compte trouvé, par `mail_account:<clé>`.
    pub(crate) fn by_account(self) -> HashMap<String, AccountRead> {
        let limits: HashMap<_, _> = self
            .limits
            .into_iter()
            .map(|limit| (limit.tenant.to_sql(), limit.quota_bytes))
            .collect();
        let mut found: HashMap<_, _> = self
            .accounts
            .into_iter()
            .map(|row| {
                let read = AccountRead {
                    change: row.change,
                    objects: None,
                    default_quota: limits.get(&row.tenant.to_sql()).copied().flatten(),
                };
                (row.id.to_sql(), read)
            })
            .collect();
        for row in self.objects {
            if let Some(read) = found.get_mut(&row.account().to_sql()) {
                read.objects = Some(row.change);
            }
        }
        found
    }
}

/// États JMAP d'un compte : numéro de modification du dernier changement de chaque type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct JmapStates {
    /// Dossiers, compteurs compris (`Mailbox`).
    pub mailbox: i64,
    /// Messages (`Email`).
    pub email: i64,
    /// Fils (`Thread`).
    pub thread: i64,
    /// Messages remis (`EmailDelivery`).
    pub delivery: i64,
    /// Identités d'envoi (`Identity`).
    pub identity: i64,
    /// Envois (`EmailSubmission`).
    pub submission: i64,
    /// Réponse d'absence (`VacationResponse`).
    pub vacation: i64,
    /// Scripts Sieve (`SieveScript`).
    pub sieve: i64,
}

/// Point d'une synchronisation : tout est rendu jusqu'à `state`, et le client tenait `base`
/// quand il a commencé. Les deux nombres diffèrent seulement entre deux pages d'une même
/// synchronisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncPoint {
    /// Numéro jusqu'auquel tout est rendu (`since` de l'appel suivant).
    pub state: i64,
    /// État de départ du client, qui juge « créé » ou « modifié ».
    pub base: i64,
}

impl SyncPoint {
    /// Point d'un client à jour à l'état `state`.
    pub fn at(state: i64) -> Self {
        Self { state, base: state }
    }
}

/// Paramètres des fonctions `/changes`. Construits par
/// [`AccountGrant::changes`](crate::AccountGrant::changes).
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapChangesParams {
    /// Compte (`mail_account:<clé>` ; absent : celui de la session).
    pub account: Option<String>,
    /// Numéro jusqu'auquel tout est déjà rendu.
    pub since: i64,
    /// État de départ de la synchronisation (absent : `since`).
    pub base: Option<i64>,
    /// Changements au plus (500 par défaut, 5 000 au plus).
    pub limit: Option<i64>,
}

/// Changements de messages (identifiants `email_id`) ou de fils depuis un état. Les trois listes
/// n'ont aucun identifiant commun.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct JmapChanges {
    /// Créés ; un client peut en connaître déjà un (rendu par la page précédente, puis modifié).
    pub created: Vec<String>,
    /// Modifiés.
    pub updated: Vec<String>,
    /// Détruits ; un client peut ne pas les connaître.
    pub destroyed: Vec<String>,
    /// Numéro jusqu'auquel tout est rendu.
    pub state: i64,
    /// État de départ, à renvoyer avec `state` tant que `more` est vrai.
    pub base: i64,
    /// D'autres changements suivent.
    pub more: bool,
}

impl JmapChanges {
    /// Point de l'appel suivant.
    pub fn next(&self) -> SyncPoint {
        SyncPoint {
            state: self.state,
            base: self.base,
        }
    }
}

/// Changements de dossiers (clés de `mail_mailbox`) depuis un état.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct MailboxChanges {
    /// Changements.
    #[surreal(flatten)]
    pub changes: JmapChanges,
    /// Vrai si seuls les compteurs des dossiers modifiés ont changé (`updatedProperties`).
    pub counters_only: bool,
}

/// Dossier d'un compte vu par JMAP : les messages `\Deleted` ne sont pas comptés.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapMailbox {
    /// Dossier.
    pub id: MailRecordId,
    /// Nom, sans celui des parents.
    pub name: String,
    /// Dossier parent.
    pub parent: Option<MailRecordId>,
    /// Rôle.
    pub role: Option<String>,
    /// Rang d'affichage.
    pub sort_order: i64,
    /// Messages.
    pub visible_total: i64,
    /// Messages à lire.
    pub unread: i64,
    /// Fils.
    pub total_threads: i64,
    /// Fils à lire.
    pub unread_threads: i64,
    /// Dossier suivi.
    pub subscribed: bool,
}

/// Résultat de `fn::mail_jmap_mailboxes`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapMailboxes {
    /// Dossiers, par chemin.
    pub mailboxes: Vec<JmapMailbox>,
    /// Dossiers du compte.
    pub total: i64,
    /// Plus de dossiers que demandé : aucun n'est rendu.
    pub more: bool,
    /// État (`Mailbox`), lu avec eux.
    pub state: i64,
}

/// Ce que `fn::mail_email_get` lit en plus des propriétés courtes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum EmailPart {
    /// Enveloppe.
    Envelope,
    /// Structure MIME.
    Structure,
    /// Fichier chiffré à lire.
    Content,
}

/// Paramètres de `fn::mail_email_get`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct EmailGetParams {
    /// Compte (`mail_account:<clé>` ; absent : celui de la session).
    pub account: Option<String>,
    /// Messages (`email_id`), 500 au plus, sans doublon ; absent : tous.
    pub ids: Option<Vec<String>>,
    /// Lectures en plus.
    pub parts: Vec<EmailPart>,
    /// Texte des enveloppes, structures et mots-clés rendus au plus, en octets.
    pub max_bytes: i64,
}

/// Message rendu par `fn::mail_email_get`.
#[derive(Debug, Clone, SurrealValue)]
pub struct EmailRow {
    /// Identifiant JMAP.
    pub email_id: String,
    /// Fil.
    pub thread: String,
    /// Dossier.
    pub mailbox: MailRecordId,
    /// Contenu : ne change jamais.
    pub content: MailRecordId,
    /// Taille en clair, en octets.
    pub size: i64,
    /// Date de réception.
    pub received_at: MailDatetime,
    /// Date de l'en-tête `Date`.
    pub sent_at: Option<MailDatetime>,
    /// Décalage horaire de l'en-tête `Date`, en minutes.
    pub sent_offset: Option<i64>,
    /// Pièce jointe.
    pub has_attachment: bool,
    /// `\Seen`.
    pub seen: bool,
    /// `\Flagged`.
    pub flagged: bool,
    /// `\Answered`.
    pub answered: bool,
    /// `\Draft`.
    pub draft: bool,
    /// Mots-clés, en minuscules.
    pub keywords: Vec<String>,
    /// Enveloppe, si [`EmailPart::Envelope`] est demandé.
    pub envelope: Option<MessageEnvelope>,
    /// Structure MIME, si [`EmailPart::Structure`] est demandé.
    pub structure: Option<MailValue>,
    /// Fichier, si [`EmailPart::Content`] est demandé et que le contenu est stocké.
    pub file: Option<ContentLocation>,
}

/// Résultat de `fn::mail_email_get`.
#[derive(Debug, Clone, SurrealValue)]
pub struct EmailRows {
    /// Messages, dans l'ordre demandé.
    pub emails: Vec<EmailRow>,
    /// Inconnus, `\Deleted` ou d'un autre compte, sans distinction.
    pub missing: Vec<String>,
    /// Texte des messages rendus, en octets.
    pub bytes: i64,
    /// Messages suivants, dont le texte ne tenait pas : à redemander.
    pub unread: Vec<String>,
    /// Texte de ceux-là, en octets.
    pub unread_bytes: i64,
    /// Texte du premier d'entre eux.
    pub next_bytes: i64,
    /// Vrai, sans aucun message : le compte en a plus de 500 et aucun n'est nommé.
    pub more: bool,
    /// État (`Email`), lu avec eux.
    pub state: i64,
}

/// Paramètres de `fn::mail_email_query`. Construits par
/// [`AccountGrant::query`](crate::AccountGrant::query).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct EmailQueryParams {
    /// Compte (`mail_account:<clé>` ; absent : celui de la session).
    pub account: Option<String>,
    /// Programme de critères (absent : tous les messages).
    pub criteria: Option<Vec<SearchNode>>,
    /// Fenêtre prise dans ce dossier seulement (`mail_mailbox:<clé>`).
    pub mailbox: Option<String>,
    /// Suite d'une fenêtre : son `next`.
    pub after: Option<String>,
    /// Messages évalués au lieu d'une fenêtre : 1 000 clés de `mail_message` au plus.
    pub messages: Option<Vec<String>>,
    /// Ensembles des feuilles [`SearchNode::Text`] (exigés avec elles).
    pub texts: Option<AccountTexts>,
    /// Fiches parcourues au plus (500 par défaut, 5 000 au plus).
    pub limit: Option<i64>,
    /// Rendre les clés de tri.
    pub keys: bool,
}

/// Clés de tri d'un message.
#[derive(Clone, SurrealValue)]
pub struct EmailSortKeys {
    /// Date de l'en-tête, à défaut celle de réception.
    pub sent_at: MailDatetime,
    /// Taille en clair, en octets.
    pub size: i64,
    /// Nom ou adresse du premier expéditeur, en minuscules.
    pub from: String,
    /// Nom ou adresse du premier destinataire, en minuscules.
    pub to: String,
    /// Sujet de base.
    pub subject: String,
    /// `\Seen`.
    pub seen: bool,
    /// `\Answered`.
    pub answered: bool,
    /// `\Flagged`.
    pub flagged: bool,
    /// `\Draft`.
    pub draft: bool,
    /// Mots-clés, en minuscules.
    pub keywords: Vec<String>,
}

impl std::fmt::Debug for EmailSortKeys {
    /// Sans adresse ni sujet.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmailSortKeys").finish_non_exhaustive()
    }
}

/// Message d'une fenêtre de `fn::mail_email_query`.
#[derive(Debug, Clone, SurrealValue)]
pub struct FoundEmail {
    /// Clé de sa fiche `mail_message`.
    pub uid: String,
    /// Identifiant JMAP.
    pub id: String,
    /// Fil.
    pub thread: String,
    /// Date de réception.
    pub received_at: MailDatetime,
    /// Clés de tri, si elles sont demandées.
    pub keys: Option<EmailSortKeys>,
}

/// Résultat de `fn::mail_email_query`.
#[derive(Debug, Clone, SurrealValue)]
pub struct EmailQueryPage {
    /// Messages visibles de la fenêtre, du plus récent au plus ancien ; seuls ceux de `matched`
    /// satisfont les critères.
    pub rows: Vec<FoundEmail>,
    /// Clés de fiche qui satisfont les critères ; absent : toutes.
    pub matched: Option<Vec<String>>,
    /// Parmi elles, celles dont le texte reste à vérifier dans le message.
    pub unindexed: Vec<String>,
    /// `after` de la fenêtre suivante ; absent : plus rien.
    pub next: Option<String>,
    /// État (`Email`), lu avec la fenêtre.
    pub state: i64,
}

/// Paramètres de `fn::mail_email_query_changes`.
#[derive(Debug, Clone, SurrealValue)]
pub struct EmailQueryChangesParams {
    /// Compte (`mail_account:<clé>` ; absent : celui de la session).
    pub account: Option<String>,
    /// État (`Email`) de la requête d'origine.
    pub since: i64,
    /// Dossier de la requête (`mail_mailbox:<clé>` ; absent : tout le compte).
    pub mailbox: Option<String>,
    /// Changements au plus.
    pub max_changes: Option<i64>,
}

/// Message apparu dans les résultats d'une requête, et son rang par réception décroissante.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct RankedEmail {
    /// Identifiant JMAP.
    pub id: String,
    /// Rang, à partir de zéro.
    pub rank: i64,
}

/// Résultat de `fn::mail_email_query_changes`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct EmailQueryChanges {
    /// À retirer d'abord.
    pub removed: Vec<String>,
    /// À placer ensuite, par rang croissant.
    pub added: Vec<RankedEmail>,
    /// Nombre de résultats.
    pub total: i64,
    /// État courant.
    pub state: i64,
}
