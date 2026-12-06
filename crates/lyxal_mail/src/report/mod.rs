// SPDX-License-Identifier: AGPL-3.0-only

//! Rapports DMARC et TLS reçus (plan du lot 7, sous-lot 7a, §6).
//!
//! Un message adressé à l'adresse de rapport d'un domaine (`fn::mail_recipient_resolve` :
//! sorte `report`) n'est déposé dans aucune boîte : après l'analyse antivirus de la chaîne de
//! remise ([`crate::delivery::Reception`]), [`ReportIngest::ingest`] le lit hors de la boucle
//! asynchrone par `lyxal_mail_proto::report` (dans les bornes de [`ReportLimits`]), contrôle que
//! le rapport porte sur ce domaine (ou l'un de ses sous-domaines), puis l'inscrit par la session
//! système de l'hôte : `fn::mail_report_open`, `fn::mail_report_rows` par lots de
//! [`ROWS_PER_BATCH`] lignes, `fn::mail_report_close`. Les règles (période, idempotence, limite
//! du jour, contrôle des lignes par `lyxal_core`) restent dans SurrealQL.
//!
//! Issue pour l'expéditeur : un rapport illisible, étranger au domaine, incohérent, déjà inscrit
//! ou au-delà de la limite du jour est **accepté** (réponse `250`) et compté, jamais renvoyé à
//! son émetteur ; seule une panne de la base rend un refus temporaire (`451`), après lequel le
//! nouvel essai reprend le rapport resté ouvert (lignes réécrites sur les mêmes identifiants).
//!
//! Rien n'est journalisé du contenu d'un rapport (émetteur, adresses IP, domaines) : les
//! compteurs ([`ReportIngest::snapshot`]) portent seulement des issues et des raisons.
//!
//! Rapports à émettre (sous-lot 7b) : registre du nœud des connexions TLS de l'envoi
//! ([`ReportLedger`]) et son worker d'écriture ([`ReportLedgerWorker`]), dans [`ledger`].

pub mod ledger;
pub mod send;

pub use ledger::{
    Endpoints, LedgerFlush, LedgerStats, ReportLedger, ReportLedgerWorker, TallyPolicy,
};
pub use send::{
    OutboundReportPoster, ReportIdentity, ReportPoster, ReportSendReport, ReportSender,
};

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use bytes::Bytes;
pub use lyxal_mail_proto::report::ReportLimits;
use lyxal_mail_proto::report::{
    dmarc::AggregateReport, read_message, tlsrpt::TlsReport, Report, ReportError,
};
use lyxal_surreal::ToSql;

use crate::error::{MailError, MailResult};
use crate::models::{
    DmarcDkimAuth, DmarcReportRow, DmarcRowAuth, DmarcRowsParams, DmarcSpfAuth, MailDatetime,
    MailRecordId, RecipientKind, ReportCloseParams, ReportKind, ReportOpenParams, ReportOpenState,
    ReportPeriod, ReportPolicy, ReportReporter, ResolvedRecipient, TlsFailureDetail, TlsReportRow,
    TlsRowsParams,
};
use crate::store::MailStore;

/// Lignes écrites au plus par appel de `fn::mail_report_rows`.
pub const ROWS_PER_BATCH: usize = 500;
/// Résultats DKIM gardés par ligne DMARC.
const MAX_DKIM_AUTH: usize = 5;
/// Résultats SPF gardés par ligne DMARC.
const MAX_SPF_AUTH: usize = 1;
/// MX gardés par ligne TLS.
const MAX_MX_HOSTS: usize = 32;
/// Longueur gardée d'un nom (domaine, sélecteur, MX), en caractères.
const MAX_NAME_CHARS: usize = 255;
/// Longueur maximale d'une adresse de contact gardée, en caractères.
const MAX_CONTACT_CHARS: usize = 254;
/// Nom d'émetteur d'un rapport TLS qui n'en porte pas.
const UNNAMED_REPORTER: &str = "unspecified";

/// Adresse de rapport acceptée pour une transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportTarget {
    /// Adresse de rapport (forme inscrite).
    pub address: String,
    /// Sorte de rapport attendue.
    pub kind: ReportKind,
    /// Domaine de courrier (forme ASCII).
    pub domain: String,
    /// Fiche du domaine.
    pub domain_id: MailRecordId,
    /// Organisation du domaine.
    pub tenant: MailRecordId,
}

impl ReportTarget {
    /// Adresse de rapport d'un destinataire résolu (`kind` `report`) ; `None` pour une autre
    /// sorte, ou une résolution incomplète.
    pub fn from_resolved(resolved: &ResolvedRecipient) -> Option<Self> {
        if resolved.kind != RecipientKind::Report {
            return None;
        }
        Some(Self {
            address: resolved.address.clone(),
            kind: resolved.report_kind?,
            domain: resolved.domain.clone(),
            domain_id: resolved.domain_id.clone()?,
            tenant: resolved.tenant.clone(),
        })
    }
}

/// Issue d'un rapport reçu (le message est accepté dans tous les cas).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportOutcome {
    /// Rapport inscrit et clos.
    Recorded,
    /// Rapport déjà inscrit (nouvel envoi de l'émetteur) : rien n'est écrit.
    Duplicate,
    /// Limite des rapports du domaine pour le jour UTC atteinte : rien n'est écrit.
    Limited,
    /// Rapport écarté ; raison stable (`message`, `not_found`, `parse`, `decompress`,
    /// `too_large`, `limits`, `timeout`, `foreign_domain`, `invalid`).
    Discarded(&'static str),
}

/// Raisons d'un rapport écarté, dans l'ordre des compteurs.
const DISCARD_REASONS: [&str; 9] = [
    "message",
    "not_found",
    "parse",
    "decompress",
    "too_large",
    "limits",
    "timeout",
    "foreign_domain",
    "invalid",
];

/// Compteurs du nœud (aucune donnée de rapport).
#[derive(Default)]
struct ReportCounters {
    recorded_dmarc: AtomicU64,
    recorded_tls: AtomicU64,
    duplicate: AtomicU64,
    limited: AtomicU64,
    rows: AtomicU64,
    failed: AtomicU64,
    discarded: [AtomicU64; DISCARD_REASONS.len()],
}

/// Lecture et inscription des rapports reçus d'un nœud.
#[derive(Clone)]
pub struct ReportIngest {
    limits: Arc<ReportLimits>,
    counters: Arc<ReportCounters>,
}

impl Default for ReportIngest {
    fn default() -> Self {
        Self::new(ReportLimits::default())
    }
}

/// Partie du rapport à inscrire.
enum Prepared {
    Dmarc {
        open: ReportOpenParams,
        rows: Vec<DmarcReportRow>,
    },
    Tls {
        open: ReportOpenParams,
        rows: Vec<TlsReportRow>,
    },
}

impl ReportIngest {
    /// Lecture dans les bornes `limits` (configuration `[reports]` de l'hôte).
    pub fn new(limits: ReportLimits) -> Self {
        Self {
            limits: Arc::new(limits),
            counters: Arc::new(ReportCounters::default()),
        }
    }

    /// Bornes de lecture.
    pub fn limits(&self) -> &ReportLimits {
        &self.limits
    }

    /// Compteurs du nœud, pour `/metrics` (`report_*`).
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        let counters = &self.counters;
        let mut values = BTreeMap::new();
        for (name, counter) in [
            ("report_recorded_dmarc", &counters.recorded_dmarc),
            ("report_recorded_tls", &counters.recorded_tls),
            ("report_duplicate", &counters.duplicate),
            ("report_limited", &counters.limited),
            ("report_rows", &counters.rows),
            ("report_failed", &counters.failed),
        ] {
            values.insert(name.to_string(), counter.load(Ordering::Relaxed));
        }
        for (reason, counter) in DISCARD_REASONS.iter().zip(&counters.discarded) {
            values.insert(
                format!("report_discarded_{reason}"),
                counter.load(Ordering::Relaxed),
            );
        }
        values
    }

    /// Lit le rapport de `raw` (message reçu, octets d'origine) et l'inscrit pour `target` ;
    /// `authenticated` : le message est authentifié par DMARC.
    ///
    /// # Errors
    ///
    /// Panne de la base (ou lecture interrompue) : l'appelant rend un refus temporaire.
    pub async fn ingest(
        &self,
        store: &MailStore,
        target: &ReportTarget,
        raw: Bytes,
        authenticated: bool,
    ) -> MailResult<ReportOutcome> {
        let result = self.record(store, target, raw, authenticated).await;
        let counters = &self.counters;
        match &result {
            Ok(ReportOutcome::Recorded) => match target.kind {
                ReportKind::Dmarc => counters.recorded_dmarc.fetch_add(1, Ordering::Relaxed),
                ReportKind::Tls => counters.recorded_tls.fetch_add(1, Ordering::Relaxed),
            },
            Ok(ReportOutcome::Duplicate) => counters.duplicate.fetch_add(1, Ordering::Relaxed),
            Ok(ReportOutcome::Limited) => counters.limited.fetch_add(1, Ordering::Relaxed),
            Ok(ReportOutcome::Discarded(reason)) => {
                let index = DISCARD_REASONS
                    .iter()
                    .position(|known| known == reason)
                    .unwrap_or(DISCARD_REASONS.len() - 1);
                tracing::info!(kind = target.kind.as_str(), reason, "rapport reçu écarté");
                counters.discarded[index].fetch_add(1, Ordering::Relaxed)
            }
            Err(error) => {
                tracing::warn!(kind = target.kind.as_str(), code = %error.code(), "rapport reçu non inscrit : refus temporaire");
                counters.failed.fetch_add(1, Ordering::Relaxed)
            }
        };
        result
    }

    async fn record(
        &self,
        store: &MailStore,
        target: &ReportTarget,
        raw: Bytes,
        authenticated: bool,
    ) -> MailResult<ReportOutcome> {
        let kind = match target.kind {
            ReportKind::Dmarc => lyxal_mail_proto::report::ReportKind::Dmarc,
            ReportKind::Tls => lyxal_mail_proto::report::ReportKind::Tls,
        };
        let limits = self.limits.clone();
        let read = tokio::task::spawn_blocking(move || read_message(&raw, kind, &limits))
            .await
            .map_err(|_| MailError::Unavailable("lecture d'un rapport interrompue".to_string()))?;
        let report = match read {
            Ok(report) => report,
            Err(error) => return Ok(ReportOutcome::Discarded(discard_reason(&error))),
        };
        let prepared = match prepare(report, target, authenticated) {
            Some(prepared) => prepared,
            None => return Ok(ReportOutcome::Discarded("foreign_domain")),
        };
        let (open, rows) = match &prepared {
            Prepared::Dmarc { open, rows } => (open.clone(), rows.len()),
            Prepared::Tls { open, rows } => (open.clone(), rows.len()),
        };
        let opened = match store.report_open(open).await {
            Ok(opened) => opened,
            Err(error) => return refused(MailError::from(error)),
        };
        let report = match (opened.state, opened.report) {
            (ReportOpenState::Duplicate, _) => return Ok(ReportOutcome::Duplicate),
            (ReportOpenState::Limited, _) | (ReportOpenState::Open, None) => {
                return Ok(ReportOutcome::Limited)
            }
            (ReportOpenState::Open, Some(report)) => report.to_sql(),
        };
        // Lignes par lots, depuis le rang 0 (un rapport repris réécrit ses lignes à l'identique)
        let mut offset = 0usize;
        while offset < rows {
            let end = (offset + ROWS_PER_BATCH).min(rows);
            let written = match &prepared {
                Prepared::Dmarc { rows, .. } => {
                    store
                        .report_rows_dmarc(DmarcRowsParams {
                            report: report.clone(),
                            offset: offset as i64,
                            rows: rows[offset..end].to_vec(),
                        })
                        .await
                }
                Prepared::Tls { rows, .. } => {
                    store
                        .report_rows_tls(TlsRowsParams {
                            report: report.clone(),
                            offset: offset as i64,
                            rows: rows[offset..end].to_vec(),
                        })
                        .await
                }
            };
            if let Err(error) = written {
                return refused(MailError::from(error));
            }
            self.counters
                .rows
                .fetch_add((end - offset) as u64, Ordering::Relaxed);
            offset = end;
        }
        match store.report_close(ReportCloseParams { report }).await {
            Ok(_) => Ok(ReportOutcome::Recorded),
            Err(error) => refused(MailError::from(error)),
        }
    }
}

/// Refus de la base : rapport incohérent ou paramètres refusés par `lyxal_core` → écarté ;
/// rapport clos entre-temps par un autre nœud → déjà inscrit ; toute autre erreur → panne.
fn refused(error: MailError) -> MailResult<ReportOutcome> {
    if !error.is_business() {
        return Err(error);
    }
    match error.code().as_str() {
        "MAIL_REPORT_INVALID" | "MAIL_INVALID_PARAMETERS" | "MAIL_DOMAIN_NOT_FOUND" => {
            Ok(ReportOutcome::Discarded("invalid"))
        }
        "MAIL_REPORT_NOT_FOUND" => Ok(ReportOutcome::Duplicate),
        _ => Err(error),
    }
}

/// Raison stable d'une lecture en échec.
fn discard_reason(error: &ReportError) -> &'static str {
    error.reason()
}

/// Vrai si `name` est le domaine `domain` ou l'un de ses sous-domaines (casse et point final
/// ignorés).
fn covers(domain: &str, name: &str) -> bool {
    let name = name.trim().trim_end_matches('.').to_ascii_lowercase();
    name == domain
        || name
            .strip_suffix(domain)
            .is_some_and(|prefix| prefix.ends_with('.'))
}

/// Texte non vide, coupé à `max` caractères.
fn name(value: &str, max: usize) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.chars().take(max).collect())
}

/// Adresse de contact gardée seulement si elle tient dans la borne.
fn contact(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.chars().count() <= MAX_CONTACT_CHARS)
        .map(str::to_string)
}

/// Horodatage d'un nombre de secondes depuis l'époque Unix.
fn datetime(seconds: i64) -> MailDatetime {
    MailDatetime::from_timestamp(seconds, 0).unwrap_or_default()
}

/// Paramètres d'inscription du rapport lu ; `None` s'il ne porte pas sur le domaine.
fn prepare(report: Report, target: &ReportTarget, authenticated: bool) -> Option<Prepared> {
    let domain = target.domain.to_ascii_lowercase();
    match report {
        Report::Dmarc(report) => {
            if !covers(&domain, &report.policy_published.domain) {
                return None;
            }
            Some(dmarc(*report, target, authenticated))
        }
        Report::Tls(report) => {
            if !report
                .policies
                .iter()
                .all(|policy| covers(&domain, &policy.policy.policy_domain))
            {
                return None;
            }
            Some(tls(*report, target, authenticated))
        }
    }
}

fn dmarc(report: AggregateReport, target: &ReportTarget, authenticated: bool) -> Prepared {
    let metadata = &report.report_metadata;
    let published = &report.policy_published;
    let open = ReportOpenParams {
        domain: target.domain_id.to_sql(),
        kind: ReportKind::Dmarc,
        reporter: ReportReporter {
            org_name: metadata.org_name.trim().to_string(),
            contact: contact(Some(&metadata.email)),
            report_id: metadata.report_id.trim().to_string(),
        },
        period: ReportPeriod {
            begin: datetime(i64::try_from(metadata.date_range.begin).unwrap_or(i64::MAX)),
            end: datetime(i64::try_from(metadata.date_range.end).unwrap_or(i64::MAX)),
        },
        policy: Some(ReportPolicy {
            p: published.p.as_str().map(str::to_string),
            sp: published.sp.as_str().map(str::to_string),
            pct: published.pct.filter(|pct| *pct <= 100).map(i64::from),
            adkim: published.adkim.map(|a| a.as_str().to_string()),
            aspf: published.aspf.map(|a| a.as_str().to_string()),
        }),
        authenticated,
        rows_expected: report.records.len() as i64,
    };
    let rows = report
        .records
        .iter()
        .map(|record| DmarcReportRow {
            source_ip: record.row.source_ip.map(|ip| ip.to_string()),
            count: i64::from(record.row.count),
            disposition: record.row.policy_evaluated.disposition.as_str().to_string(),
            dkim: record.row.policy_evaluated.dkim.as_str().to_string(),
            spf: record.row.policy_evaluated.spf.as_str().to_string(),
            header_from: name(&record.identifiers.header_from, MAX_NAME_CHARS),
            envelope_from: name(&record.identifiers.envelope_from, MAX_NAME_CHARS),
            auth: DmarcRowAuth {
                dkim: record
                    .auth_results
                    .dkim
                    .iter()
                    .take(MAX_DKIM_AUTH)
                    .map(|auth| DmarcDkimAuth {
                        domain: name(&auth.domain, MAX_NAME_CHARS),
                        selector: name(&auth.selector, MAX_NAME_CHARS),
                        result: auth.result.as_str().to_string(),
                    })
                    .collect(),
                spf: record
                    .auth_results
                    .spf
                    .iter()
                    .take(MAX_SPF_AUTH)
                    .map(|auth| DmarcSpfAuth {
                        domain: name(&auth.domain, MAX_NAME_CHARS),
                        scope: auth.scope.as_str().to_string(),
                        result: auth.result.as_str().to_string(),
                    })
                    .collect(),
            },
        })
        .collect();
    Prepared::Dmarc { open, rows }
}

fn tls(report: TlsReport, target: &ReportTarget, authenticated: bool) -> Prepared {
    let open = ReportOpenParams {
        domain: target.domain_id.to_sql(),
        kind: ReportKind::Tls,
        reporter: ReportReporter {
            org_name: report
                .organization_name
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .unwrap_or(UNNAMED_REPORTER)
                .to_string(),
            contact: contact(report.contact_info.as_deref()),
            report_id: report.report_id.trim().to_string(),
        },
        period: ReportPeriod {
            begin: datetime(report.date_range.start),
            end: datetime(report.date_range.end),
        },
        policy: None,
        authenticated,
        rows_expected: report.policies.len() as i64,
    };
    let rows = report
        .policies
        .iter()
        .map(|result| TlsReportRow {
            policy_type: result.policy.policy_type.as_str().to_string(),
            policy_domain: name(&result.policy.policy_domain, MAX_NAME_CHARS),
            mx_host: result
                .policy
                .mx_host
                .iter()
                .filter_map(|host| name(host, MAX_NAME_CHARS))
                .take(MAX_MX_HOSTS)
                .collect(),
            success: i64::from(result.summary.successful_sessions),
            failure: i64::from(result.summary.failed_sessions),
            details: result
                .failure_details
                .iter()
                .map(|detail| TlsFailureDetail {
                    result_type: detail.result_type.as_str().to_string(),
                    sending_ip: detail.sending_mta_ip.map(|ip| ip.to_string()),
                    receiving_mx: detail
                        .receiving_mx_hostname
                        .as_deref()
                        .and_then(|host| name(host, MAX_NAME_CHARS)),
                    receiving_ip: detail.receiving_ip.map(|ip| ip.to_string()),
                    count: i64::from(detail.failed_session_count),
                })
                .collect(),
        })
        .collect();
    Prepared::Tls { open, rows }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_report_covers_its_domain_and_subdomains_only() {
        assert!(covers("alpha.test", "Alpha.Test."));
        assert!(covers("alpha.test", "mail.alpha.test"));
        assert!(!covers("alpha.test", "xalpha.test"));
        assert!(!covers("alpha.test", "beta.test"));
        assert!(!covers("alpha.test", ""));
    }

    #[test]
    fn names_are_trimmed_and_bounded() {
        assert_eq!(name("  ", 10), None);
        assert_eq!(name(" a.test ", 10).as_deref(), Some("a.test"));
        assert_eq!(
            name(&"é".repeat(300), MAX_NAME_CHARS)
                .unwrap()
                .chars()
                .count(),
            255
        );
        assert_eq!(contact(Some(&"a".repeat(255))), None);
        assert_eq!(contact(Some(" x@y.test ")).as_deref(), Some("x@y.test"));
    }
}
