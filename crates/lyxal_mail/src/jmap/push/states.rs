// SPDX-License-Identifier: AGPL-3.0-only

//! États annoncés par une notification : un par type, le même texte que `Foo/get` au même moment,
//! et leur ensemble dans un seul identifiant.

use std::collections::BTreeMap;

use lyxal_jmap::push::PushTypes;

use super::super::state::{self, QuotaState};
use crate::changes::AccountState;
use crate::models::{PushNumbers, SyncPoint};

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
    /// États du compte.
    pub(super) fn of(state: &AccountState) -> Self {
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
                limit: state.quota_bytes.or(state.default_quota_bytes),
            },
        }
    }

    /// Numéros rangés avec un abonnement.
    fn stored(numbers: &PushNumbers) -> Self {
        let quota = |index: usize| numbers.quota.get(index).copied();
        Self {
            numbers: [
                numbers.mailbox,
                numbers.email,
                numbers.thread,
                numbers.email_delivery,
                numbers.identity,
                numbers.email_submission,
                numbers.vacation_response,
                numbers.sieve_script,
            ],
            quota: QuotaState {
                used: quota(0).unwrap_or_default(),
                limit: quota(1).filter(|limit| *limit >= 0),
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

/// Types qui ont un état sur ce nœud.
pub(crate) fn served(filters: bool) -> Vec<String> {
    let numbered = NUMBERED
        .into_iter()
        .filter(|name| filters || !FILTERS.contains(name));
    numbered.chain(["Quota"]).map(ToOwned::to_owned).collect()
}

/// États à annoncer à un abonnement : nouvel état de chaque type servi et voulu (`types` absents :
/// tous) qui diffère de `sent`.
pub(crate) fn since(
    sent: &PushNumbers,
    now: &PushNumbers,
    types: Option<&[String]>,
    filters: bool,
) -> BTreeMap<&'static str, String> {
    let types = types.map_or(PushTypes::All, |names| {
        PushTypes::Only(names.iter().cloned().collect())
    });
    States::stored(now).changed(Some(&States::stored(sent)), &types, filters)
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
            default_quota_bytes: None,
            gone: false,
        }
    }

    fn of(state: &AccountState, default_quota_bytes: Option<i64>) -> States {
        States::of(&AccountState {
            default_quota_bytes,
            ..*state
        })
    }

    #[test]
    fn an_id_is_read_back_or_refused() {
        let free = of(&states(), None);
        assert_eq!(free.id(), "1.9.8.7.6.5.4.3.2.1000");
        let bound = of(&states(), Some(5_000));
        assert_eq!(bound.id(), "1.9.8.7.6.5.4.3.2.1000.5000");
        let own = AccountState {
            quota_bytes: Some(20),
            ..states()
        };
        let own = of(&own, Some(5_000));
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
        let known = of(&states(), Some(10));
        let now = AccountState {
            mailbox: 10,
            sieve: 3,
            ..states()
        };
        let now = of(&now, Some(11));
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

    #[test]
    fn a_subscription_hears_what_differs_from_its_last_numbers() {
        let sent = PushNumbers {
            mailbox: 9,
            email: 8,
            thread: 7,
            email_delivery: 6,
            identity: 5,
            email_submission: 4,
            vacation_response: 3,
            sieve_script: 2,
            quota: vec![1_000, -1],
        };
        let mut now = sent.clone();
        assert!(since(&sent, &now, None, true).is_empty());
        now.email_delivery = 8;
        now.sieve_script = 3;
        now.quota = vec![1_200, -1];
        let told = since(&sent, &now, None, true);
        let expected = [
            ("EmailDelivery", "1.8"),
            ("Quota", "1.1200"),
            ("SieveScript", "1.3"),
        ];
        assert_eq!(
            told,
            expected
                .map(|(name, state)| (name, state.to_owned()))
                .into()
        );
        let only = ["SieveScript".to_owned(), "Email".to_owned()];
        assert_eq!(since(&sent, &now, Some(&only), true).len(), 1);
        assert!(since(&sent, &now, Some(&only), false).is_empty());
        assert!(since(&sent, &now, Some(&[]), true).is_empty());
        assert_eq!((served(true).len(), served(false).len()), (9, 7));
    }

    /// Un identifiant vient du client : lu, il est exactement celui que ses états écrivent.
    #[test]
    fn any_text_is_read_exactly_or_refused() {
        let seed = fastrand::u64(..);
        let mut rng = fastrand::Rng::with_seed(seed);
        let mut read = 0;
        for _ in 0..200_000 {
            let mut id: Vec<u8> = of(&states(), rng.bool().then_some(5)).id().into();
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
