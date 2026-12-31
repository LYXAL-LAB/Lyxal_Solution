// SPDX-License-Identifier: AGPL-3.0-only

//! Filtres Sieve (`fn::mail_sieve_*`, lot 10) : scripts du titulaire (écriture, lecture, liste,
//! place, activation, renommage, suppression), préparation de l'exécution par la remise,
//! identifiants déjà vus, script qui ne compile plus, comptes qui redirigent (administrateur).
//! Le texte d'un script est compilé en Rust (`lyxal_mail_proto::sieve`) avant son écriture ; la
//! base garde le texte et le résumé de la compilation.

use lyxal_surreal::SurrealValue;

use super::types::{MailDatetime, MailRecordId};

/// Résumé de la compilation d'un script, gardé avec son texte : extensions exigées et actions
/// qui comptent pour l'administration et les limites d'envoi.
#[derive(Debug, Clone, PartialEq, Eq, Default, SurrealValue)]
pub struct SieveSummary {
    /// Extensions de `require` (64 au plus).
    pub requires: Vec<String>,
    /// Le script peut rediriger (`redirect`).
    pub redirect: bool,
    /// Une adresse de redirection est tirée d'une variable (cible inconnue avant l'exécution).
    pub redirect_dynamic: bool,
    /// Le script peut répondre en absence (`vacation`).
    pub vacation: bool,
    /// Le script peut refuser un message (`reject`, `ereject`).
    pub reject: bool,
    /// Le script modifie des en-têtes (`addheader`, `deleteheader`).
    pub editheader: bool,
    /// Le script inclut d'autres scripts (`include`).
    pub include: bool,
}

/// Paramètres de `fn::mail_sieve_script_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SieveScriptListParams {
    /// Compte (`mail_account:<clé>`) ; absent : celui de la session.
    pub account: Option<String>,
    /// Scripts au plus (32 par défaut, 256 au plus).
    pub limit: Option<i64>,
}

/// Script d'une liste, sans son texte.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SieveScriptItem {
    /// Script.
    pub script: MailRecordId,
    /// Nom.
    pub name: String,
    /// Script actif du compte.
    pub active: bool,
    /// Taille du texte, en octets.
    pub size: i64,
    /// Version du texte.
    pub version: i64,
    /// Le texte ne compile plus (noté par la remise).
    pub broken: bool,
    /// Dernière modification.
    pub updated_at: MailDatetime,
}

/// Résultat de `fn::mail_sieve_script_list` : scripts par nom, sans la casse.
#[derive(Debug, Clone, SurrealValue)]
pub struct SieveScriptPage {
    /// Scripts.
    pub items: Vec<SieveScriptItem>,
    /// D'autres scripts suivent.
    pub has_more: bool,
}

/// Paramètres de `fn::mail_sieve_script_get` : un script, ou un nom (dans un compte).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SieveScriptGetParams {
    /// Script (`mail_sieve_script:<clé>`).
    pub script: Option<String>,
    /// Compte du nom (absent : celui de la session) ; jamais avec `script`.
    pub account: Option<String>,
    /// Nom, sans la casse.
    pub name: Option<String>,
}

/// Résultat de `fn::mail_sieve_script_get` : script avec son texte.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SieveScript {
    /// Script.
    pub script: MailRecordId,
    /// Nom.
    pub name: String,
    /// Texte.
    pub content: String,
    /// Script actif du compte.
    pub active: bool,
    /// Taille du texte, en octets.
    pub size: i64,
    /// Version du texte.
    pub version: i64,
    /// Résumé de la compilation.
    pub summary: SieveSummary,
    /// Le texte ne compile plus.
    pub broken: bool,
}

/// Paramètres de `fn::mail_sieve_script_put` : texte compilé par Rust et son résumé.
#[derive(Debug, Clone, SurrealValue)]
pub struct SieveScriptPutParams {
    /// Compte (absent : celui de la session).
    pub account: Option<String>,
    /// Nom (1 à 128 caractères, sans caractère de contrôle).
    pub name: String,
    /// Texte.
    pub content: String,
    /// Résumé de la compilation.
    pub summary: SieveSummary,
    /// Version attendue du script de même nom (écriture conditionnelle).
    pub version: Option<i64>,
}

/// Résultat de `fn::mail_sieve_script_put`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SieveScriptWritten {
    /// Script écrit.
    pub script: MailRecordId,
    /// Script créé (faux : texte du script de même nom remplacé).
    pub created: bool,
    /// Version du texte écrit.
    pub version: i64,
}

/// Paramètres de `fn::mail_sieve_script_space` (`HAVESPACE` de ManageSieve).
#[derive(Debug, Clone, SurrealValue)]
pub struct SieveSpaceParams {
    /// Compte (absent : celui de la session).
    pub account: Option<String>,
    /// Nom du script (le script de même nom est remplacé).
    pub name: String,
    /// Taille du texte, en octets.
    pub size: i64,
}

/// Résultat de `fn::mail_sieve_script_space`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SieveSpace {
    /// Le script tient dans les limites.
    pub allowed: bool,
    /// Limite dépassée (`MAIL_SIEVE_SCRIPT_LIMIT`, `MAIL_SIEVE_SCRIPT_TOO_LARGE`,
    /// `MAIL_SIEVE_SPACE_EXCEEDED`).
    pub code: Option<String>,
}

/// Paramètres de `fn::mail_sieve_script_activate`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SieveActivateParams {
    /// Compte (absent : celui du script, sinon de la session).
    pub account: Option<String>,
    /// Script à activer (exclusif de `name`) ; absents tous deux : le script actif est
    /// désactivé.
    pub script: Option<String>,
    /// Nom du script à activer, sans la casse, dans le compte (`SETACTIVE` de ManageSieve :
    /// un seul appel, sans lecture du texte).
    pub name: Option<String>,
}

/// Résultat de `fn::mail_sieve_script_activate`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SieveActivated {
    /// Script actif (absent : aucun).
    pub active: Option<MailRecordId>,
    /// Ancien script actif.
    pub previous: Option<MailRecordId>,
}

/// Paramètres de `fn::mail_sieve_script_rename`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SieveRenameParams {
    /// Script.
    pub script: String,
    /// Nouveau nom.
    pub name: String,
}

/// Résultat de `fn::mail_sieve_script_rename`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SieveRenamed {
    /// Script.
    pub script: MailRecordId,
    /// Nouveau nom.
    pub name: String,
}

/// Paramètres de `fn::mail_sieve_script_delete`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SieveScriptRefParams {
    /// Script.
    pub script: String,
}

/// Résultat de `fn::mail_sieve_script_delete`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SieveScriptDeleted {
    /// Script supprimé.
    pub script: MailRecordId,
}

/// Paramètres de `fn::mail_sieve_prepare` (remise, compte de service).
#[derive(Debug, Clone, SurrealValue)]
pub struct SievePrepareParams {
    /// Compte destinataire.
    pub account: String,
    /// Script actif rendu par la résolution.
    pub script: String,
    /// Version du texte dans le cache du nœud.
    pub version: i64,
    /// Texte demandé (faux : le nœud l'a ; rendu tout de même si la version a changé).
    pub content: Option<bool>,
    /// Dossiers du compte demandés.
    pub mailboxes: Option<bool>,
}

/// Dossier d'un compte pour l'exécution d'un script.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SieveMailbox {
    /// Dossier.
    pub id: MailRecordId,
    /// Chemin.
    pub path: String,
    /// Rôle SPECIAL-USE.
    pub role: Option<String>,
}

/// Résultat de `fn::mail_sieve_prepare`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SievePrepared {
    /// Script.
    pub script: MailRecordId,
    /// Version la plus récente du texte.
    pub version: i64,
    /// Le texte ne compile plus.
    pub broken: bool,
    /// Texte (demandé, ou version changée).
    pub content: Option<String>,
    /// Adresses actives du compte, puis alias actifs qui le désignent.
    pub addresses: Vec<String>,
    /// Séparateur de sous-adresse du domaine de l'adresse principale.
    pub separator: Option<String>,
    /// Dossiers du compte (si demandés).
    pub mailboxes: Option<Vec<SieveMailbox>>,
}

/// Paramètres de `fn::mail_sieve_seen_claim`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SieveSeenClaimParams {
    /// Compte.
    pub account: String,
    /// Empreinte de la remise (64 chiffres hexadécimaux) qui réserve l'identifiant.
    pub delivery_key: String,
    /// Empreinte de l'identifiant (32 chiffres hexadécimaux).
    pub hash: String,
    /// Échéance de la période (31 jours au plus) ; réservation de 15 minutes au plus, échéance
    /// posée par l'inscription de la remise.
    pub expires_at: MailDatetime,
}

/// Résultat de `fn::mail_sieve_seen_claim`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct SieveSeenClaim {
    /// Identifiant déjà vu (inscrit, ou réservé par une autre remise, non échu) ; faux : réservé
    /// pour cette remise.
    pub seen: bool,
}

/// Paramètres de `fn::mail_sieve_script_broken`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SieveBrokenParams {
    /// Script.
    pub script: String,
    /// Version qui ne compile plus.
    pub version: i64,
}

/// Résultat de `fn::mail_sieve_script_broken`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct SieveBrokenMarked {
    /// Script noté (faux : texte réécrit depuis, ou déjà noté).
    pub marked: bool,
}

/// Paramètres de `fn::mail_sieve_redirect_list` (administrateur du courrier).
#[derive(Debug, Clone, SurrealValue)]
pub struct SieveRedirectListParams {
    /// Organisation (`auth_organization:<clé>`).
    pub tenant: String,
    /// Comptes au plus (100 par défaut, 500 au plus).
    pub limit: Option<i64>,
    /// Curseur : dernier script de la page précédente.
    pub after: Option<String>,
}

/// Compte dont le script actif redirige : ni nom, ni texte, ni adresse de destination.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SieveRedirect {
    /// Compte.
    pub account: MailRecordId,
    /// Script actif.
    pub script: MailRecordId,
    /// Activation.
    pub activated_at: MailDatetime,
    /// Une cible est tirée d'une variable.
    pub redirect_dynamic: bool,
}

/// Résultat de `fn::mail_sieve_redirect_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SieveRedirectPage {
    /// Comptes.
    pub items: Vec<SieveRedirect>,
    /// Curseur de la page suivante.
    pub next: Option<MailRecordId>,
}

/// Paramètres de `fn::mail_jmap_sieve_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct JmapSieveListParams {
    /// Compte (`mail_account:<clé>`).
    pub account: Option<String>,
    /// Clés des scripts (1 à 500) ; absent : tous.
    pub scripts: Option<Vec<String>>,
}

/// Script d'un compte, sans son texte.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct JmapSieveRow {
    /// Clé du script.
    pub id: String,
    /// Nom.
    pub name: String,
    /// Version du texte.
    pub version: i64,
    /// Script actif.
    pub active: bool,
    /// Taille du texte, en octets.
    pub size: i64,
}

/// Résultat de `fn::mail_jmap_sieve_list`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct JmapSieveRows {
    /// Scripts.
    pub scripts: Vec<JmapSieveRow>,
    /// Clés demandées inconnues ou d'un autre compte.
    pub missing: Vec<String>,
    /// État JMAP.
    pub state: i64,
}

/// Paramètres de `fn::mail_jmap_sieve_create`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapSieveCreateParams {
    /// Compte.
    pub account: String,
    /// État attendu (`ifInState`).
    pub if_state: Option<i64>,
    /// Nom ; absent : tiré au sort par la base.
    pub name: Option<String>,
    /// Texte.
    pub content: String,
    /// Résumé de la compilation.
    pub summary: SieveSummary,
}

/// Paramètres de `fn::mail_jmap_sieve_update`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapSieveUpdateParams {
    /// Compte.
    pub account: String,
    /// État attendu.
    pub if_state: Option<i64>,
    /// Clé du script.
    pub script: String,
    /// Nouveau nom.
    pub name: Option<String>,
    /// Nouveau texte, avec `summary`.
    pub content: Option<String>,
    /// Résumé de la compilation du nouveau texte.
    pub summary: Option<SieveSummary>,
}

/// Résultat de `fn::mail_jmap_sieve_create` et `_update`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct JmapSieveWritten {
    /// Clé du script.
    pub script: String,
    /// Nom rangé.
    pub name: String,
    /// Version du texte.
    pub version: i64,
    /// État avant l'écriture.
    pub old_state: i64,
    /// État après l'écriture.
    pub new_state: i64,
}

/// Paramètres de `fn::mail_jmap_sieve_delete`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapSieveDeleteParams {
    /// Compte.
    pub account: String,
    /// État attendu.
    pub if_state: Option<i64>,
    /// Clé du script.
    pub script: String,
}

/// Paramètres de `fn::mail_jmap_sieve_activate`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapSieveActivateParams {
    /// Compte.
    pub account: String,
    /// État attendu.
    pub if_state: Option<i64>,
    /// Arrêter d'abord le script actif.
    pub deactivate: bool,
    /// Clé du script à activer ; inconnue : ignorée.
    pub script: Option<String>,
}

/// Résultat de `fn::mail_jmap_sieve_activate`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct JmapSieveActivated {
    /// Script qui vient d'être activé.
    pub active: Option<String>,
    /// Script qui vient d'être arrêté.
    pub previous: Option<String>,
    /// État avant l'écriture.
    pub old_state: i64,
    /// État après l'écriture.
    pub new_state: i64,
}
