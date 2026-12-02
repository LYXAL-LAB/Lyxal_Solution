/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/mod.rs`, commit
// 3adead9). Changements : un analyseur par commande sous forme de fonction sur les jetons
// (l'étiquette est portée par `Request` et par `ParseFailure`) ; aiguillage `Request::parse`
// selon l'état de la session (`ParseContext`) ; commandes écartées au lot 8 non portées
// (`acl`, `metadata`, `uidbatches`, décision I3 ; `sort` et `thread` écrits pour Lyxal au
// sous-lot 9d) ; `hashify` remplacé par des
// comparaisons sans égard à la casse ; erreurs à texte fixe ; dates et ensembles de séquences
// dans leurs modules (`date`, `sequence`).

//! Analyseurs des commandes : jetons du récepteur → arguments typés (`response::*::Arguments`).

pub mod append;
pub mod authenticate;
pub mod copy_move;
pub mod create;
pub mod enable;
pub mod fetch;
pub mod id;
pub mod list;
pub mod login;
pub mod mailbox;
pub mod quota;
pub mod rename;
pub mod search;
pub mod select;
pub mod sort;
pub mod status;
pub mod store;
pub mod thread;

use std::str::FromStr;

use super::error::{syntax, ImapParseError, ParseFailure};
use super::receiver::{Request, Token};
use super::response;
use super::sequence::{parse_sequence_set, Sequence};
use super::{Command, ProtocolVersion};

/// Résultat d'un analyseur.
pub type Result<T> = std::result::Result<T, ImapParseError>;

/// État de la session utile à la lecture des arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ParseContext {
    /// Version parlée (`ENABLE IMAP4rev2`).
    pub version: ProtocolVersion,
    /// `ENABLE UTF8=ACCEPT` reçu (RFC 6855).
    pub utf8_accept: bool,
}

impl ParseContext {
    /// Vrai si les noms de dossiers s'échangent en UTF-8 (décision I21).
    pub fn is_utf8(&self) -> bool {
        self.version.is_rev2() || self.utf8_accept
    }
}

/// Commande lue, avec ses arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedCommand {
    /// `CAPABILITY`.
    Capability,
    /// `NOOP`.
    Noop,
    /// `LOGOUT`.
    Logout,
    /// `STARTTLS`.
    StartTls,
    /// `AUTHENTICATE`.
    Authenticate(response::authenticate::Arguments),
    /// `LOGIN`.
    Login(response::login::Arguments),
    /// `ENABLE`.
    Enable(response::enable::Arguments),
    /// `SELECT`.
    Select(response::select::Arguments),
    /// `EXAMINE`.
    Examine(response::select::Arguments),
    /// `CREATE`.
    Create(response::create::Arguments),
    /// `DELETE`.
    Delete(response::delete::Arguments),
    /// `RENAME`.
    Rename(response::rename::Arguments),
    /// `SUBSCRIBE`.
    Subscribe(response::subscribe::Arguments),
    /// `UNSUBSCRIBE`.
    Unsubscribe(response::subscribe::Arguments),
    /// `LIST`.
    List(response::list::Arguments),
    /// `LSUB` (rev1).
    Lsub(response::list::Arguments),
    /// `NAMESPACE`.
    Namespace,
    /// `STATUS`.
    Status(response::status::Arguments),
    /// `APPEND`.
    Append(response::append::Arguments),
    /// `IDLE`.
    Idle,
    /// `CLOSE`.
    Close,
    /// `UNSELECT`.
    Unselect,
    /// `CHECK` (rev1).
    Check,
    /// `EXPUNGE`.
    Expunge,
    /// `UID EXPUNGE` et son ensemble d'UID.
    UidExpunge(Sequence),
    /// `SEARCH` ou `UID SEARCH`.
    Search(response::search::Arguments),
    /// `SORT` ou `UID SORT` (sous-lot 9d).
    Sort(response::sort::Arguments),
    /// `THREAD` ou `UID THREAD` (sous-lot 9d).
    Thread(response::thread::Arguments),
    /// `FETCH` ou `UID FETCH`.
    Fetch(response::fetch::Arguments),
    /// `STORE` ou `UID STORE`.
    Store(response::store::Arguments),
    /// `COPY` ou `UID COPY`.
    Copy(response::copy_move::Arguments),
    /// `MOVE` ou `UID MOVE`.
    Move(response::copy_move::Arguments),
    /// `ID`.
    Id(response::id::Arguments),
    /// `GETQUOTA`.
    GetQuota(response::quota::Arguments),
    /// `GETQUOTAROOT`.
    GetQuotaRoot(response::quota::Arguments),
    /// `SETQUOTA` (arguments non lus : refusé par la session, décision I18).
    SetQuota,
}

impl Request {
    /// Lit les arguments de la commande. L'étiquette est rendue avec le résultat, et portée par
    /// le refus. Le contrôle de l'état de la session (commande permise ou non) appartient à la
    /// session.
    pub fn parse(
        mut self,
        ctx: ParseContext,
    ) -> std::result::Result<(String, ParsedCommand), ParseFailure> {
        let tag = std::mem::take(&mut self.tag);
        let tokens = std::mem::take(&mut self.tokens);
        match parse_command(self.command, tokens, ctx) {
            Ok(command) => Ok((tag, command)),
            Err(error) => Err(ParseFailure { tag, error }),
        }
    }
}

fn parse_command(command: Command, tokens: Vec<Token>, ctx: ParseContext) -> Result<ParsedCommand> {
    let no_arguments = |parsed: ParsedCommand| {
        if tokens.is_empty() {
            Ok(parsed)
        } else {
            Err(syntax("Unexpected arguments."))
        }
    };
    match command {
        Command::Capability => no_arguments(ParsedCommand::Capability),
        Command::Noop => no_arguments(ParsedCommand::Noop),
        Command::Logout => no_arguments(ParsedCommand::Logout),
        Command::StartTls => no_arguments(ParsedCommand::StartTls),
        Command::Namespace => no_arguments(ParsedCommand::Namespace),
        Command::Idle => no_arguments(ParsedCommand::Idle),
        Command::Close => no_arguments(ParsedCommand::Close),
        Command::Unselect => no_arguments(ParsedCommand::Unselect),
        Command::Check => no_arguments(ParsedCommand::Check),
        Command::Expunge(false) => no_arguments(ParsedCommand::Expunge),
        Command::Expunge(true) => {
            let mut tokens = tokens.into_iter();
            let set = sequence_set(tokens.next())?;
            end(tokens)?;
            Ok(ParsedCommand::UidExpunge(set))
        }
        Command::SetQuota => Ok(ParsedCommand::SetQuota),
        Command::Authenticate => authenticate::parse(tokens).map(ParsedCommand::Authenticate),
        Command::Login => login::parse(tokens).map(ParsedCommand::Login),
        Command::Enable => enable::parse(tokens).map(ParsedCommand::Enable),
        Command::Select => select::parse(tokens, ctx).map(ParsedCommand::Select),
        Command::Examine => select::parse(tokens, ctx).map(ParsedCommand::Examine),
        Command::Create => create::parse(tokens, ctx).map(ParsedCommand::Create),
        Command::Delete => mailbox::parse_delete(tokens, ctx).map(ParsedCommand::Delete),
        Command::Rename => rename::parse(tokens, ctx).map(ParsedCommand::Rename),
        Command::Subscribe => mailbox::parse_subscribe(tokens, ctx).map(ParsedCommand::Subscribe),
        Command::Unsubscribe => {
            mailbox::parse_subscribe(tokens, ctx).map(ParsedCommand::Unsubscribe)
        }
        Command::List => list::parse(tokens, ctx).map(ParsedCommand::List),
        Command::Lsub => list::parse_lsub(tokens, ctx).map(ParsedCommand::Lsub),
        Command::Status => status::parse(tokens, ctx).map(ParsedCommand::Status),
        Command::Append => append::parse(tokens, ctx).map(ParsedCommand::Append),
        Command::Search(uid) => search::parse(tokens, ctx, uid).map(ParsedCommand::Search),
        Command::Sort(uid) => sort::parse(tokens, ctx, uid).map(ParsedCommand::Sort),
        Command::Thread(uid) => thread::parse(tokens, ctx, uid).map(ParsedCommand::Thread),
        Command::Fetch(uid) => fetch::parse(tokens, uid).map(ParsedCommand::Fetch),
        Command::Store(uid) => store::parse(tokens, uid).map(ParsedCommand::Store),
        Command::Copy(uid) => copy_move::parse(tokens, ctx, uid).map(ParsedCommand::Copy),
        Command::Move(uid) => copy_move::parse(tokens, ctx, uid).map(ParsedCommand::Move),
        Command::Id => id::parse(tokens).map(ParsedCommand::Id),
        Command::GetQuota => quota::parse_get_quota(tokens).map(ParsedCommand::GetQuota),
        Command::GetQuotaRoot => {
            quota::parse_get_quota_root(tokens, ctx).map(ParsedCommand::GetQuotaRoot)
        }
    }
}

/// Plus aucun jeton attendu.
pub(crate) fn end(mut tokens: impl Iterator<Item = Token>) -> Result<()> {
    match tokens.next() {
        None => Ok(()),
        Some(_) => Err(syntax("Too many arguments.")),
    }
}

/// Argument (atome, chaîne ou littéral) attendu.
pub(crate) fn argument(token: Option<Token>) -> Result<Vec<u8>> {
    token
        .and_then(Token::into_argument)
        .ok_or(syntax("Missing argument."))
}

/// Chaîne UTF-8 (`astring`).
pub(crate) fn string(token: Option<Token>) -> Result<String> {
    String::from_utf8(argument(token)?).map_err(|_| syntax("Invalid UTF-8 in argument."))
}

/// Nom d'un dossier désigné (`mailbox`) : UTF-8 ou UTF-7 modifié selon la session (décision
/// I21), un nom illisible en UTF-7 modifié gardé tel quel ; `INBOX` sans égard à la casse est
/// rendu en capitales (RFC 9051 §5.1).
pub(crate) fn mailbox_name(token: Option<Token>, ctx: ParseContext) -> Result<String> {
    named(token, ctx, false)
}

/// Nom d'un dossier à créer (`CREATE`, nouveau nom de `RENAME`) : UTF-7 modifié strict pour
/// une session rev1.
pub(crate) fn new_mailbox_name(token: Option<Token>, ctx: ParseContext) -> Result<String> {
    named(token, ctx, true)
}

fn named(token: Option<Token>, ctx: ParseContext, strict: bool) -> Result<String> {
    let raw = argument(token)?;
    let name = if ctx.is_utf8() {
        super::utf7::decode_utf8(&raw)?
    } else if strict {
        super::utf7::decode(&raw)?
    } else {
        super::utf7::decode_lenient(&raw)?
    };
    Ok(if name.eq_ignore_ascii_case("INBOX") {
        "INBOX".to_owned()
    } else {
        name
    })
}

/// Ensemble de séquences attendu.
pub(crate) fn sequence_set(token: Option<Token>) -> Result<Sequence> {
    match token {
        Some(Token::Atom(value)) => parse_sequence_set(&value),
        _ => Err(syntax("Missing sequence set.")),
    }
}

/// Nombre décimal (`number`, `number64`).
pub fn parse_number<T: FromStr>(value: &[u8]) -> Result<T> {
    if value.is_empty() || !value.iter().all(u8::is_ascii_digit) {
        return Err(syntax("Expected a number."));
    }
    std::str::from_utf8(value)
        .ok()
        .and_then(|digits| digits.parse::<T>().ok())
        .ok_or(syntax("Expected a number."))
}

/// Nombre attendu dans le jeton suivant.
pub(crate) fn number<T: FromStr>(token: Option<Token>) -> Result<T> {
    match token {
        Some(Token::Atom(value)) => parse_number(&value),
        _ => Err(syntax("Expected a number.")),
    }
}

/// Numéro de modification (RFC 7162 §7 : 63 bits) ; `zero` : `mod-sequence-valzer` (0
/// permis), sinon `mod-sequence-value` (1 au moins).
pub(crate) fn mod_sequence(token: Option<Token>, zero: bool) -> Result<u64> {
    let value = number::<u64>(token)?;
    if value > i64::MAX.unsigned_abs() || (value == 0 && !zero) {
        return Err(syntax("Invalid mod-sequence value."));
    }
    Ok(value)
}

/// Ajoute `value` si elle n'y est pas déjà.
pub(crate) fn push_unique<T: PartialEq>(list: &mut Vec<T>, value: T) {
    if !list.contains(&value) {
        list.push(value);
    }
}
