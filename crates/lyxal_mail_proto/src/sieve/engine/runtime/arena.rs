/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/runtime/arena.rs`, commit 3adead9, option AGPL de la double licence). Réécrit sans
// `unsafe` (plan du lot 10, §4.3) : les textes possédés, les messages produits (`replace`,
// `enclose`) et les scripts inclus sont rangés dans des chaînes à cellules `OnceCell` qui ne
// rendent que des références partagées liées à l'arène ; l'arène n'est vidée que par `&mut self`,
// donc jamais pendant qu'une exécution l'emprunte.

use crate::sieve::engine::Sieve;
use bumpalo::Bump;
use mail_parser::Message;
use std::{
    cell::{Cell, OnceCell},
    sync::Arc,
};

/// Nombre de cellules d'un maillon d'une chaîne.
const CHUNK: usize = 64;

/// Suite d'éléments ajoutés par référence partagée, jamais déplacés ni retirés avant `clear`.
struct Chain<T> {
    head: OnceCell<Box<Chunk<T>>>,
    len: Cell<usize>,
}

struct Chunk<T> {
    cells: [OnceCell<T>; CHUNK],
    next: OnceCell<Box<Chunk<T>>>,
}

impl<T> Chunk<T> {
    fn new() -> Box<Self> {
        Box::new(Chunk {
            cells: std::array::from_fn(|_| OnceCell::new()),
            next: OnceCell::new(),
        })
    }
}

impl<T> Default for Chain<T> {
    fn default() -> Self {
        Chain {
            head: OnceCell::new(),
            len: Cell::new(0),
        }
    }
}

impl<T> Chain<T> {
    fn push(&self, value: T) -> &T {
        let index = self.len.get();
        let mut chunk = self.head.get_or_init(Chunk::new);
        for _ in 0..index / CHUNK {
            chunk = chunk.next.get_or_init(Chunk::new);
        }
        self.len.set(index + 1);
        // La cellule `index` est libre (`len` ne fait que croître entre deux `clear`) : la
        // valeur y est rangée.
        chunk.cells[index % CHUNK].get_or_init(move || value)
    }

    fn clear(&mut self) {
        // Maillons libérés un à un (pas de récursion de `Drop` sur une longue chaîne).
        let mut next = self.head.take();
        while let Some(mut chunk) = next {
            next = chunk.next.take();
        }
        self.len.set(0);
    }
}

impl<T> Drop for Chain<T> {
    fn drop(&mut self) {
        self.clear();
    }
}

/// Mémoire d'une exécution : arène à limite d'allocation, textes, messages et scripts gardés.
#[derive(Default)]
pub(crate) struct Arena {
    pub(crate) bump: Bump,
    texts: Chain<String>,
    text_bytes: Cell<usize>,
    messages: Chain<Message<'static>>,
    message_bytes: Cell<usize>,
    scripts: Chain<Arc<Sieve<'static>>>,
    charged: Cell<usize>,
    limit: Option<usize>,
}

impl Arena {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Vide l'arène et fixe la limite de mémoire de l'exécution suivante.
    pub(crate) fn prepare(&mut self, limit: usize) {
        self.bump.reset();
        self.texts.clear();
        self.messages.clear();
        self.scripts.clear();
        self.text_bytes.set(0);
        self.message_bytes.set(0);
        self.charged.set(0);
        if self.bump.allocated_bytes() > limit {
            self.bump = Bump::new();
        }
        self.bump.set_allocation_limit(Some(limit));
        self.limit = Some(limit);
    }

    pub(crate) fn allocated_bytes(&self) -> usize {
        self.bump.allocated_bytes() + self.message_bytes.get() + self.text_bytes.get()
    }

    /// Réserve `bytes` sur la limite de l'exécution (mémoire tenue hors de l'arène).
    pub(crate) fn charge(&self, bytes: usize) -> bool {
        let charged = self.charged.get().saturating_add(bytes);
        if let Some(limit) = self.limit {
            if self.bump.allocated_bytes().saturating_add(charged) > limit {
                return false;
            }
            self.bump.set_allocation_limit(Some(limit - charged));
        }
        self.charged.set(charged);
        true
    }

    /// Garde un texte décodé jusqu'à la fin de l'exécution, imputé à la limite de mémoire ;
    /// `None` si la limite est atteinte (l'appelant note l'épuisement de la mémoire).
    pub(crate) fn keep_text(&self, text: String) -> Option<&str> {
        if !self.charge(text.len()) {
            return None;
        }
        self.text_bytes.set(self.text_bytes.get() + text.len());
        Some(self.texts.push(text).as_str())
    }

    pub(crate) fn keep_message(&self, message: Message<'static>) -> &Message<'static> {
        self.message_bytes
            .set(self.message_bytes.get() + message.raw().len());
        self.messages.push(message)
    }

    pub(crate) fn keep_script(&self, script: Arc<Sieve<'static>>) -> &Sieve<'static> {
        self.scripts.push(script)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_keeps_references_across_chunks() {
        let arena = Arena::new();
        let mut kept = Vec::new();
        for i in 0..(CHUNK * 3 + 5) {
            kept.push(arena.keep_text(format!("t{i}")).unwrap_or_default());
        }
        for (i, text) in kept.iter().enumerate() {
            assert_eq!(*text, format!("t{i}"));
        }
        assert!(arena.allocated_bytes() > 0);
    }

    #[test]
    fn charge_respects_limit() {
        let mut arena = Arena::new();
        arena.prepare(1024);
        assert!(arena.charge(512));
        assert!(!arena.charge(1024));
    }

    #[test]
    fn kept_text_is_charged_to_the_limit() {
        let mut arena = Arena::new();
        arena.prepare(1024);
        assert!(arena.keep_text("a".repeat(600)).is_some());
        assert!(arena.keep_text("b".repeat(600)).is_none());
        assert!(!arena.charge(512));
    }
}
