// SPDX-License-Identifier: AGPL-3.0-only

//! Analyseurs des commandes IMAP (lot 8, plan §4.5) : exemples des RFC 9051 (§8), 7162,
//! 4315, 6851, 4731, 5258, 6154 transcrits ; `SORT`, `THREAD` et `ESORT` (sous-lot 9d,
//! exemples des RFC 5256 §4, 5267 §3.3 et 5957) ; cas de Mox transposés (`imapserver/*_test.go`,
//! commit `b32f0de`, MIT, avis `LICENSES/MIT-Mox.txt`) : commandes acceptées (`ok`, `no`) ou
//! refusées pour leur syntaxe (`bad`).

mod imap_support;

use imap_support::{is_bad, ok, parse_with, REV1, REV2};
use lyxal_mail_proto::imap::response::authenticate::Mechanism;
use lyxal_mail_proto::imap::response::enable::Enableable;
use lyxal_mail_proto::imap::response::fetch::{Attribute, Section};
use lyxal_mail_proto::imap::response::list::{
    self, Attribute as ListAttribute, ReturnOption, SelectionOption,
};
use lyxal_mail_proto::imap::response::search::{EntryType, ResultOption, SearchKey};
use lyxal_mail_proto::imap::response::sort::{Comparator, SortCriterion};
use lyxal_mail_proto::imap::response::status::Status;
use lyxal_mail_proto::imap::response::store::Operation;
use lyxal_mail_proto::imap::thread::Algorithm;
use lyxal_mail_proto::imap::{
    Flag, ImapParseError, Keyword, ParseContext, ParsedCommand, ProtocolVersion, Sequence,
    MAX_SEARCH_DEPTH,
};

#[test]
fn rfc9051_sample_session() {
    // RFC 9051 §8.
    assert_eq!(ok("abcd CAPABILITY"), ParsedCommand::Capability);
    match ok("a002 select inbox") {
        ParsedCommand::Select(arguments) => {
            assert_eq!(arguments.mailbox_name, "INBOX");
            assert!(!arguments.condstore);
        }
        other => panic!("{other:?}"),
    }
    match ok("a003 fetch 12 full") {
        ParsedCommand::Fetch(arguments) => {
            assert_eq!(arguments.sequence_set, Sequence::number(12));
            assert_eq!(
                arguments.attributes,
                vec![
                    Attribute::Flags,
                    Attribute::InternalDate,
                    Attribute::Rfc822Size,
                    Attribute::Envelope,
                    Attribute::Body
                ]
            );
        }
        other => panic!("{other:?}"),
    }
    match ok("a004 fetch 12 body[header]") {
        ParsedCommand::Fetch(arguments) => assert_eq!(
            arguments.attributes,
            vec![Attribute::BodySection {
                peek: false,
                sections: vec![Section::Header],
                partial: None
            }]
        ),
        other => panic!("{other:?}"),
    }
    match ok("a005 store 12 +flags \\deleted") {
        ParsedCommand::Store(arguments) => {
            assert_eq!(arguments.operation, Operation::Add);
            assert!(!arguments.is_silent);
            assert_eq!(arguments.flags, vec![Flag::Deleted]);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(ok("a006 logout"), ParsedCommand::Logout);
}

#[test]
fn login_and_authenticate() {
    match ok("a LOGIN alice@example.org \"pass word\"") {
        ParsedCommand::Login(arguments) => {
            assert_eq!(arguments.credentials.authcid(), "alice@example.org");
            assert_eq!(arguments.credentials.password(), b"pass word");
            assert!(!format!("{arguments:?}").contains("pass word"));
        }
        other => panic!("{other:?}"),
    }
    match ok("a AUTHENTICATE PLAIN AGFsaWNlAHB3") {
        ParsedCommand::Authenticate(arguments) => {
            assert_eq!(arguments.mechanism, Mechanism::Plain);
            let initial = arguments.initial_response.expect("réponse initiale");
            assert_eq!(initial.as_bytes(), b"AGFsaWNlAHB3");
            let credentials = lyxal_mail_proto::sasl::read_plain(&initial).expect("PLAIN");
            assert_eq!(credentials.authcid(), "alice");
        }
        other => panic!("{other:?}"),
    }
    match ok("a AUTHENTICATE scram-sha-256") {
        ParsedCommand::Authenticate(arguments) => {
            assert_eq!(arguments.mechanism, Mechanism::Unsupported);
            assert!(arguments.initial_response.is_none());
        }
        other => panic!("{other:?}"),
    }
    // Mox, `server_test.go` et `authenticate_test.go`.
    assert!(is_bad("a login"));
    assert!(is_bad("a login too many args"));
    assert!(is_bad("a authenticate"));
    assert!(is_bad("a AUTHENTICATE PLAIN a b"));
}

#[test]
fn enable_and_id() {
    match ok("a ENABLE IMAP4rev2 condstore QRESYNC unknown utf8=accept condstore") {
        ParsedCommand::Enable(arguments) => assert_eq!(
            arguments.capabilities,
            vec![
                Enableable::Imap4rev2,
                Enableable::CondStore,
                Enableable::QResync,
                Enableable::Utf8Accept
            ]
        ),
        other => panic!("{other:?}"),
    }
    match ok("a ID (\"name\" \"Thunderbird\" \"version\" \"128.0\")") {
        ParsedCommand::Id(arguments) => {
            assert_eq!(arguments.client_name.as_deref(), Some("Thunderbird"));
        }
        other => panic!("{other:?}"),
    }
    match ok("a ID NIL") {
        ParsedCommand::Id(arguments) => assert!(arguments.client_name.is_none()),
        other => panic!("{other:?}"),
    }
    let long = format!("a ID (\"name\" \"x\\\"\x01{}\")", "y".repeat(100));
    match ok(&long) {
        ParsedCommand::Id(arguments) => {
            let name = arguments.client_name.expect("nom");
            assert_eq!(name.chars().count(), 64);
            assert!(!name.chars().any(char::is_control));
        }
        other => panic!("{other:?}"),
    }
    // Mox, `server_test.go` : champ répété.
    assert!(is_bad("a id (\"name\" \"mox\" \"name\" \"mox\")"));
    assert!(is_bad("a ID"));
}

#[test]
fn mailbox_names_in_utf7_and_utf8() {
    // RFC 9051 §5.1.3, exemple repris par Mox (`utf7_test.go`).
    match parse_with("a SELECT ~peter/mail/&U,BTFw-/&ZeVnLIqe-", REV1).expect("UTF-7") {
        ParsedCommand::Select(arguments) => {
            assert_eq!(arguments.mailbox_name, "~peter/mail/台北/日本語");
        }
        other => panic!("{other:?}"),
    }
    // Une session UTF-8 garde le nom tel quel.
    match parse_with("a SELECT \"&U,BTFw-\"", REV2).expect("UTF-8") {
        ParsedCommand::Select(arguments) => assert_eq!(arguments.mailbox_name, "&U,BTFw-"),
        other => panic!("{other:?}"),
    }
    let utf8 = ParseContext {
        version: ProtocolVersion::Rev1,
        utf8_accept: true,
    };
    match parse_with("a CREATE \"Données\"", utf8).expect("UTF-8") {
        ParsedCommand::Create(arguments) => assert_eq!(arguments.mailbox_name, "Données"),
        other => panic!("{other:?}"),
    }
    // Forme non canonique refusée pour un nom créé (décodage strict) ; gardée telle quelle pour
    // un dossier désigné (elle ne désigne aucun dossier rangé : `NO [NONEXISTENT]`)
    assert!(parse_with("a CREATE &AGE-", REV1).is_err());
    assert!(parse_with("a RENAME x &U,BTFw-&ZeVnLIqe-", REV1).is_err());
    match parse_with("a SELECT &AGE-", REV1).expect("nom gardé tel quel") {
        ParsedCommand::Select(arguments) => assert_eq!(arguments.mailbox_name, "&AGE-"),
        other => panic!("{other:?}"),
    }
    assert!(parse_with("a LIST \"\" \"!#&'[}%*\"", REV1).is_ok());
    // INBOX sans égard à la casse.
    match ok("a STATUS inBox (MESSAGES)") {
        ParsedCommand::Status(arguments) => assert_eq!(arguments.mailbox_name, "INBOX"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn create_special_use() {
    // RFC 6154 §6.
    match ok("t1 CREATE MySpecial (USE (\\Drafts \\Sent))") {
        ParsedCommand::Create(arguments) => assert_eq!(
            arguments.special_use,
            vec![ListAttribute::Drafts, ListAttribute::Sent]
        ),
        other => panic!("{other:?}"),
    }
    assert!(is_bad("t1 CREATE x (USE (\\All))"));
    assert!(is_bad("t1 CREATE x (USE ())"));
    assert!(is_bad("t1 CREATE x (USE \\Sent)"));
}

#[test]
fn simple_mailbox_commands() {
    // Mox : `delete_test.go`, `rename_test.go`, `subscribe_test.go`,
    // `unsubscribe_test.go`, `expunge_test.go`, `unselect_test.go`, `quota_test.go`.
    for bad in [
        "a delete",
        "a rename",
        "a rename x",
        "a subscribe",
        "a subscribe fine leftover",
        "a unsubscribe",
        "a expunge leftover",
        "a uid expunge",
        "a uid expunge 1 leftover",
        "a unselect bogus",
        "a logout badarg",
        "a getquota",
        "a getquota a b",
        "a getquotaroot",
        "a getquotaroot inbox bogus",
        "a copy",
        "a copy 1",
        "a move 1",
    ] {
        assert!(is_bad(bad), "{bad}");
    }
    assert_eq!(
        ok("a UID EXPUNGE 3000:3002"),
        ParsedCommand::UidExpunge(Sequence::range(Some(3000), Some(3002)))
    );
    match ok("a RENAME blurdybloop sarasoop") {
        ParsedCommand::Rename(arguments) => {
            assert_eq!(arguments.mailbox_name, "blurdybloop");
            assert_eq!(arguments.new_mailbox_name, "sarasoop");
        }
        other => panic!("{other:?}"),
    }
    match ok("a UID MOVE 42:69 foo") {
        ParsedCommand::Move(arguments) => {
            assert!(arguments.is_uid);
            assert_eq!(arguments.mailbox_name, "foo");
        }
        other => panic!("{other:?}"),
    }
    match ok("a GETQUOTAROOT INBOX") {
        ParsedCommand::GetQuotaRoot(arguments) => assert_eq!(arguments.name, "INBOX"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn list_extended() {
    // RFC 5258 §5.
    match ok("A01 LIST \"\" %") {
        ParsedCommand::List(list::Arguments::Basic {
            reference_name,
            mailbox_name,
        }) => {
            assert_eq!(reference_name, "");
            assert_eq!(mailbox_name, "%");
        }
        other => panic!("{other:?}"),
    }
    match ok("A02 LIST (SUBSCRIBED) \"\" \"*\"") {
        ParsedCommand::List(list::Arguments::Extended {
            selection_options, ..
        }) => assert_eq!(selection_options, vec![SelectionOption::Subscribed]),
        other => panic!("{other:?}"),
    }
    match ok("A03 LIST () \"\" (\"foo\" \"foo/*\") RETURN (CHILDREN)") {
        ParsedCommand::List(list::Arguments::Extended {
            mailbox_name,
            return_options,
            ..
        }) => {
            assert_eq!(mailbox_name, vec!["foo", "foo/*"]);
            assert_eq!(return_options, vec![ReturnOption::Children]);
        }
        other => panic!("{other:?}"),
    }
    // RFC 5819 §2 (LIST-STATUS) et RFC 6154 §6 (SPECIAL-USE).
    match ok("A04 LIST \"\" % RETURN (STATUS (MESSAGES UNSEEN) SPECIAL-USE)") {
        ParsedCommand::List(list::Arguments::Extended { return_options, .. }) => assert_eq!(
            return_options,
            vec![
                ReturnOption::Status(vec![Status::Messages, Status::Unseen]),
                ReturnOption::SpecialUse
            ]
        ),
        other => panic!("{other:?}"),
    }
    match ok("A05 LSUB \"#news.\" \"comp.mail.*\"") {
        ParsedCommand::Lsub(list::Arguments::Extended {
            selection_options, ..
        }) => assert_eq!(selection_options, vec![SelectionOption::Subscribed]),
        other => panic!("{other:?}"),
    }
    assert!(ok("A06 LIST \"\" \"\"").clone() == ok("A06 LIST \"\" \"\""));
    // Mox, `list_test.go`.
    for bad in [
        "a list () \"\" \"*\" return (unknown)",
        "a list (recursivematch remote) \"\" \"*\"",
        "a list (recursivematch) \"\" \"*\"",
        "a list (unknown) \"\" \"*\"",
        "a lsub",
    ] {
        assert!(is_bad(bad), "{bad}");
    }
    assert!(!is_bad("a list (subscribed recursivematch) \"\" \"*\""));
}

#[test]
fn status_items() {
    match ok("A042 STATUS blurdybloop (UIDNEXT MESSAGES SIZE MAILBOXID HIGHESTMODSEQ messages)") {
        ParsedCommand::Status(arguments) => assert_eq!(
            arguments.items,
            vec![
                Status::UidNext,
                Status::Messages,
                Status::Size,
                Status::MailboxId,
                Status::HighestModSeq
            ]
        ),
        other => panic!("{other:?}"),
    }
    // Mox, `status_test.go`.
    for bad in [
        "a status",
        "a status inbox",
        "a status inbox ()",
        "a status inbox (unknown)",
        "a status inbox (uidvalidity) leftover",
    ] {
        assert!(is_bad(bad), "{bad}");
    }
}

#[test]
fn select_condstore_and_qresync() {
    // RFC 7162 §3.2.5.1 (exemples).
    match ok("A02 SELECT INBOX (QRESYNC (67890007 20050715194045000 41,43:211,214:541))") {
        ParsedCommand::Select(arguments) => {
            let qresync = arguments.qresync.expect("QRESYNC");
            assert_eq!(qresync.uid_validity, 67_890_007);
            assert_eq!(qresync.modseq, 20_050_715_194_045_000);
            assert!(qresync.known_uids.is_some());
            assert!(qresync.seq_match.is_none());
        }
        other => panic!("{other:?}"),
    }
    match ok("B02 SELECT INBOX (QRESYNC (67890007 90060115194045000 1:29997 (5000,7500,9000,9990:9999 15000,22500,27000,29970,29973,29976,29979,29982,29985,29988,29991,29994,29997)))") {
        ParsedCommand::Select(arguments) => {
            assert!(arguments.qresync.expect("QRESYNC").seq_match.is_some());
        }
        other => panic!("{other:?}"),
    }
    match ok("a EXAMINE INBOX (CONDSTORE)") {
        ParsedCommand::Examine(arguments) => assert!(arguments.condstore),
        other => panic!("{other:?}"),
    }
    // Mox, `condstore_test.go`.
    for bad in [
        "a Select inbox (Qresync (0 1))",
        "a Select inbox (Qresync (1 0))",
        "a Select inbox (Qresync (1 1 1:*))",
        "a Select inbox (Qresync (1 1 1:6 (1:* 1:6)))",
        "a Select inbox (Qresync (1 1 1:6 (1:6 1:*)))",
        // seq-match-data : autant de numéros que d'UID (RFC 7162 §3.2.5)
        "a Select inbox (Qresync (1 1 1:6 (1:3 1:6)))",
        "a Select inbox (Qresync (1 1 (1,2 4)))",
        "a Select inbox (Qresync (1 1) qresync (1 1))",
        "a Select inbox (Qresync (1))",
        "a Select inbox (Qresync)",
        "a Select inbox (bogus)",
    ] {
        assert!(is_bad(bad), "{bad}");
    }
}

#[test]
fn fetch_attributes() {
    // Mox, `fetch_test.go` : commandes acceptées par la syntaxe.
    for good in [
        "a fetch 1 all",
        "a fetch 1 fast",
        "a fetch 1 full",
        "a fetch 1 flags",
        "a fetch 1 bodystructure",
        "a fetch 1 binary[]",
        "a fetch 1 binary[1]",
        "a uid fetch 1 binary[]<1.1>",
        "a fetch 1 binary[1]<1.1>",
        "a fetch 1 binary[]<10000.10001>",
        "a fetch 1 binary.size[]",
        "a fetch 1 binary.size[1]",
        "a fetch 1 body[]",
        "a fetch 1 body[]<1.2>",
        "a fetch 1 body[1]",
        "a fetch 1 body[1]<100000.100000>",
        "a fetch 1 body[header]",
        "a fetch 1 body[text]",
        "a fetch 1 rfc822.header",
        "a fetch 1 rfc822.text",
        "a fetch 1 rfc822",
        "a fetch 1 body.peek[]",
        "a fetch 1 binary.peek[]",
        "a fetch 1 body.peek[header.fields (date)]",
        "a fetch 1 body.peek[header.fields.not (date)]",
        "a fetch 1 body.peek[1.header]",
        "a fetch 1 body.peek[1.mime]",
        "a fetch 1:1 body[]",
        "a fetch 2:1 bodystructure",
        "a fetch *:1 bodystructure",
        "a fetch * bodystructure",
        "a uid fetch 2 binary.size[3.1]",
        "a uid fetch 2 body.peek[5.1]",
        "a uid fetch 1:* (flags) (changedsince 1 vanished)",
        "a fetch 1:* (flags modseq emailid threadid) (changedsince 12345)",
    ] {
        assert!(!is_bad(good), "{good}");
    }
    // Mox, `fetch_test.go`, `condstore_test.go` : refusées par la syntaxe.
    for bad in [
        "a fetch",
        "a fetch ",
        "a fetch 1",
        "a fetch 1 ()",
        "a fetch 1 unknown",
        "a fetch 1 (unknown)",
        "a fetch 1 (all)",
        "a fetch 1 binary",
        "a fetch 1 binary[text]",
        "a fetch 1 binary[]<1>",
        "a fetch 1 binary[]<1.0>",
        "a fetch 1 binary[]<1..1>",
        "a fetch 1 body[]<1>",
        "a fetch 1 body[]<1.0>",
        "a fetch 1 body[]<1..1>",
        "a fetch 1 body[header.fields]",
        "a fetch 1 body[header.fields ()]",
        "a fetch 1 body[header.fields.not]",
        "a fetch 1 body[header.fields.not ()]",
        "a fetch 1 body[mime]",
        "a Fetch 1 Flags (Changedsince 0)",
        "a Uid Fetch 1:* (Flags) (Vanished)",
        "a fetch 1:* (Flags) (Changedsince 1 Vanished)",
        "a uid fetch 1 preview",
    ] {
        assert!(is_bad(bad), "{bad}");
    }
    match ok("a UID FETCH 4127 (BODY.PEEK[HEADER.FIELDS (From \"Subject\")] BODYSTRUCTURE)") {
        ParsedCommand::Fetch(arguments) => {
            assert!(arguments.is_uid);
            assert!(!arguments.sets_seen());
            assert_eq!(
                arguments.attributes[0].header_fields(),
                Some(&["From".to_owned(), "Subject".to_owned()][..])
            );
            // `UID` ajouté d'office à `UID FETCH`.
            assert!(arguments.attributes.contains(&Attribute::Uid));
        }
        other => panic!("{other:?}"),
    }
    match ok("a FETCH 1 BODY.PEEK[HEADER.FIELDS (X.Example List-Id)]") {
        ParsedCommand::Fetch(arguments) => assert_eq!(
            arguments.attributes[0].header_fields(),
            Some(&["X.Example".to_owned(), "List-Id".to_owned()][..])
        ),
        other => panic!("{other:?}"),
    }
    match ok("a FETCH 1 BODY[1.2.HEADER.FIELDS.NOT (A.B \"C.D\" E<F>)]<0.100>") {
        ParsedCommand::Fetch(arguments) => assert_eq!(
            arguments.attributes,
            vec![Attribute::BodySection {
                peek: false,
                sections: vec![
                    Section::Part { num: 1 },
                    Section::Part { num: 2 },
                    Section::HeaderFields {
                        not: true,
                        fields: vec!["A.B".to_owned(), "C.D".to_owned(), "E<F>".to_owned()]
                    }
                ],
                partial: Some((0, 100))
            }]
        ),
        other => panic!("{other:?}"),
    }
    match ok("a FETCH 1 BODY[2.1.TEXT]<0.65536>") {
        ParsedCommand::Fetch(arguments) => {
            assert!(arguments.sets_seen());
            assert_eq!(
                arguments.attributes,
                vec![Attribute::BodySection {
                    peek: false,
                    sections: vec![
                        Section::Part { num: 2 },
                        Section::Part { num: 1 },
                        Section::Text
                    ],
                    partial: Some((0, 65_536))
                }]
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn store_forms() {
    match ok("a UID STORE 1:3 (UNCHANGEDSINCE 0) -FLAGS.SILENT (\\Seen $Junk)") {
        ParsedCommand::Store(arguments) => {
            assert!(arguments.is_uid);
            assert!(arguments.is_silent);
            assert_eq!(arguments.operation, Operation::Clear);
            assert_eq!(arguments.unchanged_since, Some(0));
            assert_eq!(
                arguments.flags,
                vec![
                    Flag::Seen,
                    Flag::Keyword(Keyword::new("$Junk").expect("mot-clé"))
                ]
            );
        }
        other => panic!("{other:?}"),
    }
    match ok("a STORE 2 FLAGS ()") {
        ParsedCommand::Store(arguments) => {
            assert_eq!(arguments.operation, Operation::Set);
            assert!(arguments.flags.is_empty());
        }
        other => panic!("{other:?}"),
    }
    // Mox, `store_test.go`.
    for bad in [
        "a store",
        "a store 1",
        "a store 1 +",
        "a store 1 -",
        "a store 1 flags",
        "a store 1 flags (\\Unknown)",
        "a store 1 flags (a\"b)",
    ] {
        assert!(is_bad(bad), "{bad}");
    }
    let long = format!("a store 1 +flags ({})", "k".repeat(129));
    assert!(is_bad(&long));
}

#[test]
fn append_forms() {
    match ok("A003 APPEND saved-messages (\\Seen) \" 7-Feb-1994 21:52:25 -0800\" {7}\r\nmessage") {
        ParsedCommand::Append(arguments) => {
            assert_eq!(arguments.mailbox_name, "saved-messages");
            assert_eq!(arguments.flags, vec![Flag::Seen]);
            let date = arguments.received_at.expect("date");
            assert_eq!(date.unix_timestamp(), 760_686_745);
            assert_eq!(arguments.message, b"message");
            assert!(!arguments.utf8);
            assert!(!format!("{arguments:?}").contains("message\""));
        }
        other => panic!("{other:?}"),
    }
    match ok("a APPEND INBOX UTF8 (~{3}\r\nabc)") {
        ParsedCommand::Append(arguments) => {
            assert!(arguments.utf8);
            assert_eq!(arguments.message, b"abc");
        }
        other => panic!("{other:?}"),
    }
    for bad in [
        "a APPEND INBOX",
        "a APPEND INBOX \"not a literal\"",
        "a APPEND INBOX \"31-Feb-2020 00:00:00 +0000\" {1}\r\nx",
        "a APPEND INBOX {1}\r\nx {1}\r\ny",
    ] {
        assert!(is_bad(bad), "{bad}");
    }
}

#[test]
fn search_criteria() {
    // RFC 9051 §6.4.4.
    match ok("A282 SEARCH RETURN (MIN COUNT) FLAGGED SINCE 1-Feb-1994 NOT FROM \"Smith\"") {
        ParsedCommand::Search(arguments) => {
            assert!(arguments.is_esearch);
            assert_eq!(
                arguments.result_options,
                vec![ResultOption::Min, ResultOption::Count]
            );
            let SearchKey::And(keys) = arguments.criteria else {
                panic!("And attendu");
            };
            assert_eq!(keys.len(), 3);
            assert_eq!(keys[0], SearchKey::Flagged);
            assert!(matches!(keys[1], SearchKey::Since(_)));
            assert_eq!(
                keys[2],
                SearchKey::Not(Box::new(SearchKey::From("Smith".to_owned())))
            );
        }
        other => panic!("{other:?}"),
    }
    match ok("A283 SEARCH TEXT \"string not in mailbox\"") {
        ParsedCommand::Search(arguments) => {
            assert!(!arguments.is_esearch);
            assert_eq!(
                arguments.criteria,
                SearchKey::Text("string not in mailbox".to_owned())
            );
        }
        other => panic!("{other:?}"),
    }
    match ok("A284 SEARCH CHARSET UTF-8 TEXT {12}\r\nXXXXXXXXXXXX") {
        ParsedCommand::Search(arguments) => {
            assert_eq!(arguments.criteria, SearchKey::Text("X".repeat(12)));
        }
        other => panic!("{other:?}"),
    }
    match ok("a SEARCH CHARSET ISO-8859-1 SUBJECT {4}\r\nd\u{e9}j") {
        ParsedCommand::Search(_) => {}
        other => panic!("{other:?}"),
    }
    // OR, NOT, parenthèses, ensembles.
    match ok("a UID SEARCH OR (SEEN FLAGGED) NOT 1:5 UID 10:* $") {
        ParsedCommand::Search(arguments) => {
            assert!(arguments.is_uid);
            let SearchKey::And(keys) = arguments.criteria else {
                panic!("And attendu");
            };
            assert_eq!(
                keys[0],
                SearchKey::Or(
                    Box::new(SearchKey::And(vec![SearchKey::Seen, SearchKey::Flagged])),
                    Box::new(SearchKey::Not(Box::new(SearchKey::SequenceSet(
                        Sequence::range(Some(1), Some(5))
                    ))))
                )
            );
            assert_eq!(keys[1], SearchKey::Uid(Sequence::range(Some(10), None)));
            assert_eq!(keys[2], SearchKey::SequenceSet(Sequence::SavedSearch));
        }
        other => panic!("{other:?}"),
    }
    // RFC 7162 §3.1.5, RFC 5032, RFC 8474.
    match ok(
        "a SEARCH MODSEQ \"/flags/\\\\draft\" all 620162338 OLDER 3600 EMAILID M6d99ac3275bb4e",
    ) {
        ParsedCommand::Search(arguments) => {
            let SearchKey::And(keys) = arguments.criteria else {
                panic!("And attendu");
            };
            assert_eq!(
                keys[0],
                SearchKey::ModSeq {
                    modseq: 620_162_338,
                    entry: Some((Flag::Draft, EntryType::All))
                }
            );
            assert_eq!(keys[1], SearchKey::Older(3600));
            assert!(matches!(keys[2], SearchKey::EmailId(_)));
        }
        other => panic!("{other:?}"),
    }
    // REV2 : ESEARCH par défaut.
    match parse_with("a SEARCH ALL", REV2).expect("ALL") {
        ParsedCommand::Search(arguments) => assert!(arguments.is_esearch),
        other => panic!("{other:?}"),
    }
    for bad in [
        "a SEARCH",
        "a SEARCH (",
        "a SEARCH OR SEEN",
        "a SEARCH NOT",
        "a SEARCH ()",
        "a SEARCH )",
        "a SEARCH FROBNICATE",
        "a SEARCH BEFORE 32-Jan-2020",
        "a search return (unknown) all",
        "a SEARCH EMAILID \"bad id!\"",
    ] {
        assert!(is_bad(bad), "{bad}");
    }
    // Jeu de caractères inconnu : `NO [BADCHARSET]`.
    let error = parse_with("a SEARCH CHARSET X-UNKNOWN TEXT x", REV1).expect_err("charset");
    assert_eq!(error.error, ImapParseError::BadCharset);
}

#[test]
fn sort_thread_and_esort() {
    // RFC 5256 §4
    match ok("A282 SORT (SUBJECT) UTF-8 SINCE 1-Feb-1994") {
        ParsedCommand::Sort(arguments) => {
            assert_eq!(
                arguments.comparators,
                vec![Comparator {
                    criterion: SortCriterion::Subject,
                    reverse: false
                }]
            );
            assert!(!arguments.is_esearch && !arguments.is_uid);
            assert!(matches!(arguments.criteria, SearchKey::Since(_)));
        }
        other => panic!("{other:?}"),
    }
    match ok("A283 SORT (SUBJECT REVERSE DATE) UTF-8 ALL") {
        ParsedCommand::Sort(arguments) => assert_eq!(
            arguments.comparators,
            vec![
                Comparator {
                    criterion: SortCriterion::Subject,
                    reverse: false
                },
                Comparator {
                    criterion: SortCriterion::Date,
                    reverse: true
                }
            ]
        ),
        other => panic!("{other:?}"),
    }
    match ok("A284 UID SORT (reverse displayfrom displayTO Arrival cc to from size) US-ASCII OR SEEN TEXT \"x\"") {
        ParsedCommand::Sort(arguments) => {
            assert!(arguments.is_uid);
            assert_eq!(arguments.comparators.len(), 7);
            assert_eq!(arguments.comparators[0].criterion, SortCriterion::DisplayFrom);
            assert!(arguments.comparators[0].reverse && !arguments.comparators[1].reverse);
            assert!(matches!(arguments.criteria, SearchKey::Or(_, _)));
        }
        other => panic!("{other:?}"),
    }
    // RFC 5267 §3.3 : ESORT ; rev2 sans RETURN : réponse SORT
    match ok("A301 UID SORT RETURN (MIN COUNT SAVE) (DATE) utf-8 SINCE 1-Feb-1994") {
        ParsedCommand::Sort(arguments) => {
            assert!(arguments.is_esearch && arguments.is_uid);
            assert_eq!(
                arguments.result_options,
                vec![ResultOption::Min, ResultOption::Count, ResultOption::Save]
            );
        }
        other => panic!("{other:?}"),
    }
    match parse_with("a SORT (DATE) UTF-8 ALL", REV2).expect("rev2") {
        ParsedCommand::Sort(arguments) => assert!(!arguments.is_esearch),
        other => panic!("{other:?}"),
    }
    // Jeu de caractères connu : texte décodé (octets 64 E9 6A de Latin-1) ; inconnu :
    // NO [BADCHARSET]
    let mut latin1 = b"a SORT (DATE) ISO-8859-1 SUBJECT {3}\r\n".to_vec();
    latin1.extend_from_slice(&[0x64, 0xE9, 0x6A]);
    let mut receiver = imap_support::receiver();
    latin1.extend_from_slice(b"\r\n");
    let request = match imap_support::receive_all(&mut receiver, &latin1).pop() {
        Some(Ok(lyxal_mail_proto::imap::Received::Request(request))) => request,
        other => panic!("{other:?}"),
    };
    match request.parse(REV1).map(|(_, command)| command) {
        Ok(ParsedCommand::Sort(arguments)) => {
            assert_eq!(arguments.criteria, SearchKey::Subject("déj".into()));
        }
        other => panic!("{other:?}"),
    }
    let error = parse_with("a SORT (DATE) X-UNKNOWN ALL", REV1).expect_err("charset");
    assert_eq!(error.error, ImapParseError::BadCharset);
    // RFC 5256 §4 : THREAD
    match ok("A283 THREAD ORDEREDSUBJECT UTF-8 SINCE 5-MAR-2000") {
        ParsedCommand::Thread(arguments) => {
            assert_eq!(arguments.algorithm, Algorithm::OrderedSubject);
            assert!(!arguments.is_uid);
        }
        other => panic!("{other:?}"),
    }
    match ok("A285 UID THREAD references US-ASCII TEXT \"gewp\"") {
        ParsedCommand::Thread(arguments) => {
            assert_eq!(arguments.algorithm, Algorithm::References);
            assert!(arguments.is_uid);
            assert_eq!(arguments.criteria, SearchKey::Text("gewp".into()));
        }
        other => panic!("{other:?}"),
    }
    let error = parse_with("a THREAD REFERENCES X-UNKNOWN ALL", REV1).expect_err("charset");
    assert_eq!(error.error, ImapParseError::BadCharset);
    for bad in [
        "a SORT",
        "a SORT DATE UTF-8 ALL",
        "a SORT () UTF-8 ALL",
        "a SORT (REVERSE) UTF-8 ALL",
        "a SORT (REVERSE REVERSE DATE) UTF-8 ALL",
        "a SORT (DATE REVERSE) UTF-8 ALL",
        "a SORT (MODSEQ) UTF-8 ALL",
        "a SORT (DATE) UTF-8",
        "a SORT (DATE)",
        "a SORT RETURN (PARTIAL 1:10) (DATE) UTF-8 ALL",
        "a SORT (DATE) UTF-8 FROBNICATE",
        "a THREAD",
        "a THREAD REFERENCES",
        "a THREAD REFERENCES UTF-8",
        "a THREAD REFS UTF-8 ALL",
        "a THREAD (REFERENCES) UTF-8 ALL",
    ] {
        assert!(is_bad(bad), "{bad}");
    }
    let many = format!("a SORT ({}) UTF-8 ALL", "DATE ".repeat(19).trim_end());
    assert!(is_bad(&many), "{many}");
}

#[test]
fn search_tree_limits() {
    let deep = format!(
        "a SEARCH {}SEEN{}",
        "(".repeat(MAX_SEARCH_DEPTH + 1),
        ")".repeat(MAX_SEARCH_DEPTH + 1)
    );
    let error = parse_with(&deep, REV1).expect_err("profondeur");
    assert!(matches!(error.error, ImapParseError::Limit(_)));
    let ok_depth = format!(
        "a SEARCH {}SEEN{}",
        "(".repeat(MAX_SEARCH_DEPTH),
        ")".repeat(MAX_SEARCH_DEPTH)
    );
    assert!(parse_with(&ok_depth, REV1).is_ok());
    let nots = format!("a SEARCH {}SEEN", "NOT ".repeat(MAX_SEARCH_DEPTH + 1));
    assert!(matches!(
        parse_with(&nots, REV1).expect_err("NOT").error,
        ImapParseError::Limit(_)
    ));
    let many = format!("a SEARCH {}", "SEEN ".repeat(1_001));
    assert!(matches!(
        parse_with(&many, REV1).expect_err("nœuds").error,
        ImapParseError::Limit(_)
    ));
}

#[test]
fn sequence_sets() {
    use lyxal_mail_proto::imap::parse_sequence_set;
    assert_eq!(
        parse_sequence_set(b"2,4:7,9,12:*").expect("ensemble"),
        Sequence::List {
            items: vec![
                Sequence::number(2),
                Sequence::range(Some(4), Some(7)),
                Sequence::number(9),
                Sequence::range(Some(12), None)
            ]
        }
    );
    let set = parse_sequence_set(b"*:4,5:7,1").expect("ensemble");
    assert_eq!(set.resolve(10), Some(vec![(1, 1), (4, 10)]));
    assert!(set.contains(9, 10));
    assert!(!set.contains(2, 10));
    assert_eq!(parse_sequence_set(b"$").expect("$").resolve(10), None);
    for bad in [
        &b""[..],
        b"1:",
        b":1",
        b"1,",
        b"1:2:3",
        b"a",
        b"4294967296",
        b"1,,2",
        // `nz-number` : ni `0` ni zéro en tête, seul ou en borne.
        b"0",
        b"00",
        b"01",
        b"0:*",
        b"1:0",
        b"*:0",
        b"01:5",
        b"5:010",
        b"2,0",
    ] {
        assert!(parse_sequence_set(bad).is_err(), "{bad:?}");
    }
    for (good, expected) in [
        (&b"1"[..], Sequence::number(1)),
        (b"10", Sequence::number(10)),
        (b"1:*", Sequence::range(Some(1), None)),
        (b"*:5", Sequence::range(None, Some(5))),
        (b"4294967295", Sequence::number(u32::MAX)),
    ] {
        assert_eq!(
            parse_sequence_set(good).expect("ensemble"),
            expected,
            "{good:?}"
        );
    }
    let many = vec!["1"; 10_001].join(",");
    assert!(matches!(
        parse_sequence_set(many.as_bytes()),
        Err(ImapParseError::Limit(_))
    ));
}
