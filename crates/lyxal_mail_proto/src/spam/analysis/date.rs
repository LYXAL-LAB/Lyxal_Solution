/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `spam-filter/src/analysis/date.rs` (commit 3adead9, option AGPL de la double licence) ;
// fonction synchrone sur le contexte de Lyxal, sans serveur ni journal.

use crate::spam::context::SpamContext;
use mail_parser::HeaderName;

pub(crate) fn analyze_date(ctx: &mut SpamContext<'_>) {
    match ctx
        .input
        .message
        .headers()
        .value(HeaderName::Date)
        .map(|h| h.as_datetime())
    {
        Some(Some(date)) => {
            let date = date.to_timestamp();
            if date != 0 {
                let date_diff = ctx.input.received_at - date;

                if date_diff > 86400 {
                    // Older than a day
                    ctx.result.add_tag("DATE_IN_PAST");
                } else if -date_diff > 7200 {
                    //# More than 2 hours in the future
                    ctx.result.add_tag("DATE_IN_FUTURE");
                }
            } else {
                ctx.result.add_tag("INVALID_DATE");
            }
        }
        Some(None) => {
            ctx.result.add_tag("INVALID_DATE");
        }

        None => {
            ctx.result.add_tag("MISSING_DATE");
        }
    }
}
