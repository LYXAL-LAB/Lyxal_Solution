/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 9c du programme courrier) : porté de Stalwart `text-extract`
// (`src/pdf/document/streams.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::extract`, syntaxe de l'édition 2021, essais de Stalwart retirés.

use super::Document;
use crate::extract::pdf::{
    decode::{Chain, DecodeOutcome},
    object::{Str, Stream},
};
use std::borrow::Cow;

impl<'a> Document<'a> {
    pub(crate) fn decode_stream(&self, stream: Stream<'_>, out: &mut Vec<u8>) -> DecodeOutcome {
        if self.source.budget_exhausted() {
            self.source.mark_truncated();
            return DecodeOutcome::Truncated;
        }
        let chain = Chain::parse(stream.dict, &|object| self.resolve(object));
        self.source.decode(&chain, stream.data, out)
    }

    pub(crate) fn stream_bytes<'s>(
        &self,
        stream: Stream<'s>,
        out: &'s mut Vec<u8>,
    ) -> (&'s [u8], DecodeOutcome) {
        out.clear();
        if self.source.budget_exhausted() {
            self.source.mark_truncated();
            return (out, DecodeOutcome::Truncated);
        }
        let chain = Chain::parse(stream.dict, &|object| self.resolve(object));
        if chain.is_passthrough() {
            return self.source.borrow(stream.data);
        }
        let outcome = self.source.decode(&chain, stream.data, out);
        (out, outcome)
    }

    pub(crate) fn string<'s>(&self, value: Str<'s>) -> Cow<'s, [u8]> {
        value.decoded()
    }
}
