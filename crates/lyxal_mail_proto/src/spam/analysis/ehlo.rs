/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `spam-filter/src/analysis/ehlo.rs` (commit 3adead9, option AGPL de la double licence) ;
// fonction synchrone sur le contexte de Lyxal, sans serveur ni journal.

use crate::spam::context::SpamContext;

pub(crate) fn analyze_ehlo(ctx: &mut SpamContext<'_>) {
    if let Some(ehlo_ip) = ctx.output.ehlo_host.ip {
        // Helo host is bare ip
        ctx.result.add_tag("HELO_BAREIP");

        if ehlo_ip != ctx.input.remote_ip {
            // Helo A IP != hostname IP
            ctx.result.add_tag("HELO_IP_A");
        }
    } else if ctx.output.ehlo_host.sld.is_some() {
        if ctx
            .output
            .iprev_ptr
            .as_ref()
            .is_some_and(|ptr| *ptr != ctx.output.ehlo_host.fqdn)
        {
            // Helo does not match reverse IP
            ctx.result.add_tag("HELO_IPREV_MISMATCH");
        }

        // Helo no resolve to A or MX (question différée, décision J27)
        ctx.pending
            .no_record(&ctx.output.ehlo_host.fqdn, "HELO_NORES_A_OR_MX");
    } else {
        if ctx.output.ehlo_host.fqdn.contains("user") {
            // Helo host contains 'user'
            ctx.result.add_tag("RCVD_HELO_USER");
        }

        // Helo not FQDN
        ctx.result.add_tag("HELO_NOT_FQDN");
    }
}
