// SPDX-License-Identifier: AGPL-3.0-only

//! Filtre d'`Email/query` quelconque : aucun arrêt, programme dans les bornes de la recherche de
//! `lyxal_mail`, et même réponse que le filtre d'origine.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::jmap::core::fields::FromJson;
use lyxal_mail_proto::jmap::core::filter::Filter;
use lyxal_mail_proto::jmap::core::json::{parse_json, JsonLimits};
use lyxal_mail_proto::jmap::core::method::{read_sort, Comparator};
use lyxal_mail_proto::jmap::mail::search::{EmailSort, SearchProgram, SearchStep, MAX_STEPS};
use serde_json::Value;

/// Pile de `fn::mail_message_search`.
const MAX_STACK: usize = 64;

/// Réponse d'un message imaginaire : chaque critère vaut vrai ou faux selon ce qu'il cherche.
fn run(program: &SearchProgram) -> bool {
    let mut stack: Vec<bool> = Vec::new();
    for step in program.steps() {
        let result = match step {
            SearchStep::Not => !stack.pop().unwrap(),
            SearchStep::And => stack.pop().unwrap() & stack.pop().unwrap(),
            SearchStep::Or => stack.pop().unwrap() | stack.pop().unwrap(),
            SearchStep::All => true,
            SearchStep::Larger(size) | SearchStep::Smaller(size) => size % 2 == 0,
            SearchStep::InMailbox(id) => id.as_str().len() % 2 == 0,
            SearchStep::Text { terms, .. } => terms.len() % 2 == 0,
            _ => false,
        };
        stack.push(result);
        assert!(stack.len() <= MAX_STACK);
    }
    assert_eq!(stack.len(), 1);
    stack[0]
}

fuzz_target!(|text: &[u8]| {
    let Ok(value) = parse_json(text, &JsonLimits::default()) else {
        return;
    };
    if let Some(sort) = Vec::<Comparator>::from_json(value.clone()) {
        let _ = read_sort(sort, EmailSort::read);
    }
    let Ok(program) = SearchProgram::parse(Some(value.clone())) else {
        return;
    };
    assert!((1..=MAX_STEPS).contains(&program.steps().len()));
    let filter = Filter::parse(value, |leaf| {
        SearchProgram::parse(Some(Value::Object(leaf)))
    });
    assert_eq!(filter.unwrap().matches(run), run(&program));
});
