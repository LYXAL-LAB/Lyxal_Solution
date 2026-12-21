// SPDX-License-Identifier: AGPL-3.0-only

//! Analyses du message, portées de Stalwart `spam-filter/src/analysis/` (commit 3adead9).
//!
//! Chaque analyse est une fonction synchrone qui lit le contexte et pose des étiquettes ; les
//! contrôles qui demandent le DNS posent des questions différées (`resolve::Pending`).

pub(crate) mod date;
pub(crate) mod dmarc;
pub(crate) mod domain;
pub(crate) mod ehlo;
pub(crate) mod from;
pub(crate) mod headers;
pub(crate) mod html;
pub(crate) mod ip;
pub(crate) mod messageid;
pub(crate) mod mime;
mod mime_types;
pub(crate) mod received;
pub(crate) mod recipient;
pub(crate) mod replyto;
pub(crate) mod subject;
pub(crate) mod url;

use super::context::SpamContext;

/// Étapes de l'analyse.
type Step = fn(&mut SpamContext<'_>);

/// Analyses dans l'ordre de Stalwart (`spam_filter_classify`), sans Pyzor ni classifieur ;
/// l'échéance est relue entre deux étapes.
pub(crate) fn run(ctx: &mut SpamContext<'_>) {
    let network: &[Step] = &[ip::analyze_ip, dmarc::analyze_dmarc, ehlo::analyze_ehlo];
    let local: &[Step] = &[dmarc::analyze_dmarc];
    let steps: &[Step] = &[
        headers::analyze_headers,
        received::analyze_received,
        messageid::analyze_message_id,
        date::analyze_date,
        subject::analyze_subject,
        from::analyze_from,
        replyto::analyze_reply_to,
        recipient::analyze_recipient,
        domain::analyze_domain,
        url::analyze_url,
        mime::analyze_mime,
        html::analyze_html,
        analyze_spam_trap,
    ];
    let first = if ctx.input.local_route {
        local
    } else {
        network
    };
    for step in first.iter().chain(steps) {
        if ctx.expired() {
            return;
        }
        step(ctx);
    }
}

/// Adresse piège (Stalwart : liste `spam-traps` ; Lyxal : adresse de sorte `trap`, entrée).
pub(crate) fn analyze_spam_trap(ctx: &mut SpamContext<'_>) {
    if ctx.input.spam_trap {
        ctx.result.add_tag("SPAM_TRAP");
    }
}
