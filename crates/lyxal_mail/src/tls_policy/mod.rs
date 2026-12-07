// SPDX-License-Identifier: AGPL-3.0-only

//! Politiques TLS de l'envoi (lot 7, sous-lot 7b ; plan §5, §7.2) : MTA-STS côté envoi
//! ([`StsResolver`] : découverte par le TXT `_mta-sts`, cache mémoire du nœud et cache partagé
//! `mail_sts_policy`, lecture HTTPS par `lyxal_outbound` ([`OutboundPolicyFetcher`]), relecture
//! par la tâche `mail.sts_refresh` ([`StsRefresher`])), types d'échec TLS de la RFC 8460
//! ([`TlsFailure`]) remis au registre des rapports à émettre, et couverture des noms
//! `mta-sts.<domaine>` de nos domaines par les certificats de l'hôte ([`StsCoverage`], sonde).
//!
//! La syntaxe (TXT, fichier de politique, motifs `mx`) est celle de
//! `lyxal_mail_proto::tls_policy` ; l'application de la politique (MX retenus, TLS exigé ou
//! tenté) est dans le worker d'envoi (`outbound`).
//!
//! DANE (sous-lot 7e, RFC 7672) : [`DaneResolver`] lit, au résolveur local qui valide, les MX,
//! les adresses et les enregistrements TLSA d'un MX et rend sa politique ([`DaneHost`]) ; la
//! vérification du certificat est celle de `lyxal_crypto` (`TlsServerVerification::Dane`).
//! DANE prime sur MTA-STS pour un MX qui a des TLSA (RFC 8461 §2).

mod dane;
mod sts;

pub use dane::{DaneDomain, DaneHost, DaneNextHop, DanePolicy, DaneResolver, MAX_POLICY_LINE};
pub use sts::{
    AppliedPolicy, OutboundPolicyFetcher, PolicyFetcher, StsLookup, StsRefreshReport, StsRefresher,
    StsResolver, MEMORY_CACHE_ENTRIES, MEMORY_CACHE_TTL,
};

use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

use crate::net::CertificateFailure;

/// Type d'échec d'une session TLS (RFC 8460 §4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TlsFailure {
    /// `STARTTLS` non annoncé ou refusé.
    StarttlsNotSupported,
    /// Le certificat ne couvre pas le nom du MX.
    CertificateHostMismatch,
    /// Certificat expiré ou pas encore valable.
    CertificateExpired,
    /// Chaîne qui ne mène à aucune autorité reconnue.
    CertificateNotTrusted,
    /// Autre échec de la négociation ou de la vérification ; MX hors des motifs d'une politique
    /// `enforce`.
    ValidationFailure,
    /// Politique MTA-STS annoncée par le DNS mais illisible (réseau, statut, délai, taille).
    StsPolicyFetchError,
    /// Politique MTA-STS lue mais invalide (syntaxe, type de contenu).
    StsPolicyInvalid,
    /// Certificat du serveur de politique refusé (non distingué par `lyxal_outbound` : compté
    /// en `sts-policy-fetch-error`, décision du sous-lot 7b).
    StsWebpkiInvalid,
    /// DANE : enregistrements TLSA signés présents mais tous inutilisables ou mal formés.
    TlsaInvalid,
    /// DANE : aucune réponse validée pour les TLSA d'un MX dont les adresses sont signées
    /// (réponse `Bogus` du résolveur, panne).
    DnssecInvalid,
}

impl TlsFailure {
    /// Tous les types, dans l'ordre des mesures.
    pub const ALL: [TlsFailure; 10] = [
        Self::StarttlsNotSupported,
        Self::CertificateHostMismatch,
        Self::CertificateExpired,
        Self::CertificateNotTrusted,
        Self::ValidationFailure,
        Self::StsPolicyFetchError,
        Self::StsPolicyInvalid,
        Self::StsWebpkiInvalid,
        Self::TlsaInvalid,
        Self::DnssecInvalid,
    ];

    /// Nom de la RFC 8460 (`result-type`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::StarttlsNotSupported => "starttls-not-supported",
            Self::CertificateHostMismatch => "certificate-host-mismatch",
            Self::CertificateExpired => "certificate-expired",
            Self::CertificateNotTrusted => "certificate-not-trusted",
            Self::ValidationFailure => "validation-failure",
            Self::StsPolicyFetchError => "sts-policy-fetch-error",
            Self::StsPolicyInvalid => "sts-policy-invalid",
            Self::StsWebpkiInvalid => "sts-webpki-invalid",
            Self::TlsaInvalid => "tlsa-invalid",
            Self::DnssecInvalid => "dnssec-invalid",
        }
    }

    /// Type d'un certificat refusé.
    pub fn of_certificate(failure: CertificateFailure) -> Self {
        match failure {
            CertificateFailure::HostMismatch => Self::CertificateHostMismatch,
            CertificateFailure::Expired => Self::CertificateExpired,
            CertificateFailure::NotTrusted => Self::CertificateNotTrusted,
            CertificateFailure::Other => Self::ValidationFailure,
        }
    }

    fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|known| *known == self)
            .unwrap_or(0)
    }
}

/// Compteurs par type d'échec (mesures).
#[derive(Debug, Default)]
pub(crate) struct FailureCounters([std::sync::atomic::AtomicU64; 10]);

impl FailureCounters {
    pub(crate) fn add(&self, failure: TlsFailure) {
        self.0[failure.index()].fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn snapshot(&self, prefix: &str, out: &mut std::collections::BTreeMap<String, u64>) {
        for failure in TlsFailure::ALL {
            out.insert(
                format!("{prefix}.{}", failure.as_str()),
                self.0[failure.index()].load(Ordering::Relaxed),
            );
        }
    }
}

/// Domaines actifs en MTA-STS `testing` ou `enforce` dont le nom `mta-sts.<domaine>` n'est
/// couvert par aucun certificat de l'hôte (rien n'est publié pour eux) : compté par la tâche
/// `mail.dkim_provision` à chaque passage complet de la publication DNS (`fn::mail_dns_sync`),
/// lu par la sonde. Une copie partage le compte de l'original ; `-1` : aucun passage encore.
#[derive(Clone, Debug)]
pub struct StsCoverage(Arc<AtomicI64>);

impl Default for StsCoverage {
    fn default() -> Self {
        Self(Arc::new(AtomicI64::new(-1)))
    }
}

impl StsCoverage {
    /// Compte vide (aucun passage).
    pub fn new() -> Self {
        Self::default()
    }

    /// Compte d'un passage complet.
    pub fn set(&self, uncovered: u64) {
        self.0.store(
            i64::try_from(uncovered).unwrap_or(i64::MAX),
            Ordering::Relaxed,
        );
    }

    /// Domaines non couverts au dernier passage complet (`None` : aucun passage).
    pub fn uncovered(&self) -> Option<u64> {
        u64::try_from(self.0.load(Ordering::Relaxed)).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noms_de_la_rfc() {
        assert_eq!(
            TlsFailure::StarttlsNotSupported.as_str(),
            "starttls-not-supported"
        );
        assert_eq!(
            TlsFailure::of_certificate(CertificateFailure::Expired),
            TlsFailure::CertificateExpired
        );
        let counters = FailureCounters::default();
        counters.add(TlsFailure::StsPolicyInvalid);
        let mut out = std::collections::BTreeMap::new();
        counters.snapshot("tls_failures", &mut out);
        assert_eq!(out["tls_failures.sts-policy-invalid"], 1);
        assert_eq!(out.len(), 10);
        assert_eq!(TlsFailure::TlsaInvalid.as_str(), "tlsa-invalid");
        assert_eq!(TlsFailure::DnssecInvalid.as_str(), "dnssec-invalid");
        let coverage = StsCoverage::new();
        assert_eq!(coverage.uncovered(), None);
        coverage.clone().set(2);
        assert_eq!(coverage.uncovered(), Some(2));
    }
}
