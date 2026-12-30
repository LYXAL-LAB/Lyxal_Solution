// SPDX-License-Identifier: AGPL-3.0-only

//! Messages et fils (`fn::mail_message_*`, `fn::mail_thread_get`).

// `Value` : nommé par le code dérivé des types aplatis (`flatten`) et étiquetés (`tag`)
use lyxal_surreal::{SurrealValue, Value};

use super::reception::Reception;
use super::types::{MailDatetime, MailRecordId, MailValue};

/// Adresse d'une enveloppe : adresse seule, ou membre d'un groupe nommé (`group`) ; un groupe
/// vide n'a que son nom.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct EnvelopeAddress {
    /// Nom affiché.
    pub name: Option<String>,
    /// Adresse.
    pub address: Option<String>,
    /// Groupe (RFC 5322 §3.4).
    pub group: Option<String>,
}

/// Enveloppe d'un message (IMAP `ENVELOPE`, JMAP), en clair en base (décision M8).
#[derive(Debug, Clone, Default, PartialEq, SurrealValue)]
pub struct MessageEnvelope {
    /// Date de l'en-tête `Date`.
    pub date: Option<MailDatetime>,
    /// Sujet décodé.
    pub subject: Option<String>,
    /// `Message-ID`, sans chevrons.
    pub message_id: Option<String>,
    /// `In-Reply-To`, sans chevrons.
    pub in_reply_to: Option<Vec<String>>,
    /// `References`, sans chevrons, du plus ancien au plus récent.
    pub references: Option<Vec<String>>,
    /// `From`.
    pub from: Option<Vec<EnvelopeAddress>>,
    /// `Sender`.
    pub sender: Option<Vec<EnvelopeAddress>>,
    /// `Reply-To`.
    pub reply_to: Option<Vec<EnvelopeAddress>>,
    /// `To`.
    pub to: Option<Vec<EnvelopeAddress>>,
    /// `Cc`.
    pub cc: Option<Vec<EnvelopeAddress>>,
    /// `Bcc`.
    pub bcc: Option<Vec<EnvelopeAddress>>,
}

/// Clés de tri d'un message (`SORT`, RFC 5256 §3 et RFC 5957 ; plan du lot 9, §5.2), calculées
/// par `lyxal_mail_proto` ; absentes, triées comme la chaîne vide.
#[derive(Debug, Clone, Default, PartialEq, Eq, SurrealValue)]
pub struct SortKeyFields {
    /// `FROM` : partie locale de la première adresse de `From`, minuscules ASCII.
    pub sort_from: Option<String>,
    /// `TO` : partie locale de la première adresse de `To`.
    pub sort_to: Option<String>,
    /// `CC` : partie locale de la première adresse de `Cc`.
    pub sort_cc: Option<String>,
    /// `DISPLAYFROM` : nom affiché de la première adresse de `From`, sinon l'adresse.
    pub sort_display_from: Option<String>,
    /// `DISPLAYTO` : nom affiché de la première adresse de `To`, sinon l'adresse.
    pub sort_display_to: Option<String>,
}

/// Clés de `SORT` d'un message (projection `sort` de `fn::mail_message_keys`).
#[derive(Debug, Clone, PartialEq, SurrealValue)]
pub struct MessageSortRow {
    /// UID.
    pub uid: i64,
    /// Date interne (`ARRIVAL`).
    pub received_at: MailDatetime,
    /// Date de `Date` (`DATE`, date interne à défaut).
    pub sent_at: Option<MailDatetime>,
    /// Taille (`SIZE`).
    pub size: i64,
    /// Sujet de base, 256 caractères au plus (`SUBJECT`).
    pub base_subject: Option<String>,
    /// Clés des adresses.
    #[surreal(flatten)]
    pub keys: SortKeyFields,
}

/// Résultat de `fn::mail_message_keys` en projection `sort`.
#[derive(Debug, Clone, PartialEq, SurrealValue)]
pub struct MessageSortPage {
    /// Clés des messages, par UID croissant.
    pub items: Vec<MessageSortRow>,
    /// Page suivante (`uid_min`), absente à la fin.
    pub next: Option<MessagePageNext>,
}

/// Clés de `THREAD` d'un message (projection `thread` de `fn::mail_message_keys`).
#[derive(Debug, Clone, PartialEq, SurrealValue)]
pub struct MessageThreadRow {
    /// UID.
    pub uid: i64,
    /// Date interne (date d'envoi à défaut de `Date`).
    pub received_at: MailDatetime,
    /// Date de `Date`.
    pub sent_at: Option<MailDatetime>,
    /// `Message-ID`, sans chevrons.
    pub message_id: Option<String>,
    /// Premier identifiant de `In-Reply-To`.
    pub in_reply_to: Option<String>,
    /// Les 50 dernières `References`, du plus ancien au plus récent.
    pub references: Vec<String>,
    /// Sujet de base, 256 caractères au plus.
    pub base_subject: Option<String>,
    /// Le sujet portait une marque de réponse ou de transfert.
    pub subject_reply: bool,
}

/// Résultat de `fn::mail_message_keys` en projection `thread`.
#[derive(Debug, Clone, PartialEq, SurrealValue)]
pub struct MessageThreadPage {
    /// Clés des messages, par UID croissant.
    pub items: Vec<MessageThreadRow>,
    /// Page suivante (`uid_min`), absente à la fin.
    pub next: Option<MessagePageNext>,
}

/// Message d'un dossier.
#[derive(Debug, Clone, SurrealValue)]
pub struct Message {
    /// Fiche (`mail_message:⟨<clé du dossier>_<10^10 + UID>⟩`).
    pub id: MailRecordId,
    /// Organisation.
    pub tenant: MailRecordId,
    /// Compte.
    pub account: MailRecordId,
    /// Dossier.
    pub mailbox: MailRecordId,
    /// Contenu.
    pub content: MailRecordId,
    /// Protection du contenu (`platform` ; `openpgp`, `client` réservés).
    pub protection: String,
    /// Origine de la fiche : `delivery` (remise SMTP), `append`, `copy`, `move`, `import`.
    pub origin: String,
    /// Résultats des contrôles à la réception (message d'origine `delivery` seulement).
    pub reception: Option<Reception>,
    /// Empreinte de la clé de l'utilisateur (niveaux B et C ; rendue par `fn::mail_message_get`).
    pub key_fingerprint: Option<String>,
    /// Identifiant JMAP (`Email.id`), gardé par un déplacement.
    pub email_id: String,
    /// UID dans le dossier.
    pub uid: i64,
    /// `MODSEQ`.
    pub modseq: i64,
    /// Numéro de modification de l'inscription.
    pub create_modseq: i64,
    /// Numéro de modification depuis lequel JMAP voit le message ; absent s'il est `\Deleted`.
    pub visible_modseq: Option<i64>,
    /// Fil (UUID v7), immuable.
    pub thread: String,
    /// Réponse inscrite sans ancêtre trouvé.
    pub thread_orphan: bool,
    /// Date interne.
    pub received_at: MailDatetime,
    /// Date de l'en-tête `Date`.
    pub sent_at: Option<MailDatetime>,
    /// Décalage horaire de l'en-tête `Date`, en minutes.
    pub sent_offset: Option<i64>,
    /// Taille en clair, en octets.
    pub size: i64,
    /// `\Seen`.
    pub seen: bool,
    /// `\Answered`.
    pub answered: bool,
    /// `\Flagged`.
    pub flagged: bool,
    /// `\Deleted`.
    pub deleted: bool,
    /// `\Draft`.
    pub draft: bool,
    /// Mots-clés, en minuscules, triés.
    pub keywords: Vec<String>,
    /// `Message-ID`, sans chevrons.
    pub message_id: Option<String>,
    /// Sujet de base (RFC 5256 §2.1).
    pub base_subject: Option<String>,
    /// Le sujet portait une marque de réponse ou de transfert.
    pub subject_reply: bool,
    /// Clés de tri (`SORT`).
    #[surreal(flatten)]
    pub sort: SortKeyFields,
    /// Le message porte au moins une pièce jointe.
    pub has_attachment: bool,
    /// Enveloppe (absente d'une page `summary`).
    pub envelope: Option<MessageEnvelope>,
    /// Structure MIME (absente d'une page `summary`).
    pub structure: Option<MailValue>,
    /// Création.
    pub created_at: MailDatetime,
    /// Dernière modification.
    pub updated_at: MailDatetime,
}

/// Paramètres de `fn::mail_message_create`.
#[derive(Debug, Clone, SurrealValue)]
pub struct MessageCreateParams {
    /// Contenu stocké, jamais inscrit (`mail_content:<clé>`).
    pub content: String,
    /// Dossier (`mail_mailbox:<clé>`).
    pub mailbox: String,
    /// Date interne.
    pub received_at: MailDatetime,
    /// Date de l'en-tête `Date`.
    pub sent_at: Option<MailDatetime>,
    /// Décalage horaire de l'en-tête `Date`, en minutes (gardé avec `sent_at` seulement).
    pub sent_offset: Option<i64>,
    /// `\Seen`.
    pub seen: bool,
    /// `\Answered`.
    pub answered: bool,
    /// `\Flagged`.
    pub flagged: bool,
    /// `\Deleted`.
    pub deleted: bool,
    /// `\Draft`.
    pub draft: bool,
    /// Mots-clés.
    pub keywords: Vec<String>,
    /// `Message-ID`, sans chevrons.
    pub message_id: Option<String>,
    /// `In-Reply-To`, sans chevrons.
    pub in_reply_to: Vec<String>,
    /// `References`, sans chevrons.
    pub references: Vec<String>,
    /// Sujet de base.
    pub base_subject: Option<String>,
    /// Le sujet porte une marque de réponse ou de transfert.
    pub subject_reply: bool,
    /// Clés de tri (`SORT`).
    #[surreal(flatten)]
    pub sort: SortKeyFields,
    /// Avis de non-remise : pas de rapprochement de fil par le sujet.
    pub is_report: bool,
    /// Enveloppe.
    pub envelope: Option<MessageEnvelope>,
    /// Structure MIME.
    pub structure: Option<MailValue>,
    /// Le message porte au moins une pièce jointe.
    pub has_attachment: bool,
}

/// Paramètres de `fn::mail_message_get` et `fn::mail_content_open`.
#[derive(Debug, Clone, SurrealValue)]
pub struct MessageRefParams {
    /// Message (`mail_message:<clé>`).
    pub message: String,
}

/// Curseur d'une page par date : date interne et identifiant du dernier message rendu.
#[derive(Debug, Clone, PartialEq, SurrealValue)]
pub struct MessageCursor {
    /// Date interne.
    pub received_at: MailDatetime,
    /// Message (`mail_message:<clé>`).
    pub id: String,
}

/// Paramètres de `fn::mail_message_list` : par date décroissante (`before`), par plage d'UID
/// (`uid_min`, `uid_max`), ou par liste d'UID (`uids`) ; une sélection au plus.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct MessageListParams {
    /// Dossier (`mail_mailbox:<clé>`).
    pub mailbox: String,
    /// Curseur d'une page par date (projections `summary` et `full`).
    pub before: Option<MessageCursor>,
    /// Premier UID d'une page par UID.
    pub uid_min: Option<i64>,
    /// Dernier UID d'une page par UID.
    pub uid_max: Option<i64>,
    /// UID épars (1 à 1 000) : ceux qui existent, par UID croissant, absents ignorés.
    pub uids: Option<Vec<i64>>,
    /// Messages au plus (50 par défaut ; 50 000 pour `uid`, 5 000 pour `flags`, 1 000 sinon).
    pub limit: Option<i64>,
    /// Projection : `uid` ([`MailStore::message_list_uids`](crate::MailStore::message_list_uids)),
    /// `flags` ([`MailStore::message_list_flags`](crate::MailStore::message_list_flags)),
    /// `summary` (sans enveloppe ni structure, par défaut) ou `full`.
    pub fields: Option<String>,
}

/// Paramètres de `fn::mail_message_keys` : clés de `SORT`, de `THREAD` ou tailles de POP3, par
/// plage d'UID (`uid_min`, `uid_max`, `limit`) ou par liste d'UID (`uids`) ; une sélection au
/// plus.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct MessageKeysParams {
    /// Dossier (`mail_mailbox:<clé>`), contrôlé au nom du titulaire ([`crate::MailboxGrant`]).
    pub mailbox: String,
    /// Compte du dossier (`mail_account:<clé>`, rendu par le contrôle).
    pub account: String,
    /// Premier UID de la plage (1 par défaut).
    pub uid_min: Option<i64>,
    /// Dernier UID de la plage (le dernier du dossier par défaut).
    pub uid_max: Option<i64>,
    /// UID épars (1 à 5 000) : ceux qui existent, par UID croissant, absents ignorés.
    pub uids: Option<Vec<i64>>,
    /// Messages au plus d'une plage (50 000 pour `size`, 5 000 pour `sort` et `thread`, ce
    /// maximum par défaut).
    pub limit: Option<i64>,
    /// Projection : `size` ([`MailStore::message_keys_sizes`](crate::MailStore::message_keys_sizes)),
    /// `sort` ([`MailStore::message_keys_sort`](crate::MailStore::message_keys_sort)) ou `thread`
    /// ([`MailStore::message_keys_thread`](crate::MailStore::message_keys_thread)) ; posée par
    /// ces wrappers.
    pub fields: Option<String>,
}

/// Page suivante d'une liste de messages.
#[derive(Debug, Clone, PartialEq, SurrealValue)]
pub struct MessagePageNext {
    /// Curseur d'une page par date.
    pub before: Option<MessageCursor>,
    /// Premier UID de la page suivante par UID.
    pub uid_min: Option<i64>,
}

/// Résultat de `fn::mail_message_list` (projections `summary` et `full`).
#[derive(Debug, Clone, SurrealValue)]
pub struct MessagePage {
    /// Messages.
    pub items: Vec<Message>,
    /// Page suivante, absente à la fin.
    pub next: Option<MessagePageNext>,
}

/// Résultat de `fn::mail_message_list` en projection `uid` : UID seuls, croissants (`SELECT`
/// d'IMAP).
#[derive(Debug, Clone, PartialEq, SurrealValue)]
pub struct MessageUidPage {
    /// UID.
    pub items: Vec<i64>,
    /// Page suivante (`uid_min`), absente à la fin.
    pub next: Option<MessagePageNext>,
}

/// UID et taille d'un message (projection `size` de `fn::mail_message_keys`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct MessageSizeRow {
    /// UID.
    pub uid: i64,
    /// Taille rangée du message brut, en octets.
    pub size: i64,
}

/// Résultat de `fn::mail_message_keys` en projection `size` : UID et tailles, par UID
/// croissant (photographie de la boîte de POP3).
#[derive(Debug, Clone, PartialEq, SurrealValue)]
pub struct MessageSizePage {
    /// UID et tailles.
    pub items: Vec<MessageSizeRow>,
    /// Page suivante (`uid_min`), absente à la fin.
    pub next: Option<MessagePageNext>,
}

/// Drapeaux et mots-clés d'un message (projection `flags`, état après un changement).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct MessageFlagsRow {
    /// Message.
    pub id: MailRecordId,
    /// UID.
    pub uid: i64,
    /// `MODSEQ`.
    pub modseq: i64,
    /// `\Seen`.
    pub seen: bool,
    /// `\Answered`.
    pub answered: bool,
    /// `\Flagged`.
    pub flagged: bool,
    /// `\Deleted`.
    pub deleted: bool,
    /// `\Draft`.
    pub draft: bool,
    /// Mots-clés, en minuscules, triés.
    pub keywords: Vec<String>,
}

/// Résultat de `fn::mail_message_list` en projection `flags`.
#[derive(Debug, Clone, SurrealValue)]
pub struct MessageFlagsPage {
    /// Drapeaux des messages, par UID croissant.
    pub items: Vec<MessageFlagsRow>,
    /// Page suivante (`uid_min`), absente à la fin.
    pub next: Option<MessagePageNext>,
}

/// Paramètres de `fn::mail_message_changes` : changements d'un compte ou d'un dossier.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct MessageChangesParams {
    /// Compte (`mail_account:<clé>`).
    pub account: Option<String>,
    /// Dossier (`mail_mailbox:<clé>`).
    pub mailbox: Option<String>,
    /// Numéro de modification de départ.
    pub since: i64,
    /// Changements au plus (1 000 par défaut, 5 000 au plus).
    pub limit: Option<i64>,
}

/// Message créé ou modifié depuis un numéro de modification.
#[derive(Debug, Clone, SurrealValue)]
pub struct ChangedMessage {
    /// Message.
    pub id: MailRecordId,
    /// Dossier.
    pub mailbox: MailRecordId,
    /// UID.
    pub uid: i64,
    /// `MODSEQ`.
    pub modseq: i64,
    /// `\Seen`.
    pub seen: bool,
    /// `\Answered`.
    pub answered: bool,
    /// `\Flagged`.
    pub flagged: bool,
    /// `\Deleted`.
    pub deleted: bool,
    /// `\Draft`.
    pub draft: bool,
    /// Mots-clés.
    pub keywords: Vec<String>,
}

/// Effacement depuis un numéro de modification (pierre tombale).
#[derive(Debug, Clone, SurrealValue)]
pub struct RemovedEntry {
    /// `message` ou `mailbox`.
    pub kind: String,
    /// Dossier (clé en texte : il peut avoir disparu).
    pub mailbox: String,
    /// UID du message effacé.
    pub uid: Option<i64>,
    /// Objet détruit.
    pub object: String,
    /// Numéro de modification de l'effacement.
    pub modseq: i64,
}

/// Résultat de `fn::mail_message_changes`.
#[derive(Debug, Clone, SurrealValue)]
pub struct MessageChanges {
    /// Messages créés ou modifiés.
    pub changed: Vec<ChangedMessage>,
    /// Effacements.
    pub removed: Vec<RemovedEntry>,
    /// Numéro jusqu'auquel la réponse est complète (`since` de l'appel suivant).
    pub highest_modseq: i64,
    /// D'autres changements suivent.
    pub more: bool,
}

/// Messages visés par une écriture : identifiants de fiches (forme de JMAP), ou UID d'un dossier
/// (forme d'IMAP, décision I32 : la clé d'une fiche reste calculée par la base).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
#[surreal(untagged)]
pub enum MessageTarget {
    /// Identifiants (`mail_message:<clé>`), 1 à 500, d'un même compte ; tous exigés.
    Messages {
        /// Messages.
        messages: Vec<String>,
    },
    /// UID (1 à 500) d'un dossier (`mail_mailbox:<clé>`) ; UID absents ignorés.
    Uids {
        /// Dossier.
        mailbox: String,
        /// UID.
        uids: Vec<i64>,
    },
}

impl Default for MessageTarget {
    fn default() -> Self {
        Self::Messages {
            messages: Vec::new(),
        }
    }
}

/// Paramètres de `fn::mail_message_flags_set` (`add`, `remove` ou `replace`).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct FlagsSetParams {
    /// Messages visés (`messages`, ou `mailbox` et `uids`).
    #[surreal(flatten)]
    pub selection: MessageTarget,
    /// Drapeaux et mots-clés ajoutés (`$seen`, `$answered`, `$flagged`, `$deleted`, `$draft`, libres).
    pub add: Option<Vec<String>>,
    /// Drapeaux et mots-clés retirés.
    pub remove: Option<Vec<String>>,
    /// Drapeaux et mots-clés remplaçant les actuels.
    pub replace: Option<Vec<String>>,
    /// `CONDSTORE` : seuls les messages inchangés depuis ce numéro sont modifiés.
    pub unchanged_since: Option<i64>,
}

/// Message modifié ou effacé : identifiant, UID et numéro de modification.
#[derive(Debug, Clone, SurrealValue)]
pub struct MessageVersion {
    /// Message.
    pub id: MailRecordId,
    /// UID.
    pub uid: i64,
    /// Numéro de modification.
    pub modseq: i64,
}

/// Résultat de `fn::mail_message_flags_set` : état après l'appel (réponse `FETCH` sans
/// relecture).
#[derive(Debug, Clone, SurrealValue)]
pub struct FlagsSetResult {
    /// Messages modifiés (numéro de modification de l'appel).
    pub updated: Vec<MessageFlagsRow>,
    /// Messages visés déjà dans l'état demandé, non réécrits.
    pub unchanged: Vec<MessageFlagsRow>,
    /// Messages modifiés depuis `unchanged_since`, laissés tels quels (`MODIFIED`).
    pub conflicts: Vec<MessageVersion>,
}

/// Paramètres de `fn::mail_message_move` et `fn::mail_message_copy`.
#[derive(Debug, Clone, SurrealValue)]
pub struct TransferParams {
    /// Messages visés (`messages`, ou `mailbox` source et `uids`).
    #[surreal(flatten)]
    pub selection: MessageTarget,
    /// Dossier cible (`mail_mailbox:<clé>`).
    pub target: String,
}

/// Message déplacé.
#[derive(Debug, Clone, SurrealValue)]
pub struct MovedMessage {
    /// Nouvelle fiche, dans le dossier cible.
    pub id: MailRecordId,
    /// Ancienne fiche, retirée.
    pub from: MailRecordId,
    /// Ancien UID.
    pub from_uid: i64,
    /// Nouvel UID.
    pub uid: i64,
    /// Numéro de modification du déplacement.
    pub modseq: i64,
}

/// Résultat de `fn::mail_message_move`.
#[derive(Debug, Clone, SurrealValue)]
pub struct MoveResult {
    /// Messages déplacés.
    pub moved: Vec<MovedMessage>,
    /// `UIDVALIDITY` du dossier cible (`COPYUID`).
    pub uid_validity: i64,
}

/// Message copié.
#[derive(Debug, Clone, SurrealValue)]
pub struct CopiedMessage {
    /// Message source.
    pub source: MailRecordId,
    /// UID du message source.
    pub source_uid: i64,
    /// Copie.
    pub id: MailRecordId,
    /// UID de la copie.
    pub uid: i64,
}

/// Résultat de `fn::mail_message_copy`.
#[derive(Debug, Clone, SurrealValue)]
pub struct CopyResult {
    /// Copies.
    pub copied: Vec<CopiedMessage>,
    /// `UIDVALIDITY` du dossier cible (`COPYUID`).
    pub uid_validity: i64,
}

/// Paramètres de `fn::mail_message_expunge` : une sélection au plus (`messages`, `uids` ou
/// `all`) ; sans sélection, les messages `\Deleted` du dossier, 500 par appel.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct ExpungeParams {
    /// Dossier (`mail_mailbox:<clé>`).
    pub mailbox: String,
    /// Messages à effacer, `\Deleted` ou non (1 à 500).
    pub messages: Option<Vec<String>>,
    /// UID (1 à 500) : les `\Deleted` parmi eux (`UID EXPUNGE`), absents ignorés.
    pub uids: Option<Vec<i64>>,
    /// Tous les messages du dossier, 500 par appel (vidage avant suppression).
    pub all: Option<bool>,
}

/// Résultat de `fn::mail_message_expunge`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ExpungeResult {
    /// Messages effacés.
    pub expunged: Vec<MessageVersion>,
    /// D'autres messages à effacer restent (appel suivant).
    pub more: bool,
}

/// Drapeau système d'un critère de recherche.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum SystemFlag {
    /// `\Seen`.
    Seen,
    /// `\Answered`.
    Answered,
    /// `\Flagged`.
    Flagged,
    /// `\Deleted`.
    Deleted,
    /// `\Draft`.
    Draft,
}

/// Champ de l'enveloppe d'un critère de recherche.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "kebab-case")]
pub enum SearchHeader {
    /// `From`.
    From,
    /// `To`.
    To,
    /// `Cc`.
    Cc,
    /// `Bcc`.
    Bcc,
    /// `Subject`.
    Subject,
    /// `Message-ID`.
    MessageId,
    /// `In-Reply-To`.
    InReplyTo,
    /// `References`.
    References,
}

/// Intervalle d'UID d'un critère de recherche (bornes comprises).
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct UidRange {
    /// Premier UID.
    pub min: i64,
    /// Dernier UID.
    pub max: i64,
}

/// Nœud d'un programme de critères de recherche, en notation postfixe (chaque opérateur après
/// ses opérandes) : l'arbre de la commande `SEARCH` aplati par la session (`fn::mail_search_*`).
#[derive(Debug, Clone, PartialEq, SurrealValue)]
#[surreal(tag = "op", rename_all = "snake_case")]
pub enum SearchNode {
    /// Tous les messages (`ALL`).
    All,
    /// UID dans l'un des intervalles (1 à 1 000).
    Uid {
        /// Intervalles.
        ranges: Vec<UidRange>,
    },
    /// Drapeau système posé (`SEEN`… ; `UNSEEN`… : suivi de [`SearchNode::Not`]).
    Flag {
        /// Drapeau.
        name: SystemFlag,
    },
    /// Mot-clé posé (`KEYWORD`), sans casse.
    Keyword {
        /// Mot-clé.
        value: String,
    },
    /// Taille en clair plus grande (`LARGER`).
    Larger {
        /// Octets.
        value: i64,
    },
    /// Taille en clair plus petite (`SMALLER`).
    Smaller {
        /// Octets.
        value: i64,
    },
    /// Date interne antérieure (`BEFORE`, `OLDER`).
    ReceivedBefore {
        /// Borne exclue.
        value: MailDatetime,
    },
    /// Date interne au moins égale (`SINCE`, `YOUNGER` ; `ON` : avec `ReceivedBefore`).
    ReceivedSince {
        /// Borne comprise.
        value: MailDatetime,
    },
    /// Date de l'en-tête `Date` antérieure (`SENTBEFORE`).
    SentBefore {
        /// Borne exclue.
        value: MailDatetime,
    },
    /// Date de l'en-tête `Date` au moins égale (`SENTSINCE`).
    SentSince {
        /// Borne comprise.
        value: MailDatetime,
    },
    /// Numéro de modification au moins égal (`MODSEQ`).
    Modseq {
        /// Numéro.
        value: i64,
    },
    /// Identifiant JMAP (`EMAILID`).
    EmailId {
        /// Identifiant.
        value: String,
    },
    /// Fil (`THREADID`).
    ThreadId {
        /// Fil.
        value: String,
    },
    /// Sous-chaîne d'un champ de l'enveloppe, sans casse (`FROM`, `TO`, `CC`, `BCC`, `SUBJECT`,
    /// `HEADER Message-ID`, `In-Reply-To`, `References`).
    Header {
        /// Champ.
        field: SearchHeader,
        /// Texte cherché (vide : présence du champ).
        value: String,
    },
    /// Message dans ce dossier (compte entier : `fn::mail_email_query`).
    Mailbox {
        /// Clé du dossier.
        value: String,
    },
    /// Message dans un dossier hors de cette liste (compte entier).
    MailboxOther {
        /// Clés des dossiers (1 à 500).
        values: Vec<String>,
    },
    /// Message avec une pièce jointe (compte entier).
    Attachment,
    /// Mot-clé d'un message du fil au moins (compte entier ; `$seen`, `$answered`, `$flagged` et
    /// `$draft` : drapeaux).
    ThreadSome {
        /// Mot-clé.
        value: String,
    },
    /// Mot-clé de tous les messages du fil (compte entier ; comme [`Self::ThreadSome`]).
    ThreadAll {
        /// Mot-clé.
        value: String,
    },
    /// Critère de texte servi par l'index plein texte : ensemble `set` du paramètre `texts`.
    Text {
        /// Rang de l'ensemble (0 à 31).
        set: i64,
    },
    /// Négation de l'opérande précédent (`NOT`).
    Not,
    /// Conjonction des `count` opérandes précédents.
    And {
        /// Opérandes (2 à 1 000).
        count: i64,
    },
    /// Disjonction des `count` opérandes précédents (`OR`).
    Or {
        /// Opérandes (2 à 1 000).
        count: i64,
    },
}

/// Paramètres de `fn::mail_message_search` : une fenêtre du dossier par appel.
#[derive(Debug, Clone, SurrealValue)]
pub struct MessageSearchParams {
    /// Dossier (`mail_mailbox:<clé>`).
    pub mailbox: String,
    /// Programme de critères (1 000 nœuds, 64 niveaux de pile, 16 Kio au plus).
    pub criteria: Vec<SearchNode>,
    /// Premier UID parcouru.
    pub uid_min: Option<i64>,
    /// Dernier UID parcouru.
    pub uid_max: Option<i64>,
    /// Messages parcourus au plus (5 000 par défaut, de 1 000 à 50 000).
    pub limit: Option<i64>,
    /// Ensembles des feuilles [`SearchNode::Text`] (exigés avec elles), gardés par la session.
    pub texts: Option<super::search::SearchTexts>,
}

/// Résultat de `fn::mail_message_search`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct MessageSearchPage {
    /// UID qui satisfont les critères, croissants.
    pub uids: Vec<i64>,
    /// Messages parcourus.
    pub scanned: i64,
    /// `uid_min` de l'appel suivant (absent : fenêtre jusqu'à `uid_max` parcourue).
    pub next_uid: Option<i64>,
    /// UID de `uids` dont le contenu n'est pas encore indexé (critères de texte de l'index plein
    /// texte) : ils ne satisfont les critères que peut-être, la session les vérifie. Vide sans
    /// critère de texte.
    pub unindexed: Vec<i64>,
}

/// Paramètres de `fn::mail_thread_get`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct ThreadGetParams {
    /// Compte (absent : celui de la session).
    pub account: Option<String>,
    /// Fils (UUID v7), 500 au plus, sans doublon ; absent : tous.
    pub threads: Option<Vec<String>>,
    /// Messages rendus au plus, tous fils ensemble.
    pub max_emails: i64,
}

/// Fil : ses messages visibles.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct Thread {
    /// Fil.
    pub id: String,
    /// Messages (`email_id`), par date de réception.
    pub emails: Vec<String>,
}

/// Résultat de `fn::mail_thread_get`.
#[derive(Debug, Clone, SurrealValue)]
pub struct Threads {
    /// Fils, dans l'ordre demandé.
    pub threads: Vec<Thread>,
    /// Fils inconnus, sans message visible ou d'un autre compte, sans distinction.
    pub missing: Vec<String>,
    /// Vrai, sans aucun fil : le compte en a plus de 500 et aucun n'est nommé, ou ils ont plus de
    /// `max_emails` messages.
    pub more: bool,
    /// Messages de tous les fils demandés ; 0 si le compte a trop de fils.
    pub total: i64,
    /// État (`Thread`), lu avec eux.
    pub state: i64,
}
