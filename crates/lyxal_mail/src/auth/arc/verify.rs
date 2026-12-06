// SPDX-License-Identifier: AGPL-3.0-only

//! Vérification d'une chaîne ARC reçue (RFC 8617 §5.2), écrite depuis la RFC.
//!
//! Étapes : aucun en-tête ARC : `none` ; dernier sceau `cv=fail` : `fail` ; structure (une
//! occurrence de chaque champ par instance, instances continues de 1 à N ≤ 50, `cv=none` pour
//! l'instance 1 et `cv=pass` au-delà) ; dernier `ARC-Message-Signature` vérifié comme une
//! signature DKIM ; chaque `ARC-Seal` vérifié du dernier au premier, sur les champs des instances
//! 1 à i (résultats, signature du message, sceau) en canonicalisation `relaxed`, `b=` du sceau
//! vérifié vidé. Toute panne (DNS compris) est un échec (§5.2) ; l'étape facultative
//! « oldest-pass » n'est pas faite. Durée bornée ([`MAX_VERIFY_DURATION`]) : au-delà, `fail`.

use super::{dmarc_pass_domains, ArcFields, ArcOutput, ArcResult, ArcSealer};
use crate::auth::dkim::tags::{decode_base64, parse_tag_list, tag, valid_selector, KeyRecord};
use crate::auth::dkim::{DkimResult, DkimVerifier, HeaderIndex};
use crate::auth::domain::{is_multi_label, to_ascii_domain};
use crate::auth::headers::MessageHeaders;
use crate::dns::MailResolver;
use lyxal_crypto::{
    DkimAlgorithm, DkimCanonicalization, DkimHeaderCanonicalizer, DkimKeyType, DkimPublicKey,
};
use std::collections::HashMap;
use std::time::Duration;

/// Durée maximale d'une vérification (51 clés au plus).
pub const MAX_VERIFY_DURATION: Duration = Duration::from_secs(20);

/// Vérificateur ARC.
pub struct ArcVerifier<'a> {
    dkim: DkimVerifier<'a>,
}

/// Sceau lu (`ARC-Seal`, §4.1.3) : `h=` interdit.
struct Seal {
    algorithm: DkimAlgorithm,
    domain: String,
    selector: String,
    cv: String,
    signature: Vec<u8>,
}

impl Seal {
    fn parse(value: &[u8]) -> Option<Self> {
        let tags = parse_tag_list(std::str::from_utf8(value).ok()?)?;
        if tag(&tags, "h").is_some() {
            return None;
        }
        let domain = to_ascii_domain(tag(&tags, "d")?).filter(|domain| is_multi_label(domain))?;
        let selector = tag(&tags, "s")
            .filter(|selector| valid_selector(selector))?
            .to_ascii_lowercase();
        let (signature, _) = decode_base64(tag(&tags, "b")?)?;
        if signature.is_empty() {
            return None;
        }
        Some(Self {
            algorithm: DkimAlgorithm::from_tag(tag(&tags, "a")?)?,
            domain,
            selector,
            cv: tag(&tags, "cv")?.to_ascii_lowercase(),
            signature,
        })
    }
}

impl<'a> ArcVerifier<'a> {
    /// Vérificateur à l'heure du système.
    pub fn new(resolver: &'a dyn MailResolver) -> Self {
        Self {
            dkim: DkimVerifier::new(resolver),
        }
    }

    /// Vérificateur à une heure fixée (secondes depuis 1970), pour les essais.
    pub fn at(resolver: &'a dyn MailResolver, now: u64) -> Self {
        Self {
            dkim: DkimVerifier::at(resolver, now),
        }
    }

    /// Vérifie la chaîne d'un message déjà découpé.
    pub async fn verify_headers(&self, headers: &MessageHeaders<'_>) -> ArcOutput {
        match tokio::time::timeout(MAX_VERIFY_DURATION, self.verify_chain(headers)).await {
            Ok(output) => output,
            Err(_) => ArcOutput::bare(ArcResult::Fail, 0),
        }
    }

    async fn verify_chain(&self, headers: &MessageHeaders<'_>) -> ArcOutput {
        let fields = ArcFields::collect(&headers.fields);
        if fields.highest == 0 && !fields.broken {
            return ArcOutput::none();
        }
        let instances = fields.highest;
        let fail = || ArcOutput::bare(ArcResult::Fail, instances);
        if fields.broken {
            return fail();
        }
        // Sceaux lus ; dernier sceau : scelleur rendu même si la chaîne échoue
        let mut seals = Vec::with_capacity(fields.sets.len());
        for set in &fields.sets {
            match set.seal.and_then(|seal| Seal::parse(seal.value)) {
                Some(seal) => seals.push(seal),
                None => return fail(),
            }
        }
        let Some(last) = seals.last() else {
            return fail();
        };
        let mut output = ArcOutput {
            sealer: Some(ArcSealer {
                domain: last.domain.clone(),
                selector: last.selector.clone(),
            }),
            ..fail()
        };
        // cv= : none pour l'instance 1, pass au-delà (un fail met fin à la chaîne)
        let structure_ok = seals
            .iter()
            .enumerate()
            .all(|(index, seal)| seal.cv == if index == 0 { "none" } else { "pass" });
        if !structure_ok {
            return output;
        }
        // Dernier ARC-Message-Signature
        let Some((position, message)) = fields.sets.last().and_then(|set| set.message) else {
            return output;
        };
        let index = HeaderIndex::new(headers);
        if self
            .dkim
            .verify_arc_message(headers, &index, position, message)
            .await
            != DkimResult::Pass
        {
            return output;
        }
        // Sceaux, du dernier au premier
        let mut keys: HashMap<(String, String), Option<DkimPublicKey>> = HashMap::new();
        for instance in (1..=fields.sets.len()).rev() {
            let Some(seal) = seals.get(instance - 1) else {
                return output;
            };
            let key = match keys.get(&(seal.selector.clone(), seal.domain.clone())) {
                Some(key) => key.clone(),
                None => {
                    let key = self.seal_key(&seal.selector, &seal.domain).await;
                    keys.insert((seal.selector.clone(), seal.domain.clone()), key.clone());
                    key
                }
            };
            let Some(key) = key else {
                return output;
            };
            if !verify_seal(&fields, instance, seal, &key) {
                return output;
            }
        }
        output.result = ArcResult::Pass;
        output.sealer_dmarc_pass = fields
            .sets
            .last()
            .and_then(|set| set.results)
            .map(|results| dmarc_pass_domains(results.value))
            .unwrap_or_default();
        output
    }

    /// Clé publique d'un sceau ; `None` pour toute panne ou clé inexploitable (§5.2 : échec).
    async fn seal_key(&self, selector: &str, domain: &str) -> Option<DkimPublicKey> {
        let KeyRecord {
            key_type,
            public_key,
            ..
        } = self.dkim.lookup_key(selector, domain).await.ok()?;
        DkimPublicKey::from_record(key_type, &public_key).ok()
    }
}

/// Vérifie le sceau de l'instance `instance` : champs des instances 1 à `instance` dans l'ordre
/// résultats, signature du message, sceau (§5.1.1), en `relaxed` ; le sceau vérifié est le
/// dernier, `b=` vidé.
fn verify_seal(
    fields: &ArcFields<'_, '_>,
    instance: usize,
    seal: &Seal,
    key: &DkimPublicKey,
) -> bool {
    let expected = match seal.algorithm {
        DkimAlgorithm::RsaSha256 => DkimKeyType::Rsa,
        DkimAlgorithm::Ed25519Sha256 => DkimKeyType::Ed25519,
    };
    if key.key_type() != expected {
        return false;
    }
    let mut canonicalizer = DkimHeaderCanonicalizer::new(DkimCanonicalization::Relaxed);
    for (index, set) in fields.sets.iter().take(instance).enumerate() {
        let (Some(results), Some((_, message)), Some(sealed)) =
            (set.results, set.message, set.seal)
        else {
            return false;
        };
        if canonicalizer
            .push_header(results.name, results.value)
            .is_err()
            || canonicalizer
                .push_header(message.name, message.value)
                .is_err()
        {
            return false;
        }
        if index + 1 < instance
            && canonicalizer
                .push_header(sealed.name, sealed.value)
                .is_err()
        {
            return false;
        }
    }
    let Some(sealed) = fields.sets.get(instance - 1).and_then(|set| set.seal) else {
        return false;
    };
    let Ok(data) = canonicalizer.finish(sealed.name, sealed.value) else {
        return false;
    };
    matches!(key.verify(seal.algorithm, &data, &seal.signature), Ok(true))
}
