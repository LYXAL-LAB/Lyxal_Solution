//! Déclencheurs par interrogation (`fn::connect_trigger_*`, `fn::connect_poll_claim`,
//! `fn::connect_poll_commit`).

use lyxal_surreal::SurrealValue;

use super::types::{ConnectDatetime, ConnectRecordId, ConnectValue};
use super::webhook::Subscriber;

/// Abonnement d'interrogation, sans curseur, page en cours ni clés vues.
#[derive(Debug, Clone, SurrealValue)]
pub struct PollView {
    /// Identifiant.
    pub id: ConnectRecordId,
    /// Organisation.
    pub tenant: ConnectRecordId,
    /// Connexion interrogée.
    pub connection: ConnectRecordId,
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: i64,
    /// Déclencheur polling.
    pub trigger: String,
    /// Configuration du déclencheur.
    pub config: ConnectValue,
    /// Déduplication déclarée (`key` ou `timestamp`).
    pub dedup: String,
    /// Intervalle entre deux passes, en secondes.
    pub interval_seconds: i64,
    /// Vrai une fois le premier passage fait.
    pub primed: bool,
    /// Fin du premier passage.
    pub primed_at: Option<ConnectDatetime>,
    /// Prochaine passe.
    pub next_run_at: ConnectDatetime,
    /// Dernière réservation.
    pub last_run_at: Option<ConnectDatetime>,
    /// Dernière passe réussie.
    pub last_success_at: Option<ConnectDatetime>,
    /// Code de la dernière passe en échec.
    pub last_error_code: Option<String>,
    /// Passes en échec de suite.
    pub failures: i64,
    /// Éléments signalés depuis l'abonnement.
    pub items_total: i64,
    /// Curseurs refusés par le fournisseur puis repris neufs.
    pub cursor_resets: i64,
    /// Abonné.
    pub subscriber: Option<Subscriber>,
    /// Auteur (au nom de qui l'opération de liste est appelée).
    pub created_by: String,
    /// Création.
    pub created_at: ConnectDatetime,
    /// Dernière modification.
    pub updated_at: ConnectDatetime,
}

/// Paramètres de `fn::connect_trigger_subscribe`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct TriggerSubscribeParams {
    /// Organisation.
    pub tenant: String,
    /// Connexion.
    pub connection: String,
    /// Déclencheur polling des données du connecteur.
    pub trigger: String,
    /// Configuration du déclencheur (schéma `config` de ses données).
    pub config: Option<ConnectValue>,
    /// Intervalle entre deux passes (60 à 86 400 secondes ; défaut : celui du déclencheur).
    pub interval_seconds: Option<i64>,
    /// Abonné.
    pub subscriber: Option<Subscriber>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_trigger_unsubscribe`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct PollRefParams {
    /// Abonnement d'interrogation.
    pub poll: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_trigger_update`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct TriggerUpdateParams {
    /// Abonnement d'interrogation.
    pub poll: String,
    /// Nouvel intervalle entre deux passes (60 à 86 400 secondes).
    pub interval_seconds: i64,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_trigger_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct TriggerListParams {
    /// Organisation.
    pub tenant: String,
    /// Connexion.
    pub connection: Option<String>,
    /// Taille de la page.
    pub limit: Option<i64>,
    /// Début de la page.
    pub start: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_trigger_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct TriggerListResult {
    /// Page.
    pub items: Vec<PollView>,
    /// Total.
    pub total: i64,
}

/// Paramètres de `fn::connect_poll_claim` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct PollClaimParams {
    /// Abonnement désigné (passe lancée tout de suite) ; sinon les abonnements dus.
    pub poll: Option<String>,
    /// Nœud qui réserve.
    pub node: String,
    /// Abonnements réservés au plus (100 au plus).
    pub limit: Option<i64>,
    /// Durée de la réservation (30 s à 30 min).
    pub lease: Option<surrealdb::types::Duration>,
    /// Début de l'exécution en cours de la tâche (`at` de sa première réservation) : les
    /// abonnements réservés depuis sont écartés (passe reprise à l'exécution suivante).
    pub since: Option<ConnectDatetime>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Abonnement réservé pour une passe.
#[derive(Debug, Clone, SurrealValue)]
pub struct PollClaimItem {
    /// Abonnement.
    pub poll: ConnectRecordId,
    /// Génération de la réservation (garde de `fn::connect_poll_commit`).
    pub generation: i64,
    /// Fin de la réservation.
    pub claim_until: ConnectDatetime,
    /// Organisation.
    pub tenant: ConnectRecordId,
    /// Connexion.
    pub connection: ConnectRecordId,
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: i64,
    /// Déclencheur.
    pub trigger: String,
    /// Opération de liste (`<connecteur>@<majeure>/<opération>`) ; `None` : déclencheur absent
    /// de la version en service.
    pub operation: Option<String>,
    /// Déduplication déclarée.
    pub dedup: String,
    /// Configuration du déclencheur (entrées de l'opération).
    pub config: ConnectValue,
    /// Curseur du fournisseur après la dernière passe terminée.
    pub cursor: Option<String>,
    /// Page suivante d'une passe inachevée.
    pub page: Option<ConnectValue>,
    /// Vrai une fois le premier passage fait.
    pub primed: bool,
    /// Auteur, au nom de qui appeler l'opération.
    pub actor: String,
}

/// Résultat de `fn::connect_poll_claim`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PollClaim {
    /// Instant de la réservation (horloge de la base).
    pub at: ConnectDatetime,
    /// Abonnements réservés.
    pub items: Vec<PollClaimItem>,
}

/// Élément rendu par l'opération de liste d'un déclencheur.
#[derive(Debug, Clone, SurrealValue)]
pub struct PollItem {
    /// Clé de déduplication (identifiant chez le fournisseur).
    pub key: String,
    /// Horodatage ISO 8601 (exigé en déduplication `timestamp`).
    pub at: Option<String>,
    /// Type de l'élément chez le fournisseur.
    #[surreal(rename = "type")]
    pub kind: Option<String>,
    /// Données de l'élément (objet).
    pub data: ConnectValue,
}

/// Paramètres de `fn::connect_poll_commit` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct PollCommitParams {
    /// Abonnement.
    pub poll: String,
    /// Génération de la réservation.
    pub generation: i64,
    /// Éléments de la page (500 au plus).
    pub items: Option<Vec<PollItem>>,
    /// Curseur du fournisseur (gardé à la fin de la passe).
    pub cursor: Option<String>,
    /// Page suivante : passe à reprendre.
    pub page: Option<ConnectValue>,
    /// Fin de la passe (réservation libérée, prochaine passe fixée).
    pub done: Option<bool>,
    /// Curseur refusé par le fournisseur : remis à zéro.
    pub reset: Option<bool>,
    /// Code de la passe en échec.
    pub error: Option<String>,
    /// Prolongation de la réservation d'une passe inachevée.
    pub lease: Option<surrealdb::types::Duration>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_poll_commit`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PollCommitted {
    /// Abonnement.
    pub poll: ConnectRecordId,
    /// Éléments nouveaux rangés et signalés.
    pub emitted: i64,
    /// Messages de la boîte d'arrivée créés.
    pub inbox: Vec<ConnectRecordId>,
    /// Éléments écartés (déjà vus, doublons, premier passage).
    pub duplicates: i64,
    /// Vrai une fois le premier passage fait.
    pub primed: bool,
    /// Passes en échec de suite.
    pub failures: i64,
    /// Prochaine passe.
    pub next_run_at: ConnectDatetime,
}
