// SPDX-License-Identifier: AGPL-3.0-only

//! Import d'un fichier.

use super::{ContactsBytes, ContactsDatetime, ContactsRecordId, PersonRef};
use lyxal_surreal::SurrealValue;

/// Élément dont l'`UID` est déjà dans le carnet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, SurrealValue)]
#[surreal(untagged, rename_all = "lowercase")]
pub enum OnDuplicate {
    /// Celui du carnet est gardé.
    #[default]
    Skip,
    /// Celui du fichier le remplace.
    Replace,
}

/// Contact dont le nom et une adresse sont ceux d'un autre du carnet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, SurrealValue)]
#[surreal(untagged, rename_all = "lowercase")]
pub enum OnSimilar {
    /// Importé, et signalé.
    #[default]
    Import,
    /// Laissé de côté, et signalé.
    Skip,
}

/// Choix de la personne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, SurrealValue)]
pub struct ImportOptions {
    /// Déjà dans le carnet.
    pub on_duplicate: OnDuplicate,
    /// Semblable à un autre.
    pub similar: OnSimilar,
}

/// Paramètres de `fn::contacts_import_open`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ImportOpenParams {
    /// Carnet.
    pub book: String,
    /// Octets du fichier.
    pub size: i64,
    /// Choix de la personne.
    pub options: ImportOptions,
    /// Personne qui remet le fichier.
    pub person: PersonRef,
}

/// Suivi ouvert.
#[derive(Debug, Clone, SurrealValue)]
pub struct ImportOpened {
    /// Suivi.
    pub import: ContactsRecordId,
}

/// Élément annoncé à `fn::contacts_import_plan`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportPlanItem {
    pub(crate) uid: String,
    pub(crate) size: i64,
    pub(crate) display_name: String,
    pub(crate) emails: Vec<String>,
}

/// Paramètres de `fn::contacts_import_plan`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportPlanParams {
    pub(crate) book: String,
    pub(crate) options: ImportOptions,
    pub(crate) items: Vec<ImportPlanItem>,
    pub(crate) person: PersonRef,
}

/// Ce que devient un élément.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "lowercase")]
pub(crate) enum ImportAction {
    Create,
    Replace,
    Skip,
}

/// Réponse pour un élément.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportPlanned {
    pub(crate) action: ImportAction,
    /// Même nom et même adresse qu'un autre contact.
    pub(crate) similar: bool,
    /// Fiche qui porte déjà l'`UID`.
    pub(crate) card: Option<ContactsRecordId>,
    /// Son texte chiffré, s'il a la même taille.
    pub(crate) content: Option<ContactsBytes>,
    pub(crate) sealed_key: Option<String>,
}

/// Résultat de `fn::contacts_import_plan`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportPlan {
    pub(crate) items: Vec<ImportPlanned>,
}

/// Élément à écrire.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportItem {
    pub(crate) card: String,
    pub(crate) uid: String,
    pub(crate) kind: String,
    pub(crate) display_name: String,
    pub(crate) given: Option<String>,
    pub(crate) surname: Option<String>,
    pub(crate) card_created: Option<ContactsDatetime>,
    pub(crate) card_updated: Option<ContactsDatetime>,
    pub(crate) organization: Option<String>,
    pub(crate) emails: Vec<String>,
    pub(crate) members: Vec<String>,
    pub(crate) size: i64,
    pub(crate) content: ContactsBytes,
    pub(crate) sealed_key: String,
}

/// Paramètres de `fn::contacts_card_put_many`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportPutParams {
    pub(crate) book: String,
    pub(crate) options: ImportOptions,
    pub(crate) items: Vec<ImportItem>,
    pub(crate) person: PersonRef,
}

/// Contact d'un lot : `create`, `replace`, `skip`, ou le code de son refus.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportOutcome {
    pub(crate) outcome: String,
    pub(crate) similar: bool,
}

/// Résultat de `fn::contacts_card_put_many`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportWritten {
    pub(crate) outcomes: Vec<ImportOutcome>,
}

/// Comptes d'un import.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, SurrealValue)]
pub struct ImportCounts {
    /// Écrits.
    pub created: i64,
    /// Remplacés.
    pub replaced: i64,
    /// Déjà là, à l'identique.
    pub unchanged: i64,
    /// Laissés de côté : déjà là, ou semblables si la personne l'a choisi.
    pub skipped: i64,
    /// Semblables à un autre, importés ou non.
    pub similar: i64,
    /// Refusés.
    pub refused: i64,
}

/// Élément signalé.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct ImportIssue {
    /// Place dans le fichier, à partir de 1.
    pub rank: i64,
    /// Code.
    pub code: String,
}

/// État d'un import.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "lowercase")]
pub enum ImportState {
    /// En cours.
    Running,
    /// Fini.
    Done,
    /// Arrêté : remettre le fichier suffit.
    Interrupted,
    /// En échec ; voir `error`.
    Failed,
}

/// Paramètres de `fn::contacts_import_progress`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportProgressParams {
    pub(crate) import: String,
    pub(crate) total: i64,
    pub(crate) counts: ImportCounts,
    pub(crate) issues: Vec<ImportIssue>,
    pub(crate) state: ImportState,
    pub(crate) error: Option<String>,
}

/// Paramètres de `fn::contacts_import_get`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ImportGetParams {
    /// Suivi.
    pub import: String,
}

/// Suivi d'un import.
#[derive(Debug, Clone, SurrealValue)]
pub struct Import {
    /// Suivi.
    pub import: ContactsRecordId,
    /// Carnet.
    pub book: String,
    /// État.
    pub state: ImportState,
    /// Code de l'arrêt.
    pub error: Option<String>,
    /// Choix de la personne.
    pub options: ImportOptions,
    /// Éléments du fichier.
    pub total: i64,
    /// Comptes.
    pub counts: ImportCounts,
    /// Les 100 premiers éléments signalés.
    pub issues: Vec<ImportIssue>,
    /// Début.
    pub created_at: ContactsDatetime,
    /// Fin.
    pub finished_at: Option<ContactsDatetime>,
}
