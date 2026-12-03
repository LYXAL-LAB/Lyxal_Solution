/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/runtime/tests/test_duplicate.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

use super::TestResult;
use crate::sieve::engine::{
    bytecode::{ops, rec::Rec},
    runtime::{
        handler::{Handler, SeenKind},
        RuntimeError,
    },
    Context, Sieve,
};
use mail_parser::{HeaderForm, HeaderName};
use std::borrow::Cow;

impl<'x> Context<'x> {
    pub(crate) fn test_duplicate<H: Handler<'x>>(
        &mut self,
        script: &'x Sieve<'x>,
        test: &ops::TestDuplicate,
        handler: &mut H,
    ) -> Result<TestResult, RuntimeError> {
        let id = match test.dup_match.kind {
            0 => self.duplicate_header_id(script, test.dup_match.value)?,
            1 => self.eval_value(script, test.dup_match.value)?.into_string(),
            _ => self
                .root_text(&HeaderName::MessageId)
                .unwrap_or_default()
                .into(),
        };

        if id.is_empty() {
            return Ok(TestResult::Bool(false ^ test.is_not));
        }

        let id = match self.eval_opt(script, test.handle)? {
            Some(handle) => {
                let mut prefixed = handle.to_string().into_owned();
                prefixed.push_str(&id);
                Cow::Owned(prefixed)
            }
            None => id,
        };
        let expiry = test
            .seconds
            .unwrap_or(self.runtime.default_duplicate_expiry);

        TestResult::from_reply(
            handler.duplicate_id(self, SeenKind::Duplicate, &id, expiry, test.last),
            test.is_not,
        )
    }

    fn duplicate_header_id(
        &mut self,
        script: &'x Sieve<'x>,
        header_name: Rec,
    ) -> Result<Cow<'x, str>, RuntimeError> {
        let mut value = Cow::Borrowed("");
        if let Some(header_name) = self.parse_header_name(script, header_name)? {
            let mut meter = self.scan_meter(1);
            self.find_headers(&[header_name], None, true, &mut meter, |header, _| {
                let parsed = header.parse_as(HeaderForm::MessageIds);
                let id = parsed
                    .value()
                    .as_text_list()
                    .filter(|ids| ids.len() == 1)
                    .and_then(|ids| ids.first())
                    .filter(|id| !id.is_empty());
                if let Some(id) = id {
                    value = Cow::Owned(id.to_string());
                    return true;
                }
                false
            });
            self.settle_scan(meter)?;
        }
        Ok(value)
    }
}
