// SPDX-License-Identifier: AGPL-3.0-only

//! Oracle différentiel de la syntaxe IMAP de Lyxal (plan du lot 8 du courrier, §4.5, décision
//! I27 ; sous-lot 8e), lancé à la main :
//!
//! 1. **Réponses** : chaque réponse écrite par `lyxal_mail_proto::imap::response` (états et
//!    codes, capacités, `SELECT`, `LIST`, `STATUS`, `SEARCH`, `ESEARCH`, `SORT`, `THREAD`
//!    (sous-lot 9d), `EXPUNGE`, `VANISHED`,
//!    `QUOTA`, `FETCH` de chaque élément, `ENVELOPE` et `BODYSTRUCTURE` de chaque message du
//!    corpus MIME de `tests/corpus`, en UTF-7 modifié et en UTF-8) est relue par
//!    `imap-codec` 1.0.0, qui doit la consommer entière ;
//! 2. **Commandes** : des commandes de logiciels et des commandes fautives sont lues par les
//!    deux analyseurs (`lyxal_mail_proto::imap::Receiver` puis l'analyseur de la commande, et
//!    `imap-codec`), qui doivent les accepter ou les refuser ensemble.
//!
//! `imap-codec` 1.0.0 ne connaît qu'une partie des extensions annoncées par Lyxal : une réponse
//! d'une extension qu'il ignore (liste [`UNKNOWN_TO_CODEC`]) est notée « hors d'imap-codec »,
//! pas en échec. Sortie : un résumé, chaque désaccord, code de sortie 1 s'il y en a.

use std::path::PathBuf;

use imap_codec::decode::{Decoder, ResponseDecodeError};
use imap_codec::{CommandCodec, GreetingCodec, ResponseCodec};
use lyxal_mail_proto::imap::date::parse_date_time;
use lyxal_mail_proto::imap::response::capability::{self, Capability};
use lyxal_mail_proto::imap::response::enable::{self, Enableable};
use lyxal_mail_proto::imap::response::expunge::{self, Vanished};
use lyxal_mail_proto::imap::response::fetch::{DataItem, FetchItem, Rfc822Kind, Section};
use lyxal_mail_proto::imap::response::list::{self, Attribute, ListItem};
use lyxal_mail_proto::imap::response::quota::{self, QuotaItem};
use lyxal_mail_proto::imap::response::status::{Status, StatusItem, StatusValue};
use lyxal_mail_proto::imap::response::{continuation, id, namespace, search, select, sort, thread};
use lyxal_mail_proto::imap::thread::ThreadTree;
use lyxal_mail_proto::imap::response::{ImapResponse, ObjectId};
use lyxal_mail_proto::imap::{
    Command, Flag, ImapLimits, Keyword, ParseContext, ProtocolVersion, Received, Receiver,
    ResponseCode, StatusResponse,
};
use lyxal_mail_proto::mime::{self, MimeLimits};

/// Marques des réponses d'extensions qu'imap-codec 1.0.0 ne lit pas, avec leur raison. Relevé
/// à l'écriture de l'outil (sous-lot 8e), à reconfirmer à chaque version d'imap-codec.
const UNKNOWN_TO_CODEC: &[(&str, &str)] = &[
    ("* ESEARCH", "ESEARCH, RFC 4731"),
    ("* VANISHED", "VANISHED, RFC 7162 §3.2.10"),
    ("* ID ", "ID, RFC 2971"),
    ("* NAMESPACE", "NAMESPACE, RFC 2342"),
    ("\"CHILDINFO\"", "données étendues de LIST, RFC 5258"),
    ("\"OLDNAME\"", "OLDNAME, RFC 9051 §6.3.9.7"),
    ("MODSEQ (", "MODSEQ de FETCH, RFC 7162 §3.1.4"),
    ("(MODSEQ ", "MODSEQ de SEARCH, RFC 7162 §3.1.5"),
    (
        "HIGHESTMODSEQ ",
        "HIGHESTMODSEQ de STATUS, RFC 7162 §3.1.2.2",
    ),
    (" SIZE ", "STATUS=SIZE, RFC 8438"),
    ("MAILBOXID", "OBJECTID, RFC 8474"),
    ("EMAILID", "OBJECTID, RFC 8474"),
    ("BINARY", "BINARY, RFC 3516"),
    ("* SORT", "SORT, RFC 5256 (imap-codec 1.0.0 : aucune extension de tri)"),
    ("* THREAD", "THREAD, RFC 5256 (imap-codec 1.0.0 : aucune extension de fil)"),
];

/// Commandes d'extensions qu'imap-codec 1.0.0 ne lit pas (comparaison sans objet), et refus
/// voulus de Lyxal, plus strict que lui ; marque et raison.
const COMMANDS_APART: &[(&str, &str)] = &[
    ("(CONDSTORE)", "hors d'imap-codec : paramètre CONDSTORE de SELECT, RFC 7162 §3.1.8"),
    ("SEARCH MODSEQ", "hors d'imap-codec : critère MODSEQ, RFC 7162 §3.1.5"),
    ("CHANGEDSINCE", "hors d'imap-codec : CHANGEDSINCE, RFC 7162 §3.1.4.1"),
    ("\\Inconnu", "refus voulu de Lyxal : drapeau système inconnu (flag-extension) refusé par BAD (RFC 9051 §2.3.2 : seul un serveur futur en définira)"),
    ("STATUS INBOX ()", "refus voulu de Lyxal : la grammaire de STATUS exige un élément (RFC 9051 §9)"),
    ("SORT (", "hors d'imap-codec : SORT, RFC 5256"),
    ("SORT RETURN", "hors d'imap-codec : ESORT, RFC 5267"),
    ("THREAD ", "hors d'imap-codec : THREAD, RFC 5256"),
];

/// Raison pour laquelle imap-codec 1.0.0 ne lit pas `bytes`, si elle est connue.
fn outside_reason(bytes: &[u8]) -> Option<&'static str> {
    let text = String::from_utf8_lossy(bytes);
    UNKNOWN_TO_CODEC
        .iter()
        .find(|(mark, _)| text.contains(mark))
        .map(|(_, reason)| *reason)
        .or_else(|| (!bytes.is_ascii()).then_some("octets non ASCII, UTF8=ACCEPT, RFC 6855"))
}

struct Report {
    accepted: usize,
    outside: Vec<String>,
    failures: Vec<String>,
}

fn printable(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let short: String = text.chars().take(160).collect();
    short.replace('\r', "\\r").replace('\n', "\\n")
}

impl Report {
    /// Relit une suite de réponses : ligne par ligne sans littéral, d'un bloc sinon (un refus
    /// arrête la relecture du bloc). Une réponse d'extension inconnue d'imap-codec est notée à
    /// part, avec sa raison.
    fn responses(&mut self, name: &str, bytes: &[u8]) {
        let has_literal = bytes.windows(3).any(|window| window == b"}\r\n");
        let units: Vec<&[u8]> = if has_literal {
            vec![bytes]
        } else {
            bytes.split_inclusive(|byte| *byte == b'\n').collect()
        };
        for unit in units {
            let mut rest = unit;
            while !rest.is_empty() {
                match ResponseCodec::default().decode(rest) {
                    Ok((remaining, _)) => {
                        self.accepted += 1;
                        rest = remaining;
                    }
                    Err(error) => {
                        let entry = format!("{name} : {error:?} : {}", printable(rest));
                        match outside_reason(rest) {
                            Some(reason) if !matches!(error, ResponseDecodeError::Incomplete) => {
                                self.outside.push(format!("{entry} ({reason})"));
                            }
                            _ => self.failures.push(entry),
                        }
                        break;
                    }
                }
            }
        }
    }

    fn response(&mut self, name: &str, response: &dyn ImapResponse) {
        self.responses(name, &response.serialize());
    }

    fn status(&mut self, name: &str, response: StatusResponse) {
        self.responses(name, &response.into_bytes());
    }
}

/// Commande lue par Lyxal (récepteur authentifié, littéraux synchronisés acceptés).
fn lyxal_accepts(input: &[u8], version: ProtocolVersion) -> bool {
    let mut receiver = Receiver::new(&ImapLimits::default());
    receiver.set_authenticated(true);
    let mut rest = input;
    loop {
        let ingested = receiver.ingest(rest);
        rest = &rest[ingested.consumed..];
        match ingested.item {
            Some(Ok(Received::LiteralWanted { .. })) => receiver.accept_literal(),
            Some(Ok(Received::Request(request))) => {
                let ctx = ParseContext {
                    version,
                    ..ParseContext::default()
                };
                return request.parse(ctx).is_ok();
            }
            Some(_) => return false,
            None if rest.is_empty() => return false,
            None => {}
        }
    }
}

/// Commande lue par imap-codec ; `None` : littéral à accepter (non comparé).
fn codec_accepts(input: &[u8]) -> Option<bool> {
    match CommandCodec::default().decode(input) {
        Ok((rest, _)) => Some(rest.is_empty()),
        Err(imap_codec::decode::CommandDecodeError::LiteralFound { .. }) => None,
        Err(_) => Some(false),
    }
}

fn corpus() -> Vec<(String, Vec<u8>)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus");
    let mut files = Vec::new();
    let mut folders = vec![root];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "eml") {
                if let Ok(bytes) = std::fs::read(&path) {
                    files.push((path.display().to_string(), bytes));
                }
            }
        }
    }
    files.sort();
    files
}

fn status_responses(report: &mut Report) {
    let codes = vec![
        ResponseCode::Alert,
        ResponseCode::AlreadyExists,
        ResponseCode::AppendUid {
            uid_validity: 38_505,
            uids: vec![3955],
        },
        ResponseCode::AuthenticationFailed,
        ResponseCode::BadCharset,
        ResponseCode::Cannot,
        ResponseCode::Capability(Capability::authenticated(52_428_800)),
        ResponseCode::Closed,
        ResponseCode::CopyUid {
            uid_validity: 38_505,
            src_uids: vec![304, 319, 320, 321],
            dest_uids: vec![3956, 3957, 3958, 3959],
        },
        ResponseCode::ExpungeIssued,
        ResponseCode::HasChildren,
        ResponseCode::Limit,
        ResponseCode::NonExistent,
        ResponseCode::NoPerm,
        ResponseCode::OverQuota,
        ResponseCode::Parse,
        ResponseCode::PermanentFlags {
            flags: vec![Flag::Seen, Flag::Deleted],
            allow_new: true,
        },
        ResponseCode::PrivacyRequired,
        ResponseCode::ReadOnly,
        ResponseCode::ReadWrite,
        ResponseCode::ServerBug,
        ResponseCode::TryCreate,
        ResponseCode::UidNext(4392),
        ResponseCode::UidValidity(3_857_529_045),
        ResponseCode::Unavailable,
        ResponseCode::UnknownCte,
        ResponseCode::Modified(vec![7, 9, 10, 11]),
        ResponseCode::HighestModseq(715_194_045_007),
        ResponseCode::NoModseq,
        ResponseCode::MailboxId(
            ObjectId::new("F2212ea87-6097")
                .unwrap_or_else(|| unreachable!("identifiant d'objet valide")),
        ),
    ];
    for code in codes {
        let name = format!("code {}", code.as_str());
        report.status(
            &name,
            StatusResponse::ok("Done.")
                .with_code(code.clone())
                .with_tag("A1"),
        );
        report.status(&name, StatusResponse::no("Refused.").with_code(code));
    }
    for command in [
        Command::Fetch(true),
        Command::Search(false),
        Command::Store(true),
        Command::Select,
        Command::Logout,
    ] {
        report.status(
            "état étiqueté",
            StatusResponse::completed(command).with_tag("a.1"),
        );
    }
    report.status(
        "BAD",
        StatusResponse::bad("Invalid arguments.").with_tag("x"),
    );
    report.status("BYE", StatusResponse::bye("Logging out."));
    let mut greeting = Vec::new();
    StatusResponse::ok("IMAP4rev2 server ready.")
        .with_code(ResponseCode::Capability(Capability::before_tls()))
        .serialize_into(&mut greeting);
    match GreetingCodec::default().decode(&greeting) {
        Ok((rest, _)) if rest.is_empty() => report.accepted += 1,
        other => report
            .failures
            .push(format!("salutation : {other:?} : {}", printable(&greeting))),
    }
    let mut buf = Vec::new();
    continuation(&mut buf, "Ready for literal data.");
    report.responses("continuation", &buf);
}

fn mailbox_responses(report: &mut Report) {
    for capabilities in [
        Capability::before_tls(),
        Capability::before_authentication(),
        Capability::authenticated(52_428_800),
    ] {
        report.response("CAPABILITY", &capability::Response { capabilities });
    }
    report.response(
        "ENABLED",
        &enable::Response {
            enabled: vec![
                Enableable::CondStore,
                Enableable::QResync,
                Enableable::Utf8Accept,
            ],
        },
    );
    report.response("NAMESPACE", &namespace::Response);
    report.response("ID", &id::Response);
    let keyword = Keyword::new("$Forwarded")
        .map(Flag::Keyword)
        .unwrap_or(Flag::Draft);
    let rev1 = select::Response {
        total_messages: 172,
        flags: vec![
            Flag::Answered,
            Flag::Flagged,
            Flag::Deleted,
            Flag::Seen,
            Flag::Draft,
            keyword,
        ],
        permanent_flags: vec![Flag::Deleted, Flag::Seen],
        allow_new_keywords: true,
        uid_validity: 3_857_529_045,
        uid_next: 4392,
        highest_modseq: None,
        condstore: true,
        mailbox_id: None,
        list_item: None,
        is_rev2: false,
        is_utf8: false,
        closed_previous: true,
    };
    report.response("SELECT (rev1)", &rev1);
    let rev2 = select::Response {
        highest_modseq: Some(715_194_045_007),
        is_rev2: true,
        closed_previous: false,
        list_item: Some(ListItem::new("INBOX")),
        mailbox_id: ObjectId::new("Mbx-1"),
        ..rev1
    };
    report.response("SELECT (rev2)", &rev2);
    let mut sent = ListItem::new("Envoyés");
    sent.attributes = vec![
        Attribute::HasNoChildren,
        Attribute::Sent,
        Attribute::Subscribed,
    ];
    let mut renamed = ListItem::new("Projets/2026 \"x\"");
    renamed.old_name = Some("Projets/2025".to_owned());
    renamed.child_info_subscribed = true;
    let mut gone = ListItem::new("Ancien");
    gone.attributes = vec![Attribute::NonExistent, Attribute::Subscribed];
    let status = StatusItem {
        mailbox_name: "Envoyés".to_owned(),
        items: vec![
            (Status::Messages, StatusValue::Number(231)),
            (Status::UidNext, StatusValue::Number(44_292)),
            (Status::UidValidity, StatusValue::Number(1)),
            (Status::Unseen, StatusValue::Number(3)),
            (Status::HighestModSeq, StatusValue::Number(7_011_231_777)),
        ],
    };
    for (is_utf8, is_lsub) in [(false, false), (true, false), (false, true)] {
        report.response(
            "LIST",
            &list::Response {
                is_utf8,
                is_lsub,
                list_items: vec![sent.clone(), renamed.clone(), gone.clone()],
                status_items: vec![status.clone()],
            },
        );
    }
    let extended = StatusItem {
        mailbox_name: "INBOX".to_owned(),
        items: vec![
            (Status::Size, StatusValue::Number(1_234_567)),
            (Status::Deleted, StatusValue::Number(2)),
            (
                Status::MailboxId,
                StatusValue::ObjectId(
                    ObjectId::new("Mbx-1")
                        .unwrap_or_else(|| unreachable!("identifiant d'objet valide")),
                ),
            ),
        ],
    };
    report.response(
        "STATUS (SIZE DELETED MAILBOXID)",
        &list::Response {
            is_utf8: false,
            is_lsub: false,
            list_items: Vec::new(),
            status_items: vec![extended],
        },
    );
    report.response(
        "QUOTA",
        &quota::Response {
            quota_root: Some(("INBOX".to_owned(), vec![String::new()])),
            quotas: vec![QuotaItem {
                root: String::new(),
                used_bytes: 10 * 1024,
                limit_bytes: 512 * 1024,
            }],
            is_utf8: false,
        },
    );
}

fn search_responses(report: &mut Report) {
    for (is_esearch, is_uid, min, max, count, modseq) in [
        (false, false, None, None, None, None),
        (false, true, None, None, None, Some(917_162_500)),
        (true, true, Some(2), Some(33), Some(10), None),
        (true, false, None, None, Some(0), None),
    ] {
        let response = search::Response {
            is_uid,
            is_esearch,
            ids: if count == Some(0) {
                Vec::new()
            } else {
                vec![2, 10, 11, 12, 33]
            },
            min,
            max,
            count,
            highest_modseq: modseq,
        };
        let mut buf = Vec::new();
        response.serialize_into(&mut buf, "A282");
        report.responses("SEARCH", &buf);
    }
    // SORT et ESORT (sous-lot 9d) : ordre du tri gardé
    for (is_esearch, modseq) in [(false, None), (false, Some(917_162_500)), (true, None)] {
        let mut buf = Vec::new();
        sort::Response {
            is_uid: true,
            is_esearch,
            ids: vec![33, 2, 10, 12, 11],
            min: is_esearch.then_some(33),
            max: is_esearch.then_some(11),
            count: is_esearch.then_some(5),
            highest_modseq: modseq,
        }
        .serialize_into(&mut buf, "A283");
        report.responses("SORT", &buf);
    }
    // THREAD : exemples de la RFC 5256 §4
    let leaf = |id| ThreadTree {
        id: Some(id),
        children: Vec::new(),
    };
    let mut buf = Vec::new();
    thread::Response {
        threads: vec![
            leaf(2),
            ThreadTree {
                id: Some(3),
                children: vec![ThreadTree {
                    id: Some(6),
                    children: vec![
                        ThreadTree {
                            id: Some(4),
                            children: vec![leaf(23)],
                        },
                        ThreadTree {
                            id: Some(44),
                            children: vec![ThreadTree {
                                id: Some(7),
                                children: vec![leaf(96)],
                            }],
                        },
                    ],
                }],
            },
            ThreadTree {
                id: None,
                children: vec![leaf(3), leaf(5)],
            },
        ],
    }
    .serialize_into(&mut buf);
    report.responses("THREAD", &buf);
    report.response(
        "EXPUNGE",
        &expunge::Response {
            use_vanished: false,
            ids: vec![3, 4, 7, 11],
        },
    );
    report.response(
        "VANISHED",
        &expunge::Response {
            use_vanished: true,
            ids: vec![405, 407, 410, 411],
        },
    );
    report.responses(
        "VANISHED (EARLIER)",
        &Vanished {
            earlier: true,
            uids: vec![41, 43, 44, 45],
        }
        .serialize(),
    );
}

fn fetch_responses(report: &mut Report) {
    let Ok(date) = parse_date_time(b"17-Jul-1996 02:44:25 -0700") else {
        report.failures.push("date d'essai illisible".into());
        return;
    };
    let flags = [Flag::Seen, Flag::Answered];
    let email_id = ObjectId::new("M6d99ac3275bb4e");
    let sections = [Section::HeaderFields {
        not: false,
        fields: vec!["From".to_owned(), "Subject".to_owned()],
    }];
    let item = FetchItem {
        sequence_number: 12,
        items: vec![
            DataItem::Flags(&flags),
            DataItem::InternalDate(date),
            DataItem::Rfc822Size(4286),
            DataItem::Uid(4827),
            DataItem::ModSeq(12_121_231_000),
            DataItem::BodySection {
                sections: &sections,
                origin: None,
                contents: b"From: a\r\nSubject: b\r\n\r\n",
            },
            DataItem::BodySection {
                sections: &[Section::Part { num: 1 }],
                origin: Some(0),
                contents: b"Bonjour\r\n",
            },
            DataItem::Rfc822 {
                kind: Rfc822Kind::Text,
                contents: b"corps",
            },
        ],
    };
    report.response("FETCH (éléments de base)", &item);
    for (index, data) in item.items.into_iter().enumerate() {
        let single = FetchItem {
            sequence_number: 12,
            items: vec![data],
        };
        report.response(&format!("FETCH (élément {index})"), &single);
    }
    let item = FetchItem {
        sequence_number: 3,
        items: vec![
            DataItem::Uid(9),
            DataItem::EmailId(
                email_id
                    .as_ref()
                    .unwrap_or_else(|| unreachable!("objectid")),
            ),
            DataItem::ThreadId(None),
            DataItem::BinarySize {
                sections: &[1, 2],
                size: 30,
            },
            DataItem::Binary {
                sections: &[1],
                origin: None,
                contents: b"\0x",
            },
        ],
    };
    report.response("FETCH (OBJECTID, BINARY)", &item);
    let mut parsed = 0;
    for (name, raw) in corpus() {
        let Ok(message) = mime::parse(&raw, &MimeLimits::default()) else {
            continue;
        };
        parsed += 1;
        for is_utf8 in [false, true] {
            for extensible in [false, true] {
                let item = FetchItem {
                    sequence_number: 1,
                    items: vec![
                        DataItem::Envelope {
                            envelope: &message.envelope,
                            is_utf8,
                        },
                        DataItem::BodyStructure {
                            part: &message.structure,
                            extensible,
                            is_utf8,
                        },
                    ],
                };
                report.response(&format!("FETCH (ENVELOPE BODYSTRUCTURE) de {name}"), &item);
            }
        }
    }
    println!("Corpus MIME : {parsed} messages lus.");
}

fn commands(report: &mut Report) -> usize {
    let commands: &[&[u8]] = &[
        b"a CAPABILITY\r\n",
        b"a NOOP\r\n",
        b"a LOGOUT\r\n",
        b"a LOGIN jean@alpha.test \"mot de passe\"\r\n",
        b"a AUTHENTICATE PLAIN AGplYW4AcGFzcw==\r\n",
        b"a ENABLE CONDSTORE QRESYNC\r\n",
        b"a SELECT INBOX\r\n",
        b"a SELECT \"Envoy&AOk-s\" (CONDSTORE)\r\n",
        b"a EXAMINE INBOX\r\n",
        b"a CREATE Projets/2026\r\n",
        b"a DELETE Projets/2026\r\n",
        b"a RENAME Projets Archives/Projets\r\n",
        b"a SUBSCRIBE Projets\r\n",
        b"a UNSUBSCRIBE Projets\r\n",
        b"a LIST \"\" \"*\"\r\n",
        b"a LIST \"\" %\r\n",
        b"a LSUB \"\" \"*\"\r\n",
        b"a STATUS INBOX (MESSAGES UIDNEXT UIDVALIDITY UNSEEN)\r\n",
        b"a CHECK\r\n",
        b"a CLOSE\r\n",
        b"a UNSELECT\r\n",
        b"a EXPUNGE\r\n",
        b"a IDLE\r\n",
        b"a GETQUOTAROOT INBOX\r\n",
        b"a SEARCH UNSEEN\r\n",
        b"a SEARCH CHARSET UTF-8 FROM \"paul\" SINCE 1-Feb-2026\r\n",
        b"a SEARCH OR SEEN FLAGGED NOT DELETED\r\n",
        b"a UID SEARCH 1:* BODY \"facture\"\r\n",
        b"a SEARCH HEADER X-Ticket 42 LARGER 1000\r\n",
        b"a SEARCH MODSEQ 620162338\r\n",
        b"a SORT (DATE) UTF-8 ALL\r\n",
        b"a UID SORT (REVERSE SUBJECT FROM) US-ASCII SINCE 1-Feb-2026\r\n",
        b"a SORT RETURN (MIN MAX) (DISPLAYFROM) UTF-8 UNSEEN\r\n",
        b"a THREAD REFERENCES UTF-8 ALL\r\n",
        b"a UID THREAD ORDEREDSUBJECT UTF-8 UNSEEN\r\n",
        b"a FETCH 1:* (FLAGS)\r\n",
        b"a FETCH 1 (BODY.PEEK[HEADER.FIELDS (FROM SUBJECT)] BODYSTRUCTURE)\r\n",
        b"a UID FETCH 1:* (UID FLAGS) (CHANGEDSINCE 12345)\r\n",
        b"a FETCH 2 BODY[1.2]<0.1024>\r\n",
        b"a FETCH 1 ALL\r\n",
        b"a FETCH 1 FAST\r\n",
        b"a FETCH 1 FULL\r\n",
        b"a FETCH 1 RFC822.HEADER\r\n",
        b"a STORE 1:3 +FLAGS (\\Seen)\r\n",
        b"a STORE 1 FLAGS.SILENT (\\Deleted $Label1)\r\n",
        b"a UID STORE 4 -FLAGS (\\Flagged)\r\n",
        b"a COPY 1:2 Archives\r\n",
        b"a UID COPY 4,7 Archives\r\n",
        b"a MOVE 1 Archives\r\n",
        b"a UID MOVE 4:9 Archives\r\n",
        b"a APPEND Sent (\\Seen) {5}\r\nHello\r\n",
        // Fautives : les deux analyseurs refusent
        b"a FETCH 0 FLAGS\r\n",
        b"a FETCH 1 (FLAGS\r\n",
        b"a SELECT\r\n",
        b"a LOGIN jean\r\n",
        b"a SEARCH (\r\n",
        b"a SEARCH NOT\r\n",
        b"a SORT DATE UTF-8 ALL\r\n",
        b"a THREAD UTF-8 ALL\r\n",
        b"a STORE 1 +FLAGS (\\Inconnu)\r\n",
        b"a FETCH 1 BODY[0]\r\n",
        b"a COPY 1\r\n",
        b"a STATUS INBOX ()\r\n",
        b"a\r\n",
        b"* NOOP\r\n",
        b"a NOOP extra\r\n",
        b"a FETCH 1:2:3 FLAGS\r\n",
    ];
    let mut compared = 0;
    for command in commands {
        let ours = lyxal_accepts(command, ProtocolVersion::Rev1);
        match codec_accepts(command) {
            Some(theirs) => {
                compared += 1;
                let text = String::from_utf8_lossy(command);
                let apart = COMMANDS_APART
                    .iter()
                    .find(|(mark, _)| text.contains(mark))
                    .map(|(_, reason)| *reason);
                if ours != theirs && apart.is_some() {
                    report.outside.push(format!(
                        "commande : {} : {}",
                        apart.unwrap_or_default(),
                        printable(command)
                    ));
                } else if ours != theirs {
                    report.failures.push(format!(
                        "commande : Lyxal {} , imap-codec {} : {}",
                        if ours { "accepte" } else { "refuse" },
                        if theirs { "accepte" } else { "refuse" },
                        printable(command)
                    ));
                }
            }
            None => report.outside.push(format!(
                "commande à littéral (non comparée) : {}",
                printable(command)
            )),
        }
    }
    compared
}

fn main() {
    let mut report = Report {
        accepted: 0,
        outside: Vec::new(),
        failures: Vec::new(),
    };
    status_responses(&mut report);
    mailbox_responses(&mut report);
    search_responses(&mut report);
    fetch_responses(&mut report);
    let compared = commands(&mut report);
    println!(
        "Réponses relues par imap-codec 1.0.0 : {} acceptées ; {} à part (extension inconnue d'imap-codec, ou refus voulu de Lyxal) ; commandes comparées : {compared}.",
        report.accepted,
        report.outside.len()
    );
    for entry in &report.outside {
        println!("à part : {entry}");
    }
    for entry in &report.failures {
        println!("DÉSACCORD : {entry}");
    }
    println!("Désaccords : {}.", report.failures.len());
    if !report.failures.is_empty() {
        std::process::exit(1);
    }
}
