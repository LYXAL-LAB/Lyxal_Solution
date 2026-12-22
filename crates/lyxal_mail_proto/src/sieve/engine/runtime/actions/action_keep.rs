/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/runtime/actions/action_keep.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

use crate::sieve::engine::{
    bytecode::ops,
    runtime::{handler::Action, RuntimeError},
    Context, Sieve,
};

impl<'x> Context<'x> {
    pub(crate) fn exec_keep(
        &mut self,
        script: &'x Sieve<'x>,
        keep: &ops::Keep,
    ) -> Result<(), RuntimeError> {
        let created = self.build_message_id();
        let flags = self.get_local_or_global_flags(script, keep.flags)?;
        // `keep` annule la garde implicite ; il est rangé à part pour qu'un `redirect`,
        // `fileinto` ou `discard` suivant ne l'annule pas (RFC 5228, §2.10.2 et §4.4).
        self.final_action = None;
        self.explicit_keep = Some(Action::Keep {
            flags,
            message_id: self.main_message_id,
            explicit: true,
        });
        if let Some(created) = created {
            self.actions.push(created);
        }
        Ok(())
    }
}
