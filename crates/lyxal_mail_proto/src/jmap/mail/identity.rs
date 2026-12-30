// SPDX-License-Identifier: AGPL-3.0-only

//! Identité d'envoi (`Identity`, RFC 8621 §6).

use std::fmt;

use serde::Serialize;

use super::address::{is_one_line, EmailAddress};
use crate::jmap::core::error::SetError;
use crate::jmap::core::fields::Fields;
use crate::jmap::core::types::Id;

/// Refus propre à `Identity/set` et à `EmailSubmission/set` : adresse d'expéditeur non permise.
pub const FORBIDDEN_FROM: &str = "forbiddenFrom";

/// Identité.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Identity {
    /// Identifiant.
    pub id: Id,
    /// Nom à mettre dans `From`.
    pub name: String,
    /// Adresse d'expéditeur.
    pub email: String,
    /// `Reply-To` proposé.
    pub reply_to: Option<Vec<EmailAddress>>,
    /// `Bcc` proposé.
    pub bcc: Option<Vec<EmailAddress>>,
    /// Signature en texte.
    pub text_signature: String,
    /// Signature en HTML.
    pub html_signature: String,
    /// La personne peut supprimer cette identité.
    pub may_delete: bool,
}

impl Identity {
    /// Propriétés rendues.
    pub const PROPERTIES: [&'static str; 8] = [
        "id",
        "name",
        "email",
        "replyTo",
        "bcc",
        "textSignature",
        "htmlSignature",
        "mayDelete",
    ];
    /// Propriétés fixes, pour [`crate::jmap::core::patch::PatchObject::changes`].
    pub const FIXED: [&'static str; 3] = ["id", "email", "mayDelete"];
}

/// Identité à créer.
#[derive(Clone, PartialEq, Eq)]
pub struct IdentityCreate {
    /// Adresse d'expéditeur.
    pub email: String,
    /// Autres propriétés.
    pub settings: IdentitySettings,
}

/// Propriétés modifiables d'une identité.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct IdentitySettings {
    /// Nom à mettre dans `From`.
    pub name: String,
    /// `Reply-To` proposé.
    pub reply_to: Option<Vec<EmailAddress>>,
    /// `Bcc` proposé.
    pub bcc: Option<Vec<EmailAddress>>,
    /// Signature en texte.
    pub text_signature: String,
    /// Signature en HTML.
    pub html_signature: String,
}

/// Modification d'une identité : `None` pour ce qui ne change pas.
#[derive(Clone, PartialEq, Eq)]
pub struct IdentityUpdate {
    /// Nouveau nom.
    pub name: Option<String>,
    /// Nouveau `Reply-To` ; `Some(None)` pour le retirer.
    pub reply_to: Option<Option<Vec<EmailAddress>>>,
    /// Nouveau `Bcc` ; `Some(None)` pour le retirer.
    pub bcc: Option<Option<Vec<EmailAddress>>>,
    /// Nouvelle signature en texte.
    pub text_signature: Option<String>,
    /// Nouvelle signature en HTML.
    pub html_signature: Option<String>,
}

macro_rules! redacted {
    ($($name:ident),*) => {$(
        impl fmt::Debug for $name {
            /// Noms, adresses et signatures ne sont jamais écrits.
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_struct(stringify!($name)).finish_non_exhaustive()
            }
        }
    )*};
}
redacted!(Identity, IdentityCreate, IdentitySettings, IdentityUpdate);

impl IdentityCreate {
    /// Lit un objet de `create`.
    ///
    /// # Errors
    ///
    /// `invalidProperties` et les propriétés en cause.
    pub fn read(mut fields: Fields) -> Result<Self, SetError> {
        let email = fields.required("email");
        let update = IdentityUpdate::take(&mut fields);
        let settings = IdentitySettings {
            name: update.name.unwrap_or_default(),
            reply_to: update.reply_to.flatten(),
            bcc: update.bcc.flatten(),
            text_signature: update.text_signature.unwrap_or_default(),
            html_signature: update.html_signature.unwrap_or_default(),
        };
        fields.object(email.map(|email| Self { email, settings }))
    }
}

impl IdentityUpdate {
    /// Lit les propriétés changées, rendues par
    /// [`crate::jmap::core::patch::PatchObject::changes`].
    ///
    /// # Errors
    ///
    /// `invalidProperties` et les propriétés en cause.
    pub fn read(mut fields: Fields) -> Result<Self, SetError> {
        let update = Self::take(&mut fields);
        fields.object(Some(update))
    }

    fn take(fields: &mut Fields) -> Self {
        // `null` ramène à la valeur par défaut, le texte vide (RFC 8620 §5.3)
        let mut text = |name| fields.change(name).map(Option::unwrap_or_default);
        let name: Option<String> = text("name");
        let text_signature = text("textSignature");
        let html_signature = text("htmlSignature");
        if name.as_deref().is_some_and(|name| !is_one_line(name)) {
            fields.reject("name");
        }
        Self {
            name,
            reply_to: fields.change("replyTo"),
            bcc: fields.change("bcc"),
            text_signature,
            html_signature,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::jmap::core::fields::FromJson;
    use serde_json::{json, Value};

    fn fields(value: Value) -> Fields {
        Fields::from_json(value).unwrap()
    }

    #[test]
    fn rejoue_l_exemple_de_la_rfc() {
        // RFC 8621 §6.4
        let expected = json!({
            "id": "XD-3301-222-11_22AAz",
            "name": "Joe Bloggs",
            "email": "joe@example.com",
            "replyTo": null,
            "bcc": [{"name": null, "email": "joe+archive@example.com"}],
            "textSignature": "-- \nJoe Bloggs\nMaster of Email",
            "htmlSignature": "<div><b>Joe Bloggs</b></div><div>Master of Email</div>",
            "mayDelete": false
        });
        let mut object = expected.as_object().unwrap().clone();
        object.remove("id");
        object.remove("mayDelete");
        let created = IdentityCreate::read(Fields::new(object)).unwrap();
        assert!(!format!("{created:?} {:?}", created.settings).contains("Joe"));
        let identity = Identity {
            id: Id::new("XD-3301-222-11_22AAz").unwrap(),
            name: created.settings.name,
            email: created.email,
            reply_to: created.settings.reply_to,
            bcc: created.settings.bcc,
            text_signature: created.settings.text_signature,
            html_signature: created.settings.html_signature,
            may_delete: false,
        };
        assert_eq!(serde_json::to_value(&identity).unwrap(), expected);
    }

    #[test]
    fn modifie_et_refuse() {
        let update = IdentityUpdate::read(fields(json!({"name": null, "replyTo": null}))).unwrap();
        assert_eq!(update.name.as_deref(), Some(""));
        assert_eq!(update.reply_to, Some(None));
        assert_eq!(update.bcc, None);
        assert!(IdentityUpdate::read(fields(json!({"name": "a\r\nBcc: b"}))).is_err());
        assert!(IdentityUpdate::read(fields(json!({"mayDelete": true}))).is_err());
        assert!(IdentityCreate::read(fields(json!({"name": "a"}))).is_err());
    }
}
