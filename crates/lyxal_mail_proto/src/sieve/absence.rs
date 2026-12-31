// SPDX-License-Identifier: AGPL-3.0-only

//! Réponse d'absence réglée hors des filtres (RFC 8621 §8, sous-lot 12g) : elle passe par
//! l'interprète, donc par les mêmes règles de silence qu'un script `vacation` (RFC 5230 §4,
//! RFC 3834). Le script d'une seule action est engendré ici ; les textes de la personne y entrent
//! comme des chaînes, jamais comme du code, déjà mis en une entité MIME tout ASCII.

use super::{CompileLimits, CompiledScript, Compiler, Profile, RunLimits, Runtime};
use mail_builder::mime::MimePart;
use mail_parser::decoders::html::html_to_text;
use std::fmt::{Display, Formatter, Write};

/// Taille au plus de l'entité MIME de la réponse, encodage compris.
pub const MAX_ENTITY_BYTES: usize = 512 * 1024;
/// Taille au plus du script engendré : l'entité échappée, les adresses et le sujet.
const MAX_SCRIPT_BYTES: usize = 2 * MAX_ENTITY_BYTES + 256 * 1024;
/// Jours avant une nouvelle réponse au même expéditeur (défaut de la RFC 5230 §4.1).
const DAYS: u32 = 7;
/// Texte d'une absence sans texte.
const DEFAULT_TEXT: &str = "Je suis absent pour le moment et répondrai à mon retour.\r\n\r\n\
     I am currently away and will reply when I return.\r\n";

/// Absence d'un compte.
#[derive(Debug, Clone, Copy)]
pub struct Absence<'a> {
    /// Numéro de l'absence : une nouvelle absence répond de nouveau à chacun.
    pub episode: i64,
    /// Sujet ; absent : tiré du message reçu.
    pub subject: Option<&'a str>,
    /// Texte ; absent : tiré de `html`, sinon texte par défaut.
    pub text: Option<&'a str>,
    /// Texte en HTML, envoyé tel quel.
    pub html: Option<&'a str>,
    /// Adresses et alias du compte ; la première est celle de la réponse.
    pub addresses: &'a [String],
}

/// Absence dont aucune réponse ne peut être faite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbsenceError {
    /// Compte sans adresse.
    NoAddress,
    /// Réponse au-delà de [`MAX_ENTITY_BYTES`].
    TooLarge,
    /// Script engendré refusé par le compilateur (adresse illisible).
    Refused,
}

impl Display for AbsenceError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            AbsenceError::NoAddress => "no address",
            AbsenceError::TooLarge => "reply too large",
            AbsenceError::Refused => "generated script refused",
        })
    }
}

impl std::error::Error for AbsenceError {}

impl Absence<'_> {
    /// Script compilé de l'absence.
    pub fn compile(&self) -> Result<CompiledScript, AbsenceError> {
        let limits = CompileLimits {
            max_script_bytes: MAX_SCRIPT_BYTES,
            max_string_bytes: MAX_ENTITY_BYTES,
            ..CompileLimits::default()
        };
        Compiler::new(&Profile::lyxal(), limits)
            .compile(self.script()?.as_bytes())
            .map_err(|_| AbsenceError::Refused)
    }

    /// Texte du script : `vacation` seul, sans `variables` ni `encoded-character`, donc sans
    /// aucune substitution dans les chaînes.
    fn script(&self) -> Result<String, AbsenceError> {
        let from = self.addresses.first().ok_or(AbsenceError::NoAddress)?;
        let entity = self.entity()?;
        let mut script = String::with_capacity(entity.len() + entity.len() / 16 + 1024);
        // Écrire dans une chaîne ne peut pas échouer
        let _ = write!(
            script,
            "require \"vacation\";\r\nvacation :days {DAYS} :handle \"lyxal:absence:{}\"",
            self.episode
        );
        script.push_str(" :from ");
        quote(&mut script, from);
        if let Some(subject) = self.subject.filter(|subject| !subject.trim().is_empty()) {
            script.push_str(" :subject ");
            quote(&mut script, subject);
        }
        script.push_str(" :addresses [");
        for (rank, address) in self.addresses.iter().enumerate() {
            if rank > 0 {
                script.push_str(", ");
            }
            quote(&mut script, address);
        }
        script.push_str("] :mime ");
        quote(&mut script, &entity);
        script.push(';');
        if script.len() > MAX_SCRIPT_BYTES {
            return Err(AbsenceError::TooLarge);
        }
        Ok(script)
    }

    /// Entité MIME de la réponse, tout ASCII : texte seul, ou texte et HTML.
    fn entity(&self) -> Result<String, AbsenceError> {
        let given = |text: &Option<&str>| text.is_some_and(|text| !text.trim().is_empty());
        let html = self.html.filter(|_| given(&self.html));
        let text = match (self.text.filter(|_| given(&self.text)), html) {
            (Some(text), _) => text.to_string(),
            (None, Some(html)) => html_to_text(html),
            (None, None) => DEFAULT_TEXT.to_string(),
        };
        let text = MimePart::new("text/plain", text);
        let part = match html {
            None => text,
            Some(html) => MimePart::new(
                "multipart/alternative",
                vec![text, MimePart::new("text/html", html)],
            ),
        };
        let mut entity = b"MIME-Version: 1.0\r\n".to_vec();
        part.write_part(&mut entity);
        if entity.len() > MAX_ENTITY_BYTES {
            return Err(AbsenceError::TooLarge);
        }
        String::from_utf8(entity).map_err(|_| AbsenceError::Refused)
    }
}

/// Moteur des réponses d'absence du nœud `host` : bornes de `limits`, un message produit.
pub fn runtime(limits: RunLimits, host: &str) -> Runtime {
    Runtime::new(
        &Profile::lyxal(),
        RunLimits {
            max_out_messages: 1,
            max_redirects: 0,
            ..limits
        },
        host,
    )
}

/// Chaîne entre guillemets (RFC 5228 §2.4.2).
fn quote(script: &mut String, text: &str) {
    script.push('"');
    for c in text.chars() {
        if matches!(c, '"' | '\\') {
            script.push('\\');
        }
        script.push(c);
    }
    script.push('"');
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::super::{
        parse_message, Action, Arena, Execution, ExecutionParams, Input, MessageRef, Request,
        SpamVerdict, Step, VirusVerdict,
    };
    use super::*;
    use mail_parser::MessageParser;

    const RECEIVED: &str = "From: Marie <marie@b.test>\r\nTo: jean@a.test\r\nSubject: Été\r\nMessage-ID: <m1@b.test>\r\nReferences: <r0@b.test>\r\n\r\nBonjour\r\n";

    fn addresses() -> Vec<String> {
        vec!["jean@a.test".into(), "equipe@a.test".into()]
    }

    fn absence(addresses: &[String]) -> Absence<'_> {
        Absence {
            episode: 1,
            subject: None,
            text: None,
            html: None,
            addresses,
        }
    }

    /// Réponse à `received`, et identifiant demandé.
    fn reply(absence: Absence<'_>, received: &str) -> Option<(String, Vec<u8>)> {
        let script = absence.compile().unwrap();
        let runtime = runtime(RunLimits::default(), "mx.a.test");
        let message = parse_message(received.as_bytes()).unwrap();
        let mut arena = Arena::new();
        let params = ExecutionParams {
            envelope_from: "marie@b.test",
            envelope_to: "jean@a.test",
            account_address: "jean@a.test",
            account_name: "",
            domain: "a.test",
            subaddress: true,
            spam: SpamVerdict::Unknown,
            virus: VirusVerdict::Unknown,
            now: 1_700_000_000,
        };
        let mut execution = Execution::new(&runtime, &script, &message, &mut arena, params);
        let Step::Pending(Request::Seen { id, .. }) = execution.step() else {
            return None;
        };
        execution.resume(Input::Bool(false));
        let Step::Finished(outcome) = execution.step() else {
            return None;
        };
        assert_eq!(outcome.error, None);
        let Some(Action::Vacation {
            to,
            message: MessageRef::Produced(index),
        }) = outcome.actions.first()
        else {
            return None;
        };
        assert_eq!(to, "marie@b.test");
        Some((id, outcome.messages[*index].clone()))
    }

    #[test]
    fn the_reply_is_ascii_threaded_and_carries_both_texts() {
        let own = addresses();
        let absence = Absence {
            subject: Some("Absent jusqu'à lundi"),
            text: Some("Déjà \"parti\" \\ ${unicode:41} ${x}\nÀ lundi"),
            html: Some("<p>Déjà <img src=\"https://x.test/a.png\"> parti</p>"),
            ..absence(&own)
        };
        let (id, bytes) = reply(absence, RECEIVED).unwrap();
        assert!(id.ends_with("lyxal:absence:1"));
        assert!(bytes.is_ascii());
        let message = MessageParser::default().parse(&bytes).unwrap();
        assert_eq!(message.subject(), Some("Absent jusqu'à lundi"));
        assert_eq!(
            message
                .body_text(0)
                .as_deref()
                .map(|t| t.replace("\r\n", "\n")),
            Some("Déjà \"parti\" \\ ${unicode:41} ${x}\nÀ lundi".to_string())
        );
        assert_eq!(
            message.body_html(0).as_deref(),
            Some("<p>Déjà <img src=\"https://x.test/a.png\"> parti</p>")
        );
        assert!(message
            .content_type()
            .is_some_and(|t| t.subtype() == Some("alternative")));
        let text = String::from_utf8(bytes).unwrap();
        assert!(
            text.contains(
                "\r\nIn-Reply-To: <m1@b.test>\r\nReferences: <r0@b.test>\r\n <m1@b.test>\r\n"
            ),
            "{text}"
        );
        assert!(text.starts_with("From: jean@a.test\r\nTo: Marie <marie@b.test>\r\n"));
        assert!(text.contains("\r\nAuto-Submitted: auto-replied\r\n"));
        assert_eq!(text.matches("MIME-Version:").count(), 1);
        assert!(text
            .split("\r\n")
            .all(|line| line.len() <= 998 && !line.contains(['\r', '\n'])));
    }

    #[test]
    fn missing_texts_are_replaced() {
        let own = addresses();
        let body = |absence| {
            let (_, bytes) = reply(absence, RECEIVED).unwrap();
            let message = MessageParser::default().parse(&bytes).unwrap();
            (
                message.subject().unwrap().to_string(),
                message.body_text(0).unwrap().into_owned(),
            )
        };
        let (subject, text) = body(absence(&own));
        assert_eq!(subject, "Auto: Été");
        assert!(text.contains("Je suis absent") && text.contains("I am currently away"));
        let html = Absence {
            text: Some("  "),
            html: Some("<p>De retour &amp; <b>lundi</b></p>"),
            ..absence(&own)
        };
        assert!(body(html).1.contains("De retour & lundi"));
    }

    #[test]
    fn a_hostile_sender_adds_no_header() {
        let own = addresses();
        let received = "From: =?utf-8?Q?a=0D=0ABcc:_x@y.test?= <marie@b.test>\r\nTo: jean@a.test\r\nSubject: =?utf-8?Q?a=0D=0ABcc:_x@y.test?=\r\nMessage-ID: <m1@b.test\nX: y>\r\nReferences: <\u{e9}@b.test>\r\n\r\nx\r\n";
        let (_, bytes) = reply(absence(&own), received).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        assert!(!text.contains("\nBcc:") && !text.contains("\nX:"), "{text}");
        assert!(!text.contains("\r\nReferences:"), "{text}");
        assert!(text.is_ascii());
    }

    #[test]
    fn the_largest_texts_fit_and_the_bound_holds() {
        let own = addresses();
        let text = "é".repeat(16 * 1024);
        let html = "é".repeat(32 * 1024);
        let absence = Absence {
            text: Some(&text),
            html: Some(&html),
            ..absence(&own)
        };
        assert!(reply(absence, RECEIVED).is_some());
        let derived = Absence {
            text: None,
            ..absence
        };
        assert!(reply(derived, RECEIVED).is_some());
        let huge = "é".repeat(400 * 1024);
        let refused = Absence {
            html: Some(&huge),
            ..absence
        };
        assert_eq!(refused.compile().unwrap_err(), AbsenceError::TooLarge);
        assert_eq!(
            Absence {
                addresses: &[],
                ..absence
            }
            .compile()
            .unwrap_err(),
            AbsenceError::NoAddress
        );
    }
}
