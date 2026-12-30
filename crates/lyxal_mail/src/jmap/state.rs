// SPDX-License-Identifier: AGPL-3.0-only

//! États JMAP, opaques pour le client.
//!
//! * `Mailbox`, `Email`, `Thread` : `1.<state>`, ou `1.<state>.<base>` au milieu d'une
//!   synchronisation en plusieurs pages ([`SyncPoint`]) ;
//! * `Quota` : `1.<volume>.<limite>`, ce qui suffit à dire ce qui a changé.

use crate::models::SyncPoint;

/// Version de l'écriture : un état d'une autre version est refusé, le client relit tout.
const VERSION: &str = "1";

/// Écrit un point de synchronisation.
pub(super) fn write(point: SyncPoint) -> String {
    if point.state == point.base {
        format!("{VERSION}.{}", point.state)
    } else {
        format!("{VERSION}.{}.{}", point.state, point.base)
    }
}

/// Lit un point ; `None` s'il n'a pas été écrit par [`write`].
pub(super) fn read(text: &str) -> Option<SyncPoint> {
    let point = match *numbers(text)?.as_slice() {
        [state] => SyncPoint::at(state),
        [state, base] if base < state => SyncPoint { state, base },
        _ => return None,
    };
    Some(point)
}

/// État d'un quota : volume pris et limite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct QuotaState {
    /// Octets pris.
    pub used: i64,
    /// Limite ; `None` sans quota.
    pub limit: Option<i64>,
}

impl QuotaState {
    pub(super) fn write(self) -> String {
        match self.limit {
            Some(limit) => format!("{VERSION}.{}.{limit}", self.used),
            None => format!("{VERSION}.{}", self.used),
        }
    }

    pub(super) fn read(text: &str) -> Option<Self> {
        match *numbers(text)?.as_slice() {
            [used] => Some(Self { used, limit: None }),
            [used, limit] => Some(Self {
                used,
                limit: Some(limit),
            }),
            _ => None,
        }
    }
}

/// Un ou deux nombres après la version, écrits d'une seule façon.
fn numbers(text: &str) -> Option<Vec<i64>> {
    let rest = text.strip_prefix(VERSION)?.strip_prefix('.')?;
    let numbers: Vec<i64> = rest
        .splitn(3, '.')
        .map(|number| {
            let read: i64 = number.parse().ok()?;
            (read >= 0 && read.to_string() == number).then_some(read)
        })
        .collect::<Option<_>>()?;
    (numbers.len() <= 2).then_some(numbers)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn a_state_carries_both_numbers() {
        assert_eq!(write(SyncPoint::at(12)), "1.12");
        let page = SyncPoint { state: 12, base: 7 };
        assert_eq!(write(page), "1.12.7");
        assert_eq!(read("1.12.7"), Some(page));
        assert_eq!(read("1.0"), Some(SyncPoint::at(0)));
        for wrong in [
            "",
            "1",
            "1.",
            "2.12",
            "12",
            "1.-1",
            "1.+1",
            "1.01",
            "1.7.7",
            "1.7.12",
            "1.3.2.1",
            "1.1.x",
            "1.99999999999999999999",
        ] {
            assert_eq!(read(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_quota_state_carries_usage_and_limit() {
        for state in [
            QuotaState {
                used: 5,
                limit: None,
            },
            QuotaState {
                used: 5,
                limit: Some(3),
            },
        ] {
            assert_eq!(QuotaState::read(&state.write()), Some(state));
        }
        assert_eq!(QuotaState::read("1.5.3.1"), None);
    }
}
