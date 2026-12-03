/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/runtime/message/body.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

use super::edits::BodyEdit;
use crate::sieve::engine::Context;
use mail_parser::{html_to_text, MessagePart, PartId, PartKind};
use std::borrow::Cow;

pub(crate) const TEXT_FORMS: usize = 5;

pub(crate) type BodyCache<'x> = Vec<[Option<&'x str>; TEXT_FORMS]>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum TextForm {
    Source = 0,
    Plain = 1,
    Decoded = 2,
    Raw = 3,
    Markup = 4,
}

impl<'x> Context<'x> {
    #[inline]
    pub(crate) fn part_kind(&self, part: MessagePart<'x>) -> PartKind<'x> {
        match self.edits.body(part.id()) {
            Some(_) => PartKind::Text,
            None => part.kind(),
        }
    }

    pub(crate) fn part_text(&self, part: MessagePart<'x>, form: TextForm) -> Option<&'x str> {
        let index = part.id() as usize;
        if let Some(text) = self
            .body_cache
            .borrow()
            .get(index)
            .and_then(|forms| forms.get(form as usize).copied().flatten())
        {
            return Some(text);
        }
        let text = match self.edits.body(part.id()) {
            Some(body) => self.edited_text(*body, form)?,
            None => self.decode_text(part, form)?,
        };
        let mut cache = self.body_cache.borrow_mut();
        if cache.len() <= index {
            cache.resize(
                self.message.parts().len().max(index + 1),
                [None; TEXT_FORMS],
            );
        }
        if let Some(slot) = cache
            .get_mut(index)
            .and_then(|forms| forms.get_mut(form as usize))
        {
            *slot = Some(text);
        }
        Some(text)
    }

    fn decode_text(&self, part: MessagePart<'x>, form: TextForm) -> Option<&'x str> {
        match form {
            TextForm::Source => part.text().and_then(|text| self.keep_text(text)),
            TextForm::Plain => match part.kind() {
                PartKind::Text => self.part_text(part, TextForm::Source),
                PartKind::Html => self
                    .part_text(part, TextForm::Source)
                    .and_then(|html| self.keep_text(html_to_text(html).into())),
                _ => None,
            },
            TextForm::Decoded => self.keep_bytes(part.decoded()),
            TextForm::Raw => self.keep_bytes(Cow::Borrowed(part.raw_body())),
            TextForm::Markup => self
                .part_text(part, TextForm::Decoded)
                .and_then(|markup| self.keep_text(html_to_text(markup).into())),
        }
    }

    fn edited_text(&self, body: BodyEdit<'x>, form: TextForm) -> Option<&'x str> {
        match form {
            TextForm::Markup => None,
            _ => Some(body.text),
        }
    }

    /// Texte gardé pour l'exécution, imputé à la limite de mémoire ; `None` et mémoire notée
    /// épuisée (l'exécution s'arrête avant l'instruction suivante) si la limite est atteinte.
    #[inline]
    pub(crate) fn keep_text(&self, text: Cow<'x, str>) -> Option<&'x str> {
        match text {
            Cow::Borrowed(text) => Some(text),
            Cow::Owned(text) => self.keep_owned(text),
        }
    }

    fn keep_owned(&self, text: String) -> Option<&'x str> {
        let kept = self.arena.keep_text(text);
        if kept.is_none() {
            self.note_oom();
        }
        kept
    }

    fn keep_bytes(&self, bytes: Cow<'x, [u8]>) -> Option<&'x str> {
        match bytes {
            Cow::Borrowed(bytes) => self.keep_text(String::from_utf8_lossy(bytes)),
            Cow::Owned(bytes) => self.keep_owned(
                String::from_utf8(bytes)
                    .unwrap_or_else(|err| String::from_utf8_lossy(err.as_bytes()).into_owned()),
            ),
        }
    }

    pub(crate) fn set_part_body(&mut self, part: PartId, body: BodyEdit<'x>) {
        self.edits.set_body(part, body);
        if let Some(forms) = self.body_cache.get_mut().get_mut(part as usize) {
            *forms = [None; TEXT_FORMS];
        }
    }

    pub(crate) fn reset_body_cache(&mut self) {
        self.body_cache.get_mut().clear();
    }
}
