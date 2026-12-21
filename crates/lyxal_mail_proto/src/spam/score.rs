/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `spam-filter/src/analysis/score.rs` (`ScoreAccumulator`, `finalize`, `push_two_decimals`,
// `ConfidenceStore`) et de `SpamFilterScoreConfig::spam_percentage`
// (`common/src/config/mailstore/spamfilter.rs`) (commit 3adead9, option AGPL de la double
// licence). Sans IA, apprentissage automatique ni score par destinataire (calculé par compte
// par l'appelant, plan §4.3) ; table des scores lue de `scores.txt` et surcharges par
// organisation ; verdict de Lyxal (`Ham`, `Junk`, `Quarantine`, `Reject`) écrit pour Lyxal.

use super::rules::RuleSetError;
use ahash::AHashMap;
use std::fmt::Write;

/// Score d'une étiquette.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TagScore {
    /// Points ajoutés au score.
    Score(f32),
    /// Refus du message, quel que soit le score.
    Reject,
    /// Abandon du message (traité comme un refus par Lyxal : jamais d'abandon silencieux).
    Discard,
}

/// Table des scores des étiquettes (`scores.txt` du jeu de règles, surcharges comprises).
#[derive(Debug, Clone, Default)]
pub struct ScoreTable {
    scores: AHashMap<String, TagScore>,
}

impl ScoreTable {
    pub(crate) fn parse(text: &str) -> Result<Self, RuleSetError> {
        let mut scores = AHashMap::new();
        for (idx, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let error = |reason: &str| RuleSetError::List {
                list: "scores",
                line: idx + 1,
                reason: reason.to_string(),
            };
            let (tag, value) = line.split_once('=').ok_or_else(|| error("« = » attendu"))?;
            let value = value.trim();
            let score = if value.eq_ignore_ascii_case("reject") {
                TagScore::Reject
            } else if value.eq_ignore_ascii_case("discard") {
                TagScore::Discard
            } else {
                TagScore::Score(
                    value
                        .parse::<f32>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .ok_or_else(|| error("score illisible"))?,
                )
            };
            scores.insert(tag.trim().to_string(), score);
        }
        Ok(ScoreTable { scores })
    }

    /// Score d'une étiquette (absente : 0).
    pub fn get(&self, tag: &str) -> Option<TagScore> {
        self.scores.get(tag).copied()
    }

    /// Remplace le score d'une étiquette (surcharge d'une organisation, plan §5).
    pub fn set(&mut self, tag: &str, score: TagScore) {
        self.scores.insert(tag.to_string(), score);
    }

    /// Nombre d'étiquettes notées.
    pub fn len(&self) -> usize {
        self.scores.len()
    }

    /// Vrai si la table est vide.
    pub fn is_empty(&self) -> bool {
        self.scores.is_empty()
    }

    /// Calcule le score d'un ensemble d'étiquettes (ordre de parcours sans effet sur le total ;
    /// la première étiquette `reject` ou `discard` rencontrée arrête le calcul).
    pub fn score<'a>(&self, tags: impl IntoIterator<Item = &'a str>) -> Score {
        let mut entries = Vec::new();
        let mut total = 0.0f32;
        let mut decision = None;
        for tag in tags {
            let score = match self.scores.get(tag) {
                Some(TagScore::Score(score)) => *score,
                Some(TagScore::Reject) => {
                    decision = Some(TagScore::Reject);
                    break;
                }
                Some(TagScore::Discard) => {
                    decision = Some(TagScore::Discard);
                    break;
                }
                None => 0.0,
            };
            total += score;
            if score != 0.0 || !tag.starts_with("X_") {
                entries.push((tag.to_string(), score));
            }
        }
        entries.sort_unstable_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        Score {
            total,
            entries,
            forced: decision,
        }
    }
}

/// Seuils d'une organisation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thresholds {
    /// Score à partir duquel le message est indésirable (Stalwart : 5).
    pub junk: f32,
    /// Score à partir duquel le message est mis en quarantaine (absent par défaut, J7).
    pub quarantine: Option<f32>,
    /// Score à partir duquel le message est refusé (absent par défaut, J5).
    pub reject: Option<f32>,
}

impl Default for Thresholds {
    fn default() -> Self {
        Thresholds {
            junk: 5.0,
            quarantine: None,
            reject: None,
        }
    }
}

/// Verdict pour un compte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Courrier légitime.
    Ham,
    /// Indésirable (dossier « Junk »).
    Junk,
    /// Quarantaine.
    Quarantine,
    /// Refus.
    Reject,
}

/// Score d'un message.
#[derive(Debug, Clone, PartialEq)]
pub struct Score {
    /// Total des points.
    pub total: f32,
    /// Étiquettes et leurs points, triées par points puis par nom (comme `X-Spam-Result` de
    /// Stalwart) ; les étiquettes `X_*` sans point sont omises.
    pub entries: Vec<(String, f32)>,
    /// Étiquette `reject` ou `discard` rencontrée.
    pub forced: Option<TagScore>,
}

impl Score {
    /// Verdict contre les seuils.
    pub fn verdict(&self, thresholds: &Thresholds) -> Verdict {
        if self.forced.is_some() || thresholds.reject.is_some_and(|t| self.total >= t) {
            Verdict::Reject
        } else if thresholds.quarantine.is_some_and(|t| self.total >= t) {
            Verdict::Quarantine
        } else if self.total >= thresholds.junk {
            Verdict::Junk
        } else {
            Verdict::Ham
        }
    }

    /// Pourcentage d'indésirable (0 à 100 ; 50 au seuil « Junk »), formule de Stalwart, lu par
    /// `spamtest` de Sieve.
    pub fn percent(&self, thresholds: &Thresholds) -> u8 {
        if self.forced.is_some() {
            return 100;
        }
        let score = self.total;
        let spam_threshold = thresholds.junk;
        if spam_threshold <= 0.0 {
            return if score >= spam_threshold { 100 } else { 0 };
        }
        let max_threshold = [thresholds.reject, thresholds.quarantine]
            .into_iter()
            .flatten()
            .filter(|threshold| *threshold > spam_threshold)
            .min_by(f32::total_cmp)
            .unwrap_or(spam_threshold * 2.0);
        if score <= 0.0 {
            0
        } else if score < spam_threshold {
            ((50.0 * score / spam_threshold) as u8).min(49)
        } else {
            ((50.0 + 50.0 * (score - spam_threshold) / (max_threshold - spam_threshold)) as u8)
                .min(100)
        }
    }

    /// Liste des étiquettes à la manière de l'en-tête `X-Spam-Result` de Stalwart (journal et
    /// essais seulement : jamais écrite dans un message, décision J9).
    pub fn result_list(&self) -> String {
        let mut out = String::with_capacity(self.entries.len() * 24);
        for (idx, (tag, score)) in self.entries.iter().enumerate() {
            if idx > 0 {
                out.push_str(", ");
            }
            out.push_str(tag);
            out.push_str(" (");
            push_two_decimals(&mut out, *score);
            out.push(')');
        }
        out
    }
}

/// Écrit un nombre à deux décimales (arrondi au pair, comme Stalwart).
pub(crate) fn push_two_decimals(out: &mut String, value: f32) {
    let scaled = f64::from(value.abs()) * 100.0;
    if scaled < 1e15 {
        if value.is_sign_negative() {
            out.push('-');
        }
        let scaled = scaled.round_ties_even() as u64;
        let _ = write!(out, "{}.{:02}", scaled / 100, scaled % 100);
    } else {
        let _ = write!(out, "{value:.2}");
    }
}

/// Étiquette de probabilité du classifieur (`PROB_*`), bornes de Stalwart.
pub fn probability_tag(probability: f32) -> &'static str {
    match probability {
        p if p < 0.15 => "PROB_HAM_HIGH",
        p if p < 0.25 => "PROB_HAM_MEDIUM",
        p if p < 0.40 => "PROB_HAM_LOW",
        p if p < 0.60 => "PROB_SPAM_UNCERTAIN",
        p if p < 0.75 => "PROB_SPAM_LOW",
        p if p < 0.85 => "PROB_SPAM_MEDIUM",
        p if p.is_finite() => "PROB_SPAM_HIGH",
        _ => "PROB_SPAM_UNCERTAIN",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_decimals() {
        let mut out = String::new();
        for value in [0.0f32, 1.5, -0.25, 10.005, -3.0] {
            push_two_decimals(&mut out, value);
            out.push(' ');
        }
        assert_eq!(out, "0.00 1.50 -0.25 10.01 -3.00 ");
    }

    #[test]
    fn percent_and_verdict() {
        let thresholds = Thresholds::default();
        let score = |total| Score {
            total,
            entries: Vec::new(),
            forced: None,
        };
        assert_eq!(score(0.0).percent(&thresholds), 0);
        assert_eq!(score(2.5).percent(&thresholds), 25);
        assert_eq!(score(5.0).percent(&thresholds), 50);
        assert_eq!(score(10.0).percent(&thresholds), 100);
        assert_eq!(score(4.9).verdict(&thresholds), Verdict::Ham);
        assert_eq!(score(5.0).verdict(&thresholds), Verdict::Junk);
        let strict = Thresholds {
            junk: 5.0,
            quarantine: Some(10.0),
            reject: Some(15.0),
        };
        assert_eq!(score(12.0).verdict(&strict), Verdict::Quarantine);
        assert_eq!(score(15.0).verdict(&strict), Verdict::Reject);
        assert_eq!(score(7.5).percent(&strict), 75);
    }
}
