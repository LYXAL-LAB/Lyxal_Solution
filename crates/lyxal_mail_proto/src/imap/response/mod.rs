/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/mod.rs`, commit
// 3adead9). Changements : types des commandes et réponses réduits aux extensions du lot 8 ;
// `OBJECTID` de Stalwart (identifiants base32 de son magasin) remplacé par les identifiants
// textuels de la RFC 8474 ([`ObjectId`]) ; chaînes entre guillemets sans CR ni LF (une chaîne
// qui en porte devient un littéral) ; texte des réponses d'état sans CR, LF ni octet nul ;
// écriture des entiers sans `itoa` ; dates écrites par `time` (module `date`) ; continuation
// `+` et en-tête de littéral pour l'écriture en flux (plan §4.2) ; `trc` retiré.

//! Types des commandes et écriture des réponses (plan §4.2).
//!
//! Chaque réponse s'écrit dans un `Vec<u8>` fourni par l'appelant ; un contenu de grande taille
//! (corps d'un message, `BODY[…]`, `BINARY[…]`) n'est jamais copié ici : l'appelant écrit
//! l'en-tête du littéral ([`write_literal_header`], ou les écrivains de [`fetch`]) puis envoie
//! lui-même les octets, en flux (décision I30).

pub mod append;
pub mod authenticate;
pub mod capability;
pub mod copy_move;
pub mod create;
pub mod delete;
pub mod enable;
pub mod envelope;
pub mod expunge;
pub mod fetch;
pub mod id;
pub mod list;
pub mod login;
pub mod namespace;
pub mod quota;
pub mod rename;
pub mod search;
pub mod select;
pub mod sort;
pub mod status;
pub mod store;
pub mod subscribe;
pub mod thread;

use super::{ResponseCode, ResponseType, StatusResponse};

/// Réponse IMAP écrite dans un tampon.
pub trait ImapResponse {
    /// Écrit la réponse à la suite de `buf`.
    fn serialize_into(&self, buf: &mut Vec<u8>);

    /// Réponse écrite dans un tampon neuf.
    fn serialize(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(128);
        self.serialize_into(&mut buf);
        buf
    }
}

/// Identifiant d'objet (RFC 8474 §4 : `objectid = 1*255(ALPHA / DIGIT / "_" / "-")`) :
/// `MAILBOXID`, `EMAILID`, `THREADID`. La session le dérive des identifiants de la base.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ObjectId(String);

impl ObjectId {
    /// Identifiant contrôlé ; `None` s'il n'est pas un `objectid` valide.
    pub fn new(value: &str) -> Option<Self> {
        Self::is_valid(value.as_bytes()).then(|| Self(value.to_owned()))
    }

    /// Vrai si `value` est un `objectid` valide.
    pub fn is_valid(value: &[u8]) -> bool {
        !value.is_empty()
            && value.len() <= 255
            && value
                .iter()
                .all(|&b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    }

    /// Texte de l'identifiant.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Écrit `(identifiant)`.
    pub fn serialize_parenthesized(&self, buf: &mut Vec<u8>) {
        buf.push(b'(');
        buf.extend_from_slice(self.0.as_bytes());
        buf.push(b')');
    }
}

/// Octets qui imposent l'échappement dans une chaîne entre guillemets.
const fn byte_class_table(needles: &[u8]) -> [bool; 256] {
    let mut table = [false; 256];
    let mut pos = 0;
    while pos < needles.len() {
        table[needles[pos] as usize] = true;
        pos += 1;
    }
    table
}

static NEEDS_ESCAPE: [bool; 256] = byte_class_table(b"\\\"");
static NEEDS_LITERAL: [bool; 256] = byte_class_table(b"\r\n\0");

/// Écrit une chaîne entre guillemets, `\` et `"` échappés ; CR, LF et octet nul (interdits dans
/// une chaîne entre guillemets) sont retirés. Pour un texte qui peut en porter, employer
/// [`quoted_or_literal_string`].
pub fn quoted_string(buf: &mut Vec<u8>, text: &str) {
    buf.push(b'"');
    for &ch in text.as_bytes() {
        if NEEDS_LITERAL[ch as usize] {
            continue;
        }
        if NEEDS_ESCAPE[ch as usize] {
            buf.push(b'\\');
        }
        buf.push(ch);
    }
    buf.push(b'"');
}

/// Écrit un nom de dossier : UTF-8 pour une session `IMAP4rev2` ou `UTF8=ACCEPT`, UTF-7
/// modifié sinon (décision I21).
pub fn quoted_mailbox_name(buf: &mut Vec<u8>, name: &str, is_utf8: bool) {
    if is_utf8 {
        quoted_string(buf, name);
    } else {
        quoted_string(buf, &super::utf7::encode(name));
    }
}

/// Écrit `NIL` ou une chaîne entre guillemets.
pub fn quoted_string_or_nil(buf: &mut Vec<u8>, text: Option<&str>) {
    match text {
        Some(text) => quoted_string(buf, text),
        None => buf.extend_from_slice(b"NIL"),
    }
}

/// Écrit une chaîne : entre guillemets si possible, littéral sinon (CR, LF). Les octets nuls
/// sont retirés (interdits hors `literal8`).
pub fn quoted_or_literal_string(buf: &mut Vec<u8>, text: &str) {
    let bytes = text.as_bytes();
    if !bytes.iter().any(|&ch| NEEDS_LITERAL[ch as usize]) {
        quoted_string(buf, text);
    } else {
        let bytes: Vec<u8> = bytes.iter().copied().filter(|&ch| ch != 0).collect();
        if bytes.iter().any(|&ch| ch == b'\r' || ch == b'\n') {
            write_literal(buf, &bytes);
        } else {
            buf.push(b'"');
            for ch in bytes {
                if NEEDS_ESCAPE[ch as usize] {
                    buf.push(b'\\');
                }
                buf.push(ch);
            }
            buf.push(b'"');
        }
    }
}

/// Écrit `NIL` ou une chaîne (guillemets ou littéral).
pub fn quoted_or_literal_string_or_nil(buf: &mut Vec<u8>, text: Option<&str>) {
    match text {
        Some(text) => quoted_or_literal_string(buf, text),
        None => buf.extend_from_slice(b"NIL"),
    }
}

/// Écrit un texte d'en-tête décodé (sujet, nom affiché) : tel quel pour une session UTF-8 ;
/// pour une autre, un texte non ASCII est réencodé en mot encodé RFC 2047
/// (`=?utf-8?B?…?=`), comme Stalwart.
pub fn quoted_or_literal_encoded_string(buf: &mut Vec<u8>, text: &str, is_utf8: bool) {
    if is_utf8 || text.is_ascii() {
        quoted_or_literal_string(buf, text);
    } else {
        use base64::Engine as _;
        let clean: Vec<u8> = text
            .bytes()
            .filter(|&ch| !NEEDS_LITERAL[ch as usize])
            .collect();
        buf.extend_from_slice(b"\"=?utf-8?B?");
        buf.extend_from_slice(
            base64::engine::general_purpose::STANDARD
                .encode(clean)
                .as_bytes(),
        );
        buf.extend_from_slice(b"?=\"");
    }
}

/// Écrit `NIL` ou un texte d'en-tête décodé.
pub fn quoted_or_literal_encoded_string_or_nil(
    buf: &mut Vec<u8>,
    text: Option<&str>,
    is_utf8: bool,
) {
    match text {
        Some(text) => quoted_or_literal_encoded_string(buf, text, is_utf8),
        None => buf.extend_from_slice(b"NIL"),
    }
}

/// Écrit un littéral complet `{n}\r\n` suivi des octets (petits contenus seulement ; un grand
/// contenu s'écrit en flux par [`write_literal_header`]).
pub fn write_literal(buf: &mut Vec<u8>, bytes: &[u8]) {
    write_literal_header(buf, bytes.len() as u64, false);
    buf.extend_from_slice(bytes);
}

/// Écrit l'en-tête d'un littéral de `len` octets (`{len}\r\n`, ou `~{len}\r\n` pour un
/// `literal8` de `BINARY`, RFC 3516) ; l'appelant envoie ensuite exactement `len` octets.
pub fn write_literal_header(buf: &mut Vec<u8>, len: u64, literal8: bool) {
    if literal8 {
        buf.push(b'~');
    }
    buf.push(b'{');
    push_int(buf, len);
    buf.extend_from_slice(b"}\r\n");
}

/// Écrit la continuation `+ texte` (RFC 9051 §7.5) ; texte fixe, sans CR ni LF.
pub fn continuation(buf: &mut Vec<u8>, text: &str) {
    buf.extend_from_slice(b"+ ");
    push_text(buf, text);
    buf.extend_from_slice(b"\r\n");
}

/// Écrit un entier décimal.
pub fn push_int(buf: &mut Vec<u8>, value: impl Into<u64>) {
    let mut value: u64 = value.into();
    let mut digits = [0u8; 20];
    let mut pos = digits.len();
    loop {
        pos -= 1;
        // Chiffre décimal : toujours inférieur à 10.
        digits[pos] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    buf.extend_from_slice(&digits[pos..]);
}

/// Écrit un texte libre sans CR, LF ni octet nul.
fn push_text(buf: &mut Vec<u8>, text: &str) {
    buf.extend(text.bytes().filter(|&ch| !NEEDS_LITERAL[ch as usize]));
}

/// Écrit une liste croissante de numéros en ensemble compact (`1:3,5`).
pub fn serialize_sequence(buf: &mut Vec<u8>, list: &[u32]) {
    let mut rest = list;
    while let Some((&id, mut tail)) = rest.split_first() {
        push_int(buf, id);
        let mut range_id = id;
        while let Some((&next_id, next_tail)) = tail.split_first() {
            if Some(next_id) != range_id.checked_add(1) {
                break;
            }
            range_id = next_id;
            tail = next_tail;
        }
        if range_id != id {
            buf.push(b':');
            push_int(buf, range_id);
        }
        if !tail.is_empty() {
            buf.push(b',');
        }
        rest = tail;
    }
}

impl ResponseCode {
    /// Écrit le code (sans crochets).
    pub fn serialize(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(match self {
            ResponseCode::AppendUid { uid_validity, uids } => {
                buf.extend_from_slice(b"APPENDUID ");
                push_int(buf, *uid_validity);
                buf.push(b' ');
                serialize_sequence(buf, uids);
                return;
            }
            ResponseCode::Capability(capabilities) => {
                buf.extend_from_slice(b"CAPABILITY");
                for capability in capabilities {
                    buf.push(b' ');
                    capability.serialize(buf);
                }
                return;
            }
            ResponseCode::CopyUid {
                uid_validity,
                src_uids,
                dest_uids,
            } => {
                buf.extend_from_slice(b"COPYUID ");
                push_int(buf, *uid_validity);
                buf.push(b' ');
                serialize_sequence(buf, src_uids);
                buf.push(b' ');
                serialize_sequence(buf, dest_uids);
                return;
            }
            ResponseCode::PermanentFlags { flags, allow_new } => {
                buf.extend_from_slice(b"PERMANENTFLAGS (");
                super::flag::write_list(buf, flags);
                if *allow_new {
                    if !flags.is_empty() {
                        buf.push(b' ');
                    }
                    buf.extend_from_slice(b"\\*");
                }
                buf.push(b')');
                return;
            }
            ResponseCode::UidNext(uid) => {
                buf.extend_from_slice(b"UIDNEXT ");
                push_int(buf, *uid);
                return;
            }
            ResponseCode::UidValidity(uid_validity) => {
                buf.extend_from_slice(b"UIDVALIDITY ");
                push_int(buf, *uid_validity);
                return;
            }
            ResponseCode::Modified(ids) => {
                buf.extend_from_slice(b"MODIFIED ");
                serialize_sequence(buf, ids);
                return;
            }
            ResponseCode::HighestModseq(modseq) => {
                buf.extend_from_slice(b"HIGHESTMODSEQ ");
                push_int(buf, *modseq);
                return;
            }
            ResponseCode::MailboxId(id) => {
                buf.extend_from_slice(b"MAILBOXID ");
                id.serialize_parenthesized(buf);
                return;
            }
            other => other.as_str().as_bytes(),
        });
    }

    /// Nom du code, sans ses arguments.
    pub fn as_str(&self) -> &'static str {
        match self {
            ResponseCode::Alert => "ALERT",
            ResponseCode::AlreadyExists => "ALREADYEXISTS",
            ResponseCode::AppendUid { .. } => "APPENDUID",
            ResponseCode::AuthenticationFailed => "AUTHENTICATIONFAILED",
            ResponseCode::AuthorizationFailed => "AUTHORIZATIONFAILED",
            ResponseCode::BadCharset => "BADCHARSET",
            ResponseCode::Cannot => "CANNOT",
            ResponseCode::Capability(_) => "CAPABILITY",
            ResponseCode::ClientBug => "CLIENTBUG",
            ResponseCode::Closed => "CLOSED",
            ResponseCode::ContactAdmin => "CONTACTADMIN",
            ResponseCode::CopyUid { .. } => "COPYUID",
            ResponseCode::Corruption => "CORRUPTION",
            ResponseCode::Expired => "EXPIRED",
            ResponseCode::ExpungeIssued => "EXPUNGEISSUED",
            ResponseCode::HasChildren => "HASCHILDREN",
            ResponseCode::InUse => "INUSE",
            ResponseCode::Limit => "LIMIT",
            ResponseCode::NonExistent => "NONEXISTENT",
            ResponseCode::NoPerm => "NOPERM",
            ResponseCode::OverQuota => "OVERQUOTA",
            ResponseCode::Parse => "PARSE",
            ResponseCode::PermanentFlags { .. } => "PERMANENTFLAGS",
            ResponseCode::PrivacyRequired => "PRIVACYREQUIRED",
            ResponseCode::ReadOnly => "READ-ONLY",
            ResponseCode::ReadWrite => "READ-WRITE",
            ResponseCode::ServerBug => "SERVERBUG",
            ResponseCode::TryCreate => "TRYCREATE",
            ResponseCode::UidNext(_) => "UIDNEXT",
            ResponseCode::UidNotSticky => "UIDNOTSTICKY",
            ResponseCode::UidValidity(_) => "UIDVALIDITY",
            ResponseCode::Unavailable => "UNAVAILABLE",
            ResponseCode::UnknownCte => "UNKNOWN-CTE",
            ResponseCode::Modified(_) => "MODIFIED",
            ResponseCode::HighestModseq(_) => "HIGHESTMODSEQ",
            ResponseCode::NoModseq => "NOMODSEQ",
            ResponseCode::MailboxId(_) => "MAILBOXID",
            ResponseCode::UseAttr => "USEATTR",
            ResponseCode::NotSaved => "NOTSAVED",
            ResponseCode::TooBig => "TOOBIG",
        }
    }
}

impl ResponseType {
    /// Nom du type.
    pub fn as_str(&self) -> &'static str {
        match self {
            ResponseType::Ok => "OK",
            ResponseType::No => "NO",
            ResponseType::Bad => "BAD",
            ResponseType::PreAuth => "PREAUTH",
            ResponseType::Bye => "BYE",
        }
    }
}

impl StatusResponse {
    /// Écrit la réponse ; le texte est écrit sans CR, LF ni octet nul.
    pub fn serialize_into(&self, buf: &mut Vec<u8>) {
        match &self.tag {
            Some(tag) => buf.extend_from_slice(tag.as_bytes()),
            None => buf.push(b'*'),
        }
        buf.push(b' ');
        buf.extend_from_slice(self.rtype.as_str().as_bytes());
        buf.push(b' ');
        if let Some(code) = &self.code {
            buf.push(b'[');
            code.serialize(buf);
            buf.extend_from_slice(b"] ");
        }
        push_text(buf, &self.message);
        buf.extend_from_slice(b"\r\n");
    }

    /// Réponse écrite dans un tampon neuf.
    pub fn into_bytes(self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(64 + self.message.len());
        self.serialize_into(&mut buf);
        buf
    }
}
