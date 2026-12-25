/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11d du programme courrier) : porté de Stalwart
// `nlp/src/classifier/{ftrl,train,model,mod}.rs` (commit 3adead9, option AGPL de la double
// licence) ; seule la table simple (`Fh`) est reprise (ni `Ccfh`, ni SGD, ni Adam) ;
// hyperparamètres de la source en constantes ; `rkyv` remplacé par un format écrit pour Lyxal,
// vérifié à la lecture ; mélange des échantillons par un générateur à graine fixe interne.

//! Régression logistique à traits hachés, entraînée par FTRL-Proximal.

use super::features::{account_hash, slot, MessageFeatures};

/// Hyperparamètres de la source.
const ALPHA: f64 = 2.0;
const BETA: f64 = 1.0;
const L1: f64 = 0.001;
const L2: f64 = 0.0001;
const MAX_DLOSS: f32 = 1e4;

/// Bornes de la taille de la table, en puissance de deux.
pub const MODEL_BITS: std::ops::RangeInclusive<u8> = 16..=22;

const MAGIC: &[u8; 7] = b"LXSPAMF";
const FORMAT: u8 = 1;
/// Magique, format, taille, vus (sains, indésirables), biais, sorte, nombre de cases.
const HEADER: usize = 7 + 1 + 1 + 8 + 8 + 12 + 1 + 4;
const DENSE: u8 = 0;
const SPARSE: u8 = 1;
const DENSE_ENTRY: usize = 12;
const SPARSE_ENTRY: usize = 16;

/// État d'un poids.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Zn {
    z: f32,
    n: f64,
}

impl Zn {
    #[inline(always)]
    fn weight(self) -> f32 {
        if f64::from(self.z.abs()) <= L1 {
            0.0
        } else {
            -(self.z - self.z.signum() * L1 as f32) / (L2 + (BETA + self.n.sqrt()) / ALPHA) as f32
        }
    }

    #[inline(always)]
    fn bias(self) -> f32 {
        -self.z / ((self.n.sqrt() + BETA) / ALPHA + L2) as f32
    }

    #[inline(always)]
    fn update(&mut self, current: f32, gradient: f32) {
        let gradient = f64::from(gradient);
        let square = gradient * gradient;
        let sigma = ((self.n + square).sqrt() - self.n.sqrt()) / ALPHA;
        self.z += (gradient - sigma * f64::from(current)) as f32;
        self.n += square;
    }

    fn valid(self) -> bool {
        self.z.is_finite() && self.n.is_finite() && self.n >= 0.0
    }
}

/// Modèle illisible : autre format, taille inattendue, longueur ou valeur invalide.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("modèle du classifieur illisible")]
pub struct ModelError;

/// Échantillon à apprendre.
#[derive(Clone, Copy, Debug)]
pub struct TrainingSample<'a> {
    /// Traits du message.
    pub features: &'a MessageFeatures,
    /// Empreinte du compte qui l'a jugé.
    pub account: u64,
    /// Indésirable, sinon sain.
    pub spam: bool,
}

/// Entraîneur : poids et état d'un modèle (16 octets par poids en mémoire).
#[derive(Clone, PartialEq)]
pub struct Trainer {
    bits: u8,
    state: Vec<Zn>,
    bias: Zn,
    ham_seen: u64,
    spam_seen: u64,
}

impl std::fmt::Debug for Trainer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Trainer")
            .field("bits", &self.bits)
            .field("ham_seen", &self.ham_seen)
            .field("spam_seen", &self.spam_seen)
            .finish_non_exhaustive()
    }
}

/// Poids seuls d'un modèle, pour la prédiction (4 octets par poids).
#[derive(Clone, PartialEq)]
pub struct Classifier {
    weights: Vec<f32>,
    bias: f32,
}

impl std::fmt::Debug for Classifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Classifier")
            .field("weights", &self.weights.len())
            .finish_non_exhaustive()
    }
}

/// Part de l'organisation dans la note d'un message, partagée par ses comptes.
#[derive(Clone, Copy, Debug)]
pub struct BaseScore {
    sum: f32,
    norm: f32,
}

fn sigmoid(value: f32) -> f32 {
    1.0 / (1.0 + (-value.clamp(-35.0, 35.0)).exp())
}

/// Dérivée de la perte logistique (`class` : 1 indésirable, 0 sain).
fn gradient(class: f32, prediction: f32) -> f32 {
    if prediction > -16.0 {
        let exp = (-prediction).exp();
        ((1.0 - class) - class * exp) / (1.0 + exp)
    } else {
        prediction.exp() - class
    }
}

/// Passes sur un lot d'après la classe la moins vue (source : amorçage, affinage, en ligne).
pub fn epochs(least_seen: u64) -> usize {
    match least_seen {
        0..=50 => 3,
        51..=200 => 2,
        _ => 1,
    }
}

/// Mélange un ordre de passage ; graine fixe : un même lot donne toujours le même modèle.
fn shuffle(order: &mut [usize], seed: u64) {
    let mut state = seed;
    for last in (1..order.len()).rev() {
        state = state.wrapping_add(1);
        let pick = account_hash(state, 0) % (last as u64 + 1);
        order.swap(last, pick as usize);
    }
}

impl Trainer {
    /// Modèle vierge de 2^`bits` poids ([`MODEL_BITS`]).
    pub fn new(bits: u8) -> Result<Self, ModelError> {
        if !MODEL_BITS.contains(&bits) {
            return Err(ModelError);
        }
        Ok(Self {
            bits,
            state: vec![Zn::default(); 1 << bits],
            bias: Zn::default(),
            ham_seen: 0,
            spam_seen: 0,
        })
    }

    /// Taille de la table, en puissance de deux.
    pub fn bits(&self) -> u8 {
        self.bits
    }

    /// Échantillons sains et indésirables comptés ([`Trainer::count`]).
    pub fn seen(&self) -> (u64, u64) {
        (self.ham_seen, self.spam_seen)
    }

    /// Compte des échantillons nouveaux (jamais ceux rejoués pour l'équilibre des classes).
    pub fn count(&mut self, ham: u64, spam: u64) {
        self.ham_seen = self.ham_seen.saturating_add(ham);
        self.spam_seen = self.spam_seen.saturating_add(spam);
    }

    /// Octets de l'état en mémoire.
    pub fn memory_bytes(&self) -> usize {
        self.state.len() * std::mem::size_of::<Zn>()
    }

    /// Apprend un lot en `epochs` passes, dans un ordre mélangé toujours le même.
    pub fn fit(&mut self, samples: &[TrainingSample<'_>], epochs: usize) {
        let mask = self.state.len() as u64 - 1;
        let mut order: Vec<usize> = (0..samples.len()).collect();
        // Cases et poids normés d'un échantillon : organisation puis compte
        let mut slots: Vec<(usize, f32)> = Vec::new();
        for epoch in 0..epochs {
            shuffle(&mut order, 42 + epoch as u64);
            for sample in order.iter().filter_map(|index| samples.get(*index)) {
                if sample.features.is_empty() {
                    continue;
                }
                let norm = sample.features.norm();
                slots.clear();
                for (hash, weight) in &sample.features.features {
                    let weight = weight / norm;
                    let (index, sign) = slot(*hash, mask);
                    slots.push((index, sign * weight));
                    let (index, sign) = slot(account_hash(*hash, sample.account), mask);
                    slots.push((index, sign * weight));
                }
                let sum: f32 = slots
                    .iter()
                    .filter_map(|(index, weight)| {
                        self.state.get(*index).map(|zn| zn.weight() * weight)
                    })
                    .sum();
                let class = if sample.spam { 1.0 } else { 0.0 };
                let loss = gradient(class, sum + self.bias.bias()).clamp(-MAX_DLOSS, MAX_DLOSS);
                for (index, weight) in &slots {
                    if let Some(zn) = self.state.get_mut(*index) {
                        zn.update(zn.weight(), loss * weight);
                    }
                }
                self.bias.update(self.bias.bias(), loss);
            }
        }
    }

    /// Poids pour la prédiction.
    pub fn classifier(&self) -> Classifier {
        Classifier {
            weights: self.state.iter().map(|zn| zn.weight()).collect(),
            bias: self.bias.bias(),
        }
    }

    /// Fichier du modèle : en-tête, puis toutes les cases (12 octets) ou les seules cases
    /// apprises (16 octets), selon le plus court ; un même modèle donne toujours les mêmes
    /// octets.
    pub fn to_bytes(&self) -> Vec<u8> {
        let learned = self.state.iter().filter(|zn| zn.n != 0.0).count();
        let sparse = learned * SPARSE_ENTRY < self.state.len() * DENSE_ENTRY;
        let body = if sparse {
            learned * SPARSE_ENTRY
        } else {
            self.state.len() * DENSE_ENTRY
        };
        let mut bytes = Vec::with_capacity(HEADER + body);
        bytes.extend_from_slice(MAGIC);
        bytes.push(FORMAT);
        bytes.push(self.bits);
        bytes.extend_from_slice(&self.ham_seen.to_le_bytes());
        bytes.extend_from_slice(&self.spam_seen.to_le_bytes());
        bytes.extend_from_slice(&self.bias.z.to_le_bytes());
        bytes.extend_from_slice(&self.bias.n.to_le_bytes());
        bytes.push(if sparse { SPARSE } else { DENSE });
        let count = if sparse { learned } else { self.state.len() };
        bytes.extend_from_slice(&(count as u32).to_le_bytes());
        for (index, zn) in self.state.iter().enumerate() {
            if sparse {
                if zn.n == 0.0 {
                    continue;
                }
                bytes.extend_from_slice(&(index as u32).to_le_bytes());
            }
            bytes.extend_from_slice(&zn.z.to_le_bytes());
            bytes.extend_from_slice(&zn.n.to_le_bytes());
        }
        bytes
    }

    /// Relit un fichier de modèle de 2^`bits` poids.
    pub fn from_bytes(bytes: &[u8], bits: u8) -> Result<Self, ModelError> {
        let mut trainer = Self::new(bits)?;
        let mut reader = Reader(bytes);
        if reader.take::<7>()? != *MAGIC
            || reader.take::<1>()? != [FORMAT]
            || reader.take::<1>()? != [bits]
        {
            return Err(ModelError);
        }
        trainer.ham_seen = u64::from_le_bytes(reader.take()?);
        trainer.spam_seen = u64::from_le_bytes(reader.take()?);
        trainer.bias = reader.zn()?;
        let [sort] = reader.take::<1>()?;
        let count = u32::from_le_bytes(reader.take()?) as usize;
        match sort {
            DENSE if count == trainer.state.len() && reader.0.len() == count * DENSE_ENTRY => {
                for zn in &mut trainer.state {
                    *zn = reader.zn()?;
                }
            }
            SPARSE if count <= trainer.state.len() && reader.0.len() == count * SPARSE_ENTRY => {
                for _ in 0..count {
                    let index = u32::from_le_bytes(reader.take()?) as usize;
                    *trainer.state.get_mut(index).ok_or(ModelError)? = reader.zn()?;
                }
            }
            _ => return Err(ModelError),
        }
        Ok(trainer)
    }
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], ModelError> {
        let (head, rest) = self.0.split_first_chunk::<N>().ok_or(ModelError)?;
        self.0 = rest;
        Ok(*head)
    }

    fn zn(&mut self) -> Result<Zn, ModelError> {
        let zn = Zn {
            z: f32::from_le_bytes(self.take()?),
            n: f64::from_le_bytes(self.take()?),
        };
        zn.valid().then_some(zn).ok_or(ModelError)
    }
}

impl Classifier {
    /// Octets des poids en mémoire.
    pub fn memory_bytes(&self) -> usize {
        self.weights.len() * std::mem::size_of::<f32>()
    }

    /// Part de l'organisation.
    pub fn base(&self, features: &MessageFeatures) -> BaseScore {
        BaseScore {
            sum: self.sum(features.features.iter().copied()),
            norm: features.norm(),
        }
    }

    /// Probabilité (0 à 1) que le message soit indésirable pour `account` ; `None` pour un
    /// message sans trait.
    pub fn probability(
        &self,
        base: BaseScore,
        features: &MessageFeatures,
        account: u64,
    ) -> Option<f32> {
        if features.is_empty() {
            return None;
        }
        let own = self.sum(
            features
                .features
                .iter()
                .map(|(hash, weight)| (account_hash(*hash, account), *weight)),
        );
        Some(sigmoid((base.sum + own) / base.norm + self.bias))
    }

    fn sum(&self, features: impl Iterator<Item = (u64, f32)>) -> f32 {
        let mask = (self.weights.len() as u64).saturating_sub(1);
        features
            .filter_map(|(hash, weight)| {
                let (index, sign) = slot(hash, mask);
                self.weights
                    .get(index)
                    .map(|learned| learned * sign * weight)
            })
            .sum()
    }
}
