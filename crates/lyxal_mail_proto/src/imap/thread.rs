// SPDX-License-Identifier: AGPL-3.0-only

//! Algorithmes de fil de `THREAD` (RFC 5256 §2.1 `ORDEREDSUBJECT`, §2.2 `REFERENCES`), purs :
//! sans base, sans réseau, sans `tokio`.
//!
//! La session lit les messages trouvés (projection `thread` de `lyxal_mail`), les remet un à
//! un au [`Threader`] dans l'ordre des numéros de séquence, puis demande les fils
//! ([`Threader::finish`]). Les identifiants de messages et les sujets sont rangés une fois
//! chacun (table d'internement) : la mémoire tenue est rendue par [`Threader::memory`], pour
//! que l'appelant la réserve sur son budget.
//!
//! Bornes : aucune récursion (piles et parcours explicites, arbres libérés sans récursion) ;
//! les liens sont des listes doublement chaînées (retrait d'un enfant en temps constant) ; le
//! contrôle des boucles (`REFERENCES`, étape 1) remonte les ancêtres et compte ses pas : au-delà
//! de [`Threader::finish`] budget, [`ThreadError::TooComplex`].
//!
//! Le fil d'IMAP est indépendant du fil rangé de JMAP (`THREADID`, décision M7, qui ne fusionne
//! jamais) : les deux peuvent différer, comme chez Dovecot.
//!
//! Écrit pour Lyxal OS d'après la RFC 5256, sans code repris (Stalwart ne calcule pas ces
//! arbres : il rend les fils plats de son index).

use std::collections::HashMap;
use std::fmt;

/// Références gardées au plus par message (les plus récentes).
pub const MAX_THREAD_REFERENCES: usize = 50;

/// Pas de calcul permis par message (contrôle des boucles, retraits), en plus d'un socle fixe.
const STEPS_PER_MESSAGE: u64 = 256;
const BASE_STEPS: u64 = 1_000_000;

/// Algorithme de `THREAD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    /// `ORDEREDSUBJECT` (RFC 5256 §2.1).
    OrderedSubject,
    /// `REFERENCES` (RFC 5256 §2.2).
    References,
}

impl Algorithm {
    /// Algorithme nommé, sans égard à la casse ; `None` s'il est inconnu.
    pub fn parse(name: &[u8]) -> Option<Self> {
        if name.eq_ignore_ascii_case(b"ORDEREDSUBJECT") {
            Some(Algorithm::OrderedSubject)
        } else if name.eq_ignore_ascii_case(b"REFERENCES") {
            Some(Algorithm::References)
        } else {
            None
        }
    }
}

/// Nœud d'un fil : un message (`id` : numéro de séquence ou UID), ou un parent manquant
/// (`id` absent) qui réunit ses enfants. Libéré sans récursion.
pub struct ThreadTree {
    /// Message, absent pour un parent manquant.
    pub id: Option<u32>,
    /// Enfants, dans l'ordre de la date d'envoi.
    pub children: Vec<ThreadTree>,
}

impl fmt::Debug for ThreadTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ThreadTree")
            .field("id", &self.id)
            .field("children", &self.children.len())
            .finish()
    }
}

impl Drop for ThreadTree {
    fn drop(&mut self) {
        let mut pending = std::mem::take(&mut self.children);
        while let Some(mut node) = pending.pop() {
            pending.append(&mut node.children);
        }
    }
}

/// Refus du calcul des fils.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ThreadError {
    /// Références trop enchevêtrées : budget de calcul épuisé.
    #[error("fils trop complexes à calculer")]
    TooComplex,
}

/// Message remis au [`Threader`].
#[derive(Debug, Clone, Copy)]
pub struct ThreadMessage<'a> {
    /// Numéro rendu (séquence, ou UID pour `UID THREAD`) ; croissant avec la séquence.
    pub id: u32,
    /// `Message-ID`, sans chevrons.
    pub message_id: Option<&'a str>,
    /// `References`, sans chevrons, du plus ancien au plus récent.
    pub references: &'a [String],
    /// Premier identifiant de `In-Reply-To` (pris quand `References` est vide).
    pub in_reply_to: Option<&'a str>,
    /// Sujet de base (RFC 5256 §2.1).
    pub base_subject: Option<&'a str>,
    /// Le sujet portait une marque de réponse ou de transfert (RFC 5256 §2.1).
    pub reply: bool,
    /// Date d'envoi (champ `Date`, date interne à défaut), en secondes depuis 1970.
    pub date: i64,
}

/// Message rangé : chaînes remplacées par leur rang dans les tables.
struct Entry {
    id: u32,
    message_id: Option<u32>,
    references: Vec<u32>,
    subject: u32,
    reply: bool,
    date: i64,
}

/// Calcul des fils d'un ensemble de messages.
pub struct Threader {
    algorithm: Algorithm,
    entries: Vec<Entry>,
    ids: HashMap<Box<str>, u32>,
    subjects: HashMap<Box<str>, u32>,
    /// Sujets par rang (le rang 0 est le sujet vide).
    subject_texts: Vec<Box<str>>,
    bytes: usize,
}

/// Octets comptés pour une chaîne rangée (texte, clé de la table, rang).
/// Identifiant de message sans guillemets (RFC 5256 §3, REFERENCES étape 1 : `<"abc"@x>` et
/// `<abc@x>` sont le même identifiant) : guillemets retirés, caractère échappé par `\` dans
/// une partie entre guillemets gardé seul.
fn unquote_id(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains('"') {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut quoted = false;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => quoted = !quoted,
            '\\' if quoted => {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            }
            other => out.push(other),
        }
    }
    std::borrow::Cow::Owned(out)
}

fn interned_bytes(text: &str) -> usize {
    text.len() + 48
}

impl Threader {
    /// Calcul vide.
    pub fn new(algorithm: Algorithm) -> Self {
        let mut subjects = HashMap::new();
        subjects.insert(Box::<str>::from(""), 0);
        Self {
            algorithm,
            entries: Vec::new(),
            ids: HashMap::new(),
            subjects,
            subject_texts: vec![Box::from("")],
            bytes: 64,
        }
    }

    /// Mémoire tenue, en octets (estimation : messages, tables d'internement).
    pub fn memory(&self) -> usize {
        self.bytes
    }

    /// Nombre de messages remis.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Vrai si aucun message n'a été remis.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn intern_id(&mut self, text: &str) -> Option<u32> {
        let text = unquote_id(text.trim());
        let text = text.as_ref();
        if text.is_empty() {
            return None;
        }
        if let Some(rank) = self.ids.get(text) {
            return Some(*rank);
        }
        let rank = u32::try_from(self.ids.len()).ok()?;
        self.bytes += interned_bytes(text);
        self.ids.insert(Box::from(text), rank);
        Some(rank)
    }

    fn intern_subject(&mut self, text: Option<&str>) -> u32 {
        // Comparaison i;ascii-casemap (RFC 5256 §2.1)
        let key = text.unwrap_or_default().trim().to_ascii_lowercase();
        if let Some(rank) = self.subjects.get(key.as_str()) {
            return *rank;
        }
        let Ok(rank) = u32::try_from(self.subject_texts.len()) else {
            return 0;
        };
        self.bytes += 2 * interned_bytes(&key);
        self.subject_texts.push(Box::from(key.as_str()));
        self.subjects.insert(Box::from(key), rank);
        rank
    }

    /// Remet un message (dans l'ordre des numéros de séquence) ; rend les octets ajoutés à
    /// [`Threader::memory`].
    pub fn push(&mut self, message: ThreadMessage<'_>) -> usize {
        let before = self.bytes;
        let message_id = message.message_id.and_then(|id| self.intern_id(id));
        // RFC 5256 §2.2, étape 1 : In-Reply-To quand References n'a aucun identifiant valide
        let start = message
            .references
            .len()
            .saturating_sub(MAX_THREAD_REFERENCES);
        let mut references: Vec<u32> = message.references[start..]
            .iter()
            .filter_map(|id| self.intern_id(id))
            .collect();
        if references.is_empty() {
            references.extend(message.in_reply_to.and_then(|id| self.intern_id(id)));
        }
        let subject = self.intern_subject(message.base_subject);
        self.bytes += 64 + references.len() * 4;
        self.entries.push(Entry {
            id: message.id,
            message_id,
            references,
            subject,
            reply: message.reply,
            date: message.date,
        });
        self.bytes - before
    }

    /// Fils, dans l'ordre de la RFC 5256.
    ///
    /// # Errors
    ///
    /// [`ThreadError::TooComplex`] quand le contrôle des boucles dépasse son budget.
    pub fn finish(mut self) -> Result<Vec<ThreadTree>, ThreadError> {
        self.entries.sort_by_key(|entry| entry.id);
        match self.algorithm {
            Algorithm::OrderedSubject => Ok(self.ordered_subject()),
            Algorithm::References => References::new(&self).run(),
        }
    }

    /// RFC 5256 §2.1 : tri par sujet de base puis date ; un fil par sujet, son premier message
    /// parent de tous les autres ; fils triés par la date de leur premier message.
    fn ordered_subject(&self) -> Vec<ThreadTree> {
        let mut order: Vec<usize> = (0..self.entries.len()).collect();
        order.sort_by(|&a, &b| {
            let (a, b) = (&self.entries[a], &self.entries[b]);
            self.subject_texts[a.subject as usize]
                .cmp(&self.subject_texts[b.subject as usize])
                .then(a.date.cmp(&b.date))
                .then(a.id.cmp(&b.id))
        });
        let mut threads: Vec<((i64, u32), ThreadTree)> = Vec::new();
        let mut position = 0;
        while position < order.len() {
            let first = &self.entries[order[position]];
            let mut end = position + 1;
            while end < order.len() && self.entries[order[end]].subject == first.subject {
                end += 1;
            }
            let children = order[position + 1..end]
                .iter()
                .map(|&index| ThreadTree {
                    id: Some(self.entries[index].id),
                    children: Vec::new(),
                })
                .collect();
            threads.push((
                (first.date, first.id),
                ThreadTree {
                    id: Some(first.id),
                    children,
                },
            ));
            position = end;
        }
        threads.sort_by_key(|(key, _)| *key);
        threads.into_iter().map(|(_, tree)| tree).collect()
    }
}

const NONE: u32 = u32::MAX;

/// Conteneur de l'algorithme `REFERENCES` : message (ou parent manquant) et liens chaînés.
#[derive(Clone, Copy)]
struct Container {
    message: u32,
    parent: u32,
    first_child: u32,
    last_child: u32,
    previous: u32,
    next: u32,
}

impl Container {
    fn new(message: u32) -> Self {
        Self {
            message,
            parent: NONE,
            first_child: NONE,
            last_child: NONE,
            previous: NONE,
            next: NONE,
        }
    }
}

/// RFC 5256 §2.2.
struct References<'t> {
    threader: &'t Threader,
    nodes: Vec<Container>,
    steps: u64,
}

impl<'t> References<'t> {
    fn new(threader: &'t Threader) -> Self {
        let count = threader.entries.len() as u64;
        Self {
            threader,
            nodes: Vec::with_capacity(threader.entries.len() * 2),
            steps: BASE_STEPS.saturating_add(count.saturating_mul(STEPS_PER_MESSAGE)),
        }
    }

    fn spend(&mut self) -> Result<(), ThreadError> {
        self.steps = self.steps.checked_sub(1).ok_or(ThreadError::TooComplex)?;
        Ok(())
    }

    fn create(&mut self, message: u32) -> u32 {
        let index = u32::try_from(self.nodes.len()).unwrap_or(NONE - 1);
        self.nodes.push(Container::new(message));
        index
    }

    fn is_dummy(&self, node: u32) -> bool {
        self.nodes[node as usize].message == NONE
    }

    /// Vrai si faire de `parent` le parent de `child` ferait une boucle (`child` est `parent`
    /// ou l'un de ses ancêtres).
    fn would_loop(&mut self, parent: u32, child: u32) -> Result<bool, ThreadError> {
        if parent == child {
            return Ok(true);
        }
        if self.nodes[child as usize].first_child == NONE {
            return Ok(false);
        }
        let mut current = self.nodes[parent as usize].parent;
        while current != NONE {
            self.spend()?;
            if current == child {
                return Ok(true);
            }
            current = self.nodes[current as usize].parent;
        }
        Ok(false)
    }

    fn link(&mut self, parent: u32, child: u32) {
        let last = self.nodes[parent as usize].last_child;
        {
            let node = &mut self.nodes[child as usize];
            node.parent = parent;
            node.previous = last;
            node.next = NONE;
        }
        if last == NONE {
            self.nodes[parent as usize].first_child = child;
        } else {
            self.nodes[last as usize].next = child;
        }
        self.nodes[parent as usize].last_child = child;
    }

    fn unlink(&mut self, child: u32) {
        let Container {
            parent,
            previous,
            next,
            ..
        } = self.nodes[child as usize];
        if parent == NONE {
            return;
        }
        if previous == NONE {
            self.nodes[parent as usize].first_child = next;
        } else {
            self.nodes[previous as usize].next = next;
        }
        if next == NONE {
            self.nodes[parent as usize].last_child = previous;
        } else {
            self.nodes[next as usize].previous = previous;
        }
        let node = &mut self.nodes[child as usize];
        node.parent = NONE;
        node.previous = NONE;
        node.next = NONE;
    }

    fn children(&self, node: u32) -> Vec<u32> {
        let mut list = Vec::new();
        let mut current = self.nodes[node as usize].first_child;
        while current != NONE {
            list.push(current);
            current = self.nodes[current as usize].next;
        }
        list
    }

    /// Étape 1 : conteneurs et liens.
    fn link_all(&mut self) -> Result<(), ThreadError> {
        let threader = self.threader;
        let mut table = vec![NONE; threader.ids.len()];
        for (index, entry) in threader.entries.iter().enumerate() {
            let message = u32::try_from(index).unwrap_or(NONE - 1);
            // Conteneur du message : parent manquant déjà créé, sinon nouveau ; un
            // identifiant déjà porté par un message plus ancien est ignoré (RFC 5256 §2.2)
            let own = match entry.message_id {
                Some(id) => {
                    let found = table[id as usize];
                    if found != NONE && self.is_dummy(found) {
                        self.nodes[found as usize].message = message;
                        found
                    } else if found == NONE {
                        let node = self.create(message);
                        table[id as usize] = node;
                        node
                    } else {
                        self.create(message)
                    }
                }
                None => self.create(message),
            };
            // 1.A : références liées deux à deux, sans changer un lien existant ni boucler
            let mut previous = NONE;
            for &reference in &entry.references {
                let mut node = table[reference as usize];
                if node == NONE {
                    node = self.create(NONE);
                    table[reference as usize] = node;
                }
                if previous != NONE
                    && self.nodes[node as usize].parent == NONE
                    && !self.would_loop(previous, node)?
                {
                    self.link(previous, node);
                }
                previous = node;
            }
            // 1.B : la dernière référence est le parent du message (lien précédent rompu)
            self.unlink(own);
            if previous != NONE && !self.would_loop(previous, own)? {
                self.link(previous, own);
            }
        }
        Ok(())
    }

    fn date_key(&self, node: u32, kids: &[Vec<u32>]) -> (i64, u32) {
        // Parent manquant : son premier enfant (déjà trié)
        let mut current = node;
        loop {
            let message = self.nodes[current as usize].message;
            if message != NONE {
                let entry = &self.threader.entries[message as usize];
                return (entry.date, entry.id);
            }
            match kids[current as usize].first() {
                Some(&first) => current = first,
                None => return (i64::MAX, u32::MAX),
            }
        }
    }

    fn subject_of(&self, node: u32, kids: &[Vec<u32>]) -> u32 {
        let message = self.nodes[node as usize].message;
        let message = if message == NONE {
            kids[node as usize]
                .first()
                .map_or(NONE, |&first| self.nodes[first as usize].message)
        } else {
            message
        };
        if message == NONE {
            return 0;
        }
        self.threader.entries[message as usize].subject
    }

    fn is_reply(&self, node: u32) -> bool {
        let message = self.nodes[node as usize].message;
        message != NONE && self.threader.entries[message as usize].reply
    }

    /// Étape 4 : parents manquants retirés (enfants remontés ; à la racine, seulement s'il n'y
    /// en a qu'un).
    fn prune(&self, list: Vec<u32>, root: bool, kids: &mut [Vec<u32>]) -> Vec<u32> {
        let mut kept = Vec::with_capacity(list.len());
        let mut work: Vec<u32> = list.into_iter().rev().collect();
        while let Some(node) = work.pop() {
            if !self.is_dummy(node) {
                kept.push(node);
                continue;
            }
            let children = &kids[node as usize];
            if children.is_empty() {
                continue;
            }
            if !root || children.len() == 1 {
                let children = std::mem::take(&mut kids[node as usize]);
                work.extend(children.into_iter().rev());
                continue;
            }
            kept.push(node);
        }
        kept
    }

    fn run(mut self) -> Result<Vec<ThreadTree>, ThreadError> {
        self.link_all()?;
        let mut kids: Vec<Vec<u32>> = (0..self.nodes.len())
            .map(|node| self.children(u32::try_from(node).unwrap_or(NONE - 1)))
            .collect();
        // Étape 2 : racines
        let roots: Vec<u32> = (0..self.nodes.len())
            .filter_map(|node| u32::try_from(node).ok())
            .filter(|&node| self.nodes[node as usize].parent == NONE)
            .collect();
        // Étape 4 : parents manquants, niveau par niveau
        let roots = self.prune(roots, true, &mut kids);
        let mut queue: Vec<u32> = roots.clone();
        while let Some(node) = queue.pop() {
            let list = std::mem::take(&mut kids[node as usize]);
            let pruned = self.prune(list, false, &mut kids);
            queue.extend(pruned.iter().copied());
            kids[node as usize] = pruned;
        }
        // Étape 5 : racines triées par date (un parent manquant : par son premier enfant)
        for &root in &roots {
            if self.is_dummy(root) {
                let mut list = std::mem::take(&mut kids[root as usize]);
                list.sort_by_key(|&child| self.date_key(child, &kids));
                kids[root as usize] = list;
            }
        }
        let mut roots = roots;
        roots.sort_by_key(|&root| self.date_key(root, &kids));
        // Étape 6 : fils de même sujet réunis
        let roots = self.merge_subjects(roots, &mut kids);
        // Étape 7 : frères triés par date à chaque niveau, des feuilles vers la racine
        let mut order = Vec::with_capacity(self.nodes.len());
        let mut queue = roots.clone();
        while let Some(node) = queue.pop() {
            order.push(node);
            queue.extend(kids[node as usize].iter().copied());
        }
        for &node in order.iter().rev() {
            let mut list = std::mem::take(&mut kids[node as usize]);
            list.sort_by_key(|&child| self.date_key(child, &kids));
            kids[node as usize] = list;
        }
        let mut roots = roots;
        roots.sort_by_key(|&root| self.date_key(root, &kids));
        Ok(self.build(&roots, &mut kids, &order))
    }

    /// Étape 6 (RFC 5256 §2.2, 6.A à 6.C).
    fn merge_subjects(&mut self, roots: Vec<u32>, kids: &mut Vec<Vec<u32>>) -> Vec<u32> {
        let mut table: HashMap<u32, u32> = HashMap::new();
        for &root in &roots {
            let subject = self.subject_of(root, kids);
            if subject == 0 {
                continue;
            }
            match table.get(&subject).copied() {
                None => {
                    table.insert(subject, root);
                }
                Some(held) => {
                    if !self.is_dummy(held)
                        && (self.is_dummy(root) || (self.is_reply(held) && !self.is_reply(root)))
                    {
                        table.insert(subject, root);
                    }
                }
            }
        }
        let mut at_root = vec![false; self.nodes.len()];
        for &root in &roots {
            at_root[root as usize] = true;
        }
        let mut result = roots.clone();
        for &root in &roots {
            if !at_root[root as usize] {
                continue;
            }
            let subject = self.subject_of(root, kids);
            if subject == 0 {
                continue;
            }
            let Some(held) = table.get(&subject).copied() else {
                continue;
            };
            if held == root {
                continue;
            }
            let (root_dummy, held_dummy) = (self.is_dummy(root), self.is_dummy(held));
            if root_dummy && held_dummy {
                let moved = std::mem::take(&mut kids[root as usize]);
                kids[held as usize].extend(moved);
                at_root[root as usize] = false;
            } else if held_dummy || (self.is_reply(root) && !self.is_reply(held)) {
                kids[held as usize].push(root);
                at_root[root as usize] = false;
            } else {
                let dummy = self.create(NONE);
                kids.push(vec![held, root]);
                at_root.push(true);
                at_root[held as usize] = false;
                at_root[root as usize] = false;
                table.insert(subject, dummy);
                result.push(dummy);
            }
        }
        result.retain(|&node| at_root[node as usize]);
        result
    }

    /// Arbres rendus, construits des feuilles vers la racine (aucune récursion).
    fn build(&self, roots: &[u32], kids: &mut [Vec<u32>], order: &[u32]) -> Vec<ThreadTree> {
        let mut built: Vec<Option<ThreadTree>> = Vec::new();
        built.resize_with(self.nodes.len(), || None);
        for &node in order.iter().rev() {
            let children = std::mem::take(&mut kids[node as usize])
                .into_iter()
                .filter_map(|child| built[child as usize].take())
                .collect();
            let message = self.nodes[node as usize].message;
            let id = (message != NONE).then(|| self.threader.entries[message as usize].id);
            built[node as usize] = Some(ThreadTree { id, children });
        }
        roots
            .iter()
            .filter_map(|&root| built[root as usize].take())
            .collect()
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// Message d'essai : numéro, Message-ID, références, sujet de base, réponse, date.
    struct Case {
        id: u32,
        message_id: Option<&'static str>,
        references: Vec<String>,
        in_reply_to: Option<&'static str>,
        subject: &'static str,
        reply: bool,
        date: i64,
    }

    fn case(id: u32, message_id: &'static str, references: &[&str], subject: &'static str) -> Case {
        Case {
            id,
            message_id: Some(message_id),
            references: references.iter().map(|r| (*r).to_string()).collect(),
            in_reply_to: None,
            subject,
            reply: !references.is_empty(),
            date: i64::from(id) * 60,
        }
    }

    fn threads(algorithm: Algorithm, cases: &[Case]) -> String {
        let mut threader = Threader::new(algorithm);
        for case in cases {
            threader.push(ThreadMessage {
                id: case.id,
                message_id: case.message_id,
                references: &case.references,
                in_reply_to: case.in_reply_to,
                base_subject: Some(case.subject),
                reply: case.reply,
                date: case.date,
            });
        }
        let mut buf = Vec::new();
        crate::imap::response::thread::Response {
            threads: threader.finish().expect("fils"),
        }
        .serialize_into(&mut buf);
        String::from_utf8(buf).unwrap_or_default()
    }

    #[test]
    fn references_build_the_rfc_5256_section_4_example() {
        // « (2)(3 6 (4 23)(44 7 96)) » : réponses en chaîne, deux branches sous 6
        let cases = [
            case(2, "a", &[], "seul"),
            case(3, "b", &[], "fil"),
            case(4, "d", &["b", "c"], "fil"),
            case(6, "c", &["b"], "fil"),
            case(7, "f", &["b", "c", "e"], "fil"),
            case(23, "g", &["b", "c", "d"], "fil"),
            case(44, "e", &["b", "c"], "fil"),
            case(96, "h", &["b", "c", "e", "f"], "fil"),
        ];
        assert_eq!(
            threads(Algorithm::References, &cases),
            "* THREAD (2)(3 6 (4 23)(44 7 96))\r\n"
        );
    }

    #[test]
    fn references_treat_quoted_and_plain_message_ids_alike() {
        // RFC 5256 §3 : <"abc"@x> et <abc@x> sont le même identifiant
        let cases = [
            case(1, "\"abc\"@example.test", &[], "original"),
            case(2, "r@example.test", &["abc@example.test"], "autre sujet"),
        ];
        assert_eq!(threads(Algorithm::References, &cases), "* THREAD (1 2)\r\n");
        assert_eq!(unquote_id(r#""a\"b"@x"#), r#"a"b@x"#);
    }

    #[test]
    fn references_keep_a_missing_parent_with_two_children() {
        // « ((3)(5)) » : deux réponses à un message absent de la sélection
        let cases = [
            case(3, "r1", &["absent"], "autre"),
            case(5, "r2", &["absent"], "encore"),
        ];
        assert_eq!(
            threads(Algorithm::References, &cases),
            "* THREAD ((3)(5))\r\n"
        );
        // Un seul enfant : remonté à la racine
        let single = [case(3, "r1", &["absent"], "autre")];
        assert_eq!(threads(Algorithm::References, &single), "* THREAD (3)\r\n");
    }

    #[test]
    fn references_merge_threads_by_subject() {
        // Deux fils sans lien de même sujet : réunis sous un parent manquant (aucun n'est une
        // réponse) ; une réponse sans références devient l'enfant de l'original
        let mut cases = vec![
            case(1, "x1", &[], "réunion"),
            case(2, "x2", &[], "Réunion"),
            case(3, "y1", &[], "budget"),
            case(4, "y2", &[], "budget"),
        ];
        cases[3].reply = true;
        assert_eq!(
            threads(Algorithm::References, &cases),
            "* THREAD ((1)(2))(3 4)\r\n"
        );
        // Sujet vide : jamais réuni
        let empty = [case(1, "z1", &[], ""), case(2, "z2", &[], "")];
        assert_eq!(
            threads(Algorithm::References, &empty),
            "* THREAD (1)(2)\r\n"
        );
    }

    #[test]
    fn references_ignore_loops_duplicates_and_use_in_reply_to() {
        // Boucle : a cite b, puis b cite a (lien refusé : b reste parent de a) ; message qui
        // se cite lui-même
        let cases = [
            case(1, "a", &["b"], "s1"),
            case(2, "b", &["a"], "s2"),
            case(3, "c", &["c"], "s3"),
        ];
        let text = threads(Algorithm::References, &cases);
        assert_eq!(text, "* THREAD (2 1)(3)\r\n");
        // Message-ID en double : le second est un message à part ; In-Reply-To à défaut
        let mut cases = vec![
            case(1, "m", &[], "t"),
            case(2, "m", &[], "u"),
            case(3, "n", &[], "v"),
        ];
        cases[2].in_reply_to = Some("m");
        assert_eq!(
            threads(Algorithm::References, &cases),
            "* THREAD (1 3)(2)\r\n"
        );
    }

    #[test]
    fn ordered_subject_follows_rfc_5256() {
        let mut cases = vec![
            case(1, "a", &[], "pomme"),
            case(2, "b", &[], "abricot"),
            case(3, "c", &[], "Pomme"),
            case(4, "d", &[], "pomme"),
            case(5, "e", &[], "abricot"),
            case(6, "f", &[], "cerise"),
        ];
        // Dates : 5 avant 2 (même sujet), donc 5 parent de 2
        cases[4].date = 1;
        assert_eq!(
            threads(Algorithm::OrderedSubject, &cases),
            "* THREAD (5 2)(1 (3)(4))(6)\r\n"
        );
        assert_eq!(threads(Algorithm::OrderedSubject, &[]), "* THREAD\r\n");
    }

    #[test]
    fn long_chains_and_many_messages_stay_bounded() {
        // Chaîne de 100 000 réponses : ni récursion ni budget épuisé
        let ids: Vec<String> = (0..100_000).map(|n| format!("m{n}")).collect();
        let mut threader = Threader::new(Algorithm::References);
        for (n, id) in ids.iter().enumerate() {
            let references = if n == 0 { &ids[0..0] } else { &ids[n - 1..n] };
            threader.push(ThreadMessage {
                id: u32::try_from(n + 1).unwrap_or(u32::MAX),
                message_id: Some(id),
                references,
                in_reply_to: None,
                base_subject: Some("chaîne"),
                reply: n > 0,
                date: i64::try_from(n).unwrap_or(0),
            });
        }
        assert!(threader.memory() > 100_000 * 64);
        let threads = threader.finish().expect("fils");
        assert_eq!(threads.len(), 1);
        drop(threads);
        assert_eq!(Algorithm::parse(b"references"), Some(Algorithm::References));
        assert_eq!(Algorithm::parse(b"REFS"), None);
    }

    /// Mesure (plan du lot 9, §9.4 : `THREAD=REFERENCES UTF-8 ALL` de 100 000 messages ≤ 5 s de
    /// bout en bout) : calcul seul, 100 000 messages, un sur deux en réponse à un message
    /// précédent, 997 sujets de base. En profil optimisé :
    /// `cargo test -p lyxal_mail_proto --release --lib -- --ignored --nocapture measure_threads`.
    #[test]
    #[ignore]
    fn measure_threads_of_100_000_messages() {
        const COUNT: u32 = 100_000;
        let ids: Vec<String> = (1..=COUNT).map(|n| format!("m{n}@banc.test")).collect();
        let parents: Vec<Vec<String>> = (1..=COUNT)
            .map(|n| {
                if n > 1 && n % 2 == 0 {
                    vec![ids[(n - 2 - (n % 7).min(n - 2)) as usize].clone()]
                } else {
                    Vec::new()
                }
            })
            .collect();
        let subjects: Vec<String> = (1..=COUNT).map(|n| format!("Sujet {}", n % 997)).collect();
        for algorithm in [Algorithm::References, Algorithm::OrderedSubject] {
            let mut timings = Vec::new();
            let mut memory = 0;
            let mut threads = 0;
            for _ in 0..5 {
                let started = std::time::Instant::now();
                let mut threader = Threader::new(algorithm);
                for n in 0..COUNT as usize {
                    threader.push(ThreadMessage {
                        id: u32::try_from(n + 1).unwrap_or(u32::MAX),
                        message_id: Some(&ids[n]),
                        references: &parents[n],
                        in_reply_to: None,
                        base_subject: Some(&subjects[n]),
                        reply: !parents[n].is_empty(),
                        date: i64::try_from((n * 7_919) % 31_536_000).unwrap_or(0),
                    });
                }
                memory = threader.memory();
                let result = threader.finish().expect("fils");
                threads = result.len();
                let mut buf = Vec::new();
                crate::imap::response::thread::Response { threads: result }
                    .serialize_into(&mut buf);
                timings.push(started.elapsed());
            }
            timings.sort();
            println!(
                "{algorithm:?} : {COUNT} messages, {threads} fils, mémoire comptée {} Kio, médiane {:?}, pire {:?}",
                memory / 1024,
                timings[2],
                timings[4]
            );
        }
    }
}
