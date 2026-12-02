// SPDX-License-Identifier: AGPL-3.0-only

//! `THREAD` et `UID THREAD` (RFC 5256 §4) : arguments lus et réponse `* THREAD` en arbre
//! (parenthèses imbriquées de la grammaire `thread-list`).
//!
//! Écrit pour Lyxal OS, sans code repris : Stalwart n'écrit que des suites plates. L'écriture
//! est faite sans récursion (pile explicite) : un fil de 100 000 messages en chaîne ne consomme
//! pas la pile d'appel.

use super::push_int;
use super::search::SearchKey;
use crate::imap::thread::{Algorithm, ThreadTree};

/// Arguments de `THREAD`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Algorithme (`ORDEREDSUBJECT` ou `REFERENCES`).
    pub algorithm: Algorithm,
    /// Critères de recherche (comme `SEARCH`).
    pub criteria: SearchKey,
    /// Forme `UID THREAD`.
    pub is_uid: bool,
}

/// Réponse `* THREAD …` : fils dans leur ordre, numéros ou UID.
#[derive(Debug)]
pub struct Response {
    /// Fils.
    pub threads: Vec<ThreadTree>,
}

/// Étape d'écriture d'un arbre.
enum Step<'a> {
    Open,
    Close,
    Node(&'a ThreadTree),
}

impl Response {
    /// Écrit la réponse (`* THREAD` seul quand aucun message n'est trouvé).
    pub fn serialize_into(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(b"* THREAD");
        if !self.threads.is_empty() {
            buf.push(b' ');
        }
        for thread in &self.threads {
            serialize_thread(buf, thread);
        }
        buf.extend_from_slice(b"\r\n");
    }
}

/// `thread-list` : `"(" (thread-members / thread-nested) ")"` ; une suite d'enfants uniques
/// s'écrit à plat, un nœud de deux enfants ou plus ouvre une liste par enfant ; un nœud sans
/// message (parent manquant) n'écrit que ses enfants.
fn serialize_thread(buf: &mut Vec<u8>, thread: &ThreadTree) {
    let mut stack = vec![Step::Close, Step::Node(thread), Step::Open];
    while let Some(step) = stack.pop() {
        match step {
            Step::Open => buf.push(b'('),
            Step::Close => buf.push(b')'),
            Step::Node(node) => {
                let mut current = node;
                let mut written = false;
                loop {
                    if let Some(id) = current.id {
                        if written {
                            buf.push(b' ');
                        }
                        push_int(buf, id);
                        written = true;
                    }
                    match current.children.as_slice() {
                        [only] => current = only,
                        _ => break,
                    }
                }
                if current.children.len() >= 2 {
                    if written {
                        buf.push(b' ');
                    }
                    for child in current.children.iter().rev() {
                        stack.push(Step::Close);
                        stack.push(Step::Node(child));
                        stack.push(Step::Open);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaf(id: u32) -> ThreadTree {
        ThreadTree {
            id: Some(id),
            children: Vec::new(),
        }
    }

    fn node(id: Option<u32>, children: Vec<ThreadTree>) -> ThreadTree {
        ThreadTree { id, children }
    }

    fn written(threads: Vec<ThreadTree>) -> String {
        let mut buf = Vec::new();
        Response { threads }.serialize_into(&mut buf);
        String::from_utf8(buf).unwrap_or_default()
    }

    #[test]
    fn rfc_5256_section_4_examples() {
        // « (2)(3 6 (4 23)(44 7 96)) »
        let second = node(
            Some(3),
            vec![node(
                Some(6),
                vec![
                    node(Some(4), vec![leaf(23)]),
                    node(Some(44), vec![node(Some(7), vec![leaf(96)])]),
                ],
            )],
        );
        assert_eq!(
            written(vec![leaf(2), second]),
            "* THREAD (2)(3 6 (4 23)(44 7 96))\r\n"
        );
        // « ((3)(5)) » : parent manquant
        assert_eq!(
            written(vec![node(None, vec![leaf(3), leaf(5)])]),
            "* THREAD ((3)(5))\r\n"
        );
        assert_eq!(written(Vec::new()), "* THREAD\r\n");
    }

    #[test]
    fn a_long_chain_is_written_without_recursion() {
        let mut chain = leaf(100_000);
        for id in (1..100_000).rev() {
            chain = node(Some(id), vec![chain]);
        }
        let text = written(vec![chain]);
        assert!(text.starts_with("* THREAD (1 2 3 "));
        assert!(text.ends_with(" 99999 100000)\r\n"));
        // Libération de la chaîne sans récursion non plus
        drop(text);
    }
}
