/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/capability.rs`,
// commit 3adead9) ; capacités réduites à celles du plan §3.2 (décisions I3, I4) : `LITERAL-`
// au lieu de `LITERAL+`, `AUTH=PLAIN` seul, `APPENDLIMIT=` (RFC 7889) et `OBJECTID` (RFC 8474)
// ajoutés ; listes par moment de la session (port 143 avant TLS, avant authentification,
// après authentification). Sous-lot 9d : `SORT`, `SORT=DISPLAY`, `ESORT`,
// `THREAD=ORDEREDSUBJECT`, `THREAD=REFERENCES`.

//! `CAPABILITY` (RFC 9051 §6.1.1) et capacités annoncées.

use super::{push_int, ImapResponse};

/// Capacité annoncée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    /// `IMAP4rev2`.
    Imap4rev2,
    /// `IMAP4rev1`.
    Imap4rev1,
    /// `STARTTLS`.
    StartTls,
    /// `LOGINDISABLED`.
    LoginDisabled,
    /// `AUTH=PLAIN`.
    AuthPlain,
    /// `SASL-IR` (RFC 4959).
    SaslIr,
    /// `LITERAL-` (RFC 7888, décision I4).
    LiteralMinus,
    /// `ID` (RFC 2971).
    Id,
    /// `ENABLE` (RFC 5161).
    Enable,
    /// `IDLE` (RFC 2177).
    Idle,
    /// `NAMESPACE` (RFC 2342).
    Namespace,
    /// `CHILDREN` (RFC 3348).
    Children,
    /// `UNSELECT` (RFC 3691).
    Unselect,
    /// `UIDPLUS` (RFC 4315).
    UidPlus,
    /// `MOVE` (RFC 6851).
    Move,
    /// `ESEARCH` (RFC 4731).
    ESearch,
    /// `SEARCHRES` (RFC 5182).
    SearchRes,
    /// `WITHIN` (RFC 5032).
    Within,
    /// `BINARY` (RFC 3516).
    Binary,
    /// `LIST-EXTENDED` (RFC 5258).
    ListExtended,
    /// `LIST-STATUS` (RFC 5819).
    ListStatus,
    /// `SPECIAL-USE` (RFC 6154).
    SpecialUse,
    /// `CREATE-SPECIAL-USE` (RFC 6154).
    CreateSpecialUse,
    /// `STATUS=SIZE` (RFC 8438).
    StatusSize,
    /// `CONDSTORE` (RFC 7162).
    CondStore,
    /// `QRESYNC` (RFC 7162).
    QResync,
    /// `QUOTA` (RFC 9208).
    Quota,
    /// `QUOTA=RES-STORAGE` (RFC 9208).
    QuotaResStorage,
    /// `APPENDLIMIT=<n>` (RFC 7889).
    AppendLimit(u32),
    /// `UTF8=ACCEPT` (RFC 6855).
    Utf8Accept,
    /// `OBJECTID` (RFC 8474).
    ObjectId,
    /// `SORT` (RFC 5256, sous-lot 9d).
    Sort,
    /// `SORT=DISPLAY` (RFC 5957).
    SortDisplay,
    /// `ESORT` (RFC 5267).
    ESort,
    /// `THREAD=ORDEREDSUBJECT` (RFC 5256).
    ThreadOrderedSubject,
    /// `THREAD=REFERENCES` (RFC 5256).
    ThreadReferences,
}

impl Capability {
    /// Écrit la capacité.
    pub fn serialize(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(match self {
            Capability::AppendLimit(limit) => {
                buf.extend_from_slice(b"APPENDLIMIT=");
                push_int(buf, *limit);
                return;
            }
            Capability::Imap4rev2 => b"IMAP4rev2",
            Capability::Imap4rev1 => b"IMAP4rev1",
            Capability::StartTls => b"STARTTLS",
            Capability::LoginDisabled => b"LOGINDISABLED",
            Capability::AuthPlain => b"AUTH=PLAIN",
            Capability::SaslIr => b"SASL-IR",
            Capability::LiteralMinus => b"LITERAL-",
            Capability::Id => b"ID",
            Capability::Enable => b"ENABLE",
            Capability::Idle => b"IDLE",
            Capability::Namespace => b"NAMESPACE",
            Capability::Children => b"CHILDREN",
            Capability::Unselect => b"UNSELECT",
            Capability::UidPlus => b"UIDPLUS",
            Capability::Move => b"MOVE",
            Capability::ESearch => b"ESEARCH",
            Capability::SearchRes => b"SEARCHRES",
            Capability::Within => b"WITHIN",
            Capability::Binary => b"BINARY",
            Capability::ListExtended => b"LIST-EXTENDED",
            Capability::ListStatus => b"LIST-STATUS",
            Capability::SpecialUse => b"SPECIAL-USE",
            Capability::CreateSpecialUse => b"CREATE-SPECIAL-USE",
            Capability::StatusSize => b"STATUS=SIZE",
            Capability::CondStore => b"CONDSTORE",
            Capability::QResync => b"QRESYNC",
            Capability::Quota => b"QUOTA",
            Capability::QuotaResStorage => b"QUOTA=RES-STORAGE",
            Capability::Utf8Accept => b"UTF8=ACCEPT",
            Capability::ObjectId => b"OBJECTID",
            Capability::Sort => b"SORT",
            Capability::SortDisplay => b"SORT=DISPLAY",
            Capability::ESort => b"ESORT",
            Capability::ThreadOrderedSubject => b"THREAD=ORDEREDSUBJECT",
            Capability::ThreadReferences => b"THREAD=REFERENCES",
        });
    }

    /// Port 143 avant `STARTTLS` : aucun `AUTH=`, `LOGINDISABLED` (RFC 9051 §6.2.3).
    pub fn before_tls() -> Vec<Capability> {
        vec![
            Capability::Imap4rev2,
            Capability::Imap4rev1,
            Capability::StartTls,
            Capability::LoginDisabled,
            Capability::LiteralMinus,
            Capability::Id,
            Capability::Enable,
        ]
    }

    /// Port 993, ou 143 après `STARTTLS`, avant authentification.
    pub fn before_authentication() -> Vec<Capability> {
        vec![
            Capability::Imap4rev2,
            Capability::Imap4rev1,
            Capability::AuthPlain,
            Capability::SaslIr,
            Capability::LiteralMinus,
            Capability::Id,
            Capability::Enable,
        ]
    }

    /// Après authentification (plan §3.2 du lot 8 ; tri et fils du lot 9, §5.3),
    /// `APPENDLIMIT` de l'organisation. La session retire
    /// celles qu'un sous-lot ne sert pas encore (`CONDSTORE`, `QRESYNC`, `IDLE` avant 8d).
    pub fn authenticated(append_limit: u32) -> Vec<Capability> {
        vec![
            Capability::Imap4rev2,
            Capability::Imap4rev1,
            Capability::LiteralMinus,
            Capability::Id,
            Capability::Enable,
            Capability::Idle,
            Capability::Namespace,
            Capability::Children,
            Capability::Unselect,
            Capability::UidPlus,
            Capability::Move,
            Capability::ESearch,
            Capability::SearchRes,
            Capability::Within,
            Capability::Binary,
            Capability::ListExtended,
            Capability::ListStatus,
            Capability::SpecialUse,
            Capability::CreateSpecialUse,
            Capability::StatusSize,
            Capability::CondStore,
            Capability::QResync,
            Capability::Quota,
            Capability::QuotaResStorage,
            Capability::AppendLimit(append_limit),
            Capability::Utf8Accept,
            Capability::ObjectId,
            Capability::Sort,
            Capability::SortDisplay,
            Capability::ESort,
            Capability::ThreadOrderedSubject,
            Capability::ThreadReferences,
        ]
    }
}

/// Réponse `* CAPABILITY …`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// Capacités annoncées.
    pub capabilities: Vec<Capability>,
}

impl ImapResponse for Response {
    fn serialize_into(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(b"* CAPABILITY");
        for capability in &self.capabilities {
            buf.push(b' ');
            capability.serialize(buf);
        }
        buf.extend_from_slice(b"\r\n");
    }
}
