// SPDX-License-Identifier: AGPL-3.0-only

//! Récepteur IMAP (lot 8, plan §4.3) : découpage, littéraux, `LITERAL-`, bornes, reprise après
//! une erreur, lignes brutes.

mod imap_support;

use imap_support::{receive_all, receiver};
use lyxal_mail_proto::imap::{
    Command, ImapLimits, LiteralKind, ReceiveFailure, Received, Receiver, ResponseCode,
    ResponseType, Token, MAX_LITERAL_BYTES, MAX_NON_SYNC_LITERAL_BYTES, MAX_TAG_BYTES,
};

fn requests(input: &[u8]) -> Vec<Result<Received, lyxal_mail_proto::imap::ReceiveError>> {
    receive_all(&mut receiver(), input)
}

fn single(input: &[u8]) -> lyxal_mail_proto::imap::Request {
    let mut items = requests(input);
    assert_eq!(items.len(), 1, "{items:?}");
    match items.pop() {
        Some(Ok(Received::Request(request))) => request,
        other => panic!("commande attendue : {other:?}"),
    }
}

fn failure(item: &Result<Received, lyxal_mail_proto::imap::ReceiveError>) -> ReceiveFailure {
    match item {
        Err(error) => error.reason,
        Ok(other) => panic!("refus attendu : {other:?}"),
    }
}

#[test]
fn simple_commands() {
    let request = single(b"a001 noop\r\n");
    assert_eq!(request.tag, "a001");
    assert_eq!(request.command, Command::Noop);
    assert!(request.tokens.is_empty());

    let request = single(b"A2 uid FETCH 1:* (FLAGS)\r\n");
    assert_eq!(request.command, Command::Fetch(true));
    assert_eq!(
        request.tokens,
        vec![
            Token::Atom(b"1:*".to_vec()),
            Token::ParenthesisOpen,
            Token::Atom(b"FLAGS".to_vec()),
            Token::ParenthesisClose,
        ]
    );
}

#[test]
fn quoted_strings_and_escapes() {
    let request = single(b"t LOGIN \"jo\\\"e\" \"p\\\\w\"\r\n");
    assert_eq!(
        request.tokens,
        vec![
            Token::Quoted(b"jo\"e".to_vec()),
            Token::Quoted(b"p\\w".to_vec())
        ]
    );
    let request = single(b"t SELECT \"\"\r\n");
    assert_eq!(request.tokens, vec![Token::Quoted(Vec::new())]);
}

#[test]
fn fetch_brackets_tokenized() {
    let request = single(b"t FETCH 1 BODY.PEEK[HEADER.FIELDS (DATE)]<0.10>\r\n");
    assert_eq!(
        request.tokens,
        vec![
            Token::Atom(b"1".to_vec()),
            Token::Atom(b"BODY".to_vec()),
            Token::Dot,
            Token::Atom(b"PEEK".to_vec()),
            Token::BracketOpen,
            Token::Atom(b"HEADER".to_vec()),
            Token::Dot,
            Token::Atom(b"FIELDS".to_vec()),
            Token::ParenthesisOpen,
            Token::Atom(b"DATE".to_vec()),
            Token::ParenthesisClose,
            Token::BracketClose,
            Token::Lt,
            Token::Atom(b"0".to_vec()),
            Token::Dot,
            Token::Atom(b"10".to_vec()),
            Token::Gt,
        ]
    );
    // Hors de FETCH, `.` et `[` restent dans l'atome.
    let request = single(b"t SELECT a.b[c]\r\n");
    assert_eq!(request.tokens, vec![Token::Atom(b"a.b[c]".to_vec())]);
}

fn atom(value: &[u8]) -> Token {
    Token::Atom(value.to_vec())
}

/// Dans la liste entre parenthèses d'une section, `.`, `<`, `>`, `[` et `]` appartiennent aux
/// noms de champs (`header-fld-name = astring`) ; hors de la liste, ils restent des jetons.
#[test]
fn fetch_header_field_names_keep_their_dots() {
    let request = single(b"a FETCH 1 BODY.PEEK[HEADER.FIELDS (X.Example)]\r\n");
    assert_eq!(
        request.tokens,
        vec![
            atom(b"1"),
            atom(b"BODY"),
            Token::Dot,
            atom(b"PEEK"),
            Token::BracketOpen,
            atom(b"HEADER"),
            Token::Dot,
            atom(b"FIELDS"),
            Token::ParenthesisOpen,
            atom(b"X.Example"),
            Token::ParenthesisClose,
            Token::BracketClose,
        ]
    );

    let request = single(
        b"a FETCH 1 BODY[1.2.HEADER.FIELDS.NOT (A.B C<x> [y] \"Q.R\" {3}\r\nL.M)]<0.100>\r\n",
    );
    assert_eq!(
        request.tokens,
        vec![
            atom(b"1"),
            atom(b"BODY"),
            Token::BracketOpen,
            atom(b"1"),
            Token::Dot,
            atom(b"2"),
            Token::Dot,
            atom(b"HEADER"),
            Token::Dot,
            atom(b"FIELDS"),
            Token::Dot,
            atom(b"NOT"),
            Token::ParenthesisOpen,
            atom(b"A.B"),
            atom(b"C<x>"),
            atom(b"[y]"),
            Token::Quoted(b"Q.R".to_vec()),
            Token::Literal(b"L.M".to_vec()),
            Token::ParenthesisClose,
            Token::BracketClose,
            Token::Lt,
            atom(b"0"),
            Token::Dot,
            atom(b"100"),
            Token::Gt,
        ]
    );

    // Les parenthèses de la liste des attributs ne sont pas dans une section.
    let request = single(b"a FETCH 1 (UID BODY[HEADER.FIELDS (A.B)]<5.6> FLAGS)\r\n");
    assert_eq!(
        request.tokens,
        vec![
            atom(b"1"),
            Token::ParenthesisOpen,
            atom(b"UID"),
            atom(b"BODY"),
            Token::BracketOpen,
            atom(b"HEADER"),
            Token::Dot,
            atom(b"FIELDS"),
            Token::ParenthesisOpen,
            atom(b"A.B"),
            Token::ParenthesisClose,
            Token::BracketClose,
            Token::Lt,
            atom(b"5"),
            Token::Dot,
            atom(b"6"),
            Token::Gt,
            atom(b"FLAGS"),
            Token::ParenthesisClose,
        ]
    );

    // L'état des sections ne survit pas à la commande, ni à une commande refusée.
    let items = requests(
        b"a FETCH 1 BODY[HEADER.FIELDS (A\r\nb FETCH 1 BODY[1.TEXT]\r\nc FETCH 1 BODY[HEADER.FIELDS (A\0\r\nd FETCH 1 BODY[2.MIME]\r\n",
    );
    assert_eq!(items.len(), 4, "{items:?}");
    assert_eq!(failure(&items[2]), ReceiveFailure::NulByte);
    for (index, part) in [(1, b"1"), (3, b"2")] {
        match &items[index] {
            Ok(Received::Request(request)) => assert_eq!(
                &request.tokens[1..],
                &[
                    atom(b"BODY"),
                    Token::BracketOpen,
                    atom(part),
                    Token::Dot,
                    atom(if index == 1 { b"TEXT" } else { b"MIME" }),
                    Token::BracketClose,
                ]
            ),
            other => panic!("commande attendue : {other:?}"),
        }
    }
}

/// Le découpage de l'entrée ne change pas le découpage en jetons d'une liste de section.
#[test]
fn fetch_header_field_names_any_chunking() {
    let input: &[u8] = b"a FETCH 1 BODY[1.2.HEADER.FIELDS.NOT (A.B C<x> \"Q.R\" {3}\r\nL.M)]<0.100>\r\nb UID FETCH 1:* (BODY.PEEK[HEADER.FIELDS (X.Example)] UID)\r\n";
    let whole = requests(input);
    assert_eq!(whole.len(), 2);
    for chunk in 1..=input.len() {
        let mut receiver = receiver();
        let mut items = Vec::new();
        for piece in input.chunks(chunk) {
            items.extend(receive_all(&mut receiver, piece));
        }
        assert_eq!(items, whole, "morceaux de {chunk}");
    }
}

#[test]
fn one_command_at_a_time() {
    let mut receiver = receiver();
    let input = b"a NOOP\r\nb NOOP\r\n";
    let first = receiver.ingest(input);
    assert_eq!(first.consumed, 8);
    assert!(matches!(first.item, Some(Ok(Received::Request(_)))));
    let second = receiver.ingest(&input[first.consumed..]);
    assert_eq!(second.consumed, 8);
    assert!(!receiver.has_partial_input());
}

#[test]
fn synchronizing_literal_waits_for_the_session() {
    let mut receiver = receiver();
    let input = b"a LOGIN {3}\r\n";
    let ingested = receiver.ingest(input);
    assert_eq!(ingested.consumed, input.len());
    assert_eq!(
        ingested.item,
        Some(Ok(Received::LiteralWanted {
            size: 3,
            kind: LiteralKind::Argument
        }))
    );
    // Sans décision, rien n'est consommé et l'annonce est rendue à nouveau.
    let again = receiver.ingest(b"bob");
    assert_eq!(again.consumed, 0);
    assert!(matches!(
        again.item,
        Some(Ok(Received::LiteralWanted { size: 3, .. }))
    ));
    receiver.accept_literal();
    let rest = receiver.ingest(b"bob pw\r\n");
    match rest.item {
        Some(Ok(Received::Request(request))) => assert_eq!(
            request.tokens,
            vec![Token::Literal(b"bob".to_vec()), Token::Atom(b"pw".to_vec())]
        ),
        other => panic!("{other:?}"),
    }
}

#[test]
fn refused_literal_abandons_the_command() {
    let mut receiver = receiver();
    let ingested = receiver.ingest(b"a7 APPEND INBOX {999999}\r\n");
    assert_eq!(
        ingested.item,
        Some(Ok(Received::LiteralWanted {
            size: 999_999,
            kind: LiteralKind::AppendMessage
        }))
    );
    assert_eq!(receiver.refuse_literal().as_deref(), Some("a7"));
    assert!(!receiver.has_partial_input());
    let next = receiver.ingest(b"a8 NOOP\r\n");
    assert!(matches!(next.item, Some(Ok(Received::Request(_)))));
}

#[test]
fn append_message_literal_kind_needs_authentication() {
    let mut receiver = Receiver::new(&ImapLimits::default());
    let ingested = receiver.ingest(b"a APPEND INBOX {70000}\r\n");
    // Avant authentification, un littéral d'APPEND est un littéral ordinaire : refusé (64 Kio).
    assert_eq!(
        failure(ingested.item.as_ref().expect("refus")),
        ReceiveFailure::LiteralTooBig
    );
}

#[test]
fn literal_minus_small_non_synchronizing_literal_is_read() {
    let request = single(b"a LOGIN {3+}\r\nbob {2+}\r\npw\r\n");
    assert_eq!(
        request.tokens,
        vec![
            Token::Literal(b"bob".to_vec()),
            Token::Literal(b"pw".to_vec())
        ]
    );
}

#[test]
fn literal_minus_large_non_synchronizing_literal_closes() {
    let input = format!("a APPEND INBOX {{{}+}}\r\n", MAX_NON_SYNC_LITERAL_BYTES + 1);
    let items = requests(input.as_bytes());
    assert_eq!(items.len(), 1);
    assert_eq!(failure(&items[0]), ReceiveFailure::NonSyncLiteralTooBig);
    let Err(error) = &items[0] else {
        unreachable!()
    };
    assert!(error.is_fatal());
    let response = error.response();
    assert_eq!(response.tag.as_deref(), Some("a"));
    assert_eq!(response.code, Some(ResponseCode::TooBig));
    assert_eq!(response.rtype, ResponseType::Bad);
}

#[test]
fn oversized_synchronizing_literal_is_refused_before_reading() {
    let input = format!("a SEARCH TEXT {{{}}}\r\nb NOOP\r\n", MAX_LITERAL_BYTES + 1);
    let items = requests(input.as_bytes());
    assert_eq!(items.len(), 2, "{items:?}");
    assert_eq!(failure(&items[0]), ReceiveFailure::LiteralTooBig);
    assert!(matches!(&items[1], Ok(Received::Request(request)) if request.tag == "b"));
}

#[test]
fn error_skips_rest_of_line_with_non_sync_literal() {
    // Commande inconnue : le reste de la ligne, littéral non synchronisé compris, est sauté.
    let items = requests(b"a FROB x {5+}\r\nhello y\r\nb NOOP\r\n");
    assert_eq!(items.len(), 2, "{items:?}");
    assert_eq!(failure(&items[0]), ReceiveFailure::UnknownCommand);
    assert!(matches!(&items[1], Ok(Received::Request(request)) if request.tag == "b"));
}

#[test]
fn error_with_synchronizing_literal_does_not_wait() {
    // Le client attend `+` : la commande refusée, la ligne suivante est une commande.
    let items = requests(b"a FROB {5}\r\nb NOOP\r\n");
    assert_eq!(items.len(), 2, "{items:?}");
    assert!(matches!(&items[1], Ok(Received::Request(request)) if request.tag == "b"));
}

#[test]
fn unreadable_literal_closes() {
    let items = requests(b"a LOGIN {5}x\r\n");
    assert_eq!(failure(&items[0]), ReceiveFailure::UnreadableLiteral);
    let items = requests(b"a LOGIN {12345678901}\r\n");
    assert_eq!(failure(&items[0]), ReceiveFailure::UnreadableLiteral);
    // Après une erreur fatale, le récepteur reste fermé.
    let mut receiver = receiver();
    let _ = receive_all(&mut receiver, b"a LOGIN {5}x\r\n");
    let next = receiver.ingest(b"b NOOP\r\n");
    assert!(matches!(next.item, Some(Err(error)) if error.reason == ReceiveFailure::Closed));
}

#[test]
fn malformed_literal_announcement_is_not_fatal() {
    let items = requests(b"a LOGIN {abc}\r\nb NOOP\r\n");
    assert_eq!(failure(&items[0]), ReceiveFailure::InvalidLiteral);
    assert!(matches!(&items[1], Ok(Received::Request(_))));
}

#[test]
fn tag_rules() {
    let items = requests(b"a+b NOOP\r\n");
    assert_eq!(failure(&items[0]), ReceiveFailure::InvalidTag);
    let long = format!("{} NOOP\r\nb NOOP\r\n", "t".repeat(MAX_TAG_BYTES + 1));
    let items = requests(long.as_bytes());
    assert_eq!(failure(&items[0]), ReceiveFailure::InvalidTag);
    assert!(matches!(&items[1], Ok(Received::Request(_))));
    let items = requests(b"a\r\n");
    assert_eq!(failure(&items[0]), ReceiveFailure::MissingCommand);
    let items = requests(b"a \r\nb NOOP\r\n");
    assert_eq!(failure(&items[0]), ReceiveFailure::MissingCommand);
    assert!(matches!(&items[1], Ok(Received::Request(request)) if request.tag == "b"));
}

#[test]
fn uid_prefix_rules() {
    assert_eq!(
        failure(&requests(b"a UID\r\n")[0]),
        ReceiveFailure::MissingCommand
    );
    assert_eq!(
        failure(&requests(b"a UID NOOP\r\n")[0]),
        ReceiveFailure::UnknownCommand
    );
    assert_eq!(
        failure(&requests(b"a UID UID FETCH 1 FLAGS\r\n")[0]),
        ReceiveFailure::UnknownCommand
    );
}

#[test]
fn refused_extensions_are_unknown_commands() {
    for line in [
        "a SORT (DATE) UTF-8 ALL",
        "a THREAD REFERENCES UTF-8 ALL",
        "a GETACL INBOX",
        "a GETMETADATA INBOX /private/comment",
        "a UNAUTHENTICATE",
        "a COMPRESS DEFLATE",
    ] {
        let input = format!("{line}\r\n");
        assert_eq!(
            failure(&requests(input.as_bytes())[0]),
            ReceiveFailure::UnknownCommand,
            "{line}"
        );
    }
}

#[test]
fn nul_byte_and_cr_in_quoted_refused() {
    assert_eq!(
        failure(&requests(b"a SELECT in\0box\r\n")[0]),
        ReceiveFailure::NulByte
    );
    assert_eq!(
        failure(&requests(b"a SELECT \"in\rbox\"\r\n")[0]),
        ReceiveFailure::UnterminatedQuoted
    );
    assert_eq!(
        failure(&requests(b"a SELECT \"inbox\r\n")[0]),
        ReceiveFailure::UnterminatedQuoted
    );
}

#[test]
fn line_limit() {
    let limits = ImapLimits::new(8_192, 1 << 20, 1 << 20).expect("limites");
    let mut receiver = Receiver::new(&limits);
    receiver.set_authenticated(true);
    let long = format!("a SEARCH TEXT {}\r\nb NOOP\r\n", "x".repeat(9_000));
    let items = receive_all(&mut receiver, long.as_bytes());
    assert_eq!(failure(&items[0]), ReceiveFailure::LineTooLong);
    assert!(matches!(&items[1], Ok(Received::Request(request)) if request.tag == "b"));
}

#[test]
fn command_limit_before_authentication() {
    // Avant authentification : 64 Kio par commande, littéraux compris.
    let mut receiver = Receiver::new(&ImapLimits::default());
    let mut items = Vec::new();
    let mut command = b"a ID (".to_vec();
    for index in 0..3 {
        command.extend_from_slice(format!("\"f{index}\" {{30000}}\r\n").as_bytes());
        let ingested = receiver.ingest(&command);
        command.clear();
        match ingested.item {
            Some(Ok(Received::LiteralWanted { .. })) => {
                receiver.accept_literal();
                let data = vec![b'x'; 30_000];
                let _ = receiver.ingest(&data);
            }
            Some(other) => {
                items.push(other);
                break;
            }
            None => {}
        }
    }
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(failure(&items[0]), ReceiveFailure::LiteralTooBig);
}

#[test]
fn literal_count_limit() {
    let mut receiver = receiver();
    let mut command = b"a ID (".to_vec();
    for _ in 0..1_001 {
        command.extend_from_slice(b"{0+}\r\n");
    }
    command.extend_from_slice(b")\r\n");
    let items = receive_all(&mut receiver, &command);
    assert_eq!(failure(&items[0]), ReceiveFailure::TooManyLiterals);
}

#[test]
fn raw_line_mode() {
    let mut receiver = receiver();
    receiver.expect_line();
    let ingested = receiver.ingest(b"AGFsaWNlAHB3\r\na NOOP\r\n");
    assert_eq!(ingested.consumed, 14);
    match ingested.item {
        Some(Ok(Received::Line(line))) => assert_eq!(line.as_bytes(), b"AGFsaWNlAHB3"),
        other => panic!("{other:?}"),
    }
    // Retour aux commandes.
    let next = receiver.ingest(b"a NOOP\r\n");
    assert!(matches!(next.item, Some(Ok(Received::Request(_)))));
    // `DONE` d'`IDLE`, découpé.
    receiver.expect_line();
    assert_eq!(receiver.ingest(b"DO").item, None);
    match receiver.ingest(b"NE\r\n").item {
        Some(Ok(Received::Line(line))) => assert!(line.as_bytes().eq_ignore_ascii_case(b"done")),
        other => panic!("{other:?}"),
    }
}

#[test]
fn request_debug_hides_arguments() {
    let request = single(b"a LOGIN alice s3cret\r\n");
    let debug = format!("{request:?}");
    assert!(!debug.contains("s3cret"), "{debug}");
    assert!(!debug.contains("alice"), "{debug}");
}

#[test]
fn error_response_never_echoes_input() {
    let items = requests(b"secret-tag FROBNICATE password\r\n");
    let Err(error) = &items[0] else {
        panic!("refus attendu")
    };
    let bytes = error.response().into_bytes();
    let text = String::from_utf8(bytes).expect("ASCII");
    assert_eq!(text, "secret-tag BAD Unrecognized command.\r\n");
}

#[test]
fn has_partial_input_after_starttls() {
    let mut receiver = receiver();
    let ingested = receiver.ingest(b"a STARTTLS\r\nb LOG");
    assert!(matches!(ingested.item, Some(Ok(Received::Request(_)))));
    assert_eq!(ingested.consumed, 12);
    // L'entrée lue d'avance reste à l'appelant, qui la refuse (lot 3).
    assert!(!receiver.has_partial_input());
    let _ = receiver.ingest(b"b LOG");
    assert!(receiver.has_partial_input());
}
