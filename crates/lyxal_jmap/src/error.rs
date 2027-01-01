// SPDX-License-Identifier: AGPL-3.0-only

//! Erreurs de JMAP : de la requête entière (RFC 8620 §3.6.1), d'un appel (§3.6.2) et d'un objet
//! d'une méthode `/set` (§5.3). Un texte d'erreur ne cite jamais une valeur reçue, seulement des
//! noms d'arguments ou de propriétés.

use std::fmt;

use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use serde_json::{Map, Value};

use super::types::Id;

/// Nombre de noms cités au plus dans une erreur.
const MAX_NAMES: usize = 32;
/// Longueur au plus d'un nom cité.
const MAX_NAME_CHARS: usize = 64;

/// Refus de la requête entière, rendu en « problem details » (RFC 7807) avec le statut HTTP 400.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RequestError {
    /// Une capacité de `using` n'est pas servie.
    #[error("The request uses a capability that this server does not support.")]
    UnknownCapability,
    /// Le corps n'est pas du JSON (I-JSON).
    #[error("The request did not parse as I-JSON.")]
    NotJson,
    /// Le JSON n'est pas une requête JMAP.
    #[error("The request did not match the type signature of the Request object.")]
    NotRequest,
    /// Une borne est franchie : nom de la borne.
    #[error("The request would exceed the limit \"{0}\".")]
    Limit(&'static str),
}

impl RequestError {
    /// Statut HTTP de la réponse.
    pub const HTTP_STATUS: u16 = 400;

    /// Suffixe du type (`urn:ietf:params:jmap:error:…`).
    pub fn code(self) -> &'static str {
        match self {
            Self::UnknownCapability => "unknownCapability",
            Self::NotJson => "notJSON",
            Self::NotRequest => "notRequest",
            Self::Limit(_) => "limit",
        }
    }
}

impl Serialize for RequestError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry(
            "type",
            &format!("urn:ietf:params:jmap:error:{}", self.code()),
        )?;
        map.serialize_entry("status", &Self::HTTP_STATUS)?;
        map.serialize_entry("detail", &self.to_string())?;
        if let Self::Limit(limit) = self {
            map.serialize_entry("limit", limit)?;
        }
        map.end()
    }
}

/// Sorte d'erreur d'un appel de méthode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MethodErrorKind {
    /// Service momentanément indisponible, à refaire plus tard.
    ServerUnavailable,
    /// Échec imprévu, aucun changement fait.
    ServerFail,
    /// Échec après une partie des changements.
    ServerPartialFail,
    /// Méthode inconnue.
    UnknownMethod,
    /// Argument absent, de mauvais type ou inconnu.
    InvalidArguments,
    /// Référence à un résultat introuvable.
    InvalidResultReference,
    /// Action interdite à cette personne.
    Forbidden,
    /// Compte inconnu.
    AccountNotFound,
    /// Compte sans ce type de données.
    AccountNotSupportedByMethod,
    /// Compte en lecture seule.
    AccountReadOnly,
    /// Trop d'objets, ou réponse trop grande.
    RequestTooLarge,
    /// `ifInState` ne correspond pas à l'état courant.
    StateMismatch,
    /// Changements impossibles à calculer depuis cet état.
    CannotCalculateChanges,
    /// Compte d'origine d'une copie inconnu.
    FromAccountNotFound,
    /// Compte d'origine sans ce type de données.
    FromAccountNotSupportedByMethod,
    /// Ancre absente des résultats.
    AnchorNotFound,
    /// Tri non servi.
    UnsupportedSort,
    /// Filtre non servi.
    UnsupportedFilter,
    /// Plus de changements que `maxChanges` dans un `/queryChanges`.
    TooManyChanges,
    /// Agendas : période à développer trop longue.
    ExpandDurationTooLarge,
    /// Agendas : occurrences d'une série impossibles à calculer.
    CannotCalculateOccurrences,
}

impl MethodErrorKind {
    /// Nom de l'erreur sur le fil.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ServerUnavailable => "serverUnavailable",
            Self::ServerFail => "serverFail",
            Self::ServerPartialFail => "serverPartialFail",
            Self::UnknownMethod => "unknownMethod",
            Self::InvalidArguments => "invalidArguments",
            Self::InvalidResultReference => "invalidResultReference",
            Self::Forbidden => "forbidden",
            Self::AccountNotFound => "accountNotFound",
            Self::AccountNotSupportedByMethod => "accountNotSupportedByMethod",
            Self::AccountReadOnly => "accountReadOnly",
            Self::RequestTooLarge => "requestTooLarge",
            Self::StateMismatch => "stateMismatch",
            Self::CannotCalculateChanges => "cannotCalculateChanges",
            Self::FromAccountNotFound => "fromAccountNotFound",
            Self::FromAccountNotSupportedByMethod => "fromAccountNotSupportedByMethod",
            Self::AnchorNotFound => "anchorNotFound",
            Self::UnsupportedSort => "unsupportedSort",
            Self::UnsupportedFilter => "unsupportedFilter",
            Self::TooManyChanges => "tooManyChanges",
            Self::ExpandDurationTooLarge => "expandDurationTooLarge",
            Self::CannotCalculateOccurrences => "cannotCalculateOccurrences",
        }
    }
}

/// Erreur d'un appel, rendue sous le nom de méthode `error`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MethodError {
    /// Sorte d'erreur.
    pub kind: MethodErrorKind,
    /// Explication pour le développeur du logiciel, sans valeur reçue.
    pub description: Option<String>,
}

impl MethodError {
    /// Erreur avec son explication.
    pub fn new(kind: MethodErrorKind, description: impl Into<String>) -> Self {
        Self {
            kind,
            description: Some(description.into()),
        }
    }

    /// `invalidArguments` qui nomme les arguments en cause.
    pub fn invalid_arguments<'a>(names: impl IntoIterator<Item = &'a str>) -> Self {
        Self::new(
            MethodErrorKind::InvalidArguments,
            format!("Invalid arguments: {}", cited(names)),
        )
    }
}

impl From<MethodErrorKind> for MethodError {
    fn from(kind: MethodErrorKind) -> Self {
        Self {
            kind,
            description: None,
        }
    }
}

impl From<MethodError> for Map<String, Value> {
    fn from(error: MethodError) -> Self {
        let mut arguments = Map::new();
        arguments.insert("type".into(), error.kind.as_str().into());
        if let Some(description) = error.description {
            arguments.insert("description".into(), description.into());
        }
        arguments
    }
}

/// Noms cités dans une explication : bornés en nombre et en longueur, ASCII visible seulement.
fn cited<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    let mut text = String::new();
    for name in names.into_iter().take(MAX_NAMES) {
        if !text.is_empty() {
            text.push_str(", ");
        }
        text.extend(name.chars().take(MAX_NAME_CHARS).map(|c| {
            if c.is_ascii_graphic() {
                c
            } else {
                '?'
            }
        }));
    }
    text
}

/// Erreur d'un objet dans une méthode `/set`, `/copy` ou `/import`.
///
/// Le nom est libre : chaque type de données ajoute les siens (RFC 8621, RFC 9661) aux
/// constantes ci-dessous.
#[derive(Clone, PartialEq, Eq)]
pub struct SetError {
    kind: &'static str,
    description: Option<String>,
    details: Map<String, Value>,
}

impl SetError {
    /// Action interdite.
    pub const FORBIDDEN: &'static str = "forbidden";
    /// Quota dépassé.
    pub const OVER_QUOTA: &'static str = "overQuota";
    /// Objet trop grand.
    pub const TOO_LARGE: &'static str = "tooLarge";
    /// Trop de créations récentes.
    pub const RATE_LIMIT: &'static str = "rateLimit";
    /// Objet inconnu.
    pub const NOT_FOUND: &'static str = "notFound";
    /// `PatchObject` mal formé ou inapplicable.
    pub const INVALID_PATCH: &'static str = "invalidPatch";
    /// Modification d'un objet que le même appel détruit.
    pub const WILL_DESTROY: &'static str = "willDestroy";
    /// Propriétés fausses.
    pub const INVALID_PROPERTIES: &'static str = "invalidProperties";
    /// Création ou destruction d'un objet unique.
    pub const SINGLETON: &'static str = "singleton";
    /// Objet déjà présent (`existingId`).
    pub const ALREADY_EXISTS: &'static str = "alreadyExists";

    /// Erreur de ce nom.
    pub fn new(kind: &'static str) -> Self {
        Self {
            kind,
            description: None,
            details: Map::new(),
        }
    }

    /// Ajoute une explication, sans valeur reçue.
    #[must_use]
    pub fn describe(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Ajoute une propriété propre à cette erreur (`existingId`, `notFound`, `maxSize`…).
    #[must_use]
    pub fn with(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.details.insert(name.to_owned(), value.into());
        self
    }

    /// `invalidProperties` et la liste des propriétés en cause.
    pub fn invalid_properties(names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let names: Vec<Value> = names
            .into_iter()
            .take(MAX_NAMES)
            .map(|name| Value::String(name.into()))
            .collect();
        Self::new(Self::INVALID_PROPERTIES).with("properties", names)
    }

    /// `alreadyExists` et l'objet en place.
    pub fn already_exists(existing: &Id) -> Self {
        Self::new(Self::ALREADY_EXISTS).with("existingId", existing.as_str())
    }

    /// Refus passager : la même demande peut réussir plus tard.
    pub fn try_later() -> Self {
        Self::new(Self::RATE_LIMIT).describe("Try again later.")
    }

    /// Nom de l'erreur sur le fil.
    pub fn kind(&self) -> &'static str {
        self.kind
    }

    /// Propriété propre à cette erreur.
    pub fn detail(&self, name: &str) -> Option<&Value> {
        self.details.get(name)
    }
}

impl fmt::Debug for SetError {
    /// Les détails peuvent citer des adresses (`invalidRecipients`) : jamais écrits.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetError")
            .field("kind", &self.kind)
            .field("details", &self.details.len())
            .finish_non_exhaustive()
    }
}

impl Serialize for SetError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("type", self.kind)?;
        if let Some(description) = &self.description {
            map.serialize_entry("description", description)?;
        }
        for (name, value) in &self.details {
            map.serialize_entry(name, value)?;
        }
        map.end()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ecrit_les_erreurs_de_requete() {
        // RFC 8620 §3.6.1
        assert_eq!(
            serde_json::to_value(RequestError::Limit("maxSizeRequest")).unwrap(),
            json!({
                "type": "urn:ietf:params:jmap:error:limit",
                "limit": "maxSizeRequest",
                "status": 400,
                "detail": "The request would exceed the limit \"maxSizeRequest\"."
            })
        );
        assert_eq!(
            serde_json::to_value(RequestError::UnknownCapability).unwrap()["type"],
            "urn:ietf:params:jmap:error:unknownCapability"
        );
    }

    #[test]
    fn borne_les_noms_cites() {
        let error =
            MethodError::invalid_arguments(std::iter::repeat_n("é\n".repeat(500).as_str(), 100));
        let description = error.description.unwrap();
        assert!(description.is_ascii());
        assert!(description.len() < 32 * 70);
        assert!(!description.contains('\n'));
    }

    #[test]
    fn ecrit_les_erreurs_d_objet_sans_les_tracer() {
        let error = SetError::new("invalidRecipients")
            .describe("Bad recipients.")
            .with("invalidRecipients", vec!["alice@example.com"]);
        assert_eq!(
            serde_json::to_value(&error).unwrap(),
            json!({
                "type": "invalidRecipients",
                "description": "Bad recipients.",
                "invalidRecipients": ["alice@example.com"]
            })
        );
        assert!(!format!("{error:?}").contains("alice"));
        let id = Id::new("a1").unwrap();
        assert_eq!(
            serde_json::to_value(SetError::already_exists(&id)).unwrap(),
            json!({"type": "alreadyExists", "existingId": "a1"})
        );
    }
}
