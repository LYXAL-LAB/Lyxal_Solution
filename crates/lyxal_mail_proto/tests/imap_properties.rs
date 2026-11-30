// SPDX-License-Identifier: AGPL-3.0-only

//! Propriétés de la syntaxe IMAP (plan du lot 8, §4.5) : un nom UTF-8 → UTF-7 modifié → UTF-8
//! est inchangé ; une chaîne écrite puis relue par le récepteur donne la même valeur ; un
//! ensemble de séquences écrit puis relu aussi ; aucun découpage de l'entrée ne change le
//! résultat du récepteur.

mod imap_support;

use imap_support::receiver;
use lyxal_mail_proto::imap::response::{quoted_or_literal_string, serialize_sequence};
use lyxal_mail_proto::imap::{
    parse_sequence_set, utf7, Flag, Keyword, ReceiveError, Received, Receiver, Token,
};
use proptest::prelude::*;

/// Tout ce que rend le récepteur pour `input` découpé en morceaux de `chunk` octets.
fn receive_chunked(input: &[u8], chunk: usize) -> Vec<Result<Received, ReceiveError>> {
    let mut receiver: Receiver = receiver();
    let mut items = Vec::new();
    for piece in input.chunks(chunk.max(1)) {
        let mut rest = piece;
        loop {
            let ingested = receiver.ingest(rest);
            rest = &rest[ingested.consumed..];
            match ingested.item {
                Some(Ok(Received::LiteralWanted { .. })) => receiver.accept_literal(),
                Some(item) => {
                    let fatal = matches!(&item, Err(error) if error.is_fatal());
                    items.push(item);
                    if fatal {
                        return items;
                    }
                }
                None => {}
            }
            if rest.is_empty() {
                break;
            }
        }
    }
    items
}

fn command_strategy() -> impl Strategy<Value = Vec<u8>> {
    let fixed = prop::sample::select(vec![
        &b"a NOOP\r\n"[..],
        b"b UID FETCH 1:* (FLAGS BODY.PEEK[HEADER.FIELDS (From)]<0.10>)\r\n",
        b"k FETCH 2 BODY[1.HEADER.FIELDS.NOT (X.A \"Y.B\" {3}\r\nZ.C)]<1.2>\r\n",
        b"l FETCH 3 BODY[HEADER.FIELDS (A.B\r\n",
        b"c LOGIN {5}\r\nalice \"p\\\"w\"\r\n",
        b"d SEARCH TEXT {3+}\r\nabc OR SEEN (NOT DRAFT)\r\n",
        b"e FROB {4+}\r\nxxxx\r\n",
        b"f SELECT \"unterminated\r\n",
        b"g APPEND INBOX (\\Seen) {3}\r\nabc\r\n",
        b"  \r\n",
        b"h\r\n",
        b"i UID\r\n",
        b"j SELECT in\0box\r\n",
    ]);
    prop::collection::vec(fixed, 1..8).prop_map(|parts| parts.concat())
}

/// Cas trouvés par la cible de fuzzing `imap_receiver` : une borne dépassée au milieu d'une
/// étiquette, d'un nom de commande, d'un argument ou d'une chaîne arrête la lecture au même
/// octet quel que soit le découpage.
#[test]
fn overflow_point_does_not_depend_on_chunking() {
    let cases: Vec<Vec<u8>> = vec![
        [
            "x".repeat(130).as_bytes(),
            b"\x0c\"b\"\"'.\r\xff\x07 {6960}\xff\xff\r\nb NOOP\r\n",
        ]
        .concat(),
        [
            b"a ".as_slice(),
            "C".repeat(20).as_bytes(),
            b"\x0c\"q {5+}\r\nabcde\r\nb NOOP\r\n",
        ]
        .concat(),
        [
            b"a SEARCH TEXT \"".as_slice(),
            "y".repeat(70_000).as_bytes(),
            b" \" {3+}\r\nabc\r\nb NOOP\r\n",
        ]
        .concat(),
        [
            b"a SEARCH TEXT ".as_slice(),
            "z".repeat(70_000).as_bytes(),
            b"\x0c\"q\" {3+}\r\nabc\r\nb NOOP\r\n",
        ]
        .concat(),
    ];
    for input in cases {
        let whole = receive_chunked(&input, input.len());
        for chunk in 1..40 {
            assert_eq!(whole, receive_chunked(&input, chunk), "morceaux de {chunk}");
        }
    }
}

proptest! {
    #[test]
    fn utf7_round_trip(name in "\\PC{0,40}") {
        let encoded = utf7::encode(&name);
        prop_assert!(encoded.is_ascii());
        prop_assert_eq!(utf7::decode(encoded.as_bytes()).expect("décodage"), name);
    }

    #[test]
    fn chunking_does_not_change_the_result(input in command_strategy(), chunk in 1usize..24) {
        let whole = receive_chunked(&input, input.len());
        let pieces = receive_chunked(&input, chunk);
        prop_assert_eq!(whole, pieces);
    }

    #[test]
    fn arbitrary_bytes_never_panic(input in prop::collection::vec(any::<u8>(), 0..512), chunk in 1usize..32) {
        let _ = receive_chunked(&input, chunk);
    }

    #[test]
    fn written_string_reads_back(value in "[\\x01-\\x7f]{0,64}") {
        let mut command = b"a SUBSCRIBE ".to_vec();
        quoted_or_literal_string(&mut command, &value);
        command.extend_from_slice(b"\r\n");
        let items = receive_chunked(&command, command.len());
        prop_assert_eq!(items.len(), 1);
        let Some(Ok(Received::Request(request))) = items.into_iter().next() else {
            return Err(TestCaseError::fail("commande attendue"));
        };
        let read = request.tokens.first().and_then(Token::as_argument).map(<[u8]>::to_vec);
        prop_assert_eq!(read, Some(value.into_bytes()));
    }

    #[test]
    fn sequence_set_round_trip(mut ids in prop::collection::vec(1u32..5_000, 1..200)) {
        ids.sort_unstable();
        ids.dedup();
        let mut written = Vec::new();
        serialize_sequence(&mut written, &ids);
        let set = parse_sequence_set(&written).expect("ensemble");
        let max = *ids.last().expect("non vide");
        let resolved = set.resolve(max).expect("sans $");
        let expanded: Vec<u32> = resolved
            .iter()
            .flat_map(|&(start, end)| start..=end)
            .collect();
        prop_assert_eq!(expanded, ids);
    }

    #[test]
    fn keyword_round_trip(keyword in "[!#$&'+-\\[^-z|~]{1,128}") {
        let flag = Flag::Keyword(Keyword::new(&keyword).expect("mot-clé"));
        let mut written = Vec::new();
        flag.serialize(&mut written);
        prop_assert_eq!(Flag::parse_imap(&written).expect("relu"), flag);
    }
}
