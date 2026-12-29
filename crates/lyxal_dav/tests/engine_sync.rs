// SPDX-License-Identifier: AGPL-3.0-only

//! Synchronisation tirée au sort : un client qui suit les jetons garde la même copie que le serveur,
//! quels que soient les pages, les limites et les écritures faites pendant une réponse.

mod support;

use proptest::prelude::*;
use std::{collections::BTreeMap, sync::Arc};
use support::{
    client::send,
    memory_store::{MemoryStore, Node, NodeKind},
};

const CAL: &str = "/dav/alpha/calendars/jean/pro/";

#[derive(Debug, Clone)]
enum Step {
    Put(u8),
    Delete(u8),
    Move(u8, u8),
    /// Écriture par un autre, pendant la prochaine réponse en plusieurs pages.
    During(u8),
    Sync(Option<u8>),
}

fn step() -> impl Strategy<Value = Step> {
    let name = 0..12_u8;
    prop_oneof![
        4 => name.clone().prop_map(Step::Put),
        2 => name.clone().prop_map(Step::Delete),
        1 => (name.clone(), name.clone()).prop_map(|(from, to)| Step::Move(from, to)),
        1 => name.prop_map(Step::During),
        2 => prop::option::of(1..5_u8).prop_map(Step::Sync),
    ]
}

fn address(name: u8) -> String {
    format!("{CAL}{name}.ics")
}

/// Client qui ne connaît que les réponses.
#[derive(Default)]
struct Client {
    token: String,
    copy: BTreeMap<String, String>,
}

impl Client {
    /// Une requête ; vrai s'il faut recommencer.
    fn sync(&mut self, store: &Arc<MemoryStore>, limit: Option<u8>) -> bool {
        let limit = limit.map_or(String::new(), |limit| {
            format!("<limit><nresults>{limit}</nresults></limit>")
        });
        let body = format!(
            "<sync-collection xmlns=\"DAV:\"><sync-token>{}</sync-token><sync-level>1</sync-level>{limit}<prop><getetag/></prop></sync-collection>",
            self.token
        );
        let reply = send(store, "REPORT", CAL, &[], &body);
        assert_eq!(reply.status, 207, "{}", reply.body);
        let mut more = false;
        let mut seen = Vec::new();
        for response in reply.body.split("<d:response>").skip(1) {
            let href = inside(response, "d:href").unwrap();
            assert!(!seen.contains(&href), "adresse rendue deux fois");
            seen.push(href.clone());
            if href == CAL {
                assert!(response.contains("507 Insufficient Storage"));
                more = true;
            } else if let Some(tag) = inside(response, "d:getetag") {
                self.copy.insert(href, tag);
            } else {
                assert!(response.contains("404 Not Found"));
                self.copy.remove(&href);
            }
        }
        self.token = inside(&reply.body, "d:sync-token").unwrap();
        more
    }
}

fn inside(text: &str, name: &str) -> Option<String> {
    let (_, rest) = text.split_once(&format!("<{name}>"))?;
    Some(rest.split_once(&format!("</{name}>"))?.0.to_string())
}

proptest! {
    #[test]
    fn a_client_that_follows_the_tokens_has_the_same_copy(
        steps in prop::collection::vec(step(), 0..60),
        page in 1..6_usize,
        last in prop::option::of(1..4_u8),
    ) {
        let store = MemoryStore::paged(page);
        store.add(CAL, Node::new(NodeKind::Calendar { id: 3 }));
        let store = Arc::new(store);
        let mut client = Client::default();
        for (count, step) in steps.into_iter().enumerate() {
            match step {
                Step::Put(name) => store.add_object(&address(name), &format!("{count}\n")),
                Step::Delete(name) => store.remove(&address(name)),
                Step::Move(from, to) => {
                    let to = address(to);
                    send(&store, "MOVE", &address(from), &[("Destination", &to)], "");
                }
                Step::During(name) => store.rival(&address(name), &format!("{count} autre\n")),
                Step::Sync(limit) => {
                    client.sync(&store, limit);
                }
            }
        }
        // Tant qu'une écriture attend, une réponse de plus peut la révéler.
        let mut turns = 0;
        while client.sync(&store, last) || client.copy != store.members_of(CAL) {
            turns += 1;
            prop_assert!(turns < 200);
        }
        prop_assert_eq!(client.copy, store.members_of(CAL));
    }
}
