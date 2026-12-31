// SPDX-License-Identifier: AGPL-3.0-only

//! Réponse d'absence (`VacationResponse`, RFC 8621 §8) : un seul objet par compte.

use std::fmt;

use serde::Serialize;

use super::address::is_one_line;
use crate::jmap::core::error::SetError;
use crate::jmap::core::fields::Fields;
use crate::jmap::core::types::UtcDate;

/// Identifiant du seul objet.
pub const SINGLETON_ID: &str = "singleton";
/// Texte au plus, en octets : ce que `fn::mail_vacation_set` admet.
pub const MAX_TEXT_BYTES: usize = 32 * 1024;
/// Texte HTML au plus, en octets.
pub const MAX_HTML_BYTES: usize = 64 * 1024;

/// Réponse d'absence. Pour la modifier, appliquer
/// [`crate::jmap::core::patch::PatchObject::changes`] avec [`VacationResponse::FIXED`], puis
/// [`VacationResponse::apply`].
#[derive(Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VacationResponse {
    /// Réponse active.
    pub is_enabled: bool,
    /// Début ; tout de suite sans date.
    pub from_date: Option<UtcDate>,
    /// Fin ; jamais sans date.
    pub to_date: Option<UtcDate>,
    /// Sujet.
    pub subject: Option<String>,
    /// Corps en texte.
    pub text_body: Option<String>,
    /// Corps en HTML.
    pub html_body: Option<String>,
}

impl fmt::Debug for VacationResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VacationResponse")
            .field("is_enabled", &self.is_enabled)
            .finish_non_exhaustive()
    }
}

impl VacationResponse {
    /// Propriétés rendues, `id` ([`SINGLETON_ID`]) comprise.
    pub const PROPERTIES: [&'static str; 7] = [
        "id",
        "isEnabled",
        "fromDate",
        "toDate",
        "subject",
        "textBody",
        "htmlBody",
    ];
    /// Propriétés posées par le serveur.
    pub const FIXED: [&'static str; 1] = ["id"];

    /// Réponse une fois changée.
    ///
    /// # Errors
    ///
    /// `invalidProperties` : propriété fausse, ou fin qui ne suit pas le début ; `tooLarge` : corps
    /// au-delà de [`MAX_TEXT_BYTES`] ou de [`MAX_HTML_BYTES`].
    pub fn apply(mut self, mut changes: Fields) -> Result<Self, SetError> {
        let changed = &mut changes;
        if let Some(is_enabled) = changed.change("isEnabled") {
            self.is_enabled = is_enabled.unwrap_or(false);
        }
        if let Some(from_date) = changed.change("fromDate") {
            self.from_date = from_date;
        }
        if let Some(to_date) = changed.change("toDate") {
            self.to_date = to_date;
        }
        if let Some(subject) = changed.change::<String>("subject") {
            if subject
                .as_deref()
                .is_some_and(|subject| !is_one_line(subject))
            {
                changed.reject("subject");
            }
            self.subject = subject;
        }
        if let Some(text_body) = changed.change("textBody") {
            self.text_body = text_body;
        }
        if let Some(html_body) = changed.change("htmlBody") {
            self.html_body = html_body;
        }
        let reversed = self
            .from_date
            .zip(self.to_date)
            .is_some_and(|(from, to)| from.get() >= to.get());
        if reversed {
            changed.reject("toDate");
        }
        let applied = changes.object(Some(self))?;
        let over = |body: &Option<String>, max| body.as_ref().is_some_and(|body| body.len() > max);
        if over(&applied.text_body, MAX_TEXT_BYTES) || over(&applied.html_body, MAX_HTML_BYTES) {
            return Err(SetError::new(SetError::TOO_LARGE));
        }
        Ok(applied)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::jmap::core::fields::FromJson;
    use serde_json::{json, Value};

    fn apply(current: &VacationResponse, changes: Value) -> Result<VacationResponse, SetError> {
        current.clone().apply(Fields::from_json(changes).unwrap())
    }

    #[test]
    fn applique_les_seules_proprietes_changees() {
        let enabled = apply(
            &VacationResponse::default(),
            json!({
                "isEnabled": true, "fromDate": "2026-08-01T00:00:00Z", "subject": "Absent",
                "textBody": "De retour\nlundi."
            }),
        )
        .unwrap();
        assert!(!format!("{enabled:?}").contains("Absent"));
        let until = apply(
            &enabled,
            json!({"toDate": "2026-08-15T00:00:00Z", "subject": null}),
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(&until).unwrap(),
            json!({
                "isEnabled": true, "fromDate": "2026-08-01T00:00:00Z",
                "toDate": "2026-08-15T00:00:00Z", "subject": null,
                "textBody": "De retour\nlundi.", "htmlBody": null
            })
        );
        for (changes, property) in [
            (json!({"toDate": "2026-07-01T00:00:00Z"}), "toDate"),
            (json!({"subject": "a\r\nBcc: b"}), "subject"),
            (json!({"isEnabled": 1}), "isEnabled"),
            (json!({"autre": 1}), "autre"),
        ] {
            let error = apply(&enabled, changes).unwrap_err();
            assert_eq!(error.detail("properties"), Some(&json!([property])));
        }
        for (property, max) in [("textBody", MAX_TEXT_BYTES), ("htmlBody", MAX_HTML_BYTES)] {
            assert!(apply(&enabled, json!({ property: "a".repeat(max) })).is_ok());
            let error = apply(&enabled, json!({ property: "a".repeat(max + 1) })).unwrap_err();
            assert_eq!(error.kind(), "tooLarge");
        }
    }
}
