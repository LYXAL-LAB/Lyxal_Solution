/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `spam-filter/src/analysis/received.rs` (commit 3adead9, option AGPL de la double licence) ;
// fonction synchrone sur le contexte de Lyxal, sans serveur ni journal.

use crate::spam::context::{eq_lowercase_str, Email, SpamContext};
use mail_parser::{HeaderName, Host};

pub(crate) fn analyze_received(ctx: &mut SpamContext<'_>) {
    let mut rcvd_count = 0;
    let mut rcvd_from_ip = 0;
    let mut tls_count = 0;

    let is_smtputf8 = ctx.input.env_from_smtputf8;
    let has_recipients = ctx.output.all_recipients().next().is_some();

    for header in ctx.input.message.headers() {
        if header.name() == HeaderName::Received {
            if !is_smtputf8 && !header.raw_value().is_ascii() {
                // Received headers have non-ASCII characters
                ctx.result.add_tag("RCVD_ILLEGAL_CHARS");
            }

            if let Some(received) = header.value().as_received() {
                let helo_domain = received.from().or_else(|| received.helo());
                let ip_rev = received.from_iprev();

                if matches!(&helo_domain, Some(Host::Name(hostname)) if hostname.eq_ignore_ascii_case("user"))
                {
                    // HELO domain is "user"
                    ctx.result.add_tag("RCVD_HELO_USER");
                } else if matches!(
                    (helo_domain, ip_rev),
                    (Some(Host::Name(helo_domain)), Some(ip_rev))
                        if !eq_lowercase_str(
                            helo_domain.strip_suffix('.').unwrap_or(helo_domain),
                            ip_rev.strip_suffix('.').unwrap_or(ip_rev),
                        )
                ) {
                    // HELO domain does not match PTR record
                    ctx.result.add_tag("FORGED_RCVD_TRAIL");
                }

                if has_recipients
                    && received
                        .for_()
                        .map(Email::new)
                        .is_some_and(|delivered_for| {
                            ctx.output
                                .all_recipients()
                                .any(|r| r.email == delivered_for)
                        })
                {
                    // Recipient appears on Received trail
                    ctx.result.add_tag("PREVIOUSLY_DELIVERED");
                }

                if matches!(received.from(), Some(Host::IpAddr(_))) {
                    // Received from an IP address rather than a FQDN
                    rcvd_from_ip += 1;
                }

                if received.tls_version().is_some() {
                    // Received with TLS
                    tls_count += 1;
                }
            } else {
                // Received header is not RFC 5322 compliant
                ctx.result.add_tag("RCVD_UNPARSABLE");
            }

            rcvd_count += 1;
        }
    }

    if rcvd_from_ip >= 2 || (rcvd_from_ip == 1 && ctx.output.ehlo_host.ip.is_some()) {
        // Has two or more Received headers containing bare IP addresses
        ctx.result.add_tag("RCVD_DOUBLE_IP_SPAM");
    }

    // Received from an authenticated user
    if ctx.input.authenticated_as.is_some() {
        ctx.result.add_tag("RCVD_VIA_SMTP_AUTH");
    }

    // Received with TLS checks
    if rcvd_count > 0 && rcvd_count == tls_count && ctx.input.is_tls {
        ctx.result.add_tag("RCVD_TLS_ALL");
    } else if ctx.input.is_tls {
        ctx.result.add_tag("RCVD_TLS_LAST");
    } else {
        ctx.result.add_tag("RCVD_NO_TLS_LAST");
    }

    match rcvd_count {
        0 => {
            ctx.result.add_tag("RCVD_COUNT_ZERO");
        }
        1 => {
            ctx.result.add_tag("RCVD_COUNT_ONE");
        }
        2 => {
            ctx.result.add_tag("RCVD_COUNT_TWO");
        }
        3 => {
            ctx.result.add_tag("RCVD_COUNT_THREE");
        }
        4 | 5 => {
            ctx.result.add_tag("RCVD_COUNT_FIVE");
        }
        6 | 7 => {
            ctx.result.add_tag("RCVD_COUNT_SEVEN");
        }
        8..=12 => {
            ctx.result.add_tag("RCVD_COUNT_TWELVE");
        }
        _ => {}
    }
}
