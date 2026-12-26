// SPDX-License-Identifier: AGPL-3.0-only

//! Une édition ne change que les lignes désignées. Le premier octet choisit la ligne, le deuxième
//! l'action.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    ical::{parse_calendar, Calendar, Entry, Property, Value},
    text::{Edit, Param},
    Limits,
};

fn entries(calendar: &Calendar) -> Vec<Entry> {
    calendar
        .top_level()
        .flat_map(|(_, component)| component.entries().to_vec())
        .collect()
}

fuzz_target!(|data: &[u8]| {
    let [position, action, text @ ..] = data else {
        return;
    };
    let limits = Limits::default();
    let Ok(parsed) = parse_calendar(text, &limits) else {
        return;
    };
    let before = entries(&parsed.value);
    if before.is_empty() {
        return;
    }
    let index = usize::from(*position) % before.len();
    let line = before[index].line().expect("propriété lue");
    let comment = Entry::new(Property::Comment, Value::Text("é, ; \\ \n".repeat(20)));
    let content = comment.to_line().expect("texte permis");
    let mut expected = before.clone();
    let edit = match action % 3 {
        0 => {
            expected[index] = comment;
            Edit::replace(line, content)
        }
        1 => {
            expected.insert(index + 1, comment);
            Edit::insert_after(line, content)
        }
        _ => Edit::set_param(line, Param::new("X-LYXAL", "a\"b;c^")),
    };
    let Ok(edited) = parsed.value.apply(vec![edit], &limits) else {
        // Refus permis : borne dépassée, ou `CR` isolé dans la ligne dont on change un paramètre.
        assert!(
            text.len() > 1024 || text.contains(&b'\r'),
            "édition refusée"
        );
        return;
    };
    let after = entries(&edited.value);
    if action % 3 == 2 {
        assert_eq!(after[index].param("X-LYXAL"), Some("a\"b;c^"));
        expected[index] = after[index].clone();
    }
    assert!(after == expected, "une autre ligne a changé");
});
