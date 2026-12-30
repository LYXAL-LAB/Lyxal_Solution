// SPDX-License-Identifier: AGPL-3.0-only

//! Extraits de recherche (`SearchSnippet`, RFC 8621 §5).

use std::collections::HashSet;
use std::fmt;

use serde::Serialize;
use serde_json::Value;

use crate::jmap::core::error::{MethodError, MethodErrorKind};
use crate::jmap::core::fields::Fields;
use crate::jmap::core::request::CoreLimits;
use crate::jmap::core::types::Id;

/// Taille d'un extrait, en octets, au plus.
pub const MAX_PREVIEW_BYTES: usize = 255;

/// Arguments de `SearchSnippet/get`.
pub struct SnippetArguments {
    /// Filtre d'`Email/query`, à lire par [`super::search::SearchProgram::parse`].
    pub filter: Option<Value>,
    /// Messages, sans doublon.
    pub email_ids: Vec<Id>,
}

impl fmt::Debug for SnippetArguments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SnippetArguments")
            .field("email_ids", &self.email_ids)
            .finish_non_exhaustive()
    }
}

impl SnippetArguments {
    /// Lit les arguments.
    ///
    /// # Errors
    ///
    /// `invalidArguments` sans `emailIds`, `requestTooLarge` au-delà de `maxObjectsInGet`.
    pub fn read(fields: &mut Fields, limits: &CoreLimits) -> Result<Self, MethodError> {
        let filter = fields.nullable("filter");
        let mut email_ids: Vec<Id> = fields
            .required("emailIds")
            .ok_or_else(|| MethodError::invalid_arguments(["emailIds"]))?;
        if email_ids.len() > limits.max_objects_in_get {
            return Err(MethodErrorKind::RequestTooLarge.into());
        }
        let mut seen = HashSet::with_capacity(email_ids.len());
        email_ids.retain(|id| seen.insert(id.clone()));
        Ok(Self { filter, email_ids })
    }
}

/// Extrait d'un message, en HTML échappé où les termes trouvés sont entre `<mark>` et `</mark>`.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchSnippet {
    /// Message.
    pub email_id: Id,
    /// Sujet, s'il porte un terme cherché.
    pub subject: Option<String>,
    /// Passage du corps qui porte un terme cherché, [`MAX_PREVIEW_BYTES`] octets au plus.
    pub preview: Option<String>,
}

impl fmt::Debug for SearchSnippet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SearchSnippet")
            .field("email_id", &self.email_id)
            .finish_non_exhaustive()
    }
}

/// Réponse de `SearchSnippet/get`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnippetResponse {
    /// Compte.
    pub account_id: Id,
    /// Extraits.
    pub list: Vec<SearchSnippet>,
    /// Messages inconnus ; `None` s'il n'y en a pas.
    pub not_found: Option<Vec<Id>>,
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::jmap::core::fields::FromJson;
    use serde_json::json;

    #[test]
    fn rejoue_l_exemple_de_la_rfc() {
        // RFC 8621 §5.2
        let mut fields = Fields::from_json(json!({
            "filter": {"text": "foo"},
            "emailIds": ["M44200ec123de277c0c1ce69c", "M7bcbcb0b58d7729686e83d99"]
        }))
        .unwrap();
        let read = SnippetArguments::read(&mut fields, &CoreLimits::default()).unwrap();
        fields.arguments(Some(())).unwrap();
        assert!(!format!("{read:?}").contains("foo"));

        let response = SnippetResponse {
            account_id: Id::new("ue150411c").unwrap(),
            list: vec![SearchSnippet {
                email_id: read.email_ids[0].clone(),
                subject: None,
                preview: None,
            }],
            not_found: None,
        };
        assert_eq!(
            serde_json::to_value(&response).unwrap(),
            json!({
                "accountId": "ue150411c",
                "list": [{
                    "emailId": "M44200ec123de277c0c1ce69c", "subject": null, "preview": null
                }],
                "notFound": null
            })
        );
    }
}
