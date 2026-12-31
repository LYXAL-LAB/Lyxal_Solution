// SPDX-License-Identifier: AGPL-3.0-only

//! Scripts Sieve par JMAP (`SieveScript`, RFC 9661).

use std::fmt;

use serde::Serialize;
use serde_json::Value;

use crate::jmap::core::error::{MethodError, SetError};
use crate::jmap::core::fields::Fields;
use crate::jmap::core::types::{Id, IdRef};

/// Refus propres à `SieveScript/set` : script qui ne se compile pas.
pub const INVALID_SIEVE: &str = "invalidSieve";
/// Script actif, à désactiver avant de le détruire.
pub const SIEVE_IS_ACTIVE: &str = "sieveIsActive";
/// Longueur d'un nom, en octets, au plus (`maxSizeScriptName` : 512 au moins, soit 128
/// caractères, la vraie borne : celle de `fn::mail_sieve_name_check`).
pub const MAX_SCRIPT_NAME_BYTES: usize = 512;

/// Script.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SieveScript {
    /// Identifiant.
    pub id: Id,
    /// Nom.
    pub name: Option<String>,
    /// Texte du script.
    pub blob_id: Id,
    /// Script en service.
    pub is_active: bool,
}

impl SieveScript {
    /// Propriétés rendues.
    pub const PROPERTIES: [&'static str; 4] = ["id", "name", "blobId", "isActive"];
    /// Propriétés posées par le serveur, pour [`crate::jmap::core::patch::PatchObject::changes`].
    pub const FIXED: [&'static str; 2] = ["id", "isActive"];
}

/// Script à créer (`blob_id` présent) ou à modifier (`None` : inchangé).
#[derive(Clone, PartialEq, Eq)]
pub struct SieveScriptChange {
    /// Nom ; `Some(None)` : nom choisi par le serveur.
    pub name: Option<Option<String>>,
    /// Texte du script, téléversé.
    pub blob_id: Option<Id>,
}

impl fmt::Debug for SieveScript {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SieveScript")
            .field("id", &self.id)
            .field("is_active", &self.is_active)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for SieveScriptChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SieveScriptChange")
            .field("blob_id", &self.blob_id)
            .finish_non_exhaustive()
    }
}

impl SieveScriptChange {
    /// Lit un objet de `create`.
    ///
    /// # Errors
    ///
    /// `invalidProperties` et les propriétés en cause.
    pub fn create(fields: Fields) -> Result<Self, SetError> {
        Self::read(fields, true)
    }

    /// Lit les propriétés changées, rendues par
    /// [`crate::jmap::core::patch::PatchObject::changes`].
    ///
    /// # Errors
    ///
    /// `invalidProperties` et les propriétés en cause.
    pub fn update(fields: Fields) -> Result<Self, SetError> {
        Self::read(fields, false)
    }

    fn read(mut fields: Fields, create: bool) -> Result<Self, SetError> {
        let name: Option<Option<String>> = fields.change("name");
        let valid = |name: &str| {
            (1..=MAX_SCRIPT_NAME_BYTES).contains(&name.len())
                && !name.contains(|c: char| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
        };
        if name.iter().flatten().any(|name| !valid(name)) {
            fields.reject("name");
        }
        let blob_id = if create {
            fields.required("blobId")
        } else {
            fields.value("blobId")
        };
        fields.object(Some(Self { name, blob_id }))
    }
}

/// Arguments propres à `SieveScript/set` (RFC 9661 §2.4), appliqués seulement si tout l'appel a
/// réussi, désactivation d'abord.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SieveActivation {
    /// Script à mettre en service.
    pub activate: Option<IdRef>,
    /// Arrêter le script en service.
    pub deactivate: bool,
}

impl SieveActivation {
    /// Lit les arguments. Un identifiant mal formé à activer est ignoré : la RFC l'exige.
    pub fn read(fields: &mut Fields) -> Self {
        let activate: Option<Value> = fields.nullable("onSuccessActivateScript");
        Self {
            activate: activate
                .as_ref()
                .and_then(Value::as_str)
                .and_then(IdRef::new),
            deactivate: fields.value("onSuccessDeactivateScript").unwrap_or(false),
        }
    }
}

/// Lit `blobId`, argument de `SieveScript/validate`.
///
/// # Errors
///
/// `invalidArguments` s'il est absent ou mal formé.
pub fn validate_arguments(fields: &mut Fields) -> Result<Id, MethodError> {
    fields
        .required("blobId")
        .ok_or_else(|| MethodError::invalid_arguments(["blobId"]))
}

/// Réponse de `SieveScript/validate`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidateResponse {
    /// Compte.
    pub account_id: Id,
    /// Refus [`INVALID_SIEVE`] ; `None` pour un script juste.
    pub error: Option<SetError>,
}

/// Condition de `SieveScript/query` : tous les membres présents doivent convenir.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct SieveCondition {
    name: Option<String>,
    is_active: Option<bool>,
}

impl SieveCondition {
    /// Lit une condition.
    ///
    /// # Errors
    ///
    /// `invalidArguments` pour un membre inconnu ou une valeur fausse.
    pub fn read(mut fields: Fields) -> Result<Self, MethodError> {
        let condition = Self {
            name: fields.value("name"),
            is_active: fields.value("isActive"),
        };
        fields.arguments(Some(condition))
    }

    /// Vrai si le script convient.
    pub fn matches(&self, script: &SieveScript) -> bool {
        self.name.as_deref().is_none_or(|name| {
            script
                .name
                .as_deref()
                .is_some_and(|script| super::mailbox::name_contains(script, name))
        }) && self
            .is_active
            .is_none_or(|is_active| is_active == script.is_active)
    }
}

/// Clé de tri de `SieveScript/query`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SieveSort {
    /// Nom.
    Name,
    /// Script en service.
    IsActive,
}

impl SieveSort {
    /// Lit une clé, pour [`crate::jmap::core::method::read_sort`].
    pub fn read(property: &str, _: &mut Fields) -> Option<Self> {
        match property {
            "name" => Some(Self::Name),
            "isActive" => Some(Self::IsActive),
            _ => None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::jmap::core::fields::FromJson;
    use serde_json::json;

    fn fields(value: Value) -> Fields {
        Fields::from_json(value).unwrap()
    }

    #[test]
    fn rejoue_les_exemples_de_la_rfc() {
        // RFC 9661 §2.3.1
        let script = SieveScript {
            id: Id::new("2d647053-dded-418d-917a-63eda3ac8f7b").unwrap(),
            name: Some("test1".into()),
            blob_id: Id::new("S7").unwrap(),
            is_active: true,
        };
        assert_eq!(
            serde_json::to_value(&script).unwrap(),
            json!({
                "id": "2d647053-dded-418d-917a-63eda3ac8f7b", "name": "test1",
                "isActive": true, "blobId": "S7"
            })
        );
        // §2.4.1
        let created =
            SieveScriptChange::create(fields(json!({"name": null, "blobId": "S7"}))).unwrap();
        assert_eq!(created.name, Some(None));
        let mut set = fields(json!({"onSuccessActivateScript": "#A"}));
        let activation = SieveActivation::read(&mut set);
        assert_eq!(activation.activate, IdRef::new("#A"));
        assert!(!activation.deactivate);

        let matches = |condition: Value| {
            SieveCondition::read(fields(condition)).map(|condition| condition.matches(&script))
        };
        assert_eq!(matches(json!({"name": "TEST", "isActive": true})), Ok(true));
        assert_eq!(matches(json!({"isActive": false})), Ok(false));
        assert!(matches(json!({"blobId": "S7"})).is_err());
    }

    #[test]
    fn ignore_un_script_a_activer_mal_forme() {
        let mut set = fields(json!({"onSuccessActivateScript": 3}));
        assert_eq!(SieveActivation::read(&mut set).activate, None);
        set.arguments(Some(())).unwrap();
    }

    #[test]
    fn controle_le_nom_et_le_contenu() {
        for (name, valid) in [
            ("a".repeat(512), true),
            ("a".repeat(513), false),
            (String::new(), false),
            ("a\u{85}b".into(), false),
            ("a\u{2028}b".into(), false),
            ("été/2026".into(), true),
        ] {
            let update = SieveScriptChange::update(fields(json!({"name": name})));
            assert_eq!(update.is_ok(), valid, "{name:?}");
        }
        assert!(SieveScriptChange::create(fields(json!({"name": "a"}))).is_err());
        assert!(SieveScriptChange::update(fields(json!({"isActive": true}))).is_err());
    }
}
