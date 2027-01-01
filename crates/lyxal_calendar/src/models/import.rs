// SPDX-License-Identifier: AGPL-3.0-only

//! Import d'un fichier.

use super::{CalendarBytes, CalendarDatetime, CalendarRecordId, ObjectFacts, PersonRef};
use lyxal_surreal::SurrealValue;

/// Élément dont l'`UID` est déjà dans l'agenda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, SurrealValue)]
#[surreal(untagged, rename_all = "lowercase")]
pub enum OnDuplicate {
    /// Celui de l'agenda est gardé.
    #[default]
    Skip,
    /// Celui du fichier le remplace.
    Replace,
}

/// Événement déjà dans un autre agenda du propriétaire. Une réunion n'y est jamais copiée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, SurrealValue)]
#[surreal(untagged, rename_all = "lowercase")]
pub enum Elsewhere {
    /// Laissé là-bas.
    #[default]
    Skip,
    /// Importé aussi.
    Import,
}

/// Choix de la personne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, SurrealValue)]
pub struct ImportOptions {
    /// Déjà dans l'agenda.
    pub on_duplicate: OnDuplicate,
    /// Déjà dans un autre agenda.
    pub elsewhere: Elsewhere,
}

/// Paramètres de `fn::calendar_import_open`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ImportOpenParams {
    /// Agenda.
    pub calendar: String,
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
    pub import: CalendarRecordId,
}

/// Élément annoncé à `fn::calendar_import_plan`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportPlanItem {
    pub(crate) uid: String,
    pub(crate) size: i64,
    /// Il a un organisateur.
    pub(crate) meeting: bool,
}

/// Paramètres de `fn::calendar_import_plan`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportPlanParams {
    pub(crate) calendar: String,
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
    Elsewhere,
    Meeting,
}

/// Réponse pour un élément.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportPlanned {
    pub(crate) action: ImportAction,
    /// Fiche qui porte déjà l'`UID`.
    pub(crate) object: Option<CalendarRecordId>,
    /// Son texte chiffré, s'il a la même taille.
    pub(crate) content: Option<CalendarBytes>,
    pub(crate) sealed_key: Option<String>,
}

/// Résultat de `fn::calendar_import_plan`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportPlan {
    pub(crate) items: Vec<ImportPlanned>,
}

/// Élément à écrire.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportItem {
    pub(crate) object: String,
    pub(crate) uid: String,
    pub(crate) component: String,
    pub(crate) starts_at: CalendarDatetime,
    pub(crate) ends_at: CalendarDatetime,
    pub(crate) recurring: bool,
    pub(crate) alarm: bool,
    pub(crate) facts: ObjectFacts,
    pub(crate) meeting: bool,
    pub(crate) size: i64,
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
}

/// Paramètres de `fn::calendar_object_put_many`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportPutParams {
    pub(crate) calendar: String,
    pub(crate) options: ImportOptions,
    pub(crate) items: Vec<ImportItem>,
    pub(crate) person: PersonRef,
}

/// Résultat de `fn::calendar_object_put_many` : `create`, `replace`, `skip`, `elsewhere`, ou le code
/// d'un refus.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportWritten {
    pub(crate) outcomes: Vec<String>,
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
    /// Laissés de côté : déjà là.
    pub skipped: i64,
    /// Laissés de côté : dans un autre agenda.
    pub elsewhere: i64,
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

/// Paramètres de `fn::calendar_import_progress`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ImportProgressParams {
    pub(crate) import: String,
    pub(crate) total: i64,
    pub(crate) counts: ImportCounts,
    pub(crate) issues: Vec<ImportIssue>,
    pub(crate) state: ImportState,
    pub(crate) error: Option<String>,
}

/// Paramètres de `fn::calendar_import_get`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ImportGetParams {
    /// Suivi.
    pub import: String,
}

/// Suivi d'un import.
#[derive(Debug, Clone, SurrealValue)]
pub struct Import {
    /// Suivi.
    pub import: CalendarRecordId,
    /// Agenda.
    pub calendar: String,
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
    pub created_at: CalendarDatetime,
    /// Fin.
    pub finished_at: Option<CalendarDatetime>,
}
