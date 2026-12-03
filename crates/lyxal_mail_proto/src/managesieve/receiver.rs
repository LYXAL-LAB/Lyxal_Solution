/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10d) : écrit sur le modèle du récepteur de Stalwart
// `imap-proto` (`src/receiver.rs`, commit 3adead9), que le ManageSieve de Stalwart réemploie
// sans étiquette (`State::Command`). Changements : récepteur propre au protocole (aucune
// étiquette, aucun signe propre à `FETCH`) ; littéraux du client `{n+}` seulement (RFC 5804 §4 :
// `literal-c2s`) ; un littéral synchronisant `{n}` ferme la connexion (Stalwart y répondait
// « OK Ready for n bytes », hors de la grammaire) ; après l'authentification, chaque littéral
// est remis à la décision de la session (`Received::Literal`, `accept_literal`,
// `discard_literal` : un littéral refusé est lu sans être gardé, puis la commande est refusée,
// plan du lot 10, §4.6) ; avant l'authentification, commande de 4 Kio au plus, littéraux
// compris, un littéral plus grand ferme la connexion (comme Stalwart) ; lignes de 8 Kio ;
// quatre arguments au plus ; une erreur saute le reste de la ligne (littéraux annoncés
// compris) au lieu de relire la suite comme une commande ; octet nul refusé hors littéral ; CR
// et LF refusés dans une chaîne entre guillemets ; ligne de réponse SASL lue à la demande de la
// session (`expect_sasl_response`) au lieu de réécrire l'état de l'automate ; tampons effacés ;
// messages d'erreur fixes sans recopie de l'entrée.

//! Récepteur des commandes ManageSieve : découpe les octets reçus en nom de commande et
//! arguments (atomes, chaînes entre guillemets, littéraux), sous les bornes du plan du lot 10
//! (§4.6). Une commande à la fois : les octets qui suivent une commande complète restent à
//! l'appelant ([`Ingested::consumed`]). Le résultat ne dépend pas du découpage de l'entrée.

use std::fmt;

use zeroize::{Zeroize as _, Zeroizing};

use super::response::ResponseCode;
use super::{Command, MAX_ARGUMENTS, MAX_LINE_BYTES, UNAUTHENTICATED_COMMAND_BYTES};
use crate::sasl::SaslData;

/// Longueur maximale d'un nom de commande (`UNAUTHENTICATE` : 14).
const COMMAND_MAX_LEN: usize = 15;
/// Chiffres d'une taille de littéral (4 294 967 295 au plus).
const LITERAL_MAX_DIGITS: u8 = 10;

/// Forme d'un argument reçu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgumentKind {
    /// Atome (mot sans guillemets : nom de mécanisme, nombre).
    Atom,
    /// Chaîne entre guillemets, échappements retirés.
    Quoted,
    /// Littéral `{n+}`.
    Literal,
}

/// Argument d'une commande. Ses octets sont effacés à sa libération (réponse SASL initiale).
#[derive(Clone, PartialEq, Eq)]
pub struct Argument {
    kind: ArgumentKind,
    bytes: Zeroizing<Vec<u8>>,
}

impl fmt::Debug for Argument {
    /// Longueur seule : un argument peut porter un mot de passe (réponse SASL initiale).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}({} octets)", self.kind, self.bytes.len())
    }
}

impl Argument {
    /// Forme de l'argument.
    pub fn kind(&self) -> ArgumentKind {
        self.kind
    }

    /// Vrai pour une chaîne (entre guillemets ou littéral), forme exigée des noms et des
    /// scripts (RFC 5804 §4).
    pub fn is_string(&self) -> bool {
        self.kind != ArgumentKind::Atom
    }

    /// Octets reçus.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Octets reçus, pris (sans copie).
    pub fn into_bytes(mut self) -> Vec<u8> {
        std::mem::take(&mut *self.bytes)
    }

    /// Octets reçus, pris dans un tampon effacé à sa libération (réponse SASL).
    pub fn into_secret(self) -> SaslData {
        SaslData::new(self.into_bytes())
    }
}

/// Commande reçue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// Commande.
    pub command: Command,
    /// Arguments, dans l'ordre ([`MAX_ARGUMENTS`] au plus).
    pub arguments: Vec<Argument>,
}

/// Élément rendu par [`Receiver::ingest`].
#[derive(Debug, PartialEq, Eq)]
pub enum Received {
    /// Commande complète.
    Request(Request),
    /// Littéral de `size` octets annoncé dans une session authentifiée : la session le garde
    /// ([`Receiver::accept_literal`], après avoir réservé sa mémoire) ou le refuse
    /// ([`Receiver::discard_literal`] : lu sans être gardé, puis la commande est refusée par
    /// [`ReceiveFailure::LiteralTooBig`]). Rendu à nouveau, sans rien consommer, tant que la
    /// session n'a pas décidé.
    Literal {
        /// Taille annoncée.
        size: u32,
    },
    /// Réponse d'un échange SASL attendue par [`Receiver::expect_sasl_response`] : une chaîne
    /// seule sur sa ligne, dans un tampon effacé à sa libération.
    SaslResponse(SaslData),
}

/// Résultat d'un appel à [`Receiver::ingest`].
#[derive(Debug, PartialEq, Eq)]
pub struct Ingested {
    /// Octets de l'entrée consommés ; le reste appartient à l'étape suivante.
    pub consumed: usize,
    /// Élément complet ou refus ; `None` si toute l'entrée a été consommée sans le terminer.
    pub item: Option<Result<Received, ReceiveError>>,
}

/// Cause d'un refus de lecture. Le texte de la réponse est fixe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ReceiveFailure {
    /// Nom de commande mal formé ou trop long.
    #[error("nom de commande ManageSieve invalide")]
    InvalidCommandName,
    /// Commande inconnue.
    #[error("commande ManageSieve inconnue")]
    UnknownCommand,
    /// Ligne plus longue que sa borne (8 Kio ; 4 Kio avant l'authentification).
    #[error("ligne de commande ManageSieve trop longue")]
    LineTooLong,
    /// Plus de [`MAX_ARGUMENTS`] arguments.
    #[error("trop d'arguments")]
    TooManyArguments,
    /// Littéral refusé par la session (lu sans être gardé).
    #[error("littéral trop grand")]
    LiteralTooBig,
    /// Littéral au-delà de la commande permise avant l'authentification : connexion fermée.
    #[error("littéral trop grand avant l'authentification")]
    UnauthenticatedLiteralTooBig,
    /// Littéral synchronisant `{n}` (hors de la grammaire de la RFC 5804) : connexion fermée.
    #[error("littéral synchronisant refusé")]
    SynchronizingLiteral,
    /// `{` sans nombre.
    #[error("annonce de littéral mal formée")]
    InvalidLiteral,
    /// Taille de littéral illisible ou suivie d'autre chose que CRLF : connexion fermée (on ne
    /// sait plus où reprendre).
    #[error("littéral illisible")]
    UnreadableLiteral,
    /// Chaîne entre guillemets non terminée sur sa ligne, ou CR dans la chaîne.
    #[error("chaîne ManageSieve non terminée")]
    UnterminatedQuoted,
    /// Octet nul hors littéral.
    #[error("octet nul dans une commande ManageSieve")]
    NulByte,
    /// Réponse SASL qui n'est pas une chaîne seule.
    #[error("réponse SASL mal formée")]
    InvalidSaslResponse,
    /// Récepteur fermé après une erreur qui ferme la connexion.
    #[error("récepteur ManageSieve fermé")]
    Closed,
}

impl ReceiveFailure {
    /// Vrai si la connexion doit être fermée (`BYE`).
    pub fn is_fatal(self) -> bool {
        matches!(
            self,
            Self::UnauthenticatedLiteralTooBig
                | Self::SynchronizingLiteral
                | Self::UnreadableLiteral
                | Self::Closed
        )
    }

    /// Texte de la réponse (fixe, en anglais comme le protocole).
    pub fn text(self) -> &'static str {
        match self {
            Self::InvalidCommandName => "Invalid command name.",
            Self::UnknownCommand => "Unrecognized command.",
            Self::LineTooLong => "Command line too long.",
            Self::TooManyArguments => "Too many arguments.",
            Self::LiteralTooBig => "Literal exceeds the maximum script size.",
            Self::UnauthenticatedLiteralTooBig => {
                "Literal exceeds the maximum size allowed before authentication."
            }
            Self::SynchronizingLiteral => "Synchronizing literals are not supported, use {n+}.",
            Self::InvalidLiteral => "Invalid literal.",
            Self::UnreadableLiteral => "Unreadable literal.",
            Self::UnterminatedQuoted => "Unterminated quoted string.",
            Self::NulByte => "NUL byte not allowed.",
            Self::InvalidSaslResponse => "Invalid SASL response.",
            Self::Closed => "Connection closing.",
        }
    }

    /// Code de la réponse.
    pub fn code(self) -> Option<ResponseCode> {
        match self {
            Self::LiteralTooBig => Some(ResponseCode::QuotaMaxSize),
            _ => None,
        }
    }
}

/// Refus de lecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("{reason}")]
pub struct ReceiveError {
    /// Cause.
    pub reason: ReceiveFailure,
}

impl ReceiveError {
    /// Vrai si la connexion doit être fermée (`BYE` au lieu de `NO`).
    pub fn is_fatal(&self) -> bool {
        self.reason.is_fatal()
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum State {
    /// Avant une commande : blancs et lignes vides ignorés.
    Start,
    Name,
    Arguments,
    Atom,
    Quoted {
        escaped: bool,
    },
    LiteralSize {
        digits: u8,
        value: u64,
    },
    LiteralPlus {
        size: u32,
    },
    LiteralEnd {
        size: u32,
        cr: bool,
    },
    LiteralWait {
        size: u32,
    },
    LiteralData {
        remaining: u32,
        keep: bool,
    },
    Closed,
}

/// Récepteur des commandes d'une session.
///
/// Mémoire bornée : une ligne au plus [`MAX_LINE_BYTES`] octets (littéraux exclus), une
/// commande au plus [`UNAUTHENTICATED_COMMAND_BYTES`] octets avant l'authentification
/// (littéraux compris), [`MAX_ARGUMENTS`] arguments ; après l'authentification, chaque
/// littéral est accepté ou refusé par la session. Au-delà d'une borne, la commande est refusée
/// et le reste de sa ligne consommé sans être gardé, de sorte que la session reste
/// synchronisée ; seuls un littéral illisible, synchronisant, ou trop grand avant
/// l'authentification ferment la connexion.
pub struct Receiver {
    state: State,
    authenticated: bool,
    /// La ligne en cours est une réponse SASL.
    sasl: bool,
    name: Vec<u8>,
    command: Option<Command>,
    buf: Zeroizing<Vec<u8>>,
    arguments: Vec<Argument>,
    /// Octets de la ligne, littéraux exclus.
    line_bytes: usize,
    /// Octets des littéraux de la commande.
    literal_bytes: usize,
    /// Refus de la commande en cours : le reste de la ligne est sauté.
    failure: Option<ReceiveFailure>,
}

impl fmt::Debug for Receiver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Receiver")
            .field("state", &self.state)
            .field("authenticated", &self.authenticated)
            .field("sasl", &self.sasl)
            .finish_non_exhaustive()
    }
}

impl Default for Receiver {
    fn default() -> Self {
        Self::new()
    }
}

impl Receiver {
    /// Récepteur d'une session neuve (avant l'authentification).
    pub fn new() -> Self {
        Self {
            state: State::Start,
            authenticated: false,
            sasl: false,
            name: Vec::new(),
            command: None,
            buf: Zeroizing::new(Vec::new()),
            arguments: Vec::new(),
            line_bytes: 0,
            literal_bytes: 0,
            failure: None,
        }
    }

    /// Passe aux bornes d'une session authentifiée (ou en revient : `UNAUTHENTICATE`).
    pub fn set_authenticated(&mut self, authenticated: bool) {
        self.authenticated = authenticated;
    }

    /// La prochaine ligne est la réponse du client à un défi SASL : une chaîne seule
    /// ([`Received::SaslResponse`]). Sans effet hors d'un début de commande.
    pub fn expect_sasl_response(&mut self) {
        if self.state == State::Start {
            self.sasl = true;
            self.state = State::Arguments;
        }
    }

    /// Vrai si une commande, un littéral ou une réponse SASL est commencé. Après `STARTTLS`
    /// accepté, la session vérifie qu'il n'y a ni commande commencée ni octet restant (entrée
    /// lue d'avance refusée, lot 3).
    pub fn has_partial_input(&self) -> bool {
        self.state != State::Start || !self.buf.is_empty()
    }

    /// La session garde le littéral annoncé (mémoire réservée). Sans effet si aucun littéral
    /// n'attend.
    pub fn accept_literal(&mut self) {
        if let State::LiteralWait { size } = self.state {
            self.buf.zeroize();
            self.buf.reserve(size as usize);
            self.literal_bytes = self.literal_bytes.saturating_add(size as usize);
            self.state = State::LiteralData {
                remaining: size,
                keep: true,
            };
        }
    }

    /// La session refuse le littéral annoncé : ses octets sont lus sans être gardés, puis la
    /// commande est refusée ([`ReceiveFailure::LiteralTooBig`]). Sans effet si aucun littéral
    /// n'attend.
    pub fn discard_literal(&mut self) {
        if let State::LiteralWait { size } = self.state {
            self.fail(ReceiveFailure::LiteralTooBig);
            self.state = State::LiteralData {
                remaining: size,
                keep: false,
            };
        }
    }

    /// Consomme `input` jusqu'à la fin de la première commande (ou réponse SASL) au plus.
    pub fn ingest(&mut self, input: &[u8]) -> Ingested {
        let mut rest = input;
        let item = self.run(&mut rest);
        Ingested {
            consumed: input.len() - rest.len(),
            item,
        }
    }

    fn reset(&mut self) {
        self.state = State::Start;
        self.sasl = false;
        self.name.clear();
        self.command = None;
        self.buf.zeroize();
        self.buf.clear();
        self.arguments.clear();
        self.line_bytes = 0;
        self.literal_bytes = 0;
        self.failure = None;
    }

    /// Refuse la commande en cours (le premier refus l'emporte) ; la suite de la ligne est
    /// sautée.
    fn fail(&mut self, failure: ReceiveFailure) {
        if self.failure.is_none() {
            self.failure = Some(failure);
            self.buf.zeroize();
            self.buf.clear();
            self.arguments.clear();
        }
    }

    /// Refus qui ferme la connexion.
    fn fatal(&mut self, failure: ReceiveFailure) -> Option<Result<Received, ReceiveError>> {
        self.reset();
        self.state = State::Closed;
        Some(Err(ReceiveError { reason: failure }))
    }

    fn keeping(&self) -> bool {
        self.failure.is_none()
    }

    /// Borne de la ligne en cours.
    fn line_limit(&self) -> usize {
        if self.authenticated {
            MAX_LINE_BYTES
        } else {
            UNAUTHENTICATED_COMMAND_BYTES.saturating_sub(self.literal_bytes)
        }
    }

    /// Compte un octet de la ligne ; au-delà de la borne, la commande est refusée.
    fn count(&mut self) {
        self.line_bytes = self.line_bytes.saturating_add(1);
        if self.line_bytes > self.line_limit() {
            self.fail(ReceiveFailure::LineTooLong);
        }
    }

    /// Argument en cours poussé.
    fn push(&mut self, kind: ArgumentKind) {
        if !self.keeping() {
            return;
        }
        if self.arguments.len() >= MAX_ARGUMENTS {
            self.fail(ReceiveFailure::TooManyArguments);
            return;
        }
        let bytes = Zeroizing::new(std::mem::take(&mut *self.buf));
        self.arguments.push(Argument { kind, bytes });
    }

    /// Fin de ligne : commande, réponse SASL ou refus.
    fn end_line(&mut self) -> Option<Result<Received, ReceiveError>> {
        let item = if let Some(reason) = self.failure {
            Err(ReceiveError { reason })
        } else if self.sasl {
            match self.arguments.pop() {
                Some(argument) if self.arguments.is_empty() && argument.is_string() => {
                    Ok(Received::SaslResponse(argument.into_secret()))
                }
                _ => Err(ReceiveError {
                    reason: ReceiveFailure::InvalidSaslResponse,
                }),
            }
        } else {
            match self.command {
                Some(command) => Ok(Received::Request(Request {
                    command,
                    arguments: std::mem::take(&mut self.arguments),
                })),
                None => Err(ReceiveError {
                    reason: ReceiveFailure::InvalidCommandName,
                }),
            }
        };
        self.reset();
        Some(item)
    }

    /// Nom de commande lu : commande connue, sinon refus.
    fn resolve_name(&mut self) {
        if self.keeping() {
            match Command::parse(&self.name) {
                Some(command) => self.command = Some(command),
                None => self.fail(ReceiveFailure::UnknownCommand),
            }
        }
        self.name.clear();
    }

    fn run(&mut self, bytes: &mut &[u8]) -> Option<Result<Received, ReceiveError>> {
        loop {
            match self.state {
                State::Closed => {
                    return Some(Err(ReceiveError {
                        reason: ReceiveFailure::Closed,
                    }));
                }
                State::LiteralWait { size } => return Some(Ok(Received::Literal { size })),
                State::LiteralData { remaining, keep } => {
                    if remaining == 0 {
                        if keep {
                            self.push(ArgumentKind::Literal);
                        }
                        self.state = State::Arguments;
                        continue;
                    }
                    if bytes.is_empty() {
                        return None;
                    }
                    let take = bytes.len().min(remaining as usize);
                    if keep && self.keeping() {
                        self.buf.extend_from_slice(&bytes[..take]);
                    }
                    *bytes = &bytes[take..];
                    self.state = State::LiteralData {
                        // `take` ≤ `remaining`, qui tient sur 32 bits
                        remaining: remaining - u32::try_from(take).unwrap_or(remaining),
                        keep,
                    };
                    continue;
                }
                _ => {}
            }
            let (&ch, rest) = bytes.split_first()?;
            *bytes = rest;
            if let Some(item) = self.byte(ch) {
                return Some(item);
            }
        }
    }

    fn byte(&mut self, ch: u8) -> Option<Result<Received, ReceiveError>> {
        match self.state {
            State::Start => match ch {
                b' ' | b'\t' | b'\r' | b'\n' => None,
                _ => {
                    self.state = State::Name;
                    self.name_byte(ch)
                }
            },
            State::Name => self.name_byte(ch),
            State::Arguments => self.argument_byte(ch),
            State::Atom => self.atom_byte(ch),
            State::Quoted { escaped } => self.quoted_byte(ch, escaped),
            State::LiteralSize { digits, value } => self.literal_size_byte(ch, digits, value),
            State::LiteralPlus { size } => self.literal_plus_byte(ch, size),
            State::LiteralEnd { size, cr } => self.literal_end_byte(ch, size, cr),
            State::LiteralWait { .. } | State::LiteralData { .. } | State::Closed => None,
        }
    }

    fn name_byte(&mut self, ch: u8) -> Option<Result<Received, ReceiveError>> {
        self.count();
        match ch {
            b'\n' => {
                self.resolve_name();
                self.end_line()
            }
            b' ' | b'\t' | b'\r' => {
                self.resolve_name();
                self.state = State::Arguments;
                None
            }
            b'A'..=b'Z' | b'a'..=b'z' => {
                if self.name.len() >= COMMAND_MAX_LEN {
                    self.fail(ReceiveFailure::InvalidCommandName);
                    self.state = State::Atom;
                } else {
                    self.name.push(ch.to_ascii_uppercase());
                }
                None
            }
            0 => {
                self.fail(ReceiveFailure::NulByte);
                self.state = State::Atom;
                None
            }
            _ => {
                self.fail(ReceiveFailure::InvalidCommandName);
                self.state = State::Atom;
                None
            }
        }
    }

    fn argument_byte(&mut self, ch: u8) -> Option<Result<Received, ReceiveError>> {
        self.count();
        match ch {
            b'\n' => return self.end_line(),
            b' ' | b'\t' | b'\r' => {}
            b'"' => self.state = State::Quoted { escaped: false },
            b'{' => {
                self.state = State::LiteralSize {
                    digits: 0,
                    value: 0,
                }
            }
            0 => {
                self.fail(ReceiveFailure::NulByte);
                self.state = State::Atom;
            }
            _ => {
                if self.keeping() {
                    self.buf.push(ch);
                }
                self.state = State::Atom;
            }
        }
        None
    }

    fn atom_byte(&mut self, ch: u8) -> Option<Result<Received, ReceiveError>> {
        self.count();
        match ch {
            b'\n' => {
                self.push(ArgumentKind::Atom);
                self.end_line()
            }
            b' ' | b'\t' | b'\r' => {
                self.push(ArgumentKind::Atom);
                self.state = State::Arguments;
                None
            }
            0 => {
                self.fail(ReceiveFailure::NulByte);
                None
            }
            _ => {
                if self.keeping() {
                    self.buf.push(ch);
                }
                None
            }
        }
    }

    fn quoted_byte(&mut self, ch: u8, escaped: bool) -> Option<Result<Received, ReceiveError>> {
        self.count();
        match ch {
            b'\n' => {
                self.fail(ReceiveFailure::UnterminatedQuoted);
                return self.end_line();
            }
            b'\r' => self.fail(ReceiveFailure::UnterminatedQuoted),
            0 => self.fail(ReceiveFailure::NulByte),
            b'\\' if !escaped => {
                self.state = State::Quoted { escaped: true };
                return None;
            }
            b'"' if !escaped => {
                self.push(ArgumentKind::Quoted);
                self.state = State::Arguments;
                return None;
            }
            _ => {
                if self.keeping() {
                    self.buf.push(ch);
                }
            }
        }
        self.state = State::Quoted { escaped: false };
        None
    }

    fn literal_size_byte(
        &mut self,
        ch: u8,
        digits: u8,
        value: u64,
    ) -> Option<Result<Received, ReceiveError>> {
        self.count();
        match ch {
            b'0'..=b'9' => {
                if digits >= LITERAL_MAX_DIGITS {
                    return self.fatal(ReceiveFailure::UnreadableLiteral);
                }
                self.state = State::LiteralSize {
                    digits: digits + 1,
                    value: value * 10 + u64::from(ch - b'0'),
                };
                None
            }
            _ if digits == 0 => {
                // `{` sans nombre : mot ordinaire refusé, sauté jusqu'à la fin de la ligne
                self.fail(ReceiveFailure::InvalidLiteral);
                self.state = State::Atom;
                if ch == b'\n' {
                    return self.end_line();
                }
                None
            }
            b'+' => match u32::try_from(value) {
                Ok(size) => {
                    self.state = State::LiteralPlus { size };
                    None
                }
                Err(_) => self.fatal(ReceiveFailure::UnreadableLiteral),
            },
            b'}' => self.fatal(ReceiveFailure::SynchronizingLiteral),
            _ => self.fatal(ReceiveFailure::UnreadableLiteral),
        }
    }

    fn literal_plus_byte(&mut self, ch: u8, size: u32) -> Option<Result<Received, ReceiveError>> {
        self.count();
        if ch == b'}' {
            self.state = State::LiteralEnd { size, cr: false };
            None
        } else {
            self.fatal(ReceiveFailure::UnreadableLiteral)
        }
    }

    fn literal_end_byte(
        &mut self,
        ch: u8,
        size: u32,
        cr: bool,
    ) -> Option<Result<Received, ReceiveError>> {
        self.count();
        match ch {
            b'\r' if !cr => {
                self.state = State::LiteralEnd { size, cr: true };
                None
            }
            b'\n' => self.announce_literal(size),
            _ => self.fatal(ReceiveFailure::UnreadableLiteral),
        }
    }

    /// Littéral annoncé (`{n+}` CRLF lus) : sauté si la commande est déjà refusée ; avant
    /// l'authentification, gardé s'il tient dans la commande permise, sinon fermeture ; après,
    /// remis à la décision de la session.
    fn announce_literal(&mut self, size: u32) -> Option<Result<Received, ReceiveError>> {
        if self.keeping() && self.arguments.len() >= MAX_ARGUMENTS {
            self.fail(ReceiveFailure::TooManyArguments);
        }
        if !self.keeping() {
            self.state = State::LiteralData {
                remaining: size,
                keep: false,
            };
            return None;
        }
        if self.authenticated {
            self.state = State::LiteralWait { size };
            return None;
        }
        let total = self
            .line_bytes
            .saturating_add(self.literal_bytes)
            .saturating_add(size as usize);
        if total > UNAUTHENTICATED_COMMAND_BYTES {
            return self.fatal(ReceiveFailure::UnauthenticatedLiteralTooBig);
        }
        self.literal_bytes += size as usize;
        self.buf.clear();
        self.state = State::LiteralData {
            remaining: size,
            keep: true,
        };
        None
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// Éléments rendus pour `input` lu par morceaux de `chunk` octets ; un littéral annoncé est
    /// gardé s'il tient dans `keep_up_to` octets.
    fn items(
        receiver: &mut Receiver,
        input: &[u8],
        chunk: usize,
        keep_up_to: u32,
    ) -> Vec<Result<Received, ReceiveError>> {
        let mut out = Vec::new();
        for piece in input.chunks(chunk.max(1)) {
            let mut rest = piece;
            loop {
                let ingested = receiver.ingest(rest);
                rest = &rest[ingested.consumed..];
                match ingested.item {
                    Some(Ok(Received::Literal { size })) => {
                        if size <= keep_up_to {
                            receiver.accept_literal();
                        } else {
                            receiver.discard_literal();
                        }
                    }
                    Some(item) => {
                        let fatal = matches!(&item, Err(error) if error.is_fatal());
                        out.push(item);
                        if fatal {
                            return out;
                        }
                    }
                    None => {}
                }
                if rest.is_empty() {
                    break;
                }
            }
        }
        out
    }

    fn all(input: &[u8], authenticated: bool) -> Vec<Result<Received, ReceiveError>> {
        let mut whole = Receiver::new();
        whole.set_authenticated(authenticated);
        let expected = items(&mut whole, input, input.len(), 64);
        for chunk in [1, 2, 3, 7] {
            let mut receiver = Receiver::new();
            receiver.set_authenticated(authenticated);
            assert_eq!(items(&mut receiver, input, chunk, 64), expected, "{chunk}");
        }
        expected
    }

    fn request(item: &Result<Received, ReceiveError>) -> (&Command, Vec<(ArgumentKind, &[u8])>) {
        match item {
            Ok(Received::Request(request)) => (
                &request.command,
                request
                    .arguments
                    .iter()
                    .map(|a| (a.kind(), a.as_bytes()))
                    .collect(),
            ),
            other => panic!("{other:?}"),
        }
    }

    fn failure(item: &Result<Received, ReceiveError>) -> ReceiveFailure {
        match item {
            Err(error) => error.reason,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn commands_strings_and_literals_are_read() {
        let input = b"capability\r\n\r\nPUTSCRIPT \"my \\\"s\\\\\" {9+}\r\nkeep;\r\n\r\n \r\nHAVESPACE \"a\" 1000\r\nnoop {2+}\r\nt1\r\n";
        let got = all(input, true);
        assert_eq!(got.len(), 4);
        assert_eq!(request(&got[0]), (&Command::Capability, vec![]));
        assert_eq!(
            request(&got[1]),
            (
                &Command::PutScript,
                vec![
                    (ArgumentKind::Quoted, &b"my \"s\\"[..]),
                    (ArgumentKind::Literal, &b"keep;\r\n\r\n"[..])
                ]
            )
        );
        assert_eq!(
            request(&got[2]),
            (
                &Command::HaveSpace,
                vec![
                    (ArgumentKind::Quoted, &b"a"[..]),
                    (ArgumentKind::Atom, &b"1000"[..])
                ]
            )
        );
        assert_eq!(
            request(&got[3]),
            (&Command::Noop, vec![(ArgumentKind::Literal, &b"t1"[..])])
        );
    }

    #[test]
    fn refused_commands_keep_the_session_synchronized() {
        let mut bytes = b"FOO bar\r\nGETSCRIPT \"x\r\nNOOP\r\nSETACTIVE \"a\" \"b\" \"c\" \"d\" \"e\"\r\nPUTSCRIPT \"big\" {100+}\r\n".to_vec();
        bytes.extend(std::iter::repeat_n(b'x', 100));
        bytes.extend_from_slice(b"\r\nLOGOUT\r\nNOOP {x}\r\nCAPABILITY\r\n");
        let got = all(&bytes, true);
        let kinds: Vec<String> = got
            .iter()
            .map(|item| match item {
                Ok(Received::Request(r)) => r.command.name().to_string(),
                Err(e) => format!("{:?}", e.reason),
                other => format!("{other:?}"),
            })
            .collect();
        assert_eq!(
            kinds,
            [
                "UnknownCommand",
                "UnterminatedQuoted",
                "NOOP",
                "TooManyArguments",
                "LiteralTooBig",
                "LOGOUT",
                "InvalidLiteral",
                "CAPABILITY"
            ]
        );
        assert_eq!(
            ReceiveFailure::LiteralTooBig.code(),
            Some(ResponseCode::QuotaMaxSize)
        );
    }

    #[test]
    fn literals_before_authentication_are_bounded() {
        // Littéral qui tient : gardé sans demander à la session
        let got = all(b"AUTHENTICATE \"PLAIN\" {4+}\r\nAGFi\r\n", false);
        assert_eq!(
            request(&got[0]).1,
            vec![
                (ArgumentKind::Quoted, &b"PLAIN"[..]),
                (ArgumentKind::Literal, &b"AGFi"[..])
            ]
        );
        // Trop grand : fermeture
        let got = all(b"PUTSCRIPT \"a\" {5000+}\r\n", false);
        assert_eq!(
            failure(&got[0]),
            ReceiveFailure::UnauthenticatedLiteralTooBig
        );
        assert!(got[0].as_ref().unwrap_err().is_fatal());
        // Ligne trop longue avant l'authentification : refusée, la suite reste lisible
        let mut long = b"NOOP \"".to_vec();
        long.extend(std::iter::repeat_n(b'a', 5000));
        long.extend_from_slice(b"\"\r\nLOGOUT\r\n");
        let got = all(&long, false);
        assert_eq!(failure(&got[0]), ReceiveFailure::LineTooLong);
        assert_eq!(request(&got[1]).0, &Command::Logout);
    }

    #[test]
    fn synchronizing_and_unreadable_literals_close() {
        assert_eq!(
            failure(&all(b"PUTSCRIPT \"a\" {5}\r\nkeep;\r\n", true)[0]),
            ReceiveFailure::SynchronizingLiteral
        );
        assert_eq!(
            failure(&all(b"PUTSCRIPT \"a\" {5+x\r\n", true)[0]),
            ReceiveFailure::UnreadableLiteral
        );
        assert_eq!(
            failure(&all(b"PUTSCRIPT \"a\" {99999999999+}\r\n", true)[0]),
            ReceiveFailure::UnreadableLiteral
        );
        let mut receiver = Receiver::new();
        let got = items(&mut receiver, b"NOOP {1+}x\r\n", 64, 64);
        assert_eq!(failure(&got[0]), ReceiveFailure::UnreadableLiteral);
        assert_eq!(
            receiver.ingest(b"NOOP\r\n").item,
            Some(Err(ReceiveError {
                reason: ReceiveFailure::Closed
            }))
        );
    }

    #[test]
    fn sasl_responses_are_single_strings() {
        let mut receiver = Receiver::new();
        receiver.expect_sasl_response();
        let got = items(&mut receiver, b"\"AGEAYg==\"\r\nNOOP\r\n", 64, 64);
        match &got[0] {
            Ok(Received::SaslResponse(data)) => assert_eq!(data.as_bytes(), b"AGEAYg=="),
            other => panic!("{other:?}"),
        }
        assert_eq!(request(&got[1]).0, &Command::Noop);
        // Atome, deux chaînes ou ligne vide : refusés
        for line in [&b"AGEAYg==\r\n"[..], b"\"a\" \"b\"\r\n", b"\r\n"] {
            let mut receiver = Receiver::new();
            receiver.expect_sasl_response();
            let got = items(&mut receiver, line, 64, 64);
            assert_eq!(failure(&got[0]), ReceiveFailure::InvalidSaslResponse);
        }
        // Le Debug ne montre jamais les octets
        let argument = Argument {
            kind: ArgumentKind::Quoted,
            bytes: Zeroizing::new(b"secret".to_vec()),
        };
        assert!(!format!("{argument:?}").contains("secret"));
    }

    #[test]
    fn partial_input_is_reported() {
        let mut receiver = Receiver::new();
        assert!(!receiver.has_partial_input());
        let ingested = receiver.ingest(b"STARTTLS\r\nNOOP");
        assert_eq!(ingested.consumed, 10);
        assert!(!receiver.has_partial_input());
        receiver.ingest(b"NO");
        assert!(receiver.has_partial_input());
    }
}
