/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `spam-filter/src/lib.rs`, `analysis/mod.rs`, `analysis/init.rs` et `modules/sanitize.rs`
// (commit 3adead9, option AGPL de la double licence). Types de `mail-auth` remplacés par les
// types Lyxal de [`super::input`] ; DKIM2, ASN, pays, mode d'apprentissage (`is_train`,
// `X-Spam-Result` relu), identifiant de trace et résultat de l'IA non repris ; listes de
// Stalwart (`trusted-domains`, `url-redirectors`) lues dans le jeu de règles embarqué ; domaines
// locaux remis par l'appelant (décision J26) ; questions DNS différées (décision J27).

use super::analysis::url::UrlParts;
use super::{
    html::{html_to_tokens, HtmlToken},
    input::SpamInput,
    resolve::Pending,
    texts::{is_body_part, MessageTexts},
    tokens::{TokenType, TypesTokenizer},
    RuleSet,
};
use ahash::AHashSet;
use mail_parser::{Header, HeaderForm, HeaderName, Mailbox, Message, PartId, PartKind};
use memchr::memchr2_iter;
use std::{
    borrow::Cow,
    hash::{Hash, Hasher},
    net::IpAddr,
    time::Instant,
};

pub(crate) type ContextToken<'x> = TokenType<Cow<'x, str>, Box<Email>, Box<UrlParts<'x>>, IpParts>;

const POSTMASTER_ADDRESSES: [&str; 3] = ["postmaster", "mailer-daemon", "root"];
const BYTES_PER_TOKEN: usize = 3;
const MAX_RESERVED_TOKENS: usize = 1 << 16;
const TAG_CAPACITY: usize = 64;
const MAX_IP_ADDR_LEN: usize = 45;

/// Où un élément (adresse, lien, domaine, adresse IP) a été trouvé.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Location {
    /// Expéditeur de l'enveloppe.
    EnvelopeFrom,
    /// Destinataire de l'enveloppe.
    EnvelopeTo,
    /// Domaine d'une signature DKIM valide.
    HeaderDkimPass,
    /// En-tête `Received`.
    HeaderReceived,
    /// En-tête `From`.
    HeaderFrom,
    /// En-tête `Reply-To`.
    HeaderReplyTo,
    /// En-tête `Subject`.
    HeaderSubject,
    /// En-tête `To`.
    HeaderTo,
    /// En-tête `Cc`.
    HeaderCc,
    /// En-tête `Bcc`.
    HeaderBcc,
    /// En-tête `Message-ID`.
    HeaderMid,
    /// En-tête `Disposition-Notification-To`.
    HeaderDnt,
    /// Nom annoncé par `EHLO`.
    Ehlo,
    /// Corps en texte.
    BodyText,
    /// Corps en HTML.
    BodyHtml,
    /// Pièce jointe.
    Attachment,
    /// Adresse du client SMTP.
    Tcp,
}

impl Location {
    /// Nom lu par les règles (`location`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Location::EnvelopeFrom => "env_from",
            Location::EnvelopeTo => "env_to",
            Location::HeaderDkimPass => "dkim_pass",
            Location::HeaderReceived => "received",
            Location::HeaderFrom => "from",
            Location::HeaderReplyTo => "reply_to",
            Location::HeaderSubject => "subject",
            Location::HeaderTo => "to",
            Location::HeaderCc => "cc",
            Location::HeaderBcc => "bcc",
            Location::HeaderMid => "message_id",
            Location::HeaderDnt => "dnt",
            Location::Ehlo => "ehlo",
            Location::BodyText => "body_text",
            Location::BodyHtml => "body_html",
            Location::Attachment => "attachment",
            Location::Tcp => "tcp",
        }
    }
}

/// Portée d'une règle ou d'une liste DNSBL.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Element {
    /// Liens.
    Url,
    /// Domaines.
    Domain,
    /// Adresses.
    Email,
    /// Adresses IP.
    Ip,
    /// En-têtes.
    Header,
    /// Corps.
    Body,
    /// Message entier.
    #[default]
    Any,
}

impl Element {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "url" => Element::Url,
            "domain" => Element::Domain,
            "email" => Element::Email,
            "ip" => Element::Ip,
            "header" => Element::Header,
            "body" => Element::Body,
            "any" => Element::Any,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Hostname {
    pub(crate) fqdn: String,
    pub(crate) ip: Option<IpAddr>,
    pub(crate) sld: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct Email {
    pub(crate) address: String,
    pub(crate) local_part: String,
    pub(crate) domain_part: Hostname,
}

#[derive(Debug, Clone)]
pub(crate) struct Recipient {
    pub(crate) email: Email,
    pub(crate) name: Option<String>,
}

#[derive(Debug)]
pub(crate) struct IpParts {
    pub(crate) ip: Option<IpAddr>,
}

pub(crate) enum TextPart<'x> {
    Plain {
        text_body: &'x str,
        tokens: Vec<ContextToken<'x>>,
    },
    Html {
        html_tokens: Vec<HtmlToken<'x>>,
        text_body: &'x str,
        tokens: Vec<ContextToken<'x>>,
        hidden_tokens: Vec<ContextToken<'x>>,
    },
    None,
}

#[derive(Debug)]
pub(crate) struct ElementLocation<T> {
    pub(crate) element: T,
    pub(crate) location: Location,
}

pub(crate) struct SpamOutput<'x> {
    pub(crate) ehlo_host: Hostname,
    pub(crate) iprev_ptr: Option<String>,

    pub(crate) env_from_addr: Email,
    pub(crate) env_from_postmaster: bool,
    pub(crate) env_to_orig_addr: AHashSet<Email>,
    pub(crate) from: Recipient,
    pub(crate) recipients_to: Vec<Recipient>,
    pub(crate) recipients_cc: Vec<Recipient>,
    pub(crate) recipients_bcc: Vec<Recipient>,
    pub(crate) reply_to: Option<Recipient>,

    pub(crate) subject: String,
    pub(crate) subject_lc: String,
    pub(crate) subject_thread: String,
    pub(crate) subject_thread_lc: String,
    pub(crate) subject_tokens: Vec<ContextToken<'x>>,

    pub(crate) ips: AHashSet<ElementLocation<IpAddr>>,
    pub(crate) urls: AHashSet<ElementLocation<UrlParts<'x>>>,
    pub(crate) emails: AHashSet<ElementLocation<Recipient>>,
    pub(crate) domains: AHashSet<ElementLocation<String>>,

    pub(crate) text_parts: Vec<TextPart<'x>>,
}

/// Message lu et entrée de l'appelant.
pub(crate) struct Input<'x> {
    pub(crate) message: &'x Message<'x>,
    pub(crate) texts: &'x MessageTexts<'x>,
    pub(crate) params: SpamInput<'x>,
}

impl<'x> std::ops::Deref for Input<'x> {
    type Target = SpamInput<'x>;

    fn deref(&self) -> &Self::Target {
        &self.params
    }
}

/// Étiquettes posées par l'analyse.
#[derive(Debug, Default, Clone)]
pub(crate) struct TagSet {
    pub(crate) tags: AHashSet<String>,
}

impl TagSet {
    pub(crate) fn add_tag(&mut self, tag: impl Into<String>) {
        self.tags.insert(tag.into());
    }

    pub(crate) fn has_tag(&self, tag: impl AsRef<str>) -> bool {
        self.tags.contains(tag.as_ref())
    }
}

/// Contexte d'une analyse : entrée, éléments lus, étiquettes et questions en attente.
pub(crate) struct SpamContext<'x> {
    pub(crate) input: Input<'x>,
    pub(crate) rules: &'x RuleSet,
    pub(crate) output: SpamOutput<'x>,
    pub(crate) result: TagSet,
    pub(crate) pending: Pending,
    /// Échéance dépassée : étapes et règles suivantes sautées.
    pub(crate) timed_out: bool,
}

impl<'x> SpamContext<'x> {
    pub(crate) fn new(
        rules: &'x RuleSet,
        message: &'x Message<'x>,
        texts: &'x MessageTexts<'x>,
        input: SpamInput<'x>,
    ) -> Self {
        let mut subject = "";
        let mut from = None;
        let mut reply_to = None;
        let mut recipients_to = Vec::new();
        let mut recipients_cc = Vec::new();
        let mut recipients_bcc = Vec::new();

        for header in message.headers() {
            let name = header.name();
            match name {
                HeaderName::To | HeaderName::Cc | HeaderName::Bcc => {
                    let recipients = match name {
                        HeaderName::To => &mut recipients_to,
                        HeaderName::Cc => &mut recipients_cc,
                        _ => &mut recipients_bcc,
                    };
                    if let Some(addresses) = header.value().as_address() {
                        recipients.extend(addresses.mailboxes().map(Recipient::from));
                    }
                }
                HeaderName::ReplyTo => {
                    reply_to = header
                        .value()
                        .as_address()
                        .and_then(|addrs| addrs.first())
                        .and_then(|addr| {
                            Some(Recipient {
                                email: Email::new(addr.address()?),
                                name: addr.name().and_then(trimmed_name),
                            })
                        });
                }
                HeaderName::Subject => {
                    subject = header.value().as_text().unwrap_or_default();
                }
                HeaderName::From => {
                    from = header.value().as_address().and_then(|addrs| addrs.first());
                }
                _ => {}
            }
        }

        // Jetons du sujet
        let subject_tokens = tokenize(subject);

        // Jetons des parties en texte
        let text_parts = message
            .parts()
            .map(|part| match (part.kind(), texts.get(part.id())) {
                (PartKind::Text, Some(text)) => TextPart::Plain {
                    text_body: text,
                    tokens: tokenize(text),
                },
                (PartKind::Html, Some(html)) => {
                    let html_tokens = html_to_tokens(html);
                    match texts.html_text(part.id(), &html_tokens) {
                        Some(text) => TextPart::Html {
                            tokens: tokenize(&text.visible),
                            hidden_tokens: tokenize_addresses(&text.hidden),
                            html_tokens,
                            text_body: &text.visible,
                        },
                        None => TextPart::None,
                    }
                }
                _ => TextPart::None,
            })
            .collect();

        let subject_thread = mail_parser::thread_name(subject).to_string();
        let env_from_addr = Email::new(input.env_from);
        SpamContext {
            output: SpamOutput {
                ehlo_host: Hostname::new(input.ehlo_domain.unwrap_or("unknown")),
                iprev_ptr: input
                    .iprev_ptr
                    .map(|ptr| (ptr.strip_suffix('.').unwrap_or(ptr)).to_lowercase()),
                env_from_postmaster: env_from_addr.address.is_empty()
                    || POSTMASTER_ADDRESSES.contains(&env_from_addr.local_part.as_str()),
                env_from_addr,
                env_to_orig_addr: input
                    .env_rcpt_to
                    .iter()
                    .map(|rcpt| Email::new(rcpt))
                    .collect(),
                from: Recipient {
                    email: Email::new(from.and_then(|f| f.address()).unwrap_or_default()),
                    name: from.and_then(|f| f.name()).map(|name| name.to_lowercase()),
                },
                reply_to,
                subject_thread_lc: subject_thread.trim().to_lowercase(),
                subject_thread,
                subject_lc: subject.trim().to_lowercase(),
                subject: subject.to_string(),
                subject_tokens,
                recipients_to,
                recipients_cc,
                recipients_bcc,
                text_parts,
                ips: Default::default(),
                emails: Default::default(),
                urls: Default::default(),
                domains: Default::default(),
            },
            input: Input {
                message,
                texts,
                params: input,
            },
            rules,
            result: TagSet {
                tags: AHashSet::with_capacity(TAG_CAPACITY),
            },
            pending: Pending::default(),
            timed_out: false,
        }
    }

    /// Vrai si l'échéance de l'analyse est passée (lue au plus une fois par étape ou règle).
    pub(crate) fn expired(&mut self) -> bool {
        if !self.timed_out {
            self.timed_out = self
                .input
                .deadline
                .is_some_and(|deadline| Instant::now() >= deadline);
        }
        self.timed_out
    }

    /// Domaine de confiance : liste `trusted-domains` du jeu de règles, ou domaine local remis
    /// par l'appelant.
    pub(crate) fn is_trusted_domain(&self, domain: &str) -> bool {
        self.rules.lists.trusted_domains.contains(domain)
            || self
                .input
                .local_domains
                .iter()
                .any(|local| local.eq_ignore_ascii_case(domain))
    }

    pub(crate) fn is_url_redirector(&self, domain: &str) -> bool {
        self.rules.lists.url_redirectors.contains(domain)
    }
}

impl Input<'_> {
    pub(crate) fn is_text_body(&self, part_id: PartId) -> bool {
        self.message
            .part(part_id)
            .is_some_and(|part| part.message().id() == 0 && part.in_text_body())
    }

    pub(crate) fn is_html_body(&self, part_id: PartId) -> bool {
        self.message
            .part(part_id)
            .is_some_and(|part| part.message().id() == 0 && part.in_html_body())
    }

    pub(crate) fn is_body(&self, part_id: PartId) -> bool {
        self.message.part(part_id).is_some_and(is_body_part)
    }

    pub(crate) fn first_body_part(&self) -> Option<PartId> {
        self.message
            .text_body()
            .next()
            .or_else(|| self.message.html_body().next())
            .map(|part| part.id())
    }

    pub(crate) fn header_as_address(&self, header: &Header<'_>) -> Option<String> {
        HeaderForm::Addresses
            .parse(header.raw_value())
            .value()
            .as_address()?
            .first()?
            .address()
            .map(str::to_string)
    }
}

impl SpamOutput<'_> {
    pub(crate) fn all_recipients(&self) -> impl Iterator<Item = &Recipient> {
        self.recipients_to
            .iter()
            .chain(self.recipients_cc.iter())
            .chain(self.recipients_bcc.iter())
    }
}

pub(crate) fn tokenize(text: &str) -> Vec<ContextToken<'_>> {
    let mut tokens = Vec::with_capacity((text.len() / BYTES_PER_TOKEN).min(MAX_RESERVED_TOKENS));
    tokens.extend(types_tokenizer(text).map(|token| context_token(token.word)));
    tokens
}

fn tokenize_addresses(text: &str) -> Vec<ContextToken<'_>> {
    if text.is_empty() {
        return Vec::new();
    }
    types_tokenizer(text)
        .filter(|token| {
            matches!(
                token.word,
                TokenType::Url(_)
                    | TokenType::UrlNoScheme(_)
                    | TokenType::IpAddr(_)
                    | TokenType::Email(_)
            )
        })
        .map(|token| context_token(token.word))
        .collect()
}

fn types_tokenizer(text: &str) -> TypesTokenizer<'_> {
    TypesTokenizer::new(text)
        .tokenize_numbers(false)
        .tokenize_urls(true)
        .tokenize_urls_without_scheme(true)
        .tokenize_emails(true)
}

fn context_token<'x>(word: TokenType<&'x str, &'x str, &'x str, &'x str>) -> ContextToken<'x> {
    match word {
        TokenType::Alphabetic(s) => TokenType::Alphabetic(Cow::Borrowed(s)),
        TokenType::Alphanumeric(s) => TokenType::Alphanumeric(Cow::Borrowed(s)),
        TokenType::Integer(s) => TokenType::Integer(Cow::Borrowed(s)),
        TokenType::Other(s) => TokenType::Other(s),
        TokenType::Punctuation(s) => TokenType::Punctuation(s),
        TokenType::Space => TokenType::Space,
        TokenType::Url(url) => TokenType::Url(Box::new(UrlParts::new(url))),
        TokenType::UrlNoHost(s) => TokenType::UrlNoHost(Cow::Borrowed(s)),
        TokenType::UrlNoScheme(s) => TokenType::UrlNoScheme(Box::new(UrlParts::no_scheme(s))),
        TokenType::IpAddr(i) => TokenType::IpAddr(IpParts::new(i)),
        TokenType::Email(e) => TokenType::Email(Box::new(Email::new(e))),
        TokenType::Float(s) => TokenType::Float(Cow::Borrowed(s)),
    }
}

impl From<Mailbox<'_>> for Recipient {
    fn from(addr: Mailbox<'_>) -> Self {
        Recipient {
            email: Email::new(addr.address().unwrap_or_default()),
            name: addr.name().and_then(trimmed_name),
        }
    }
}

fn trimmed_name(name: &str) -> Option<String> {
    let name = name.trim();
    if !name.is_empty() {
        Some(name.to_lowercase())
    } else {
        None
    }
}

impl IpParts {
    pub(crate) fn new(text: &str) -> IpParts {
        IpParts {
            ip: if can_be_ip_addr(text) {
                text.parse().ok()
            } else {
                None
            },
        }
    }
}

#[inline]
pub(crate) fn can_be_ip_addr(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() > MAX_IP_ADDR_LEN {
        return false;
    }
    match bytes.first() {
        Some(b':') => true,
        Some(byte) if byte.is_ascii_digit() => true,
        Some(byte) if byte.is_ascii_hexdigit() => bytes.contains(&b':'),
        _ => false,
    }
}

#[inline]
fn ip_candidate(fqdn: &str) -> Option<&str> {
    let text = fqdn
        .strip_prefix('[')
        .and_then(|inner| inner.strip_suffix(']'))
        .unwrap_or(fqdn);

    can_be_ip_addr(text).then_some(text)
}

fn decode_punycode(fqdn: &str) -> String {
    let mut decoded = String::with_capacity(fqdn.len());

    for part in fqdn.split('.') {
        if !decoded.is_empty() {
            decoded.push('.');
        }

        if let Some(puny) = part
            .strip_prefix("xn--")
            .and_then(idna::punycode::decode_to_string)
            .filter(|puny| idna::domain_to_ascii(puny).is_ok_and(|reencoded| reencoded == part))
        {
            decoded.push_str(&puny);
        } else {
            decoded.push_str(part);
        }
    }

    decoded
}

fn second_level_domain(fqdn: &str) -> Option<String> {
    psl::domain(fqdn.as_bytes()).and_then(|domain| {
        if domain.suffix().typ().is_some() {
            std::str::from_utf8(domain.as_bytes()).ok().map(Into::into)
        } else {
            None
        }
    })
}

impl Hostname {
    pub(crate) fn new(host: &str) -> Self {
        Hostname::from_lowercase(host.trim_end_matches('.').to_lowercase())
    }

    fn from_lowercase(mut fqdn: String) -> Self {
        if fqdn.contains("xn--") {
            fqdn = decode_punycode(&fqdn);
        }

        let ip = ip_candidate(&fqdn).and_then(|text| text.parse::<IpAddr>().ok());

        Hostname {
            sld: if ip.is_none() {
                second_level_domain(&fqdn)
            } else {
                None
            },
            ip,
            fqdn,
        }
    }

    pub(crate) fn sld_or_default(&self) -> &str {
        self.sld.as_deref().unwrap_or(self.fqdn.as_str())
    }
}

impl Email {
    pub(crate) fn new(address: &str) -> Self {
        let address = address.to_lowercase();
        let (local_part, domain) = address.rsplit_once('@').unwrap_or((address.as_str(), ""));

        Email {
            local_part: local_part.into(),
            domain_part: Hostname::from_lowercase(domain.trim_end_matches('.').into()),
            address,
        }
    }

    pub(crate) fn is_valid(&self) -> bool {
        self.domain_part.sld.is_some() && !self.local_part.is_empty()
    }
}

impl PartialEq for Hostname {
    fn eq(&self, other: &Self) -> bool {
        self.fqdn.eq(&other.fqdn)
    }
}

impl Eq for Hostname {}

impl PartialEq for Email {
    fn eq(&self, other: &Self) -> bool {
        self.local_part.eq(&other.local_part) && self.domain_part.eq(&other.domain_part)
    }
}

impl Eq for Email {}

impl Hash for Hostname {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.fqdn.hash(state)
    }
}

impl Hash for Email {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.local_part.hash(state);
        self.domain_part.hash(state);
    }
}

impl PartialEq for Recipient {
    fn eq(&self, other: &Self) -> bool {
        self.email.eq(&other.email)
    }
}

impl Eq for Recipient {}

impl Hash for Recipient {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.email.hash(state)
    }
}

impl PartialOrd for Email {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Email {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.local_part
            .cmp(&other.local_part)
            .then_with(|| self.domain_part.fqdn.cmp(&other.domain_part.fqdn))
    }
}

impl PartialOrd for Recipient {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Recipient {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.email.cmp(&other.email)
    }
}

impl<T: Hash> Hash for ElementLocation<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.element.hash(state);
    }
}

impl<T: PartialEq> PartialEq for ElementLocation<T> {
    fn eq(&self, other: &Self) -> bool {
        self.element.eq(&other.element)
    }
}

impl<T: Eq> Eq for ElementLocation<T> {}

impl std::borrow::Borrow<Email> for ElementLocation<Recipient> {
    fn borrow(&self) -> &Email {
        &self.element.email
    }
}

impl std::borrow::Borrow<str> for ElementLocation<UrlParts<'_>> {
    fn borrow(&self) -> &str {
        self.element.url.as_str()
    }
}

impl<T> ElementLocation<T> {
    pub(crate) fn new(element: T, location: impl Into<Location>) -> Self {
        Self {
            element,
            location: location.into(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ExcessEncoding {
    None,
    QuotedPrintable,
    Base64,
    Other,
}

#[inline]
pub(crate) fn excess_encoding(text: &str) -> ExcessEncoding {
    if !text.contains("=?") || !text.contains("?=") {
        return ExcessEncoding::None;
    }

    let bytes = text.as_bytes();
    let mut has_qp = false;
    let mut has_base64 = false;

    for (pos, _) in text.match_indices('?') {
        if bytes.get(pos + 2) == Some(&b'?') {
            match bytes.get(pos + 1) {
                Some(b'q' | b'Q') => has_qp = true,
                Some(b'b' | b'B') => has_base64 = true,
                _ => {}
            }
        }
    }

    if has_qp {
        ExcessEncoding::QuotedPrintable
    } else if has_base64 {
        ExcessEncoding::Base64
    } else {
        ExcessEncoding::Other
    }
}

pub(crate) fn eq_lowercase_str(left: &str, right: &str) -> bool {
    if left.is_ascii() && right.is_ascii() {
        left.eq_ignore_ascii_case(right)
    } else {
        left.to_lowercase() == right.to_lowercase()
    }
}

pub(crate) fn to_lowercase_cow(text: &str) -> Cow<'_, str> {
    if text.is_ascii() {
        if text.as_bytes().iter().any(u8::is_ascii_uppercase) {
            Cow::Owned(text.to_ascii_lowercase())
        } else {
            Cow::Borrowed(text)
        }
    } else {
        Cow::Owned(text.to_lowercase())
    }
}

pub(crate) fn eq_lowercase(text: &str, lowercase_literal: &str) -> bool {
    text.chars()
        .flat_map(char::to_lowercase)
        .eq(lowercase_literal.chars())
}

pub(crate) fn starts_with_ignore_ascii_case(text: &str, prefix: &str) -> bool {
    text.as_bytes()
        .get(..prefix.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(prefix.as_bytes()))
}

pub(crate) fn contains_ignore_ascii_case(text: &str, needle: &str) -> bool {
    let haystack = text.as_bytes();
    let Some((&first, rest)) = needle.as_bytes().split_first() else {
        return true;
    };
    memchr2_iter(
        first.to_ascii_lowercase(),
        first.to_ascii_uppercase(),
        haystack,
    )
    .any(|pos| {
        haystack
            .get(pos + 1..pos + 1 + rest.len())
            .is_some_and(|tail| tail.eq_ignore_ascii_case(rest))
    })
}
