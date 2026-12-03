// SPDX-License-Identifier: AGPL-3.0-only

//! Sujet de base d'un message selon la seule règle de la RFC 5256 §2.1 (décision du CTO du
//! 2026-12-03, question Q2 du lot 9) : préfixes `Re:`, `Fw:`, `Fwd:` (casse ignorée, blocs
//! `[…]` permis avant le `:`), blocs `[…]` de tête, suffixes `(fwd)`, enveloppes `[fwd: …]` et
//! blancs retirés. Aucun autre préfixe (`AW:`, `SV:`, ni tout mot court suivi de `:` comme le
//! fait `thread_name` de `mail-parser`) n'est retiré. Écrit pour Lyxal.
//!
//! Le sujet est une marque de réponse ou de transfert (étape 6 de `THREAD=REFERENCES`, RFC 5256
//! §4) si l'extraction a retiré un suffixe `(fwd)` (étape 2), un préfixe `Re:` / `Fwd:`
//! (étape 3) ou une enveloppe `[fwd: …]` (étape 6) ; un bloc `[…]` retiré seul n'en est pas une.
//!
//! Toutes les marques sont en ASCII : les découpes se font sur des frontières de caractères.

/// Sujet de base (`None` s'il est vide) et marque de réponse ou de transfert d'un sujet décodé.
pub(crate) fn base_subject(subject: &str) -> (Option<String>, bool) {
    // Étape 1 : suites de blancs ramenées à une espace.
    let normalized = subject.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut text = normalized.as_str();
    let mut reply = false;
    loop {
        // Étape 2 : suffixes `(fwd)` et blancs de fin.
        loop {
            let trimmed = text.trim_end_matches(' ');
            match strip_suffix_ignore_case(trimmed, "(fwd)") {
                Some(rest) => {
                    text = rest;
                    reply = true;
                }
                None => {
                    text = trimmed;
                    break;
                }
            }
        }
        // Étapes 3 à 5.
        loop {
            let before = text.len();
            // Étape 3 : `*subj-blob subj-refwd` et blancs de tête, répétés.
            loop {
                let trimmed = text.trim_start_matches(' ');
                match reply_leader(trimmed) {
                    Some(rest) => {
                        text = rest;
                        reply = true;
                    }
                    None => {
                        text = trimmed;
                        break;
                    }
                }
            }
            // Étape 4, répétée avec l'étape 3 : un bloc de tête, s'il reste un sujet après lui.
            // Retirer un bloc de tête ne change pas la fin de la suite de blocs que l'étape 3
            // vient d'examiner : sans `Re:` ni `Fwd:` après elle, l'étape 3 échouerait encore
            // après chaque bloc retiré. Les blocs sont donc retirés d'une traite, sans relire
            // la suite à chaque bloc (temps linéaire, sujet fait de milliers de blocs).
            while let Some(rest) = blob(text).filter(|rest| !rest.is_empty()) {
                text = rest;
            }
            if text.len() == before {
                break;
            }
        }
        // Étape 6 : enveloppe `[fwd: …]`, puis reprise à l'étape 2.
        let inner = text
            .get(..5)
            .filter(|head| head.eq_ignore_ascii_case("[fwd:"))
            .and_then(|_| text.strip_suffix(']'))
            .and_then(|rest| rest.get(5..));
        match inner {
            Some(inner) => {
                text = inner;
                reply = true;
            }
            None => break,
        }
    }
    ((!text.is_empty()).then(|| text.to_owned()), reply)
}

/// `subj-blob` : `[` *BLOBCHAR `]` *WSP ; reste du texte après lui.
fn blob(text: &str) -> Option<&str> {
    let inner = text.strip_prefix('[')?;
    let end = inner.find(['[', ']'])?;
    inner[end..]
        .strip_prefix(']')
        .map(|rest| rest.trim_start_matches(' '))
}

/// `*subj-blob subj-refwd`, avec `subj-refwd` = (`re` / `fw` [`d`]) *WSP [`subj-blob`] `:` ;
/// reste du texte après lui.
fn reply_leader(text: &str) -> Option<&str> {
    let mut rest = text;
    while let Some(after) = blob(rest) {
        rest = after;
    }
    let mut rest = match strip_prefix_ignore_case(rest, "re") {
        Some(after) => after,
        None => {
            let after = strip_prefix_ignore_case(rest, "fw")?;
            strip_prefix_ignore_case(after, "d").unwrap_or(after)
        }
    };
    rest = rest.trim_start_matches(' ');
    if let Some(after) = blob(rest) {
        rest = after;
    }
    rest.strip_prefix(':')
}

fn strip_prefix_ignore_case<'t>(text: &'t str, prefix: &str) -> Option<&'t str> {
    text.get(..prefix.len())
        .filter(|head| head.eq_ignore_ascii_case(prefix))
        .and_then(|_| text.get(prefix.len()..))
}

fn strip_suffix_ignore_case<'t>(text: &'t str, suffix: &str) -> Option<&'t str> {
    let cut = text.len().checked_sub(suffix.len())?;
    text.get(cut..)
        .filter(|tail| tail.eq_ignore_ascii_case(suffix))
        .and_then(|_| text.get(..cut))
}

#[cfg(test)]
mod tests {
    use super::base_subject;

    #[test]
    fn base_subject_follows_rfc_5256_section_2_1() {
        let cases = [
            ("Devis", Some("Devis"), false),
            ("Re: Devis", Some("Devis"), true),
            ("RE:Devis", Some("Devis"), true),
            ("Fw: Devis", Some("Devis"), true),
            ("Re: Re: Fwd: Devis", Some("Devis"), true),
            ("Re [2]: Devis", Some("Devis"), true),
            ("Re  [2] : Devis", Some("Devis"), true),
            ("[liste] Devis", Some("Devis"), false),
            ("[liste][autre]   Devis", Some("Devis"), false),
            ("Re: [liste] Re: Devis", Some("Devis"), true),
            ("[liste] Re: Devis", Some("Devis"), true),
            ("Devis (fwd)", Some("Devis"), true),
            ("Devis (fwd) (FWD)", Some("Devis"), true),
            ("[fwd: Devis]", Some("Devis"), true),
            ("Re: [fwd: Re: Devis (fwd)]", Some("Devis"), true),
            (
                "re: [fwd: [fwd: re: [fwd: babylon]]]",
                Some("babylon"),
                true,
            ),
            ("[FWD: [fwd: Devis]]", Some("Devis"), true),
            ("[liste]", Some("[liste]"), false),
            ("Devis   du\tchantier", Some("Devis du chantier"), false),
            ("Re:", None, true),
            ("   ", None, false),
            // Seule la RFC 5256 : aucun autre préfixe n'est retiré (question Q2 du lot 9 ;
            // `mail-parser` rendait `x` pour `Ad: x`, script `sort-subject` d'`imaptest`).
            (
                "Ad: Re: Ad: Re: Ad: x",
                Some("Ad: Re: Ad: Re: Ad: x"),
                false,
            ),
            ("Ad: x", Some("Ad: x"), false),
            ("AW: Devis", Some("AW: Devis"), false),
            ("Reply: Devis", Some("Reply: Devis"), false),
            ("Réunion: Devis", Some("Réunion: Devis"), false),
            ("Re: «Réunion» été", Some("«Réunion» été"), true),
            ("[a[b] Devis", Some("[a[b] Devis"), false),
        ];
        for (subject, expected, reply) in cases {
            assert_eq!(
                base_subject(subject),
                (expected.map(str::to_owned), reply),
                "{subject:?}"
            );
        }
    }

    #[test]
    fn many_leading_blobs_are_removed_in_linear_time() {
        // 40 000 blocs (120 Kio) sans `Re:` après eux : l'ancienne boucle relisait toute la
        // suite après chaque bloc retiré (temps quadratique, plusieurs secondes).
        let started = std::time::Instant::now();
        let subject = format!("{}Devis", "[a]".repeat(40_000));
        assert_eq!(base_subject(&subject), (Some("Devis".to_owned()), false));
        let replied = format!("{}Re: Devis", "[a]".repeat(40_000));
        assert_eq!(base_subject(&replied), (Some("Devis".to_owned()), true));
        let only_blobs = "[a]".repeat(40_000);
        assert_eq!(base_subject(&only_blobs), (Some("[a]".to_owned()), false));
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
    }
}
