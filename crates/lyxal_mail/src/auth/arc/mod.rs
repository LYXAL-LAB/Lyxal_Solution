// SPDX-License-Identifier: AGPL-3.0-only

//! ARC, Authenticated Received Chain (RFC 8617), sous-lot 7d (plan du lot 7, §8 ; décisions Q4,
//! Q12), écrit depuis la RFC (voir `SOURCES.md`).
//!
//! - [`verify`] : vérification d'une chaîne reçue (§5.2) — structure, dernier
//!   `ARC-Message-Signature` vérifié comme une signature DKIM, chaque `ARC-Seal` du dernier au
//!   premier ; résultat `pass`, `fail` ou `none`, jamais d'erreur temporaire (§5.2 : toute panne
//!   est un échec) ;
//! - [`seal`] : scellement d'un message que nous transférons (§5.1) ;
//! - [`ArcOutput::override_comment`] : dérogation DMARC (décision Q12), fermée par défaut.
//!
//! Partage des rôles (règle 13 du §11.3) : la lecture des balises, le choix des en-têtes, le DNS
//! et la politique sont écrits ici ; les octets signés (`DkimHeaderCanonicalizer`,
//! `DkimBodyHasher`), les signatures et vérifications (`DkimSigningKey`, `DkimPublicKey`) restent
//! dans `lyxal_crypto` (aucune primitive nouvelle, décision Q4). Aucune donnée personnelle n'est
//! journalisée.

mod seal;
mod verify;

pub(crate) use seal::{seal, SealOutcome};
pub use verify::ArcVerifier;

use super::dkim::tags::{arc_instance, parse_tag_list, tag};
use super::dmarc::{DmarcOutput, DmarcResult};
use super::headers::HeaderField;
use super::results::read_results;

/// Nom de l'en-tête de résultats d'une instance.
pub(crate) const AAR: &str = "ARC-Authentication-Results";
/// Nom de la signature du message d'une instance.
pub(crate) const AMS: &str = "ARC-Message-Signature";
/// Nom du sceau d'une instance.
pub(crate) const AS: &str = "ARC-Seal";
/// Longueur maximale du commentaire d'une dérogation (raison `local_policy` du rapport).
const MAX_OVERRIDE_COMMENT: usize = 512;

/// Résultat d'une chaîne ARC (RFC 8617 §4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArcResult {
    /// Aucun en-tête ARC.
    None,
    /// Chaîne valide.
    Pass,
    /// Chaîne invalide (structure, signature, clé ou DNS).
    Fail,
}

impl ArcResult {
    /// Mot du résultat (`arc=` de `Authentication-Results`, valeur `cv=` d'un sceau).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Pass => "pass",
            Self::Fail => "fail",
        }
    }
}

/// Dernier scelleur d'une chaîne lisible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArcSealer {
    /// Domaine (`d=` du dernier `ARC-Seal`, forme ASCII).
    pub domain: String,
    /// Sélecteur (`s=`).
    pub selector: String,
}

/// Résultat de la vérification d'une chaîne.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArcOutput {
    /// Résultat.
    pub result: ArcResult,
    /// Instances de la chaîne (0 sans ARC ; plus haute instance lue sinon).
    pub instances: u8,
    /// Dernier scelleur, si son sceau a pu être lu.
    pub sealer: Option<ArcSealer>,
    /// Domaines `header.from` des résultats `dmarc=pass` de l'`ARC-Authentication-Results` du
    /// dernier scelleur (en minuscules).
    pub sealer_dmarc_pass: Vec<String>,
}

impl ArcOutput {
    /// Sans en-tête ARC.
    pub fn none() -> Self {
        Self::bare(ArcResult::None, 0)
    }

    fn bare(result: ArcResult, instances: u8) -> Self {
        Self {
            result,
            instances,
            sealer: None,
            sealer_dmarc_pass: Vec::new(),
        }
    }

    /// Commentaire de dérogation (décision Q12) pour un échec DMARC du domaine `from_domain` :
    /// chaîne `pass`, dernier scelleur dans `trusted` (`mail_settings.arc_trusted_sealers`, vide
    /// par défaut : aucune dérogation) et son `ARC-Authentication-Results` porte `dmarc=pass`
    /// pour ce même domaine.
    pub fn override_comment(&self, from_domain: &str, trusted: &[String]) -> Option<String> {
        let sealer = self.sealer.as_ref()?;
        if self.result != ArcResult::Pass
            || !trusted
                .iter()
                .any(|domain| domain.eq_ignore_ascii_case(&sealer.domain))
            || !self
                .sealer_dmarc_pass
                .iter()
                .any(|domain| domain.eq_ignore_ascii_case(from_domain))
        {
            return None;
        }
        let comment = format!(
            "arc=pass as[{i}].d={} as[{i}].s={}",
            sealer.domain,
            sealer.selector,
            i = self.instances
        );
        (comment.len() <= MAX_OVERRIDE_COMMENT).then_some(comment)
    }
}

/// Lève les échecs DMARC de `outputs` qui répondent à [`ArcOutput::override_comment`] ; rend le
/// nombre de dérogations posées.
pub fn apply_arc_override(
    outputs: &mut [DmarcOutput],
    arc: &ArcOutput,
    trusted: &[String],
) -> usize {
    let mut applied = 0;
    for output in outputs {
        if output.result != DmarcResult::Fail || output.policy.is_none() {
            continue;
        }
        if let Some(comment) = arc.override_comment(&output.from_domain, trusted) {
            output.local_override = Some(comment);
            applied += 1;
        }
    }
    applied
}

/// Champs ARC d'un message, rangés par instance.
#[derive(Debug, Default)]
pub(crate) struct ArcFields<'f, 'a> {
    /// Plus haute instance lue (0 : aucune).
    pub(crate) highest: u8,
    /// Champs par instance (indice `i - 1`) : résultats, signature du message, sceau ; `None`
    /// si un champ manque.
    pub(crate) sets: Vec<ArcSetFields<'f, 'a>>,
    /// Structure fautive : instance illisible, en double ou au-delà de 50, ou ensemble
    /// incomplet.
    pub(crate) broken: bool,
}

/// Champs d'une instance.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct ArcSetFields<'f, 'a> {
    pub(crate) results: Option<&'f HeaderField<'a>>,
    pub(crate) message: Option<(usize, &'f HeaderField<'a>)>,
    pub(crate) seal: Option<&'f HeaderField<'a>>,
}

impl<'f, 'a> ArcFields<'f, 'a> {
    /// Range les champs ARC de `fields` (§5.2 étapes 1 et 3 : une seule occurrence de chaque
    /// champ par instance, instances continues de 1 à N, N au plus 50).
    pub(crate) fn collect(fields: &'f [HeaderField<'a>]) -> Self {
        let mut collected = Self::default();
        let mut sets: Vec<ArcSetFields<'f, 'a>> = Vec::new();
        for (position, field) in fields.iter().enumerate() {
            let kind = if field.is(AAR) {
                0
            } else if field.is(AMS) {
                1
            } else if field.is(AS) {
                2
            } else {
                continue;
            };
            let instance = if kind == 0 {
                results_instance(field.value)
            } else {
                tag_instance(field.value)
            };
            let Some(instance) = instance else {
                collected.broken = true;
                continue;
            };
            collected.highest = collected.highest.max(instance);
            let index = usize::from(instance) - 1;
            if sets.len() <= index {
                sets.resize(index + 1, ArcSetFields::default());
            }
            let Some(set) = sets.get_mut(index) else {
                continue;
            };
            let duplicate = match kind {
                0 => set.results.replace(field).is_some(),
                1 => set.message.replace((position, field)).is_some(),
                _ => set.seal.replace(field).is_some(),
            };
            collected.broken |= duplicate;
        }
        collected.broken |= sets
            .iter()
            .any(|set| set.results.is_none() || set.message.is_none() || set.seal.is_none());
        collected.sets = sets;
        collected
    }

    /// Valeur `cv=` du dernier sceau, en minuscules.
    pub(crate) fn last_cv(&self) -> Option<String> {
        let seal = self.sets.last()?.seal?;
        let text = std::str::from_utf8(seal.value).ok()?;
        let tags = parse_tag_list(text)?;
        tag(&tags, "cv").map(str::to_ascii_lowercase)
    }
}

/// Instance `i=` d'un sceau ou d'une signature du message.
fn tag_instance(value: &[u8]) -> Option<u8> {
    let tags = parse_tag_list(std::str::from_utf8(value).ok()?)?;
    arc_instance(tag(&tags, "i")?)
}

/// Instance d'un `ARC-Authentication-Results` : `i=<n>;` en tête (RFC 8617 §4.1.1).
pub(crate) fn results_instance(value: &[u8]) -> Option<u8> {
    split_results(value).map(|(instance, _)| instance)
}

/// Instance et reste (`authserv-id` et résultats) d'un `ARC-Authentication-Results`.
pub(crate) fn split_results(value: &[u8]) -> Option<(u8, &[u8])> {
    let text = std::str::from_utf8(value).ok()?;
    let (head, rest) = text.split_once(';')?;
    let (name, number) = head.split_once('=')?;
    if name.trim_matches(is_fws) != "i" {
        return None;
    }
    let instance = arc_instance(number.trim_matches(is_fws))?;
    Some((instance, rest.as_bytes()))
}

fn is_fws(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\r' | '\n')
}

/// Domaines `header.from` des résultats `dmarc=pass` d'un `ARC-Authentication-Results`.
pub(crate) fn dmarc_pass_domains(value: &[u8]) -> Vec<String> {
    let Some((_, rest)) = split_results(value) else {
        return Vec::new();
    };
    let Some((_, results)) = read_results(rest) else {
        return Vec::new();
    };
    results
        .iter()
        .filter(|entry| entry.method == "dmarc" && entry.result == "pass")
        .filter_map(|entry| entry.property("header.from"))
        .map(str::to_ascii_lowercase)
        .collect()
}

#[cfg(test)]
mod tests;
