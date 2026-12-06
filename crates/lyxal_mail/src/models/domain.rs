// SPDX-License-Identifier: AGPL-3.0-only

//! Domaines de courrier (`fn::mail_domain_*`).

use lyxal_surreal::SurrealValue;

use super::types::{MailDatetime, MailRecordId};

/// Domaine de courrier.
#[derive(Debug, Clone, SurrealValue)]
pub struct Domain {
    /// Fiche.
    pub id: MailRecordId,
    /// Organisation.
    pub tenant: MailRecordId,
    /// Domaine vérifié de `lyxal_auth`.
    pub auth_domain: MailRecordId,
    /// Nom (forme ASCII, minuscules).
    pub name: String,
    /// État : `active` ou `disabled`.
    pub state: String,
    /// Séparateur de sous-adresse (`+`), absent : aucun.
    pub subaddress_separator: Option<String>,
    /// Compte attrape-tout : reçoit les adresses inconnues du domaine (aucun par défaut).
    pub catch_all: Option<MailRecordId>,
    /// Compte qui reçoit `postmaster@<domaine>` quand aucune adresse `postmaster` n'est inscrite.
    pub postmaster: Option<MailRecordId>,
    /// Adresses et alias du domaine (compteur tenu).
    pub address_count: i64,
    /// Parties locales sous lesquelles les modules envoient (contrat public de dépôt).
    pub module_senders: Vec<String>,
    /// Refus des avis à expéditeur vide adressés à une adresse ordinaire (rétrodiffusion).
    pub backscatter_protection: bool,
    /// Partie locale de l'adresse qui reçoit les rapports DMARC (`dmarc-reports` par défaut).
    pub dmarc_report_local: String,
    /// Partie locale de l'adresse qui reçoit les rapports TLS (`tls-reports` par défaut).
    pub tls_report_local: String,
    /// Politique MTA-STS du domaine (sous-lot 7b).
    pub mta_sts: DomainMtaSts,
    /// Création.
    pub created_at: MailDatetime,
    /// Dernière modification.
    pub updated_at: MailDatetime,
}

/// Politique MTA-STS d'un domaine (RFC 8461, sous-lot 7b) : servie par `lyxal-groupware` et
/// publiée dans le DNS quand le mode n'est pas `none`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct DomainMtaSts {
    /// Mode : `none` (défaut, rien n'est publié), `testing` ou `enforce`.
    pub mode: String,
    /// Durée de vie annoncée, en secondes (86 400 à 31 557 600 ; 604 800 par défaut).
    pub max_age: i64,
}

/// Paramètres de `fn::mail_domain_create`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct DomainCreateParams {
    /// Domaine vérifié de l'organisation (`auth_organization_domain:<clé>`).
    pub auth_domain: String,
    /// Séparateur de sous-adresse : `+` (par défaut) ou `none`.
    pub subaddress_separator: Option<String>,
    /// Partie locale de l'adresse des rapports DMARC (`dmarc-reports` par défaut).
    pub dmarc_report_local: Option<String>,
    /// Partie locale de l'adresse des rapports TLS (`tls-reports` par défaut).
    pub tls_report_local: Option<String>,
    /// Politique MTA-STS (`none` par défaut).
    pub mta_sts: Option<DomainMtaSts>,
}

/// Paramètres de `fn::mail_domain_get` et `fn::mail_domain_delete`.
#[derive(Debug, Clone, SurrealValue)]
pub struct DomainRefParams {
    /// Domaine (`mail_domain:<clé>`).
    pub domain: String,
}

/// Paramètres de `fn::mail_domain_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct DomainListParams {
    /// Organisation (absente : celle de la session).
    pub tenant: Option<String>,
    /// Curseur : nom du dernier domaine de la page précédente.
    pub after: Option<String>,
    /// Domaines au plus (50 par défaut, 200 au plus).
    pub limit: Option<i64>,
}

/// Résultat de `fn::mail_domain_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct DomainList {
    /// Domaines, triés par nom.
    pub items: Vec<Domain>,
    /// Curseur de la page suivante, absent à la fin.
    pub next: Option<String>,
}

/// Paramètres de `fn::mail_domain_update` : un champ absent est conservé, un champ nommé dans
/// `clear` est effacé.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct DomainUpdateParams {
    /// Domaine (`mail_domain:<clé>`).
    pub domain: String,
    /// État : `active` ou `disabled`.
    pub state: Option<String>,
    /// Séparateur de sous-adresse : `+` ou `none`.
    pub subaddress_separator: Option<String>,
    /// Compte attrape-tout (`mail_account:<clé>`), actif et de la même organisation.
    pub catch_all: Option<String>,
    /// Compte qui reçoit `postmaster@<domaine>` (`mail_account:<clé>`), actif et de la même
    /// organisation.
    pub postmaster: Option<String>,
    /// Parties locales sous lesquelles les modules envoient (0 à 20), jamais une adresse
    /// inscrite du domaine.
    pub module_senders: Option<Vec<String>>,
    /// Refus des avis à expéditeur vide adressés à une adresse ordinaire (vrai par défaut).
    pub backscatter_protection: Option<bool>,
    /// Partie locale de l'adresse des rapports DMARC : ni adresse inscrite, ni expéditeur des
    /// modules, différente de celle des rapports TLS.
    pub dmarc_report_local: Option<String>,
    /// Partie locale de l'adresse des rapports TLS.
    pub tls_report_local: Option<String>,
    /// Politique MTA-STS du domaine, choisie par l'administrateur (jamais automatiquement).
    pub mta_sts: Option<DomainMtaSts>,
    /// Champs à effacer : `catch_all`, `postmaster`.
    pub clear: Vec<String>,
}

/// Résultat d'une suppression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct Deleted {
    /// Fiche supprimée.
    pub deleted: bool,
}
