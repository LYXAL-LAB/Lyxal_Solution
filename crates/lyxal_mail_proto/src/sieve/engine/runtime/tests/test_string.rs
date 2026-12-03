/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/runtime/tests/test_string.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

use super::TestResult;
use crate::sieve::engine::{
    bytecode::ops,
    compiler::{
        grammar::{Comparator, MatchType},
        Number,
    },
    runtime::RuntimeError,
    Context, Sieve,
};

impl<'x> Context<'x> {
    pub(crate) fn test_environment(
        &mut self,
        script: &'x Sieve<'x>,
        test: &ops::TestEnvironment,
    ) -> Result<TestResult, RuntimeError> {
        let test = ops::TestString {
            match_type: test.match_type,
            comparator: test.comparator,
            source: test.source,
            key_list: test.key_list,
            is_not: test.is_not,
        };
        self.test_string(script, &test, true)
    }

    pub(crate) fn test_string(
        &mut self,
        script: &'x Sieve<'x>,
        test: &ops::TestString,
        empty_is_null: bool,
    ) -> Result<TestResult, RuntimeError> {
        let mut result = false;
        let comparator = Comparator::from_code(test.comparator);
        let match_type = test.match_type.match_type();

        match &match_type {
            MatchType::Count(rel) => {
                let sources = self.eval_values(script, test.source)?;
                let num_items = sources.iter().filter(|x| !x.is_empty()).count() as i64;
                if !empty_is_null || num_items > 0 {
                    for key in self.eval_values(script, test.key_list)? {
                        if rel.cmp(&Number::from(num_items), &key.to_number()) {
                            result = true;
                            break;
                        }
                    }
                }
            }
            _ => {
                let mut captured_values = Vec::new();
                let sources = self.eval_values(script, test.source)?;
                let keys = self.eval_keys(script, test.key_list)?;
                self.charge_scan(keys.len(), sources.iter().map(|source| source.len()).sum())?;

                'outer: for key in &keys {
                    for source in &sources {
                        if !empty_is_null || !source.is_empty() {
                            result = match &match_type {
                                MatchType::Is => comparator.is(source, &key.value),
                                MatchType::Contains => comparator.contains(
                                    source.to_string().as_ref(),
                                    key.value.to_string().as_ref(),
                                ),
                                MatchType::Value(relation) => {
                                    comparator.relational(relation, source, &key.value)
                                }
                                MatchType::Matches(capture_positions) => self.glob_matches(
                                    script,
                                    comparator.is_casemap(),
                                    key,
                                    source.to_string().as_ref(),
                                    *capture_positions,
                                    &mut captured_values,
                                )?,
                                MatchType::Regex(capture_positions) => self.regex_matches(
                                    script,
                                    key,
                                    source.to_string().as_ref(),
                                    *capture_positions,
                                    &mut captured_values,
                                )?,
                                _ => false,
                            };

                            if result {
                                break 'outer;
                            }
                        }
                    }
                }

                if !captured_values.is_empty() {
                    self.set_match_variables(captured_values);
                }
            }
        }

        Ok(TestResult::Bool(result ^ test.is_not))
    }
}
