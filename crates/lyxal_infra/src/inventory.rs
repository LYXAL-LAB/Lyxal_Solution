//! Passe d'inventaire d'un compte (tâche `infra.inventory`) : adresses IP, serveurs et
//! blocage SMTP lus chez l'hébergeur, nom inverse (PTR) voulu contrôlé, écrit et vérifié, autour
//! des fonctions SurrealQL du worker qui portent toutes les règles (propriété, conflits, retrait,
//! journal).
//!
//! Une passe : réservation du compte (`fn::infra_inventory_claim`) → adresses et serveurs chez
//! l'hébergeur → `fn::infra_inventory_observe` → `fn::infra_inventory_plan` → pour chaque nom à
//! écrire : contrôle que le nom voulu résout vers l'adresse (`A` ou `AAAA`) sur les serveurs
//! faisant autorité (ordre imposé par Scaleway ; sinon `waiting_forward`,
//! `INFRA_IP_FORWARD_MISSING`), intention notée (`fn::infra_ip_reverse_begin`), écriture chez
//! l'hébergeur, issue notée (`fn::infra_ip_reverse_result`) → lecture du DNS inverse des noms
//! écrits (`fn::infra_ip_verify_result`) → `fn::infra_inventory_release`.
//!
//! Comme pour la réconciliation : une écriture d'issue inconnue n'est jamais rejouée (intention
//! laissée `sent`, retrouvée par le nom lu au prochain inventaire) ; clé refusée : aucune autre
//! écriture ; arrêt demandé : vérifié avant chaque écriture et pendant les questions DNS, la
//! réservation est levée (`INFRA_PASS_CANCELLED`). Un échec de l'inventaire n'est noté que sur
//! l'inventaire du compte (`inventory_error`) : il n'arrête jamais le DNS du compte.

use lyxal_runtime::worker::CancellationToken;
use lyxal_secrets::SecretsClient;
use lyxal_surreal::ToSql;

use crate::error::InfraResult;
use crate::models::{
    AccountState, ForwardCheck, InventoryClaim, InventoryClaimParams, InventoryIp,
    InventoryObserveParams, InventoryOutcome, InventoryRefParams, InventoryReleaseParams,
    InventoryServer, IpState, IpVerifyResultParams, ReverseAction, ReverseBeginParams,
    ReverseResultParams, WorkerBatchParams,
};
use crate::provider::{
    HostingProvider, ProviderAccount, ProviderErrorClass, ProviderIpRef, CODE_AUTH, CODE_CANCELLED,
    CODE_RESPONSE_INVALID,
};
use crate::reconcile::{stop_if_cancelled, PassStop, Reconciler, SkipReason};
use crate::verify::ForwardAnswer;

/// Durée de la réservation d'un compte pour l'inventaire (maximum du contrat) : une passe ne la
/// renouvelle pas.
const CLAIM_SECONDS: i64 = 900;

/// Bilan d'une passe d'inventaire (nombres et codes, jamais d'adresse ni de nom).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InventoryReport {
    /// Issue (absente : passe non faite).
    pub outcome: Option<InventoryOutcome>,
    /// Raison d'une passe non faite.
    pub skipped: Option<SkipReason>,
    /// Code d'une passe en échec.
    pub code: Option<String>,
    /// Adresses lues.
    pub ips: u64,
    /// Serveurs lus.
    pub servers: u64,
    /// Noms inverses écrits.
    pub written: u64,
    /// Noms inverses remis par défaut.
    pub restored: u64,
    /// Écritures refusées par l'hébergeur.
    pub failed: u64,
    /// Noms voulus qui ne résolvent pas encore vers leur adresse.
    pub waiting_forward: u64,
    /// Contrôles ou vérifications DNS non aboutis.
    pub dns_unavailable: u64,
    /// Noms inverses vérifiés sur le DNS.
    pub verified: u64,
    /// Noms inverses servis par le DNS.
    pub published: u64,
    /// Adresses en conflit (nom humain).
    pub conflicts: u64,
    /// Écritures laissées `sent` (issue inconnue, ou non envoyées après un arrêt).
    pub unresolved: u64,
}

impl InventoryReport {
    fn skipped(reason: SkipReason) -> Self {
        Self {
            skipped: Some(reason),
            ..Self::default()
        }
    }

    /// Ajoute le bilan d'une autre passe (bilan de la tâche).
    pub fn add(&mut self, other: &InventoryReport) {
        self.ips += other.ips;
        self.servers += other.servers;
        self.written += other.written;
        self.restored += other.restored;
        self.failed += other.failed;
        self.waiting_forward += other.waiting_forward;
        self.dns_unavailable += other.dns_unavailable;
        self.verified += other.verified;
        self.published += other.published;
        self.conflicts += other.conflicts;
        self.unresolved += other.unresolved;
    }
}

fn count(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

impl Reconciler {
    /// Comptes actifs à inventorier (`fn::infra_inventory_due`), une passe chacun ; arrêt
    /// demandé : aucun nouveau compte. Rend le bilan de chaque passe.
    pub async fn inventory_due(
        &self,
        limit: i64,
        cancellation: &CancellationToken,
    ) -> InfraResult<Vec<InventoryReport>> {
        if self.secrets.is_none() {
            self.metrics.inventory(None);
            return Ok(vec![InventoryReport::skipped(SkipReason::MasterKeyMissing)]);
        }
        let due = self
            .store
            .inventory_due(WorkerBatchParams {
                limit: Some(limit),
                language: None,
            })
            .await?;
        let mut reports = Vec::with_capacity(due.items.len());
        for item in due.items {
            if cancellation.is_cancelled() {
                break;
            }
            reports.push(
                self.inventory_account(&item.account.to_sql(), cancellation)
                    .await?,
            );
        }
        Ok(reports)
    }

    /// Une passe d'inventaire du compte `account` (`infra_account:<clé>`). Une passe en échec
    /// est notée sur l'inventaire du compte et rendue avec son code ; une erreur (`Err`) n'est
    /// rendue que si le compte n'a pas pu être libéré (sa réservation expire).
    pub async fn inventory_account(
        &self,
        account: &str,
        cancellation: &CancellationToken,
    ) -> InfraResult<InventoryReport> {
        let Some(secrets) = &self.secrets else {
            self.metrics.inventory(None);
            return Ok(InventoryReport::skipped(SkipReason::MasterKeyMissing));
        };
        if cancellation.is_cancelled() {
            self.metrics.inventory(None);
            return Ok(InventoryReport::skipped(SkipReason::Cancelled));
        }
        let claim = match self
            .store
            .inventory_claim(InventoryClaimParams {
                account: account.to_string(),
                ttl_seconds: Some(CLAIM_SECONDS),
                language: None,
            })
            .await
        {
            Ok(claim) => claim,
            Err(error)
                if error.is_business_code("INFRA_ZONE_CLAIM_LOST")
                    || error.is_transient_conflict() =>
            {
                self.metrics.inventory(None);
                return Ok(InventoryReport::skipped(SkipReason::Busy));
            }
            Err(error) if error.is_business_code("INFRA_ACCOUNT_NOT_FOUND") => {
                self.metrics.inventory(None);
                return Ok(InventoryReport::skipped(SkipReason::AccountNotFound));
            }
            Err(error) => return Err(error.into()),
        };
        let mut report = InventoryReport::default();
        let (outcome, code) = match self
            .inventory_pass(secrets, &claim, &mut report, cancellation)
            .await
        {
            Ok(()) => (InventoryOutcome::Done, None),
            Err(PassStop::Failed(code)) => (InventoryOutcome::Failed, Some(code)),
            Err(PassStop::Error(error)) => {
                tracing::warn!(account = %claim.account.to_sql(), code = %error.code(), "inventaire interrompu, réservation laissée à expirer");
                self.metrics.inventory(Some(false));
                return Err(error);
            }
        };
        self.store
            .inventory_release(InventoryReleaseParams {
                account: claim.account.to_sql(),
                claim: claim.claim.clone(),
                outcome,
                code: code.clone(),
                language: None,
            })
            .await?;
        self.metrics
            .inventory(Some(outcome == InventoryOutcome::Done));
        tracing::info!(
            account = %claim.account.to_sql(),
            outcome = ?outcome,
            code = code.as_deref().unwrap_or(""),
            ips = report.ips,
            servers = report.servers,
            written = report.written,
            restored = report.restored,
            failed = report.failed,
            waiting_forward = report.waiting_forward,
            published = report.published,
            conflicts = report.conflicts,
            unresolved = report.unresolved,
            "inventaire terminé"
        );
        report.outcome = Some(outcome);
        report.code = code;
        Ok(report)
    }

    async fn inventory_pass(
        &self,
        secrets: &SecretsClient,
        claim: &InventoryClaim,
        report: &mut InventoryReport,
        cancellation: &CancellationToken,
    ) -> Result<(), PassStop> {
        let account = claim.account.to_sql();
        // Compte en échec ou désactivé depuis la liste : aucun appel
        if claim.state != AccountState::Active {
            return Err(PassStop::Failed(CODE_AUTH.to_string()));
        }
        stop_if_cancelled(cancellation)?;
        let rate = self.requests_per_second().await.map_err(PassStop::Error)?;
        let credentials = self.credentials(secrets, &claim.credentials_path).await?;
        let provider = self.providers.build_hosting(
            ProviderAccount {
                account: &account,
                provider: &claim.provider,
                settings: &claim.settings,
                requests_per_second: rate,
                cancellation,
            },
            credentials,
        )?;
        // Lectures : abandonnées dès l'arrêt demandé (le client HTTP suit le jeton)
        let ips = provider.ips().await?;
        let servers = provider.servers().await?;
        report.ips = count(ips.len());
        report.servers = count(servers.len());
        self.store
            .inventory_observe(InventoryObserveParams {
                account: account.clone(),
                claim: claim.claim.clone(),
                ips: ips
                    .into_iter()
                    .map(|ip| InventoryIp {
                        provider_id: ip.provider_id,
                        address: ip.address,
                        version: ip.version,
                        provider_zone: ip.provider_zone,
                        region: ip.region,
                        server: ip.server,
                        reverse: ip.reverse,
                    })
                    .collect(),
                servers: servers
                    .into_iter()
                    .map(|server| InventoryServer {
                        provider_id: server.provider_id,
                        name: server.name,
                        provider_zone: server.provider_zone,
                        state: server.state,
                        r#type: server.commercial_type,
                        public_ips: server.public_ips,
                        security_groups: server.security_groups,
                        smtp_blocked: server.smtp_blocked,
                    })
                    .collect(),
                language: None,
            })
            .await
            .map_err(|error| {
                // Lignes refusées par le contrôle de l'inventaire : réponse inattendue
                if error.is_business_code("INFRA_INVALID_PARAMETERS") {
                    PassStop::Failed(CODE_RESPONSE_INVALID.to_string())
                } else {
                    PassStop::from(error)
                }
            })?;
        let plan = self
            .store
            .inventory_plan(InventoryRefParams {
                account: account.clone(),
                claim: claim.claim.clone(),
                language: None,
            })
            .await?;
        report.conflicts = u64::try_from(plan.conflicts).unwrap_or(0);
        let stop = self
            .write_reverses(provider.as_ref(), claim, &plan.items, report, cancellation)
            .await?;
        if let Some(code) = stop {
            return Err(PassStop::Failed(code));
        }
        self.verify_reverses(claim, &plan.verify, report, cancellation)
            .await?;
        Ok(())
    }

    /// Écrit les noms inverses du plan, un par un : contrôle du nom voulu, intention notée,
    /// écriture, issue notée. Rend le code qui arrête la passe (clé refusée, issue inconnue,
    /// arrêt demandé).
    async fn write_reverses(
        &self,
        provider: &dyn HostingProvider,
        claim: &InventoryClaim,
        items: &[crate::models::ReverseItem],
        report: &mut InventoryReport,
        cancellation: &CancellationToken,
    ) -> Result<Option<String>, PassStop> {
        let account = claim.account.to_sql();
        for item in items {
            if cancellation.is_cancelled() {
                return Ok(Some(CODE_CANCELLED.to_string()));
            }
            let restore = item.action == ReverseAction::Restore;
            let forward = match (&item.reverse, restore) {
                (Some(name), false) => {
                    let answer = tokio::select! {
                        biased;
                        _ = cancellation.cancelled() => return Ok(Some(CODE_CANCELLED.to_string())),
                        answer = self.verifier.forward(name, &item.address, &item.nameservers) => answer,
                    };
                    match answer {
                        ForwardAnswer::Pointing => ForwardCheck::Ok,
                        ForwardAnswer::Missing => ForwardCheck::Missing,
                        ForwardAnswer::Unavailable => {
                            // Question non aboutie : rien n'est noté, l'inventaire suivant reprend
                            report.dns_unavailable += 1;
                            self.metrics.reverse_forward(false);
                            continue;
                        }
                    }
                }
                _ => ForwardCheck::Ok,
            };
            let begun = match self
                .store
                .ip_reverse_begin(ReverseBeginParams {
                    account: account.clone(),
                    claim: claim.claim.clone(),
                    ip: item.ip.to_sql(),
                    // Le contrôle ne vaut que pour ce nom : un autre nom voulu depuis le plan
                    // n'est pas envoyé
                    reverse: if restore { None } else { item.reverse.clone() },
                    forward,
                    language: None,
                })
                .await
            {
                Ok(begun) => begun,
                // Adresse disparue ou souhait retiré pendant la passe : rien à écrire
                Err(error) if error.is_business_code("INFRA_IP_NOT_FOUND") => continue,
                Err(error) => return Err(error.into()),
            };
            if begun.stale {
                // Déclaration changée depuis le plan : rien n'est noté, l'inventaire suivant
                // refait le plan (et le contrôle du nom)
                continue;
            }
            let Some(change) = begun.change.filter(|_| begun.send) else {
                if begun.state == IpState::WaitingForward {
                    report.waiting_forward += 1;
                    self.metrics.reverse_forward(true);
                }
                continue;
            };
            if cancellation.is_cancelled() {
                // Intention notée, rien n'est parti : laissée sent, relue au prochain inventaire
                report.unresolved += 1;
                return Ok(Some(CODE_CANCELLED.to_string()));
            }
            let target = ProviderIpRef {
                provider_id: item.provider_id.clone(),
                address: item.address.clone(),
                version: item.version,
                provider_zone: item.provider_zone.clone(),
                region: item.region.clone(),
            };
            let outcome = provider
                .set_reverse(&target, begun.reverse.as_deref())
                .await;
            let (ok, provider_status, code, retryable, stop) = match outcome {
                Ok(()) => (true, Some(200), None, false, None),
                Err(error) if error.outcome_unknown || error.is_cancelled() => {
                    // Issue inconnue (ou arrêt avant l'envoi) : jamais rejouée, laissée sent
                    report.unresolved += 1;
                    tracing::warn!(ip = %item.ip.to_sql(), code = error.code, status = error.status, "nom inverse d'issue inconnue : non rejoué, relu au prochain inventaire");
                    return Ok(Some(error.code.to_string()));
                }
                Err(error) => {
                    let auth = error.class == ProviderErrorClass::Auth;
                    (
                        false,
                        error.status.map(i64::from),
                        Some(error.code.to_string()),
                        // Clé refusée : souhait gardé (pending), erreur notée, passe arrêtée
                        auth || error.is_retryable(),
                        auth.then(|| error.code.to_string()),
                    )
                }
            };
            self.store
                .ip_reverse_result(ReverseResultParams {
                    account: account.clone(),
                    claim: claim.claim.clone(),
                    change: change.to_sql(),
                    ok,
                    provider_status,
                    code,
                    retryable,
                    language: None,
                })
                .await?;
            self.metrics.reverse_write(ok, restore);
            match (ok, restore) {
                (true, true) => report.restored += 1,
                (true, false) => report.written += 1,
                (false, _) => report.failed += 1,
            }
            if stop.is_some() {
                return Ok(stop);
            }
        }
        Ok(None)
    }

    /// Lit le DNS inverse des noms écrits et note la réponse ; arrêt demandé : aucune nouvelle
    /// question (les noms restent à vérifier).
    async fn verify_reverses(
        &self,
        claim: &InventoryClaim,
        items: &[crate::models::ReverseVerifyItem],
        report: &mut InventoryReport,
        cancellation: &CancellationToken,
    ) -> Result<(), PassStop> {
        for item in items {
            let (Some(name), Some(written_at)) = (&item.reverse, &item.written_at) else {
                continue;
            };
            let answer = tokio::select! {
                biased;
                _ = cancellation.cancelled() => return Err(PassStop::Failed(CODE_CANCELLED.to_string())),
                answer = self.verifier.reverse(&item.address, name) => answer,
            };
            let outcome = self
                .store
                .ip_verify_result(IpVerifyResultParams {
                    account: claim.account.to_sql(),
                    claim: claim.claim.clone(),
                    ip: item.ip.to_sql(),
                    written_at: *written_at,
                    published: answer.published,
                    code: answer.code.map(str::to_string),
                    language: None,
                })
                .await?;
            if outcome.skipped == Some(true) {
                continue;
            }
            report.verified += 1;
            let published = outcome.state == IpState::Published;
            let timeout = outcome.state == IpState::Failed;
            if published {
                report.published += 1;
            }
            if answer.code.is_some() {
                report.dns_unavailable += 1;
            }
            self.metrics
                .reverse_verification(published, timeout, answer.code.is_some());
        }
        Ok(())
    }
}
