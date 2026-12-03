// SPDX-License-Identifier: AGPL-3.0-only

//! Compilateur Sieve sur des octets quelconques (sous-lot 10a) : aucun arrêt ; un script accepté
//! est vérifié, son résumé se lit, et une seconde compilation rend le même résultat.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::sieve::{CompileLimits, Compiler, Profile};

fuzz_target!(|script: &[u8]| {
    let compiler = Compiler::new(&Profile::lyxal(), CompileLimits::default());
    let first = compiler.compile(script);
    let second = compiler.compile(script);
    match (first, second) {
        (Ok(first), Ok(second)) => {
            assert_eq!(first.summary(), second.summary());
            assert_eq!(first.compiled_bytes(), second.compiled_bytes());
        }
        (Err(first), Err(second)) => assert_eq!(first, second),
        _ => panic!("compilation non déterministe"),
    }
});
