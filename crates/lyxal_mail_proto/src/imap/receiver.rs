/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/receiver.rs`, commit
// 3adead9). Changements : bornes de Lyxal (plan §4.3 : ligne, commande, littéraux,
// étiquette, nombre de littéraux) ; `LITERAL-` (décision I4 : littéral non synchronisé de plus
// de 4 096 octets refusé avant lecture, connexion fermée) ; littéral synchronisé remis à la
// décision de la session (`LiteralWanted`, `accept_literal`, `refuse_literal`) ; une erreur
// saute le reste de la ligne (littéraux non synchronisés compris) au lieu de relire la suite
// comme une commande ; étiquette contrôlée (`tag`, RFC 9051 §9) ; octet nul refusé hors
// littéral ; CR refusé dans une chaîne entre guillemets ; ligne vide après l'étiquette, `UID`
// seul et ligne sans commande refusés ; jetons distinguant atome, chaîne entre guillemets et
// littéral ; lecture d'une ligne brute (`AUTHENTICATE`, `IDLE`) ; tampons effacés ; messages
// d'erreur fixes sans recopie de l'entrée ; journal `trc` retiré ; dans une liste entre
// parenthèses d'une section `[...]` (`HEADER.FIELDS (X.Example)`), `.`, `<`, `>`, `[` et `]`
// sont des caractères d'atome (noms de champs : `astring`).

//! Récepteur des commandes IMAP : découpe les octets reçus en étiquette, commande et jetons,
//! sous les bornes du plan §4.3. Une commande à la fois : les octets qui suivent une commande
//! complète restent à l'appelant ([`Ingested::consumed`]).

use std::fmt;

use zeroize::Zeroize as _;

use super::limits::{
    ImapLimits, MAX_LITERALS_PER_COMMAND, MAX_LITERAL_BYTES, MAX_NON_SYNC_LITERAL_BYTES,
    MAX_TAG_BYTES, UNAUTHENTICATED_COMMAND_BYTES,
};
use super::{Command, ResponseCode, StatusResponse};
use crate::sasl::SaslData;

/// Jeton d'une commande.
#[derive(Clone, PartialEq, Eq)]
pub enum Token {
    /// Atome (argument non entre guillemets), tel que reçu.
    Atom(Vec<u8>),
    /// Chaîne entre guillemets, échappements retirés.
    Quoted(Vec<u8>),
    /// Littéral (`{n}`, `{n+}` ou `~{n}`), tel que reçu.
    Literal(Vec<u8>),
    /// `(`.
    ParenthesisOpen,
    /// `)`.
    ParenthesisClose,
    /// `[` (seulement pour `FETCH`).
    BracketOpen,
    /// `]` (seulement pour `FETCH`).
    BracketClose,
    /// `<` (seulement pour `FETCH`).
    Lt,
    /// `>` (seulement pour `FETCH`).
    Gt,
    /// `.` (seulement pour `FETCH`).
    Dot,
}

impl fmt::Debug for Token {
    /// Longueur seule pour les arguments : un jeton peut porter un mot de passe (`LOGIN`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Atom(value) => write!(f, "Atom({} octets)", value.len()),
            Token::Quoted(value) => write!(f, "Quoted({} octets)", value.len()),
            Token::Literal(value) => write!(f, "Literal({} octets)", value.len()),
            Token::ParenthesisOpen => f.write_str("("),
            Token::ParenthesisClose => f.write_str(")"),
            Token::BracketOpen => f.write_str("["),
            Token::BracketClose => f.write_str("]"),
            Token::Lt => f.write_str("<"),
            Token::Gt => f.write_str(">"),
            Token::Dot => f.write_str("."),
        }
    }
}

impl Token {
    /// Octets d'un argument (atome, chaîne ou littéral) ; `None` pour un signe.
    pub fn as_argument(&self) -> Option<&[u8]> {
        match self {
            Token::Atom(value) | Token::Quoted(value) | Token::Literal(value) => Some(value),
            _ => None,
        }
    }

    /// Octets d'un argument, pris ; `None` pour un signe.
    pub fn into_argument(self) -> Option<Vec<u8>> {
        match self {
            Token::Atom(value) | Token::Quoted(value) | Token::Literal(value) => Some(value),
            _ => None,
        }
    }

    /// Vrai pour un atome égal à `value` sans égard à la casse.
    pub fn is_atom(&self, value: &[u8]) -> bool {
        matches!(self, Token::Atom(atom) if atom.eq_ignore_ascii_case(value))
    }

    /// Vrai pour l'atome `NIL`.
    pub fn is_nil(&self) -> bool {
        self.is_atom(b"NIL")
    }

    /// Vrai pour `(`.
    pub fn is_parenthesis_open(&self) -> bool {
        matches!(self, Token::ParenthesisOpen)
    }

    /// Vrai pour `)`.
    pub fn is_parenthesis_close(&self) -> bool {
        matches!(self, Token::ParenthesisClose)
    }

    /// Vrai pour `[`.
    pub fn is_bracket_open(&self) -> bool {
        matches!(self, Token::BracketOpen)
    }

    /// Vrai pour `.`.
    pub fn is_dot(&self) -> bool {
        matches!(self, Token::Dot)
    }

    /// Vrai pour `<`.
    pub fn is_lt(&self) -> bool {
        matches!(self, Token::Lt)
    }

    /// Vrai pour `>`.
    pub fn is_gt(&self) -> bool {
        matches!(self, Token::Gt)
    }

    fn wipe(&mut self) {
        if let Token::Atom(value) | Token::Quoted(value) | Token::Literal(value) = self {
            value.zeroize();
        }
    }
}

/// Commande reçue : étiquette, commande, jetons des arguments.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Request {
    /// Étiquette (`tag`, 128 octets au plus, contrôlée).
    pub tag: String,
    /// Commande.
    pub command: Command,
    /// Jetons des arguments.
    pub tokens: Vec<Token>,
}

impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Request")
            .field("command", &self.command)
            .field("tokens", &self.tokens)
            .finish_non_exhaustive()
    }
}

impl Request {
    /// Efface les octets des jetons (après lecture d'un mot de passe).
    pub fn wipe(&mut self) {
        self.tokens.iter_mut().for_each(Token::wipe);
    }
}

/// Nature d'un littéral synchronisé annoncé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiteralKind {
    /// Littéral ordinaire ([`super::MAX_LITERAL_BYTES`] au plus, compté dans la commande).
    Argument,
    /// Message d'`APPEND` : la session contrôle `APPENDLIMIT`, quota et budget mémoire avant de
    /// répondre `+` (décisions I4, I25).
    AppendMessage,
}

/// Élément rendu par [`Receiver::ingest`].
#[derive(Debug, PartialEq, Eq)]
pub enum Received {
    /// Commande complète.
    Request(Request),
    /// Littéral synchronisé de `size` octets annoncé : la session répond `+` puis appelle
    /// [`Receiver::accept_literal`], ou refuse par [`Receiver::refuse_literal`] (le client
    /// n'envoie alors pas le littéral). Rendu à nouveau, sans rien consommer, tant que la
    /// session n'a pas décidé.
    LiteralWanted {
        /// Taille annoncée.
        size: u32,
        /// Nature du littéral.
        kind: LiteralKind,
    },
    /// Ligne brute attendue par [`Receiver::expect_line`] (réponse SASL, `DONE`), sans CRLF,
    /// dans un tampon effacé à sa libération.
    Line(SaslData),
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
    /// Étiquette vide, mal formée ou trop longue.
    #[error("étiquette IMAP invalide")]
    InvalidTag,
    /// Ligne sans commande après l'étiquette.
    #[error("commande IMAP absente")]
    MissingCommand,
    /// Nom de commande mal formé ou trop long.
    #[error("nom de commande IMAP invalide")]
    InvalidCommandName,
    /// Commande inconnue ou écartée.
    #[error("commande IMAP inconnue")]
    UnknownCommand,
    /// Ligne plus longue que `max_line_bytes`.
    #[error("ligne de commande IMAP trop longue")]
    LineTooLong,
    /// Commande plus longue que `max_command_bytes` (64 Kio avant authentification).
    #[error("commande IMAP trop longue")]
    CommandTooLong,
    /// Littéral trop grand (refusé avant lecture).
    #[error("littéral IMAP trop grand")]
    LiteralTooBig,
    /// Littéral non synchronisé de plus de 4 096 octets (`LITERAL-`) : connexion fermée.
    #[error("littéral non synchronisé trop grand")]
    NonSyncLiteralTooBig,
    /// Plus de 1 000 littéraux dans une commande.
    #[error("trop de littéraux")]
    TooManyLiterals,
    /// Annonce de littéral mal formée (`{` sans nombre).
    #[error("annonce de littéral mal formée")]
    InvalidLiteral,
    /// Taille de littéral illisible ou suivie d'autre chose que CRLF : connexion fermée (on ne
    /// sait plus où reprendre).
    #[error("littéral illisible")]
    UnreadableLiteral,
    /// Chaîne entre guillemets non terminée sur sa ligne.
    #[error("chaîne IMAP non terminée")]
    UnterminatedQuoted,
    /// Octet nul hors littéral.
    #[error("octet nul dans une commande IMAP")]
    NulByte,
    /// Récepteur fermé après une erreur qui ferme la connexion.
    #[error("récepteur IMAP fermé")]
    Closed,
}

impl ReceiveFailure {
    /// Vrai si la connexion doit être fermée (`* BYE` après la réponse).
    pub fn is_fatal(&self) -> bool {
        matches!(
            self,
            ReceiveFailure::NonSyncLiteralTooBig
                | ReceiveFailure::UnreadableLiteral
                | ReceiveFailure::Closed
        )
    }

    fn text(&self) -> &'static str {
        match self {
            ReceiveFailure::InvalidTag => "Invalid tag.",
            ReceiveFailure::MissingCommand => "Missing command.",
            ReceiveFailure::InvalidCommandName => "Invalid command name.",
            ReceiveFailure::UnknownCommand => "Unrecognized command.",
            ReceiveFailure::LineTooLong => "Command line too long.",
            ReceiveFailure::CommandTooLong => "Command too long.",
            ReceiveFailure::LiteralTooBig => "Literal too big.",
            ReceiveFailure::NonSyncLiteralTooBig => "Non-synchronizing literal too big.",
            ReceiveFailure::TooManyLiterals => "Too many literals.",
            ReceiveFailure::InvalidLiteral => "Invalid literal.",
            ReceiveFailure::UnreadableLiteral => "Unreadable literal.",
            ReceiveFailure::UnterminatedQuoted => "Unterminated quoted string.",
            ReceiveFailure::NulByte => "NUL byte not allowed.",
            ReceiveFailure::Closed => "Connection closing.",
        }
    }

    fn code(&self) -> Option<ResponseCode> {
        match self {
            ReceiveFailure::LiteralTooBig | ReceiveFailure::NonSyncLiteralTooBig => {
                Some(ResponseCode::TooBig)
            }
            ReceiveFailure::LineTooLong
            | ReceiveFailure::CommandTooLong
            | ReceiveFailure::TooManyLiterals => Some(ResponseCode::Limit),
            _ => None,
        }
    }
}

/// Refus de lecture, avec l'étiquette si elle a été lue.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{reason}")]
pub struct ReceiveError {
    /// Étiquette de la commande, si elle a été lue.
    pub tag: Option<String>,
    /// Cause.
    pub reason: ReceiveFailure,
}

impl ReceiveError {
    /// Vrai si la connexion doit être fermée.
    pub fn is_fatal(&self) -> bool {
        self.reason.is_fatal()
    }

    /// Réponse `BAD`, étiquetée si l'étiquette est connue, texte fixe (plan §4.3).
    pub fn response(&self) -> StatusResponse {
        let mut response = StatusResponse::bad(self.reason.text());
        response.code = self.reason.code();
        response.tag = self.tag.clone();
        response
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum State {
    Start,
    Tag,
    Command {
        is_uid: bool,
    },
    Argument {
        last_ch: u8,
    },
    ArgumentQuoted {
        escaped: bool,
    },
    Literal {
        non_sync: bool,
    },
    LiteralSeek {
        size: u32,
        non_sync: bool,
        kind: LiteralKind,
        cr: bool,
    },
    LiteralWait {
        size: u32,
        kind: LiteralKind,
    },
    LiteralData {
        remaining: u32,
    },
    LiteralDiscard {
        remaining: u32,
    },
    Line {
        overflow: bool,
    },
    Closed,
}

/// Après une erreur : où reprendre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Resume {
    /// L'erreur est tombée sur la fin de ligne : commande suivante.
    NextCommand,
    /// Sauter le reste de la ligne (et les littéraux non synchronisés qu'elle annonce), en
    /// reprenant la lecture dans l'état donné : le reste d'un mot, d'une chaîne entre
    /// guillemets ou d'une annonce de littéral est sauté comme tel, de sorte que le résultat ne
    /// dépende pas du découpage de l'entrée.
    Skip(State),
    /// Fermer.
    Close,
}

/// Reprise après un blanc.
const AFTER_SPACE: State = State::Argument { last_ch: b' ' };
/// Reprise au milieu d'un mot : `"` et `{` qui suivent n'ouvrent rien.
const IN_WORD: State = State::Argument { last_ch: b'x' };
/// Reprise dans une chaîne entre guillemets.
const IN_QUOTED: State = State::ArgumentQuoted { escaped: false };
/// Reprise dans une annonce de littéral.
const IN_LITERAL: State = State::Literal { non_sync: false };

/// Coût mémoire compté pour un jeton, en plus de ses octets (Stalwart : `size_of::<Token>()`).
const TOKEN_COST: usize = 32;
/// Longueur maximale d'un nom de commande (Stalwart : `COMMAND_MAX_LEN`).
const COMMAND_MAX_LEN: usize = 15;
/// Chiffres d'une taille de littéral (Stalwart : `LITERAL_MAX_DIGITS`).
const LITERAL_MAX_DIGITS: usize = 10;

const CLASS_ARGUMENT: u8 = 0b0000_0001;
const CLASS_BRACKET: u8 = 0b0000_0010;
const CLASS_QUOTED: u8 = 0b0000_0100;
const CLASS_TAG: u8 = 0b0000_1000;
const CLASS_COMMAND: u8 = 0b0001_0000;
const CLASS_START: u8 = 0b0010_0000;

const BYTE_CLASS: [u8; 256] = byte_class_table();

const fn byte_class_table() -> [u8; 256] {
    let mut table = [0u8; 256];
    let mut index = 0;
    while index < 256 {
        let ch = index as u8;
        let is_whitespace = matches!(ch, b' ' | b'\t' | b'\n' | b'\x0c' | b'\r');
        let mut class = 0;
        if is_whitespace || matches!(ch, b'"' | b'{' | b'(' | b')' | 0) {
            class |= CLASS_ARGUMENT;
        }
        if matches!(ch, b'[' | b']' | b'<' | b'>' | b'.') {
            class |= CLASS_BRACKET;
        }
        if matches!(ch, b'"' | b'\\' | b'\n' | b'\r' | 0) {
            class |= CLASS_QUOTED;
        }
        if matches!(ch, b' ' | b'\t' | b'\r' | b'\n') {
            class |= CLASS_TAG;
        }
        if !matches!(ch, b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z') {
            class |= CLASS_COMMAND;
        }
        if !is_whitespace {
            class |= CLASS_START;
        }
        table[index] = class;
        index += 1;
    }
    table
}

fn run_len(bytes: &[u8], class: u8) -> usize {
    bytes
        .iter()
        .position(|&ch| BYTE_CLASS[ch as usize] & class != 0)
        .unwrap_or(bytes.len())
}

/// `tag = 1*<any ASTRING-CHAR except "+">` (RFC 9051 §9).
fn is_tag_char(byte: u8) -> bool {
    (super::flag::is_atom_char(byte) || byte == b']') && byte != b'+'
}

/// Récepteur des commandes d'une session.
///
/// Mémoire bornée : une ligne au plus `max_line_bytes` (littéraux exclus), une commande au plus
/// `max_command_bytes` (64 Kio avant authentification) en comptant chaque jeton, un littéral au
/// plus 64 Kio hors message d'`APPEND` (`max_append_bytes`). Au-delà, la commande est refusée
/// et le reste de sa ligne consommé sans être gardé, de sorte que la session reste
/// synchronisée ; seuls un littéral non synchronisé trop grand et un littéral illisible ferment
/// la connexion.
pub struct Receiver {
    buf: Vec<u8>,
    request: Request,
    state: State,
    limits: ImapLimits,
    authenticated: bool,
    command_bytes: usize,
    line_bytes: usize,
    literals: usize,
    append_literal_used: bool,
    skipping: bool,
    /// Sections `[` ouvertes et non fermées de la commande en cours (`FETCH`).
    bracket_depth: u32,
    /// Parenthèses ouvertes à l'intérieur d'une section (`HEADER.FIELDS (...)`) : tant qu'il en
    /// reste, `.`, `<`, `>`, `[` et `]` appartiennent aux noms de champs (`header-fld-name =
    /// astring`, RFC 9051 §9 : `[` est un `ATOM-CHAR`, `]` un `ASTRING-CHAR`).
    list_depth: u32,
}

impl fmt::Debug for Receiver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Receiver")
            .field("state", &self.state)
            .field("authenticated", &self.authenticated)
            .finish_non_exhaustive()
    }
}

impl Drop for Receiver {
    fn drop(&mut self) {
        self.buf.zeroize();
        self.request.wipe();
    }
}

impl Receiver {
    /// Récepteur sous les limites données, avant authentification.
    pub fn new(limits: &ImapLimits) -> Self {
        Self {
            buf: Vec::new(),
            request: Request::default(),
            state: State::Start,
            limits: *limits,
            authenticated: false,
            command_bytes: 0,
            line_bytes: 0,
            literals: 0,
            append_literal_used: false,
            skipping: false,
            bracket_depth: 0,
            list_depth: 0,
        }
    }

    /// Passe aux limites d'une session authentifiée (ou en revient).
    pub fn set_authenticated(&mut self, authenticated: bool) {
        self.authenticated = authenticated;
    }

    /// La prochaine ligne reçue est rendue brute ([`Received::Line`]) : réponse SASL après la
    /// continuation `+` d'`AUTHENTICATE`, `DONE` après `IDLE`. Sans effet hors d'un début de
    /// commande.
    pub fn expect_line(&mut self) {
        if self.state == State::Start {
            self.state = State::Line { overflow: false };
        }
    }

    /// Vrai si une commande, un littéral ou une ligne est commencé. Après `STARTTLS` accepté, la
    /// session vérifie qu'il n'y a ni commande commencée ni octet restant (entrée lue d'avance
    /// refusée, lot 3).
    pub fn has_partial_input(&self) -> bool {
        self.state != State::Start || !self.buf.is_empty() || self.skipping
    }

    /// La session accepte le littéral synchronisé annoncé (après avoir écrit `+`). Sans effet si
    /// aucun littéral n'attend.
    pub fn accept_literal(&mut self) {
        if let State::LiteralWait { size, .. } = self.state {
            if size == 0 {
                self.push_token(Token::Literal(Vec::new()));
                self.state = State::Argument { last_ch: b' ' };
            } else {
                self.buf.zeroize();
                self.buf.reserve(size as usize);
                self.state = State::LiteralData { remaining: size };
            }
        }
    }

    /// La session refuse le littéral synchronisé annoncé : la commande est abandonnée, le
    /// client n'envoie pas le littéral (RFC 9051 §7.5). Rend l'étiquette pour la réponse
    /// (`NO [TOOBIG]`, `NO [OVERQUOTA]`…) ; `None` si aucun littéral n'attend.
    pub fn refuse_literal(&mut self) -> Option<String> {
        if matches!(self.state, State::LiteralWait { .. }) {
            let tag = std::mem::take(&mut self.request.tag);
            self.reset();
            Some(tag)
        } else {
            None
        }
    }

    /// Consomme `input` jusqu'à la fin de la première commande (ou ligne attendue) au plus.
    pub fn ingest(&mut self, input: &[u8]) -> Ingested {
        let mut rest = input;
        let item = self.run(&mut rest);
        Ingested {
            consumed: input.len() - rest.len(),
            item,
        }
    }

    fn max_command_bytes(&self) -> usize {
        if self.authenticated {
            self.limits.max_command_bytes()
        } else {
            self.limits
                .max_command_bytes()
                .min(UNAUTHENTICATED_COMMAND_BYTES)
        }
    }

    fn reset(&mut self) {
        self.buf.zeroize();
        self.request.wipe();
        self.request = Request::default();
        self.state = State::Start;
        self.command_bytes = 0;
        self.line_bytes = 0;
        self.literals = 0;
        self.append_literal_used = false;
        self.skipping = false;
        self.bracket_depth = 0;
        self.list_depth = 0;
    }

    /// Refus : rend l'erreur et place le récepteur selon `resume`.
    fn fail(
        &mut self,
        reason: ReceiveFailure,
        resume: Resume,
    ) -> Option<Result<Received, ReceiveError>> {
        let tag = (!self.request.tag.is_empty()).then(|| self.request.tag.clone());
        self.reset();
        match resume {
            Resume::NextCommand => {}
            Resume::Skip(state) => {
                self.skipping = true;
                self.state = state;
            }
            Resume::Close => self.state = State::Closed,
        }
        Some(Err(ReceiveError { tag, reason }))
    }

    fn complete(&mut self) -> Option<Result<Received, ReceiveError>> {
        self.buf.zeroize();
        let request = std::mem::take(&mut self.request);
        self.reset();
        Some(Ok(Received::Request(request)))
    }

    fn push_token(&mut self, token: Token) -> bool {
        if self.skipping {
            return true;
        }
        let len = token.as_argument().map_or(0, <[u8]>::len);
        self.command_bytes += len + TOKEN_COST;
        if self.command_bytes > self.max_command_bytes() {
            return false;
        }
        self.request.tokens.push(token);
        true
    }

    /// Argument en cours (atome ou chaîne) poussé comme jeton.
    fn push_argument(&mut self, quoted: bool) -> bool {
        if !self.buf.is_empty() || quoted {
            let value = self.buf.clone();
            self.buf.zeroize();
            let token = if quoted {
                Token::Quoted(value)
            } else {
                Token::Atom(value)
            };
            return self.push_token(token);
        }
        true
    }

    /// Compte des octets de la ligne en cours ; faux au-delà de `max_line_bytes`.
    fn count_line(&mut self, bytes: usize) -> bool {
        if self.skipping {
            return true;
        }
        self.line_bytes += bytes;
        self.line_bytes <= self.limits.max_line_bytes()
    }

    /// Octets encore permis sur la ligne en cours.
    fn line_room(&self) -> usize {
        if self.skipping {
            usize::MAX
        } else {
            self.limits.max_line_bytes().saturating_sub(self.line_bytes)
        }
    }

    /// Dépassement d'une borne au milieu d'une suite d'octets : seuls les `allowed` premiers
    /// sont consommés, la lecture sautée reprend au premier octet de trop. Le point d'arrêt ne
    /// dépend donc pas du découpage de l'entrée.
    fn overflow(
        &mut self,
        bytes: &mut &[u8],
        allowed: usize,
        reason: ReceiveFailure,
        resume: State,
    ) -> Option<Result<Received, ReceiveError>> {
        *bytes = &bytes[allowed.min(bytes.len())..];
        self.fail(reason, Resume::Skip(resume))
    }

    /// Classe des octets qui terminent un atome : `[`, `]`, `<`, `>` et `.` ne sont des jetons
    /// que pour `FETCH`, hors d'une liste entre parenthèses d'une section. Recalculée après
    /// chaque jeton, l'état étant gardé hors du tampon d'entrée : le découpage n'y change rien.
    fn argument_class(&self) -> u8 {
        if !self.skipping && self.request.command.tokenize_brackets() && self.list_depth == 0 {
            CLASS_ARGUMENT | CLASS_BRACKET
        } else {
            CLASS_ARGUMENT
        }
    }

    #[allow(clippy::too_many_lines)]
    fn run(&mut self, bytes: &mut &[u8]) -> Option<Result<Received, ReceiveError>> {
        loop {
            match self.state {
                State::Closed => {
                    return Some(Err(ReceiveError {
                        tag: None,
                        reason: ReceiveFailure::Closed,
                    }));
                }
                State::Start => {
                    let start = bytes
                        .iter()
                        .position(|&ch| BYTE_CLASS[ch as usize] & CLASS_START != 0);
                    match start {
                        Some(pos) => {
                            *bytes = &bytes[pos..];
                            self.state = State::Tag;
                        }
                        None => {
                            *bytes = &[];
                            return None;
                        }
                    }
                }
                State::Tag => {
                    let len = run_len(bytes, CLASS_TAG);
                    let allowed = MAX_TAG_BYTES.saturating_sub(self.buf.len());
                    if len > allowed {
                        return self.overflow(bytes, allowed, ReceiveFailure::InvalidTag, IN_WORD);
                    }
                    let (run, tail) = bytes.split_at(len);
                    self.count_line(run.len());
                    self.buf.extend_from_slice(run);
                    let Some((&ch, rest)) = tail.split_first() else {
                        *bytes = tail;
                        return None;
                    };
                    *bytes = rest;
                    self.count_line(1);
                    match ch {
                        b'\n' => {
                            return self.fail(ReceiveFailure::MissingCommand, Resume::NextCommand);
                        }
                        b' ' | b'\t' => {
                            if self.buf.is_empty() || !self.buf.iter().all(|&b| is_tag_char(b)) {
                                return self
                                    .fail(ReceiveFailure::InvalidTag, Resume::Skip(AFTER_SPACE));
                            }
                            // `is_tag_char` garantit de l'ASCII.
                            self.request.tag = self.buf.iter().map(|&b| char::from(b)).collect();
                            self.buf.clear();
                            self.state = State::Command { is_uid: false };
                        }
                        // CR : ignoré ; la ligne se termine par LF.
                        _ => {}
                    }
                }
                State::Command { is_uid } => {
                    let len = run_len(bytes, CLASS_COMMAND);
                    let allowed = COMMAND_MAX_LEN.saturating_sub(self.buf.len());
                    if len > allowed {
                        return self.overflow(
                            bytes,
                            allowed,
                            ReceiveFailure::InvalidCommandName,
                            IN_WORD,
                        );
                    }
                    let (run, tail) = bytes.split_at(len);
                    self.count_line(run.len());
                    self.buf.extend(run.iter().map(u8::to_ascii_uppercase));
                    let Some((&ch, rest)) = tail.split_first() else {
                        *bytes = tail;
                        return None;
                    };
                    *bytes = rest;
                    self.count_line(1);
                    if !ch.is_ascii_whitespace() {
                        return self
                            .fail(ReceiveFailure::InvalidCommandName, Resume::Skip(IN_WORD));
                    }
                    if self.buf.is_empty() {
                        if ch == b'\n' {
                            return self.fail(ReceiveFailure::MissingCommand, Resume::NextCommand);
                        }
                        continue;
                    }
                    if self.buf == b"UID" {
                        self.buf.clear();
                        if is_uid {
                            return self.fail(
                                ReceiveFailure::UnknownCommand,
                                if ch == b'\n' {
                                    Resume::NextCommand
                                } else {
                                    Resume::Skip(AFTER_SPACE)
                                },
                            );
                        }
                        if ch == b'\n' {
                            return self.fail(ReceiveFailure::MissingCommand, Resume::NextCommand);
                        }
                        self.state = State::Command { is_uid: true };
                        continue;
                    }
                    let Some(command) = Command::parse(&self.buf, is_uid) else {
                        return self.fail(
                            ReceiveFailure::UnknownCommand,
                            if ch == b'\n' {
                                Resume::NextCommand
                            } else {
                                Resume::Skip(AFTER_SPACE)
                            },
                        );
                    };
                    self.request.command = command;
                    self.buf.clear();
                    if ch == b'\n' {
                        return self.complete();
                    }
                    self.state = State::Argument { last_ch: b' ' };
                }
                State::Argument { mut last_ch } => {
                    loop {
                        let len = run_len(bytes, self.argument_class());
                        let room = self.line_room();
                        if len > room {
                            return self.overflow(
                                bytes,
                                room,
                                ReceiveFailure::LineTooLong,
                                IN_WORD,
                            );
                        }
                        let (run, tail) = bytes.split_at(len);
                        if let Some(&last) = run.last() {
                            self.count_line(run.len());
                            if !self.skipping {
                                self.buf.extend_from_slice(run);
                            }
                            last_ch = last;
                        }
                        let Some((&ch, rest)) = tail.split_first() else {
                            *bytes = tail;
                            self.state = State::Argument { last_ch };
                            return None;
                        };
                        *bytes = rest;
                        if !self.count_line(1) {
                            return self.fail(
                                ReceiveFailure::LineTooLong,
                                if ch == b'\n' {
                                    Resume::NextCommand
                                } else {
                                    Resume::Skip(IN_WORD)
                                },
                            );
                        }
                        let pushed = match ch {
                            b'"' if last_ch.is_ascii_whitespace() => {
                                let pushed = self.push_argument(false);
                                self.state = State::ArgumentQuoted { escaped: false };
                                if !pushed {
                                    return self.fail(
                                        ReceiveFailure::CommandTooLong,
                                        Resume::Skip(IN_QUOTED),
                                    );
                                }
                                break;
                            }
                            b'{' if last_ch.is_ascii_whitespace()
                                || (last_ch == b'~' && (self.skipping || self.buf.len() == 1)) =>
                            {
                                let pushed = if last_ch == b'~' {
                                    self.buf.clear();
                                    true
                                } else {
                                    self.push_argument(false)
                                };
                                self.state = State::Literal { non_sync: false };
                                if !pushed {
                                    return self.fail(
                                        ReceiveFailure::CommandTooLong,
                                        Resume::Skip(IN_LITERAL),
                                    );
                                }
                                break;
                            }
                            b'(' => {
                                if self.bracket_depth > 0 {
                                    self.list_depth = self.list_depth.saturating_add(1);
                                }
                                self.push_argument(false) && self.push_token(Token::ParenthesisOpen)
                            }
                            b')' => {
                                self.list_depth = self.list_depth.saturating_sub(1);
                                self.push_argument(false)
                                    && self.push_token(Token::ParenthesisClose)
                            }
                            // Atteints seulement hors d'une liste de section (`argument_class`).
                            b'[' => {
                                self.bracket_depth = self.bracket_depth.saturating_add(1);
                                self.push_argument(false) && self.push_token(Token::BracketOpen)
                            }
                            b']' => {
                                self.bracket_depth = self.bracket_depth.saturating_sub(1);
                                self.push_argument(false) && self.push_token(Token::BracketClose)
                            }
                            b'<' => self.push_argument(false) && self.push_token(Token::Lt),
                            b'>' => self.push_argument(false) && self.push_token(Token::Gt),
                            b'.' => self.push_argument(false) && self.push_token(Token::Dot),
                            b'\n' if self.skipping => {
                                self.reset();
                                break;
                            }
                            b'\n' => {
                                if !self.push_argument(false) {
                                    return self
                                        .fail(ReceiveFailure::CommandTooLong, Resume::NextCommand);
                                }
                                return self.complete();
                            }
                            0 if self.skipping => true,
                            0 => {
                                return self.fail(ReceiveFailure::NulByte, Resume::Skip(IN_WORD));
                            }
                            _ if ch.is_ascii_whitespace() => {
                                last_ch = ch;
                                self.push_argument(false)
                            }
                            _ => {
                                if !self.skipping {
                                    self.buf.push(ch);
                                }
                                last_ch = ch;
                                true
                            }
                        };
                        if !pushed {
                            return self.fail(
                                ReceiveFailure::CommandTooLong,
                                Resume::Skip(if ch.is_ascii_whitespace() {
                                    AFTER_SPACE
                                } else {
                                    IN_WORD
                                }),
                            );
                        }
                    }
                }
                State::ArgumentQuoted { escaped } => {
                    if escaped {
                        let (&ch, rest) = bytes.split_first()?;
                        *bytes = rest;
                        if !self.count_line(1) {
                            return self.fail(ReceiveFailure::LineTooLong, Resume::Skip(IN_QUOTED));
                        }
                        match ch {
                            b'\n' => {
                                if self.skipping {
                                    self.reset();
                                    continue;
                                }
                                return self
                                    .fail(ReceiveFailure::UnterminatedQuoted, Resume::NextCommand);
                            }
                            b'"' | b'\\' => {
                                if !self.skipping {
                                    self.buf.push(ch);
                                }
                            }
                            b'\r' | 0 if !self.skipping => {
                                return self.fail(
                                    ReceiveFailure::UnterminatedQuoted,
                                    Resume::Skip(IN_QUOTED),
                                );
                            }
                            _ => {
                                // Échappement d'un autre caractère : gardé tel quel
                                // (tolérance de Stalwart).
                                if !self.skipping {
                                    self.buf.push(b'\\');
                                    self.buf.push(ch);
                                }
                            }
                        }
                        self.state = State::ArgumentQuoted { escaped: false };
                        continue;
                    }
                    let len = run_len(bytes, CLASS_QUOTED);
                    let room = self.line_room();
                    if len > room {
                        return self.overflow(bytes, room, ReceiveFailure::LineTooLong, IN_QUOTED);
                    }
                    let (run, tail) = bytes.split_at(len);
                    self.count_line(run.len());
                    if !self.skipping {
                        self.buf.extend_from_slice(run);
                    }
                    let Some((&ch, rest)) = tail.split_first() else {
                        *bytes = tail;
                        return None;
                    };
                    *bytes = rest;
                    self.count_line(1);
                    match ch {
                        b'"' => {
                            if !self.push_argument(true) {
                                return self.fail(
                                    ReceiveFailure::CommandTooLong,
                                    Resume::Skip(AFTER_SPACE),
                                );
                            }
                            self.state = State::Argument { last_ch: b' ' };
                        }
                        b'\\' => self.state = State::ArgumentQuoted { escaped: true },
                        b'\n' => {
                            if self.skipping {
                                self.reset();
                                continue;
                            }
                            return self
                                .fail(ReceiveFailure::UnterminatedQuoted, Resume::NextCommand);
                        }
                        _ if self.skipping => {}
                        _ => {
                            return self
                                .fail(ReceiveFailure::UnterminatedQuoted, Resume::Skip(IN_QUOTED));
                        }
                    }
                }
                State::Literal { non_sync } => {
                    let (&ch, rest) = bytes.split_first()?;
                    *bytes = rest;
                    if !self.count_line(1) {
                        return self.fail(ReceiveFailure::LineTooLong, Resume::Skip(IN_WORD));
                    }
                    match ch {
                        b'}' if !self.buf.is_empty() => {
                            if let Some(result) = self.literal_announced(non_sync) {
                                return result;
                            }
                        }
                        b'+' if !self.buf.is_empty() && !non_sync => {
                            self.state = State::Literal { non_sync: true };
                        }
                        b'0'..=b'9' if !non_sync => {
                            if self.buf.len() >= LITERAL_MAX_DIGITS {
                                return self.fail(ReceiveFailure::UnreadableLiteral, Resume::Close);
                            }
                            self.buf.push(ch);
                        }
                        b'\n' => {
                            if self.skipping {
                                self.reset();
                                continue;
                            }
                            return self.fail(ReceiveFailure::InvalidLiteral, Resume::NextCommand);
                        }
                        _ => {
                            if self.skipping {
                                self.buf.clear();
                                self.state = State::Argument { last_ch: ch };
                                continue;
                            }
                            return self
                                .fail(ReceiveFailure::InvalidLiteral, Resume::Skip(IN_WORD));
                        }
                    }
                }
                State::LiteralSeek {
                    size,
                    non_sync,
                    kind,
                    cr,
                } => {
                    let (&ch, rest) = bytes.split_first()?;
                    *bytes = rest;
                    match ch {
                        b'\r' if !cr => {
                            self.state = State::LiteralSeek {
                                size,
                                non_sync,
                                kind,
                                cr: true,
                            };
                        }
                        b'\n' => {
                            self.line_bytes = 0;
                            if self.skipping {
                                if non_sync {
                                    self.state = State::LiteralDiscard { remaining: size };
                                } else {
                                    // Le client attend `+` : il n'enverra pas le littéral.
                                    self.reset();
                                }
                            } else if non_sync {
                                if size == 0 {
                                    if !self.push_token(Token::Literal(Vec::new())) {
                                        return self.fail(
                                            ReceiveFailure::CommandTooLong,
                                            Resume::Skip(AFTER_SPACE),
                                        );
                                    }
                                    self.state = State::Argument { last_ch: b' ' };
                                } else {
                                    self.buf.zeroize();
                                    self.buf.reserve(size as usize);
                                    self.state = State::LiteralData { remaining: size };
                                }
                            } else {
                                self.state = State::LiteralWait { size, kind };
                                return Some(Ok(Received::LiteralWanted { size, kind }));
                            }
                        }
                        _ => {
                            // Ni CRLF ni LF : on ne sait plus si des octets de littéral suivent.
                            return self.fail(ReceiveFailure::UnreadableLiteral, Resume::Close);
                        }
                    }
                }
                State::LiteralWait { size, kind } => {
                    return Some(Ok(Received::LiteralWanted { size, kind }));
                }
                State::LiteralDiscard { remaining } => {
                    let taken = (remaining as usize).min(bytes.len());
                    *bytes = &bytes[taken..];
                    // `taken` ne dépasse pas `remaining` (u32).
                    let remaining = remaining - u32::try_from(taken).unwrap_or(remaining);
                    if remaining > 0 {
                        self.state = State::LiteralDiscard { remaining };
                        return None;
                    }
                    self.state = State::Argument { last_ch: b' ' };
                }
                State::LiteralData { remaining } => {
                    let taken = (remaining as usize).min(bytes.len());
                    let (run, tail) = bytes.split_at(taken);
                    self.buf.extend_from_slice(run);
                    *bytes = tail;
                    let remaining = remaining - u32::try_from(taken).unwrap_or(remaining);
                    if remaining > 0 {
                        self.state = State::LiteralData { remaining };
                        return None;
                    }
                    let value = std::mem::take(&mut self.buf);
                    // Le message d'`APPEND` n'est pas compté dans la commande (déjà réservé
                    // pour un littéral ordinaire) : poussé directement.
                    self.request.tokens.push(Token::Literal(value));
                    self.state = State::Argument { last_ch: b' ' };
                }
                State::Line { overflow } => {
                    let Some(lf) = bytes.iter().position(|&b| b == b'\n') else {
                        let overflow =
                            overflow || self.buf.len() + bytes.len() > self.limits.max_line_bytes();
                        if overflow {
                            self.buf.zeroize();
                        } else {
                            self.buf.extend_from_slice(bytes);
                        }
                        *bytes = &[];
                        self.state = State::Line { overflow };
                        return None;
                    };
                    let (run, rest) = bytes.split_at(lf);
                    *bytes = &rest[1..];
                    if overflow || self.buf.len() + run.len() > self.limits.max_line_bytes() {
                        return self.fail(ReceiveFailure::LineTooLong, Resume::NextCommand);
                    }
                    self.buf.extend_from_slice(run);
                    if self.buf.last() == Some(&b'\r') {
                        self.buf.pop();
                    }
                    let line = SaslData::new(self.buf.clone());
                    self.reset();
                    return Some(Ok(Received::Line(line)));
                }
            }
        }
    }

    /// `}` lu : contrôle de l'annonce. `None` pour continuer la lecture.
    fn literal_announced(
        &mut self,
        non_sync: bool,
    ) -> Option<Option<Result<Received, ReceiveError>>> {
        let size = std::str::from_utf8(&self.buf)
            .ok()
            .and_then(|digits| digits.parse::<u32>().ok());
        self.buf.clear();
        let Some(size) = size else {
            return Some(self.fail(ReceiveFailure::UnreadableLiteral, Resume::Close));
        };
        if self.skipping {
            self.state = State::LiteralSeek {
                size,
                non_sync,
                kind: LiteralKind::Argument,
                cr: false,
            };
            if non_sync && size > MAX_NON_SYNC_LITERAL_BYTES {
                return Some(self.fail(ReceiveFailure::NonSyncLiteralTooBig, Resume::Close));
            }
            return None;
        }
        if non_sync && size > MAX_NON_SYNC_LITERAL_BYTES {
            return Some(self.fail(ReceiveFailure::NonSyncLiteralTooBig, Resume::Close));
        }
        let kind = if self.authenticated
            && self.request.command == Command::Append
            && !self.request.tokens.is_empty()
            && !self.append_literal_used
        {
            LiteralKind::AppendMessage
        } else {
            LiteralKind::Argument
        };
        self.literals += 1;
        let refusal = if self.literals > MAX_LITERALS_PER_COMMAND {
            Some(ReceiveFailure::TooManyLiterals)
        } else {
            match kind {
                LiteralKind::AppendMessage => {
                    (size > self.limits.max_append_bytes()).then_some(ReceiveFailure::LiteralTooBig)
                }
                LiteralKind::Argument => (size > MAX_LITERAL_BYTES
                    || self.command_bytes + size as usize > self.max_command_bytes())
                .then_some(ReceiveFailure::LiteralTooBig),
            }
        };
        if let Some(reason) = refusal {
            // Le reste de la ligne est sauté ; un littéral non synchronisé (4 096 octets au
            // plus) est lu sans être gardé.
            let result = self.fail(reason, Resume::Skip(AFTER_SPACE));
            self.state = State::LiteralSeek {
                size,
                non_sync,
                kind,
                cr: false,
            };
            return Some(result);
        }
        match kind {
            LiteralKind::AppendMessage => self.append_literal_used = true,
            LiteralKind::Argument => self.command_bytes += size as usize,
        }
        self.state = State::LiteralSeek {
            size,
            non_sync,
            kind,
            cr: false,
        };
        None
    }
}
