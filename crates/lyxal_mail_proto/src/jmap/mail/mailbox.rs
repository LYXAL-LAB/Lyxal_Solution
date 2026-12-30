// SPDX-License-Identifier: AGPL-3.0-only

//! Dossier (`Mailbox`, RFC 8621 §2).

use std::fmt;

use serde::Serialize;

use crate::jmap::core::error::{MethodError, SetError};
use crate::jmap::core::fields::Fields;
use crate::jmap::core::types::{Id, IdRef};

/// Droits de la personne sur un dossier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(clippy::struct_excessive_bools)]
pub struct MailboxRights {
    /// Lire les messages.
    pub may_read_items: bool,
    /// Ajouter des messages.
    pub may_add_items: bool,
    /// Retirer des messages.
    pub may_remove_items: bool,
    /// Poser ou retirer `$seen`.
    pub may_set_seen: bool,
    /// Poser ou retirer les autres mots-clés.
    pub may_set_keywords: bool,
    /// Créer un dossier dans celui-ci.
    pub may_create_child: bool,
    /// Renommer ou déplacer le dossier.
    pub may_rename: bool,
    /// Supprimer le dossier.
    pub may_delete: bool,
    /// Envoyer des messages depuis ce dossier.
    pub may_submit: bool,
}

/// Dossier.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Mailbox {
    /// Identifiant.
    pub id: Id,
    /// Nom, sans celui des parents.
    pub name: String,
    /// Dossier parent.
    pub parent_id: Option<Id>,
    /// Rôle, en minuscules (`inbox`, `trash`…).
    pub role: Option<String>,
    /// Rang d'affichage.
    pub sort_order: u64,
    /// Messages.
    pub total_emails: u64,
    /// Messages sans `$seen` ni `$draft`.
    pub unread_emails: u64,
    /// Fils dont un message est dans le dossier.
    pub total_threads: u64,
    /// Fils à lire.
    pub unread_threads: u64,
    /// Droits de la personne.
    pub my_rights: MailboxRights,
    /// Dossier suivi.
    pub is_subscribed: bool,
}

impl fmt::Debug for Mailbox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Mailbox")
            .field("id", &self.id)
            .field("role", &self.role)
            .finish_non_exhaustive()
    }
}

impl Mailbox {
    /// Propriétés rendues.
    pub const PROPERTIES: [&'static str; 11] = [
        "id",
        "name",
        "parentId",
        "role",
        "sortOrder",
        "totalEmails",
        "unreadEmails",
        "totalThreads",
        "unreadThreads",
        "myRights",
        "isSubscribed",
    ];
    /// Propriétés posées par le serveur, pour [`crate::jmap::core::patch::PatchObject::changes`].
    pub const FIXED: [&'static str; 6] = [
        "id",
        "totalEmails",
        "unreadEmails",
        "totalThreads",
        "unreadThreads",
        "myRights",
    ];
    /// Propriétés qui changent seules quand le contenu change (`updatedProperties`, §2.2).
    pub const COUNT_PROPERTIES: [&'static str; 4] = [
        "totalEmails",
        "unreadEmails",
        "totalThreads",
        "unreadThreads",
    ];
}

/// Refus propres à `Mailbox/set` : dossier qui en contient d'autres.
pub const MAILBOX_HAS_CHILD: &str = "mailboxHasChild";
/// Dossier non vide, sans `onDestroyRemoveEmails`.
pub const MAILBOX_HAS_EMAIL: &str = "mailboxHasEmail";

/// Dossier à créer.
#[derive(Clone, PartialEq, Eq)]
pub struct MailboxCreate {
    /// Nom.
    pub name: String,
    /// Dossier parent.
    pub parent_id: Option<IdRef>,
    /// Rôle.
    pub role: Option<String>,
    /// Rang d'affichage.
    pub sort_order: u64,
    /// Dossier suivi.
    pub is_subscribed: bool,
}

impl fmt::Debug for MailboxCreate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailboxCreate")
            .field("parent_id", &self.parent_id)
            .field("role", &self.role)
            .finish_non_exhaustive()
    }
}

impl MailboxCreate {
    /// Lit un objet de `create`.
    ///
    /// # Errors
    ///
    /// `invalidProperties` et les propriétés en cause.
    pub fn read(mut fields: Fields) -> Result<Self, SetError> {
        let name = fields.required("name");
        let parent_id = fields.nullable("parentId");
        let role = fields.nullable("role");
        let sort_order = fields.value("sortOrder").unwrap_or(0);
        // Un dossier que la personne crée est suivi (§2)
        let is_subscribed = fields.value("isSubscribed").unwrap_or(true);
        fields.object(name.map(|name| Self {
            name,
            parent_id,
            role,
            sort_order,
            is_subscribed,
        }))
    }
}

/// Modification d'un dossier : `None` pour ce qui ne change pas.
#[derive(Clone, PartialEq, Eq)]
pub struct MailboxUpdate {
    /// Nouveau nom.
    pub name: Option<String>,
    /// Nouveau parent ; `Some(None)` pour la racine.
    pub parent_id: Option<Option<IdRef>>,
    /// Nouveau rôle ; `Some(None)` pour le retirer.
    pub role: Option<Option<String>>,
    /// Nouveau rang d'affichage.
    pub sort_order: Option<u64>,
    /// Suivre ou ne plus suivre.
    pub is_subscribed: Option<bool>,
}

impl fmt::Debug for MailboxUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailboxUpdate")
            .field("parent_id", &self.parent_id)
            .field("role", &self.role)
            .field("sort_order", &self.sort_order)
            .field("is_subscribed", &self.is_subscribed)
            .finish_non_exhaustive()
    }
}

impl MailboxUpdate {
    /// Lit les propriétés changées, rendues par
    /// [`crate::jmap::core::patch::PatchObject::changes`].
    ///
    /// # Errors
    ///
    /// `invalidProperties` et les propriétés en cause.
    pub fn read(mut fields: Fields) -> Result<Self, SetError> {
        let name = fields.value("name");
        let parent_id = fields.change("parentId");
        let role = fields.change("role");
        let sort_order = fields.change("sortOrder").map(Option::unwrap_or_default);
        let is_subscribed = fields.value("isSubscribed");
        fields.object(Some(Self {
            name,
            parent_id,
            role,
            sort_order,
            is_subscribed,
        }))
    }
}

/// Condition de `Mailbox/query` : tous les membres présents doivent convenir.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct MailboxCondition {
    parent_id: Option<Option<Id>>,
    name: Option<String>,
    role: Option<Option<String>>,
    has_any_role: Option<bool>,
    is_subscribed: Option<bool>,
}

impl fmt::Debug for MailboxCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailboxCondition").finish_non_exhaustive()
    }
}

impl MailboxCondition {
    /// Lit une condition.
    ///
    /// # Errors
    ///
    /// `invalidArguments` pour un membre inconnu ou une valeur fausse.
    pub fn read(mut fields: Fields) -> Result<Self, MethodError> {
        let condition = Self {
            parent_id: fields.change("parentId"),
            name: fields.value("name"),
            role: fields.change("role"),
            has_any_role: fields.value("hasAnyRole"),
            is_subscribed: fields.value("isSubscribed"),
        };
        fields.arguments(Some(condition))
    }

    /// Vrai si le dossier convient.
    pub fn matches(&self, mailbox: &Mailbox) -> bool {
        self.parent_id
            .as_ref()
            .is_none_or(|parent| *parent == mailbox.parent_id)
            && self
                .name
                .as_deref()
                .is_none_or(|name| name_contains(&mailbox.name, name))
            && self.role.as_ref().is_none_or(|role| *role == mailbox.role)
            && self
                .has_any_role
                .is_none_or(|has_role| has_role == mailbox.role.is_some())
            && self
                .is_subscribed
                .is_none_or(|subscribed| subscribed == mailbox.is_subscribed)
    }
}

/// Vrai si `name` contient `text`, sans tenir compte de la casse.
pub(super) fn name_contains(name: &str, text: &str) -> bool {
    name.to_lowercase().contains(&text.to_lowercase())
}

/// Clé de tri de `Mailbox/query`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MailboxSort {
    /// Rang d'affichage.
    SortOrder,
    /// Nom.
    Name,
}

impl MailboxSort {
    /// Lit une clé, pour [`crate::jmap::core::method::read_sort`].
    pub fn read(property: &str, _: &mut Fields) -> Option<Self> {
        match property {
            "sortOrder" => Some(Self::SortOrder),
            "name" => Some(Self::Name),
            _ => None,
        }
    }
}

/// Arguments propres à `Mailbox/query` (§2.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MailboxTree {
    /// Trier par arbre : un parent avant ses enfants.
    pub sort: bool,
    /// Écarter un dossier dont un ancêtre ne passe pas le filtre.
    pub filter: bool,
}

impl MailboxTree {
    /// Lit `sortAsTree` et `filterAsTree`.
    pub fn read(fields: &mut Fields) -> Self {
        Self {
            sort: fields.value("sortAsTree").unwrap_or(false),
            filter: fields.value("filterAsTree").unwrap_or(false),
        }
    }
}

/// Lit `onDestroyRemoveEmails`, argument propre à `Mailbox/set` (§2.5).
pub fn on_destroy_remove_emails(fields: &mut Fields) -> bool {
    fields.value("onDestroyRemoveEmails").unwrap_or(false)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::jmap::core::fields::FromJson;
    use crate::jmap::core::method::{project, select_properties};
    use crate::jmap::core::patch::PatchObject;
    use serde_json::{json, Value};

    fn fields(value: Value) -> Fields {
        Fields::from_json(value).unwrap()
    }

    fn inbox() -> Mailbox {
        Mailbox {
            id: Id::new("MB23cfa8094c0f41e6").unwrap(),
            name: "Inbox".into(),
            parent_id: None,
            role: Some("inbox".into()),
            sort_order: 10,
            total_emails: 16307,
            unread_emails: 13905,
            total_threads: 5833,
            unread_threads: 5128,
            my_rights: MailboxRights {
                may_read_items: true,
                may_add_items: true,
                may_remove_items: true,
                may_set_seen: true,
                may_set_keywords: true,
                may_create_child: true,
                may_rename: false,
                may_delete: false,
                may_submit: true,
            },
            is_subscribed: true,
        }
    }

    #[test]
    fn ecrit_le_dossier_de_la_rfc() {
        // RFC 8621 §2.6
        assert_eq!(
            serde_json::to_value(inbox()).unwrap(),
            json!({
                "id": "MB23cfa8094c0f41e6",
                "name": "Inbox",
                "parentId": null,
                "role": "inbox",
                "sortOrder": 10,
                "totalEmails": 16307,
                "unreadEmails": 13905,
                "totalThreads": 5833,
                "unreadThreads": 5128,
                "myRights": {
                    "mayAddItems": true, "mayRename": false, "maySubmit": true,
                    "mayDelete": false, "maySetKeywords": true, "mayRemoveItems": true,
                    "mayCreateChild": true, "maySetSeen": true, "mayReadItems": true
                },
                "isSubscribed": true
            })
        );
        let counts = Mailbox::COUNT_PROPERTIES.map(str::to_owned);
        let chosen = select_properties(Some(&counts), &Mailbox::PROPERTIES).unwrap();
        assert_eq!(
            project(&inbox(), &chosen).unwrap(),
            json!({
                "id": "MB23cfa8094c0f41e6", "totalEmails": 16307, "unreadEmails": 13905,
                "totalThreads": 5833, "unreadThreads": 5128
            })
        );
        assert!(!format!("{:?}", inbox()).contains("Inbox"));
    }

    #[test]
    fn modifie_par_patch() {
        let current = serde_json::to_value(inbox()).unwrap();
        let update = |patch: Value| {
            let patch = PatchObject::parse(patch.as_object().unwrap().clone())?;
            let changed = patch.changes(current.as_object().unwrap(), &Mailbox::FIXED)?;
            MailboxUpdate::read(Fields::new(changed))
        };
        // RFC 8621 §2.6
        let renamed = update(json!({"name": "Maybe important mail"})).unwrap();
        assert_eq!(renamed.name.as_deref(), Some("Maybe important mail"));
        assert_eq!(renamed.parent_id, None);
        let moved = update(json!({"parentId": "#k1", "role": null, "sortOrder": null})).unwrap();
        assert_eq!(moved.parent_id, Some(IdRef::new("#k1")));
        assert_eq!(moved.role, Some(None));
        assert_eq!(moved.sort_order, Some(0));
        // Une propriété fixe renvoyée telle quelle est admise
        assert_eq!(update(json!({"totalEmails": 16307})).unwrap().name, None);
        for bad in [
            json!({"totalEmails": 1}),
            json!({"myRights/mayDelete": true}),
            json!({"name": null}),
            json!({"couleur": "bleu"}),
        ] {
            assert_eq!(
                update(bad.clone()).unwrap_err().kind(),
                SetError::INVALID_PROPERTIES,
                "{bad}"
            );
        }
    }

    #[test]
    fn cree_avec_les_valeurs_par_defaut() {
        let created = MailboxCreate::read(fields(json!({"name": "Projets"}))).unwrap();
        assert!(created.is_subscribed);
        assert_eq!((created.sort_order, created.parent_id), (0, None));
        assert!(MailboxCreate::read(fields(json!({"parentId": null}))).is_err());
        assert!(MailboxCreate::read(fields(json!({"name": "a", "totalEmails": 0}))).is_err());
    }

    #[test]
    fn filtre_les_dossiers() {
        let matches = |condition: Value| {
            MailboxCondition::read(fields(condition))
                .unwrap()
                .matches(&inbox())
        };
        for (condition, expected) in [
            (json!({}), true),
            (json!({"parentId": null, "role": "inbox"}), true),
            (json!({"parentId": "x"}), false),
            (json!({"role": null}), false),
            (json!({"hasAnyRole": false}), false),
            (json!({"name": "BOX", "isSubscribed": true}), true),
        ] {
            assert_eq!(matches(condition.clone()), expected, "{condition}");
        }
        assert!(MailboxCondition::read(fields(json!({"sortOrder": 1}))).is_err());
    }
}
