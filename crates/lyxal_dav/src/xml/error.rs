// SPDX-License-Identifier: AGPL-3.0-only

//! Refus d'un document : des classes et une ligne, jamais le contenu.

/// Document refusé.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("document XML refusé à la ligne {line} : {kind:?}")]
pub struct XmlError {
    /// Raison du refus.
    pub kind: XmlErrorKind,
    /// Ligne du document, comptée depuis 1.
    pub line: u32,
}

/// Raison d'un refus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum XmlErrorKind {
    /// Borne dépassée.
    TooLarge(XmlLimit),
    /// Octets qui ne sont pas de l'UTF-8, ou autre encodage annoncé.
    Encoding,
    /// `DOCTYPE` présent, avec ou sans déclarations.
    DocumentType,
    /// Entité autre que les cinq de la norme et les références de caractère.
    Entity,
    /// Caractère interdit en XML 1.0, écrit tel quel ou par une référence.
    ForbiddenCharacter,
    /// Préfixe d'espace de noms inconnu, ou déclaration d'espace de noms interdite.
    Prefix,
    /// Deux attributs de même nom.
    DuplicateAttribute,
    /// Autre défaut : balises mal fermées, document vide ou coupé, texte hors de la racine…
    Malformed,
}

/// Borne dépassée (champs de [`super::XmlLimits`], et une borne fixe).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum XmlLimit {
    /// Taille du document.
    InputBytes,
    /// Imbrication des éléments.
    Depth,
    /// Nombre d'éléments.
    Elements,
    /// Attributs d'un élément, ou de tout le document.
    Attributes,
    /// Espaces de noms déclarés à la fois.
    Namespaces,
    /// Texte d'un élément.
    TextBytes,
    /// Adresse d'un espace de noms (1 Kio) ou langue (100 octets) : recopiées et comparées pour
    /// chaque élément, elles rendraient sinon coûteux un petit document.
    LabelBytes,
}
