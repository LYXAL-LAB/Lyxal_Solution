// SPDX-License-Identifier: AGPL-3.0-only

//! Anti-spam (`fn::mail_spam_*`, lot 11) : retours et listes d'expéditeurs du titulaire, état et
//! remise à zéro du modèle par l'administrateur, préparation du verdict, échantillons, bail et
//! versions du modèle, destinataires écrits par le worker.

use std::collections::BTreeMap;

use lyxal_surreal::SurrealValue;

use super::types::{MailBytes, MailDatetime, MailRecordId};

/// Étiquette d'un échantillon d'apprentissage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum SpamLabel {
    /// Message sain.
    Ham,
    /// Message indésirable.
    Spam,
}

/// Sorte d'une liste d'expéditeurs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum SpamSenderKind {
    /// Expéditeur approuvé (ne vaut que pour un expéditeur authentifié).
    Allow,
    /// Expéditeur bloqué.
    Block,
}

/// Sorte d'une identité de réputation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum SpamIdentityKind {
    /// Adresse de l'en-tête From.
    From,
    /// Domaine de l'en-tête From.
    FromDomain,
    /// Domaine organisationnel de l'en-tête From.
    FromOrg,
    /// Domaine d'une signature DKIM valide.
    Dkim,
    /// Domaine SPF validé.
    Spf,
    /// Adresse IP (ou réseau) de l'émetteur.
    Ip,
}

/// Sorte d'un entraînement du modèle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum SpamTrainKind {
    /// Apprentissage en ligne des échantillons réservés.
    Online,
    /// Réentraînement complet.
    Full,
}

/// Paramètres de `fn::mail_spam_feedback`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamFeedbackParams {
    /// Messages d'un même compte (`mail_message:<clé>`, 1 à 256).
    pub messages: Vec<String>,
    /// Étiquette.
    pub label: SpamLabel,
}

/// Résultat de `fn::mail_spam_feedback`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct SpamFeedbackResult {
    /// Échantillons écrits (une étiquette inchangée n'est pas réécrite).
    pub recorded: i64,
}

/// Paramètres de `fn::mail_spam_sender_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SpamSenderListParams {
    /// Compte (`mail_account:<clé>` ; absent : compte de la session).
    pub account: Option<String>,
    /// Organisation (`auth_organization:<clé>`) : liste de l'organisation.
    pub tenant: Option<String>,
    /// Filtre sur la sorte.
    pub kind: Option<SpamSenderKind>,
    /// Dernière entrée de la page précédente.
    pub cursor: Option<String>,
    /// Entrées par page (100 ; 500 au plus).
    pub limit: Option<i64>,
}

/// Entrée d'une liste d'expéditeurs.
#[derive(Debug, Clone, PartialEq, SurrealValue)]
pub struct SpamSenderEntry {
    /// Entrée (`mail_spam_sender:<clé>`).
    pub entry: MailRecordId,
    /// Sorte.
    pub kind: SpamSenderKind,
    /// Adresse (`nom@domaine`) ou domaine (`@domaine`), en minuscules.
    pub value: String,
    /// Création.
    pub created_at: MailDatetime,
}

/// Page de `fn::mail_spam_sender_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamSenderPage {
    /// Entrées, dans l'ordre de création.
    pub items: Vec<SpamSenderEntry>,
    /// Curseur de la page suivante (absent à la fin).
    pub cursor: Option<MailRecordId>,
}

/// Paramètres de `fn::mail_spam_sender_add`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamSenderAddParams {
    /// Compte (absent : compte de la session).
    pub account: Option<String>,
    /// Organisation : liste de l'organisation.
    pub tenant: Option<String>,
    /// Sorte.
    pub kind: SpamSenderKind,
    /// Adresse (`nom@domaine`) ou domaine (`@domaine`).
    pub value: String,
}

/// Paramètres de `fn::mail_spam_sender_remove`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamSenderRemoveParams {
    /// Entrée (`mail_spam_sender:<clé>`).
    pub entry: String,
}

/// Résultat de `fn::mail_spam_sender_remove`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamSenderRemoved {
    /// Entrée retirée.
    pub entry: MailRecordId,
}

/// Paramètres de `fn::mail_spam_model_status` et `fn::mail_spam_model_reset`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SpamModelRefParams {
    /// Organisation (absente : organisation de la session).
    pub tenant: Option<String>,
}

/// État du modèle d'une organisation (`fn::mail_spam_model_status`), sans clé ni fichier.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamModelStatus {
    /// Classifieur employé (entraîné et assez d'échantillons des deux étiquettes).
    pub active: bool,
    /// Version.
    pub version: i64,
    /// Échantillons sains.
    pub ham_samples: i64,
    /// Échantillons indésirables.
    pub spam_samples: i64,
    /// Dernier entraînement.
    pub trained_at: Option<MailDatetime>,
    /// Dernier réentraînement complet.
    pub retrained_at: Option<MailDatetime>,
    /// Dernière remise à zéro.
    pub reset_at: Option<MailDatetime>,
}

/// Résultat de `fn::mail_spam_model_reset`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamModelReset {
    /// Toujours vrai.
    pub reset: bool,
    /// Échantillons effacés.
    pub samples: i64,
    /// Date de la remise à zéro.
    pub reset_at: MailDatetime,
}

/// Expéditeur d'un message à analyser (`fn::mail_spam_prepare`).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SpamSender {
    /// Adresse de l'en-tête From.
    pub address: Option<String>,
    /// Domaine de l'en-tête From.
    pub domain: Option<String>,
    /// Domaine organisationnel.
    pub org_domain: Option<String>,
    /// Domaine From aligné (DMARC pass, ou authentification au dépôt).
    pub authenticated: bool,
}

/// Compte destinataire d'un message à analyser.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamPrepareAccount {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// Empreintes des identités du message (8 au plus, 32 chiffres hexadécimaux).
    pub reputation: Vec<String>,
}

/// Paramètres de `fn::mail_spam_prepare`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamPrepareParams {
    /// Organisation des comptes.
    pub tenant: String,
    /// Comptes destinataires (64 au plus ; aucun : alias qui ne fait que transférer).
    pub accounts: Vec<SpamPrepareAccount>,
    /// Message-ID cités par In-Reply-To et References (16 au plus), les mêmes pour tous.
    pub replies: Vec<String>,
    /// Expéditeur.
    pub sender: Option<SpamSender>,
}

/// Réglages anti-spam effectifs d'une organisation.
#[derive(Debug, Clone, PartialEq, SurrealValue)]
pub struct SpamPreparedSettings {
    /// Analyse active.
    pub enabled: bool,
    /// Score du dossier Junk.
    pub junk_score: f64,
    /// Score de la quarantaine (absent : désactivée).
    pub quarantine_score: Option<f64>,
    /// Score du refus pendant la session SMTP (absent : désactivé).
    pub reject_score: Option<f64>,
    /// Surcharges des scores des règles.
    pub scores: BTreeMap<String, f64>,
    /// Apprentissage des gestes.
    pub learning: bool,
    /// Apprentissage des réponses.
    pub learn_replies: bool,
    /// Un piège touché pèse au verdict et s'apprend.
    pub traps: bool,
    /// Zones DNS de réputation activées par l'exploitant.
    pub dnsbl: Vec<String>,
    /// Chemin de la clé DQS dans `lyxal_secrets`.
    pub dnsbl_key: Option<String>,
    /// Échantillons de chaque étiquette exigés pour consulter le classifieur.
    pub min_samples: i64,
}

/// Modèle d'une organisation, vu par la préparation.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SpamPreparedModel {
    /// Version (cache des nœuds).
    pub version: i64,
    /// Taille de la table des poids, en puissance de deux.
    pub bits: i64,
    /// Classifieur employé.
    pub active: bool,
    /// Dernière remise à zéro : un modèle gardé en mémoire d'avant elle ne sert plus.
    pub reset_at: Option<MailDatetime>,
}

/// Réputation connue d'une identité pour un compte.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SpamReputation {
    /// Compte.
    pub account: MailRecordId,
    /// Empreinte.
    pub hash: String,
    /// Messages sains.
    pub ham: i64,
    /// Messages indésirables.
    pub spam: i64,
    /// Deux dernières étiquettes, de la plus ancienne à la plus récente.
    pub last: Vec<SpamLabel>,
}

/// Données d'un compte pour son verdict.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamPreparedAccount {
    /// Compte.
    pub account: MailRecordId,
    /// Expéditeur approuvé par la liste du compte ou de l'organisation.
    pub allow: bool,
    /// Expéditeur bloqué.
    pub block: bool,
    /// Réponse à un message envoyé par le compte.
    pub replied: bool,
}

/// Expéditeur dans la liste d'une organisation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, SurrealValue)]
pub struct SpamListed {
    /// Approuvé (expéditeur authentifié seulement).
    pub allow: bool,
    /// Bloqué.
    pub block: bool,
}

/// Résultat de `fn::mail_spam_prepare`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamPrepared {
    /// Réglages effectifs.
    pub settings: SpamPreparedSettings,
    /// Modèle de l'organisation (absent : aucun).
    pub model: Option<SpamPreparedModel>,
    /// Liste d'expéditeurs de l'organisation.
    pub organization: SpamListed,
    /// Comptes, dans l'ordre demandé.
    pub accounts: Vec<SpamPreparedAccount>,
    /// Identités connues, tous comptes confondus.
    pub reputation: Vec<SpamReputation>,
}

/// Résultat de `fn::mail_spam_key_open`.
#[derive(Debug, Clone, SurrealValue)]
pub(crate) struct SpamKeyOpened {
    /// Clé scellée (absente : rien d'appris encore).
    pub(crate) key: Option<SpamModelKey>,
    /// Dernière remise à zéro.
    pub(crate) reset_at: Option<MailDatetime>,
    /// Apprentissage de l'organisation.
    pub(crate) learning: bool,
}

/// Clé de hachage scellée d'un modèle (structure de persistance interne, jamais publique : §12.3).
#[derive(Clone, SurrealValue)]
pub(crate) struct SpamModelKey {
    /// Enveloppe `enc:v2`.
    pub(crate) sealed: String,
    /// Clé « fichiers » qui la scelle.
    pub(crate) key_id: String,
    /// Création.
    pub(crate) created_at: MailDatetime,
    /// Posée par cet appel (`fn::mail_spam_key_set` seulement).
    pub(crate) created: Option<bool>,
}

impl std::fmt::Debug for SpamModelKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpamModelKey")
            .field("key_id", &self.key_id)
            .field("sealed", &"[REDACTED]")
            .finish_non_exhaustive()
    }
}

/// Paramètres de `fn::mail_spam_key_set` (enveloppe scellée : interne, §12.3).
#[derive(Clone, SurrealValue)]
pub(crate) struct SpamKeySetParams {
    /// Organisation (`auth_organization:<clé>`).
    pub(crate) tenant: String,
    /// Enveloppe `enc:v2` d'une clé HMAC de 32 octets.
    pub(crate) sealed: String,
    /// Clé « fichiers » qui la scelle.
    pub(crate) key_id: String,
}

/// Paramètres de `fn::mail_spam_model_open`.
#[derive(Debug, Clone, SurrealValue)]
pub(crate) struct SpamModelOpenParams {
    /// Organisation (`auth_organization:<clé>`).
    pub(crate) tenant: String,
}

/// Modèle à charger par un nœud qui juge (`fn::mail_spam_model_open` ; clé : interne, §12.3).
#[derive(Debug, Clone, SurrealValue)]
pub(crate) struct SpamModelOpened {
    /// Version.
    pub(crate) version: i64,
    /// Taille de la table des poids, en puissance de deux.
    pub(crate) bits: i64,
    /// Fichier chiffré du modèle.
    pub(crate) object: MailRecordId,
    /// Clé de hachage scellée.
    pub(crate) key: SpamModelKey,
    /// Dernière remise à zéro.
    pub(crate) reset_at: Option<MailDatetime>,
}

/// Position dans les échantillons d'une étiquette (`fn::mail_spam_sample_page`).
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamSampleCursor {
    /// Date de l'étiquette.
    pub labeled_at: MailDatetime,
    /// Échantillon (`mail_spam_sample:<clé>`).
    pub sample: String,
}

/// Paramètres de `fn::mail_spam_sample_page`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamSamplePageParams {
    /// Organisation (`auth_organization:<clé>`).
    pub tenant: String,
    /// Étiquette.
    pub label: SpamLabel,
    /// Seulement les échantillons déjà appris.
    pub trained: bool,
    /// Suite de la page précédente.
    pub cursor: Option<SpamSampleCursor>,
    /// Échantillons lus par page (500 au plus).
    pub limit: i64,
}

/// Échantillon relu par l'entraîneur.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamKeptSample {
    /// Échantillon.
    pub sample: MailRecordId,
    /// Compte ; absent : adresse piège.
    pub account: Option<MailRecordId>,
    /// Traits rangés.
    pub features: MailBytes,
}

/// Page de `fn::mail_spam_sample_page`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamSamplePage {
    /// Échantillons, du plus récemment étiqueté au plus ancien.
    pub samples: Vec<SpamKeptSample>,
    /// Suite (absente à la fin).
    pub cursor: Option<SpamSampleCursor>,
}

/// Paramètres de `fn::mail_spam_retrain_due`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SpamRetrainDueParams {
    /// Fiches lues par page (100 ; 1 000 au plus).
    pub limit: Option<i64>,
    /// Dernière fiche lue.
    pub after: Option<String>,
}

/// Modèle à reprendre.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamRetrainDue {
    /// Organisation.
    pub tenant: MailRecordId,
    /// Réentraînement complet dû ; faux : seulement des fichiers retirés à supprimer.
    pub retrain: bool,
}

/// Page de `fn::mail_spam_retrain_due`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamRetrainPage {
    /// Modèles à reprendre.
    pub models: Vec<SpamRetrainDue>,
    /// Suite (absente à la fin).
    pub next: Option<MailRecordId>,
}

/// Paramètres (aucun) de `fn::mail_spam_training_backlog`.
#[derive(Debug, Clone, Copy, Default, SurrealValue)]
pub struct SpamTrainingBacklogParams {}

/// Résultat de `fn::mail_spam_training_backlog`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamTrainingBacklog {
    /// Date d'étiquette du plus ancien échantillon à apprendre (absente : aucun).
    pub oldest: Option<MailDatetime>,
    /// Son attente, en secondes.
    pub waiting_seconds: i64,
}

/// Paramètres de `fn::mail_spam_sample_claim`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamSampleClaimParams {
    /// Nœud.
    pub node: String,
    /// Jeton de réservation du nœud.
    pub generation: i64,
    /// Échantillons au plus (200 ; 2 000 au plus).
    pub limit: Option<i64>,
    /// Durée du bail, en secondes (300 ; 30 à 3 600).
    pub lease_seconds: Option<i64>,
}

/// Échantillon réservé.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamClaimedSample {
    /// Échantillon.
    pub sample: MailRecordId,
    /// Organisation.
    pub tenant: MailRecordId,
    /// Compte ; absent : message reçu sur une adresse piège.
    pub account: Option<MailRecordId>,
    /// Étiquette.
    pub label: SpamLabel,
    /// Traits déjà rangés (réétiquetage : aucun contenu à relire).
    pub features: Option<MailBytes>,
    /// Fichier du contenu à relire (traits absents) ; absent : contenu qui n'est plus lisible.
    pub object: Option<MailRecordId>,
    /// Taille du contenu à relire, en octets.
    pub size: Option<i64>,
    /// Domaine de l'adresse principale du compte (traits absents).
    pub domain: Option<String>,
}

/// Résultat de `fn::mail_spam_sample_claim`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamSampleBatch {
    /// Échantillons réservés.
    pub samples: Vec<SpamClaimedSample>,
    /// Fin du bail (absente : rien de réservé).
    pub until: Option<MailDatetime>,
}

/// Identité de réputation d'un échantillon.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SpamIdentity {
    /// Empreinte (32 chiffres hexadécimaux).
    pub hash: String,
    /// Sorte.
    pub kind: SpamIdentityKind,
}

/// Élément de `fn::mail_spam_sample_record`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamSampleRecordItem {
    /// Échantillon.
    pub sample: String,
    /// Traits (256 Kio au plus ; absents : traits rangés gardés).
    pub features: Option<MailBytes>,
    /// Identités (8 au plus ; absentes : identités rangées gardées).
    pub reputation: Option<Vec<SpamIdentity>>,
}

/// Paramètres de `fn::mail_spam_sample_record`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamSampleRecordParams {
    /// Nœud du bail.
    pub node: String,
    /// Jeton du bail.
    pub generation: i64,
    /// Échantillons (1 à 2 000).
    pub items: Vec<SpamSampleRecordItem>,
}

/// Résultat de `fn::mail_spam_sample_record`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamSampleRecorded {
    /// Échantillons appris.
    pub recorded: i64,
    /// Échantillons dont le bail n'est plus le sien.
    pub lost: Vec<MailRecordId>,
    /// Échantillons effacés.
    pub missing: Vec<MailRecordId>,
}

/// Paramètres de `fn::mail_spam_model_claim`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamModelClaimParams {
    /// Organisation.
    pub tenant: String,
    /// Nœud.
    pub node: String,
    /// Durée du bail, en secondes (300 ; 30 à 3 600).
    pub lease_seconds: Option<i64>,
    /// Clé du fichier sur le point d'être écrit.
    pub writing: Option<String>,
}

/// Fichier de modèle annoncé avant son écriture et pas encore validé.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SpamModelWriting {
    /// Clé dans le bucket du courrier.
    pub key: String,
    /// Annonce.
    pub at: MailDatetime,
}

/// Résultat de `fn::mail_spam_model_claim` (champs présents quand le bail est acquis).
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamModelLease {
    /// Bail acquis.
    pub acquired: bool,
    /// Génération du bail.
    pub generation: Option<i64>,
    /// Fin du bail.
    pub until: Option<MailDatetime>,
    /// Clé de hachage scellée (absente : à poser par `fn::mail_spam_key_set`) ; interne (§12.3).
    pub(crate) key: Option<SpamModelKey>,
    /// Taille de la table des poids, en puissance de deux.
    pub bits: Option<i64>,
    /// Version courante.
    pub version: Option<i64>,
    /// Fichier courant.
    pub object: Option<MailRecordId>,
    /// Fichiers à supprimer.
    pub retired: Option<Vec<MailRecordId>>,
    /// Fichiers annoncés et jamais validés.
    pub writing: Option<Vec<SpamModelWriting>>,
    /// Échantillons sains.
    pub ham_samples: Option<i64>,
    /// Échantillons indésirables.
    pub spam_samples: Option<i64>,
    /// Dernier entraînement.
    pub trained_at: Option<MailDatetime>,
    /// Dernier réentraînement complet.
    pub retrained_at: Option<MailDatetime>,
    /// Étiquette changée depuis le dernier réentraînement complet (absente : rien à reprendre).
    pub relabeled_at: Option<MailDatetime>,
    /// Dernière remise à zéro.
    pub reset_at: Option<MailDatetime>,
}

/// Paramètres de `fn::mail_spam_model_commit`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamModelCommitParams {
    /// Organisation.
    pub tenant: String,
    /// Nœud du bail.
    pub node: String,
    /// Génération du bail.
    pub generation: i64,
    /// Version actuelle + 1 avec un fichier, sinon version actuelle.
    pub version: i64,
    /// Nouveau fichier (`storage_object:<clé>`).
    pub object: Option<String>,
    /// Sorte de l'entraînement (avec le fichier).
    pub kind: Option<SpamTrainKind>,
    /// Étiquette changée prise en compte par un réentraînement complet (rendue par le bail).
    pub relabeled_at: Option<MailDatetime>,
    /// Fichiers retirés que le worker a supprimés (64 au plus).
    pub cleared: Vec<String>,
    /// Clés annoncées et jamais validées, soldées par le worker (64 au plus).
    pub abandoned: Vec<String>,
    /// Bail rendu.
    pub release: bool,
}

/// Résultat de `fn::mail_spam_model_commit`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamModelCommitted {
    /// Version écrite.
    pub version: i64,
    /// Fichiers restant à supprimer.
    pub retired: Vec<MailRecordId>,
}

/// Paramètres de `fn::mail_spam_trap_record`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamTrapRecordParams {
    /// Organisation (`auth_organization:<clé>`).
    pub tenant: String,
    /// BLAKE3 des octets reçus (64 chiffres hexadécimaux).
    pub digest: String,
    /// Traits hachés du message.
    pub features: MailBytes,
    /// Dernière remise à zéro connue avec la clé qui a haché les traits.
    pub reset_at: Option<MailDatetime>,
}

/// Issue de `fn::mail_spam_trap_record`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum SpamTrapResult {
    /// Échantillon écrit.
    Recorded,
    /// Même message déjà appris.
    Known,
    /// Plafond de 24 heures atteint.
    Limit,
    /// Apprentissage ou pièges coupés.
    Disabled,
    /// Clé d'avant une remise à zéro.
    Stale,
}

/// Résultat de `fn::mail_spam_trap_record`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct SpamTrapRecorded {
    /// Issue.
    pub result: SpamTrapResult,
}

/// Destinataire écrit par un compte (élément de `fn::mail_spam_sent_record`).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SpamSentItem {
    /// Compte.
    pub account: String,
    /// Empreinte de l'adresse du destinataire.
    pub hash: String,
}

/// Paramètres de `fn::mail_spam_sent_record`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SpamSentRecordParams {
    /// Destinataires (1 à 500).
    pub items: Vec<SpamSentItem>,
}

/// Résultat de `fn::mail_spam_sent_record`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct SpamSentRecorded {
    /// Destinataires comptés.
    pub recorded: i64,
}
