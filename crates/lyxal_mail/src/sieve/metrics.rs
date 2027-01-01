// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures des filtres Sieve d'un nœud (plan du lot 10, §4.5 et §12) : exécutions et leur
//! durée, erreurs par motif (garde implicite), scripts cassés, cache des scripts compilés,
//! demandes servies par la base, redirections et réponses d'absence faites ou sautées par motif,
//! réponses d'absence des comptes (hors script), copies `:fcc`, messages modifiés, abandons et refus. Aucun nom de script, aucune adresse,
//! aucun compte.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use lyxal_mail_proto::sieve::RunError;

use super::AbsenceSkip;

/// Motif d'une redirection ou d'une réponse d'absence non faite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkipReason {
    /// Limite d'envoi atteinte (transferts de l'organisation, messages du compte, redirections
    /// par message).
    Limit,
    /// Refusée par la file : redirection vers l'extérieur fermée par l'organisation, adresse
    /// refusée.
    Forbidden,
    /// Message rangé en « Junk » par la réception.
    Junk,
    /// Réponse d'absence déjà faite à cet expéditeur dans la période.
    Period,
    /// Boucle : message déjà passé 3 fois par nos nœuds, ou destinataire qui est une adresse du
    /// compte lui-même.
    Loop,
}

impl SkipReason {
    /// Tous les motifs, dans l'ordre des mesures.
    pub const ALL: [Self; 5] = [
        Self::Limit,
        Self::Forbidden,
        Self::Junk,
        Self::Period,
        Self::Loop,
    ];

    /// Nom du motif.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Limit => "limit",
            Self::Forbidden => "forbidden",
            Self::Junk => "junk",
            Self::Period => "period",
            Self::Loop => "loop",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Limit => 0,
            Self::Forbidden => 1,
            Self::Junk => 2,
            Self::Period => 3,
            Self::Loop => 4,
        }
    }
}

/// Motifs d'une erreur d'exécution, dans l'ordre des mesures.
const ERRORS: [&str; 6] = [
    "instructions",
    "memory",
    "deadline",
    "include",
    "script",
    "other",
];

fn error_index(error: &RunError) -> usize {
    match error {
        RunError::Instructions => 0,
        RunError::Memory => 1,
        RunError::Deadline => 2,
        RunError::TooManyIncludes | RunError::IncludeNotFound(_) => 3,
        RunError::ScriptError(_) => 4,
        _ => 5,
    }
}

/// Issue d'un refus (`reject`, `ereject`) d'un compte (décision V8, question Q3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RejectOutcome {
    /// Refus immédiat dans la session SMTP (tous les destinataires refusent).
    Smtp,
    /// Échec définitif du destinataire sur la route locale (avis par la file).
    Local,
    /// Avis de refus mis en file vers l'expéditeur authentifié.
    Notice,
    /// Aucun avis : expéditeur non authentifié (rétrodiffusion évitée).
    Suppressed,
}

/// Compteurs des filtres Sieve d'un nœud. Partagé par les clones du moteur.
#[derive(Debug, Default)]
pub struct SieveMetrics {
    executions: AtomicU64,
    instructions: AtomicU64,
    run_micros: AtomicU64,
    run_micros_max: AtomicU64,
    errors: [AtomicU64; 6],
    broken: AtomicU64,
    unreadable: AtomicU64,
    cache_hits: AtomicU64,
    cache_misses: AtomicU64,
    cached: AtomicU64,
    requests: AtomicU64,
    seen_truncated: AtomicU64,
    redirects: AtomicU64,
    redirects_skipped: [AtomicU64; 5],
    vacations: AtomicU64,
    vacations_skipped: [AtomicU64; 5],
    absences: AtomicU64,
    absences_skipped: [AtomicU64; 10],
    fcc: AtomicU64,
    edited: AtomicU64,
    discarded: AtomicU64,
    rejected: [AtomicU64; 4],
}

impl SieveMetrics {
    /// Exécution terminée : instructions et durée (demandes à la base comprises).
    pub(crate) fn executed(&self, instructions: usize, micros: u64, error: Option<&RunError>) {
        self.executions.fetch_add(1, Ordering::Relaxed);
        self.instructions.fetch_add(
            u64::try_from(instructions).unwrap_or(u64::MAX),
            Ordering::Relaxed,
        );
        self.run_micros.fetch_add(micros, Ordering::Relaxed);
        self.run_micros_max.fetch_max(micros, Ordering::Relaxed);
        if let Some(error) = error {
            self.errors[error_index(error)].fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Script qui ne compile plus (remise sans filtre).
    pub(crate) fn broken(&self) {
        self.broken.fetch_add(1, Ordering::Relaxed);
    }

    /// Message illisible par l'interprète (remise sans filtre).
    pub(crate) fn unreadable(&self) {
        self.unreadable.fetch_add(1, Ordering::Relaxed);
    }

    /// Script compilé trouvé (vrai) ou non (faux) dans le cache du nœud.
    pub(crate) fn cache(&self, hit: bool) {
        if hit {
            self.cache_hits.fetch_add(1, Ordering::Relaxed);
        } else {
            self.cache_misses.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Scripts compilés gardés par le nœud.
    pub(crate) fn cached(&self, count: usize) {
        self.cached
            .store(u64::try_from(count).unwrap_or(u64::MAX), Ordering::Relaxed);
    }

    /// Demande du script servie par la base (inclusion, dossiers, identifiant vu).
    pub(crate) fn request(&self) {
        self.requests.fetch_add(1, Ordering::Relaxed);
    }

    /// Identifiants vus au-delà de 16 par message : non notés.
    pub(crate) fn seen_truncated(&self, count: usize) {
        self.seen_truncated
            .fetch_add(u64::try_from(count).unwrap_or(u64::MAX), Ordering::Relaxed);
    }

    /// Redirection mise en file (vrai) ou sautée pour `reason`.
    pub(crate) fn redirect(&self, skipped: Option<SkipReason>) {
        match skipped {
            None => self.redirects.fetch_add(1, Ordering::Relaxed),
            Some(reason) => self.redirects_skipped[reason.index()].fetch_add(1, Ordering::Relaxed),
        };
    }

    /// Réponse d'absence mise en file, ou sautée pour `reason`.
    pub(crate) fn vacation(&self, skipped: Option<SkipReason>) {
        match skipped {
            None => self.vacations.fetch_add(1, Ordering::Relaxed),
            Some(reason) => self.vacations_skipped[reason.index()].fetch_add(1, Ordering::Relaxed),
        };
    }

    /// Réponse d'absence d'un compte (`VacationResponse`) mise en file, ou non faite.
    pub(crate) fn absence(&self, skipped: Option<AbsenceSkip>) {
        let position = |reason| AbsenceSkip::ALL.iter().position(|known| *known == reason);
        let counter = skipped
            .and_then(position)
            .and_then(|index| self.absences_skipped.get(index))
            .unwrap_or(&self.absences);
        counter.fetch_add(1, Ordering::Relaxed);
    }

    /// Copie `:fcc` d'une réponse d'absence inscrite.
    pub(crate) fn fcc(&self) {
        self.fcc.fetch_add(1, Ordering::Relaxed);
    }

    /// Message modifié par le script (`editheader`, `replace`, `enclose`) inscrit.
    pub(crate) fn edited(&self) {
        self.edited.fetch_add(1, Ordering::Relaxed);
    }

    /// Message écarté par `discard` (aucun dossier).
    pub(crate) fn discarded(&self) {
        self.discarded.fetch_add(1, Ordering::Relaxed);
    }

    /// Refus d'un compte et son issue.
    pub fn rejected(&self, outcome: RejectOutcome) {
        let index = match outcome {
            RejectOutcome::Smtp => 0,
            RejectOutcome::Local => 1,
            RejectOutcome::Notice => 2,
            RejectOutcome::Suppressed => 3,
        };
        self.rejected[index].fetch_add(1, Ordering::Relaxed);
    }

    /// Valeurs nommées (`sieve_*`), pour `/metrics`.
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        let load = |counter: &AtomicU64| counter.load(Ordering::Relaxed);
        let mut values = BTreeMap::new();
        values.insert("sieve_executions".to_string(), load(&self.executions));
        values.insert("sieve_instructions".to_string(), load(&self.instructions));
        values.insert("sieve_run_micros".to_string(), load(&self.run_micros));
        values.insert(
            "sieve_run_micros_max".to_string(),
            load(&self.run_micros_max),
        );
        for (name, counter) in ERRORS.iter().zip(&self.errors) {
            values.insert(format!("sieve_errors_{name}"), load(counter));
        }
        values.insert("sieve_broken".to_string(), load(&self.broken));
        values.insert("sieve_unreadable".to_string(), load(&self.unreadable));
        values.insert("sieve_cache_hits".to_string(), load(&self.cache_hits));
        values.insert("sieve_cache_misses".to_string(), load(&self.cache_misses));
        values.insert("sieve_cache_scripts".to_string(), load(&self.cached));
        values.insert("sieve_requests".to_string(), load(&self.requests));
        values.insert(
            "sieve_seen_truncated".to_string(),
            load(&self.seen_truncated),
        );
        values.insert("sieve_redirects".to_string(), load(&self.redirects));
        values.insert("sieve_vacations".to_string(), load(&self.vacations));
        for reason in SkipReason::ALL {
            values.insert(
                format!("sieve_redirects_skipped_{}", reason.as_str()),
                load(&self.redirects_skipped[reason.index()]),
            );
            values.insert(
                format!("sieve_vacations_skipped_{}", reason.as_str()),
                load(&self.vacations_skipped[reason.index()]),
            );
        }
        values.insert("sieve_absences".to_string(), load(&self.absences));
        for (reason, counter) in AbsenceSkip::ALL.iter().zip(&self.absences_skipped) {
            values.insert(
                format!("sieve_absences_skipped_{}", reason.as_str()),
                load(counter),
            );
        }
        values.insert("sieve_fcc".to_string(), load(&self.fcc));
        values.insert("sieve_edited".to_string(), load(&self.edited));
        values.insert("sieve_discarded".to_string(), load(&self.discarded));
        for (name, counter) in ["smtp", "local", "notice", "suppressed"]
            .iter()
            .zip(&self.rejected)
        {
            values.insert(format!("sieve_rejected_{name}"), load(counter));
        }
        values
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn counters_are_named_by_motive() {
        let metrics = SieveMetrics::default();
        metrics.executed(12, 30, Some(&RunError::Deadline));
        metrics.executed(5, 10, None);
        metrics.redirect(Some(SkipReason::Forbidden));
        metrics.vacation(None);
        metrics.vacation(Some(SkipReason::Period));
        metrics.absence(None);
        metrics.absence(Some(AbsenceSkip::Failed));
        metrics.rejected(RejectOutcome::Suppressed);
        let values = metrics.snapshot();
        assert_eq!(values["sieve_executions"], 2);
        assert_eq!(values["sieve_instructions"], 17);
        assert_eq!(values["sieve_run_micros_max"], 30);
        assert_eq!(values["sieve_errors_deadline"], 1);
        assert_eq!(values["sieve_redirects_skipped_forbidden"], 1);
        assert_eq!(values["sieve_vacations"], 1);
        assert_eq!(values["sieve_vacations_skipped_period"], 1);
        assert_eq!(values["sieve_absences"], 1);
        assert_eq!(values["sieve_absences_skipped_failed"], 1);
        assert_eq!(values["sieve_rejected_suppressed"], 1);
        assert_eq!(values["sieve_rejected_smtp"], 0);
    }
}
