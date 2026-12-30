// SPDX-License-Identifier: AGPL-3.0-only

//! Octets d'un message lus par plages dans son fichier chiffré, et cache d'aperçus du nœud.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Mutex, PoisonError};

use futures::StreamExt;
use lyxal_mail_proto::jmap::mail::body::RawPart;
use lyxal_mail_proto::mime::BodyPart;
use lyxal_storage::ByteRange;

use crate::content::MailContent;
use crate::error::MailResult;
use crate::models::ContentLocation;

/// Deux plages séparées de moins que cela sont lues ensemble : un segment chiffré est de toute
/// façon déchiffré en entier.
const MERGE_GAP: u64 = 64 * 1024;

/// Réunit les plages qui se touchent ou presque, dans l'ordre du fichier.
pub(super) fn merge(mut ranges: Vec<Range<u64>>) -> Vec<Range<u64>> {
    ranges.retain(|range| range.start < range.end);
    ranges.sort_unstable_by_key(|range| range.start);
    let mut merged: Vec<Range<u64>> = Vec::with_capacity(ranges.len());
    for range in ranges {
        match merged.last_mut() {
            Some(last) if range.start <= last.end.saturating_add(MERGE_GAP) => {
                last.end = last.end.max(range.end);
            }
            _ => merged.push(range),
        }
    }
    merged
}

/// Longueur totale de plages réunies.
pub(super) fn length(ranges: &[Range<u64>]) -> u64 {
    ranges.iter().map(|range| range.end - range.start).sum()
}

/// Morceaux d'un message.
#[derive(Default)]
pub(super) struct Pieces(Vec<(u64, Vec<u8>)>);

impl Pieces {
    /// Lit des plages réunies, l'une après l'autre. Un segment altéré est une erreur : jamais un
    /// message plus court.
    pub(super) async fn read(
        content: &MailContent,
        file: &ContentLocation,
        ranges: Vec<Range<u64>>,
    ) -> MailResult<Self> {
        let mut pieces = Vec::with_capacity(ranges.len());
        for range in ranges {
            let asked = ByteRange::FromTo(range.start, range.end - 1);
            let mut opened = content.open_located(file.clone(), Some(asked)).await?;
            let length = usize::try_from(range.end - range.start).unwrap_or_default();
            let mut bytes = Vec::with_capacity(length);
            while let Some(chunk) = opened.content.next().await {
                bytes.extend_from_slice(&chunk?);
            }
            pieces.push((range.start, bytes));
        }
        Ok(Self(pieces))
    }

    /// Octets de la première plage lue.
    pub(super) fn into_first(self) -> Vec<u8> {
        self.0
            .into_iter()
            .next()
            .map(|(_, bytes)| bytes)
            .unwrap_or_default()
    }

    /// Octets d'une plage, si elle a été lue.
    pub(super) fn get(&self, range: Range<u64>) -> Option<&[u8]> {
        if range.start == range.end {
            return Some(&[]);
        }
        let after = self.0.partition_point(|(start, _)| *start <= range.start);
        let (start, bytes) = self.0.get(after.checked_sub(1)?)?;
        bytes.get(
            usize::try_from(range.start - start).ok()?..usize::try_from(range.end - start).ok()?,
        )
    }

    /// En-tête et corps d'une partie, s'ils ont été lus.
    pub(super) fn part(&self, part: &BodyPart) -> RawPart<'_> {
        let Some(position) = part.position else {
            return RawPart::default();
        };
        RawPart {
            header: self.get(position.header_offset..position.body_offset),
            body: self.get(position.body_offset..position.end_offset),
        }
    }
}

/// Aperçus déjà calculés, par contenu : un contenu ne change jamais. Deux générations : quand la
/// récente a rempli la moitié de la borne, l'ancienne est oubliée. L'appelant n'a la clé d'un
/// contenu qu'après avoir lu une fiche de son compte.
pub(super) struct PreviewCache {
    half: usize,
    generations: Mutex<Generations>,
}

#[derive(Default)]
struct Generations {
    recent: HashMap<String, String>,
    recent_bytes: usize,
    old: HashMap<String, String>,
}

/// Place d'une entrée en plus de ses textes.
const ENTRY_BYTES: usize = 96;

impl PreviewCache {
    /// Cache de `bytes` octets au plus.
    pub(super) fn new(bytes: usize) -> Self {
        Self {
            half: bytes / 2,
            generations: Mutex::default(),
        }
    }

    pub(super) fn get(&self, content: &str) -> Option<String> {
        let mut generations = self.lock();
        if let Some(preview) = generations.recent.get(content) {
            return Some(preview.clone());
        }
        let preview = generations.old.remove(content)?;
        self.insert(&mut generations, content.to_owned(), preview.clone());
        Some(preview)
    }

    pub(super) fn put(&self, content: String, preview: String) {
        self.insert(&mut self.lock(), content, preview);
    }

    fn insert(&self, generations: &mut Generations, content: String, preview: String) {
        let bytes = content.len() + preview.len() + ENTRY_BYTES;
        if generations.recent_bytes + bytes > self.half {
            generations.old = std::mem::take(&mut generations.recent);
            generations.recent_bytes = 0;
        }
        if generations.recent.insert(content, preview).is_none() {
            generations.recent_bytes += bytes;
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Generations> {
        self.generations
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near_ranges_are_read_together() {
        let far = 10 * MERGE_GAP;
        let merged = merge(vec![far..far + 5, 40..50, 0..10, 5..20, 7..7]);
        assert_eq!(merged, [0..50, far..far + 5]);
        assert_eq!(length(&merged), 55);
    }

    #[test]
    fn pieces_give_only_what_was_read() {
        let pieces = Pieces(vec![(10, b"abcdef".to_vec()), (100, b"xyz".to_vec())]);
        assert_eq!(pieces.get(12..14), Some(&b"cd"[..]));
        assert_eq!(pieces.get(100..103), Some(&b"xyz"[..]));
        assert_eq!(pieces.get(5..5), Some(&b""[..]));
        for range in [5..12, 14..17, 101..104, 0..3] {
            assert_eq!(pieces.get(range), None);
        }
    }

    #[test]
    fn the_cache_is_bounded_and_keeps_what_is_used() {
        let cache = PreviewCache::new(4 * (ENTRY_BYTES + 3));
        for name in ["a", "b", "c"] {
            cache.put(name.into(), format!("{name}{name}"));
        }
        // « c » a ouvert une génération ; « a », relu, y passe
        assert_eq!(cache.get("a").as_deref(), Some("aa"));
        cache.put("d".into(), "dd".into());
        assert_eq!(cache.get("b"), None);
        assert_eq!(cache.get("a").as_deref(), Some("aa"));
        assert_eq!(cache.get("d").as_deref(), Some("dd"));
    }
}
