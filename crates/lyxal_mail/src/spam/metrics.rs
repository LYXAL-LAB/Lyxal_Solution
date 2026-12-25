// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures de l'anti-spam d'un nœud (plan du lot 11, §7.3) : messages analysés ou non (par
//! motif), verdicts par classe, histogramme du score, durées des temps de l'analyse et de la
//! préparation, questions DNS par sorte et par issue (par identifiant de liste du jeu de
//! règles), étiquettes vues par nom, refus SMTP, mises en quarantaine, transferts sautés, classifieur consulté ou non,
//! apprentissage, réputation. Aucune adresse, aucun domaine, aucune adresse IP, aucun sujet, aucun
//! mot : les clés ne viennent que du code et du jeu de règles embarqué.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::models::QuarantineReason;

/// Fenêtre de la sonde des listes DNS (plan §7.4).
const HEALTH_WINDOW: Duration = Duration::from_secs(300);
/// Tranche de la fenêtre.
const HEALTH_SLOT: Duration = Duration::from_secs(30);

/// Motif d'un message non analysé (verdict `not_scanned`, remise normale).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotScannedReason {
    /// Mémoire du nœud insuffisante pour l'analyse.
    Memory,
    /// Message illisible par l'analyse.
    Unreadable,
    /// Analyse arrêtée par une panne interne.
    Failed,
    /// Préparation du verdict (`fn::mail_spam_prepare`, réglages) en échec.
    Prepare,
    /// Anti-spam coupé par l'organisation.
    Disabled,
}

impl NotScannedReason {
    fn as_str(self) -> &'static str {
        match self {
            Self::Memory => "memory",
            Self::Unreadable => "unreadable",
            Self::Failed => "failed",
            Self::Prepare => "prepare",
            Self::Disabled => "disabled",
        }
    }
}

/// Issue d'une question à une liste DNS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DnsOutcome {
    /// Réponse dans `127.0.0.0/8`.
    Listed,
    /// Nom absent de la liste.
    Clean,
    /// Délai des questions DNS dépassé.
    Timeout,
    /// Panne du résolveur, clé de la liste illisible.
    Error,
    /// Réponse hors de `127.0.0.0/8` : refus de l'opérateur ou zone détournée.
    Refused,
    /// Borne des questions par message atteinte : question non posée.
    Skipped,
}

impl DnsOutcome {
    fn as_str(self) -> &'static str {
        match self {
            Self::Listed => "listed",
            Self::Clean => "clean",
            Self::Timeout => "timeout",
            Self::Error => "error",
            Self::Refused => "refused",
            Self::Skipped => "skipped",
        }
    }

    /// Compte comme un échec pour la sonde (question posée, sans réponse utilisable).
    fn failed(self) -> bool {
        matches!(self, Self::Timeout | Self::Error | Self::Refused)
    }
}

#[derive(Default)]
struct Inner {
    counters: BTreeMap<String, u64>,
    /// Questions aux listes DNS par tranche : (début, posées, en échec).
    health: VecDeque<(Instant, u64, u64)>,
}

/// Compteurs de l'anti-spam d'un nœud.
#[derive(Default)]
pub struct SpamMetrics {
    inner: Mutex<Inner>,
}

impl SpamMetrics {
    fn add(&self, key: &str, value: u64) {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        match inner.counters.get_mut(key) {
            Some(counter) => *counter = counter.saturating_add(value),
            None => {
                inner.counters.insert(key.to_string(), value);
            }
        }
    }

    pub(crate) fn analysed(&self) {
        self.add("analysed", 1);
    }

    pub(crate) fn not_scanned(&self, reason: NotScannedReason) {
        self.add(&format!("not_scanned.{}", reason.as_str()), 1);
    }

    pub(crate) fn timed_out(&self) {
        self.add("analysis_timed_out", 1);
    }

    /// Durée d'un temps de l'analyse (`phase1`, `dns`, `phase3`), de la préparation (`prepare`), du
    /// classifieur (`classify`) ou de l'apprentissage (`train_batch`, `retrain`, `model_load`).
    pub(crate) fn duration(&self, phase: &'static str, elapsed: Duration) {
        let micros = u64::try_from(elapsed.as_micros()).unwrap_or(u64::MAX);
        self.add(&format!("{phase}_micros"), micros);
        self.add(&format!("{phase}_count"), 1);
    }

    /// Verdict d'une organisation pour un message, et tranche de son score.
    pub(crate) fn verdict(&self, class: &'static str, score: f32) {
        self.add(&format!("verdict.{class}"), 1);
        let step = if score < 0.0 {
            "lt0"
        } else if score < 2.0 {
            "0_2"
        } else if score < 5.0 {
            "2_5"
        } else if score < 10.0 {
            "5_10"
        } else if score < 20.0 {
            "10_20"
        } else {
            "ge20"
        };
        self.add(&format!("score.{step}"), 1);
    }

    /// Étiquette vue (nom d'une règle du jeu embarqué).
    pub(crate) fn tag(&self, rule: &str) {
        self.add(&format!("tag.{rule}"), 1);
    }

    /// Question d'existence (`address`, `mx`) et son issue (`found`, `absent`, `unknown`).
    pub(crate) fn exists(&self, kind: &'static str, outcome: &'static str) {
        self.add(&format!("dns.exists.{kind}.{outcome}"), 1);
    }

    /// Question à une liste DNS (`list` : identifiant du jeu de règles) et son issue.
    pub(crate) fn dnsbl(&self, list: &str, outcome: DnsOutcome) {
        self.add(&format!("dns.dnsbl.{list}.{}", outcome.as_str()), 1);
        if outcome == DnsOutcome::Skipped {
            return;
        }
        let now = Instant::now();
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        while inner
            .health
            .front()
            .is_some_and(|(start, _, _)| now.duration_since(*start) > HEALTH_WINDOW)
        {
            inner.health.pop_front();
        }
        let failed = u64::from(outcome.failed());
        match inner.health.back_mut() {
            Some((start, asked, failures)) if now.duration_since(*start) < HEALTH_SLOT => {
                *asked += 1;
                *failures += failed;
            }
            _ => inner.health.push_back((now, 1, failed)),
        }
    }

    /// Zone de `spam_dnsbl` hors du catalogue (conditions non lues) : jamais interrogée.
    pub(crate) fn zone_ignored(&self) {
        self.add("dnsbl_zones_ignored", 1);
    }

    /// Refus SMTP `550 5.7.1` d'un message jugé à refuser par tous ses comptes.
    pub(crate) fn refused(&self) {
        self.add("smtp_refused", 1);
    }

    /// Message retenu en quarantaine pour un compte, par raison.
    pub(crate) fn quarantined(&self, reason: QuarantineReason) {
        self.add(
            match reason {
                QuarantineReason::Score => "quarantined.score",
                QuarantineReason::Attachment => "quarantined.attachment",
                QuarantineReason::Dmarc => "quarantined.dmarc",
            },
            1,
        );
    }

    /// Verdict « à refuser » ramené à « indésirable » (un autre destinataire l'accepte, route
    /// locale, adresse de retour).
    pub(crate) fn reject_downgraded(&self) {
        self.add("reject_downgraded", 1);
    }

    /// Classifieur, par organisation et message : `consulted`, `inactive` (pas assez
    /// d'échantillons, jamais entraîné, coupé sur le nœud), `not_cached` (modèle en cours de
    /// chargement : verdict sans lui), `no_tokens` (analyse arrêtée à son échéance), `failed`.
    pub(crate) fn classifier(&self, outcome: &'static str) {
        self.add(&format!("classifier.{outcome}"), 1);
    }

    /// Classe de probabilité rendue par le classifieur (nom d'étiquette du code).
    pub(crate) fn probability(&self, tag: &'static str) {
        self.add(&format!("classifier.{tag}"), 1);
    }

    /// Compteur de l'apprentissage et du cache des modèles (nom écrit dans le code).
    pub(crate) fn learning(&self, name: &'static str, value: u64) {
        if value > 0 {
            self.add(&format!("learning.{name}"), value);
        }
    }

    /// Réputation : adresses écrites comptées (`sent`), pannes (`unavailable` : message jugé sans
    /// elle ; `sent_failed`).
    pub(crate) fn reputation(&self, name: &'static str, value: u64) {
        if value > 0 {
            self.add(&format!("reputation.{name}"), value);
        }
    }

    /// Message reçu sur une adresse piège, par issue de son apprentissage.
    pub(crate) fn trap(&self, name: &'static str) {
        self.add(&format!("traps.{name}"), 1);
    }

    /// Copie d'un message remise sans nos en-têtes `X-Spam-*` : budget mémoire du nœud atteint.
    pub(crate) fn headers_skipped(&self) {
        self.add("headers_skipped", 1);
    }

    /// Transfert d'un alias non fait : message indésirable (décision J8).
    pub(crate) fn forward_skipped(&self) {
        self.add("forwards_skipped", 1);
    }

    /// Questions aux listes DNS des cinq dernières minutes : (posées, en échec).
    pub fn dnsbl_health(&self) -> (u64, u64) {
        let now = Instant::now();
        let inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        inner
            .health
            .iter()
            .filter(|(start, _, _)| now.duration_since(*start) <= HEALTH_WINDOW)
            .fold((0, 0), |(asked, failed), (_, a, f)| (asked + a, failed + f))
    }

    /// Relevé des compteurs (noms stables ; clés tirées du code et du jeu de règles seulement).
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .counters
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_and_the_dnsbl_window_add_up() {
        let metrics = SpamMetrics::default();
        metrics.analysed();
        metrics.verdict("junk", 7.5);
        metrics.verdict("ham", -1.0);
        metrics.dnsbl("STWT_RBL_SPAMHAUS_IP", DnsOutcome::Listed);
        metrics.dnsbl("STWT_RBL_SPAMHAUS_IP", DnsOutcome::Refused);
        metrics.dnsbl("STWT_RBL_SPAMHAUS_IP", DnsOutcome::Skipped);
        let snapshot = metrics.snapshot();
        assert_eq!(snapshot["analysed"], 1);
        assert_eq!(snapshot["verdict.junk"], 1);
        assert_eq!(snapshot["score.5_10"], 1);
        assert_eq!(snapshot["score.lt0"], 1);
        assert_eq!(snapshot["dns.dnsbl.STWT_RBL_SPAMHAUS_IP.refused"], 1);
        // Une question non posée ne compte pas pour la sonde
        assert_eq!(metrics.dnsbl_health(), (2, 1));
    }
}
