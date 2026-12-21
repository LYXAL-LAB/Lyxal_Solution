/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `spam-filter/src/analysis/ip.rs` (commit 3adead9, option AGPL de la double licence) ;
// fonction synchrone sur le contexte de Lyxal, sans serveur ni journal.

use crate::spam::{
    context::{Element, ElementLocation, Location, SpamContext, TextPart},
    input::IprevResult,
    resolve::{check_dnsbl, IpResolver},
    tokens::TokenType,
};
use ahash::AHashSet;
use mail_parser::Host;

pub(crate) fn analyze_ip(ctx: &mut SpamContext<'_>) {
    // IP Address RBL
    let mut ips = AHashSet::new();

    // Adresse du client SMTP vérifiée la première : les adresses lues dans le message
    // partagent le budget de vérifications et ne doivent pas l'épuiser avant elle.
    let remote = ElementLocation::new(ctx.input.remote_ip, Location::Tcp);
    if !remote.element.is_loopback()
        && !remote.element.is_multicast()
        && !remote.element.is_unspecified()
    {
        check_dnsbl(
            ctx,
            &IpResolver::new(remote.element),
            Element::Ip,
            remote.location,
        );
    }
    ips.insert(remote);

    // Obtain IP addresses from Received headers
    for received in ctx.input.message.headers().all_received() {
        if let Some(ip) = received.from_ip().filter(|ip| !ip.is_loopback()) {
            ips.insert(ElementLocation::new(ip, Location::HeaderReceived));
        }
        for host in [received.from(), received.helo(), received.by()]
            .into_iter()
            .flatten()
        {
            if let Host::IpAddr(ip) = host {
                if !ip.is_loopback() {
                    ips.insert(ElementLocation::new(ip, Location::HeaderReceived));
                }
            }
        }
    }

    // Obtain IP addresses from the message body
    for (part_id, part) in ctx.output.text_parts.iter().enumerate() {
        let is_body = ctx.input.is_body(part_id as u32);
        let (tokens, hidden_tokens) = match part {
            TextPart::Plain { tokens, .. } => (tokens, &[][..]),
            TextPart::Html {
                tokens,
                hidden_tokens,
                ..
            } => (tokens, hidden_tokens.as_slice()),
            TextPart::None => continue,
        };
        ips.extend(tokens.iter().chain(hidden_tokens).filter_map(|t| {
            if let TokenType::IpAddr(ip) = t {
                ip.ip.map(|ip| {
                    ElementLocation::new(
                        ip,
                        if is_body {
                            Location::BodyText
                        } else {
                            Location::Attachment
                        },
                    )
                })
            } else {
                None
            }
        }));
    }

    // Validate IP addresses
    for ip in &ips {
        if ip.location == Location::Tcp
            || ip.element.is_loopback()
            || ip.element.is_multicast()
            || ip.element.is_unspecified()
        {
            continue;
        }

        check_dnsbl(ctx, &IpResolver::new(ip.element), Element::Ip, ip.location);
    }
    ctx.output.ips = ips;

    // Reverse DNS validation
    if let Some(iprev) = ctx.input.iprev {
        match iprev {
            IprevResult::TempError => ctx.result.add_tag("RDNS_DNSFAIL"),
            IprevResult::Fail | IprevResult::PermError => ctx.result.add_tag("RDNS_NONE"),
            IprevResult::Pass | IprevResult::None => (),
        }
    }
}
