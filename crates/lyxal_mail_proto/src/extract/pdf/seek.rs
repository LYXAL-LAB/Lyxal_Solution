/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 9c du programme courrier) : porté de Stalwart `text-extract`
// (`src/pdf/seek.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::extract`, syntaxe de l'édition 2021, essais de Stalwart retirés.

#[derive(Debug, Clone, Copy)]
struct Searched {
    from: usize,
    found: Option<usize>,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Seek {
    last: Option<Searched>,
}

impl Seek {
    pub(crate) fn find(
        &mut self,
        pos: usize,
        search: impl FnOnce(usize) -> Option<usize>,
    ) -> Option<usize> {
        if let Some(Searched { from, found }) = self.last {
            if from <= pos && found.is_none_or(|found| found >= pos) {
                return found;
            }
        }
        let found = search(pos);
        self.last = Some(Searched { from: pos, found });
        found
    }
}
