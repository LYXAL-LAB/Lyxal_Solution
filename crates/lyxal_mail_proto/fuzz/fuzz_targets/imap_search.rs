// SPDX-License-Identifier: AGPL-3.0-only

//! Critères de `SEARCH` (lot 8) : aucun arrêt ni débordement de pile, quelles que soient
//! l'imbrication et la longueur des critères ; arbre rendu sous les bornes du plan §4.3.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::imap::response::search::SearchKey;
use lyxal_mail_proto::imap::{
    ImapLimits, ParseContext, ParsedCommand, Received, Receiver, MAX_SEARCH_DEPTH, MAX_SEARCH_KEYS,
};

/// Profondeur et nombre de nœuds, par une pile explicite.
fn measure(root: &SearchKey) -> (usize, usize) {
    let mut stack = vec![(root, 1usize)];
    let (mut depth, mut nodes) = (0, 0);
    while let Some((key, level)) = stack.pop() {
        depth = depth.max(level);
        nodes += 1;
        match key {
            SearchKey::And(keys) => stack.extend(keys.iter().map(|key| (key, level + 1))),
            SearchKey::Or(first, second) => {
                stack.push((first, level + 1));
                stack.push((second, level + 1));
            }
            SearchKey::Not(key) => stack.push((key, level + 1)),
            _ => {}
        }
    }
    (depth, nodes)
}

fuzz_target!(|raw: &[u8]| {
    let mut command = b"a UID SEARCH ".to_vec();
    command.extend(raw.iter().map(|&b| if b == b'\n' { b' ' } else { b }));
    command.extend_from_slice(b"\r\n");
    let mut receiver = Receiver::new(&ImapLimits::default());
    receiver.set_authenticated(true);
    let mut rest = command.as_slice();
    while !rest.is_empty() {
        let ingested = receiver.ingest(rest);
        rest = &rest[ingested.consumed..];
        match ingested.item {
            Some(Ok(Received::LiteralWanted { .. })) => receiver.accept_literal(),
            Some(Ok(Received::Request(request))) => {
                if let Ok((_, ParsedCommand::Search(arguments))) =
                    request.parse(ParseContext::default())
                {
                    let (depth, nodes) = measure(&arguments.criteria);
                    assert!(depth <= MAX_SEARCH_DEPTH + 2);
                    assert!(nodes <= 2 * MAX_SEARCH_KEYS + 2);
                }
                return;
            }
            Some(_) => return,
            None => {}
        }
    }
});
