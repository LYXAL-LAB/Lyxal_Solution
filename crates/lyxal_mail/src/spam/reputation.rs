// SPDX-License-Identifier: AGPL-3.0-only

//! Réputation d'un expéditeur pour un compte (plan du lot 11, §4.6 ; sous-lot 11e), d'après Mox
//! (`reputation.go`, MIT, réécrit sur des compteurs : voir `SOURCES.md`).
//!
//! * **Identités** d'un message ([`Origin`]) : adresse, domaine et domaine d'organisation de
//!   l'auteur (séparés selon que l'auteur est authentifié ou non), domaines des signatures DKIM
//!   réussies, domaine SPF de `MAIL FROM`, réseau du client. Lues des octets reçus à la remise, et
//!   des en-têtes de réception du message rangé à l'apprentissage : les mêmes dans les deux cas.
//! * **Empreintes** : HMAC-SHA256 tronqué à 128 bits, sous la clé de l'organisation, du compte,
//!   de la sorte et de la valeur. Aucune adresse, aucun domaine ni adresse IP n'est rangé ; les
//!   fiches de deux comptes ne se rapprochent pas.
//! * **Signal** ([`evaluate`]) : du plus précis au plus vague, le premier historique trouvé
//!   décide ; une étiquette au plus, notée par la table des scores.
//!
//! Écarts à Mox (décision J56) : compteurs sans fenêtre de temps (fiches retirées après 365 jours
//! sans écriture) ; un domaine n'est condamné qu'à partir de [`DOMAIN_SPAM`] messages, faute de
//! connaître le nombre d'auteurs distincts ; un seul réseau par client ; un signal sain tiré de
//! l'auteur ne vaut pleinement que si l'auteur est authentifié ; une messagerie grand public n'a
//! pas de réputation de domaine.

use std::net::IpAddr;

use lyxal_mail_proto::sieve::Message;

use super::model::FeatureKey;
use crate::auth::{to_ascii_domain, EmbeddedSuffixList, OrganizationalDomain};
use crate::error::MailResult;
use crate::models::{SpamIdentity, SpamIdentityKind, SpamLabel, SpamReputation, SpamSender};

/// Domaines DKIM gardés par message.
const MAX_DKIM: usize = 2;
/// Bornes d'une adresse et d'un domaine de `fn::mail_spam_prepare` (octets).
const MAX_ADDRESS: usize = 254;
const MAX_DOMAIN: usize = 253;
/// Messages indésirables, sans aucun sain, qui condamnent un domaine.
const DOMAIN_SPAM: i64 = 5;
/// Messages exigés pour conclure d'un réseau.
const NETWORK_MESSAGES: i64 = 5;

/// Contrôles d'authenticité réussis d'un message.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Checks {
    /// Domaines d'auteur en DMARC `pass`.
    pub dmarc: Vec<String>,
    /// Domaines des signatures DKIM réussies.
    pub dkim: Vec<String>,
    /// SPF de `MAIL FROM` réussi.
    pub spf: bool,
    /// Adresse du client ; absente : route locale, ou inconnue.
    pub ip: Option<IpAddr>,
}

/// Auteur d'un message (`From`), en minuscules, domaine en ASCII.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Author {
    address: String,
    domain: String,
    org: String,
}

/// Origine d'un message : tout ce dont une réputation est tenue.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Origin {
    /// Première adresse de `From`.
    author: Option<Author>,
    /// Plusieurs auteurs : aucune identité d'auteur, jamais authentifié.
    several: bool,
    /// Auteur authentifié : DMARC réussi, ou signature DKIM alignée (décision J13).
    authenticated: bool,
    dkim: Vec<String>,
    spf: Option<String>,
    network: Option<String>,
}

/// Forme canonique d'une adresse : minuscules, domaine en ASCII.
pub(super) fn canonical(address: &str) -> Option<String> {
    author(address).map(|author| author.address)
}

fn author(address: &str) -> Option<Author> {
    let (local, domain) = address.trim().rsplit_once('@')?;
    let domain = to_ascii_domain(domain)?;
    let address = format!("{}@{domain}", local.to_lowercase());
    if local.is_empty()
        || address.len() > MAX_ADDRESS
        || domain.len() > MAX_DOMAIN
        || address.chars().any(char::is_control)
    {
        return None;
    }
    let org = EmbeddedSuffixList
        .organizational_domain(&domain)
        .unwrap_or_else(|| domain.clone());
    Some(Author {
        address,
        domain,
        org,
    })
}

/// Réseau d'un client : `/24` en IPv4, `/48` en IPv6.
fn network(ip: IpAddr) -> String {
    match ip.to_canonical() {
        IpAddr::V4(ip) => {
            let [a, b, c, _] = ip.octets();
            format!("{a}.{b}.{c}.0/24")
        }
        IpAddr::V6(ip) => {
            let [a, b, c, ..] = ip.segments();
            format!("{a:x}:{b:x}:{c:x}::/48")
        }
    }
}

impl Origin {
    /// Origine d'un message lu, avec l'expéditeur de son enveloppe et ses contrôles réussis.
    pub(super) fn read(message: &Message<'_>, sender: &str, checks: &Checks) -> Self {
        let mut authors: Vec<Option<Author>> = Vec::new();
        for address in message
            .headers()
            .iter()
            .filter(|header| header.name().as_str().eq_ignore_ascii_case("From"))
            .filter_map(|header| header.value().as_address())
            .flat_map(|addresses| addresses.mailboxes())
            .filter_map(|mailbox| mailbox.address())
        {
            let found = author(address);
            if !authors.contains(&found) {
                authors.push(found);
            }
        }
        let several = authors.len() > 1;
        let author = authors.into_iter().flatten().next();
        let mut dkim: Vec<String> = Vec::new();
        for domain in checks.dkim.iter().filter_map(|name| to_ascii_domain(name)) {
            if !dkim.contains(&domain) {
                dkim.push(domain);
            }
        }
        let aligned = |domain: &String| {
            author.as_ref().is_some_and(|author| {
                EmbeddedSuffixList.organizational_domain(domain).as_ref() == Some(&author.org)
            })
        };
        let authenticated = !several
            && author.as_ref().is_some_and(|author| {
                checks
                    .dmarc
                    .iter()
                    .filter_map(|name| to_ascii_domain(name))
                    .any(|domain| domain == author.domain)
                    || dkim.iter().any(aligned)
            });
        // Les signatures de l'auteur d'abord : ce sont elles qui parlent de lui
        dkim.sort_by_key(|domain| !aligned(domain));
        dkim.truncate(MAX_DKIM);
        Self {
            author,
            several,
            authenticated,
            dkim,
            spf: checks
                .spf
                .then(|| self::author(sender).map(|sender| sender.domain))
                .flatten(),
            network: checks.ip.map(network),
        }
    }

    /// Expéditeur cherché dans les listes ; `None` : aucun auteur lisible.
    pub(super) fn sender(&self) -> Option<SpamSender> {
        self.author.as_ref().map(|author| SpamSender {
            address: Some(author.address.clone()),
            domain: Some(author.domain.clone()),
            org_domain: Some(author.org.clone()),
            authenticated: self.authenticated,
        })
    }

    /// Vrai si l'auteur est authentifié.
    pub(super) fn authenticated(&self) -> bool {
        self.authenticated
    }

    /// Identités apprises avec un échantillon (7 au plus).
    pub(super) fn identities(
        &self,
        key: &FeatureKey,
        account: &str,
    ) -> MailResult<Vec<SpamIdentity>> {
        let mut identities = Vec::new();
        let mut add = |kind, hash| identities.push(SpamIdentity { hash, kind });
        if let (false, Some(author)) = (self.several, &self.author) {
            let verified = self.authenticated;
            for (kind, sort, value) in [
                (SpamIdentityKind::From, Sort::From, &author.address),
                (
                    SpamIdentityKind::FromDomain,
                    Sort::FromDomain,
                    &author.domain,
                ),
                (SpamIdentityKind::FromOrg, Sort::FromOrg, &author.org),
            ] {
                // Domaine d'organisation : lu seulement pour un auteur authentifié
                if verified || kind != SpamIdentityKind::FromOrg {
                    add(kind, fingerprint(key, account, sort, verified, value)?);
                }
            }
        }
        for domain in &self.dkim {
            add(
                SpamIdentityKind::Dkim,
                fingerprint(key, account, Sort::Dkim, true, domain)?,
            );
        }
        if let Some(domain) = &self.spf {
            add(
                SpamIdentityKind::Spf,
                fingerprint(key, account, Sort::Spf, true, domain)?,
            );
        }
        if let Some(network) = &self.network {
            add(
                SpamIdentityKind::Ip,
                fingerprint(key, account, Sort::Ip, true, network)?,
            );
        }
        Ok(identities)
    }

    /// Empreintes à lire pour le verdict d'un compte (8 au plus).
    pub(super) fn lookup(&self, key: &FeatureKey, account: &str) -> MailResult<Lookup> {
        let hash = |sort, verified, value: &str| {
            fingerprint(key, account, sort, verified, value).map(Some)
        };
        let mut lookup = Lookup {
            authenticated: self.authenticated,
            ..Lookup::default()
        };
        if let (false, Some(author)) = (self.several, &self.author) {
            let verified = self.authenticated;
            lookup.from = hash(Sort::From, verified, &author.address)?;
            lookup.domain = hash(Sort::FromDomain, verified, &author.domain)?;
            lookup.sent_to = hash(Sort::SentTo, true, &author.address)?;
            if verified {
                lookup.org = hash(Sort::FromOrg, true, &author.org)?;
            } else {
                lookup.from_verified = hash(Sort::From, true, &author.address)?;
                lookup.domain_verified = hash(Sort::FromDomain, true, &author.domain)?;
            }
        }
        // Auteur non authentifié : une seule signature, pour rester dans les 8 lectures
        let signatures = if self.authenticated { MAX_DKIM } else { 1 };
        for domain in self.dkim.iter().take(signatures) {
            lookup.auth.extend(hash(Sort::Dkim, true, domain)?);
        }
        if let Some(domain) = &self.spf {
            lookup.auth.extend(hash(Sort::Spf, true, domain)?);
        }
        if let Some(network) = &self.network {
            lookup.ip = hash(Sort::Ip, true, network)?;
        }
        Ok(lookup)
    }
}

/// Sorte d'une identité dans son empreinte.
#[derive(Debug, Clone, Copy)]
enum Sort {
    From,
    FromDomain,
    FromOrg,
    Dkim,
    Spf,
    Ip,
    SentTo,
}

impl Sort {
    fn word(self) -> &'static str {
        match self {
            Self::From => "from",
            Self::FromDomain => "from_domain",
            Self::FromOrg => "from_org",
            Self::Dkim => "dkim",
            Self::Spf => "spf",
            Self::Ip => "ip",
            Self::SentTo => "sent_to",
        }
    }
}

fn fingerprint(
    key: &FeatureKey,
    account: &str,
    sort: Sort,
    verified: bool,
    value: &str,
) -> MailResult<String> {
    let verified = if verified { "1" } else { "0" };
    key.identity(&[account, sort.word(), verified, value].join("\0"))
}

/// Empreinte d'une adresse à qui un compte a écrit ; `None` : adresse illisible.
pub(super) fn sent_to(
    key: &FeatureKey,
    account: &str,
    address: &str,
) -> MailResult<Option<String>> {
    canonical(address)
        .map(|address| fingerprint(key, account, Sort::SentTo, true, &address))
        .transpose()
}

/// Empreintes lues pour un compte.
#[derive(Debug, Clone, Default)]
pub(super) struct Lookup {
    authenticated: bool,
    from: Option<String>,
    from_verified: Option<String>,
    sent_to: Option<String>,
    domain: Option<String>,
    domain_verified: Option<String>,
    org: Option<String>,
    auth: Vec<String>,
    ip: Option<String>,
}

impl Lookup {
    /// Empreintes demandées à `fn::mail_spam_prepare`.
    pub(super) fn hashes(&self) -> Vec<String> {
        [
            &self.from,
            &self.from_verified,
            &self.sent_to,
            &self.domain,
            &self.domain_verified,
            &self.org,
            &self.ip,
        ]
        .into_iter()
        .flatten()
        .chain(&self.auth)
        .cloned()
        .collect()
    }

    /// Étiquette du signal tiré des fiches rendues. `freemail` : l'auteur écrit d'une
    /// messagerie grand public, son domaine et ses signatures ne disent rien de lui.
    pub(super) fn tag(&self, known: &[&SpamReputation], freemail: bool) -> Option<&'static str> {
        let find = |hash: &Option<String>| {
            let hash = hash.as_ref()?;
            known
                .iter()
                .find(|row| &row.hash == hash)
                .map(|row| Counts::from(*row))
                .filter(|counts| counts.total() > 0)
        };
        let auth = self
            .auth
            .iter()
            .filter_map(|hash| find(&Some(hash.clone())))
            .collect();
        evaluate(&History {
            authenticated: self.authenticated,
            freemail,
            from: find(&self.from),
            from_verified: find(&self.from_verified),
            sent_to: find(&self.sent_to).is_some(),
            domain: find(&self.domain),
            domain_verified: find(&self.domain_verified),
            org: find(&self.org),
            auth,
            ip: find(&self.ip),
        })
        .and_then(|signal| signal.tag(self.authenticated))
    }
}

/// Compteurs d'une identité.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Counts {
    ham: i64,
    spam: i64,
    /// Le dernier message, et l'avant-dernier s'il y en a un, étaient indésirables.
    last_spam: bool,
}

impl From<&SpamReputation> for Counts {
    fn from(row: &SpamReputation) -> Self {
        Self {
            ham: row.ham.max(0),
            spam: row.spam.max(0),
            last_spam: !row.last.is_empty()
                && row.last.iter().all(|label| *label == SpamLabel::Spam),
        }
    }
}

impl Counts {
    fn total(self) -> i64 {
        self.ham + self.spam
    }

    fn spam_ratio(self) -> f64 {
        self.spam as f64 / self.total().max(1) as f64
    }
}

/// Historique d'un message pour un compte.
#[derive(Debug, Clone, Default)]
struct History {
    authenticated: bool,
    freemail: bool,
    from: Option<Counts>,
    from_verified: Option<Counts>,
    sent_to: bool,
    domain: Option<Counts>,
    domain_verified: Option<Counts>,
    org: Option<Counts>,
    auth: Vec<Counts>,
    ip: Option<Counts>,
}

/// Historique qui a décidé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Method {
    Sender,
    /// Auteur non authentifié qui l'était d'habitude.
    Spoof,
    SentTo,
    Domain,
    Auth,
    Network,
}

/// Signal d'un historique ; `spam` absent : avis partagés.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Signal {
    method: Method,
    spam: Option<bool>,
    conclusive: bool,
}

impl Signal {
    fn new(method: Method, spam: Option<bool>, conclusive: bool) -> Self {
        Self {
            method,
            spam,
            conclusive,
        }
    }

    /// Étiquette notée. Un auteur se falsifie : sans authentification, un signal sain tiré de
    /// son adresse ou de son domaine ne compte que faiblement.
    fn tag(self, authenticated: bool) -> Option<&'static str> {
        let spam = self.spam?;
        // Quelques messages d'un réseau partagé ne disent rien d'un expéditeur
        if self.method == Method::Network && !self.conclusive {
            return None;
        }
        let forgeable = matches!(
            self.method,
            Method::Sender | Method::SentTo | Method::Domain
        );
        if !self.conclusive || (!spam && forgeable && !authenticated) {
            return Some(if spam { "REP_SPAM_LOW" } else { "REP_HAM_LOW" });
        }
        Some(match (self.method, spam) {
            (Method::Sender, false) => "REP_SENDER_HAM",
            (Method::Sender, true) => "REP_SENDER_SPAM",
            (Method::Spoof, _) => "REP_SENDER_SPOOF",
            (Method::SentTo, _) => "REP_SENT_TO",
            (Method::Domain, false) => "REP_DOMAIN_HAM",
            (Method::Domain, true) => "REP_DOMAIN_SPAM",
            (Method::Auth, false) => "REP_AUTH_HAM",
            (Method::Auth, true) => "REP_AUTH_SPAM",
            (Method::Network, false) => "REP_IP_HAM",
            (Method::Network, true) => "REP_IP_SPAM",
        })
    }
}

/// Signal d'un historique, dans l'ordre de Mox ; `None` : expéditeur inconnu du compte.
fn evaluate(history: &History) -> Option<Signal> {
    // 1. Même adresse, dans le même état d'authentification : les deux derniers messages
    if let Some(from) = history.from {
        return Some(Signal::new(
            Method::Sender,
            Some(from.last_spam),
            history.authenticated,
        ));
    }
    // 2. Adresse d'habitude authentifiée, et qui ne l'est pas cette fois
    if let Some(from) = history.from_verified {
        return Some(Signal::new(Method::Spoof, Some(true), from.last_spam));
    }
    // 3. Le compte a écrit à cette adresse
    if history.sent_to {
        return Some(Signal::new(Method::SentTo, Some(false), true));
    }
    if !history.freemail {
        // 4. Domaine de l'auteur, puis domaine d'organisation
        for (counts, verified) in [
            (history.domain, history.domain_verified),
            (history.org, None),
        ] {
            if let Some(counts) = counts {
                let spam = if 100 * counts.ham > 80 * counts.total() {
                    Some(false)
                } else if counts.ham == 0 {
                    Some(true)
                } else {
                    None
                };
                let conclusive = match spam {
                    Some(true) => counts.spam >= DOMAIN_SPAM,
                    Some(false) => true,
                    None => false,
                };
                return Some(Signal::new(Method::Domain, spam, conclusive));
            }
            if let Some(verified) = verified {
                return Some(Signal::new(Method::Spoof, Some(true), verified.last_spam));
            }
        }
        // 5. Domaines qui signent ou envoient
        if !history.auth.is_empty() {
            let ham = history.auth.iter().any(|c| c.spam_ratio() < 0.1);
            let spam = history.auth.iter().any(|c| c.spam_ratio() > 0.9);
            let messages = history.auth.iter().map(|c| c.total()).max().unwrap_or(0);
            return Some(match (ham, spam) {
                (true, false) => Signal::new(Method::Auth, Some(false), true),
                (false, true) => Signal::new(Method::Auth, Some(true), messages > 1),
                _ => Signal::new(Method::Auth, None, false),
            });
        }
    }
    // 6. Réseau du client
    let counts = history.ip?;
    let ratio = counts.spam_ratio();
    let spam = if ratio < 0.25 {
        Some(false)
    } else if ratio > 0.75 {
        Some(true)
    } else {
        None
    };
    let conclusive = counts.total() >= NETWORK_MESSAGES && (ratio <= 0.1 || ratio >= 0.9);
    Some(Signal::new(Method::Network, spam, conclusive))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
