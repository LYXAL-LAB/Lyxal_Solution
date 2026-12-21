/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `spam-filter/src/analysis/domain.rs` (commit 3adead9, option AGPL de la double licence) ;
// fonction synchrone sur le contexte de Lyxal, sans serveur ni journal.

use crate::spam::{
    context::{
        Element, ElementLocation, Email, Hostname, Location, Recipient, SpamContext, TextPart,
    },
    html::{HtmlToken, A, HREF},
    input::DkimResult,
    resolve::{check_dnsbl, StringResolver},
    tokens::TokenType,
};
use ahash::AHashSet;
use mail_parser::{HeaderForm, HeaderName, HeaderValue, Host};

pub(crate) fn analyze_domain(ctx: &mut SpamContext<'_>) {
    let (mut domains, emails) = collect_domains_and_emails(ctx);

    {
        // Validate email
        for email in &emails {
            // Skip trusted domains
            if !email.element.email.is_valid()
                || ctx.is_trusted_domain(&email.element.email.domain_part.fqdn)
            {
                continue;
            }

            // Check Email DNSBL
            check_dnsbl(ctx, &email.element, Element::Email, email.location);

            domains.insert(ElementLocation::new(
                email.element.email.domain_part.fqdn.clone(),
                email.location,
            ));
        }

        // Validate domains
        for domain in &domains {
            // Skip trusted domains
            if !ctx.is_trusted_domain(&domain.element) {
                // Check Domain DNSBL
                check_dnsbl(
                    ctx,
                    &StringResolver(domain.element.as_str()),
                    Element::Domain,
                    domain.location,
                );
            }
        }
    }
    ctx.output.emails = emails;
    ctx.output.domains = domains;
}

type DomainsAndEmails = (
    AHashSet<ElementLocation<String>>,
    AHashSet<ElementLocation<Recipient>>,
);

pub(crate) fn collect_domains_and_emails(ctx: &mut SpamContext<'_>) -> DomainsAndEmails {
    // Obtain email addresses and domains
    let mut domains: AHashSet<ElementLocation<String>> = AHashSet::new();
    let mut emails: AHashSet<ElementLocation<Recipient>> = AHashSet::new();

    // Add DKIM domains
    for dkim in &ctx.input.dkim {
        if dkim.result == DkimResult::Pass {
            domains.insert(ElementLocation::new(
                dkim.domain.to_lowercase(),
                Location::HeaderDkimPass,
            ));
        }
    }

    // Add Received headers
    for header in ctx.input.message.headers() {
        match (header.name(), header.value()) {
            (HeaderName::Received, HeaderValue::Received(received)) => {
                for host in [received.from(), received.helo(), received.by()]
                    .into_iter()
                    .flatten()
                {
                    if let Host::Name(name) = host {
                        let host = Hostname::new(name);

                        if host.sld.is_some() {
                            domains
                                .insert(ElementLocation::new(host.fqdn, Location::HeaderReceived));
                        }
                    }
                }
            }
            (HeaderName::MessageId, value) => {
                if let Some(mid_domain) =
                    value
                        .as_text()
                        .and_then(|s| s.rsplit_once('@'))
                        .and_then(|(_, d)| {
                            let host = Hostname::new(d);
                            if host.sld.is_some() {
                                Some(host)
                            } else {
                                None
                            }
                        })
                {
                    domains.insert(ElementLocation::new(mid_domain.fqdn, Location::HeaderMid));
                }
            }
            (HeaderName::DispositionNotificationTo, _) => {
                if let Some(address) = HeaderForm::Addresses
                    .parse(header.raw_value())
                    .value()
                    .as_address()
                {
                    for addr in address.mailboxes() {
                        if let Some(email) = addr.address() {
                            emails.insert(ElementLocation::new(
                                Recipient {
                                    email: Email::new(email),
                                    name: None,
                                },
                                Location::HeaderDnt,
                            ));
                        }
                    }
                }
            }
            _ => (),
        }
    }

    // Add EHLO domain
    if ctx.output.ehlo_host.sld.is_some() {
        domains.insert(ElementLocation::new(
            ctx.output.ehlo_host.fqdn.clone(),
            Location::Ehlo,
        ));
    }

    // Add PTR
    if let Some(ptr) = &ctx.output.iprev_ptr {
        domains.insert(ElementLocation::new(ptr.clone(), Location::Tcp));
    }

    // Add From, Envelope From and Reply-To
    emails.insert(ElementLocation::new(
        ctx.output.from.clone(),
        Location::HeaderFrom,
    ));
    if let Some(reply_to) = &ctx.output.reply_to {
        emails.insert(ElementLocation::new(
            reply_to.clone(),
            Location::HeaderReplyTo,
        ));
    }
    emails.insert(ElementLocation::new(
        Recipient {
            email: ctx.output.env_from_addr.clone(),
            name: None,
        },
        Location::EnvelopeFrom,
    ));

    // Add emails found in the message
    for (part_id, part) in ctx.output.text_parts.iter().enumerate() {
        let is_body = ctx.input.is_body(part_id as u32);
        let (tokens, hidden_tokens) = match part {
            TextPart::Plain { tokens, .. } => (tokens, &[][..]),
            TextPart::Html {
                tokens,
                hidden_tokens,
                html_tokens,
                ..
            } => {
                emails.extend(html_tokens.iter().filter_map(|token| {
                    if let HtmlToken::StartTag {
                        name: A,
                        attributes,
                        ..
                    } = token
                    {
                        attributes.iter().find_map(|(attr, value)| {
                            if *attr == HREF {
                                let value = value.as_deref()?.strip_prefix("mailto:")?;
                                let email =
                                    Email::new(value.split_once('?').map_or(value, |(e, _)| e));

                                if email.is_valid() {
                                    return Some(ElementLocation::new(
                                        Recipient { email, name: None },
                                        if is_body {
                                            Location::BodyHtml
                                        } else {
                                            Location::Attachment
                                        },
                                    ));
                                }
                            }
                            None
                        })
                    } else {
                        None
                    }
                }));
                (tokens, hidden_tokens.as_slice())
            }
            TextPart::None => continue,
        };

        for token in tokens.iter().chain(hidden_tokens) {
            if let TokenType::Email(email) = token {
                if is_body && !ctx.result.has_tag("RCPT_IN_BODY") {
                    for rcpt in ctx.output.all_recipients() {
                        if rcpt.email == **email {
                            ctx.result.add_tag("RCPT_IN_BODY");
                            break;
                        }
                    }
                }

                if email.is_valid() && !emails.contains(&**email) {
                    emails.insert(ElementLocation::new(
                        Recipient {
                            email: (**email).clone(),
                            name: None,
                        },
                        if is_body {
                            Location::BodyText
                        } else {
                            Location::Attachment
                        },
                    ));
                }
            }
        }
    }

    (domains, emails)
}
