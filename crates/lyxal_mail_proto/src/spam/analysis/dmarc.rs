/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `spam-filter/src/analysis/dmarc.rs` (commit 3adead9, option AGPL de la double licence) ;
// fonction synchrone sur le contexte de Lyxal, sans serveur ni journal.

use crate::spam::{
    context::SpamContext,
    input::{DkimResult, DmarcPolicy as Policy, DmarcResult, SpfResult},
};

pub(crate) fn analyze_dmarc(ctx: &mut SpamContext<'_>) {
    ctx.result
        .add_tag(ctx.input.spf_mail_from.map_or("SPF_NA", |r| match r {
            SpfResult::Pass => "SPF_ALLOW",
            SpfResult::Fail => "SPF_FAIL",
            SpfResult::SoftFail => "SPF_SOFTFAIL",
            SpfResult::Neutral => "SPF_NEUTRAL",
            SpfResult::TempError => "SPF_DNSFAIL",
            SpfResult::PermError => "SPF_PERMFAIL",
            SpfResult::None => "SPF_NA",
        }));

    ctx.result.add_tag(
        match ctx
            .input
            .dkim
            .iter()
            .find(|r| matches!(r.result, DkimResult::Pass))
            .or_else(|| ctx.input.dkim.first())
            .map(|r| r.result)
            .unwrap_or(DkimResult::None)
        {
            DkimResult::Pass => "DKIM_ALLOW",
            DkimResult::Fail => "DKIM_REJECT",
            DkimResult::PermError => "DKIM_PERMFAIL",
            DkimResult::TempError => "DKIM_TEMPFAIL",
            DkimResult::Neutral | DkimResult::None => "DKIM_NA",
        },
    );

    ctx.result
        .add_tag(ctx.input.arc.map_or("ARC_NA", |r| match r {
            DkimResult::Pass => "ARC_ALLOW",
            DkimResult::Fail => "ARC_REJECT",
            DkimResult::PermError => "ARC_INVALID",
            DkimResult::TempError => "ARC_DNSFAIL",
            DkimResult::Neutral | DkimResult::None => "ARC_NA",
        }));

    ctx.result.add_tag(ctx.input.dmarc.map_or("DMARC_NA", |r| {
        match r {
            DmarcResult::Pass => "DMARC_POLICY_ALLOW",
            DmarcResult::TempError => "DMARC_DNSFAIL",
            DmarcResult::PermError => "DMARC_BAD_POLICY",
            DmarcResult::None => "DMARC_NA",
            DmarcResult::Fail => {
                ctx.input
                    .dmarc_policy
                    .map_or("DMARC_POLICY_SOFTFAIL", |p| match p {
                        Policy::Quarantine => "DMARC_POLICY_QUARANTINE",
                        Policy::Reject => "DMARC_POLICY_REJECT",
                        Policy::Unspecified | Policy::None => "DMARC_POLICY_SOFTFAIL",
                    })
            }
        }
    }));
}
