/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 7a du programme courrier) : porté de Stalwart `smtp-report`
// (`src/tlsrpt/mod.rs` et `src/tlsrpt/parse.rs`, commit 3adead9, option AGPL de la double
// licence) ; dates rendues en secondes Unix ; `receiving-mx-helo`, `additional-information` et
// `failure-reason-code` non gardés ; bornes ajoutées après la lecture (politiques, détails
// d'échec, longueur d'un texte). Écriture (sous-lot 7c) : `super::write`, écrite pour Lyxal OS.

//! Rapports TLS SMTP (RFC 8460 §4) : lecture du document JSON ; écriture par
//! [`TlsReport::to_json`].

use serde::de::{self, Deserializer, Visitor};
use serde::Deserialize;
use std::fmt;
use std::net::IpAddr;

use super::{ReportError, ReportLimits};

/// Rapport TLS SMTP (RFC 8460 §4).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TlsReport {
    /// Nom de l'organisation qui rapporte (`organization-name`).
    #[serde(rename = "organization-name", default)]
    pub organization_name: Option<String>,
    /// Période (`date-range`).
    #[serde(rename = "date-range")]
    pub date_range: DateRange,
    /// Contact de l'organisation (`contact-info`).
    #[serde(rename = "contact-info", default)]
    pub contact_info: Option<String>,
    /// Identifiant du rapport (`report-id`).
    #[serde(rename = "report-id", default)]
    pub report_id: String,
    /// Résultats par politique appliquée (`policies`).
    #[serde(rename = "policies", default)]
    pub policies: Vec<PolicyResult>,
}

/// Politique appliquée, avec ses nombres de sessions et ses échecs (entrée de `policies`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PolicyResult {
    /// Politique (`policy`).
    #[serde(rename = "policy")]
    pub policy: PolicyDetails,
    /// Nombres de sessions (`summary`).
    #[serde(rename = "summary")]
    pub summary: Summary,
    /// Échecs regroupés (`failure-details`).
    #[serde(rename = "failure-details", default)]
    pub failure_details: Vec<FailureDetails>,
}

/// Description d'une politique (objet `policy`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct PolicyDetails {
    /// Sorte de politique (`policy-type`).
    #[serde(rename = "policy-type")]
    pub policy_type: PolicyType,
    /// Lignes de la politique appliquée (`policy-string`).
    #[serde(rename = "policy-string", default)]
    pub policy_string: Vec<String>,
    /// Domaine de la politique (`policy-domain`).
    #[serde(rename = "policy-domain", default)]
    pub policy_domain: String,
    /// Modèles d'hôtes MX d'une politique MTA-STS (`mx-host`).
    #[serde(rename = "mx-host", default)]
    pub mx_host: Vec<String>,
}

/// Nombres de sessions d'une politique (objet `summary`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub struct Summary {
    /// Sessions TLS établies (`total-successful-session-count`).
    #[serde(rename = "total-successful-session-count", default)]
    pub successful_sessions: u32,
    /// Sessions en échec (`total-failure-session-count`).
    #[serde(rename = "total-failure-session-count", default)]
    pub failed_sessions: u32,
}

/// Sessions en échec d'une même sorte et entre mêmes points (entrée de `failure-details`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct FailureDetails {
    /// Sorte d'échec (`result-type`).
    #[serde(rename = "result-type")]
    pub result_type: FailureType,
    /// Adresse IP du serveur d'envoi (`sending-mta-ip`) ; `None` si vide ou illisible.
    #[serde(
        rename = "sending-mta-ip",
        default,
        deserialize_with = "deserialize_ip"
    )]
    pub sending_mta_ip: Option<IpAddr>,
    /// Nom du MX qui reçoit (`receiving-mx-hostname`).
    #[serde(rename = "receiving-mx-hostname", default)]
    pub receiving_mx_hostname: Option<String>,
    /// Adresse IP du MX qui reçoit (`receiving-ip`) ; `None` si vide ou illisible.
    #[serde(rename = "receiving-ip", default, deserialize_with = "deserialize_ip")]
    pub receiving_ip: Option<IpAddr>,
    /// Nombre de sessions en échec de cette façon (`failed-session-count`).
    #[serde(rename = "failed-session-count", default)]
    pub failed_session_count: u32,
}

/// Période d'un rapport (objet `date-range`), en secondes Unix ; une date illisible vaut 0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub struct DateRange {
    /// Début (`start-datetime`).
    #[serde(rename = "start-datetime", deserialize_with = "deserialize_datetime")]
    pub start: i64,
    /// Fin (`end-datetime`).
    #[serde(rename = "end-datetime", deserialize_with = "deserialize_datetime")]
    pub end: i64,
}

/// Sorte de politique (`policy-type`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub enum PolicyType {
    /// DANE (`tlsa`).
    #[serde(rename = "tlsa")]
    Tlsa,
    /// MTA-STS (`sts`).
    #[serde(rename = "sts")]
    Sts,
    /// Aucune politique trouvée (`no-policy-found`).
    #[serde(rename = "no-policy-found")]
    NoPolicyFound,
    /// Valeur non reconnue.
    #[serde(other)]
    #[default]
    Other,
}

impl PolicyType {
    /// Mot de la sorte (`other` pour une valeur non reconnue).
    pub fn as_str(self) -> &'static str {
        match self {
            PolicyType::Tlsa => "tlsa",
            PolicyType::Sts => "sts",
            PolicyType::NoPolicyFound => "no-policy-found",
            PolicyType::Other => "other",
        }
    }
}

/// Sorte d'échec de la négociation TLS (`result-type`, RFC 8460 §4.3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub enum FailureType {
    /// `starttls-not-supported`.
    #[serde(rename = "starttls-not-supported")]
    StartTlsNotSupported,
    /// `certificate-host-mismatch`.
    #[serde(rename = "certificate-host-mismatch")]
    CertificateHostMismatch,
    /// `certificate-expired`.
    #[serde(rename = "certificate-expired")]
    CertificateExpired,
    /// `certificate-not-trusted`.
    #[serde(rename = "certificate-not-trusted")]
    CertificateNotTrusted,
    /// `validation-failure`.
    #[serde(rename = "validation-failure")]
    ValidationFailure,
    /// `tlsa-invalid`.
    #[serde(rename = "tlsa-invalid")]
    TlsaInvalid,
    /// `dnssec-invalid`.
    #[serde(rename = "dnssec-invalid")]
    DnssecInvalid,
    /// `dane-required`.
    #[serde(rename = "dane-required")]
    DaneRequired,
    /// `sts-policy-fetch-error`.
    #[serde(rename = "sts-policy-fetch-error")]
    StsPolicyFetchError,
    /// `sts-policy-invalid`.
    #[serde(rename = "sts-policy-invalid")]
    StsPolicyInvalid,
    /// `sts-webpki-invalid`.
    #[serde(rename = "sts-webpki-invalid")]
    StsWebpkiInvalid,
    /// Valeur non reconnue.
    #[serde(other)]
    #[default]
    Other,
}

impl FailureType {
    /// Mot de la sorte (`other` pour une valeur non reconnue).
    pub fn as_str(self) -> &'static str {
        match self {
            FailureType::StartTlsNotSupported => "starttls-not-supported",
            FailureType::CertificateHostMismatch => "certificate-host-mismatch",
            FailureType::CertificateExpired => "certificate-expired",
            FailureType::CertificateNotTrusted => "certificate-not-trusted",
            FailureType::ValidationFailure => "validation-failure",
            FailureType::TlsaInvalid => "tlsa-invalid",
            FailureType::DnssecInvalid => "dnssec-invalid",
            FailureType::DaneRequired => "dane-required",
            FailureType::StsPolicyFetchError => "sts-policy-fetch-error",
            FailureType::StsPolicyInvalid => "sts-policy-invalid",
            FailureType::StsWebpkiInvalid => "sts-webpki-invalid",
            FailureType::Other => "other",
        }
    }
}

impl TlsReport {
    /// Lit un document JSON de rapport TLS dans les bornes de `limits`.
    ///
    /// # Errors
    ///
    /// [`ReportError::Parse`] pour un JSON mal formé ou un membre exigé absent (`date-range`, et
    /// dans chaque politique `policy`, `summary`, `policy-type`, `result-type`) ;
    /// [`ReportError::Limits`] au-delà des politiques, des détails d'échec, de la longueur d'un
    /// texte ou de l'imbrication.
    pub fn parse_json(report: &[u8], limits: &ReportLimits) -> Result<Self, ReportError> {
        check_depth(report, limits.max_xml_depth)?;
        let report: TlsReport =
            serde_json::from_slice(report).map_err(|err| ReportError::Parse(err.to_string()))?;
        report.check(limits)?;
        Ok(report)
    }

    fn check(&self, limits: &ReportLimits) -> Result<(), ReportError> {
        if self.policies.len() > limits.max_tls_policies {
            return Err(ReportError::Limits("policies"));
        }
        let text = limits.max_text_bytes;
        let long = |value: &str| value.len() > text;
        if self.organization_name.as_deref().is_some_and(long)
            || self.contact_info.as_deref().is_some_and(long)
            || long(&self.report_id)
        {
            return Err(ReportError::Limits("text"));
        }
        for policy in &self.policies {
            if policy.failure_details.len() > limits.max_failure_details {
                return Err(ReportError::Limits("failure_details"));
            }
            if long(&policy.policy.policy_domain)
                || policy.policy.mx_host.len() > limits.max_failure_details
                || policy.policy.mx_host.iter().any(|host| long(host))
                || policy.policy.policy_string.len() > limits.max_failure_details
                || policy.policy.policy_string.iter().any(|line| long(line))
                || policy
                    .failure_details
                    .iter()
                    .any(|detail| detail.receiving_mx_hostname.as_deref().is_some_and(long))
            {
                return Err(ReportError::Limits("text"));
            }
        }
        Ok(())
    }
}

/// Refuse un document JSON imbriqué au-delà de `max_depth` avant de le lire.
fn check_depth(report: &[u8], max_depth: usize) -> Result<(), ReportError> {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for &byte in report {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'{' | b'[' => {
                depth += 1;
                if depth > max_depth {
                    return Err(ReportError::Limits("depth"));
                }
            }
            b'}' | b']' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    Ok(())
}

fn deserialize_datetime<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: Deserializer<'de>,
{
    let value: String = Deserialize::deserialize(deserializer)?;
    Ok(mail_parser::DateTime::parse_rfc3339(&value).map_or(0, |date| date.to_timestamp()))
}

fn deserialize_ip<'de, D>(deserializer: D) -> Result<Option<IpAddr>, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_option(IpVisitor)
}

struct IpVisitor;

impl<'de> Visitor<'de> for IpVisitor {
    type Value = Option<IpAddr>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("an IP address string or null")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
        Ok(value.parse().ok())
    }

    fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_str(self)
    }
}
