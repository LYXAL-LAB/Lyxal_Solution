// SPDX-License-Identifier: AGPL-3.0-only

//! Deux versions d'un événement, puis le message de l'une remis à l'autre : tout texte écrit se
//! relit, et rejouer un message ne change plus rien. Puis l'une demandée comme contre-proposition,
//! ou refus d'une contre-proposition, de l'autre.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    ical::{parse_calendar, Calendar},
    itip::{Applied, Scheduling},
    tz::Zone,
    Address, Limits,
};

fn read(text: &[u8], limits: &Limits) -> Option<Calendar> {
    Some(parse_calendar(text, limits).ok()?.value)
}

fuzz_target!(|data: &[u8]| {
    let limits = Limits::default();
    let half = data.windows(4).position(|end| end == b"\n--\n");
    let (first, second) = half.map_or((data, data), |at| (&data[..at + 1], &data[at + 4..]));
    let (Some(old), Some(new)) = (read(first, &limits), read(second, &limits)) else {
        return;
    };
    let people = ["a@x.fr", "b@x.fr"].map(|one| Address::new(one).expect("adresse"));
    for owner in &people {
        let scheduling = Scheduling {
            owner: std::slice::from_ref(owner),
            zone: &Zone::Utc,
            now: "2026-05-01T08:00:00Z".parse().expect("instant"),
            limits: &limits,
        };
        for (old, new) in [(Some(&old), Some(&new)), (None, Some(&new)), (Some(&old), None)] {
            let Ok(changes) = scheduling.changes(old, new) else {
                continue;
            };
            if let Some(text) = &changes.text {
                assert!(read(text.as_bytes(), &limits).is_some(), "texte rangé");
            }
            for message in &changes.messages {
                assert!(!message.recipients.is_empty());
                // Seule raison permise : un message un peu plus long qu'un texte à la limite
                let sent = read(message.text.as_bytes(), &limits);
                assert!(sent.is_some() || data.len() > 1024, "message illisible");
            }
        }
        // Reprendre deux fois les mêmes réponses ne change plus rien
        if let Ok(Some(text)) = scheduling.keep_answers(&old, &new) {
            match read(text.as_bytes(), &limits) {
                Some(merged) => {
                    let again = scheduling.keep_answers(&old, &merged);
                    assert!(!matches!(again, Ok(Some(_))), "réponses reprises deux fois");
                }
                None => assert!(data.len() > 1024, "texte illisible"),
            }
        }
        if let Ok(proposal) = scheduling.proposal(&old, &new) {
            let sent = read(proposal.message.text.as_bytes(), &limits);
            assert!(sent.is_some() || data.len() > 1024, "proposition illisible");
        }
        for sender in &people {
            let Ok(Applied::Store { text, .. }) = scheduling.receive(Some(&old), &new, sender)
            else {
                continue;
            };
            let Some(stored) = read(text.as_bytes(), &limits) else {
                assert!(data.len() > 1024, "objet illisible");
                continue;
            };
            let again = scheduling.receive(Some(&stored), &new, sender);
            assert!(!matches!(again, Ok(Applied::Store { .. })), "rejoué deux fois");
        }
    }
});
