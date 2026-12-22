// SPDX-License-Identifier: AGPL-3.0-only

//! Questions DNS de l'analyse (plan du lot 11, §4.10 ; décision J4) : catalogue des zones que
//! l'exploitant peut activer, bornes par message, réponses lues par le résolveur du nœud.
//!
//! Une zone n'est interrogée que si l'exploitant l'a inscrite dans `mail_settings.spam_dnsbl`
//! (portée installation) **et** qu'elle figure au catalogue ci-dessous : celles dont les
//! conditions d'usage ont été lues (plan §3.4). Une autre zone est ignorée, comptée et
//! journalisée. Les zones de Spamhaus prennent la clé « Data Query Service » de l'installation
//! quand elle est réglée (`spam_dnsbl_key`) : la question part alors vers
//! `<clé>.<zone>.dq.spamhaus.net`, jamais journalisée.

use std::net::Ipv4Addr;
use std::time::Instant;

use futures::StreamExt;
use lyxal_mail_proto::spam::{Answer, Element, Question, RecordKind, RuleSet};

use super::metrics::{DnsOutcome, SpamMetrics};
use crate::dns::{DnsError, MailResolver};

/// Zones activables et listes du jeu de règles qu'elles servent.
pub(crate) const CATALOGUE: &[(&str, &[&str])] = &[
    ("zen.spamhaus.org", &["STWT_RBL_SPAMHAUS_IP"]),
    ("dbl.spamhaus.org", &["STWT_DBL_SPAMHAUS_DOMAIN"]),
    ("multi.surbl.org", &["STWT_SURBL_DOMAIN"]),
    ("multi.uribl.com", &["STWT_URIBL_DOMAIN"]),
    ("list.dnswl.org", &["STWT_DNSWL_IP"]),
    ("dwl.dnswl.org", &["STWT_DWL_DNSWL_DOMAIN"]),
];

/// Zones de Spamhaus et leur nom sous une clé « Data Query Service ».
const SPAMHAUS_DQS: &[(&str, &str)] = &[
    (".zen.spamhaus.org", ".zen.dq.spamhaus.net"),
    (".dbl.spamhaus.org", ".dbl.dq.spamhaus.net"),
];

/// Listes du jeu de règles servies par `zone` (en minuscules) ; `None` : zone hors catalogue.
pub(crate) fn lists_of(zone: &str) -> Option<&'static [&'static str]> {
    CATALOGUE
        .iter()
        .find(|(known, _)| *known == zone)
        .map(|(_, lists)| *lists)
}

/// Clé « Data Query Service » de Spamhaus de l'installation.
#[derive(Clone)]
pub(crate) enum DqsKey {
    /// Aucune clé réglée : miroirs publics.
    Absent,
    /// Clé lue du coffre-fort.
    Present(std::sync::Arc<lyxal_crypto::SecretString>),
    /// Clé réglée mais illisible : les zones de Spamhaus ne sont pas interrogées.
    Unreadable,
}

/// Bornes des questions d'un message.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DnsBounds {
    /// Questions en vol.
    pub in_flight: usize,
    /// Questions aux listes d'adresses IP (une adresse : celle du client, première demandée).
    pub ips: usize,
    /// Questions aux listes de domaines et d'adresses de courrier.
    pub domains: usize,
    /// Questions aux listes de liens.
    pub urls: usize,
    /// Échéance commune.
    pub deadline: Instant,
}

/// Nom à interroger pour une question à une liste : nom du jeu de règles, ou nom sous la clé
/// de Spamhaus ; `None` : clé réglée mais illisible.
fn dnsbl_name(name: &str, key: &DqsKey) -> Option<String> {
    let Some((suffix, keyed)) = SPAMHAUS_DQS
        .iter()
        .find(|(suffix, _)| name.ends_with(suffix))
    else {
        return Some(name.to_string());
    };
    match key {
        DqsKey::Absent => Some(name.to_string()),
        DqsKey::Unreadable => None,
        DqsKey::Present(secret) => {
            let head = &name[..name.len() - suffix.len()];
            Some(format!("{head}.{}{keyed}", secret.expose_secret()))
        }
    }
}

async fn exists(resolver: &dyn MailResolver, name: &str, kind: RecordKind) -> Answer {
    fn known<T>(result: Result<crate::dns::Answer<T>, DnsError>) -> Option<bool> {
        match result {
            Ok(answer) => Some(!answer.records.is_empty()),
            Err(error) if error.is_absent() => Some(false),
            Err(_) => None,
        }
    }
    match kind {
        RecordKind::Mx => known(resolver.mx(name).await).map_or(Answer::Unknown, Answer::Exists),
        RecordKind::Address => match known(resolver.ipv4(name).await) {
            Some(true) => Answer::Exists(true),
            first => match (first, known(resolver.ipv6(name).await)) {
                (_, Some(true)) => Answer::Exists(true),
                (Some(false), Some(false)) => Answer::Exists(false),
                _ => Answer::Unknown,
            },
        },
    }
}

async fn dnsbl(resolver: &dyn MailResolver, name: &str) -> (Answer, DnsOutcome) {
    match resolver.ipv4(name).await {
        Ok(answer) if answer.records.is_empty() => {
            (Answer::Addresses(Vec::new()), DnsOutcome::Clean)
        }
        Ok(answer) => {
            let codes: Vec<Ipv4Addr> = answer.records;
            let outcome = if codes.iter().all(|code| code.octets()[0] == 127) {
                DnsOutcome::Listed
            } else {
                DnsOutcome::Refused
            };
            (Answer::Addresses(codes), outcome)
        }
        Err(error) if error.is_absent() => (Answer::Addresses(Vec::new()), DnsOutcome::Clean),
        Err(_) => (Answer::Unknown, DnsOutcome::Error),
    }
}

/// Réponses aux `questions`, dans leur ordre : résolveur du nœud, `bounds.in_flight` questions
/// en vol, échéance commune ; une question hors des bornes, sans réponse à l'échéance ou en
/// panne vaut [`Answer::Unknown`] (aucune étiquette), comptée.
pub(crate) async fn answer(
    resolver: &dyn MailResolver,
    rules: &RuleSet,
    key: &DqsKey,
    questions: &[Question],
    bounds: DnsBounds,
    metrics: &SpamMetrics,
) -> Vec<Answer> {
    let (mut ips, mut domains, mut urls) = (0usize, 0usize, 0usize);
    let mut answers = vec![Answer::Unknown; questions.len()];
    let mut asked = Vec::with_capacity(questions.len());
    for (index, question) in questions.iter().enumerate() {
        match question {
            Question::Exists { .. } => asked.push((index, None)),
            Question::Dnsbl { list, name } => {
                let (count, limit) = match rules.dnsbl_scope(list) {
                    Some(Element::Ip) => (&mut ips, bounds.ips),
                    Some(Element::Url) => (&mut urls, bounds.urls),
                    _ => (&mut domains, bounds.domains),
                };
                if *count >= limit {
                    metrics.dnsbl(list, DnsOutcome::Skipped);
                    continue;
                }
                *count += 1;
                match dnsbl_name(name, key) {
                    Some(name) => asked.push((index, Some(name))),
                    None => metrics.dnsbl(list, DnsOutcome::Error),
                }
            }
        }
    }
    let deadline = tokio::time::Instant::from_std(bounds.deadline);
    let resolved = futures::stream::iter(asked.into_iter().map(|(index, keyed)| async move {
        let question = &questions[index];
        let lookup = async {
            match (question, keyed.as_deref()) {
                (Question::Dnsbl { .. }, Some(name)) => {
                    let (answer, outcome) = dnsbl(resolver, name).await;
                    (answer, Some(outcome))
                }
                (Question::Exists { name, kind }, _) => (exists(resolver, name, *kind).await, None),
                (Question::Dnsbl { .. }, None) => (Answer::Unknown, Some(DnsOutcome::Error)),
            }
        };
        let (answer, outcome) = match tokio::time::timeout_at(deadline, lookup).await {
            Ok(done) => done,
            Err(_) => (Answer::Unknown, Some(DnsOutcome::Timeout)),
        };
        (index, answer, outcome)
    }))
    .buffer_unordered(bounds.in_flight.max(1))
    .collect::<Vec<_>>()
    .await;
    for (index, answer, outcome) in resolved {
        match (&questions[index], outcome) {
            (Question::Dnsbl { list, .. }, Some(outcome)) => metrics.dnsbl(list, outcome),
            (Question::Exists { kind, .. }, _) => metrics.exists(
                match kind {
                    RecordKind::Mx => "mx",
                    RecordKind::Address => "address",
                },
                match answer {
                    Answer::Exists(true) => "found",
                    Answer::Exists(false) => "absent",
                    _ => "unknown",
                },
            ),
            _ => {}
        }
        answers[index] = answer;
    }
    answers
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn the_catalogue_names_lists_of_the_embedded_rules() {
        let rules = RuleSet::embedded().unwrap();
        let known: Vec<&str> = rules.dnsbl_ids().collect();
        for (zone, lists) in CATALOGUE {
            assert_eq!(*zone, zone.to_ascii_lowercase());
            for list in *lists {
                assert!(known.contains(list), "{zone} : {list}");
            }
        }
        assert!(lists_of("zen.spamhaus.org").is_some());
        assert!(lists_of("bl.spamcop.net").is_none());
    }

    #[test]
    fn spamhaus_names_take_the_key_and_others_do_not() {
        let key = DqsKey::Present(std::sync::Arc::new(
            lyxal_crypto::SecretString::new("abc123".to_string()).unwrap(),
        ));
        assert_eq!(
            dnsbl_name("4.3.2.1.zen.spamhaus.org", &key).as_deref(),
            Some("4.3.2.1.abc123.zen.dq.spamhaus.net")
        );
        assert_eq!(
            dnsbl_name("exemple.test.dbl.spamhaus.org", &key).as_deref(),
            Some("exemple.test.abc123.dbl.dq.spamhaus.net")
        );
        assert_eq!(
            dnsbl_name("exemple.test.multi.surbl.org", &key).as_deref(),
            Some("exemple.test.multi.surbl.org")
        );
        assert_eq!(
            dnsbl_name("4.3.2.1.zen.spamhaus.org", &DqsKey::Absent).as_deref(),
            Some("4.3.2.1.zen.spamhaus.org")
        );
        assert_eq!(
            dnsbl_name("4.3.2.1.zen.spamhaus.org", &DqsKey::Unreadable),
            None
        );
    }
}
