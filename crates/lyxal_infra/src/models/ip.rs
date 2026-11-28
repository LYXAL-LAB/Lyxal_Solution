//! Adresses IP, nom inverse (PTR) et serveurs inventoriés : contrat public
//! (`fn::infra_ip_reverse_declare`) et administration (`fn::infra_ip_list`,
//! `fn::infra_server_list`, `fn::infra_ip_update`, `fn::infra_ip_conflict_resolve`).

use lyxal_surreal::SurrealValue;

use super::record::{ConflictAction, RecordError, RecordResolution};
use super::types::{InfraDatetime, InfraRecordId};

/// Famille d'une adresse IP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum IpVersion {
    /// IPv4.
    V4,
    /// IPv6.
    V6,
}

impl IpVersion {
    /// Nom court (`v4`, `v6`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::V4 => "v4",
            Self::V6 => "v6",
        }
    }
}

/// État du nom inverse d'une adresse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum IpState {
    /// Aucun nom voulu.
    Unmanaged,
    /// À écrire, ou à remettre par défaut.
    Pending,
    /// Le nom voulu ne résout pas encore vers l'adresse.
    WaitingForward,
    /// Écrit chez l'hébergeur, DNS inverse à vérifier.
    Written,
    /// Servi par le DNS inverse.
    Published,
    /// Nom humain en conflit (décision attendue).
    Conflict,
    /// Nom humain laissé (en sommeil).
    Yielded,
    /// En échec.
    Failed,
}

/// Conflit en cours du nom inverse.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct IpConflict {
    /// `foreign_value` ou `drift_modified`.
    pub reason: String,
    /// Nom inverse observé en cause.
    pub observed: Option<String>,
    /// Entrée en conflit.
    pub at: InfraDatetime,
}

/// Adresse IP inventoriée, vue d'administration.
#[derive(Debug, Clone, SurrealValue)]
pub struct IpResult {
    /// Adresse (clé opaque).
    pub id: InfraRecordId,
    /// Compte d'hébergeur.
    pub account: InfraRecordId,
    /// Identifiant chez le fournisseur.
    pub provider_id: String,
    /// Adresse en forme canonique.
    pub address: String,
    /// Famille.
    pub version: IpVersion,
    /// Zone de disponibilité (IPv4).
    pub provider_zone: Option<String>,
    /// Région (IPv6).
    pub region: Option<String>,
    /// Serveur qui la porte.
    pub server: Option<InfraRecordId>,
    /// Absente du dernier inventaire alors qu'un nom y est voulu ou écrit.
    pub missing: bool,
    /// Nom inverse lu chez l'hébergeur (absent : nom par défaut).
    pub reverse_observed: Option<String>,
    /// Nom inverse voulu.
    pub reverse: Option<String>,
    /// Propriétaire du nom voulu.
    pub owner: Option<String>,
    /// Sujet du nom voulu.
    pub subject: Option<String>,
    /// Porte un nœud `lyxal-groupware` (déclaré par l'administrateur).
    pub mail_host: bool,
    /// Nom inverse écrit par Lyxal.
    pub reverse_applied: Option<String>,
    /// État.
    pub state: IpState,
    /// Conflit en cours.
    pub conflict: Option<IpConflict>,
    /// Décision humaine sur le dernier conflit.
    pub resolution: Option<RecordResolution>,
    /// Dernière erreur.
    pub error: Option<RecordError>,
    /// Écriture (ou constat) du nom voulu.
    pub written_at: Option<InfraDatetime>,
    /// Nom servi par le DNS inverse.
    pub published_at: Option<InfraDatetime>,
    /// Dernière déclaration qui l'a changé.
    pub declared_at: Option<InfraDatetime>,
    /// Dernier inventaire qui l'a vue.
    pub seen_at: InfraDatetime,
    /// Dernière modification.
    pub updated_at: InfraDatetime,
    /// Inventaires mis en file (`fn::infra_ip_conflict_resolve`).
    pub queued: Option<i64>,
}

/// Paramètres de `fn::infra_ip_reverse_declare` (contrat public).
#[derive(Debug, Clone, SurrealValue)]
pub struct IpReverseDeclareParams {
    /// Adresse inventoriée, en forme canonique (IPv6 compressée, minuscules).
    pub address: String,
    /// Nom inverse voulu (absent : retrait du souhait).
    pub reverse: Option<String>,
    /// Propriétaire : identifiant de module ou `manual`.
    pub owner: String,
    /// Sujet : clé opaque, sans nom ni adresse.
    pub subject: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::infra_ip_reverse_declare`.
#[derive(Debug, Clone, SurrealValue)]
pub struct IpReverseDeclareResult {
    /// Adresse (clé opaque).
    pub ip: InfraRecordId,
    /// État.
    pub state: IpState,
    /// La déclaration a changé quelque chose.
    pub changed: bool,
    /// Inventaires mis en file.
    pub queued: i64,
}

/// Paramètres de `fn::infra_ip_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct IpListParams {
    /// Filtre sur le compte (`infra_account:<clé>`).
    pub account: Option<String>,
    /// Filtre sur l'état.
    pub state: Option<IpState>,
    /// Filtre sur les nœuds du courrier.
    pub mail_host: Option<bool>,
    /// Taille de page (500 au plus).
    pub limit: Option<i64>,
    /// Début de la page.
    pub start: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::infra_ip_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct IpListResult {
    /// Adresses de la page.
    pub items: Vec<IpResult>,
    /// Nombre total.
    pub total: i64,
}

/// Paramètres de `fn::infra_ip_update`.
#[derive(Debug, Clone, SurrealValue)]
pub struct IpUpdateParams {
    /// Adresse (`infra_ip:<clé>`).
    pub ip: String,
    /// Porte un nœud `lyxal-groupware`.
    pub mail_host: bool,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::infra_ip_conflict_resolve`.
#[derive(Debug, Clone, SurrealValue)]
pub struct IpConflictResolveParams {
    /// Adresse en conflit (`infra_ip:<clé>`).
    pub ip: String,
    /// Décision.
    pub action: ConflictAction,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Serveur inventorié (lecture seule).
#[derive(Debug, Clone, SurrealValue)]
pub struct ServerResult {
    /// Serveur (clé opaque).
    pub id: InfraRecordId,
    /// Compte d'hébergeur.
    pub account: InfraRecordId,
    /// Identifiant chez le fournisseur.
    pub provider_id: String,
    /// Nom chez le fournisseur.
    pub name: String,
    /// Zone de disponibilité.
    pub provider_zone: Option<String>,
    /// État rendu par le fournisseur.
    pub state: String,
    /// Type commercial.
    pub r#type: String,
    /// Adresses publiques.
    pub public_ips: Vec<String>,
    /// Groupes de sécurité.
    pub security_groups: Vec<String>,
    /// Courrier sortant bloqué par le groupe de sécurité.
    pub smtp_blocked: bool,
    /// Dernière écriture de la ligne.
    pub seen_at: InfraDatetime,
    /// Dernière modification.
    pub updated_at: InfraDatetime,
}

/// Paramètres de `fn::infra_server_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct ServerListParams {
    /// Filtre sur le compte (`infra_account:<clé>`).
    pub account: Option<String>,
    /// Filtre sur le blocage SMTP.
    pub smtp_blocked: Option<bool>,
    /// Taille de page (500 au plus).
    pub limit: Option<i64>,
    /// Début de la page.
    pub start: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::infra_server_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ServerListResult {
    /// Serveurs de la page.
    pub items: Vec<ServerResult>,
    /// Nombre total.
    pub total: i64,
}
