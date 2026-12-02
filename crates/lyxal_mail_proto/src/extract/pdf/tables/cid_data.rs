/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 9c du programme courrier) : porté de Stalwart `text-extract`
// (`src/pdf/tables/cid_data.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::extract`, syntaxe de l'édition 2021, essais de Stalwart retirés.

pub(super) const EXTRA_SENTINEL: u16 = 0xD800;

pub(super) static JAPAN1: &[u8] = include_bytes!("cid_japan1.bin");
pub(super) const JAPAN1_RAW_LEN: usize = 70992;
pub(super) static GB1: &[u8] = include_bytes!("cid_gb1.bin");
pub(super) const GB1_RAW_LEN: usize = 60616;
pub(super) static CNS1: &[u8] = include_bytes!("cid_cns1.bin");
pub(super) const CNS1_RAW_LEN: usize = 50439;
pub(super) static KOREA1: &[u8] = include_bytes!("cid_korea1.bin");
pub(super) const KOREA1_RAW_LEN: usize = 40936;
