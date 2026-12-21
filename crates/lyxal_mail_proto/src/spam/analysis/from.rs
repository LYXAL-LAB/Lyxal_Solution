/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `spam-filter/src/analysis/from.rs` (commit 3adead9, option AGPL de la double licence) ;
// fonction synchrone sur le contexte de Lyxal, sans serveur ni journal.

use crate::spam::{
    context::{excess_encoding, Email, ExcessEncoding, SpamContext},
    tokens::{TokenType, TypesTokenizer},
};
use mail_parser::HeaderName;

pub(crate) fn analyze_from(ctx: &mut SpamContext<'_>) {
    analyze_from_headers(ctx);

    if !ctx.input.local_route
        && !ctx.output.env_from_addr.address.is_empty()
        && ctx.output.env_from_addr.is_valid()
    {
        // Mail from no resolve to A or MX (question différée, décision J27)
        ctx.pending.no_record(
            &ctx.output.env_from_addr.domain_part.fqdn,
            "FROMHOST_NORES_A_OR_MX",
        );
    }
}

pub(crate) fn analyze_from_headers(ctx: &mut SpamContext<'_>) {
    let mut from_count = 0;
    let mut from_raw = b"".as_slice();
    let mut crt = None;
    let mut dnt = None;

    for header in ctx.input.message.headers() {
        match header.name() {
            HeaderName::From => {
                from_count += 1;
                from_raw = header.raw_value();
            }
            HeaderName::DispositionNotificationTo => {
                dnt = ctx.input.header_as_address(&header).map(|s| Email::new(&s));
            }
            HeaderName::Other(name) if name.eq_ignore_ascii_case("X-Confirm-Reading-To") => {
                crt = ctx.input.header_as_address(&header).map(|s| Email::new(&s));
            }
            _ => {}
        }
    }

    match from_count {
        0 => {
            ctx.result.add_tag("MISSING_FROM");
        }
        1 => {}
        _ => {
            ctx.result.add_tag("MULTIPLE_FROM");
        }
    }

    let env_from_empty = ctx.output.env_from_addr.address.is_empty();
    let from_addr = &ctx.output.from.email;
    let from_name = ctx.output.from.name.as_deref().unwrap_or_default();
    if from_count > 0 {
        // Validate address
        let from_addr_is_valid = from_addr.is_valid();
        if !from_addr_is_valid {
            ctx.result.add_tag("FROM_INVALID");
        }

        // Validate from name
        let from_name_trimmed = from_name.trim();
        if from_name_trimmed.is_empty() {
            ctx.result.add_tag("FROM_NO_DN");
        } else if from_name_trimmed == from_addr.address {
            ctx.result.add_tag("FROM_DN_EQ_ADDR");
        } else {
            if from_addr_is_valid {
                ctx.result.add_tag("FROM_HAS_DN");
            }

            if let Some(from_name_addr) = TypesTokenizer::new(from_name_trimmed)
                .tokenize_numbers(false)
                .tokenize_urls(false)
                .tokenize_urls_without_scheme(false)
                .tokenize_emails(true)
                .filter_map(|t| match t.word {
                    TokenType::Email(email) => {
                        let email = Email::new(email);
                        email.is_valid().then_some(email)
                    }
                    _ => None,
                })
                .next()
                .filter(|_| from_name_trimmed.contains('@'))
            {
                if (from_addr_is_valid
                    && from_name_addr.domain_part.sld != from_addr.domain_part.sld)
                    || (!env_from_empty
                        && ctx.output.env_from_addr.domain_part.sld
                            != from_name_addr.domain_part.sld)
                    || (env_from_empty
                        && ctx.output.ehlo_host.sld != from_name_addr.domain_part.sld)
                {
                    ctx.result.add_tag("SPOOF_DISPLAY_NAME");
                } else {
                    ctx.result.add_tag("FROM_NEQ_DISPLAY_NAME");
                }
            }
        }

        // Check sender
        if ctx.output.env_from_postmaster {
            ctx.result.add_tag("FROM_BOUNCE");
        }

        if !env_from_empty && ctx.output.env_from_addr == *from_addr {
            ctx.result.add_tag("FROM_EQ_ENV_FROM");
        } else if from_addr_is_valid {
            // Domaine de l'enveloppe quand elle en a un, sinon celui d'EHLO (retour vide).
            let sender_sld = if env_from_empty {
                &ctx.output.ehlo_host.sld
            } else {
                &ctx.output.env_from_addr.domain_part.sld
            };
            if from_addr.domain_part.sld == *sender_sld {
                ctx.result.add_tag("FROMTLD_EQ_ENV_FROMTLD");
            } else if !ctx.output.env_from_postmaster {
                ctx.result.add_tag("FORGED_SENDER");
                ctx.result.add_tag("FROM_NEQ_ENV_FROM");
            }
        }

        // Validate FROM/TO relationship
        if ctx.output.recipients_to.len() + ctx.output.recipients_cc.len() == 1 {
            if let Some(rcpt) = ctx
                .output
                .recipients_to
                .first()
                .or_else(|| ctx.output.recipients_cc.first())
            {
                if rcpt.email == *from_addr {
                    ctx.result.add_tag("TO_EQ_FROM");
                } else if rcpt.email.domain_part.fqdn == from_addr.domain_part.fqdn {
                    ctx.result.add_tag("TO_DOM_EQ_FROM_DOM");
                }
            }
        }

        // Validate encoding
        let from_raw_utf8 = std::str::from_utf8(from_raw);
        if !from_raw.is_ascii() {
            if !ctx.input.has_8bit_flags() {
                ctx.result.add_tag("FROM_NEEDS_ENCODING");
            }

            if from_raw_utf8.is_err() {
                ctx.result.add_tag("INVALID_FROM_8BIT");
            }
        }

        // Validate unnecessary encoding
        let from_raw_utf8 = from_raw_utf8.unwrap_or_default();
        if from_name.is_ascii() && from_addr.address.is_ascii() {
            match excess_encoding(from_raw_utf8) {
                ExcessEncoding::QuotedPrintable => {
                    // From header is unnecessarily encoded in quoted-printable
                    ctx.result.add_tag("FROM_EXCESS_QP");
                }
                ExcessEncoding::Base64 => {
                    // From header is unnecessarily encoded in base64
                    ctx.result.add_tag("FROM_EXCESS_BASE64");
                }
                ExcessEncoding::None | ExcessEncoding::Other => {}
            }
        }

        // Validate space in FROM
        if !from_name.is_empty()
            && !from_addr.address.is_empty()
            && from_raw_utf8
                .as_bytes()
                .iter()
                .position(|&b| b == b'<')
                .and_then(|v| from_raw_utf8.as_bytes().get(v - 1))
                .is_none_or(|v| !v.is_ascii_whitespace())
        {
            ctx.result.add_tag("NO_SPACE_IN_FROM");
        }

        // Check whether read confirmation address is different to from address
        if crt.as_ref().is_some_and(|crt| crt != from_addr) {
            ctx.result.add_tag("HEADER_RCONFIRM_MISMATCH");
        }
    }

    if !env_from_empty {
        // Validate envelope address
        if !ctx.output.env_from_addr.is_valid() {
            ctx.result.add_tag("ENV_FROM_INVALID");
        }

        // Check whether disposition notification address is different to return path
        if dnt
            .as_ref()
            .is_some_and(|dnt| *dnt != ctx.output.env_from_addr)
        {
            ctx.result.add_tag("HEADER_FORGED_MDN");
        }
    }
}
