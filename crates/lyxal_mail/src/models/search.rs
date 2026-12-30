// SPDX-License-Identifier: AGPL-3.0-only

//! Index plein texte (`fn::mail_search_*`, plan du lot 9, §3.6 et §8.2) : clés de recherche
//! scellées, écriture des jetons, réservation par le worker, échecs, contrôle du titulaire et
//! ensembles d'UID lus dans l'index. Aucun texte de message : des jetons opaques seulement.

use lyxal_surreal::SurrealValue;

use super::types::{MailDatetime, MailRecordId};

/// Paramètres de `fn::mail_search_key_get`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SearchKeyGetParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
}

/// Clé de recherche scellée d'un compte (`fn::mail_search_key_get`, `fn::mail_search_key_set`).
#[derive(Clone, SurrealValue)]
pub struct SearchKeyRecord {
    /// Enveloppe `enc:v2` de la clé HMAC, scellée par la clé « fichiers » de l'organisation.
    pub sealed: String,
    /// Clé « fichiers » qui la scelle.
    pub key_id: String,
    /// Création.
    pub created_at: MailDatetime,
    /// Posée par cet appel (`fn::mail_search_key_set` seulement).
    pub created: Option<bool>,
}

impl std::fmt::Debug for SearchKeyRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchKeyRecord")
            .field("key_id", &self.key_id)
            .field("sealed", &"[REDACTED]")
            .finish_non_exhaustive()
    }
}

/// Paramètres de `fn::mail_search_key_set`.
#[derive(Clone, SurrealValue)]
pub struct SearchKeySetParams {
    /// Compte.
    pub account: String,
    /// Enveloppe `enc:v2`.
    pub sealed: String,
    /// Clé « fichiers » nommée par l'enveloppe.
    pub key_id: String,
}

impl std::fmt::Debug for SearchKeySetParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchKeySetParams")
            .field("account", &self.account)
            .field("key_id", &self.key_id)
            .finish_non_exhaustive()
    }
}

/// Pièces jointes d'un contenu : lues, non lues, illisibles.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, SurrealValue)]
pub struct SearchExtracted {
    /// Lues.
    pub read: i64,
    /// Non lues.
    pub unread: i64,
    /// Illisibles.
    pub unreadable: i64,
}

/// Jetons d'un contenu (élément de `fn::mail_search_index_write`).
#[derive(Clone, SurrealValue)]
pub struct SearchIndexItem {
    /// Contenu (`mail_content:<clé>`).
    pub content: String,
    /// Version du découpage.
    pub version: i64,
    /// Jetons opaques séparés par une espace.
    pub terms: String,
    /// Texte tronqué par les bornes.
    pub truncated: bool,
    /// Pièces jointes.
    pub extracted: SearchExtracted,
}

impl std::fmt::Debug for SearchIndexItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchIndexItem")
            .field("content", &self.content)
            .field("version", &self.version)
            .field("terms", &self.terms.len())
            .finish_non_exhaustive()
    }
}

/// Paramètres de `fn::mail_search_index_write`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SearchIndexWriteParams {
    /// 1 à 32 contenus.
    pub items: Vec<SearchIndexItem>,
    /// Jeton de la réservation (absent : écriture à la remise).
    pub claim: Option<String>,
}

/// Élément écarté d'un lot du worker.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SearchSkipped {
    /// Contenu.
    pub content: MailRecordId,
    /// Raison (`MAIL_*`).
    pub code: String,
}

/// Résultat de `fn::mail_search_index_write`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SearchIndexWritten {
    /// Contenus écrits.
    pub written: i64,
    /// Contenus écartés.
    pub skipped: Vec<SearchSkipped>,
}

/// Paramètres de `fn::mail_search_pending`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SearchPendingParams {
    /// Version du découpage du worker.
    pub version: i64,
    /// Contenus au plus (32 par défaut, 1 à 500).
    pub limit: Option<i64>,
    /// Bail, en secondes (300 par défaut, 30 à 3 600).
    pub lease_seconds: Option<i64>,
}

/// Contenu réservé pour l'indexation.
#[derive(Debug, Clone, SurrealValue)]
pub struct PendingSearchContent {
    /// Contenu.
    pub content: MailRecordId,
    /// Organisation.
    pub tenant: MailRecordId,
    /// Compte.
    pub account: MailRecordId,
    /// Fiche du fichier (`lyxal_storage`).
    pub file: Option<MailRecordId>,
    /// Taille du message.
    pub size: i64,
    /// Protection du contenu.
    pub protection: String,
    /// Réservations comptées.
    pub attempts: i64,
}

/// Résultat de `fn::mail_search_pending`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SearchPending {
    /// Jeton de réservation (absent : rien à faire).
    pub claim: Option<String>,
    /// Fin du bail.
    pub locked_until: Option<MailDatetime>,
    /// Contenus réservés.
    pub items: Vec<PendingSearchContent>,
}

/// Échec de l'indexation d'un contenu (raison : mot court, sans donnée du message).
#[derive(Debug, Clone, SurrealValue)]
pub struct SearchFailure {
    /// Contenu.
    pub content: String,
    /// Raison (`unreadable`, `decrypt`, `timeout`…).
    pub reason: String,
}

/// Paramètres de `fn::mail_search_failed`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SearchFailedParams {
    /// 1 à 32 échecs.
    pub items: Vec<SearchFailure>,
    /// Jeton de la réservation.
    pub claim: Option<String>,
}

/// Résultat de `fn::mail_search_failed`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SearchFailedResult {
    /// Contenus notés.
    pub marked: i64,
    /// Contenus écartés.
    pub skipped: Vec<SearchSkipped>,
}

/// Paramètres de `fn::mail_search_reindex`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SearchReindexParams {
    /// Contenus indexés ou en échec sous une version plus basse que celle-ci.
    pub below_version: i64,
    /// Compte (`mail_account:<clé>`) ; absent : toute la base.
    pub account: Option<String>,
    /// Documents au plus remis à indexer (1 000 par défaut, 1 à 10 000).
    pub limit: Option<i64>,
}

/// Résultat de `fn::mail_search_reindex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct SearchReindexResult {
    /// Documents remis à indexer.
    pub marked: i64,
    /// Vrai : d'autres restent, rappeler.
    pub next: bool,
}

/// Feuille de texte de `fn::mail_search_text_resolve` : conjonction de groupes de jetons.
#[derive(Clone, SurrealValue)]
pub struct SearchLeaf {
    /// Groupes (1 à 32), chacun une disjonction de 1 à 16 jetons opaques.
    pub terms: Vec<Vec<String>>,
}

impl std::fmt::Debug for SearchLeaf {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchLeaf")
            .field("groups", &self.terms.len())
            .finish_non_exhaustive()
    }
}

/// Paramètres de `fn::mail_search_text_resolve` (session système de l'hôte).
#[derive(Debug, Clone, SurrealValue)]
pub struct SearchTextResolveParams {
    /// Dossier contrôlé par `fn::mail_mailbox_scope` ([`crate::MailboxGrant`]).
    pub mailbox: String,
    /// Compte du dossier.
    pub account: String,
    /// Feuilles (1 à 32).
    pub leaves: Vec<SearchLeaf>,
    /// Version du découpage des jetons.
    pub text_version: i64,
    /// Premier UID.
    pub uid_min: Option<i64>,
    /// Dernier UID.
    pub uid_max: Option<i64>,
}

/// Ensembles d'UID des feuilles de texte (`fn::mail_search_text_resolve`, paramètre `texts` de
/// `fn::mail_message_search`).
#[derive(Debug, Clone, Default, PartialEq, Eq, SurrealValue)]
pub struct SearchTexts {
    /// UID trouvés par chaque feuille, croissants.
    pub found: Vec<Vec<i64>>,
    /// UID dont le contenu n'est pas indexé à cette version, croissants.
    pub unindexed: Vec<i64>,
}

/// Paramètres de `fn::mail_search_account_resolve` (session système de l'hôte).
#[derive(Debug, Clone, SurrealValue)]
pub struct SearchAccountResolveParams {
    /// Compte contrôlé par `fn::mail_account_scope` ([`crate::AccountGrant`]).
    pub account: String,
    /// Feuilles (1 à 32).
    pub leaves: Vec<SearchLeaf>,
    /// Version du découpage des jetons.
    pub text_version: i64,
    /// Clés rendues au plus, tous ensembles réunis.
    pub max_keys: i64,
}

/// Résultat de `fn::mail_search_account_resolve`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccountResolution {
    /// Messages trouvés par chaque feuille.
    pub found: Vec<Vec<String>>,
    /// Messages dont le contenu n'est pas indexé à cette version.
    pub unindexed: Vec<String>,
    /// Vrai, sans aucune clé : `total` dépasse `max_keys`.
    pub more: bool,
    /// Clés trouvées, tous ensembles réunis.
    pub total: i64,
}

/// Ensembles de messages (clés de `mail_message`) des feuilles de texte d'un compte
/// (paramètre `texts` de `fn::mail_email_query`).
#[derive(Debug, Clone, Default, PartialEq, Eq, SurrealValue)]
pub struct AccountTexts {
    /// Messages trouvés par chaque feuille.
    pub found: Vec<Vec<String>>,
    /// Messages dont le contenu n'est pas indexé à cette version.
    pub unindexed: Vec<String>,
}
