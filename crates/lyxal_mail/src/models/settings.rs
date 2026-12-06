// SPDX-License-Identifier: AGPL-3.0-only

//! Réglages (`fn::mail_settings_*`).

use lyxal_surreal::SurrealValue;

use super::types::{MailDatetime, MailRecordId};

/// Paramètres de `fn::mail_settings_get`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SettingsGetParams {
    /// Organisation (`auth_organization:<clé>`), absente pour l'installation.
    pub tenant: Option<String>,
}

/// Réglages enregistrés d'une portée (un champ absent : valeur de la portée englobante).
#[derive(Debug, Clone, SurrealValue)]
pub struct StoredSettings {
    /// Fiche.
    pub id: MailRecordId,
    /// Organisation (absente pour l'installation).
    pub tenant: Option<MailRecordId>,
    /// Portée : `installation` ou clé de l'organisation.
    pub scope_key: String,
    /// Taille maximale d'un message, en octets.
    pub max_message_bytes: Option<i64>,
    /// Quota par défaut d'un compte, en octets.
    pub default_quota_bytes: Option<i64>,
    /// Conservation des effacements, en jours.
    pub tombstone_retention_days: Option<i64>,
    /// Dossiers par compte.
    pub max_mailboxes_per_account: Option<i64>,
    /// Adresses par compte.
    pub max_addresses_per_account: Option<i64>,
    /// Mots-clés par message.
    pub max_keywords_per_message: Option<i64>,
    /// Mots-clés en usage par dossier.
    pub max_keywords_per_mailbox: Option<i64>,
    /// Installation seulement : adresse inscrite qui reçoit le destinataire `postmaster` écrit
    /// sans domaine.
    pub postmaster: Option<String>,
    /// Destinataires d'un message déposé, au plus (1 à 1 000).
    pub send_recipients_per_message: Option<i64>,
    /// Messages déposés par un compte et par jour UTC (1 à 1 000 000).
    pub send_messages_per_day: Option<i64>,
    /// Destinataires des messages d'un compte par jour UTC (1 à 10 000 000).
    pub send_recipients_per_day: Option<i64>,
    /// Messages des modules d'une organisation par heure UTC (1 à 10 000 000).
    pub module_messages_per_hour: Option<i64>,
    /// Transferts d'alias vers l'extérieur d'une organisation par jour UTC (0 à 10 000 000).
    pub forward_messages_per_day: Option<i64>,
    /// Installation seulement : délais entre deux essais, en minutes (le dernier se répète).
    pub retry_intervals: Option<Vec<i64>>,
    /// Installation seulement : décalage aléatoire des délais, en pour cent (0 à 50).
    pub retry_jitter_percent: Option<i64>,
    /// Installation seulement : âge en file qui donne l'avis de retard, en heures (1 à 72).
    pub delay_notice_hours: Option<i64>,
    /// Installation seulement : durée de vie d'un envoi en file, en heures (1 à 720).
    pub expire_hours: Option<i64>,
    /// Filtres Sieve : scripts par compte (1 à 256).
    pub sieve_max_scripts: Option<i64>,
    /// Filtres Sieve : taille d'un script, en octets (1 Kio à 1 Mio).
    pub sieve_max_script_bytes: Option<i64>,
    /// Filtres Sieve : volume des scripts d'un compte, en octets (64 Kio à 16 Mio).
    pub sieve_max_total_bytes: Option<i64>,
    /// Filtres Sieve : redirections par message (0 à 10).
    pub sieve_max_redirects: Option<i64>,
    /// Filtres Sieve : redirection hors des domaines de l'installation permise (organisation).
    pub sieve_redirect_external: Option<bool>,
    /// Filtres Sieve : délai minimal entre deux réponses d'absence à un même expéditeur, en
    /// secondes (1 h à 30 jours).
    pub sieve_vacation_min_seconds: Option<i64>,
    /// Filtres Sieve : durée maximale d'un identifiant déjà vu, en secondes (1 h à 30 jours).
    pub sieve_duplicate_max_seconds: Option<i64>,
    /// Installation seulement : conservation des rapports reçus, en jours (30 à 400).
    pub report_retention_days: Option<i64>,
    /// Rapports reçus par domaine et par jour UTC (1 à 100 000).
    pub reports_per_domain_per_day: Option<i64>,
    /// Installation seulement : messages de rapport émis par jour UTC (1 à 1 000 000).
    pub report_messages_per_day: Option<i64>,
    /// Installation seulement : scelleurs ARC de confiance (sous-lot 7d, 0 à 50 domaines).
    pub arc_trusted_sealers: Option<Vec<String>>,
    /// Création.
    pub created_at: MailDatetime,
    /// Dernière modification.
    pub updated_at: MailDatetime,
}

/// Réglages effectifs d'une portée (organisation, sinon installation, sinon valeurs par défaut).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct EffectiveSettings {
    /// Taille maximale d'un message, en octets.
    pub max_message_bytes: i64,
    /// Quota par défaut d'un compte, en octets (absent : sans quota).
    pub default_quota_bytes: Option<i64>,
    /// Conservation des effacements, en jours.
    pub tombstone_retention_days: i64,
    /// Dossiers par compte.
    pub max_mailboxes_per_account: i64,
    /// Adresses par compte.
    pub max_addresses_per_account: i64,
    /// Mots-clés par message.
    pub max_keywords_per_message: i64,
    /// Mots-clés en usage par dossier (plafonné par l'installation).
    pub max_keywords_per_mailbox: i64,
    /// Destinataires d'un message déposé (plafonné par l'installation).
    pub send_recipients_per_message: i64,
    /// Messages déposés par un compte et par jour UTC.
    pub send_messages_per_day: i64,
    /// Destinataires des messages d'un compte par jour UTC.
    pub send_recipients_per_day: i64,
    /// Messages des modules de l'organisation par heure UTC.
    pub module_messages_per_hour: i64,
    /// Transferts d'alias vers l'extérieur de l'organisation par jour UTC.
    pub forward_messages_per_day: i64,
    /// Délais entre deux essais, en minutes (installation).
    pub retry_intervals: Vec<i64>,
    /// Décalage aléatoire des délais, en pour cent (installation).
    pub retry_jitter_percent: i64,
    /// Âge en file qui donne l'avis de retard, en heures (installation).
    pub delay_notice_hours: i64,
    /// Durée de vie d'un envoi en file, en heures (installation).
    pub expire_hours: i64,
    /// Filtres Sieve : scripts par compte (plafonné par l'installation).
    pub sieve_max_scripts: i64,
    /// Filtres Sieve : taille d'un script, en octets (plafonnée par l'installation).
    pub sieve_max_script_bytes: i64,
    /// Filtres Sieve : volume des scripts d'un compte, en octets (plafonné par l'installation).
    pub sieve_max_total_bytes: i64,
    /// Filtres Sieve : redirections par message (plafonnées par l'installation).
    pub sieve_max_redirects: i64,
    /// Filtres Sieve : redirection hors des domaines de l'installation permise (fermée par
    /// défaut, ouverte par organisation).
    pub sieve_redirect_external: bool,
    /// Filtres Sieve : délai minimal entre deux réponses d'absence à un même expéditeur, en
    /// secondes (plancher de l'installation).
    pub sieve_vacation_min_seconds: i64,
    /// Filtres Sieve : durée maximale d'un identifiant déjà vu, en secondes (plafonnée par
    /// l'installation).
    pub sieve_duplicate_max_seconds: i64,
    /// Conservation des rapports reçus, en jours (installation, 180 par défaut).
    pub report_retention_days: i64,
    /// Rapports reçus par domaine et par jour UTC (plafonnés par l'installation, 500 par
    /// défaut) : au-delà, un rapport est accepté sans être inscrit.
    pub reports_per_domain_per_day: i64,
    /// Messages de rapport DMARC et TLS émis par jour UTC (installation, 5 000 par défaut).
    pub report_messages_per_day: i64,
    /// Scelleurs ARC de confiance (installation, aucun par défaut : aucune dérogation DMARC).
    pub arc_trusted_sealers: Vec<String>,
}

/// Résultat de `fn::mail_settings_get`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SettingsView {
    /// Réglages enregistrés de la portée.
    pub own: Option<StoredSettings>,
    /// Réglages effectifs.
    pub effective: EffectiveSettings,
}

/// Paramètres de `fn::mail_settings_set` : un champ fourni est remplacé, un champ nommé dans
/// `clear` est effacé, les autres sont conservés.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SettingsSetParams {
    /// Organisation (`auth_organization:<clé>`), absente pour l'installation.
    pub tenant: Option<String>,
    /// Taille maximale d'un message, en octets (1 Kio à 5 Gio).
    pub max_message_bytes: Option<i64>,
    /// Quota par défaut d'un compte, en octets.
    pub default_quota_bytes: Option<i64>,
    /// Conservation des effacements, en jours (7 à 365).
    pub tombstone_retention_days: Option<i64>,
    /// Dossiers par compte (6 à 10 000).
    pub max_mailboxes_per_account: Option<i64>,
    /// Adresses par compte (1 à 1 000).
    pub max_addresses_per_account: Option<i64>,
    /// Mots-clés par message (1 à 1 000).
    pub max_keywords_per_message: Option<i64>,
    /// Mots-clés en usage par dossier (50 à 10 000 ; celui d'une organisation est plafonné par
    /// celui de l'installation).
    pub max_keywords_per_mailbox: Option<i64>,
    /// Installation seulement : adresse inscrite qui reçoit le destinataire `postmaster` écrit
    /// sans domaine (RFC 5321 §4.5.1).
    pub postmaster: Option<String>,
    /// Destinataires d'un message déposé, au plus (1 à 1 000).
    pub send_recipients_per_message: Option<i64>,
    /// Messages déposés par un compte et par jour UTC (1 à 1 000 000).
    pub send_messages_per_day: Option<i64>,
    /// Destinataires des messages d'un compte par jour UTC (1 à 10 000 000).
    pub send_recipients_per_day: Option<i64>,
    /// Messages des modules d'une organisation par heure UTC (1 à 10 000 000).
    pub module_messages_per_hour: Option<i64>,
    /// Transferts d'alias vers l'extérieur d'une organisation par jour UTC (0 à 10 000 000).
    pub forward_messages_per_day: Option<i64>,
    /// Installation seulement : délais entre deux essais, en minutes (le dernier se répète).
    pub retry_intervals: Option<Vec<i64>>,
    /// Installation seulement : décalage aléatoire des délais, en pour cent (0 à 50).
    pub retry_jitter_percent: Option<i64>,
    /// Installation seulement : âge en file qui donne l'avis de retard, en heures (1 à 72).
    pub delay_notice_hours: Option<i64>,
    /// Installation seulement : durée de vie d'un envoi en file, en heures (1 à 720).
    pub expire_hours: Option<i64>,
    /// Filtres Sieve : scripts par compte (1 à 256).
    pub sieve_max_scripts: Option<i64>,
    /// Filtres Sieve : taille d'un script, en octets (1 Kio à 1 Mio).
    pub sieve_max_script_bytes: Option<i64>,
    /// Filtres Sieve : volume des scripts d'un compte, en octets (64 Kio à 16 Mio).
    pub sieve_max_total_bytes: Option<i64>,
    /// Filtres Sieve : redirections par message (0 à 10).
    pub sieve_max_redirects: Option<i64>,
    /// Filtres Sieve : redirection hors des domaines de l'installation permise (organisation).
    pub sieve_redirect_external: Option<bool>,
    /// Filtres Sieve : délai minimal entre deux réponses d'absence à un même expéditeur, en
    /// secondes (1 h à 30 jours).
    pub sieve_vacation_min_seconds: Option<i64>,
    /// Filtres Sieve : durée maximale d'un identifiant déjà vu, en secondes (1 h à 30 jours).
    pub sieve_duplicate_max_seconds: Option<i64>,
    /// Installation seulement : conservation des rapports reçus, en jours (30 à 400).
    pub report_retention_days: Option<i64>,
    /// Rapports reçus par domaine et par jour UTC (1 à 100 000).
    pub reports_per_domain_per_day: Option<i64>,
    /// Installation seulement : messages de rapport émis par jour UTC (1 à 1 000 000).
    pub report_messages_per_day: Option<i64>,
    /// Installation seulement : scelleurs ARC de confiance (0 à 50 domaines).
    pub arc_trusted_sealers: Option<Vec<String>>,
    /// Champs à effacer.
    pub clear: Vec<String>,
}
