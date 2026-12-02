/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 9e) : porté de Stalwart `pop3` (`src/protocol/request.rs`,
// commit 3adead9). Changements : lecture par lignes entières au lieu d'un automate octet par
// octet (une commande à la fois ; les octets qui suivent restent à l'appelant) ; lignes de
// 512 octets au plus (RFC 2449), `AUTH` et ligne SASL de 1 088 octets au plus (RFC 5034 §4),
// ligne trop longue sautée jusqu'à sa fin puis refusée ; fins de ligne `CRLF` exigées, CR
// isolé et octet nul refusés ; numéro de message 0 refusé ; `PASS` : tout le reste de la ligne
// est le mot de passe (RFC 1939 §7) ; mot de passe et données SASL dans des tampons effacés ;
// ligne de l'échange SASL lue à la demande de la session (`expect_sasl_line`) au lieu de
// réécrire l'état de l'automate ; `APOP` non porté ; messages d'erreur fixes, sans recopie de
// l'entrée.

//! Récepteur des commandes POP3 : découpe les octets reçus en lignes `CRLF` bornées, puis en
//! commande et arguments. Une ligne à la fois : les octets qui suivent restent à l'appelant
//! ([`Ingested::consumed`]).

use memchr::memchr;
use zeroize::Zeroizing;

use super::{
    Command, Mechanism, Password, MAX_ARGUMENT_BYTES, MAX_LINE_BYTES, MAX_SASL_LINE_BYTES,
};
use crate::sasl::{SaslData, MAX_MECHANISM_BYTES, MAX_SASL_ELEMENT_BYTES};

/// Ligne refusée. Aucune donnée du client n'y figure ; le texte de [`RequestError::message`]
/// est fixe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum RequestError {
    /// Commande inconnue (`APOP` compris).
    #[error("commande inconnue")]
    UnknownCommand,
    /// Argument obligatoire absent.
    #[error("argument absent")]
    MissingArgument,
    /// Arguments en trop.
    #[error("arguments en trop")]
    TooManyArguments,
    /// Numéro de message qui n'est pas un entier de 1 à 4 294 967 295 (nombre de lignes de
    /// `TOP` : de 0 à 4 294 967 295).
    #[error("numéro invalide")]
    InvalidNumber,
    /// Argument vide, trop long ou en UTF-8 invalide.
    #[error("argument invalide")]
    InvalidArgument,
    /// CR isolé ou octet nul dans la ligne.
    #[error("caractère interdit")]
    InvalidCharacter,
    /// Ligne au-delà de sa borne ([`MAX_LINE_BYTES`], [`MAX_SASL_LINE_BYTES`]).
    #[error("ligne trop longue")]
    LineTooLong,
    /// Ligne terminée par LF seul.
    #[error("fin de ligne sans CR")]
    BareLineFeed,
}

impl RequestError {
    /// Texte de la réponse `-ERR` (fixe, en anglais comme le protocole).
    pub fn message(self) -> &'static str {
        match self {
            Self::UnknownCommand => "Unknown command.",
            Self::MissingArgument => "Missing argument.",
            Self::TooManyArguments => "Too many arguments.",
            Self::InvalidNumber => "Invalid message number.",
            Self::InvalidArgument => "Invalid argument.",
            Self::InvalidCharacter => "Invalid character in command.",
            Self::LineTooLong => "Line too long.",
            Self::BareLineFeed => "Lines must end with CRLF.",
        }
    }
}

/// Élément reçu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Received {
    /// Commande.
    Command(Command),
    /// Ligne de l'échange SASL attendue par la session ([`Receiver::expect_sasl_line`]),
    /// sans CRLF.
    SaslLine(SaslData),
}

/// Résultat d'un appel à [`Receiver::ingest`].
#[derive(Debug)]
pub struct Ingested {
    /// Octets de l'entrée consommés (jamais plus que l'entrée).
    pub consumed: usize,
    /// Élément complet, s'il y en a un.
    pub item: Option<Result<Received, RequestError>>,
}

/// Récepteur des lignes d'une session POP3. `Debug` masque la ligne en cours, qui peut porter
/// un mot de passe ou une réponse SASL reçus en partie.
#[derive(Default)]
pub struct Receiver {
    /// Ligne en cours (effacée à sa libération : elle peut porter un mot de passe).
    line: Zeroizing<Vec<u8>>,
    /// Ligne au-delà de sa borne : la suite est sautée jusqu'au LF.
    overflow: bool,
    /// La prochaine ligne est une ligne de l'échange SASL.
    sasl_line: bool,
}

impl std::fmt::Debug for Receiver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Receiver")
            .field(
                "line",
                &format_args!("[REDACTED; {} octets]", self.line.len()),
            )
            .field("overflow", &self.overflow)
            .field("sasl_line", &self.sasl_line)
            .finish()
    }
}

impl Receiver {
    /// Récepteur neuf.
    pub fn new() -> Self {
        Self::default()
    }

    /// La prochaine ligne est une ligne de l'échange SASL (après la continuation `+`).
    pub fn expect_sasl_line(&mut self) {
        self.sasl_line = true;
    }

    /// Vrai si une ligne est commencée (octets reçus sans LF).
    pub fn has_partial_input(&self) -> bool {
        !self.line.is_empty() || self.overflow
    }

    /// Borne de la ligne en cours.
    fn limit(&self) -> usize {
        let auth = self
            .line
            .get(..5)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"AUTH "));
        if self.sasl_line || auth {
            MAX_SASL_LINE_BYTES
        } else {
            MAX_LINE_BYTES
        }
    }

    /// Lit `input` jusqu'à la fin d'une ligne ; rend les octets consommés et l'élément complet
    /// s'il y en a un. Une ligne vide est ignorée.
    pub fn ingest(&mut self, input: &[u8]) -> Ingested {
        let (piece, complete) = match memchr(b'\n', input) {
            Some(end) => (&input[..=end], true),
            None => (input, false),
        };
        let consumed = piece.len();
        if !self.overflow {
            self.line.extend_from_slice(piece);
            if self.line.len() > self.limit() {
                self.line.clear();
                self.overflow = true;
            }
        }
        if !complete {
            return Ingested {
                consumed,
                item: None,
            };
        }
        let sasl = std::mem::take(&mut self.sasl_line);
        if std::mem::take(&mut self.overflow) {
            return Ingested {
                consumed,
                item: Some(Err(RequestError::LineTooLong)),
            };
        }
        let line = std::mem::take(&mut self.line);
        let item = match line.strip_suffix(b"\r\n") {
            None => Some(Err(RequestError::BareLineFeed)),
            Some(text) if text.iter().any(|&byte| byte == b'\r' || byte == 0) => {
                Some(Err(RequestError::InvalidCharacter))
            }
            Some(text) if sasl => Some(Ok(Received::SaslLine(SaslData::new(text.to_vec())))),
            Some([]) => None,
            Some(text) => Some(parse_command(text).map(Received::Command)),
        };
        Ingested { consumed, item }
    }
}

/// Séparateur d'arguments (RFC 1939 §3 : un espace ; tabulations et espaces répétés tolérés,
/// comme Stalwart).
fn is_separator(byte: u8) -> bool {
    byte == b' ' || byte == b'\t'
}

/// Arguments d'une ligne, séparés par des espaces.
fn arguments(rest: &[u8]) -> Vec<&[u8]> {
    rest.split(|&byte| is_separator(byte))
        .filter(|argument| !argument.is_empty())
        .collect()
}

/// Numéro : chiffres seuls, entre `min` et 4 294 967 295.
fn number(argument: &[u8], min: u32) -> Result<u32, RequestError> {
    if argument.is_empty() || argument.len() > 10 || !argument.iter().all(u8::is_ascii_digit) {
        return Err(RequestError::InvalidNumber);
    }
    let value = argument
        .iter()
        .fold(0u64, |value, &digit| value * 10 + u64::from(digit - b'0'));
    u32::try_from(value)
        .ok()
        .filter(|value| *value >= min)
        .ok_or(RequestError::InvalidNumber)
}

/// Aucun argument, un seul, ou deux au plus.
fn exactly<'a>(args: &[&'a [u8]], count: usize) -> Result<Vec<&'a [u8]>, RequestError> {
    match args.len() {
        n if n < count => Err(RequestError::MissingArgument),
        n if n > count => Err(RequestError::TooManyArguments),
        _ => Ok(args.to_vec()),
    }
}

/// Numéro facultatif (`LIST`, `UIDL`).
fn optional_number(args: &[&[u8]]) -> Result<Option<u32>, RequestError> {
    match args {
        [] => Ok(None),
        [msg] => number(msg, 1).map(Some),
        _ => Err(RequestError::TooManyArguments),
    }
}

/// Commande d'une ligne complète, sans CRLF.
fn parse_command(line: &[u8]) -> Result<Command, RequestError> {
    let split = line
        .iter()
        .position(|&byte| is_separator(byte))
        .unwrap_or(line.len());
    let (keyword, rest) = line.split_at(split);
    let mut name = [0u8; 4];
    if !(3..=4).contains(&keyword.len()) {
        return Err(RequestError::UnknownCommand);
    }
    for (slot, byte) in name.iter_mut().zip(keyword) {
        *slot = byte.to_ascii_uppercase();
    }
    let args = arguments(rest);
    match &name[..keyword.len()] {
        b"USER" => {
            let [name] = exactly(&args, 1)?[..] else {
                return Err(RequestError::MissingArgument);
            };
            if name.len() > MAX_ARGUMENT_BYTES {
                return Err(RequestError::InvalidArgument);
            }
            let name =
                String::from_utf8(name.to_vec()).map_err(|_| RequestError::InvalidArgument)?;
            Ok(Command::User { name })
        }
        b"PASS" => {
            // Tout le reste de la ligne après le premier séparateur (RFC 1939 §7)
            let password = rest.get(1..).unwrap_or_default();
            if password.is_empty() {
                return Err(RequestError::MissingArgument);
            }
            if password.len() > MAX_ARGUMENT_BYTES {
                return Err(RequestError::InvalidArgument);
            }
            Ok(Command::Pass {
                password: Password::new(password.to_vec()),
            })
        }
        b"AUTH" => match args[..] {
            [] => Err(RequestError::MissingArgument),
            [mechanism, ..] if mechanism.len() > MAX_MECHANISM_BYTES => {
                Err(RequestError::InvalidArgument)
            }
            [mechanism] => Ok(Command::Auth {
                mechanism: Mechanism::parse(mechanism),
                initial_response: None,
            }),
            [_, initial] if initial.len() > MAX_SASL_ELEMENT_BYTES => {
                Err(RequestError::InvalidArgument)
            }
            [mechanism, initial] => Ok(Command::Auth {
                mechanism: Mechanism::parse(mechanism),
                initial_response: Some(SaslData::new(initial.to_vec())),
            }),
            _ => Err(RequestError::TooManyArguments),
        },
        b"QUIT" => exactly(&args, 0).map(|_| Command::Quit),
        b"STAT" => exactly(&args, 0).map(|_| Command::Stat),
        b"NOOP" => exactly(&args, 0).map(|_| Command::Noop),
        b"RSET" => exactly(&args, 0).map(|_| Command::Rset),
        b"CAPA" => exactly(&args, 0).map(|_| Command::Capa),
        b"STLS" => exactly(&args, 0).map(|_| Command::Stls),
        b"UTF8" => exactly(&args, 0).map(|_| Command::Utf8),
        b"LIST" => optional_number(&args).map(|msg| Command::List { msg }),
        b"UIDL" => optional_number(&args).map(|msg| Command::Uidl { msg }),
        b"RETR" => {
            let [msg] = exactly(&args, 1)?[..] else {
                return Err(RequestError::MissingArgument);
            };
            Ok(Command::Retr {
                msg: number(msg, 1)?,
            })
        }
        b"DELE" => {
            let [msg] = exactly(&args, 1)?[..] else {
                return Err(RequestError::MissingArgument);
            };
            Ok(Command::Dele {
                msg: number(msg, 1)?,
            })
        }
        b"TOP" => {
            let [msg, lines] = exactly(&args, 2)?[..] else {
                return Err(RequestError::MissingArgument);
            };
            Ok(Command::Top {
                msg: number(msg, 1)?,
                lines: number(lines, 0)?,
            })
        }
        _ => Err(RequestError::UnknownCommand),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn debug_hides_a_partially_received_password_or_sasl_line() {
        let mut receiver = Receiver::new();
        let ingested = receiver.ingest(b"PASS secret-du-compte");
        assert!(ingested.item.is_none());
        let shown = format!("{receiver:?}");
        assert!(
            !shown.contains("secret") && !shown.contains("115"),
            "{shown}"
        );
        assert!(shown.contains("[REDACTED"), "{shown}");
        let mut sasl = Receiver::new();
        sasl.expect_sasl_line();
        sasl.ingest(b"AGFsaWNlAHNlY3JldA");
        let shown = format!("{sasl:?}");
        assert!(
            !shown.contains("AGFsaWNl") && !shown.contains("65, 71"),
            "{shown}"
        );
    }

    fn one(input: &[u8]) -> Result<Received, RequestError> {
        let mut receiver = Receiver::new();
        let ingested = receiver.ingest(input);
        assert_eq!(ingested.consumed, input.len());
        ingested.item.expect("élément")
    }

    fn command(input: &str) -> Result<Command, RequestError> {
        match one(input.as_bytes())? {
            Received::Command(command) => Ok(command),
            Received::SaslLine(_) => panic!("ligne SASL inattendue"),
        }
    }

    #[test]
    fn each_command_is_read() {
        assert_eq!(
            command("user jean@alpha.test\r\n"),
            Ok(Command::User {
                name: "jean@alpha.test".into()
            })
        );
        let Ok(Command::Pass { password }) = command("PASS mot de passe  \r\n") else {
            panic!("PASS");
        };
        assert_eq!(password.as_bytes(), b"mot de passe  ");
        assert_eq!(command("STAT\r\n"), Ok(Command::Stat));
        assert_eq!(command("list\r\n"), Ok(Command::List { msg: None }));
        assert_eq!(command("LIST 3\r\n"), Ok(Command::List { msg: Some(3) }));
        assert_eq!(command("UIDL  7 \r\n"), Ok(Command::Uidl { msg: Some(7) }));
        assert_eq!(command("RETR 1\r\n"), Ok(Command::Retr { msg: 1 }));
        assert_eq!(
            command("DELE 4294967295\r\n"),
            Ok(Command::Dele { msg: u32::MAX })
        );
        assert_eq!(
            command("TOP 2 0\r\n"),
            Ok(Command::Top { msg: 2, lines: 0 })
        );
        assert_eq!(command("noop\r\n"), Ok(Command::Noop));
        assert_eq!(command("RSET\r\n"), Ok(Command::Rset));
        assert_eq!(command("QUIT\r\n"), Ok(Command::Quit));
        assert_eq!(command("CAPA\r\n"), Ok(Command::Capa));
        assert_eq!(command("STLS\r\n"), Ok(Command::Stls));
        assert_eq!(command("utf8\r\n"), Ok(Command::Utf8));
        assert_eq!(
            command("AUTH PLAIN\r\n"),
            Ok(Command::Auth {
                mechanism: Mechanism::Plain,
                initial_response: None
            })
        );
        let Ok(Command::Auth {
            mechanism: Mechanism::Unsupported,
            initial_response: Some(initial),
        }) = command("AUTH CRAM-MD5 =\r\n")
        else {
            panic!("AUTH");
        };
        assert_eq!(initial.as_bytes(), b"=");
    }

    #[test]
    fn bad_lines_are_refused_without_echo() {
        assert_eq!(
            command("APOP jean abc\r\n"),
            Err(RequestError::UnknownCommand)
        );
        assert_eq!(command("XY\r\n"), Err(RequestError::UnknownCommand));
        assert_eq!(command("RETRX 1\r\n"), Err(RequestError::UnknownCommand));
        assert_eq!(command("RETR\r\n"), Err(RequestError::MissingArgument));
        assert_eq!(command("RETR 0\r\n"), Err(RequestError::InvalidNumber));
        assert_eq!(command("RETR -1\r\n"), Err(RequestError::InvalidNumber));
        assert_eq!(
            command("RETR 4294967296\r\n"),
            Err(RequestError::InvalidNumber)
        );
        assert_eq!(
            command("RETR 00000000001\r\n"),
            Err(RequestError::InvalidNumber)
        );
        assert_eq!(command("RETR 1 2\r\n"), Err(RequestError::TooManyArguments));
        assert_eq!(command("TOP 1\r\n"), Err(RequestError::MissingArgument));
        assert_eq!(command("STAT 1\r\n"), Err(RequestError::TooManyArguments));
        assert_eq!(command("USER\r\n"), Err(RequestError::MissingArgument));
        assert_eq!(command("USER a b\r\n"), Err(RequestError::TooManyArguments));
        assert_eq!(command("PASS\r\n"), Err(RequestError::MissingArgument));
        assert_eq!(command("PASS \r\n"), Err(RequestError::MissingArgument));
        assert_eq!(command("AUTH\r\n"), Err(RequestError::MissingArgument));
        assert_eq!(
            command("AUTH A B C\r\n"),
            Err(RequestError::TooManyArguments)
        );
        assert_eq!(one(b"USER \xff\r\n"), Err(RequestError::InvalidArgument));
        assert_eq!(one(b"NOOP\n"), Err(RequestError::BareLineFeed));
        assert_eq!(one(b"NO\rOP\r\n"), Err(RequestError::InvalidCharacter));
        assert_eq!(one(b"USER a\0b\r\n"), Err(RequestError::InvalidCharacter));
        for error in [
            RequestError::UnknownCommand,
            RequestError::LineTooLong,
            RequestError::InvalidNumber,
        ] {
            assert!(error.message().is_ascii() && !error.message().is_empty());
        }
    }

    #[test]
    fn lines_are_bounded_and_skipped_to_their_end() {
        let mut receiver = Receiver::new();
        let long = format!("USER {}\r\nNOOP\r\n", "a".repeat(600));
        let first = receiver.ingest(long.as_bytes());
        assert_eq!(first.item, Some(Err(RequestError::LineTooLong)));
        let second = receiver.ingest(&long.as_bytes()[first.consumed..]);
        assert_eq!(second.item, Some(Ok(Received::Command(Command::Noop))));
        // Par morceaux : même résultat, le reste de la ligne sauté
        let mut receiver = Receiver::new();
        for chunk in long.as_bytes()[..first.consumed - 2].chunks(100) {
            assert!(receiver.ingest(chunk).item.is_none());
            assert!(receiver.has_partial_input());
        }
        assert_eq!(
            receiver.ingest(b"\r\n").item,
            Some(Err(RequestError::LineTooLong))
        );
        assert!(!receiver.has_partial_input());
        // AUTH et ligne SASL : plus longues
        let initial = "A".repeat(1_000);
        let auth = format!("AUTH PLAIN {initial}\r\n");
        assert!(matches!(
            one(auth.as_bytes()),
            Ok(Received::Command(Command::Auth { .. }))
        ));
        let mut receiver = Receiver::new();
        receiver.expect_sasl_line();
        let line = format!("{initial}\r\n");
        let Some(Ok(Received::SaslLine(data))) = receiver.ingest(line.as_bytes()).item else {
            panic!("ligne SASL");
        };
        assert_eq!(data.as_bytes(), initial.as_bytes());
        // Puis de nouveau des commandes
        assert_eq!(
            receiver.ingest(b"QUIT\r\n").item,
            Some(Ok(Received::Command(Command::Quit)))
        );
        let too_long = format!("{}\r\n", "A".repeat(MAX_SASL_LINE_BYTES));
        let mut receiver = Receiver::new();
        receiver.expect_sasl_line();
        assert_eq!(
            receiver.ingest(too_long.as_bytes()).item,
            Some(Err(RequestError::LineTooLong))
        );
    }

    #[test]
    fn empty_lines_are_ignored_and_input_is_kept_for_the_caller() {
        let mut receiver = Receiver::new();
        let input = b"\r\nSTAT\r\nQUIT\r\n";
        let first = receiver.ingest(input);
        assert_eq!((first.consumed, first.item), (2, None));
        let second = receiver.ingest(&input[2..]);
        assert_eq!(second.consumed, 6);
        assert_eq!(second.item, Some(Ok(Received::Command(Command::Stat))));
    }
}
