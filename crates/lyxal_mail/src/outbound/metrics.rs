// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures de l'envoi d'un nœud (plan du lot 6, §16.3) : destinataires remis, relayés, retentés,
//! en échec et expirés par étape, avis produits et supprimés, transferts d'alias et avis reçus
//! de la route locale, connexions ouvertes et
//! réutilisées, TLS utilisé, non offert, en repli, durée des transactions, destinations
//! suspendues, messages non signés, réservations ; MTA-STS (sous-lot 7b) : politiques lues,
//! servies depuis un cache, en échec par type, connexions par politique et par issue, échecs TLS
//! par type de la RFC 8460, destinataires retenus faute de MX conforme, et le registre des
//! rapports à émettre ; DANE (sous-lot 7e) : lectures validées sécurisées, non sécurisées et en
//! échec, domaines servis sans DANE faute de résolveur qui valide, connexions sous DANE,
//! destinataires retenus faute de MX joint en TLS conforme aux TLSA ; REQUIRETLS (sous-lot 7f) :
//! transactions envoyées avec le paramètre, destinataires retenus faute de TLS vérifié vers un
//! nom validé ou de serveur qui l'annonce, destinataires d'un envoi `TLS-Required: No`. **Aucune adresse ni aucun
//! domaine** (décision E28) : seuls des compteurs nommés.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use crate::delivery::ForwardResult;
use crate::models::AttemptStage;
use crate::outbound::prepare::ArcSealing;
use crate::report::ReportLedger;
use crate::tls_policy::{FailureCounters, TlsFailure};

/// Politique appliquée à une connexion neuve vers un MX (mesures, sous-lot 7b).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionPolicy {
    /// Aucune politique : opportuniste (lot 6).
    None,
    /// MTA-STS `testing`.
    StsTesting,
    /// MTA-STS `enforce`.
    StsEnforce,
    /// DANE (TLSA signés du MX, sous-lot 7e).
    Dane,
}

impl ConnectionPolicy {
    const ALL: [ConnectionPolicy; 4] = [Self::None, Self::StsTesting, Self::StsEnforce, Self::Dane];

    /// Nom court.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::StsTesting => "sts_testing",
            Self::StsEnforce => "sts_enforce",
            Self::Dane => "dane",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::None => 0,
            Self::StsTesting => 1,
            Self::StsEnforce => 2,
            Self::Dane => 3,
        }
    }
}

/// Étapes comptées, dans l'ordre des mesures.
const STAGES: [AttemptStage; 10] = [
    AttemptStage::Dns,
    AttemptStage::Connect,
    AttemptStage::Tls,
    AttemptStage::Greeting,
    AttemptStage::Mail,
    AttemptStage::Rcpt,
    AttemptStage::Data,
    AttemptStage::Local,
    AttemptStage::Content,
    AttemptStage::Sender,
];

/// Nom d'une étape.
pub fn stage_name(stage: AttemptStage) -> &'static str {
    match stage {
        AttemptStage::Dns => "dns",
        AttemptStage::Connect => "connect",
        AttemptStage::Tls => "tls",
        AttemptStage::Greeting => "greeting",
        AttemptStage::Mail => "mail",
        AttemptStage::Rcpt => "rcpt",
        AttemptStage::Data => "data",
        AttemptStage::Local => "local",
        AttemptStage::Content => "content",
        AttemptStage::Sender => "sender",
        AttemptStage::Expired => "expired",
        AttemptStage::Canceled => "canceled",
        AttemptStage::Bounce => "bounce",
    }
}

fn stage_index(stage: AttemptStage) -> usize {
    STAGES.iter().position(|known| *known == stage).unwrap_or(0)
}

/// Compteurs de l'envoi du nœud.
#[derive(Debug, Default)]
pub struct OutboundMetrics {
    claims: AtomicU64,
    claimed: AtomicU64,
    claims_lost: AtomicU64,
    delivered: AtomicU64,
    relayed: AtomicU64,
    delivered_local: AtomicU64,
    retried: [AtomicU64; 10],
    failed: [AtomicU64; 10],
    expired: AtomicU64,
    released: AtomicU64,
    connections_opened: AtomicU64,
    connections_reused: AtomicU64,
    tls_used: AtomicU64,
    tls_not_offered: AtomicU64,
    tls_fallbacks: AtomicU64,
    transactions: AtomicU64,
    transaction_millis_total: AtomicU64,
    transaction_millis_max: AtomicU64,
    destinations_unreachable: AtomicU64,
    dkim_signed: AtomicU64,
    dkim_unsigned: AtomicU64,
    arc_sealed: AtomicU64,
    arc_no_key: AtomicU64,
    arc_chain_ended: AtomicU64,
    arc_unreadable: AtomicU64,
    prepared: AtomicU64,
    malformed: AtomicU64,
    content_unreadable: AtomicU64,
    dsn_produced: AtomicU64,
    dsn_suppressed: AtomicU64,
    forwards_queued: AtomicU64,
    forwards_limited: AtomicU64,
    forwards_refused: AtomicU64,
    forwards_junk: AtomicU64,
    returns_received: AtomicU64,
    result_write_failures: AtomicU64,
    results_waiting: Arc<AtomicU64>,
    results_refused: AtomicU64,
    results_aside: AtomicU64,
    sts_fetched: AtomicU64,
    sts_cache_hits: AtomicU64,
    sts_fetch_errors: AtomicU64,
    sts_invalid: AtomicU64,
    sts_recipients_held: AtomicU64,
    dnssec_secure: AtomicU64,
    dnssec_insecure: AtomicU64,
    dnssec_failed: AtomicU64,
    dane_suspended: AtomicU64,
    dane_recipients_held: AtomicU64,
    requiretls_sent: AtomicU64,
    requiretls_held_tls: AtomicU64,
    requiretls_held_unsupported: AtomicU64,
    tls_required_no: AtomicU64,
    policy_success: [AtomicU64; 4],
    policy_failure: [AtomicU64; 4],
    tls_failures: FailureCounters,
    ledger: OnceLock<ReportLedger>,
}

fn add(counter: &AtomicU64, value: u64) {
    counter.fetch_add(value, Ordering::Relaxed);
}

/// Lot de résultats en attente de la base (compté tant qu'il existe).
pub(super) struct ResultWaiting(Arc<AtomicU64>);

impl Drop for ResultWaiting {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl OutboundMetrics {
    /// Réservation faite (`count` destinataires).
    pub fn claim(&self, count: usize) {
        add(&self.claims, 1);
        add(&self.claimed, count as u64);
    }

    /// Destinataires perdus (réservation reprise par un autre nœud ou bail échu).
    pub fn lost(&self, count: usize) {
        add(&self.claims_lost, count as u64);
    }

    /// Destinataire remis par le serveur final.
    pub fn delivered(&self, local: bool) {
        add(
            if local {
                &self.delivered_local
            } else {
                &self.delivered
            },
            1,
        );
    }

    /// Destinataire relayé (serveur sans `DSN`).
    pub fn relayed(&self) {
        add(&self.relayed, 1);
    }

    /// Échec temporaire à l'étape `stage`.
    pub fn retried(&self, stage: AttemptStage) {
        add(&self.retried[stage_index(stage)], 1);
    }

    /// Échec définitif à l'étape `stage`.
    pub fn failed(&self, stage: AttemptStage) {
        add(&self.failed[stage_index(stage)], 1);
    }

    /// Destinataire expiré.
    pub fn expired(&self) {
        add(&self.expired, 1);
    }

    /// Destinataires rendus sans essai compté (arrêt, cadence).
    pub fn released(&self, count: usize) {
        add(&self.released, count as u64);
    }

    /// Connexion ouverte (`reused` : prise au pool).
    pub fn connection(&self, reused: bool) {
        add(
            if reused {
                &self.connections_reused
            } else {
                &self.connections_opened
            },
            1,
        );
    }

    /// TLS d'une nouvelle connexion : utilisé, non offert, ou repli en clair.
    pub fn tls(&self, used: bool, fallback: bool) {
        add(
            if fallback {
                &self.tls_fallbacks
            } else if used {
                &self.tls_used
            } else {
                &self.tls_not_offered
            },
            1,
        );
    }

    /// Politique MTA-STS lue en HTTPS.
    pub fn sts_fetched(&self) {
        add(&self.sts_fetched, 1);
    }

    /// Politique (ou absence de politique) servie par le cache mémoire ou partagé.
    pub fn sts_cache_hit(&self) {
        add(&self.sts_cache_hits, 1);
    }

    /// Lecture d'une politique en échec : illisible, ou invalide.
    pub fn sts_fetch_failed(&self, failure: TlsFailure) {
        add(
            if failure == TlsFailure::StsPolicyInvalid {
                &self.sts_invalid
            } else {
                &self.sts_fetch_errors
            },
            1,
        );
    }

    /// Connexion neuve vers un MX sous `policy` : réussie, ou en échec de type `failure`.
    pub fn policy_connection(&self, policy: ConnectionPolicy, failure: Option<TlsFailure>) {
        match failure {
            None => add(&self.policy_success[policy.index()], 1),
            Some(failure) => {
                add(&self.policy_failure[policy.index()], 1);
                self.tls_failures.add(failure);
            }
        }
    }

    /// Destinataires retenus (échec temporaire) : aucun MX conforme à une politique `enforce`,
    /// ou aucune connexion TLS vérifiée possible.
    pub fn sts_held(&self, count: usize) {
        add(&self.sts_recipients_held, count as u64);
    }

    /// Lecture validée de DANE (MX d'un domaine, adresses et TLSA d'un MX) : réponse signée
    /// (`Some(true)`), non signée (`Some(false)`) ou en échec (`None`).
    pub fn dnssec_lookup(&self, secure: Option<bool>) {
        add(
            match secure {
                Some(true) => &self.dnssec_secure,
                Some(false) => &self.dnssec_insecure,
                None => &self.dnssec_failed,
            },
            1,
        );
    }

    /// Domaine servi sans DANE : DANE demandé mais résolveur qui ne valide pas (sonde).
    pub fn dane_suspended(&self) {
        add(&self.dane_suspended, 1);
    }

    /// Destinataires retenus (échec temporaire) : aucun MX joint en TLS conforme aux TLSA, ou
    /// lecture validée en échec.
    pub fn dane_held(&self, count: usize) {
        add(&self.dane_recipients_held, count as u64);
    }

    /// Transaction envoyée avec `MAIL FROM … REQUIRETLS` (RFC 8689).
    pub fn requiretls_sent(&self) {
        add(&self.requiretls_sent, 1);
    }

    /// Destinataires d'un envoi `REQUIRETLS` retenus (échec temporaire) : aucun MX au nom validé
    /// joint en TLS vérifié (`unsupported` faux, `4.7.10`), ou serveur joint sans `REQUIRETLS`
    /// (`4.7.30`).
    pub fn requiretls_held(&self, unsupported: bool, count: usize) {
        add(
            if unsupported {
                &self.requiretls_held_unsupported
            } else {
                &self.requiretls_held_tls
            },
            count as u64,
        );
    }

    /// Destinataires d'un envoi `TLS-Required: No` servis en TLS opportuniste (décision W13).
    pub fn tls_required_no(&self, count: usize) {
        add(&self.tls_required_no, count as u64);
    }

    /// Registre des rapports à émettre, dont les mesures sont ajoutées à [`Self::snapshot`].
    pub fn attach_ledger(&self, ledger: ReportLedger) {
        let _ = self.ledger.set(ledger);
    }

    /// Durée d'une transaction.
    pub fn transaction(&self, millis: u64) {
        add(&self.transactions, 1);
        add(&self.transaction_millis_total, millis);
        self.transaction_millis_max
            .fetch_max(millis, Ordering::Relaxed);
    }

    /// Destination injoignable (suspendue).
    pub fn unreachable(&self) {
        add(&self.destinations_unreachable, 1);
    }

    /// Envoi préparé : signé (`signatures` > 0) ou non, illisible.
    pub fn prepared(&self, signatures: usize, malformed: bool) {
        add(&self.prepared, 1);
        if malformed {
            add(&self.malformed, 1);
        } else if signatures > 0 {
            add(&self.dkim_signed, 1);
        } else {
            add(&self.dkim_unsigned, 1);
        }
    }

    /// Scellement ARC d'un transfert préparé (sous-lot 7d).
    pub fn arc_sealing(&self, sealing: ArcSealing) {
        match sealing {
            ArcSealing::NotForwarded => {}
            ArcSealing::Sealed => add(&self.arc_sealed, 1),
            ArcSealing::NoKey => add(&self.arc_no_key, 1),
            ArcSealing::ChainEnded => add(&self.arc_chain_ended, 1),
            ArcSealing::Unreadable => add(&self.arc_unreadable, 1),
        }
    }

    /// Contenu d'un envoi illisible (fichier altéré, stockage indisponible).
    pub fn content_unreadable(&self) {
        add(&self.content_unreadable, 1);
    }

    /// Avis produit, ou supprimé (expéditeur sans boîte).
    pub fn dsn(&self, produced: bool) {
        add(
            if produced {
                &self.dsn_produced
            } else {
                &self.dsn_suppressed
            },
            1,
        );
    }

    /// Transfert d'un alias vers l'extérieur fait par la route locale.
    pub fn forwarded(&self, result: ForwardResult) {
        add(
            match result {
                ForwardResult::Queued => &self.forwards_queued,
                ForwardResult::Limited => &self.forwards_limited,
                ForwardResult::Refused => &self.forwards_refused,
                ForwardResult::Junk => &self.forwards_junk,
            },
            1,
        );
    }

    /// Message reçu par la route locale sur une adresse de retour (avis d'un transfert).
    pub fn returned(&self) {
        add(&self.returns_received, 1);
    }

    /// Transferts de la route locale non faits faute de place dans la limite de l'organisation
    /// (sonde).
    pub fn forwards_limited(&self) -> u64 {
        self.forwards_limited.load(Ordering::Relaxed)
    }

    /// Écriture d'un résultat refusée ou sans réponse.
    pub fn result_write_failure(&self) {
        add(&self.result_write_failures, 1);
    }

    /// Lot de résultats gardé en mémoire, compté jusqu'à ce que la valeur rendue disparaisse.
    pub(super) fn result_waiting(&self) -> ResultWaiting {
        self.results_waiting.fetch_add(1, Ordering::Relaxed);
        ResultWaiting(self.results_waiting.clone())
    }

    /// Lots de résultats gardés en mémoire, pas encore écrits (sonde).
    pub fn waiting(&self) -> u64 {
        self.results_waiting.load(Ordering::Relaxed)
    }

    /// Résultats écrits : destinataires perdus (réservation reprise) et expirés.
    pub(super) fn recorded(&self, lost: usize, expired: usize) {
        self.lost(lost);
        add(&self.expired, u64::try_from(expired).unwrap_or(u64::MAX));
    }

    /// Résultat refusé par la base même sous sa forme réduite.
    pub(super) fn result_refused(&self) {
        add(&self.results_refused, 1);
    }

    pub(super) fn set_aside(&self, count: usize) {
        let count = u64::try_from(count).unwrap_or(u64::MAX);
        self.results_aside.store(count, Ordering::Relaxed);
    }

    /// Résultats refusés par la base, mis de côté et tenus par leur bail (sonde).
    pub fn aside(&self) -> u64 {
        self.results_aside.load(Ordering::Relaxed)
    }

    /// Envois non signés depuis le démarrage (sonde).
    pub fn unsigned(&self) -> u64 {
        self.dkim_unsigned.load(Ordering::Relaxed)
    }

    /// Contenus illisibles depuis le démarrage (sonde).
    pub fn unreadable(&self) -> u64 {
        self.content_unreadable.load(Ordering::Relaxed)
    }

    /// Compteurs nommés, pour `/metrics`.
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        let load = |counter: &AtomicU64| counter.load(Ordering::Relaxed);
        let mut values = BTreeMap::new();
        for (name, counter) in [
            ("claims", &self.claims),
            ("recipients_claimed", &self.claimed),
            ("recipients_lost", &self.claims_lost),
            ("recipients_delivered", &self.delivered),
            ("recipients_delivered_local", &self.delivered_local),
            ("recipients_relayed", &self.relayed),
            ("recipients_expired", &self.expired),
            ("recipients_released", &self.released),
            ("connections_opened", &self.connections_opened),
            ("connections_reused", &self.connections_reused),
            ("tls_used", &self.tls_used),
            ("tls_not_offered", &self.tls_not_offered),
            ("tls_fallbacks", &self.tls_fallbacks),
            ("transactions", &self.transactions),
            ("transaction_millis_total", &self.transaction_millis_total),
            ("transaction_millis_max", &self.transaction_millis_max),
            ("destinations_unreachable", &self.destinations_unreachable),
            ("submissions_prepared", &self.prepared),
            ("submissions_malformed", &self.malformed),
            ("dkim_signed", &self.dkim_signed),
            ("dkim_unsigned", &self.dkim_unsigned),
            ("arc_sealed", &self.arc_sealed),
            ("arc_unsealed_no_key", &self.arc_no_key),
            ("arc_unsealed_chain_ended", &self.arc_chain_ended),
            ("arc_unsealed_unreadable", &self.arc_unreadable),
            ("contents_unreadable", &self.content_unreadable),
            ("dsn_produced", &self.dsn_produced),
            ("dsn_suppressed", &self.dsn_suppressed),
            ("forwards_queued", &self.forwards_queued),
            ("forwards_limited", &self.forwards_limited),
            ("forwards_refused", &self.forwards_refused),
            ("forwards_junk", &self.forwards_junk),
            ("returns_received", &self.returns_received),
            ("result_write_failures", &self.result_write_failures),
            ("results_waiting", &self.results_waiting),
            ("results_refused", &self.results_refused),
            ("results_aside", &self.results_aside),
            ("sts_policies_fetched", &self.sts_fetched),
            ("sts_policies_cached", &self.sts_cache_hits),
            ("sts_fetch_errors", &self.sts_fetch_errors),
            ("sts_policies_invalid", &self.sts_invalid),
            ("sts_recipients_held", &self.sts_recipients_held),
            ("dnssec_lookups.secure", &self.dnssec_secure),
            ("dnssec_lookups.insecure", &self.dnssec_insecure),
            ("dnssec_lookups.failed", &self.dnssec_failed),
            ("dane_suspended", &self.dane_suspended),
            ("dane_recipients_held", &self.dane_recipients_held),
            ("requiretls_sent", &self.requiretls_sent),
            ("requiretls_recipients_held.tls", &self.requiretls_held_tls),
            (
                "requiretls_recipients_held.unsupported",
                &self.requiretls_held_unsupported,
            ),
            ("tls_required_no_recipients", &self.tls_required_no),
        ] {
            values.insert(name.to_string(), load(counter));
        }
        for (index, stage) in STAGES.iter().enumerate() {
            let name = stage_name(*stage);
            values.insert(
                format!("recipients_retried.{name}"),
                load(&self.retried[index]),
            );
            values.insert(
                format!("recipients_failed.{name}"),
                load(&self.failed[index]),
            );
        }
        for policy in ConnectionPolicy::ALL {
            let name = policy.as_str();
            values.insert(
                format!("policy_connections.{name}.success"),
                load(&self.policy_success[policy.index()]),
            );
            values.insert(
                format!("policy_connections.{name}.failure"),
                load(&self.policy_failure[policy.index()]),
            );
        }
        self.tls_failures.snapshot("tls_failures", &mut values);
        if let Some(ledger) = self.ledger.get() {
            values.extend(ledger.snapshot());
        }
        values
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_are_named_without_personal_data() {
        let metrics = OutboundMetrics::default();
        metrics.claim(3);
        metrics.delivered(false);
        metrics.delivered(true);
        metrics.retried(AttemptStage::Connect);
        metrics.failed(AttemptStage::Rcpt);
        metrics.tls(true, false);
        metrics.tls(false, true);
        metrics.transaction(12);
        metrics.transaction(30);
        metrics.prepared(0, false);
        metrics.arc_sealing(ArcSealing::Sealed);
        metrics.arc_sealing(ArcSealing::NotForwarded);
        let values = metrics.snapshot();
        assert_eq!(values["recipients_claimed"], 3);
        assert_eq!(
            (values["arc_sealed"], values["arc_unsealed_no_key"]),
            (1, 0)
        );
        assert_eq!(values["recipients_delivered"], 1);
        assert_eq!(values["recipients_delivered_local"], 1);
        assert_eq!(values["recipients_retried.connect"], 1);
        assert_eq!(values["recipients_failed.rcpt"], 1);
        assert_eq!(values["tls_fallbacks"], 1);
        assert_eq!(values["transaction_millis_max"], 30);
        assert_eq!(metrics.unsigned(), 1);
        metrics.policy_connection(
            ConnectionPolicy::StsEnforce,
            Some(TlsFailure::CertificateNotTrusted),
        );
        metrics.policy_connection(ConnectionPolicy::None, None);
        metrics.sts_fetch_failed(TlsFailure::StsPolicyInvalid);
        metrics.attach_ledger(ReportLedger::new());
        metrics.policy_connection(ConnectionPolicy::Dane, Some(TlsFailure::TlsaInvalid));
        metrics.dnssec_lookup(Some(true));
        metrics.dnssec_lookup(None);
        metrics.dane_held(2);
        metrics.requiretls_sent();
        metrics.requiretls_held(false, 2);
        metrics.requiretls_held(true, 1);
        metrics.tls_required_no(3);
        let values = metrics.snapshot();
        assert_eq!(values["requiretls_sent"], 1);
        assert_eq!(
            (
                values["requiretls_recipients_held.tls"],
                values["requiretls_recipients_held.unsupported"],
                values["tls_required_no_recipients"]
            ),
            (2, 1, 3)
        );
        assert_eq!(values["policy_connections.dane.failure"], 1);
        assert_eq!(values["tls_failures.tlsa-invalid"], 1);
        assert_eq!(
            (
                values["dnssec_lookups.secure"],
                values["dnssec_lookups.insecure"],
                values["dnssec_lookups.failed"]
            ),
            (1, 0, 1)
        );
        assert_eq!(values["dane_recipients_held"], 2);
        assert_eq!(values["policy_connections.sts_enforce.failure"], 1);
        assert_eq!(values["policy_connections.none.success"], 1);
        assert_eq!(values["tls_failures.certificate-not-trusted"], 1);
        assert_eq!(values["sts_policies_invalid"], 1);
        assert_eq!(values["report_ledger.pending"], 0);
        assert!(values.keys().all(|key| !key.contains('@')));
    }
}
