// SPDX-License-Identifier: AGPL-3.0-only

//! Anomalies acceptées : jamais une erreur, jamais tues, sans texte de l'utilisateur.

/// Résultat d'une lecture : la valeur et les anomalies acceptées, dans l'ordre du texte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed<T> {
    /// Valeur lue.
    pub value: T,
    /// Anomalies acceptées.
    pub diagnostics: Vec<Diagnostic>,
}

/// Anomalie acceptée et sa ligne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Diagnostic {
    /// Sorte d'anomalie.
    pub kind: DiagnosticKind,
    /// Ligne du texte, comptée depuis 1.
    pub line: u32,
}

/// Sorte d'anomalie. Chaque sous-lot ajoute celles qu'il sait relever.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DiagnosticKind {
    /// Ligne sans `:`, sans nom valide, ou hors de tout composant : gardée dans le texte, absente
    /// du modèle.
    InvalidLine,
    /// Fins de ligne `LF` au lieu de `CRLF` (signalées une fois par texte).
    BareLineFeed,
    /// Lignes vides (signalées une fois par texte).
    EmptyLine,
    /// Caractère de contrôle dans une ligne.
    ControlCharacter,
    /// Repli placé au milieu d'un caractère (permis par la RFC 5545 §3.1) : déplacé juste après
    /// lui, seul octet du texte changé (signalé une fois par texte).
    FoldInsideCharacter,
    /// Octets invalides remplacés par U+FFFD (import seulement).
    InvalidUtf8Replaced,
    /// Date, heure, durée, période ou décalage illisible (valeur gardée telle quelle), ou lisible
    /// mais hors de la forme normalisée.
    InvalidDateValue,
    /// Autre valeur illisible (nombre, booléen, encodage inconnu), gardée telle quelle.
    InvalidValue,
    /// Propriété permise une seule fois et présente plusieurs fois : la première compte.
    DuplicateSingleProperty,
    /// Événement, tâche, note ou disponibilité sans `UID`.
    MissingUid,
    /// `METHOD` présent : le texte est un message de planification, pas un objet d'agenda.
    MethodPresent,
    /// Deux `VTIMEZONE` de même `TZID` et de contenu différent : la première compte.
    ConflictingTimeZones,
}
