//! Passe de réconciliation d'une zone, essais des comptes et vérification de la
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
//!
//! **Écriture d'issue inconnue** (coupure, délai dépassé, réponse interrompue ou `5xx` après
//! l'envoi) : jamais rejouée. Les changements concernés, et ceux qui n'ont pas encore été
//! envoyés, restent `sent` (issue inconnue) ; seules les issues connues sont notées ; la passe
//! échoue (`INFRA_PROVIDER_UNAVAILABLE`, reprise) et la suivante part d'une nouvelle photo et d'un
//! nouveau plan : ajout retrouvé par sa marque, suppression déjà faite constatée.
//!
//! **Annulation** (jeton de la tâche) : vérifiée avant la réservation, entre les étapes, avant
//! chaque écriture chez l'hébergeur (lot, puis chaque changement isolé) et pendant les attentes
//! du client HTTP ; une lecture ou une question DNS en cours est abandonnée, une écriture partie
//! est menée à son terme. Les issues des écritures faites sont notées, puis la zone est libérée
//! (`INFRA_PASS_CANCELLED` : demande gardée, zone toujours échue, aucune erreur notée).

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
    CODE_AUTH, CODE_CANCELLED, CODE_RESPONSE_INVALID,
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
    "INFRA_PASS_CANCELLED",
];
/// Codes d'une passe en échec qu'une nouvelle tentative peut lever sans intervention humaine.
const RETRYABLE_CODES: &[&str] = &[
    "INFRA_PROVIDER_RATE_LIMITED",
    "INFRA_PROVIDER_UNAVAILABLE",
    "INFRA_PROVIDER_RESPONSE_INVALID",
    "INFRA_CREDENTIALS_UNAVAILABLE",
    "INFRA_DNS_UNAVAILABLE",
    "INFRA_ZONE_PLAN_STALE",
    "INFRA_PASS_CANCELLED",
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
    /// Zone (ou compte, pour l'inventaire) déjà réservé par une autre passe.
    Busy,
    /// Zone détachée depuis la demande.
    ZoneNotFound,
    /// Arrêt demandé avant le début de la passe.
    Cancelled,
    /// Compte supprimé depuis la demande (inventaire).
    AccountNotFound,
}

impl SkipReason {
    /// Nom court (résultat de la tâche).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::MasterKeyMissing => "master_key_missing",
            Self::Busy => "busy",
            Self::ZoneNotFound => "zone_not_found",
            Self::Cancelled => "cancelled",
            Self::AccountNotFound => "account_not_found",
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
    /// Changements restés `sent` : issue inconnue (jamais rejoués), ou non envoyés après une
    /// annulation ou une écriture d'issue inconnue ; la passe suivante relit la zone.
    pub unresolved: usize,
    /// Modifications groupées envoyées (reprises changement par changement comprises).
    pub requests: usize,
}

impl PassReport {
    pub(crate) fn skipped(reason: SkipReason) -> Self {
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
pub(crate) enum PassStop {
    Failed(String),
    Error(InfraError),
}

/// Arrêt demandé : la passe s'arrête avant l'étape suivante.
pub(crate) fn stop_if_cancelled(cancellation: &CancellationToken) -> Result<(), PassStop> {
    if cancellation.is_cancelled() {
        Err(PassStop::Failed(CODE_CANCELLED.to_string()))
    } else {
        Ok(())
    }
}

/// Issue de l'écriture d'un plan chez l'hébergeur.
#[derive(Default)]
struct Written {
    /// Issues connues (notées par `fn::infra_zone_apply_result`).
    outcomes: Vec<ApplyOutcome>,
    /// Action de chaque issue connue, rang pour rang (mesures).
    actions: Vec<ChangeAction>,
    /// Requêtes de modification envoyées.
    requests: usize,
    /// Code qui arrête la passe : clé refusée, écriture d'issue inconnue, arrêt demandé.
    stop: Option<String>,
    /// Changements laissés `sent` (issue inconnue, ou non envoyés).
    unresolved: usize,
    /// Ajouts acceptés dont l'identifiant n'a pas été retrouvé (laissés `sent`).
    missing_ids: usize,
}

impl Written {
    /// Modification acceptée : un ajout dont l'identifiant n'a pas été retrouvé reste `sent`
    /// (issue incertaine pour Lyxal, rattaché par sa marque `lyxal:` à la passe suivante).
    fn accept(&mut self, changes: &[SentChange], ids: Vec<Option<String>>) {
        for (change, id) in changes
            .iter()
            .zip(ids.into_iter().chain(std::iter::repeat(None)))
        {
            if change.action == ChangeAction::Add && id.is_none() {
                self.unresolved += 1;
                self.missing_ids += 1;
                continue;
            }
            self.actions.push(change.action);
            self.outcomes.push(ApplyOutcome {
                change: change.change.to_sql(),
                ok: true,
                provider_id: if change.action == ChangeAction::Add {
                    id
                } else {
                    None
                },
                provider_status: Some(200),
                code: None,
                retryable: false,
            });
        }
    }

    /// Modification refusée (issue certaine : rien n'a été écrit).
    fn refuse(&mut self, changes: &[SentChange], error: &ProviderError, retryable: bool) {
        for change in changes {
            self.actions.push(change.action);
            self.outcomes.push(ApplyOutcome {
                change: change.change.to_sql(),
                ok: false,
                provider_id: None,
                provider_status: error.status.map(i64::from),
                code: Some(error.code.to_string()),
                retryable,
            });
        }
    }

    /// Changements laissés `sent` et passe arrêtée avec `code` : écriture d'issue inconnue
    /// (`remaining` comprend les changements non envoyés après elle) ou arrêt demandé.
    fn leave(&mut self, remaining: usize, code: &str) {
        self.unresolved += remaining;
        self.stop = Some(code.to_string());
    }

    /// Erreur de l'envoi de `sent`, premiers changements de `rest` (les suivants n'ont pas été
    /// envoyés) : rend vrai si la passe doit s'arrêter.
    fn failed(&mut self, sent: &[SentChange], rest: &[SentChange], error: &ProviderError) -> bool {
        if error.outcome_unknown || error.is_cancelled() {
            // Issue inconnue, ou arrêt avant l'envoi : rien n'est noté, rien n'est rejoué
            self.leave(rest.len(), error.code);
            return true;
        }
        if error.class == ProviderErrorClass::Auth {
            // Clé refusée (avant exécution) : aucun autre changement n'est tenté
            self.refuse(rest, error, true);
            self.stop = Some(error.code.to_string());
            return true;
        }
        self.refuse(sent, error, error.is_retryable());
        false
    }

    fn count(&self, action: ChangeAction) -> u64 {
        self.actions
            .iter()
            .zip(&self.outcomes)
            .filter(|(a, o)| **a == action && o.ok)
            .count() as u64
    }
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
    pub(crate) store: InfraStore,
    pub(crate) secrets: Option<SecretsClient>,
    pub(crate) providers: ProviderRegistry,
    pub(crate) verifier: Verifier,
    pub(crate) metrics: InfraMetrics,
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

    pub(crate) async fn requests_per_second(&self) -> InfraResult<u32> {
        let settings = self
            .store
            .settings_get(SettingsGetParams::default())
            .await?;
        Ok(u32::try_from(settings.requests_per_second.clamp(1, 1000)).unwrap_or(5))
    }

    /// Clé d'un compte lue dans le coffre-fort sous `credentials_path` (lecture tracée).
    pub(crate) async fn credentials(
        &self,
        secrets: &SecretsClient,
        credentials_path: &str,
    ) -> Result<lyxal_crypto::SecretBytes, ProviderError> {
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
        Ok(revealed.value)
    }

    /// Fournisseur DNS du compte `account`, clé lue dans le coffre-fort sous
    /// `credentials_path` (lecture tracée).
    async fn provider(
        &self,
        secrets: &SecretsClient,
        credentials_path: &str,
        account: ProviderAccount<'_>,
    ) -> Result<Arc<dyn DnsProvider>, ProviderError> {
        let credentials = self.credentials(secrets, credentials_path).await?;
        self.providers.build(account, credentials)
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
        // Arrêt demandé pendant la passe : issues notées, puis zone libérée ci-dessous
        let (outcome, code) = match self.pass(secrets, &claim, &mut report, cancellation).await {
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
            unresolved = report.unresolved,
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
        cancellation: &CancellationToken,
    ) -> Result<PassOutcome, PassStop> {
        let zone = claim.zone.to_sql();
        let account = &claim.account;
        // Compte en échec ou désactivé : aucun appel (jamais de boucle sur une clé refusée)
        if account.state != AccountState::Active {
            return Err(PassStop::Failed(CODE_AUTH.to_string()));
        }
        stop_if_cancelled(cancellation)?;
        let rate = self.requests_per_second().await.map_err(PassStop::Error)?;
        let account_key = account.account.to_sql();
        let provider = self
            .provider(
                secrets,
                &account.credentials_path,
                ProviderAccount {
                    account: &account_key,
                    provider: &account.provider,
                    settings: &account.settings,
                    requests_per_second: rate,
                    cancellation,
                },
            )
            .await?;
        let zone_ref = ZoneRef {
            name: claim.provider_ref.clone(),
        };
        // Lectures : abandonnées dès l'arrêt demandé (le client HTTP suit le jeton)
        let remote = provider.zone(&zone_ref).await?;
        let delegated = tokio::select! {
            biased;
            _ = cancellation.cancelled() => return Err(PassStop::Failed(CODE_CANCELLED.to_string())),
            delegated = self.verifier.delegated(&claim.name, &remote.nameservers) => delegated,
        };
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
        // Dernier point avant les intentions et la première écriture
        stop_if_cancelled(cancellation)?;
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
        let written = self
            .write(provider.as_ref(), &zone_ref, &begun.changes, cancellation)
            .await;
        report.requests = written.requests;
        report.unresolved = written.unresolved;
        // Issues connues seulement ; les autres restent `sent` (issue inconnue ou non envoyés)
        if !written.outcomes.is_empty() {
            let applied = self
                .store
                .zone_apply_result(ApplyResultParams {
                    zone: zone.clone(),
                    claim: claim.claim.clone(),
                    results: written.outcomes.clone(),
                    language: None,
                })
                .await?;
            report.done = applied.done;
            report.failed = applied.failed;
        }
        self.metrics.changes(
            written.count(ChangeAction::Add),
            written.count(ChangeAction::Set),
            written.count(ChangeAction::Delete),
            written.outcomes.iter().filter(|r| !r.ok).count() as u64,
        );
        if written.unresolved > 0 {
            tracing::warn!(
                zone = %claim.zone.to_sql(),
                unresolved = written.unresolved,
                "changements d'issue inconnue ou non envoyés : laissés sent, relus à la passe suivante"
            );
        }
        if let Some(code) = written.stop {
            return Err(PassStop::Failed(code));
        }
        // Ajout accepté sans identifiant retrouvé : la passe est reprise (marque lyxal:)
        if written.missing_ids > 0 {
            return Err(PassStop::Failed(CODE_RESPONSE_INVALID.to_string()));
        }
        // Échec passager d'un changement : la passe est reprise (tentative suivante)
        if let Some(transient) = written.outcomes.iter().find(|r| !r.ok && r.retryable) {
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
    /// changement par changement. Jamais de nouvel envoi après un arrêt demandé, ni après une
    /// écriture d'issue inconnue (jamais rejouée) : ces changements et les suivants restent
    /// `sent`. Rend les issues connues, le nombre de requêtes et le code qui arrête la passe.
    async fn write(
        &self,
        provider: &dyn DnsProvider,
        zone: &ZoneRef,
        changes: &[SentChange],
        cancellation: &CancellationToken,
    ) -> Written {
        let mut written = Written::default();
        if cancellation.is_cancelled() {
            written.leave(changes.len(), CODE_CANCELLED);
            return written;
        }
        written.requests = 1;
        let error = match provider.apply(zone, changes).await {
            Ok(ids) => {
                written.accept(changes, ids);
                return written;
            }
            Err(error) => error,
        };
        let isolate = error.class == ProviderErrorClass::Permanent
            && !error.outcome_unknown
            && changes.len() > 1;
        if !isolate {
            written.failed(changes, changes, &error);
            return written;
        }
        tracing::info!(
            code = error.code,
            changes = changes.len(),
            "modification groupée refusée, reprise changement par changement"
        );
        for (index, change) in changes.iter().enumerate() {
            let rest = &changes[index..];
            if cancellation.is_cancelled() {
                written.leave(rest.len(), CODE_CANCELLED);
                break;
            }
            let one = std::slice::from_ref(change);
            written.requests += 1;
            match provider.apply(zone, one).await {
                Ok(ids) => written.accept(one, ids),
                Err(error) => {
                    if written.failed(one, rest, &error) {
                        break;
                    }
                }
            }
        }
        written
    }

    /// Essais des comptes demandés (`fn::infra_account_due`) : clé lue, zones visibles lues,
    /// résultat noté (`fn::infra_account_test_result`). Arrêt demandé : aucun nouvel essai, un
    /// essai en cours est abandonné sans résultat noté (le compte reste à essayer).
    pub async fn test_accounts(
        &self,
        limit: i64,
        cancellation: &CancellationToken,
    ) -> InfraResult<AccountTestReport> {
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
            if cancellation.is_cancelled() {
                break;
            }
            let outcome = self
                .test_account(secrets, &account, rate, cancellation)
                .await;
            if outcome.as_ref().is_err_and(ProviderError::is_cancelled) {
                break;
            }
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
        cancellation: &CancellationToken,
    ) -> Result<Vec<crate::models::DiscoveredZone>, ProviderError> {
        let account_key = account.account.to_sql();
        let provider = self
            .provider(
                secrets,
                &account.credentials_path,
                ProviderAccount {
                    account: &account_key,
                    provider: &account.provider,
                    settings: &account.settings,
                    requests_per_second: rate,
                    cancellation,
                },
            )
            .await?;
        Ok(provider.probe().await?.zones)
    }

    /// Vérifications de publication dues (`fn::infra_records_to_verify`) : questions aux
    /// serveurs faisant autorité, réponse notée (`fn::infra_record_verify_result`). Arrêt
    /// demandé : aucune nouvelle question, une vérification en cours est abandonnée sans réponse
    /// notée (elle reste due).
    pub async fn verify_due(
        &self,
        limit: i64,
        cancellation: &CancellationToken,
    ) -> InfraResult<VerifyReport> {
        let mut report = VerifyReport::default();
        let due = self
            .store
            .records_to_verify(WorkerBatchParams {
                limit: Some(limit),
                language: None,
            })
            .await?;
        for item in due.items {
            let answer = tokio::select! {
                biased;
                _ = cancellation.cancelled() => break,
                answer = self.verifier.verify(&item) => answer,
            };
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
