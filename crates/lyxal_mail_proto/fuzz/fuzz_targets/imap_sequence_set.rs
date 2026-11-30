// SPDX-License-Identifier: AGPL-3.0-only

//! Ensembles de séquences IMAP (lot 8) : aucun arrêt ; un ensemble lu se résout en intervalles
//! croissants disjoints, et `contains` s'accorde avec eux.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::imap::parse_sequence_set;

fuzz_target!(|raw: &[u8]| {
    let Some((&max, input)) = raw.split_first() else {
        return;
    };
    let max = u32::from(max);
    let Ok(set) = parse_sequence_set(input) else {
        return;
    };
    let Some(ranges) = set.resolve(max) else {
        assert!(set.is_saved_search());
        return;
    };
    for window in ranges.windows(2) {
        assert!(window[0].1 < window[1].0);
    }
    for value in 0..=max.min(300) {
        let inside = ranges
            .iter()
            .any(|&(start, end)| start <= value && value <= end);
        assert_eq!(inside, set.contains(value, max));
    }
});
