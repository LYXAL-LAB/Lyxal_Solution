/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `spam-filter/src/analysis/url.rs` (commit 3adead9, option AGPL de la double licence) ;
// fonction synchrone sur le contexte de Lyxal, sans serveur ni journal.
// Suivi des redirections des liens raccourcis (`resolve_redirect`, `http_get_header`) non porté
// (décision J3) : `REDIRECTOR_URL` et `URL_REDIRECTOR_INSECURE` restent posés sans requête ;
// existence du nom guéri d'un homographe demandée en question différée (décision J27).

use crate::spam::{
    chars::{CharUtils, IsMixedCharset},
    context::{
        to_lowercase_cow, Element, ElementLocation, Hostname, Location, SpamContext, TextPart,
    },
    html::{HtmlToken, A, HREF, SRC},
    resolve::{check_dnsbl, IpResolver, StringResolver},
    tokens::TokenType,
};
use ahash::AHashSet;
use http::{uri::Scheme, Uri};
use std::{
    borrow::Cow,
    hash::{Hash, Hasher},
};

const HTTPS_SCHEME: &str = "https://";

#[derive(Clone, Copy, PartialEq, Eq)]
enum UrlScheme {
    Https,
    Http,
    Other,
}

#[derive(Clone, Debug)]
pub(crate) struct UrlParts<'x> {
    pub(crate) url: String,
    pub(crate) url_original: Cow<'x, str>,
    pub(crate) url_parsed: Option<UrlParsed>,
    pub(crate) has_scheme: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct UrlParsed {
    pub(crate) parts: Uri,
    pub(crate) host: Hostname,
}

pub(crate) fn analyze_url(ctx: &mut SpamContext<'_>) {
    // Extract URLs
    let urls = collect_urls(ctx);

    let mut redirector_slds: AHashSet<String> = AHashSet::new();
    let mut has_zwsp = false;
    let mut has_suspicious = false;
    let mut trusted_domains: AHashSet<String> = AHashSet::new();

    {
        let mut checked_domains: AHashSet<&str> = AHashSet::new();
        for url in &urls {
            if let Some(url_parsed) = &url.element.url_parsed {
                let host_sld = url_parsed.host.sld_or_default();
                if checked_domains.insert(host_sld) && ctx.is_trusted_domain(host_sld) {
                    trusted_domains.insert(host_sld.into());
                }
            }
        }
    }

    for url in &urls {
        let mut url_has_zwsp = false;
        if !url.element.url.is_ascii() {
            for ch in url.element.url.chars() {
                if ch.is_zwsp() {
                    url_has_zwsp = true;
                    if !has_zwsp {
                        has_zwsp = true;
                        ctx.result.add_tag("ZERO_WIDTH_SPACE_URL");
                    }
                } else if !has_suspicious && ch.is_obscured() {
                    has_suspicious = true;
                    ctx.result.add_tag("SUSPICIOUS_URL");
                }

                if url_has_zwsp && has_suspicious {
                    break;
                }
            }
        }

        // Skip non-URLs such as 'data:' and 'mailto:'
        if !url.element.url.contains("://") {
            continue;
        }

        // Obtain parse url
        let url_parsed = if let Some(url_parsed) = &url.element.url_parsed {
            url_parsed
        } else {
            if !url_has_zwsp {
                ctx.result.add_tag("UNPARSABLE_URL");
            }
            continue;
        };
        let host_sld = url_parsed.host.sld_or_default();

        // Skip local and trusted domains
        if trusted_domains.contains(host_sld) {
            continue;
        }

        if let Some(ip) = url_parsed.host.ip {
            // Check IP DNSBL
            check_dnsbl(ctx, &IpResolver::new(ip), Element::Ip, url.location);
        } else if !redirector_slds.contains(host_sld) && ctx.is_url_redirector(host_sld) {
            // Check for redirectors
            ctx.result.add_tag("REDIRECTOR_URL");
            redirector_slds.insert(host_sld.into());
        }
    }

    // Redirections : seul le premier saut est lu, sans requête (décision J3).
    if !redirector_slds.is_empty() && !ctx.result.has_tag("URL_REDIRECTOR_NESTED") {
        let insecure = urls.iter().any(|url| {
            url.element.url.contains("://")
                && url.element.url_parsed.as_ref().is_some_and(|url_parsed| {
                    url_parsed.host.ip.is_none()
                        && redirector_slds.contains(url_parsed.host.sld_or_default())
                })
                && url.element.scheme() == UrlScheme::Http
        });
        if insecure {
            ctx.result.add_tag("URL_REDIRECTOR_INSECURE");
        }
    }

    for (el, url_parsed) in urls.iter().filter_map(|el| {
        el.element
            .url_parsed
            .as_ref()
            .map(|url_parsed| (el, url_parsed))
    }) {
        let host = &url_parsed.host;
        let is_explicit_link = el.element.is_explicit_link();

        if host.ip.is_none() {
            if !host.fqdn.is_ascii() {
                if let Ok(cured_host) = decancer::cure(&host.fqdn, decancer::Options::default()) {
                    let cured_host = cured_host.to_string();
                    if cured_host != host.fqdn {
                        ctx.pending.exists(&cured_host, "HOMOGRAPH_URL");
                    }
                }

                if host.fqdn.is_mixed_charset() {
                    ctx.result.add_tag("MIXED_CHARSET_URL");
                }
            }

            // Check Domain DNSBL
            if let Some(sld) = host
                .sld
                .as_ref()
                .filter(|sld| is_explicit_link && !trusted_domains.contains(sld.as_str()))
            {
                check_dnsbl(ctx, &StringResolver(sld), Element::Domain, el.location);
            }
        } else {
            // URL is an ip address
            ctx.result.add_tag("SUSPICIOUS_URL");
        }

        // Check URL DNSBL
        if is_explicit_link {
            check_dnsbl(ctx, &el.element, Element::Url, el.location);
        }
    }

    // Update context
    ctx.output.urls = urls;
}

pub(crate) fn collect_urls(
    ctx: &mut SpamContext<'_>,
) -> AHashSet<ElementLocation<UrlParts<'static>>> {
    let mut urls: AHashSet<ElementLocation<UrlParts<'static>>> = AHashSet::new();
    let mut inferred_urls: AHashSet<ElementLocation<UrlParts<'static>>> = AHashSet::new();
    for token in &ctx.output.subject_tokens {
        if let TokenType::Url(url) | TokenType::UrlNoScheme(url) = token {
            collect_url(
                &mut urls,
                &mut inferred_urls,
                url.as_ref(),
                Location::HeaderSubject,
            );
        }
    }
    for (part_id, part) in ctx.output.text_parts.iter().enumerate() {
        let is_body = ctx.input.is_body(part_id as u32);
        let text_location = if is_body {
            Location::BodyText
        } else {
            Location::Attachment
        };

        let (tokens, hidden_tokens) = match part {
            TextPart::Plain { tokens, .. } => (tokens.as_slice(), &[][..]),
            TextPart::Html {
                html_tokens,
                tokens,
                hidden_tokens,
                ..
            } => {
                for token in html_tokens {
                    if let HtmlToken::StartTag { attributes, .. } = token {
                        for (attr, value) in attributes {
                            match value {
                                Some(value) if [HREF, SRC].contains(attr) => {
                                    let value = value.trim();
                                    let url = to_lowercase_cow(value);
                                    if !urls.contains(url.as_ref()) {
                                        urls.insert(ElementLocation::new(
                                            UrlParts::with_lowercase(
                                                Cow::Owned(value.to_string()),
                                                url.into_owned(),
                                            ),
                                            if is_body {
                                                Location::BodyHtml
                                            } else {
                                                Location::Attachment
                                            },
                                        ));
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
                (tokens.as_slice(), hidden_tokens.as_slice())
            }
            TextPart::None => (&[][..], &[][..]),
        };

        for token in tokens.iter().chain(hidden_tokens) {
            match token {
                TokenType::Url(url) | TokenType::UrlNoScheme(url) => {
                    if let Some(url_parsed) = url
                        .url_parsed
                        .as_ref()
                        .filter(|_| is_body && !ctx.result.has_tag("RCPT_DOMAIN_IN_BODY"))
                    {
                        let host = url_parsed.host.sld_or_default();
                        for rcpt in ctx.output.all_recipients() {
                            if rcpt.email.domain_part.sld_or_default() == host {
                                ctx.result.add_tag("RCPT_DOMAIN_IN_BODY");
                                break;
                            }
                        }
                    }

                    collect_url(&mut urls, &mut inferred_urls, url.as_ref(), text_location);
                }
                _ => {}
            }
        }

        if is_body {
            let is_single = match part {
                TextPart::Plain { tokens, .. } => is_single_url(tokens),
                TextPart::Html {
                    html_tokens,
                    tokens,
                    ..
                } => is_single_html_url(html_tokens, tokens),
                TextPart::None => false,
            };

            if is_single {
                ctx.result.add_tag("URL_ONLY");
            }
        }
    }

    urls.extend(inferred_urls);

    urls
}

fn collect_url(
    urls: &mut AHashSet<ElementLocation<UrlParts<'static>>>,
    inferred_urls: &mut AHashSet<ElementLocation<UrlParts<'static>>>,
    url: &UrlParts<'_>,
    location: Location,
) {
    let urls = if url.is_explicit_link() {
        urls
    } else {
        inferred_urls
    };

    if !urls.contains(url.url.as_str()) {
        urls.insert(ElementLocation::new(url.to_owned(), location));
    }
}

fn is_single_url<T, E, U, I>(tokens: &[TokenType<T, E, U, I>]) -> bool {
    let mut url_count = 0;
    let mut word_count = 0;

    for token in tokens {
        match token {
            TokenType::Alphabetic(_)
            | TokenType::Alphanumeric(_)
            | TokenType::Integer(_)
            | TokenType::Email(_)
            | TokenType::Float(_) => {
                word_count += 1;
            }
            TokenType::Url(_) | TokenType::UrlNoScheme(_) => {
                url_count += 1;
            }
            _ => {}
        }
    }

    url_count == 1 && word_count <= 1
}

fn is_single_html_url<T, E, U, I>(
    html_tokens: &[HtmlToken<'_>],
    tokens: &[TokenType<T, E, U, I>],
) -> bool {
    let mut url_count = 0;
    let mut word_count = 0;

    for token in tokens {
        match token {
            TokenType::Alphabetic(_)
            | TokenType::Alphanumeric(_)
            | TokenType::Integer(_)
            | TokenType::Email(_)
            | TokenType::Float(_) => {
                word_count += 1;
            }
            TokenType::Url(_) | TokenType::UrlNoScheme(_) => {
                url_count += 1;
            }
            _ => {}
        }
    }

    if word_count > 1 || url_count != 1 {
        return false;
    }

    url_count = 0;

    for token in html_tokens {
        if matches!(token, HtmlToken::StartTag { name, attributes, .. } if *name == A && attributes.iter().any(|(k, _)| *k == HREF))
        {
            url_count += 1;
        }
    }

    url_count == 1
}

impl PartialEq for UrlParts<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.url == other.url
    }
}

impl Eq for UrlParts<'_> {}

impl Hash for UrlParts<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.url.hash(state);
    }
}

impl<'x> UrlParts<'x> {
    pub(crate) fn new(url: impl Into<Cow<'x, str>>) -> Self {
        let url_original = url.into();
        let url = url_original.trim().to_lowercase();
        Self::with_lowercase(url_original, url)
    }

    fn with_lowercase(url_original: Cow<'x, str>, url: String) -> Self {
        Self {
            url_parsed: Self::parse(&url),
            url,
            url_original,
            has_scheme: true,
        }
    }

    pub(crate) fn no_scheme(url: impl Into<Cow<'x, str>>) -> Self {
        let url_original = url.into();
        let trimmed = url_original.trim();
        let mut url = String::with_capacity(HTTPS_SCHEME.len() + trimmed.len());
        url.push_str(HTTPS_SCHEME);
        if trimmed.is_ascii() {
            url.push_str(trimmed);
            url.make_ascii_lowercase();
        } else {
            url.push_str(&trimmed.to_lowercase());
        }

        Self {
            url_parsed: Self::parse(&url),
            url,
            url_original,
            has_scheme: false,
        }
    }

    pub(crate) fn is_explicit_link(&self) -> bool {
        self.has_scheme
            || self.url_original.contains(['/', '?'])
            || self
                .url_parsed
                .as_ref()
                .is_some_and(|url| url.host.fqdn.starts_with("www."))
    }

    fn scheme(&self) -> UrlScheme {
        match self.url_parsed.as_ref().and_then(|url| url.parts.scheme()) {
            Some(scheme) if *scheme == Scheme::HTTPS => UrlScheme::Https,
            Some(scheme) if *scheme == Scheme::HTTP => UrlScheme::Http,
            _ => UrlScheme::Other,
        }
    }

    fn parse(url: &str) -> Option<UrlParsed> {
        match url.as_bytes().first() {
            None | Some(b'/') => return None,
            _ => {}
        }

        url.parse::<Uri>().ok().and_then(|parts| {
            parts
                .host()
                .map(Hostname::new)
                .map(|host| UrlParsed { host, parts })
        })
    }

    pub(crate) fn to_owned(&self) -> UrlParts<'static> {
        UrlParts {
            url: self.url.clone(),
            url_original: Cow::Owned(self.url_original.clone().into_owned()),
            url_parsed: self.url_parsed.clone(),
            has_scheme: self.has_scheme,
        }
    }
}
