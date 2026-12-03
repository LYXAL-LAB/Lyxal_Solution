// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture des réponses IMAP (lot 8, plan §4.2), noms en UTF-7 modifié (cas de Mox,
//! `imapserver/utf7_test.go`, commit `b32f0de`, MIT, avis `LICENSES/MIT-Mox.txt`), dates.

mod imap_support;

use imap_support::text;
use lyxal_mail_proto::imap::date::{parse_date, parse_date_time, write_date_time};
use lyxal_mail_proto::imap::response::capability::{self, Capability};
use lyxal_mail_proto::imap::response::enable::{self, Enableable};
use lyxal_mail_proto::imap::response::expunge::{self, Vanished};
use lyxal_mail_proto::imap::response::fetch::{
    write_body_section_prefix, write_close, write_open, DataItem, FetchItem, Rfc822Kind, Section,
};
use lyxal_mail_proto::imap::response::list::{self, Attribute, ListItem};
use lyxal_mail_proto::imap::response::quota::{self, QuotaItem};
use lyxal_mail_proto::imap::response::search;
use lyxal_mail_proto::imap::response::select;
use lyxal_mail_proto::imap::response::status::{Status, StatusItem, StatusValue};
use lyxal_mail_proto::imap::response::{
    continuation, id, namespace, quoted_or_literal_encoded_string, quoted_or_literal_string,
    quoted_string, ImapResponse, ObjectId,
};
use lyxal_mail_proto::imap::{utf7, Flag, Keyword, ResponseCode, StatusResponse};
use lyxal_mail_proto::mime::{self, MimeLimits};

#[test]
fn status_responses() {
    let response =
        StatusResponse::completed(lyxal_mail_proto::imap::Command::Fetch(true)).with_tag("A1");
    assert_eq!(
        text(&response.into_bytes()),
        "A1 OK UID FETCH completed\r\n"
    );
    let response = StatusResponse::no("Mailbox exists.")
        .with_code(ResponseCode::AlreadyExists)
        .with_tag("t");
    assert_eq!(
        text(&response.into_bytes()),
        "t NO [ALREADYEXISTS] Mailbox exists.\r\n"
    );
    let response = StatusResponse::ok("Done.").with_code(ResponseCode::CopyUid {
        uid_validity: 38_505,
        src_uids: vec![304, 319, 320, 321],
        dest_uids: vec![3956, 3957, 3958, 3959],
    });
    assert_eq!(
        text(&response.into_bytes()),
        "* OK [COPYUID 38505 304,319:321 3956:3959] Done.\r\n"
    );
    let response = StatusResponse::ok("APPEND completed").with_code(ResponseCode::AppendUid {
        uid_validity: 38_505,
        uids: vec![3955],
    });
    assert_eq!(
        text(&response.into_bytes()),
        "* OK [APPENDUID 38505 3955] APPEND completed\r\n"
    );
    // Texte nettoyé : aucune injection de ligne.
    let response = StatusResponse::bye("bye\r\n* OK forged");
    assert_eq!(text(&response.into_bytes()), "* BYE bye* OK forged\r\n");
    let response = StatusResponse::ok("x").with_code(ResponseCode::PermanentFlags {
        flags: vec![Flag::Seen, Flag::Deleted],
        allow_new: true,
    });
    assert_eq!(
        text(&response.into_bytes()),
        "* OK [PERMANENTFLAGS (\\Seen \\Deleted \\*)] x\r\n"
    );
    let response = StatusResponse::ok("x").with_code(ResponseCode::Modified(vec![7, 9, 10, 11]));
    assert_eq!(text(&response.into_bytes()), "* OK [MODIFIED 7,9:11] x\r\n");
    let id = ObjectId::new("F2212ea87-6097-4256-9d51-71338625").expect("objectid");
    let response = StatusResponse::ok("x").with_code(ResponseCode::MailboxId(id));
    assert_eq!(
        text(&response.into_bytes()),
        "* OK [MAILBOXID (F2212ea87-6097-4256-9d51-71338625)] x\r\n"
    );
}

#[test]
fn capabilities() {
    let response = capability::Response {
        capabilities: Capability::before_tls(),
    };
    assert_eq!(
        text(&response.serialize()),
        "* CAPABILITY IMAP4rev2 IMAP4rev1 STARTTLS LOGINDISABLED LITERAL- ID ENABLE\r\n"
    );
    let before_auth = text(
        &capability::Response {
            capabilities: Capability::before_authentication(),
        }
        .serialize(),
    );
    assert_eq!(
        before_auth,
        "* CAPABILITY IMAP4rev2 IMAP4rev1 AUTH=PLAIN SASL-IR LITERAL- ID ENABLE\r\n"
    );
    let after = text(
        &capability::Response {
            capabilities: Capability::authenticated(52_428_800),
        }
        .serialize(),
    );
    for expected in [
        " IDLE ",
        " UIDPLUS ",
        " MOVE ",
        " CONDSTORE ",
        " QRESYNC ",
        " APPENDLIMIT=52428800 ",
        " UTF8=ACCEPT ",
        " OBJECTID ",
        " SORT SORT=DISPLAY ESORT ",
        " THREAD=ORDEREDSUBJECT THREAD=REFERENCES\r\n",
    ] {
        assert!(after.contains(expected), "{expected} absent de {after}");
    }
    assert!(!after.contains("LITERAL+"));
    assert!(!after.contains("AUTH="));
}

#[test]
fn enable_namespace_id() {
    let response = enable::Response {
        enabled: vec![Enableable::CondStore, Enableable::Utf8Accept],
    };
    assert_eq!(
        text(&response.serialize()),
        "* ENABLED CONDSTORE UTF8=ACCEPT\r\n"
    );
    assert_eq!(
        text(&namespace::Response.serialize()),
        "* NAMESPACE ((\"\" \"/\")) NIL NIL\r\n"
    );
    assert_eq!(text(&id::Response.serialize()), "* ID NIL\r\n");
}

#[test]
fn select_response() {
    let response = select::Response {
        total_messages: 172,
        flags: vec![
            Flag::Answered,
            Flag::Flagged,
            Flag::Deleted,
            Flag::Seen,
            Flag::Draft,
            Flag::Keyword(Keyword::new("$Forwarded").expect("mot-clé")),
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
    assert_eq!(
        text(&response.serialize()),
        "* OK [CLOSED] Previous mailbox closed.\r\n\
         * 172 EXISTS\r\n\
         * FLAGS (\\Answered \\Flagged \\Deleted \\Seen \\Draft $Forwarded)\r\n\
         * 0 RECENT\r\n\
         * OK [PERMANENTFLAGS (\\Deleted \\Seen \\*)] Permanent flags.\r\n\
         * OK [UIDVALIDITY 3857529045] UIDs valid.\r\n\
         * OK [UIDNEXT 4392] Next predicted UID.\r\n\
         * OK [NOMODSEQ] No persistent modseq.\r\n"
    );
    let rev2 = select::Response {
        highest_modseq: Some(715_194_045_007),
        is_rev2: true,
        closed_previous: false,
        list_item: Some(ListItem::new("INBOX")),
        ..response
    };
    let written = text(&rev2.serialize());
    assert!(written.contains("* LIST () \"/\" \"INBOX\"\r\n"));
    assert!(!written.contains("RECENT"));
    assert!(written.contains("[HIGHESTMODSEQ 715194045007]"));
}

#[test]
fn list_and_status_responses() {
    let mut sent = ListItem::new("Envoyés");
    sent.attributes = vec![Attribute::HasNoChildren, Attribute::Sent];
    let mut renamed = ListItem::new("Projets/2026");
    renamed.old_name = Some("Projets/2025".to_owned());
    renamed.child_info_subscribed = true;
    let status = StatusItem {
        mailbox_name: "Envoyés".to_owned(),
        items: vec![
            (Status::Messages, StatusValue::Number(231)),
            (
                Status::MailboxId,
                StatusValue::ObjectId(ObjectId::new("Mbx-1").expect("objectid")),
            ),
        ],
    };
    let response = list::Response {
        is_utf8: false,
        is_lsub: false,
        list_items: vec![sent.clone(), renamed],
        status_items: vec![status.clone()],
    };
    assert_eq!(
        text(&response.serialize()),
        "* LIST (\\HasNoChildren \\Sent) \"/\" \"Envoy&AOk-s\"\r\n\
         * STATUS \"Envoy&AOk-s\" (MESSAGES 231 MAILBOXID (Mbx-1))\r\n\
         * LIST () \"/\" \"Projets/2026\" (\"CHILDINFO\" (\"SUBSCRIBED\") \"OLDNAME\" (\"Projets/2025\"))\r\n"
    );
    let utf8 = list::Response {
        is_utf8: true,
        is_lsub: true,
        list_items: vec![sent],
        status_items: vec![status],
    };
    assert_eq!(
        text(&utf8.serialize()),
        "* LSUB (\\HasNoChildren \\Sent) \"/\" \"Envoyés\"\r\n\
         * STATUS \"Envoyés\" (MESSAGES 231 MAILBOXID (Mbx-1))\r\n"
    );
}

#[test]
fn search_responses() {
    let response = search::Response {
        is_uid: true,
        is_esearch: true,
        ids: vec![2, 10, 11, 12, 13, 14, 15, 16, 17, 33],
        min: Some(2),
        max: None,
        count: Some(10),
        highest_modseq: None,
    };
    let mut buf = Vec::new();
    response.serialize_into(&mut buf, "A282");
    assert_eq!(
        text(&buf),
        "* ESEARCH (TAG \"A282\") UID MIN 2 ALL 2,10:17,33 COUNT 10\r\n"
    );
    let response = search::Response {
        is_uid: false,
        is_esearch: false,
        ids: vec![2, 84, 882],
        min: None,
        max: None,
        count: None,
        highest_modseq: Some(917_162_500),
    };
    let mut buf = Vec::new();
    response.serialize_into(&mut buf, "A");
    assert_eq!(text(&buf), "* SEARCH 2 84 882 (MODSEQ 917162500)\r\n");
}

#[test]
fn expunge_and_vanished() {
    let response = expunge::Response {
        use_vanished: false,
        ids: vec![3, 4, 7, 11],
    };
    // RFC 9051 §7.5.1 : chaque EXPUNGE décale les numéros suivants.
    assert_eq!(
        text(&response.serialize()),
        "* 3 EXPUNGE\r\n* 3 EXPUNGE\r\n* 5 EXPUNGE\r\n* 8 EXPUNGE\r\n"
    );
    let response = expunge::Response {
        use_vanished: true,
        ids: vec![405, 407, 410, 411, 412, 413, 414, 415],
    };
    assert_eq!(
        text(&response.serialize()),
        "* VANISHED 405,407,410:415\r\n"
    );
    let earlier = Vanished {
        earlier: true,
        uids: vec![41, 43, 44, 45],
    };
    assert_eq!(
        text(&earlier.serialize()),
        "* VANISHED (EARLIER) 41,43:45\r\n"
    );
    assert_eq!(
        Vanished {
            earlier: true,
            uids: Vec::new()
        }
        .serialize(),
        b""
    );
}

#[test]
fn quota_response() {
    let response = quota::Response {
        quota_root: Some(("INBOX".to_owned(), vec![String::new()])),
        quotas: vec![QuotaItem {
            root: String::new(),
            used_bytes: 10 * 1024,
            limit_bytes: 512 * 1024,
        }],
        is_utf8: false,
    };
    assert_eq!(
        text(&response.serialize()),
        "* QUOTAROOT \"INBOX\" \"\"\r\n* QUOTA \"\" (STORAGE 10 512)\r\n"
    );
}

#[test]
fn fetch_items_and_streamed_literals() {
    let date = parse_date_time(b"17-Jul-1996 02:44:25 -0700").expect("date");
    let flags = [Flag::Seen];
    let email_id = ObjectId::new("M6d99ac3275bb4e").expect("objectid");
    let item = FetchItem {
        sequence_number: 12,
        items: vec![
            DataItem::Flags(&flags),
            DataItem::InternalDate(date),
            DataItem::Rfc822Size(4286),
            DataItem::Uid(4827),
            DataItem::ModSeq(12_121_231_000),
            DataItem::EmailId(&email_id),
            DataItem::ThreadId(None),
            DataItem::BinarySize {
                sections: &[1, 2],
                size: 30,
            },
        ],
    };
    assert_eq!(
        text(&item.serialize()),
        "* 12 FETCH (FLAGS (\\Seen) INTERNALDATE \"17-Jul-1996 02:44:25 -0700\" \
         RFC822.SIZE 4286 UID 4827 MODSEQ (12121231000) EMAILID (M6d99ac3275bb4e) \
         THREADID NIL BINARY.SIZE[1.2] 30)\r\n"
    );
    let sections = [Section::HeaderFields {
        not: false,
        fields: vec!["From".to_owned(), "x y".to_owned()],
    }];
    let item = FetchItem {
        sequence_number: 1,
        items: vec![
            DataItem::BodySection {
                sections: &sections,
                origin: None,
                contents: b"From: a\r\n\r\n",
            },
            DataItem::Binary {
                sections: &[1],
                origin: Some(0),
                contents: b"\0x",
            },
            DataItem::Rfc822 {
                kind: Rfc822Kind::Header,
                contents: b"",
            },
        ],
    };
    assert_eq!(
        text(&item.serialize()),
        "* 1 FETCH (BODY[HEADER.FIELDS (FROM \"X Y\")] {11}\r\nFrom: a\r\n\r\n \
         BINARY[1]<0> ~{2}\r\n\0x RFC822.HEADER {0}\r\n)\r\n"
    );
    // Écriture en flux : en-tête du littéral, puis les octets envoyés par l'appelant.
    let mut buf = Vec::new();
    write_open(&mut buf, 7);
    write_body_section_prefix(&mut buf, &[Section::Part { num: 2 }], Some(0), 65_536);
    assert_eq!(text(&buf), "* 7 FETCH (BODY[2]<0> {65536}\r\n");
    let mut buf = Vec::new();
    write_close(&mut buf);
    assert_eq!(buf, b")\r\n");
}

#[test]
fn envelope_and_bodystructure_from_mime() {
    let raw = b"Date: Wed, 17 Jul 1996 02:23:25 -0700 (PDT)\r\n\
From: Terry Gray <gray@cac.washington.edu>\r\n\
Subject: IMAP4rev2 WG mtg summary and minutes\r\n\
To: imap@cac.washington.edu\r\n\
Cc: minutes@CNRI.Reston.VA.US, John Klensin <KLENSIN@MIT.EDU>\r\n\
Message-Id: <B27397-0100000@cac.washington.edu>\r\n\
MIME-Version: 1.0\r\n\
Content-Type: TEXT/PLAIN; CHARSET=US-ASCII\r\n\
\r\n\
Hello\r\n\
World\r\n";
    let parsed = mime::parse(raw, &MimeLimits::default()).expect("message");
    let mut buf = Vec::new();
    DataItem::Envelope {
        envelope: &parsed.envelope,
        is_utf8: false,
    }
    .serialize(&mut buf);
    // RFC 9051 §8 (forme de l'exemple ; adresses rendues telles qu'écrites).
    assert_eq!(
        text(&buf),
        "ENVELOPE (\"Wed, 17 Jul 1996 02:23:25 -0700 (PDT)\" \"IMAP4rev2 WG mtg summary and minutes\" \
         ((\"Terry Gray\" NIL \"gray\" \"cac.washington.edu\")) \
         ((\"Terry Gray\" NIL \"gray\" \"cac.washington.edu\")) \
         ((\"Terry Gray\" NIL \"gray\" \"cac.washington.edu\")) \
         ((NIL NIL \"imap\" \"cac.washington.edu\")) \
         ((NIL NIL \"minutes\" \"CNRI.Reston.VA.US\")(\"John Klensin\" NIL \"KLENSIN\" \"MIT.EDU\")) \
         NIL NIL \"<B27397-0100000@cac.washington.edu>\")"
    );
    let mut buf = Vec::new();
    DataItem::BodyStructure {
        part: &parsed.structure,
        extensible: false,
        is_utf8: false,
    }
    .serialize(&mut buf);
    assert_eq!(
        text(&buf),
        "BODY (\"text\" \"plain\" (\"charset\" \"US-ASCII\") NIL NIL \"7bit\" 14 2)"
    );

    // Route source obsolète dans le champ adl (script fetch-envelope d'imaptest, sous-lot 9f)
    let routed = mime::parse(
        b"Date: Thu, 15 Feb 2007 01:02:03 +0200\r\nFrom: <@route:user@domain>\r\n\r\nbody\r\n",
        &MimeLimits::default(),
    )
    .expect("message");
    let mut buf = Vec::new();
    DataItem::Envelope {
        envelope: &routed.envelope,
        is_utf8: false,
    }
    .serialize(&mut buf);
    assert!(
        text(&buf).contains("((NIL \"@route\" \"user\" \"domain\"))"),
        "{}",
        text(&buf)
    );

    let multipart = b"From: a@example.org\r\n\
Subject: =?utf-8?q?D=C3=A9j=C3=A0?=\r\n\
Content-Type: multipart/mixed; boundary=\"b\"\r\n\
\r\n\
--b\r\n\
Content-Type: text/plain\r\n\
\r\n\
texte\r\n\
--b\r\n\
Content-Type: message/rfc822\r\n\
Content-Disposition: attachment; filename=\"m.eml\"\r\n\
\r\n\
From: c@example.org\r\n\
Subject: joint\r\n\
\r\n\
corps\r\n\
--b--\r\n";
    let parsed = mime::parse(multipart, &MimeLimits::default()).expect("message");
    let mut buf = Vec::new();
    DataItem::Envelope {
        envelope: &parsed.envelope,
        is_utf8: false,
    }
    .serialize(&mut buf);
    // Sujet non ASCII réencodé pour une session sans UTF-8.
    assert!(
        text(&buf).contains("\"=?utf-8?B?RMOpasOg?=\""),
        "{}",
        text(&buf)
    );
    let mut buf = Vec::new();
    DataItem::Envelope {
        envelope: &parsed.envelope,
        is_utf8: true,
    }
    .serialize(&mut buf);
    assert!(text(&buf).contains("\"Déjà\""));
    let mut buf = Vec::new();
    DataItem::BodyStructure {
        part: &parsed.structure,
        extensible: true,
        is_utf8: false,
    }
    .serialize(&mut buf);
    let structure = text(&buf);
    assert!(structure.starts_with("BODYSTRUCTURE ((\"text\" \"plain\" NIL NIL NIL \"7bit\" 5 1 NIL NIL NIL NIL)(\"message\" \"rfc822\" NIL NIL NIL \"7bit\" "), "{structure}");
    assert!(
        structure.contains("(\"attachment\" (\"filename\" \"m.eml\"))"),
        "{structure}"
    );
    assert!(
        structure.ends_with(" \"mixed\" (\"boundary\" \"b\") NIL NIL NIL)"),
        "{structure}"
    );
    assert_eq!(
        structure.matches('(').count(),
        structure.matches(')').count(),
        "{structure}"
    );
}

#[test]
fn quoting_rules() {
    let mut buf = Vec::new();
    quoted_string(&mut buf, "a\"b\\c\r\nd\0");
    assert_eq!(buf, b"\"a\\\"b\\\\cd\"");
    let mut buf = Vec::new();
    quoted_or_literal_string(&mut buf, "line1\r\nline2");
    assert_eq!(buf, b"{12}\r\nline1\r\nline2");
    let mut buf = Vec::new();
    quoted_or_literal_string(&mut buf, "nul\0only");
    assert_eq!(buf, b"\"nulonly\"");
    let mut buf = Vec::new();
    quoted_or_literal_encoded_string(&mut buf, "Grüße", false);
    assert_eq!(buf, b"\"=?utf-8?B?R3LDvMOfZQ==?=\"");
    let mut buf = Vec::new();
    continuation(&mut buf, "Ready\r\n");
    assert_eq!(buf, b"+ Ready\r\n");
}

#[test]
fn mox_utf7_cases() {
    // `imapserver/utf7_test.go` (`TestUTF7`) : décodage, puis réencodage identique.
    for (input, output) in [
        ("plain", "plain"),
        ("&Jjo-", "☺"),
        ("test&Jjo-", "test☺"),
        ("&Jjo-test&Jjo-", "☺test☺"),
        ("&Jjo-test", "☺test"),
        ("&-", "&"),
        ("&2AHcNw-", "𐐷"),
        ("~peter/mail/&U,BTFw-/&ZeVnLIqe-", "~peter/mail/台北/日本語"),
    ] {
        assert_eq!(utf7::decode(input.as_bytes()).expect(input), output);
        assert_eq!(utf7::encode(output), input);
    }
    for input in [
        "&Jjo",               // décalage non fermé
        "&AGE-",              // « a » n'a pas besoin d'UTF-7
        "&☺-",                // base64 invalide
        "&YQ-",               // un seul octet
        "&3ADYAA-",           // demi-codets inversés
        "&AAHcAA-",           // ASCII puis demi-codet haut
        "&AAHYAA-",           // ASCII puis demi-codet bas
        "&2AAAAQ-",           // demi-codet bas puis ASCII
        "&3AAAAQ-",           // demi-codet haut puis ASCII
        "&U,BTFw-&ZeVnLIqe-", // décalage superflu
    ] {
        assert!(utf7::decode(input.as_bytes()).is_err(), "{input}");
    }
}

#[test]
fn dates() {
    let date = parse_date_time(b" 7-Feb-1994 21:52:25 -0800").expect("date");
    let mut buf = Vec::new();
    write_date_time(&mut buf, date);
    assert_eq!(buf, b"\"07-Feb-1994 21:52:25 -0800\"");
    assert!(parse_date_time(b"29-Feb-2023 00:00:00 +0000").is_err());
    assert!(parse_date_time(b"01-Jan-2026 24:00:00 +0000").is_err());
    assert!(parse_date_time(b"01-Jan-2026 10:00:00 0100").is_err());
    assert!(parse_date_time(b"01-Foo-2026 10:00:00 +0100").is_err());
    let day = parse_date(b"1-feb-1994").expect("date");
    assert_eq!(day.to_string(), "1994-02-01");
    assert!(parse_date(b"1-Feb-94").is_err());
}
