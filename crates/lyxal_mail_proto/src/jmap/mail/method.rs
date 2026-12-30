// SPDX-License-Identifier: AGPL-3.0-only

//! Méthodes du courrier servies (plan du lot 12, §5) et capacités qui les ouvrent.

use std::collections::BTreeMap;

use serde::Serialize;

/// Capacité du courrier (RFC 8621 §1.3.1).
pub const MAIL: &str = "urn:ietf:params:jmap:mail";
/// Capacité de l'envoi (RFC 8621 §1.3.2).
pub const SUBMISSION: &str = "urn:ietf:params:jmap:submission";
/// Capacité de la réponse d'absence (RFC 8621 §1.3.3).
pub const VACATION_RESPONSE: &str = "urn:ietf:params:jmap:vacationresponse";
/// Capacité des scripts Sieve (RFC 9661 §1.2.1).
pub const SIEVE: &str = "urn:ietf:params:jmap:sieve";
/// Capacité des quotas (RFC 9425 §2).
pub const QUOTA: &str = "urn:ietf:params:jmap:quota";

/// Types de données dont l'état est notifié. `EmailDelivery` ne change qu'à l'arrivée d'un
/// message (RFC 8621 §1.5).
pub const STATE_TYPES: [&str; 9] = [
    "Mailbox",
    "Thread",
    "Email",
    "EmailDelivery",
    "Identity",
    "EmailSubmission",
    "VacationResponse",
    "SieveScript",
    "Quota",
];

macro_rules! methods {
    ($($(#[$doc:meta])* $variant:ident = $name:literal, $capability:ident;)*) => {
        /// Méthode du courrier.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum MailMethod {
            $($(#[$doc])* $variant,)*
        }

        impl MailMethod {
            /// Toutes les méthodes servies.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

            /// Méthode de ce nom.
            pub fn parse(name: &str) -> Option<Self> {
                match name {
                    $($name => Some(Self::$variant),)*
                    _ => None,
                }
            }

            /// Nom de la méthode.
            pub fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)*
                }
            }

            /// Capacité que la requête doit citer dans `using`.
            pub fn capability(self) -> &'static str {
                match self {
                    $(Self::$variant => $capability,)*
                }
            }
        }
    };
}

methods! {
    /// `Mailbox/get`.
    MailboxGet = "Mailbox/get", MAIL;
    /// `Mailbox/changes`.
    MailboxChanges = "Mailbox/changes", MAIL;
    /// `Mailbox/query`.
    MailboxQuery = "Mailbox/query", MAIL;
    /// `Mailbox/queryChanges`.
    MailboxQueryChanges = "Mailbox/queryChanges", MAIL;
    /// `Mailbox/set`.
    MailboxSet = "Mailbox/set", MAIL;
    /// `Thread/get`.
    ThreadGet = "Thread/get", MAIL;
    /// `Thread/changes`.
    ThreadChanges = "Thread/changes", MAIL;
    /// `Email/get`.
    EmailGet = "Email/get", MAIL;
    /// `Email/changes`.
    EmailChanges = "Email/changes", MAIL;
    /// `Email/query`.
    EmailQuery = "Email/query", MAIL;
    /// `Email/queryChanges`.
    EmailQueryChanges = "Email/queryChanges", MAIL;
    /// `Email/set`.
    EmailSet = "Email/set", MAIL;
    /// `Email/copy`.
    EmailCopy = "Email/copy", MAIL;
    /// `Email/import`.
    EmailImport = "Email/import", MAIL;
    /// `Email/parse`.
    EmailParse = "Email/parse", MAIL;
    /// `SearchSnippet/get`.
    SearchSnippetGet = "SearchSnippet/get", MAIL;
    /// `Identity/get`.
    IdentityGet = "Identity/get", SUBMISSION;
    /// `Identity/changes`.
    IdentityChanges = "Identity/changes", SUBMISSION;
    /// `Identity/set`.
    IdentitySet = "Identity/set", SUBMISSION;
    /// `EmailSubmission/get`.
    EmailSubmissionGet = "EmailSubmission/get", SUBMISSION;
    /// `EmailSubmission/changes`.
    EmailSubmissionChanges = "EmailSubmission/changes", SUBMISSION;
    /// `EmailSubmission/query`.
    EmailSubmissionQuery = "EmailSubmission/query", SUBMISSION;
    /// `EmailSubmission/queryChanges`.
    EmailSubmissionQueryChanges = "EmailSubmission/queryChanges", SUBMISSION;
    /// `EmailSubmission/set`.
    EmailSubmissionSet = "EmailSubmission/set", SUBMISSION;
    /// `VacationResponse/get`.
    VacationResponseGet = "VacationResponse/get", VACATION_RESPONSE;
    /// `VacationResponse/set`.
    VacationResponseSet = "VacationResponse/set", VACATION_RESPONSE;
    /// `SieveScript/get`.
    SieveScriptGet = "SieveScript/get", SIEVE;
    /// `SieveScript/query`.
    SieveScriptQuery = "SieveScript/query", SIEVE;
    /// `SieveScript/set`.
    SieveScriptSet = "SieveScript/set", SIEVE;
    /// `SieveScript/validate`.
    SieveScriptValidate = "SieveScript/validate", SIEVE;
    /// `Quota/get`.
    QuotaGet = "Quota/get", QUOTA;
    /// `Quota/changes`.
    QuotaChanges = "Quota/changes", QUOTA;
    /// `Quota/query`.
    QuotaQuery = "Quota/query", QUOTA;
    /// `Quota/queryChanges`.
    QuotaQueryChanges = "Quota/queryChanges", QUOTA;
}

/// Limites d'un compte pour [`MAIL`] (`accountCapabilities`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MailCapability {
    /// Dossiers d'un même message au plus.
    pub max_mailboxes_per_email: Option<u64>,
    /// Niveaux de dossiers au plus.
    pub max_mailbox_depth: Option<u64>,
    /// Longueur d'un nom de dossier au plus, en octets.
    pub max_size_mailbox_name: u64,
    /// Pièces jointes d'un message au plus, en octets avant encodage.
    pub max_size_attachments_per_email: u64,
    /// Tris servis : [`super::search::EmailSort::PROPERTIES`].
    pub email_query_sort_options: Vec<&'static str>,
    /// La personne peut créer un dossier à la racine.
    pub may_create_top_level_mailbox: bool,
}

/// Limites d'un compte pour [`SUBMISSION`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmissionCapability {
    /// Départ différé de ce nombre de secondes au plus ; 0 s'il n'est pas servi.
    pub max_delayed_send: u64,
    /// Extensions SMTP utilisables dans une enveloppe, et leurs arguments.
    pub submission_extensions: BTreeMap<&'static str, Vec<String>>,
}

/// Capacité [`SIEVE`] du serveur.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SieveServerCapability {
    /// Nom et version de l'interprète.
    pub implementation: String,
}

/// Limites d'un compte pour [`SIEVE`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SieveCapability {
    /// Longueur d'un nom au plus : [`super::sieve::MAX_SCRIPT_NAME_BYTES`].
    pub max_size_script_name: u64,
    /// Taille d'un script au plus.
    pub max_size_script: Option<u64>,
    /// Nombre de scripts au plus.
    pub max_number_scripts: Option<u64>,
    /// Redirections par message au plus.
    pub max_number_redirects: Option<u64>,
    /// Extensions servies.
    pub sieve_extensions: Vec<String>,
    /// Moyens d'`enotify` ; `None` sans cette extension.
    pub notification_methods: Option<Vec<String>>,
    /// Listes d'`extlists` ; `None` sans cette extension.
    pub external_lists: Option<Vec<String>>,
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn relit_chaque_nom() {
        assert_eq!(MailMethod::ALL.len(), 34);
        for method in MailMethod::ALL {
            assert_eq!(MailMethod::parse(method.name()), Some(*method));
        }
        assert_eq!(MailMethod::parse("Email/lookup"), None);
        assert_eq!(MailMethod::parse("email/get"), None);
        assert_eq!(MailMethod::IdentityGet.capability(), SUBMISSION);
    }

    #[test]
    fn ecrit_les_capacites() {
        // RFC 9661 §1.2.2
        let sieve = SieveCapability {
            max_size_script_name: 512,
            max_size_script: Some(65536),
            max_number_scripts: Some(5),
            max_number_redirects: None,
            sieve_extensions: vec!["fileinto".into()],
            notification_methods: None,
            external_lists: None,
        };
        assert_eq!(
            serde_json::to_value(&sieve).unwrap(),
            json!({
                "maxSizeScriptName": 512, "maxSizeScript": 65536, "maxNumberScripts": 5,
                "maxNumberRedirects": null, "sieveExtensions": ["fileinto"],
                "notificationMethods": null, "externalLists": null
            })
        );
        let mail = MailCapability {
            max_mailboxes_per_email: Some(1),
            max_mailbox_depth: Some(10),
            max_size_mailbox_name: 490,
            max_size_attachments_per_email: 50_000_000,
            email_query_sort_options: vec!["receivedAt"],
            may_create_top_level_mailbox: true,
        };
        let submission = SubmissionCapability {
            max_delayed_send: 44_236_800,
            submission_extensions: BTreeMap::from([("FUTURERELEASE", vec![])]),
        };
        // RFC 8620 §2.1 pour les noms des membres
        assert_eq!(
            serde_json::to_value((&mail, &submission)).unwrap(),
            json!([
                {
                    "maxMailboxesPerEmail": 1, "maxMailboxDepth": 10, "maxSizeMailboxName": 490,
                    "maxSizeAttachmentsPerEmail": 50000000,
                    "emailQuerySortOptions": ["receivedAt"], "mayCreateTopLevelMailbox": true
                },
                {"maxDelayedSend": 44236800, "submissionExtensions": {"FUTURERELEASE": []}}
            ])
        );
    }
}
