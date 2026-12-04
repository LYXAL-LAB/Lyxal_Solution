/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/runtime/actions/action_redirect.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.
// Sous-lot 10e (conformité Pigeonhole) : une redirection vers une adresse déjà redirigée n'envoie rien de plus
// (RFC 5228 §4.2) ; adresses redirigées notées dans le contexte.

use crate::sieve::engine::{
    bytecode::ops,
    runtime::{
        handler::{Action, MessageSource},
        RuntimeError,
    },
    Context, Sieve,
};
use mail_parser::HeaderName;

impl<'x> Context<'x> {
    pub(crate) fn exec_redirect(
        &mut self,
        script: &'x Sieve<'x>,
        redirect: &ops::Redirect,
    ) -> Result<(), RuntimeError> {
        let address = self.eval_value(script, redirect.address)?;
        let Some(address) = sanitize_address(address.to_string().as_ref()) else {
            return Ok(());
        };
        if self
            .redirect_targets
            .iter()
            .any(|done| done.eq_ignore_ascii_case(&address))
        {
            // Redirection déjà faite vers cette adresse : la garde implicite est annulée comme
            // par la première, sans second envoi (RFC 5228, §2.10.3).
            if !redirect.copy && matches!(&self.final_action, Some(Action::Keep { .. })) {
                self.final_action = None;
            }
            return Ok(());
        }
        if self.num_redirects >= self.runtime.max_redirects
            || self.num_out_messages >= self.runtime.max_out_messages
            || self
                .root_headers()
                .filter(|h| h.is_named(&HeaderName::Received))
                .count()
                >= self.runtime.max_received_headers
        {
            return Ok(());
        }

        if address.eq_ignore_ascii_case(self.user_address.as_ref()) {
            return Ok(());
        }

        if !redirect.copy && matches!(&self.final_action, Some(Action::Keep { .. })) {
            self.final_action = None;
        }

        if let Some(created) = self.build_message_id() {
            self.actions.push(created);
        }
        self.num_redirects += 1;
        self.num_out_messages += 1;
        let address = self.alloc_string(address);
        self.redirect_targets.push(address);
        self.actions.push(Action::SendMessage {
            source: MessageSource::Redirect,
            recipient: address,
            message_id: self.main_message_id,
        });
        Ok(())
    }
}

pub(crate) fn sanitize_address(addr: &str) -> Option<String> {
    let mut result = String::with_capacity(addr.len());
    let mut in_quote = false;
    let mut last_ch = '\n';
    let mut has_at = false;
    let mut has_dot = false;

    for ch in addr.chars() {
        match ch {
            '\"' => {
                if !in_quote {
                    in_quote = true;
                } else if last_ch != '\\' {
                    in_quote = false;
                }
            }
            '@' if !in_quote => {
                if !has_at && !result.is_empty() {
                    has_at = true;
                    result.push(ch);
                } else {
                    return None;
                }
            }
            '.' if !in_quote && has_at && !has_dot => {
                has_dot = true;
                result.push(ch);
            }
            '<' => {
                result.clear();
                has_at = false;
                has_dot = false;
            }
            '>' => (),
            _ => {
                if !ch.is_ascii_whitespace() || in_quote {
                    result.push(ch);
                }
            }
        }
        last_ch = ch;
    }

    if !result.is_empty() && has_at && has_dot {
        Some(result)
    } else {
        None
    }
}
