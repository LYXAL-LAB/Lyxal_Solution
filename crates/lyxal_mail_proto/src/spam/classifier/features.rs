/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11d du programme courrier) : porté de Stalwart
// `nlp/src/classifier/feature.rs` (`FhFeatureBuilder`) (commit 3adead9, option AGPL de la double
// licence) ; empreinte `xxh3` remplacée par une fonction à clé remise par l'appelant (décision
// J16) ; trait du compte tiré de celui de l'organisation par un mélange d'entiers ; empreintes
// rangées sur 64 bits, indépendantes de la taille du modèle, en octets.

//! Traits hachés à clé d'un message.

use super::tokens::MessageTokens;

/// Version du vecteur rangé.
const VERSION: u8 = 1;
/// Octets d'un trait rangé : empreinte (64 bits) et poids (32 bits), petit-boutistes.
const FEATURE_BYTES: usize = 12;

/// Traits d'un message : empreintes à clé de ses jetons et leur poids. Ne révèlent aucun mot
/// sans la clé de l'organisation ; c'est ce que garde un échantillon d'apprentissage.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MessageFeatures {
    pub(super) features: Vec<(u64, f32)>,
}

impl MessageTokens {
    /// Traits du message ; `hash` rend les 64 premiers bits d'une empreinte à clé de ses octets
    /// (emplacement ‖ jeton).
    pub fn features<E>(
        &self,
        mut hash: impl FnMut(&[u8]) -> Result<u64, E>,
    ) -> Result<MessageFeatures, E> {
        let mut features = Vec::with_capacity(self.tokens.len());
        for (token, weight) in &self.tokens {
            features.push((hash(token)?, *weight));
        }
        Ok(MessageFeatures { features })
    }
}

impl MessageFeatures {
    /// Nombre de traits.
    pub fn len(&self) -> usize {
        self.features.len()
    }

    /// Vrai sans aucun trait : rien à apprendre ni à juger.
    pub fn is_empty(&self) -> bool {
        self.features.is_empty()
    }

    /// Octets à ranger dans un échantillon.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(1 + self.features.len() * FEATURE_BYTES);
        bytes.push(VERSION);
        for (hash, weight) in &self.features {
            bytes.extend_from_slice(&hash.to_le_bytes());
            bytes.extend_from_slice(&weight.to_le_bytes());
        }
        bytes
    }

    /// Relit des octets rangés ; `None` : autre version, longueur ou poids invalide.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let (version, body) = bytes.split_first()?;
        let (entries, rest) = body.as_chunks::<FEATURE_BYTES>();
        if *version != VERSION || !rest.is_empty() {
            return None;
        }
        let features = entries
            .iter()
            .map(|entry| {
                let (hash, weight) = entry.split_at(8);
                let weight = f32::from_le_bytes(weight.try_into().ok()?);
                (weight.is_finite() && weight >= 0.0)
                    .then_some((u64::from_le_bytes(hash.try_into().ok()?), weight))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self { features })
    }

    /// Diviseur de la norme L2 des traits de l'organisation et du compte réunis.
    pub(super) fn norm(&self) -> f32 {
        let squares: f64 = self
            .features
            .iter()
            .map(|(_, weight)| f64::from(*weight) * f64::from(*weight))
            .sum::<f64>()
            * 2.0;
        if squares > 0.0 {
            squares.sqrt() as f32
        } else {
            1.0
        }
    }
}

/// Trait du compte : mélange (finaliseur de SplitMix64) de l'empreinte du jeton et de celle du
/// compte, sans second calcul à clé.
pub(super) fn account_hash(hash: u64, account: u64) -> u64 {
    let mut mixed = (hash ^ account).wrapping_add(0x9E37_79B9_7F4A_7C15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}

/// Case d'une empreinte dans une table de `mask + 1` poids, et signe du trait (bit de poids
/// fort, comme la source).
#[inline(always)]
pub(super) fn slot(hash: u64, mask: u64) -> (usize, f32) {
    let sign = if hash >> 63 == 0 { 1.0 } else { -1.0 };
    ((hash & mask) as usize, sign)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_vectors_are_read_back_and_checked() {
        let features = MessageFeatures {
            features: vec![(1, 0.5), (u64::MAX, 1.25)],
        };
        let bytes = features.to_bytes();
        assert_eq!(bytes.len(), 1 + 2 * 12);
        assert_eq!(MessageFeatures::from_bytes(&bytes), Some(features));
        assert_eq!(MessageFeatures::from_bytes(&[]), None);
        assert_eq!(MessageFeatures::from_bytes(&bytes[..10]), None);
        let mut other = bytes.clone();
        other[0] = 2;
        assert_eq!(MessageFeatures::from_bytes(&other), None);
        let mut broken = bytes;
        broken[9..13].copy_from_slice(&f32::NAN.to_le_bytes());
        assert_eq!(MessageFeatures::from_bytes(&broken), None);
    }

    #[test]
    fn account_features_differ_between_accounts() {
        assert_ne!(account_hash(7, 1), account_hash(7, 2));
        assert_ne!(account_hash(7, 1), 7);
        assert_eq!(account_hash(7, 1), account_hash(7, 1));
    }
}
