// SPDX-License-Identifier: AGPL-3.0-only

//! Quota (RFC 9425).

use serde::Serialize;

use crate::jmap::core::error::MethodError;
use crate::jmap::core::fields::Fields;
use crate::jmap::core::types::Id;

/// Ce que compte un quota.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ResourceType {
    /// Nombre d'objets.
    Count,
    /// Taille en octets.
    Octets,
}

/// Portée d'un quota.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum QuotaScope {
    /// Ce compte.
    Account,
    /// Le domaine entier.
    Domain,
    /// Le serveur entier.
    Global,
}

/// Quota.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Quota {
    /// Identifiant.
    pub id: Id,
    /// Ce qui est compté.
    pub resource_type: ResourceType,
    /// Quantité prise.
    pub used: u64,
    /// Limite : au-delà, `overQuota`.
    pub hard_limit: u64,
    /// Portée.
    pub scope: QuotaScope,
    /// Nom.
    pub name: String,
    /// Types de données comptés.
    pub types: Vec<&'static str>,
    /// Seuil d'avertissement.
    pub warn_limit: Option<u64>,
    /// Seuil au-delà duquel certaines écritures sont refusées.
    pub soft_limit: Option<u64>,
    /// Explication pour la personne.
    pub description: Option<String>,
}

impl Quota {
    /// Propriétés rendues.
    pub const PROPERTIES: [&'static str; 10] = [
        "id",
        "resourceType",
        "used",
        "hardLimit",
        "scope",
        "name",
        "types",
        "warnLimit",
        "softLimit",
        "description",
    ];
    /// Propriétés qui changent seules quand la consommation change (`updatedProperties`).
    pub const USAGE_PROPERTIES: [&'static str; 1] = ["used"];
}

/// Condition de `Quota/query` : tous les membres présents doivent convenir.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuotaCondition {
    name: Option<String>,
    scope: Option<QuotaScope>,
    resource_type: Option<ResourceType>,
    data_type: Option<String>,
}

impl QuotaCondition {
    /// Lit une condition.
    ///
    /// # Errors
    ///
    /// `invalidArguments` pour un membre inconnu ou une valeur fausse.
    pub fn read(mut fields: Fields) -> Result<Self, MethodError> {
        let name = fields.value("name");
        let scope: Option<String> = fields.value("scope");
        let scope = match scope.as_deref() {
            None => None,
            Some("account") => Some(QuotaScope::Account),
            Some("domain") => Some(QuotaScope::Domain),
            Some("global") => Some(QuotaScope::Global),
            Some(_) => {
                fields.reject("scope");
                None
            }
        };
        let resource_type: Option<String> = fields.value("resourceType");
        let resource_type = match resource_type.as_deref() {
            None => None,
            Some("count") => Some(ResourceType::Count),
            Some("octets") => Some(ResourceType::Octets),
            Some(_) => {
                fields.reject("resourceType");
                None
            }
        };
        let data_type = fields.value("type");
        fields.arguments(Some(Self {
            name,
            scope,
            resource_type,
            data_type,
        }))
    }

    /// Vrai si le quota convient.
    pub fn matches(&self, quota: &Quota) -> bool {
        self.name
            .as_deref()
            .is_none_or(|name| super::mailbox::name_contains(&quota.name, name))
            && self.scope.is_none_or(|scope| scope == quota.scope)
            && self
                .resource_type
                .is_none_or(|resource| resource == quota.resource_type)
            && self
                .data_type
                .as_deref()
                .is_none_or(|data_type| quota.types.contains(&data_type))
    }
}

/// Clé de tri de `Quota/query`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuotaSort {
    /// Nom.
    Name,
    /// Quantité prise.
    Used,
}

impl QuotaSort {
    /// Lit une clé, pour [`crate::jmap::core::method::read_sort`].
    pub fn read(property: &str, _: &mut Fields) -> Option<Self> {
        match property {
            "name" => Some(Self::Name),
            "used" => Some(Self::Used),
            _ => None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::jmap::core::fields::FromJson;
    use serde_json::{json, Value};

    #[test]
    fn rejoue_l_exemple_de_la_rfc() {
        // RFC 9425 §5.1
        let quota = Quota {
            id: Id::new("2a06df0d-9865-4e74-a92f-74dcc814270e").unwrap(),
            resource_type: ResourceType::Count,
            used: 1056,
            hard_limit: 2000,
            scope: QuotaScope::Account,
            name: "bob@example.com".into(),
            types: vec!["Mail", "Calendar", "Contact"],
            warn_limit: Some(1600),
            soft_limit: Some(1800),
            description: Some("Personal account usage. When the soft limit is reached".into()),
        };
        let written = serde_json::to_value(&quota).unwrap();
        assert_eq!(written["resourceType"], "count");
        assert_eq!(written["scope"], "account");
        assert_eq!(written["hardLimit"], 2000);
        let mut names: Vec<&str> = Quota::PROPERTIES.to_vec();
        names.sort_unstable();
        let members: Vec<&String> = written.as_object().unwrap().keys().collect();
        assert_eq!(members, names);

        let matches = |condition: Value| {
            QuotaCondition::read(Fields::from_json(condition).unwrap())
                .map(|condition| condition.matches(&quota))
        };
        assert_eq!(matches(json!({})), Ok(true));
        assert_eq!(matches(json!({"name": "BOB", "type": "Mail"})), Ok(true));
        assert_eq!(matches(json!({"type": "Autre"})), Ok(false));
        assert_eq!(matches(json!({"scope": "global"})), Ok(false));
        assert_eq!(matches(json!({"resourceType": "octets"})), Ok(false));
        assert!(matches(json!({"scope": "autre"})).is_err());
        assert!(matches(json!({"used": 1})).is_err());
    }
}
