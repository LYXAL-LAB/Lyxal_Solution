/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8 du programme courrier) : porté de Stalwart `imap-proto`
// (`src/lib.rs`, commit 3adead9, option AGPL de la double licence) ; commandes et codes réduits
// aux extensions du lot 8 (plan §3.2), étiquette en `String`, journal `trc` retiré.

//! Syntaxe IMAP côté serveur (lot 8, plan §4) : IMAP4rev2 (RFC 9051) et IMAP4rev1 (RFC 3501),
//! extensions du plan §3.2.
//!
//! Portée de Stalwart `imap-proto` (décision I1) : les trois crates internes de Stalwart
//! (`trc`, `types`, `utils`) sont remplacés par des types propres ([`ImapParseError`],
//! [`Keyword`], tampons `Vec<u8>`). Le module est **sans base, sans réseau, sans `tokio`, sans
//! logique métier** : il dit si une commande est bien formée et écrit une réponse ; il ne
//! décide pas si un dossier existe.
//!
//! Déroulé type, côté session (`lyxal_mail::imap`) :
//!
//! 1. [`Receiver::ingest`] sur les octets reçus : une commande à la fois, le reste de l'entrée
//!    reste à l'appelant ([`Ingested::consumed`]) ;
//! 2. [`Received::LiteralWanted`] : littéral synchronisé annoncé ; la session répond `+`
//!    ([`response::continuation`]) puis [`Receiver::accept_literal`], ou refuse
//!    ([`Receiver::refuse_literal`], réponse `NO [TOOBIG]` ou `NO [OVERQUOTA]`) sans recevoir un
//!    octet (décision I4) ;
//! 3. [`Received::Request`] : commande complète, lue par [`Request::parse`] (ou l'analyseur
//!    propre à la commande) dans le contexte de la session ([`ParseContext`]) ;
//! 4. après `AUTHENTICATE` sans réponse initiale ou `IDLE` : [`Receiver::expect_line`], puis
//!    [`Received::Line`] (réponse SASL, `DONE`) ;
//! 5. réponses écrites par [`response`] ; un refus de lecture par [`ReceiveError::response`].
//!
//! Bornes (plan §4.3) : [`ImapLimits`] et constantes du module ; `LITERAL-` (RFC 7888).
//!
//! Provenance : Stalwart `imap-proto` porté, voir `SOURCES.md`.

pub mod date;
mod error;
mod flag;
mod limits;
pub mod parser;
pub mod receiver;
pub mod response;
mod sequence;
pub mod thread;
pub mod utf7;

use std::borrow::Cow;

pub use error::{ImapParseError, ParseFailure};
pub use flag::{Flag, Keyword, MAX_KEYWORD_BYTES};
pub use limits::{
    ImapLimits, LimitError, DEFAULT_APPEND_BYTES, DEFAULT_COMMAND_BYTES, DEFAULT_LINE_BYTES,
    MAX_APPEND_BYTES, MAX_COMMAND_BYTES, MAX_LINE_BYTES, MAX_LITERALS_PER_COMMAND,
    MAX_LITERAL_BYTES, MAX_NON_SYNC_LITERAL_BYTES, MAX_SEARCH_DEPTH, MAX_SEARCH_KEYS,
    MAX_SEQUENCE_RANGES, MAX_TAG_BYTES, MIN_APPEND_BYTES, MIN_COMMAND_BYTES, MIN_LINE_BYTES,
    UNAUTHENTICATED_COMMAND_BYTES,
};
pub use parser::{ParseContext, ParsedCommand};
pub use receiver::{
    Ingested, LiteralKind, ReceiveError, ReceiveFailure, Received, Receiver, Request, Token,
};
pub use sequence::{parse_sequence_set, Sequence};

use response::capability::Capability;

/// Commandes reconnues (plan §3.2 du lot 8 ; `SORT` et `THREAD` au sous-lot 9d). Une commande
/// inconnue, ou d'une extension écartée (`GETACL`, `GETMETADATA`, `UNAUTHENTICATE`…, plan
/// §3.3 du lot 8), rend `BAD`. Le
/// booléen des commandes à préfixe `UID` vaut vrai pour la forme `UID …`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Command {
    // Tous états
    /// `CAPABILITY`.
    Capability,
    /// `NOOP`.
    #[default]
    Noop,
    /// `LOGOUT`.
    Logout,

    // Non authentifié
    /// `STARTTLS`.
    StartTls,
    /// `AUTHENTICATE`.
    Authenticate,
    /// `LOGIN`.
    Login,

    // Authentifié
    /// `ENABLE` (RFC 5161).
    Enable,
    /// `SELECT`.
    Select,
    /// `EXAMINE`.
    Examine,
    /// `CREATE`.
    Create,
    /// `DELETE`.
    Delete,
    /// `RENAME`.
    Rename,
    /// `SUBSCRIBE`.
    Subscribe,
    /// `UNSUBSCRIBE`.
    Unsubscribe,
    /// `LIST`.
    List,
    /// `NAMESPACE` (RFC 2342).
    Namespace,
    /// `STATUS`.
    Status,
    /// `APPEND`.
    Append,
    /// `IDLE` (RFC 2177).
    Idle,

    // Sélectionné
    /// `CLOSE`.
    Close,
    /// `UNSELECT` (RFC 3691).
    Unselect,
    /// `EXPUNGE` ou `UID EXPUNGE` (RFC 4315).
    Expunge(bool),
    /// `SEARCH` ou `UID SEARCH`.
    Search(bool),
    /// `SORT` ou `UID SORT` (RFC 5256, RFC 5267, RFC 5957).
    Sort(bool),
    /// `THREAD` ou `UID THREAD` (RFC 5256).
    Thread(bool),
    /// `FETCH` ou `UID FETCH`.
    Fetch(bool),
    /// `STORE` ou `UID STORE`.
    Store(bool),
    /// `COPY` ou `UID COPY`.
    Copy(bool),
    /// `MOVE` ou `UID MOVE` (RFC 6851).
    Move(bool),

    // IMAP4rev1
    /// `LSUB`.
    Lsub,
    /// `CHECK`.
    Check,

    /// `ID` (RFC 2971).
    Id,

    // RFC 9208
    /// `GETQUOTA`.
    GetQuota,
    /// `GETQUOTAROOT`.
    GetQuotaRoot,
    /// `SETQUOTA` : reconnu pour être refusé par la session (décision I18).
    SetQuota,
}

impl Command {
    /// Commande nommée (nom déjà en capitales ASCII), sans ou avec le préfixe `UID` ; `None` si
    /// elle est inconnue, écartée, ou si `UID` précède une commande qui ne l'admet pas.
    pub fn parse(name: &[u8], uid: bool) -> Option<Self> {
        let command = match name {
            b"CAPABILITY" => Command::Capability,
            b"NOOP" => Command::Noop,
            b"LOGOUT" => Command::Logout,
            b"STARTTLS" => Command::StartTls,
            b"AUTHENTICATE" => Command::Authenticate,
            b"LOGIN" => Command::Login,
            b"ENABLE" => Command::Enable,
            b"SELECT" => Command::Select,
            b"EXAMINE" => Command::Examine,
            b"CREATE" => Command::Create,
            b"DELETE" => Command::Delete,
            b"RENAME" => Command::Rename,
            b"SUBSCRIBE" => Command::Subscribe,
            b"UNSUBSCRIBE" => Command::Unsubscribe,
            b"LIST" => Command::List,
            b"NAMESPACE" => Command::Namespace,
            b"STATUS" => Command::Status,
            b"APPEND" => Command::Append,
            b"IDLE" => Command::Idle,
            b"CLOSE" => Command::Close,
            b"UNSELECT" => Command::Unselect,
            b"EXPUNGE" => Command::Expunge(uid),
            b"SEARCH" => Command::Search(uid),
            b"SORT" => Command::Sort(uid),
            b"THREAD" => Command::Thread(uid),
            b"FETCH" => Command::Fetch(uid),
            b"STORE" => Command::Store(uid),
            b"COPY" => Command::Copy(uid),
            b"MOVE" => Command::Move(uid),
            b"LSUB" => Command::Lsub,
            b"CHECK" => Command::Check,
            b"ID" => Command::Id,
            b"GETQUOTA" => Command::GetQuota,
            b"GETQUOTAROOT" => Command::GetQuotaRoot,
            b"SETQUOTA" => Command::SetQuota,
            _ => return None,
        };
        (!uid || command.is_uid()).then_some(command)
    }

    /// Vrai pour la forme `UID …` d'une commande.
    pub fn is_uid(&self) -> bool {
        matches!(
            self,
            Command::Fetch(true)
                | Command::Search(true)
                | Command::Sort(true)
                | Command::Thread(true)
                | Command::Copy(true)
                | Command::Move(true)
                | Command::Store(true)
                | Command::Expunge(true)
        )
    }

    /// Vrai si le récepteur découpe `[`, `]`, `<`, `>` et `.` en jetons (seul `FETCH` en a
    /// besoin : `BODY[1.HEADER]<0.100>`).
    pub fn tokenize_brackets(&self) -> bool {
        matches!(self, Command::Fetch(_))
    }

    /// Nom de la commande, pour la réponse de fin et le journal (`debug`, décision I26).
    pub fn as_str(&self) -> &'static str {
        let message = self.completed_message();
        &message[..message.len() - COMPLETED_SUFFIX.len()]
    }

    /// Texte de la réponse de fin d'une commande réussie (« FETCH completed »).
    pub fn completed_message(&self) -> &'static str {
        match self {
            Command::Capability => "CAPABILITY completed",
            Command::Noop => "NOOP completed",
            Command::Logout => "LOGOUT completed",
            Command::StartTls => "STARTTLS completed",
            Command::Authenticate => "AUTHENTICATE completed",
            Command::Login => "LOGIN completed",
            Command::Enable => "ENABLE completed",
            Command::Select => "SELECT completed",
            Command::Examine => "EXAMINE completed",
            Command::Create => "CREATE completed",
            Command::Delete => "DELETE completed",
            Command::Rename => "RENAME completed",
            Command::Subscribe => "SUBSCRIBE completed",
            Command::Unsubscribe => "UNSUBSCRIBE completed",
            Command::List => "LIST completed",
            Command::Namespace => "NAMESPACE completed",
            Command::Status => "STATUS completed",
            Command::Append => "APPEND completed",
            Command::Idle => "IDLE completed",
            Command::Close => "CLOSE completed",
            Command::Unselect => "UNSELECT completed",
            Command::Expunge(false) => "EXPUNGE completed",
            Command::Search(false) => "SEARCH completed",
            Command::Sort(false) => "SORT completed",
            Command::Thread(false) => "THREAD completed",
            Command::Fetch(false) => "FETCH completed",
            Command::Store(false) => "STORE completed",
            Command::Copy(false) => "COPY completed",
            Command::Move(false) => "MOVE completed",
            Command::Expunge(true) => "UID EXPUNGE completed",
            Command::Search(true) => "UID SEARCH completed",
            Command::Sort(true) => "UID SORT completed",
            Command::Thread(true) => "UID THREAD completed",
            Command::Fetch(true) => "UID FETCH completed",
            Command::Store(true) => "UID STORE completed",
            Command::Copy(true) => "UID COPY completed",
            Command::Move(true) => "UID MOVE completed",
            Command::Lsub => "LSUB completed",
            Command::Check => "CHECK completed",
            Command::Id => "ID completed",
            Command::GetQuota => "GETQUOTA completed",
            Command::GetQuotaRoot => "GETQUOTAROOT completed",
            Command::SetQuota => "SETQUOTA completed",
        }
    }
}

const COMPLETED_SUFFIX: &str = " completed";

/// Version du protocole parlée par la session (décision I20) : rev1 jusqu'à
/// `ENABLE IMAP4rev2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProtocolVersion {
    /// IMAP4rev1 (RFC 3501).
    #[default]
    Rev1,
    /// IMAP4rev2 (RFC 9051).
    Rev2,
}

impl ProtocolVersion {
    /// Vrai pour IMAP4rev2.
    pub fn is_rev2(&self) -> bool {
        matches!(self, ProtocolVersion::Rev2)
    }
}

/// Code de réponse (`resp-text-code`, RFC 9051 §7.1 ; RFC 5530 ; extensions du lot 8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResponseCode {
    /// `ALERT`.
    Alert,
    /// `ALREADYEXISTS`.
    AlreadyExists,
    /// `APPENDUID` (RFC 4315).
    AppendUid {
        /// `UIDVALIDITY` du dossier de destination.
        uid_validity: u32,
        /// UID attribués, croissants.
        uids: Vec<u32>,
    },
    /// `AUTHENTICATIONFAILED`.
    AuthenticationFailed,
    /// `AUTHORIZATIONFAILED`.
    AuthorizationFailed,
    /// `BADCHARSET` (jeux de caractères acceptés : `UTF-8`, `US-ASCII`, puis ceux de
    /// `mail-parser`).
    BadCharset,
    /// `CANNOT`.
    Cannot,
    /// `CAPABILITY` et la liste des capacités.
    Capability(Vec<Capability>),
    /// `CLIENTBUG`.
    ClientBug,
    /// `CLOSED` (RFC 7162 §3.2.11).
    Closed,
    /// `CONTACTADMIN`.
    ContactAdmin,
    /// `COPYUID` (RFC 4315).
    CopyUid {
        /// `UIDVALIDITY` du dossier de destination.
        uid_validity: u32,
        /// UID des sources, dans l'ordre des copies.
        src_uids: Vec<u32>,
        /// UID des copies, dans le même ordre.
        dest_uids: Vec<u32>,
    },
    /// `CORRUPTION`.
    Corruption,
    /// `EXPIRED`.
    Expired,
    /// `EXPUNGEISSUED`.
    ExpungeIssued,
    /// `HASCHILDREN`.
    HasChildren,
    /// `INUSE`.
    InUse,
    /// `LIMIT`.
    Limit,
    /// `NONEXISTENT`.
    NonExistent,
    /// `NOPERM`.
    NoPerm,
    /// `OVERQUOTA`.
    OverQuota,
    /// `PARSE` (erreur de lecture d'un message, RFC 5530 ; jamais pour une commande).
    Parse,
    /// `PERMANENTFLAGS` et la liste des drapeaux ; `\*` si `allow_new`.
    PermanentFlags {
        /// Drapeaux modifiables de façon permanente.
        flags: Vec<Flag>,
        /// Vrai si le client peut créer des mots-clés (`\*`).
        allow_new: bool,
    },
    /// `PRIVACYREQUIRED`.
    PrivacyRequired,
    /// `READ-ONLY`.
    ReadOnly,
    /// `READ-WRITE`.
    ReadWrite,
    /// `SERVERBUG`.
    ServerBug,
    /// `TRYCREATE`.
    TryCreate,
    /// `UIDNEXT`.
    UidNext(u32),
    /// `UIDNOTSTICKY` (RFC 4315).
    UidNotSticky,
    /// `UIDVALIDITY`.
    UidValidity(u32),
    /// `UNAVAILABLE`.
    Unavailable,
    /// `UNKNOWN-CTE` (RFC 3516).
    UnknownCte,
    /// `MODIFIED` (RFC 7162) : numéros ou UID refusés par `UNCHANGEDSINCE`, croissants.
    Modified(Vec<u32>),
    /// `HIGHESTMODSEQ` (RFC 7162).
    HighestModseq(u64),
    /// `NOMODSEQ` (RFC 7162).
    NoModseq,
    /// `MAILBOXID` (RFC 8474).
    MailboxId(response::ObjectId),
    /// `USEATTR` (RFC 6154).
    UseAttr,
    /// `NOTSAVED` (RFC 5182).
    NotSaved,
    /// `TOOBIG` (RFC 7888, RFC 4469).
    TooBig,
}

/// Type d'une réponse d'état.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseType {
    /// `OK`.
    Ok,
    /// `NO`.
    No,
    /// `BAD`.
    Bad,
    /// `PREAUTH` (jamais employé par Lyxal : toute session s'authentifie).
    PreAuth,
    /// `BYE`.
    Bye,
}

/// Réponse d'état (`OK`, `NO`, `BAD`, `BYE`), étiquetée ou non (`*`). Le texte est écrit sans
/// CR, LF ni octet nul ([`StatusResponse::serialize_into`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusResponse {
    /// Étiquette de la commande ; `None` : réponse non étiquetée (`*`).
    pub tag: Option<String>,
    /// Code de réponse.
    pub code: Option<ResponseCode>,
    /// Texte lisible, fixe (jamais une donnée du client, plan §4.3).
    pub message: Cow<'static, str>,
    /// Type de la réponse.
    pub rtype: ResponseType,
}

impl StatusResponse {
    /// `BAD`.
    pub fn bad(message: impl Into<Cow<'static, str>>) -> Self {
        Self::new(ResponseType::Bad, message)
    }

    /// `NO`.
    pub fn no(message: impl Into<Cow<'static, str>>) -> Self {
        Self::new(ResponseType::No, message)
    }

    /// `OK`.
    pub fn ok(message: impl Into<Cow<'static, str>>) -> Self {
        Self::new(ResponseType::Ok, message)
    }

    /// `BYE`.
    pub fn bye(message: impl Into<Cow<'static, str>>) -> Self {
        Self::new(ResponseType::Bye, message)
    }

    /// `OK` de fin d'une commande réussie.
    pub fn completed(command: Command) -> Self {
        Self::ok(command.completed_message())
    }

    /// `NO [CONTACTADMIN]` d'une base indisponible.
    pub fn database_failure() -> Self {
        Self::no("Database failure.").with_code(ResponseCode::ContactAdmin)
    }

    /// Ajoute un code de réponse.
    pub fn with_code(mut self, code: ResponseCode) -> Self {
        self.code = Some(code);
        self
    }

    /// Étiquette la réponse.
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    fn new(rtype: ResponseType, message: impl Into<Cow<'static, str>>) -> Self {
        Self {
            tag: None,
            code: None,
            message: message.into(),
            rtype,
        }
    }
}
