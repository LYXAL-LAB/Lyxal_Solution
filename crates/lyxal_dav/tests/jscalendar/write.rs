// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture : éditions d'un agenda, et événements neufs.

use super::*;
use lyxal_dav::{
    jscalendar::write_event,
    json::{ConvertError, WriteOptions},
    Limits,
};

/// Classe et propriété d'un refus.
fn why(error: &ConvertError) -> String {
    match error {
        ConvertError::Invalid(name) => format!("invalid {}", name.property()),
        ConvertError::Unwritable(name) => format!("unwritable {}", name.property()),
        ConvertError::UnknownBlob(name) => format!("blob {}", name.property()),
        other => format!("{other:?}"),
    }
}

/// Lignes logiques d'un texte.
fn unfolded(text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n");
    let text = text.replace("\n ", "").replace("\n\t", "");
    text.lines().map(str::to_string).collect()
}

/// Lignes parties et lignes venues.
fn difference(before: &str, after: &str) -> (Vec<String>, Vec<String>) {
    let (mut gone, mut come) = (unfolded(before), Vec::new());
    for line in unfolded(after) {
        match gone.iter().position(|one| *one == line) {
            Some(place) => {
                gone.remove(place);
            }
            None => come.push(line),
        }
    }
    (gone, come)
}

fn edited(calendar: &Calendar, view: &EventView<'_>, rank: usize, wanted: &Object) -> Calendar {
    let edits = view.edits(rank, wanted, &mut Budget::default());
    let edits = edits.unwrap_or_else(|error| {
        panic!(
            "{}\n{}\n{:#?}",
            why(&error),
            calendar.source().as_str(),
            Value::from(wanted.clone())
        )
    });
    calendar.apply(edits, &Limits::default()).unwrap().value
}

/// Changer le seul titre réussit toujours, et ne touche que lui.
pub fn titles(calendar: &Calendar, view: &EventView<'_>) {
    let before = calendar.source().as_str();
    for (rank, one) in view.objects().iter().enumerate().take(20) {
        let same = view.edits(rank, one.object(), &mut Budget::default());
        assert!(same.unwrap().is_empty());
        for mut wanted in [one.object().clone(), one.public_object()] {
            wanted.insert("title".into(), "Titre neuf".into());
            let after = edited(calendar, view, rank, &wanted);
            let (gone, come) = difference(before, after.source().as_str());
            for line in gone.iter().chain(&come) {
                let name = line.split([';', ':']).next().unwrap().to_uppercase();
                assert!(
                    ["SUMMARY", "JSPROP"].contains(&name.as_str()),
                    "{gone:?} {come:?}\n{before}"
                );
            }
        }
    }
}

/// Caractère de contrôle, année ou durée hors de toute raison : ce qui peut ne pas s'écrire.
fn is_extreme(calendar: &Calendar) -> bool {
    let text = unfolded(calendar.source().as_str()).join("\n");
    let is_control = |one: char| one.is_control() && !['\n', '\t'].contains(&one);
    let mut numbers = text.split(|one: char| !one.is_ascii_digit());
    text.contains(is_control)
        || numbers.any(|number| match number.len() {
            0..=7 => false,
            8 => !("1600".."2400").contains(&number),
            _ => true,
        })
}

/// Un événement neuf fait des mêmes propriétés a les mêmes dates.
pub fn copies(calendar: &Calendar, view: &EventView<'_>, window: &Window) {
    for one in view.objects().iter().take(20) {
        let mut public = one.public_object();
        public.remove("prodId");
        if !public.contains_key("start") {
            continue;
        }
        let written = write_event(&public, &WriteOptions::default(), &mut Budget::default());
        let text = match written {
            Ok(text) => text,
            Err(_) if is_extreme(calendar) => continue,
            Err(error) => {
                panic!(
                    "{}\n{}\n{:#?}",
                    why(&error),
                    calendar.source().as_str(),
                    Value::from(public)
                );
            }
        };
        let copy = ical::parse_calendar(text.as_bytes(), &Limits::default());
        let copy = copy.unwrap().value;
        let read = super::view(&copy);
        assert_eq!(read.objects().len(), 1);
        // Les mêmes dates que l'écriture naïve de ces essais.
        let expected = super::write(&public);
        let expected = common::calendar(&expected.join("\n"));
        if let (Some(before), Some(after)) =
            (occurrences(&expected, window), occurrences(&copy, window))
        {
            assert_eq!(before, after, "{text}\n{}", expected.source().as_str());
        }
    }
}
