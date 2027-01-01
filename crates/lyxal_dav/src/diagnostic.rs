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
    /// Événement, tâche, note, disponibilité ou carte sans `UID`.
    MissingUid,
    /// `METHOD` présent : le texte est un message de planification, pas un objet d'agenda.
    MethodPresent,
    /// Deux `VTIMEZONE` de même `TZID` et de contenu différent : la première compte.
    ConflictingTimeZones,
    /// `TZID` suivi d'espaces : ignorés pour la recherche du fuseau.
    TrailingSpaceInTzid,
    /// Fuseau inconnu : celui de l'agenda est employé à sa place.
    UnknownTimeZone,
    /// Fuseau propre au fichier, calculé depuis son `VTIMEZONE`.
    CustomTimeZone,
    /// `VTIMEZONE` dont le décalage diffère, au début de l'événement, de celui de la base IANA,
    /// qui l'emporte.
    TimeZoneMismatch,
    /// Événement, tâche ou note sans début lisible.
    MissingStart,
    /// Fin avant le début, ou durée négative : durée nulle.
    EndBeforeStart,
    /// Règle illisible ou valeur hors limites : la règle est ignorée.
    InvalidRule,
    /// Règle qui s'écarte de la norme sans être ambiguë : partie inconnue, combinaison interdite
    /// lue comme un filtre.
    UnusualRule,
    /// Règle dans un calendrier autre que grégorien : seul le début est rendu.
    UnsupportedScale,
    /// Début que sa règle ne donne pas : gardé, et compté dans `COUNT`.
    StartOutsideRule,
    /// Plusieurs `RRULE` : leur union, quatre au plus.
    MultipleRules,
    /// `EXRULE`, retirée de la norme : appliquée, quatre au plus.
    ExRulePresent,
    /// Exception dont la date n'est pas dans la série : rendue.
    OrphanOverride,
    /// Carte en vCard 2.1.
    LegacyVcard,
    /// `VERSION` absente ou inconnue : la carte est lue comme une 3.0.
    UnknownVersion,
    /// `FN` absent ou vide : le nom affiché vient d'une autre propriété.
    MissingDisplayName,
    /// Texte encodé dont le jeu de caractères est absent, inconnu ou démenti par ses octets.
    GuessedCharset,
    /// Ligne convertie en UTF-8 depuis le jeu que nomme son `CHARSET` (import seulement).
    CharsetConverted,
    /// Propriété dont le nom, contraire à la norme, ne peut pas être dit en JSON : gardée dans le
    /// texte.
    UnconvertedProperty,
    /// `JSPROP` illisibles ou contradictoires : aucune n'est appliquée (signalées une fois par
    /// carte, événement, lieu ou participant).
    InvalidExtensions,
}
