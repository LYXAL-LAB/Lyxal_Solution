// SPDX-License-Identifier: AGPL-3.0-only

//! Bornes appliquées pendant la lecture, et budget du calcul des répétitions.

const KIB: usize = 1024;
const MIB: usize = 1024 * KIB;

/// Bornes d'une lecture. [`Limits::default`] convient à un objet ou à une carte,
/// [`Limits::import`] à un fichier d'import, découpé ensuite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    /// Taille du texte.
    pub max_input_bytes: usize,
    /// Longueur d'une ligne logique dépliée portant une valeur binaire (base64 ou `data:`).
    pub max_line_bytes: usize,
    /// Longueur de toute autre ligne logique dépliée.
    pub max_text_line_bytes: usize,
    /// Lignes logiques non vides.
    pub max_lines: usize,
    /// Composants de tout le texte.
    pub max_components: usize,
    /// Imbrication des composants, `VCALENDAR` compris.
    pub max_component_depth: usize,
    /// Propriétés d'un composant.
    pub max_entries_per_component: usize,
    /// Paramètres d'une propriété.
    pub max_params_per_entry: usize,
    /// Valeurs d'une propriété, et valeurs d'un paramètre.
    pub max_values_per_entry: usize,
    /// Paramètres et valeurs de tout le texte : c'est cette borne qui tient la mémoire de
    /// l'arbre face à un texte fait de virgules ou de points-virgules.
    pub max_total_values: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_input_bytes: MIB,
            max_line_bytes: MIB,
            max_text_line_bytes: 64 * KIB,
            max_lines: 50_000,
            max_components: 2_000,
            max_component_depth: 8,
            max_entries_per_component: 5_000,
            max_params_per_entry: 64,
            max_values_per_entry: 5_000,
            max_total_values: 200_000,
        }
    }
}

impl Limits {
    /// Bornes d'un import : 32 Mio, 2 000 000 lignes, et autant de valeurs et de paramètres : un
    /// fichier hostile peut alors occuper plusieurs centaines de mégaoctets, à compter par
    /// l'appelant dans son budget de mémoire. Chaque objet rendu par le découpage est
    /// ensuite soumis aux bornes d'un objet.
    pub fn import() -> Self {
        Self {
            max_input_bytes: 32 * MIB,
            max_lines: 2_000_000,
            max_components: 200_000,
            max_total_values: 2_000_000,
            ..Self::default()
        }
    }
}

/// Budget du calcul des répétitions et des fuseaux : **un par requête**, partagé par tous les
/// objets qu'elle lit. Épuisé, un calcul s'arrête et le dit
/// ([`crate::recur::Expansion::complete`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Budget {
    work: u64,
    occurrences: u32,
    exhausted: bool,
}

/// 2 000 000 unités de travail, 50 000 occurrences.
impl Default for Budget {
    fn default() -> Self {
        Self::new(2_000_000, 50_000)
    }
}

impl Budget {
    /// Budget d'unités de travail (intervalles visités, dates calculées ou comparées) et
    /// d'occurrences rendues.
    pub fn new(work_units: u64, occurrences: u32) -> Self {
        Self {
            work: work_units,
            occurrences,
            exhausted: false,
        }
    }

    /// Un calcul a manqué de travail ou d'occurrences.
    pub fn is_exhausted(&self) -> bool {
        self.exhausted
    }

    /// Occurrences encore permises.
    pub fn remaining_occurrences(&self) -> u32 {
        self.occurrences
    }

    /// Dépense du travail ; faux s'il n'en reste pas assez.
    pub(crate) fn spend(&mut self, units: u64) -> bool {
        match self.work.checked_sub(units) {
            Some(rest) if !self.exhausted => self.work = rest,
            _ => self.exhausted = true,
        }
        !self.exhausted
    }

    /// Dépense une occurrence ; faux s'il n'en reste plus.
    pub(crate) fn take_occurrence(&mut self) -> bool {
        match self.occurrences.checked_sub(1) {
            Some(rest) if !self.exhausted => self.occurrences = rest,
            _ => self.exhausted = true,
        }
        !self.exhausted
    }
}
