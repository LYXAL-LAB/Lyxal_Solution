// SPDX-License-Identifier: AGPL-3.0-only

//! Réception (`fn::mail_recipient_resolve`, `fn::mail_delivery_*`) : résolution d'un
//! destinataire, remise groupée et idempotente dans un compte, résultats des contrôles d'un
//! message reçu.

// `Value` : nommé par le code dérivé des types aplatis (`flatten`)
use lyxal_surreal::{SurrealValue, Value};

use super::message::{MessageEnvelope, SortKeyFields};
use super::quarantine::QuarantineReason;
use super::types::{MailDatetime, MailRecordId, MailValue};
use crate::auth::{DkimResult, DmarcResult, IprevResult, SpfResult};

/// Paramètres de `fn::mail_recipient_resolve`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RecipientResolveParams {
    /// Adresse du destinataire (ASCII, domaine en forme ASCII), ou `postmaster` sans domaine.
    pub address: String,
}

/// Script Sieve actif d'un compte destinataire (lot 10) : la remise l'exécute, après avoir lu
/// son texte par `fn::mail_sieve_prepare` quand le cache du nœud n'a pas cette version.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct ActiveSieve {
    /// Script actif (`mail_sieve_script:<clé>`).
    pub script: MailRecordId,
    /// Version du texte.
    pub version: i64,
}

/// Compte qui reçoit un destinataire résolu.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct RecipientAccount {
    /// Compte actif.
    pub account: MailRecordId,
    /// Quota du compte atteint : une remise serait refusée.
    pub quota_full: bool,
    /// Script Sieve actif du compte, sauf s'il ne compile plus ; absent : aucun filtre.
    pub sieve: Option<ActiveSieve>,
    /// Réponse d'absence en service et dans ses dates.
    pub vacation: bool,
}

/// Sorte d'un destinataire résolu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum RecipientKind {
    /// Boîtes de comptes (adresse, alias, attrape-tout, postmaster).
    Mailbox,
    /// Adresse de retour à jeton d'un envoi (`rp=<jeton>@<domaine>`, lot 6 §11) : seuls les
    /// avis de non-remise et réponses automatiques de cet envoi y arrivent.
    Return,
    /// Adresse de rapport du domaine (sous-lot 7a) : rapports DMARC ou TLS reçus, lus et
    /// inscrits sans dépôt en boîte.
    Report,
    /// Adresse piège (lot 11, décision J18) : message accepté, remis nulle part, appris
    /// « indésirable » pour l'organisation.
    Trap,
}

/// Sorte de rapport attendue à une adresse de rapport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum ReportKind {
    /// Rapports DMARC agrégés (RFC 7489).
    Dmarc,
    /// Rapports TLS SMTP (RFC 8460).
    Tls,
}

impl ReportKind {
    /// Mot de la sorte (`dmarc`, `tls`).
    pub fn as_str(self) -> &'static str {
        match self {
            ReportKind::Dmarc => "dmarc",
            ReportKind::Tls => "tls",
        }
    }
}

/// Résultat de `fn::mail_recipient_resolve`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ResolvedRecipient {
    /// Sorte.
    pub kind: RecipientKind,
    /// Adresse inscrite qui a servi (adresse demandée pour un attrape-tout).
    pub address: String,
    /// Domaine de courrier (forme ASCII).
    pub domain: String,
    /// Organisation du domaine.
    pub tenant: MailRecordId,
    /// Taille maximale d'un message de l'organisation, en octets.
    pub max_message_bytes: i64,
    /// Comptes actifs qui reçoivent le message (alias développé), triés ; vide pour une
    /// adresse de retour.
    pub accounts: Vec<RecipientAccount>,
    /// Alias : adresses extérieures qui reçoivent aussi le message (transfert, lot 6 §13).
    pub forward_to: Vec<String>,
    /// Réglage du domaine contre la rétrodiffusion (lot 6 §11).
    pub backscatter_protection: bool,
    /// Adresse de retour : envoi auquel elle appartient.
    pub submission: Option<MailRecordId>,
    /// Adresse de retour : origine de l'envoi (`submission`, `module`, `forward`, `dsn`).
    pub origin: Option<super::submission::SubmissionOrigin>,
    /// Adresse de retour : compte expéditeur d'un dépôt authentifié.
    pub account: Option<MailRecordId>,
    /// Adresse de retour : script Sieve actif du compte expéditeur (avis filtrés à leur remise
    /// dans sa boîte) ; absent : aucun filtre.
    pub sieve: Option<ActiveSieve>,
    /// Adresse de rapport : sorte de rapport attendue.
    pub report_kind: Option<ReportKind>,
    /// Adresse de rapport : domaine de courrier (`mail_domain:<clé>`).
    pub domain_id: Option<MailRecordId>,
}

/// Verdict anti-spam d'un message reçu (lot 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum SpamVerdictKind {
    /// Message jugé sain.
    Ham,
    /// Message jugé indésirable (rangé dans « Junk » par défaut, mot-clé `$junk`).
    Junk,
    /// Message retenu en quarantaine ; gardé par le message inscrit à sa libération.
    Quarantine,
    /// Message non analysé (anti-spam coupé, adresse de rapport, route locale sans analyse).
    NotScanned,
}

/// Résultat anti-spam rangé avec un message reçu : verdict, score et pourcentage (0 à 100) d'un
/// message analysé ; ni étiquette ni règle (décision J9).
#[derive(Debug, Clone, Copy, PartialEq, SurrealValue)]
pub struct SpamResult {
    /// Verdict.
    pub verdict: SpamVerdictKind,
    /// Score (présent si et seulement si le message a été analysé).
    pub score: Option<f64>,
    /// Pourcentage de 0 à 100 (`spamtest` de Sieve), présent avec le score.
    pub percent: Option<i64>,
}

impl SpamResult {
    /// Message non analysé : ni score ni pourcentage.
    pub fn not_scanned() -> Self {
        Self {
            verdict: SpamVerdictKind::NotScanned,
            score: None,
            percent: None,
        }
    }
}

/// Résultats des contrôles d'un message à sa réception, sans domaine ni adresse : mots de
/// résultat de la RFC 8601, antivirus, anti-spam, TLS.
#[derive(Debug, Clone, PartialEq, SurrealValue)]
pub struct Reception {
    /// SPF : `none`, `neutral`, `pass`, `fail`, `softfail`, `temperror`, `permerror`.
    pub spf: String,
    /// DKIM : `none`, `pass`, `fail`, `neutral`, `policy`, `temperror`, `permerror`.
    pub dkim: String,
    /// DMARC : `none`, `pass`, `fail`, `temperror`, `permerror`.
    pub dmarc: String,
    /// Nom inverse : `pass`, `fail`, `temperror`, `permerror` ; `none` pour une remise sans
    /// connexion réseau (route locale, avis de non-remise, lot 6).
    pub iprev: String,
    /// Antivirus : `clean`, ou `not_scanned` (aucun antivirus configuré).
    pub antivirus: String,
    /// Résultat anti-spam (lot 11).
    pub spam: SpamResult,
    /// Reçu sous TLS.
    pub tls: bool,
}

impl Reception {
    /// Résultats d'un message reçu : contrôles d'authenticité, antivirus (`scanned` : analysé
    /// et sain ; faux : aucun antivirus configuré) et état TLS de la session.
    pub fn new(
        spf: SpfResult,
        dkim: DkimResult,
        dmarc: DmarcResult,
        iprev: IprevResult,
        scanned: bool,
        tls: bool,
    ) -> Self {
        Self {
            spf: spf.as_str().to_string(),
            dkim: dkim.as_str().to_string(),
            dmarc: dmarc.as_str().to_string(),
            iprev: iprev.as_str().to_string(),
            antivirus: if scanned { "clean" } else { "not_scanned" }.to_string(),
            spam: SpamResult::not_scanned(),
            tls,
        }
    }
}

/// Paramètres de `fn::mail_delivery_begin`.
#[derive(Debug, Clone, SurrealValue)]
pub struct DeliveryBeginParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// Taille du message en clair, en octets.
    pub size: i64,
    /// Empreinte d'idempotence de la remise (BLAKE3 en hexadécimal, 64 caractères).
    pub delivery_key: String,
    /// Avis de non-remise : admis dans un compte suspendu.
    pub notice: bool,
}

/// Résultat de `fn::mail_delivery_begin` : contenu réservé, ou message déjà remis à ce compte.
#[derive(Debug, Clone, PartialEq, SurrealValue)]
#[surreal(untagged)]
pub enum DeliveryReservation {
    /// Contenu réservé : fichier à écrire dans le bucket chiffré `lyxal-mail` de l'organisation.
    Reserved {
        /// Contenu `pending`.
        content: MailRecordId,
        /// Clé du fichier (`<compte>/<UUID v7>.eml`, sans donnée personnelle).
        storage_key: String,
    },
    /// Message déjà remis à ce compte dans les 7 jours : rien à écrire.
    Duplicate {
        /// Messages inscrits par la première remise, un par dossier (vide : message écarté ou
        /// refusé par un filtre).
        messages: Vec<MailRecordId>,
        /// Raison du refus du filtre Sieve à la première remise (`reject`, `ereject`).
        rejected: Option<String>,
    },
}

/// Rôle SPECIAL-USE d'un dossier de remise (RFC 6154).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum SpecialUse {
    /// Boîte de réception.
    #[default]
    Inbox,
    /// Brouillons.
    Drafts,
    /// Envoyés.
    Sent,
    /// Indésirables (« Junk »).
    Junk,
    /// Corbeille.
    Trash,
    /// Archives.
    Archive,
}

/// Dossier de remise d'un message reçu (lot 10 : 1 à 8 par message ; aucun : message écarté).
/// Le dossier est désigné par son identifiant, son rôle ou son chemin ; absent du compte : créé
/// si `create` (chemin seulement), sinon boîte de réception (RFC 5228 §4.1). Un dossier nommé
/// deux fois reçoit une seule inscription (drapeaux et mots-clés réunis).
#[derive(Debug, Clone, PartialEq, Eq, Default, SurrealValue)]
pub struct DeliveryTarget {
    /// Message retenu en quarantaine, hors de tout dossier ; exclusif des autres champs et des
    /// autres cibles.
    pub quarantine: Option<QuarantineReason>,
    /// Dossier du compte (`mail_mailbox:<clé>`).
    pub mailbox: Option<String>,
    /// Rôle SPECIAL-USE (`:specialuse` de la RFC 8579).
    pub special_use: Option<SpecialUse>,
    /// Chemin (séparateur `/`, `fileinto` de la RFC 5228).
    pub path: Option<String>,
    /// Dossier absent créé (`:create` de la RFC 5490), parents compris.
    pub create: bool,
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
    /// Mots-clés IMAP (`:flags` de la RFC 5232) ; au-delà des limites du message ou du dossier :
    /// écartés, le message est remis.
    pub keywords: Vec<String>,
}

impl DeliveryTarget {
    /// Quarantaine du compte (lot 11), pour `reason`.
    pub fn quarantine(reason: QuarantineReason) -> Self {
        Self {
            quarantine: Some(reason),
            ..Self::default()
        }
    }

    /// Dossier désigné par son rôle, sans drapeau.
    pub fn special_use(role: SpecialUse) -> Self {
        Self {
            special_use: Some(role),
            ..Self::default()
        }
    }
}

/// Identifiant déjà vu par un script Sieve (`duplicate` de la RFC 7352, réponse d'absence de la
/// RFC 5230) : empreinte calculée en Rust, sans donnée personnelle.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SieveSeen {
    /// Empreinte (32 chiffres hexadécimaux).
    pub hash: String,
    /// Échéance (31 jours au plus).
    pub expires_at: MailDatetime,
}

/// Écritures d'un script Sieve jointes à la remise d'un message.
#[derive(Debug, Clone, PartialEq, Eq, Default, SurrealValue)]
pub struct DeliverySieve {
    /// Identifiants déjà vus à noter (16 au plus).
    pub seen: Vec<SieveSeen>,
    /// Refus du script (`reject`, `ereject`) d'un message sans dossier : raison assainie (ASCII
    /// imprimable, 200 caractères), gardée avec la fiche d'idempotence et rendue à un nouvel
    /// essai.
    pub rejected: Option<String>,
}

/// Un message d'un lot de `fn::mail_delivery_commit`.
#[derive(Debug, Clone, SurrealValue)]
pub struct DeliveryItem {
    /// Contenu réservé par `fn::mail_delivery_begin` (`mail_content:<clé>`).
    pub content: String,
    /// Fichier écrit par `lyxal_storage` (`storage_object:<clé>`) ; exigé dès qu'il y a une
    /// cible, libéré avec le contenu pour un message écarté.
    pub object: Option<String>,
    /// Dossiers de remise (0 à 8 ; aucun : message écarté par un filtre).
    pub targets: Vec<DeliveryTarget>,
    /// Écritures du script Sieve (identifiants déjà vus).
    pub sieve: Option<DeliverySieve>,
    /// Date interne.
    pub received_at: MailDatetime,
    /// Empreinte d'idempotence de la remise.
    pub delivery_key: String,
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
    /// Décalage horaire de l'en-tête `Date`, en minutes (gardé avec la date de l'enveloppe).
    pub sent_offset: Option<i64>,
    /// Avis de non-remise : pas de rapprochement de fil par le sujet.
    pub is_report: bool,
    /// Enveloppe.
    pub envelope: MessageEnvelope,
    /// Structure MIME.
    pub structure: MailValue,
    /// Le message porte au moins une pièce jointe.
    pub has_attachment: bool,
    /// Résultats des contrôles à la réception.
    pub reception: Reception,
    /// Échantillon d'apprentissage écrit avec l'inscription (lot 11 : réponse reconnue à un
    /// message envoyé par le compte), si l'organisation apprend des réponses.
    pub learn: Option<DeliveryLearn>,
}

/// Source d'un échantillon d'apprentissage écrit à la remise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum DeliveryLearnSource {
    /// Réponse reçue à un message envoyé par le compte (décision J6).
    Reply,
}

/// Échantillon d'apprentissage d'un message remis (lot 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct DeliveryLearn {
    /// Étiquette apprise.
    pub label: super::spam::SpamLabel,
    /// Source.
    pub source: DeliveryLearnSource,
}

/// Paramètres de `fn::mail_delivery_commit` : 1 à 32 messages remis à un même compte.
#[derive(Debug, Clone, SurrealValue)]
pub struct DeliveryCommitParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// Messages du lot, dans l'ordre d'inscription.
    pub items: Vec<DeliveryItem>,
    /// Lot d'avis de non-remise seulement : admis dans un compte suspendu.
    pub notice: bool,
}

/// Erreur d'un élément d'un lot (définition `MAIL_*` résolue).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct DeliveryItemError {
    /// Code `MAIL_*`.
    pub code: String,
    /// L'élément peut réussir plus tard sans changement.
    pub retryable: bool,
}

/// Message inscrit dans un dossier par un élément de `fn::mail_delivery_commit`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct DeliveryItemMessage {
    /// Message inscrit.
    pub message: MailRecordId,
    /// UID dans le dossier (absent si le message déjà remis n'existe plus).
    pub uid: Option<i64>,
    /// Dossier (absent si le message déjà remis n'existe plus).
    pub mailbox: Option<MailRecordId>,
}

/// Résultat d'un élément de `fn::mail_delivery_commit` : messages inscrits (ou déjà remis), un
/// par dossier, message écarté, ou erreur de cet élément seulement.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct DeliveryItemResult {
    /// Messages inscrits, ou déjà remis, un par dossier.
    #[surreal(default)]
    pub messages: Vec<DeliveryItemMessage>,
    /// Message déjà remis : rien n'a été inscrit.
    #[surreal(default)]
    pub duplicate: bool,
    /// Message écarté par un filtre (aucun dossier) : rien n'a été inscrit.
    #[surreal(default)]
    pub discarded: bool,
    /// Message retenu en quarantaine : fiche écrite, aucun message inscrit.
    pub quarantine: Option<MailRecordId>,
    /// Message déjà remis et refusé par le filtre Sieve à la première remise : raison du refus.
    pub rejected: Option<String>,
    /// Erreur de l'élément ; les autres éléments du lot ne sont pas annulés.
    pub error: Option<DeliveryItemError>,
}

/// Résultat de `fn::mail_delivery_commit`.
#[derive(Debug, Clone, SurrealValue)]
pub struct DeliveryCommitResult {
    /// Résultats, dans l'ordre du lot.
    pub items: Vec<DeliveryItemResult>,
}

/// Résultat de `fn::mail_delivery_purge`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct DeliveriesPurged {
    /// Fiches d'idempotence échues retirées.
    pub removed: i64,
    /// Identifiants déjà vus des scripts Sieve échus retirés.
    pub seen_removed: i64,
    /// Échantillons d'apprentissage anti-spam échus retirés (lot 11).
    pub spam_samples_removed: i64,
    /// Fiches de réputation sans écriture depuis 365 jours retirées (lot 11).
    pub spam_reputation_removed: i64,
    /// Fiches de quarantaine échues retirées, avec leur contenu si nul autre ne le lit (lot 11).
    pub quarantine_removed: i64,
}
