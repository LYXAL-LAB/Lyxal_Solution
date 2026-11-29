//! Fonctions du worker de l'inventaire (tâche `infra.inventory`) : réservation d'un compte,
//! adresses IP et serveurs lus chez l'hébergeur, plan du DNS inverse, écriture et vérification du
//! nom inverse, fin de passe.

use lyxal_surreal::SurrealValue;

use super::account::{AccountState, ScalewaySettings};
use super::ip::{IpState, IpVersion};
use super::types::{InfraDatetime, InfraRecordId};

/// Compte à inventorier.
#[derive(Debug, Clone, SurrealValue)]
pub struct InventoryDue {
    /// Compte.
    pub account: InfraRecordId,
}

/// Résultat de `fn::infra_inventory_due`.
#[derive(Debug, Clone, SurrealValue)]
pub struct InventoryDueList {
    /// Comptes actifs non réservés, le moins récemment inventorié d'abord.
    pub items: Vec<InventoryDue>,
}

/// Paramètres de `fn::infra_inventory_claim`.
#[derive(Debug, Clone, SurrealValue)]
pub struct InventoryClaimParams {
    /// Compte (`infra_account:<clé>`).
    pub account: String,
    /// Durée de la réservation (60 à 900 s, 300 par défaut).
    pub ttl_seconds: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::infra_inventory_claim` : réservation d'un compte pour une passe.
#[derive(Debug, Clone, SurrealValue)]
pub struct InventoryClaim {
    /// Compte.
    pub account: InfraRecordId,
    /// Jeton de la réservation (UUID v7), exigé par toute écriture de la passe.
    pub claim: String,
    /// Fin de la réservation.
    pub locked_until: InfraDatetime,
    /// Fournisseur.
    pub provider: String,
    /// Chemin du secret dans `lyxal_secrets`.
    pub credentials_path: String,
    /// Réglages du fournisseur (zone et région inventoriées).
    pub settings: ScalewaySettings,
    /// État du compte.
    pub state: AccountState,
}

/// Adresse IP lue chez le fournisseur, en forme canonique.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct InventoryIp {
    /// Identifiant chez le fournisseur.
    pub provider_id: String,
    /// Adresse canonique (IPv4 pointée, IPv6 compressée en minuscules).
    pub address: String,
    /// Famille.
    pub version: IpVersion,
    /// Zone de disponibilité (IPv4).
    pub provider_zone: Option<String>,
    /// Région (IPv6).
    pub region: Option<String>,
    /// Identifiant du serveur qui la porte chez le fournisseur.
    pub server: Option<String>,
    /// Nom inverse lu (absent : nom par défaut de l'hébergeur).
    pub reverse: Option<String>,
}

/// Serveur lu chez le fournisseur.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct InventoryServer {
    /// Identifiant chez le fournisseur.
    pub provider_id: String,
    /// Nom.
    pub name: String,
    /// Zone de disponibilité.
    pub provider_zone: Option<String>,
    /// État (`running`, `stopped`…).
    pub state: String,
    /// Type commercial.
    pub r#type: String,
    /// Adresses publiques (forme canonique).
    pub public_ips: Vec<String>,
    /// Groupes de sécurité.
    pub security_groups: Vec<String>,
    /// Courrier sortant bloqué par le groupe de sécurité.
    pub smtp_blocked: bool,
}

/// Paramètres de `fn::infra_inventory_observe`.
#[derive(Debug, Clone, SurrealValue)]
pub struct InventoryObserveParams {
    /// Compte (`infra_account:<clé>`).
    pub account: String,
    /// Jeton de la réservation.
    pub claim: String,
    /// Adresses IP (1 000 au plus).
    pub ips: Vec<InventoryIp>,
    /// Serveurs (1 000 au plus).
    pub servers: Vec<InventoryServer>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::infra_inventory_observe`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct InventoryObserved {
    /// Compte.
    pub account: InfraRecordId,
    /// Adresses lues.
    pub ips: i64,
    /// Adresses nouvelles ou changées.
    pub ips_written: i64,
    /// Adresses disparues, oubliées.
    pub ips_removed: i64,
    /// Adresses disparues gardées (un nom y est voulu ou écrit).
    pub ips_missing: i64,
    /// Serveurs lus.
    pub servers: i64,
    /// Serveurs nouveaux ou changés.
    pub servers_written: i64,
    /// Serveurs disparus.
    pub servers_removed: i64,
}

/// Paramètres des fonctions d'une passe d'inventaire qui ne prennent que le compte et le jeton
/// (`fn::infra_inventory_plan`).
#[derive(Debug, Clone, SurrealValue)]
pub struct InventoryRefParams {
    /// Compte (`infra_account:<clé>`).
    pub account: String,
    /// Jeton de la réservation.
    pub claim: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Écriture du nom inverse à faire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum ReverseAction {
    /// Écrire le nom voulu.
    Set,
    /// Remettre le nom par défaut de l'hébergeur.
    Restore,
}

/// Nom inverse à écrire chez l'hébergeur.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReverseItem {
    /// Adresse (clé opaque).
    pub ip: InfraRecordId,
    /// Action.
    pub action: ReverseAction,
    /// Nom voulu (absent : nom par défaut).
    pub reverse: Option<String>,
    /// Adresse canonique (contrôle du nom : A ou AAAA).
    pub address: String,
    /// Famille.
    pub version: IpVersion,
    /// Identifiant chez le fournisseur.
    pub provider_id: String,
    /// Zone de disponibilité (IPv4).
    pub provider_zone: Option<String>,
    /// Région (IPv6).
    pub region: Option<String>,
    /// Serveurs de noms de la zone rattachée qui couvre le nom (vide : résolveur récursif).
    pub nameservers: Vec<String>,
}

/// Nom inverse écrit à vérifier sur le DNS.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReverseVerifyItem {
    /// Adresse (clé opaque).
    pub ip: InfraRecordId,
    /// Adresse canonique.
    pub address: String,
    /// Nom attendu.
    pub reverse: Option<String>,
    /// Écriture vérifiée (à rendre dans `IpVerifyResultParams::written_at`).
    pub written_at: Option<InfraDatetime>,
}

/// Résultat de `fn::infra_inventory_plan`.
#[derive(Debug, Clone, SurrealValue)]
pub struct InventoryPlan {
    /// Compte.
    pub account: InfraRecordId,
    /// Noms à écrire.
    pub items: Vec<ReverseItem>,
    /// Noms écrits à vérifier.
    pub verify: Vec<ReverseVerifyItem>,
    /// Adresses en conflit.
    pub conflicts: i64,
    /// Adresses dont le nom voulu est servi chez l'hébergeur.
    pub satisfied: i64,
}

/// Contrôle du nom voulu avant l'écriture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum ForwardCheck {
    /// Le nom résout vers l'adresse (ou nom par défaut à remettre).
    Ok,
    /// Le nom ne résout pas vers l'adresse.
    Missing,
}

/// Paramètres de `fn::infra_ip_reverse_begin`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReverseBeginParams {
    /// Compte (`infra_account:<clé>`).
    pub account: String,
    /// Jeton de la réservation.
    pub claim: String,
    /// Adresse (`infra_ip:<clé>`).
    pub ip: String,
    /// Nom prévu par le plan et contrôlé (absent : remise par défaut) ; un nom voulu changé
    /// depuis le plan n'est pas envoyé (`ReverseBegun::stale`).
    pub reverse: Option<String>,
    /// Contrôle du nom voulu.
    pub forward: ForwardCheck,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::infra_ip_reverse_begin`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReverseBegun {
    /// Adresse.
    pub ip: InfraRecordId,
    /// Écriture à envoyer.
    pub send: bool,
    /// Nom voulu changé depuis le plan : rien n'est envoyé ni noté, l'inventaire suivant
    /// refait le plan.
    pub stale: bool,
    /// Entrée `sent` du journal (à rendre dans `ReverseResultParams::change`).
    pub change: Option<InfraRecordId>,
    /// Nom à écrire (absent : nom par défaut).
    pub reverse: Option<String>,
    /// État.
    pub state: IpState,
}

/// Paramètres de `fn::infra_ip_reverse_result`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReverseResultParams {
    /// Compte (`infra_account:<clé>`).
    pub account: String,
    /// Jeton de la réservation.
    pub claim: String,
    /// Entrée `sent` du journal (`infra_change:<clé>`).
    pub change: String,
    /// Écriture faite.
    pub ok: bool,
    /// Statut HTTP.
    pub provider_status: Option<i64>,
    /// Code `INFRA_PROVIDER_*` si `ok` est faux.
    pub code: Option<String>,
    /// Échec passager (état gardé).
    pub retryable: bool,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// État d'une adresse après une écriture ou une vérification.
#[derive(Debug, Clone, SurrealValue)]
pub struct IpOutcome {
    /// Adresse.
    pub ip: InfraRecordId,
    /// Nouvel état.
    pub state: IpState,
    /// Réponse ignorée (adresse changée depuis la question ; vérification seulement).
    pub skipped: Option<bool>,
}

/// Paramètres de `fn::infra_ip_verify_result`.
#[derive(Debug, Clone, SurrealValue)]
pub struct IpVerifyResultParams {
    /// Compte (`infra_account:<clé>`).
    pub account: String,
    /// Jeton de la réservation.
    pub claim: String,
    /// Adresse (`infra_ip:<clé>`).
    pub ip: String,
    /// Écriture vérifiée.
    pub written_at: InfraDatetime,
    /// Le DNS inverse sert le nom voulu.
    pub published: bool,
    /// `INFRA_DNS_UNAVAILABLE` si la question n'a pas abouti.
    pub code: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Issue d'une passe d'inventaire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum InventoryOutcome {
    /// Passe faite.
    Done,
    /// Passe en échec (`code` exigé).
    Failed,
}

/// Paramètres de `fn::infra_inventory_release`.
#[derive(Debug, Clone, SurrealValue)]
pub struct InventoryReleaseParams {
    /// Compte (`infra_account:<clé>`).
    pub account: String,
    /// Jeton de la réservation.
    pub claim: String,
    /// Issue.
    pub outcome: InventoryOutcome,
    /// Code `INFRA_*` d'une passe en échec.
    pub code: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::infra_inventory_release`.
#[derive(Debug, Clone, SurrealValue)]
pub struct InventoryReleased {
    /// Compte.
    pub account: InfraRecordId,
    /// Fin du dernier inventaire réussi.
    pub inventoried_at: Option<InfraDatetime>,
    /// Code de l'erreur du dernier inventaire.
    pub error_code: Option<String>,
}
