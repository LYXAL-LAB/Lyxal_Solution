// SPDX-License-Identifier: AGPL-3.0-only

//! Moteur d'expressions anti-spam (sous-lot 11a) : lecture d'une expression quelconque, puis
//! évaluation sans variable si elle est acceptée. Aucun arrêt ; longueur bornée à la lecture.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::spam::expr::{EmptyResolver, Expression, MAX_EXPRESSION_LEN};

fuzz_target!(|raw: &[u8]| {
    let Ok(text) = std::str::from_utf8(raw) else {
        return;
    };
    match Expression::parse(text) {
        Ok(expr) => {
            assert!(text.len() <= MAX_EXPRESSION_LEN);
            let arena = bumpalo::Bump::new();
            let _ = expr.eval(&EmptyResolver, &arena);
        }
        Err(_) => {}
    }
});
