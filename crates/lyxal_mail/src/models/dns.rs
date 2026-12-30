// SPDX-License-Identifier: AGPL-3.0-only

//! Publication DNS des domaines de courrier par le contrat public de `lyxal_infra`
//! (`fn::mail_dns_*` ; README de `lyxal_infra`, §3.1 ; décisions I13, I14).

use lyxal_surreal::SurrealValue;

use super::types::{MailDatetime, MailRecordId};

/// Serveur de courrier d'un domaine (enregistrement MX).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct DnsMxHost {
    /// Priorité (0 à 65 535 ; la plus petite est essayée d'abord).
    pub priority: i64,
    /// Nom du serveur (en général `smtp.hostname` de l'hôte).
    pub host: String,
}

/// Valeurs de l'hôte publiées pour chaque domaine (section `[dns.publish]` de
/// `lyxal-groupware`).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct DnsPublishConfig {
    /// Serveurs MX (1 à 5).
    pub mx_hosts: Vec<DnsMxHost>,
    /// Enregistrement SPF (commence par `v=spf1`).
    pub spf: String,
    /// Enregistrement DMARC (commence par `v=DMARC1;`, `p=none` au départ, décision I14).
    pub dmarc: String,
    /// Durée de vie des enregistrements (60 à 86 400 s ; 3 600 par défaut).
    pub ttl: Option<i64>,
    /// Écoute MTA-STS de l'hôte (sous-lot 7b ; absente : aucune politique publiée).
    pub mta_sts: Option<DnsMtaStsConfig>,
    /// Agendas et contacts servis par l'hôte (absents : aucune découverte publiée).
    pub dav: Option<DnsDavConfig>,
    /// Service JMAP de l'hôte (absent : aucune découverte publiée).
    pub jmap: Option<DnsJmapConfig>,
}

/// Découverte du service JMAP à partir de l'adresse électronique (RFC 8620 §2.2).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct DnsJmapConfig {
    /// Nom public de l'hôte (`[jmap] host`), joint sur le port 443.
    pub host: String,
}

/// Découverte des agendas et des contacts à partir de l'adresse électronique (RFC 6764).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct DnsDavConfig {
    /// Nom public de l'hôte (`[dav] host`), joint sur le port 443.
    pub host: String,
    /// Services servis : `caldavs`, `carddavs`.
    pub services: Vec<String>,
}

/// Écoute `[mta_sts]` de l'hôte, pour la publication des politiques MTA-STS (sous-lot 7b).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct DnsMtaStsConfig {
    /// Nom public de l'écoute HTTPS (cible des `CNAME mta-sts.<domaine>`).
    pub host: String,
    /// Noms des certificats de l'hôte, en minuscules (nom exact ou joker `*.`) : un domaine
    /// n'est publié que si `mta-sts.<domaine>` est couvert.
    pub certificates: Vec<String>,
}

/// État de la publication d'un domaine (`mail_domain_dns.state`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum DomainDnsState {
    /// Aucune zone rattachée à `lyxal_infra` ne couvre le domaine : publication à la main.
    Unmanaged,
    /// En cours d'écriture ou de vérification.
    Pending,
    /// Tout est servi par les serveurs faisant autorité.
    Published,
    /// Valeur humaine qui gêne, ou cédée à un humain.
    Conflict,
    /// Échec chez l'hébergeur ou délai de vérification dépassé.
    Failed,
    /// Déclaration refusée par `lyxal_infra` (code noté).
    Refused,
    /// Domaine désactivé ou supprimé : enregistrements retirés.
    Released,
}

/// État de l'enregistrement d'une clé DKIM dans `lyxal_infra` (`mail_dkim_key.dns_state`,
/// états de `infra_record`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum DnsRecordState {
    /// Hors zone rattachée.
    Unmanaged,
    /// À écrire.
    Pending,
    /// Écrit chez l'hébergeur, pas encore vu par tous les serveurs faisant autorité.
    Written,
    /// Servi par tous les serveurs faisant autorité : la clé peut être activée.
    Published,
    /// Conflit avec une valeur humaine.
    Conflict,
    /// Cédé à une valeur humaine.
    Yielded,
    /// En échec.
    Failed,
    /// En cours de retrait.
    Releasing,
    /// Retiré.
    Released,
}

/// Paramètres de `fn::mail_dns_declare`.
#[derive(Debug, Clone, SurrealValue)]
pub struct DnsDeclareParams {
    /// Domaine (`mail_domain:<clé>`).
    pub domain: String,
    /// Valeurs de l'hôte.
    pub config: DnsPublishConfig,
}

/// Résultat de `fn::mail_dns_declare`.
#[derive(Debug, Clone, SurrealValue)]
pub struct DnsDeclared {
    /// Faux : empreinte égale à celle de la dernière déclaration acceptée, rien n'a été envoyé.
    pub declared: bool,
    /// Vrai si `lyxal_infra` a changé quelque chose.
    pub changed: bool,
    /// État résumé du domaine.
    pub state: DomainDnsState,
    /// Enregistrements déclarés.
    pub records: i64,
}

/// Paramètres de `fn::mail_dns_sync`.
#[derive(Debug, Clone, SurrealValue)]
pub struct DnsSyncParams {
    /// Valeurs de l'hôte.
    pub config: DnsPublishConfig,
    /// Parcourir les domaines (vrai par défaut).
    pub domains: Option<bool>,
    /// Curseur des domaines (`next` de la page précédente).
    pub after: Option<String>,
    /// Parcourir les sujets connus de `lyxal_infra` (vrai par défaut).
    pub subjects: Option<bool>,
    /// Curseur des sujets (`subjects_next` de la page précédente).
    pub subjects_after: Option<String>,
    /// Éléments par page (1 à 500 ; 100 par défaut).
    pub limit: Option<i64>,
}

/// Résultat de `fn::mail_dns_sync`.
#[derive(Debug, Clone, SurrealValue)]
pub struct DnsSynced {
    /// Domaines actifs à déclarer (`fn::mail_dns_declare`).
    pub due: Vec<MailRecordId>,
    /// Domaines dont l'état a été relu.
    pub refreshed: i64,
    /// Sujets retirés de `lyxal_infra` (domaine supprimé ou désactivé).
    pub released: i64,
    /// Domaines actifs de la page en MTA-STS `testing` ou `enforce` sans certificat de l'hôte
    /// pour `mta-sts.<domaine>` (sonde « dégradé », sous-lot 7b).
    pub sts_uncovered: i64,
    /// Curseur de la page suivante des domaines (aucun : fin).
    pub next: Option<String>,
    /// Curseur de la page suivante des sujets (aucun : fin).
    pub subjects_next: Option<String>,
}

/// Publication d'un domaine lue par l'administrateur (`fn::mail_dkim_key_list`).
#[derive(Debug, Clone, SurrealValue)]
pub struct DomainDns {
    /// État résumé.
    pub state: DomainDnsState,
    /// Code du dernier refus de `lyxal_infra`.
    pub code: Option<String>,
    /// Dernière lecture.
    pub checked_at: MailDatetime,
    /// Dernière déclaration acceptée.
    pub declared_at: Option<MailDatetime>,
}
