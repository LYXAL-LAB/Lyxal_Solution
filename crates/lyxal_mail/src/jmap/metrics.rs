// SPDX-License-Identifier: AGPL-3.0-only

//! Compteurs des envois JMAP du nœud, sans adresse, compte ni sujet.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

#[derive(Default)]
pub(super) struct SendingMetrics {
    sent: AtomicU64,
    delayed: AtomicU64,
    canceled: AtomicU64,
    /// Par type de refus, liste fermée du serveur.
    refused: Mutex<BTreeMap<&'static str, u64>>,
}

impl SendingMetrics {
    pub(super) fn sent(&self, delayed: bool) {
        self.sent.fetch_add(1, Ordering::Relaxed);
        if delayed {
            self.delayed.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub(super) fn canceled(&self) {
        self.canceled.fetch_add(1, Ordering::Relaxed);
    }

    pub(super) fn refused(&self, kind: &'static str) {
        let mut refused = self.refused.lock().unwrap_or_else(PoisonError::into_inner);
        *refused.entry(kind).or_default() += 1;
    }

    pub(super) fn snapshot(&self) -> BTreeMap<String, u64> {
        let load = |counter: &AtomicU64| counter.load(Ordering::Relaxed);
        let refused = self.refused.lock().unwrap_or_else(PoisonError::into_inner);
        let refused = refused
            .iter()
            .map(|(kind, count)| (format!("submissions.refused.{kind}"), *count));
        [
            ("submissions.sent".to_owned(), load(&self.sent)),
            ("submissions.delayed".to_owned(), load(&self.delayed)),
            ("submissions.canceled".to_owned(), load(&self.canceled)),
        ]
        .into_iter()
        .chain(refused)
        .collect()
    }
}
