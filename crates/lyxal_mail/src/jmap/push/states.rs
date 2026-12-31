// SPDX-License-Identifier: AGPL-3.0-only

//! États annoncés par une notification : un par type, le même texte que `Foo/get` au même moment,
//! et leur ensemble dans un seul identifiant.

use std::collections::BTreeMap;

use lyxal_mail_proto::jmap::core::push::PushTypes;

use super::super::state::{self, QuotaState};
use crate::changes::AccountState;
use crate::models::SyncPoint;

/// Version de l'identifiant d'événement.
const VERSION: &str = "1";
/// Types numérotés, dans l'ordre de l'identifiant ; `Quota` vient après.
const NUMBERED: [&str; 8] = [
    "Mailbox",
    "Email",
    "Thread",
    "EmailDelivery",
    "Identity",
    "EmailSubmission",
    "VacationResponse",
    "SieveScript",
];
/// Types que ce nœud ne sert pas sans filtres.
const FILTERS: [&str; 2] = ["VacationResponse", "SieveScript"];

/// États d'un compte à un moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct States {
    numbers: [i64; NUMBERED.len()],
    quota: QuotaState,
}

impl States {
    /// États du compte ; `default_quota` : limite de son organisation.
    pub(super) fn of(state: &AccountState, default_quota: Option<i64>) -> Self {
        Self {
            numbers: [
                state.mailbox,
                state.email,
                state.thread,
                state.delivery,
                state.identity,
                state.submission,
                state.vacation,
                state.sieve,
            ],
            quota: QuotaState {
                used: state.used_bytes,
                limit: state.quota_bytes.or(default_quota),
            },
        }
    }

    /// Identifiant de l'ensemble, en ASCII visible : `id:` d'EventSource, `pushState` de WebSocket.
    pub(super) fn id(&self) -> String {
        let quota = [Some(self.quota.used), self.quota.limit];
        let numbers = self.numbers.into_iter().chain(quota.into_iter().flatten());
        numbers.fold(VERSION.to_owned(), |id, number| format!("{id}.{number}"))
    }

    /// Lit un identifiant ; `None` s'il n'a pas été écrit par [`Self::id`].
    pub(super) fn parse(id: &str) -> Option<Self> {
        let mut parts = id.split('.');
        if parts.next()? != VERSION {
            return None;
        }
        let mut next = || -> Option<Option<i64>> {
            let Some(text) = parts.next() else {
                return Some(None);
            };
            let number: i64 = text.parse().ok()?;
            (number >= 0 && number.to_string() == text).then_some(Some(number))
        };
        let mut numbers = [0; NUMBERED.len()];
        for number in &mut numbers {
            *number = next()??;
        }
        let quota = QuotaState {
            used: next()??,
            limit: next()?,
        };
        next()?.is_none().then_some(Self { numbers, quota })
    }

    /// Nouvel état de chaque type voulu qui diffère de `known` ; tous sans `known`. `filters` : le
    /// nœud sert l'absence et les scripts.
    pub(super) fn changed(
        &self,
        known: Option<&Self>,
        types: &PushTypes,
        filters: bool,
    ) -> BTreeMap<&'static str, String> {
        let wanted = |name: &str| types.contains(name) && (filters || !FILTERS.contains(&name));
        let mut changed = BTreeMap::new();
        for (index, name) in NUMBERED.into_iter().enumerate() {
            let number = self.numbers[index];
            if wanted(name) && known.is_none_or(|known| known.numbers[index] != number) {
                changed.insert(name, state::write(SyncPoint::at(number)));
            }
        }
        if wanted("Quota") && known.is_none_or(|known| known.quota != self.quota) {
            changed.insert("Quota", self.quota.write());
        }
        changed
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn states() -> AccountState {
        AccountState {
            mailbox: 9,
            email: 8,
            thread: 7,
            delivery: 6,
            identity: 5,
            submission: 4,
            vacation: 3,
            sieve: 2,
            used_bytes: 1_000,
            quota_bytes: None,
            gone: false,
        }
    }

    #[test]
    fn an_id_is_read_back_or_refused() {
        let free = States::of(&states(), None);
        assert_eq!(free.id(), "1.9.8.7.6.5.4.3.2.1000");
        let bound = States::of(&states(), Some(5_000));
        assert_eq!(bound.id(), "1.9.8.7.6.5.4.3.2.1000.5000");
        let own = AccountState {
            quota_bytes: Some(20),
            ..states()
        };
        let own = States::of(&own, Some(5_000));
        for written in [free, bound, own] {
            assert_eq!(States::parse(&written.id()), Some(written));
            assert!(written.id().bytes().all(|byte| byte.is_ascii_graphic()));
        }
        assert_eq!(own.quota.limit, Some(20));
        for wrong in [
            "",
            "1",
            "2.9.8.7.6.5.4.3.2.1000",
            "1.9.8.7.6.5.4.3.2",
            "1.9.8.7.6.5.4.3.2.1000.5.5",
            "1.9.8.7.6.5.4.3.2.1000.",
            "1.9.8.7.6.5.4.3.2.-1",
            "1.9.8.7.6.5.4.3.2.+1",
            "1.9.8.7.6.5.4.3.02.1",
            "1.9.8.7.6.5.4.3.2.99999999999999999999",
            " 1.9.8.7.6.5.4.3.2.1",
        ] {
            assert_eq!(States::parse(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn only_what_changed_and_is_wanted_is_told() {
        let known = States::of(&states(), Some(10));
        let now = AccountState {
            mailbox: 10,
            sieve: 3,
            ..states()
        };
        let now = States::of(&now, Some(11));
        let only =
            |names: &[&str]| PushTypes::Only(names.iter().map(|name| (*name).to_owned()).collect());
        let told = |types, filters| {
            let changed = now.changed(Some(&known), &types, filters);
            changed.into_iter().collect::<Vec<_>>()
        };
        let quota = ("Quota", "1.1000.11".to_owned());
        let (mailbox, sieve) = (("Mailbox", "1.10".into()), ("SieveScript", "1.3".into()));
        let all = vec![mailbox.clone(), quota.clone(), sieve];
        assert_eq!(told(PushTypes::All, true), all);
        assert_eq!(told(PushTypes::All, false), vec![mailbox, quota]);
        assert_eq!(told(only(&["Email", "Inconnu"]), true), vec![]);
        assert_eq!(now.changed(None, &PushTypes::All, true).len(), 9);
        assert!(now.changed(Some(&now), &PushTypes::All, true).is_empty());
    }

    /// Un identifiant vient du client : lu, il est exactement celui que ses états écrivent.
    #[test]
    fn any_text_is_read_exactly_or_refused() {
        let seed = fastrand::u64(..);
        let mut rng = fastrand::Rng::with_seed(seed);
        let mut read = 0;
        for _ in 0..200_000 {
            let mut id: Vec<u8> = States::of(&states(), rng.bool().then_some(5)).id().into();
            for _ in 0..rng.u8(0..4) {
                let at = rng.usize(0..id.len());
                match rng.u8(0..3) {
                    0 => id[at] = *rng.choice(b"0123456789.-+ x\xc3").unwrap(),
                    1 => id.insert(at, rng.u8(b'0'..=b'9')),
                    _ => id.truncate(at.max(1)),
                }
            }
            let id = String::from_utf8_lossy(&id);
            if let Some(states) = States::parse(&id) {
                assert_eq!(states.id(), id, "graine {seed}");
                read += 1;
            }
        }
        assert!(read > 1_000, "{read}");
    }
}
