//! Passe de réconciliation d'une zone (plan §3.2), essais des comptes et vérification de la
//! publication : le dialogue avec l'hébergeur et le DNS, autour des fonctions SurrealQL du worker
//! qui portent toutes les règles (propriété, conflits, seuils, approbation, mode observation,
//! journal).
//!
//! Une passe : réservation de la zone (`fn::infra_zone_claim`) → statut et serveurs de noms chez
//! l'hébergeur, rattachement à la zone parente → photo de tous les enregistrements →
//! `fn::infra_zone_observe` → `fn::infra_zone_plan` (zone en observation ou bloquée : arrêt) →
//! `fn::infra_zone_apply_begin` (intentions notées avant l'appel) → **une** modification groupée
//! chez l'hébergeur (refusée en bloc : reprise changement par changement pour isoler la valeur
//! fautive) → `fn::infra_zone_apply_result` → `fn::infra_zone_release`. Un arrêt entre l'écriture
//! et son résultat laisse des intentions `sent` : la passe suivante relit la zone et retrouve les
//! écritures par leur marque `lyxal:` (aucun doublon). La vérification de la publication est faite
//! par la tâche `infra.tick`, à l'échéance que fixe le SurrealQL (30 s après l'écriture, puis
//! espacée).

use lyxal_runtime::worker::CancellationToken;
use lyxal_secrets::{ClientRead, SecretsClient};
use lyxal_surreal::ToSql;
use std::sync::Arc;

use crate::error::{InfraError, InfraResult};
use crate::metrics::InfraMetrics;
use crate::models::{
    AccountDue, AccountState, AccountTestResultParams, ApplyBeginParams, ApplyOutcome,
    ApplyResultParams, ChangeAction, PassOutcome, PlanReason, RecordState, SentChange,
    SettingsGetParams, VerifyResultParams, WorkerBatchParams, ZoneClaim, ZoneClaimParams,
    ZoneClaimRefParams, ZoneObserveParams, ZoneReleaseParams, ZoneRenewParams,
};
use crate::provider::{
    DnsProvider, ProviderAccount, ProviderError, ProviderErrorClass, ProviderRegistry, ZoneRef,
    CODE_AUTH, CODE_RESPONSE_INVALID,
};
use crate::store::InfraStore;
use crate::verify::Verifier;
use crate::MODULE_ID;

/// Durée de la réservation d'une zone (renouvelée avant l'écriture).
const CLAIM_SECONDS: i64 = 300;
/// Codes qu'accepte `fn::infra_zone_release` pour une passe en échec.
const RELEASE_CODES: &[&str] = &[
    "INFRA_PROVIDER_AUTH",
    "INFRA_PROVIDER_REJECTED",
    "INFRA_PROVIDER_NOT_FOUND",
    "INFRA_PROVIDER_QUOTA",
    "INFRA_PROVIDER_RATE_LIMITED",
    "INFRA_PROVIDER_UNAVAILABLE",
    "INFRA_PROVIDER_RESPONSE_INVALID",
    "INFRA_CREDENTIALS_UNAVAILABLE",
    "INFRA_DNS_UNAVAILABLE",
    "INFRA_ZONE_PLAN_STALE",
    "INFRA_WRITE_FORBIDDEN",
];
/// Codes d'une passe en échec qu'une nouvelle tentative peut lever sans intervention humaine.
const RETRYABLE_CODES: &[&str] = &[
    "INFRA_PROVIDER_RATE_LIMITED",
    "INFRA_PROVIDER_UNAVAILABLE",
    "INFRA_PROVIDER_RESPONSE_INVALID",
    "INFRA_CREDENTIALS_UNAVAILABLE",
    "INFRA_DNS_UNAVAILABLE",
    "INFRA_ZONE_PLAN_STALE",
];

/// Vrai si une passe en échec avec ce code peut réussir à la tentative suivante.
pub fn retryable_code(code: &str) -> bool {
    RETRYABLE_CODES.contains(&code)
}

/// Raison d'une passe non faite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    /// Clé maîtresse du coffre-fort absente sur ce nœud : aucune clé d'hébergeur lisible.
    MasterKeyMissing,
    /// Zone déjà réservée par une autre passe.
    Busy,
    /// Zone détachée depuis la demande.
    ZoneNotFound,
    /// Arrêt demandé avant le début de la passe.
    Cancelled,
}

impl SkipReason {
    /// Nom court (résultat de la tâche).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::MasterKeyMissing => "master_key_missing",
            Self::Busy => "busy",
            Self::ZoneNotFound => "zone_not_found",
            Self::Cancelled => "cancelled",
        }
    }
}

/// Bilan d'une passe (nombres et codes, jamais de nom).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PassReport {
    /// Issue (absente : passe non faite).
    pub outcome: Option<PassOutcome>,
    /// Raison d'une passe non faite.
    pub skipped: Option<SkipReason>,
    /// Code d'une passe en échec.
    pub code: Option<String>,
    /// Lignes lues chez l'hébergeur.
    pub observed: i64,
    /// Changements du plan.
    pub planned: usize,
    /// Conflits du plan.
    pub conflicts: usize,
    /// Écritures faites.
    pub done: i64,
    /// Écritures refusées.
    pub failed: i64,
    /// Modifications groupées envoyées (reprises changement par changement comprises).
    pub requests: usize,
}

impl PassReport {
    fn skipped(reason: SkipReason) -> Self {
        Self {
            skipped: Some(reason),
            ..Self::default()
        }
    }

    /// Vrai si la passe a échoué d'une façon qu'une nouvelle tentative peut lever.
    pub fn is_retryable_failure(&self) -> bool {
        self.outcome == Some(PassOutcome::Failed)
            && self.code.as_deref().is_some_and(retryable_code)
    }
}

/// Bilan des essais de comptes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccountTestReport {
    /// Comptes essayés.
    pub tested: u64,
    /// Clés acceptées.
    pub ok: u64,
    /// Essais en échec.
    pub failed: u64,
}

/// Bilan des vérifications de publication.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VerifyReport {
    /// Enregistrements vérifiés.
    pub checked: u64,
    /// Devenus publiés.
    pub published: u64,
    /// En échec (`INFRA_DNS_NOT_PUBLISHED`).
    pub timeout: u64,
    /// Serveurs faisant autorité injoignables.
    pub unavailable: u64,
}

/// Arrêt d'une passe : échec à noter sur la zone, ou erreur qui empêche de la libérer (la
/// réservation expire d'elle-même).
#[allow(clippy::large_enum_variant)] // erreur commune de lyxal_surreal, déjà grande
enum PassStop {
    Failed(String),
    Error(InfraError),
}

impl From<ProviderError> for PassStop {
    fn from(error: ProviderError) -> Self {
        Self::Failed(error.code.to_string())
    }
}

impl From<lyxal_surreal::LyxalSurrealError> for PassStop {
    fn from(error: lyxal_surreal::LyxalSurrealError) -> Self {
        let error = InfraError::from(error);
        let code = error.code();
        if RELEASE_CODES.contains(&code.as_str()) {
            Self::Failed(code)
        } else {
            Self::Error(error)
        }
    }
}

/// Passe de réconciliation, essais des comptes et vérifications : session système de l'hôte
/// (`InfraStore`), coffre-fort (absent sans clé maîtresse), fournisseurs, vérification DNS.
#[derive(Clone)]
pub struct Reconciler {
    store: InfraStore,
    secrets: Option<SecretsClient>,
    providers: ProviderRegistry,
    verifier: Verifier,
    metrics: InfraMetrics,
}

impl std::fmt::Debug for Reconciler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Reconciler")
            .field("credentials", &self.secrets.is_some())
            .finish_non_exhaustive()
    }
}

impl Reconciler {
    /// `secrets` : client du coffre-fort annoncé comme `lyxal_infra` (absent sans clé
    /// maîtresse : rien n'est appelé chez l'hébergeur).
    pub fn new(
        store: InfraStore,
        secrets: Option<SecretsClient>,
        providers: ProviderRegistry,
        verifier: Verifier,
        metrics: InfraMetrics,
    ) -> Self {
        Self {
            store,
            secrets,
            providers,
            verifier,
            metrics,
        }
    }

    /// Clé maîtresse du coffre-fort présente (clés d'hébergeur lisibles).
    pub fn has_credentials(&self) -> bool {
        self.secrets.is_some()
    }

    /// Store de la session système.
    pub fn store(&self) -> &InfraStore {
        &self.store
    }

    /// Mesures.
    pub fn metrics(&self) -> &InfraMetrics {
        &self.metrics
    }

    async fn requests_per_second(&self) -> InfraResult<u32> {
        let settings = self
            .store
            .settings_get(SettingsGetParams::default())
            .await?;
        Ok(u32::try_from(settings.requests_per_second.clamp(1, 1000)).unwrap_or(5))
    }

    /// Fournisseur d'un compte, clé lue dans le coffre-fort (lecture tracée).
    async fn provider(
        &self,
        secrets: &SecretsClient,
        account: &str,
        provider: &str,
        credentials_path: &str,
        settings: &crate::models::ScalewaySettings,
        requests_per_second: u32,
    ) -> Result<Arc<dyn DnsProvider>, ProviderError> {
        let revealed = secrets
            .read(ClientRead {
                tenant: None,
                path: credentials_path.to_string(),
                label: None,
            })
            .await
            .map_err(|error| {
                ProviderError::credentials(format!("lecture refusée ({})", error.code()))
            })?;
        self.providers.build(
            ProviderAccount {
                account,
                provider,
                settings,
                requests_per_second,
            },
            revealed.value,
        )
    }

    /// Une passe de la zone `zone` (`infra_zone:<clé>`). Une passe en échec est notée sur la
    /// zone (et sur le compte si la clé est refusée) et rendue avec son code ; une erreur
    /// (`Err`) n'est rendue que si la zone n'a pas pu être libérée (sa réservation expire).
    pub async fn reconcile_zone(
        &self,
        zone: &str,
        cancellation: &CancellationToken,
    ) -> InfraResult<PassReport> {
        let Some(secrets) = &self.secrets else {
            self.metrics.pass(None);
            return Ok(PassReport::skipped(SkipReason::MasterKeyMissing));
        };
        if cancellation.is_cancelled() {
            self.metrics.pass(None);
            return Ok(PassReport::skipped(SkipReason::Cancelled));
        }
        let claim = match self
            .store
            .zone_claim(ZoneClaimParams {
                zone: zone.to_string(),
                ttl_seconds: Some(CLAIM_SECONDS),
                language: None,
            })
            .await
        {
            Ok(claim) => claim,
            // Réservée par une autre passe, ou réservation simultanée (conflit d'écriture)
            Err(error)
                if error.is_business_code("INFRA_ZONE_CLAIM_LOST")
                    || error.is_transient_conflict() =>
            {
                self.metrics.pass(None);
                return Ok(PassReport::skipped(SkipReason::Busy));
            }
            Err(error) if error.is_business_code("INFRA_ZONE_NOT_FOUND") => {
                self.metrics.pass(None);
                return Ok(PassReport::skipped(SkipReason::ZoneNotFound));
            }
            Err(error) => return Err(error.into()),
        };
        let mut report = PassReport::default();
        let (outcome, code) = match self.pass(secrets, &claim, &mut report).await {
            Ok(outcome) => (outcome, None),
            Err(PassStop::Failed(code)) => (PassOutcome::Failed, Some(code)),
            Err(PassStop::Error(error)) => {
                tracing::warn!(zone = %claim.zone.to_sql(), code = %error.code(), "passe interrompue, réservation laissée à expirer");
                self.metrics.pass(Some(PassOutcome::Failed));
                return Err(error);
            }
        };
        self.store
            .zone_release(ZoneReleaseParams {
                zone: claim.zone.to_sql(),
                claim: claim.claim.clone(),
                outcome,
                code: code.clone(),
                language: None,
            })
            .await?;
        self.metrics.pass(Some(outcome));
        tracing::info!(
            zone = %claim.zone.to_sql(),
            outcome = ?outcome,
            code = code.as_deref().unwrap_or(""),
            planned = report.planned,
            conflicts = report.conflicts,
            done = report.done,
            failed = report.failed,
            "passe de réconciliation terminée"
        );
        report.outcome = Some(outcome);
        report.code = code;
        Ok(report)
    }

    async fn pass(
        &self,
        secrets: &SecretsClient,
        claim: &ZoneClaim,
        report: &mut PassReport,
    ) -> Result<PassOutcome, PassStop> {
        let zone = claim.zone.to_sql();
        let account = &claim.account;
        // Compte en échec ou désactivé : aucun appel (jamais de boucle sur une clé refusée)
        if account.state != AccountState::Active {
            return Err(PassStop::Failed(CODE_AUTH.to_string()));
        }
        let rate = self.requests_per_second().await.map_err(PassStop::Error)?;
        let provider = self
            .provider(
                secrets,
                &account.account.to_sql(),
                &account.provider,
                &account.credentials_path,
                &account.settings,
                rate,
            )
            .await?;
        let zone_ref = ZoneRef {
            name: claim.provider_ref.clone(),
        };
        let remote = provider.zone(&zone_ref).await?;
        let delegated = self
            .verifier
            .delegated(&claim.name, &remote.nameservers)
            .await;
        let records = provider.records(&zone_ref).await?;
        report.observed = i64::try_from(records.len()).unwrap_or(i64::MAX);
        let observed = self
            .store
            .zone_observe(ZoneObserveParams {
                zone: zone.clone(),
                claim: claim.claim.clone(),
                status: remote.status,
                nameservers: remote.nameservers.clone(),
                delegated,
                records,
                language: None,
            })
            .await
            .map_err(|error| {
                // Lignes refusées par le contrôle de la photo : réponse inattendue de l'hébergeur
                if error.is_business_code("INFRA_INVALID_PARAMETERS") {
                    PassStop::Failed(CODE_RESPONSE_INVALID.to_string())
                } else {
                    PassStop::from(error)
                }
            })?;
        report.observed = observed.total;
        let plan = self
            .store
            .zone_plan(ZoneClaimRefParams {
                zone: zone.clone(),
                claim: claim.claim.clone(),
                language: None,
            })
            .await?;
        report.planned = plan.changes.len();
        report.conflicts = plan.conflicts.len();
        self.metrics
            .conflicts(u64::try_from(plan.conflicts.len()).unwrap_or(0));
        match plan.reason {
            PlanReason::Observe => return Ok(PassOutcome::Observed),
            PlanReason::Blocked => return Ok(PassOutcome::Blocked),
            PlanReason::Noop => return Ok(PassOutcome::Noop),
            PlanReason::Apply => {}
        }
        self.store
            .zone_renew(ZoneRenewParams {
                zone: zone.clone(),
                claim: claim.claim.clone(),
                ttl_seconds: Some(CLAIM_SECONDS),
                language: None,
            })
            .await?;
        let begun = self
            .store
            .zone_apply_begin(ApplyBeginParams {
                zone: zone.clone(),
                claim: claim.claim.clone(),
                plan_hash: plan.hash.clone(),
                language: None,
            })
            .await?;
        let (results, requests, stop) = self
            .write(provider.as_ref(), &zone_ref, &begun.changes)
            .await;
        report.requests = requests;
        let applied = self
            .store
            .zone_apply_result(ApplyResultParams {
                zone: zone.clone(),
                claim: claim.claim.clone(),
                results: results.clone(),
                language: None,
            })
            .await?;
        report.done = applied.done;
        report.failed = applied.failed;
        let count = |action: ChangeAction| {
            begun
                .changes
                .iter()
                .zip(&results)
                .filter(|(change, outcome)| change.action == action && outcome.ok)
                .count() as u64
        };
        self.metrics.changes(
            count(ChangeAction::Add),
            count(ChangeAction::Set),
            count(ChangeAction::Delete),
            results.iter().filter(|r| !r.ok).count() as u64,
        );
        if let Some(code) = stop {
            return Err(PassStop::Failed(code));
        }
        // Échec passager d'un changement : la passe est reprise (tentative suivante)
        if let Some(transient) = results.iter().find(|r| !r.ok && r.retryable) {
            return Err(PassStop::Failed(
                transient
                    .code
                    .clone()
                    .unwrap_or_else(|| CODE_RESPONSE_INVALID.to_string()),
            ));
        }
        Ok(PassOutcome::Applied)
    }

    /// Écrit les changements en une requête ; refusée en bloc (refus définitif), reprise une fois
    /// changement par changement. Rend les issues (rang pour rang), le nombre de requêtes et le
    /// code qui arrête la passe (clé refusée).
    async fn write(
        &self,
        provider: &dyn DnsProvider,
        zone: &ZoneRef,
        changes: &[SentChange],
    ) -> (Vec<ApplyOutcome>, usize, Option<String>) {
        match provider.apply(zone, changes).await {
            Ok(ids) => (accepted(changes, ids), 1, None),
            Err(error) if error.class == ProviderErrorClass::Auth => (
                refused_all(changes, &error, true),
                1,
                Some(error.code.to_string()),
            ),
            Err(error) if error.class == ProviderErrorClass::Permanent && changes.len() > 1 => {
                tracing::info!(
                    code = error.code,
                    changes = changes.len(),
                    "modification groupée refusée, reprise changement par changement"
                );
                let mut outcomes = Vec::with_capacity(changes.len());
                let mut requests = 1;
                for (index, change) in changes.iter().enumerate() {
                    requests += 1;
                    match provider.apply(zone, std::slice::from_ref(change)).await {
                        Ok(ids) => outcomes.extend(accepted(std::slice::from_ref(change), ids)),
                        Err(error) if error.class == ProviderErrorClass::Auth => {
                            outcomes.extend(refused_all(&changes[index..], &error, true));
                            return (outcomes, requests, Some(error.code.to_string()));
                        }
                        Err(error) => outcomes.extend(refused_all(
                            std::slice::from_ref(change),
                            &error,
                            error.is_retryable(),
                        )),
                    }
                }
                (outcomes, requests, None)
            }
            Err(error) => {
                let retryable = error.is_retryable();
                (refused_all(changes, &error, retryable), 1, None)
            }
        }
    }

    /// Essais des comptes demandés (`fn::infra_account_due`) : clé lue, zones visibles lues,
    /// résultat noté (`fn::infra_account_test_result`).
    pub async fn test_accounts(&self, limit: i64) -> InfraResult<AccountTestReport> {
        let mut report = AccountTestReport::default();
        let Some(secrets) = &self.secrets else {
            return Ok(report);
        };
        let due = self
            .store
            .account_due(WorkerBatchParams {
                limit: Some(limit),
                language: None,
            })
            .await?;
        if due.items.is_empty() {
            return Ok(report);
        }
        let rate = self.requests_per_second().await?;
        for account in due.items {
            let outcome = self.test_account(secrets, &account, rate).await;
            report.tested += 1;
            self.metrics.account_tested();
            let (ok, code, zones) = match outcome {
                Ok(zones) => (true, None, zones),
                Err(error) => (false, Some(error.code.to_string()), Vec::new()),
            };
            if ok {
                report.ok += 1;
            } else {
                report.failed += 1;
            }
            tracing::info!(account = %account.account.to_sql(), ok, code = code.as_deref().unwrap_or(""), zones = zones.len(), "essai d'un compte d'hébergeur");
            self.store
                .account_test_result(AccountTestResultParams {
                    account: account.account.to_sql(),
                    ok,
                    code,
                    zones,
                    language: None,
                })
                .await?;
        }
        Ok(report)
    }

    async fn test_account(
        &self,
        secrets: &SecretsClient,
        account: &AccountDue,
        rate: u32,
    ) -> Result<Vec<crate::models::DiscoveredZone>, ProviderError> {
        let provider = self
            .provider(
                secrets,
                &account.account.to_sql(),
                &account.provider,
                &account.credentials_path,
                &account.settings,
                rate,
            )
            .await?;
        Ok(provider.probe().await?.zones)
    }

    /// Vérifications de publication dues (`fn::infra_records_to_verify`) : questions aux
    /// serveurs faisant autorité, réponse notée (`fn::infra_record_verify_result`).
    pub async fn verify_due(&self, limit: i64) -> InfraResult<VerifyReport> {
        let mut report = VerifyReport::default();
        let due = self
            .store
            .records_to_verify(WorkerBatchParams {
                limit: Some(limit),
                language: None,
            })
            .await?;
        for item in due.items {
            let answer = self.verifier.verify(&item).await;
            let outcome = self
                .store
                .record_verify_result(VerifyResultParams {
                    record: item.record.to_sql(),
                    written_at: item.written_at,
                    published: answer.published,
                    code: answer.code.map(str::to_string),
                    language: None,
                })
                .await?;
            if outcome.skipped {
                continue;
            }
            report.checked += 1;
            let timeout = outcome.state == RecordState::Failed;
            let unavailable = answer.code.is_some();
            if outcome.state == RecordState::Published {
                report.published += 1;
            }
            if timeout {
                report.timeout += 1;
            }
            if unavailable {
                report.unavailable += 1;
            }
            self.metrics.verification(
                outcome.state == RecordState::Published,
                timeout,
                unavailable,
            );
        }
        Ok(report)
    }
}

/// Issues d'une modification acceptée : un ajout dont l'identifiant n'a pas été retrouvé est un
/// échec passager (la passe suivante rattache l'écriture par sa marque `lyxal:`).
fn accepted(changes: &[SentChange], ids: Vec<Option<String>>) -> Vec<ApplyOutcome> {
    changes
        .iter()
        .zip(ids.into_iter().chain(std::iter::repeat(None)))
        .map(|(change, id)| {
            let missing = change.action == ChangeAction::Add && id.is_none();
            ApplyOutcome {
                change: change.change.to_sql(),
                ok: !missing,
                provider_id: if change.action == ChangeAction::Add {
                    id
                } else {
                    None
                },
                provider_status: Some(200),
                code: missing.then(|| CODE_RESPONSE_INVALID.to_string()),
                retryable: missing,
            }
        })
        .collect()
}

/// Issues d'une modification refusée.
fn refused_all(
    changes: &[SentChange],
    error: &ProviderError,
    retryable: bool,
) -> Vec<ApplyOutcome> {
    changes
        .iter()
        .map(|change| ApplyOutcome {
            change: change.change.to_sql(),
            ok: false,
            provider_id: None,
            provider_status: error.status.map(i64::from),
            code: Some(error.code.to_string()),
            retryable,
        })
        .collect()
}

/// Identifiant de consommateur annoncé au coffre-fort (lecture des clés d'hébergeur).
pub const SECRETS_CONSUMER: &str = MODULE_ID;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retryable_codes_follow_the_master_data() {
        for code in [
            "INFRA_PROVIDER_UNAVAILABLE",
            "INFRA_PROVIDER_RATE_LIMITED",
            "INFRA_CREDENTIALS_UNAVAILABLE",
            "INFRA_DNS_UNAVAILABLE",
        ] {
            assert!(retryable_code(code), "{code}");
        }
        for code in [
            "INFRA_PROVIDER_AUTH",
            "INFRA_PROVIDER_REJECTED",
            "INFRA_PROVIDER_NOT_FOUND",
            "INFRA_PROVIDER_QUOTA",
        ] {
            assert!(!retryable_code(code), "{code}");
        }
        assert!(RETRYABLE_CODES.iter().all(|c| RELEASE_CODES.contains(c)));
        assert_eq!(
            crate::provider::CODE_CREDENTIALS_UNAVAILABLE,
            "INFRA_CREDENTIALS_UNAVAILABLE"
        );
    }
}
