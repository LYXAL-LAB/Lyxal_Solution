// SPDX-License-Identifier: AGPL-3.0-only

//! Aides communes aux essais de la syntaxe IMAP.

#![allow(dead_code)]

use lyxal_mail_proto::imap::{
    ImapLimits, ParseContext, ParseFailure, ParsedCommand, ProtocolVersion, ReceiveError, Received,
    Receiver, Request,
};

/// Récepteur authentifié aux limites par défaut.
pub fn receiver() -> Receiver {
    let mut receiver = Receiver::new(&ImapLimits::default());
    receiver.set_authenticated(true);
    receiver
}

/// Tout ce que rend le récepteur pour `input` lu d'un bloc ; les littéraux synchronisés sont
/// acceptés.
pub fn receive_all(receiver: &mut Receiver, input: &[u8]) -> Vec<Result<Received, ReceiveError>> {
    let mut items = Vec::new();
    let mut rest = input;
    loop {
        let ingested = receiver.ingest(rest);
        rest = &rest[ingested.consumed..];
        match ingested.item {
            Some(Ok(Received::LiteralWanted { .. })) => {
                receiver.accept_literal();
            }
            Some(item) => {
                let fatal = matches!(&item, Err(error) if error.is_fatal());
                items.push(item);
                if fatal {
                    return items;
                }
            }
            None => {
                if rest.is_empty() {
                    return items;
                }
            }
        }
        if rest.is_empty() && ingested.consumed == 0 {
            return items;
        }
    }
}

/// Seule commande de `line` (CRLF ajouté), littéraux acceptés.
pub fn request(line: &str) -> Request {
    let mut receiver = receiver();
    let mut input = line.as_bytes().to_vec();
    input.extend_from_slice(b"\r\n");
    let mut items = receive_all(&mut receiver, &input);
    assert_eq!(
        items.len(),
        1,
        "une commande attendue pour {line:?} : {items:?}"
    );
    match items.pop() {
        Some(Ok(Received::Request(request))) => request,
        other => panic!("commande attendue pour {line:?} : {other:?}"),
    }
}

/// Session IMAP4rev1 sans `UTF8=ACCEPT`.
pub const REV1: ParseContext = ParseContext {
    version: ProtocolVersion::Rev1,
    utf8_accept: false,
};

/// Session IMAP4rev2.
pub const REV2: ParseContext = ParseContext {
    version: ProtocolVersion::Rev2,
    utf8_accept: false,
};

/// Commande lue et analysée (session rev1).
pub fn parse(line: &str) -> Result<ParsedCommand, ParseFailure> {
    parse_with(line, REV1)
}

/// Commande lue et analysée dans le contexte donné.
pub fn parse_with(line: &str, ctx: ParseContext) -> Result<ParsedCommand, ParseFailure> {
    request(line).parse(ctx).map(|(_, command)| command)
}

/// Commande valide (analyse réussie).
pub fn ok(line: &str) -> ParsedCommand {
    match parse(line) {
        Ok(command) => command,
        Err(error) => panic!("{line:?} refusée : {error:?}"),
    }
}

/// Vrai si la commande est refusée, à la lecture ou à l'analyse.
pub fn is_bad(line: &str) -> bool {
    let mut receiver = receiver();
    let mut input = line.as_bytes().to_vec();
    input.extend_from_slice(b"\r\n");
    match receive_all(&mut receiver, &input).into_iter().next() {
        Some(Ok(Received::Request(request))) => request.parse(REV1).is_err(),
        _ => true,
    }
}

/// Réponse écrite par un `ImapResponse`, en texte.
pub fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("réponse UTF-8")
}
