// SPDX-License-Identifier: AGPL-3.0-only

//! Rapports DMARC et TLS reçus (`fn::mail_report_*`, sous-lot 7a) : inscription par la session
//! système de l'hôte ou le compte de service (ouverture, lignes par lots, clôture), consultation
//! sous `mail.report.read`, purge.

use lyxal_surreal::SurrealValue;

use super::reception::ReportKind;
use super::types::{MailDatetime, MailRecordId};

/// Émetteur d'un rapport.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct ReportReporter {
    /// Nom de l'organisation émettrice (256 caractères).
    pub org_name: String,
    /// Adresse de contact (254 caractères).
    pub contact: Option<String>,
    /// Identifiant du rapport chez l'émetteur (256 caractères).
    pub report_id: String,
}

/// Période couverte par un rapport (d'une heure à sept jours).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct ReportPeriod {
    /// Début.
    pub begin: MailDatetime,
    /// Fin.
    pub end: MailDatetime,
}

/// Politique DMARC publiée vue par l'émetteur.
#[derive(Debug, Clone, Default, PartialEq, Eq, SurrealValue)]
pub struct ReportPolicy {
    /// `p` : `none`, `quarantine`, `reject`.
    pub p: Option<String>,
    /// `sp` : `none`, `quarantine`, `reject`.
    pub sp: Option<String>,
    /// `pct` (0 à 100).
    pub pct: Option<i64>,
    /// `adkim` : `r` ou `s`.
    pub adkim: Option<String>,
    /// `aspf` : `r` ou `s`.
    pub aspf: Option<String>,
}

/// Paramètres de `fn::mail_report_open`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReportOpenParams {
    /// Domaine de courrier de l'adresse de rapport (`mail_domain:<clé>`).
    pub domain: String,
    /// Sorte du rapport.
    pub kind: ReportKind,
    /// Émetteur.
    pub reporter: ReportReporter,
    /// Période couverte.
    pub period: ReportPeriod,
    /// Politique publiée (DMARC seulement).
    pub policy: Option<ReportPolicy>,
    /// Message du rapport authentifié par DMARC à sa réception.
    pub authenticated: bool,
    /// Lignes annoncées (0 à 100 000).
    pub rows_expected: i64,
}

/// État d'un rapport à son ouverture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum ReportOpenState {
    /// Rapport ouvert (nouveau, ou repris après une lecture interrompue) : lignes à écrire.
    Open,
    /// Rapport déjà inscrit et clos : rien n'est écrit.
    Duplicate,
    /// Rapports du domaine pour le jour UTC atteints : rien n'est écrit.
    Limited,
}

/// Résultat de `fn::mail_report_open`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct ReportOpened {
    /// Rapport (absent : limite atteinte).
    pub report: Option<MailRecordId>,
    /// État.
    pub state: ReportOpenState,
}

/// Résultat DKIM d'une ligne DMARC (vu par l'émetteur).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct DmarcDkimAuth {
    /// Domaine signataire.
    pub domain: Option<String>,
    /// Sélecteur.
    pub selector: Option<String>,
    /// Résultat : `none`, `pass`, `fail`, `policy`, `neutral`, `temperror`, `permerror`.
    pub result: String,
}

/// Résultat SPF d'une ligne DMARC (vu par l'émetteur).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct DmarcSpfAuth {
    /// Domaine contrôlé.
    pub domain: Option<String>,
    /// Identité : `helo`, `mfrom`, `unspecified`.
    pub scope: String,
    /// Résultat : `none`, `neutral`, `pass`, `fail`, `softfail`, `temperror`, `permerror`.
    pub result: String,
}

/// Résultats d'authentification d'une ligne DMARC (5 DKIM et 1 SPF au plus).
#[derive(Debug, Clone, Default, PartialEq, Eq, SurrealValue)]
pub struct DmarcRowAuth {
    /// DKIM.
    pub dkim: Vec<DmarcDkimAuth>,
    /// SPF.
    pub spf: Vec<DmarcSpfAuth>,
}

/// Ligne d'un rapport DMARC.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct DmarcReportRow {
    /// Adresse IP du serveur d'envoi.
    pub source_ip: Option<String>,
    /// Messages.
    pub count: i64,
    /// Action appliquée : `none`, `pass`, `quarantine`, `reject`, `unspecified`.
    pub disposition: String,
    /// DKIM aligné : `pass`, `fail`, `unspecified`.
    pub dkim: String,
    /// SPF aligné : `pass`, `fail`, `unspecified`.
    pub spf: String,
    /// Domaine du champ `From` (255 caractères).
    pub header_from: Option<String>,
    /// Domaine de l'enveloppe (255 caractères).
    pub envelope_from: Option<String>,
    /// Résultats d'authentification.
    pub auth: DmarcRowAuth,
}

/// Échec détaillé d'une ligne TLS.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct TlsFailureDetail {
    /// Type d'échec (RFC 8460 §4.3).
    pub result_type: String,
    /// Adresse IP du serveur d'envoi.
    pub sending_ip: Option<String>,
    /// Nom du MX joint.
    pub receiving_mx: Option<String>,
    /// Adresse IP du MX joint.
    pub receiving_ip: Option<String>,
    /// Sessions en échec.
    pub count: i64,
}

/// Ligne d'un rapport TLS (une politique).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct TlsReportRow {
    /// Type de politique : `tlsa`, `sts`, `no-policy-found`, `other`.
    pub policy_type: String,
    /// Domaine de la politique.
    pub policy_domain: Option<String>,
    /// MX de la politique (32 au plus).
    pub mx_host: Vec<String>,
    /// Sessions réussies.
    pub success: i64,
    /// Sessions en échec.
    pub failure: i64,
    /// Échecs détaillés (1 000 au plus).
    pub details: Vec<TlsFailureDetail>,
}

/// Paramètres de `fn::mail_report_rows` pour un rapport DMARC.
#[derive(Debug, Clone, SurrealValue)]
pub struct DmarcRowsParams {
    /// Rapport ouvert (`mail_report:<clé>`).
    pub report: String,
    /// Rang de la première ligne.
    pub offset: i64,
    /// Lignes (1 à 500).
    pub rows: Vec<DmarcReportRow>,
}

/// Paramètres de `fn::mail_report_rows` pour un rapport TLS.
#[derive(Debug, Clone, SurrealValue)]
pub struct TlsRowsParams {
    /// Rapport ouvert (`mail_report:<clé>`).
    pub report: String,
    /// Rang de la première ligne.
    pub offset: i64,
    /// Lignes (1 à 500).
    pub rows: Vec<TlsReportRow>,
}

/// Résultat de `fn::mail_report_rows`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct ReportRowsAdded {
    /// Lignes du lot.
    pub added: i64,
}

/// Paramètres de `fn::mail_report_close`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReportCloseParams {
    /// Rapport ouvert (`mail_report:<clé>`).
    pub report: String,
}

/// Résultat de `fn::mail_report_close`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct ReportClosed {
    /// Rapport clos.
    pub report: MailRecordId,
    /// Messages (DMARC) ou sessions (TLS).
    pub messages: i64,
    /// En échec.
    pub failures: i64,
}

/// Paramètres de `fn::mail_report_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReportListParams {
    /// Domaine (`mail_domain:<clé>`).
    pub domain: String,
    /// Sorte (absente : toutes).
    pub kind: Option<ReportKind>,
    /// Début de la période (jour du début du rapport).
    pub from: MailDatetime,
    /// Fin de la période (400 jours au plus après le début).
    pub to: MailDatetime,
    /// Curseur : dernier rapport de la page précédente (`mail_report:<clé>`).
    pub after: Option<String>,
    /// Rapports au plus (50 par défaut, 200 au plus).
    pub limit: Option<i64>,
}

/// Rapport d'une liste.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct ReportItem {
    /// Rapport.
    pub report: MailRecordId,
    /// Sorte.
    pub kind: ReportKind,
    /// Émetteur.
    pub reporter: ReportReporter,
    /// Période.
    pub period: ReportPeriod,
    /// Messages (DMARC) ou sessions (TLS).
    pub messages: i64,
    /// En échec.
    pub failures: i64,
    /// Message du rapport authentifié par DMARC.
    pub authenticated: bool,
    /// Réception.
    pub received_at: MailDatetime,
}

/// Résultat de `fn::mail_report_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReportList {
    /// Rapports clos, par ordre de réception.
    pub items: Vec<ReportItem>,
    /// Curseur de la page suivante, absent à la fin.
    pub next: Option<MailRecordId>,
}

/// Paramètres de `fn::mail_report_get`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReportGetParams {
    /// Rapport clos (`mail_report:<clé>`).
    pub report: String,
    /// Curseur : rang de la dernière ligne de la page précédente.
    pub rows_after: Option<i64>,
    /// Lignes au plus (500 par défaut, 2 000 au plus).
    pub rows_limit: Option<i64>,
}

/// Fiche d'un rapport clos.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct ReportHeader {
    /// Rapport.
    pub id: MailRecordId,
    /// Organisation.
    pub tenant: MailRecordId,
    /// Domaine.
    pub domain: MailRecordId,
    /// Sorte.
    pub kind: ReportKind,
    /// Émetteur.
    pub reporter: ReportReporter,
    /// Période.
    pub period: ReportPeriod,
    /// Message du rapport authentifié par DMARC.
    pub authenticated: bool,
    /// Messages (DMARC) ou sessions (TLS).
    pub messages: i64,
    /// En échec.
    pub failures: i64,
    /// Lignes.
    pub rows: i64,
    /// Réception.
    pub received_at: MailDatetime,
    /// Clôture.
    pub closed_at: Option<MailDatetime>,
}

/// Ligne rangée d'un rapport : champs communs, puis ceux de sa sorte (les autres absents).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct StoredReportRow {
    /// Ligne.
    pub id: MailRecordId,
    /// Rang dans le rapport.
    pub rank: i64,
    /// Messages (DMARC) ou sessions (TLS).
    pub messages: i64,
    /// En échec (DMARC : ni DKIM ni SPF alignés).
    pub failures: i64,
    /// DMARC : adresse IP du serveur d'envoi.
    pub source_ip: Option<String>,
    /// DMARC : action appliquée.
    pub disposition: Option<String>,
    /// DMARC : DKIM aligné.
    pub dkim: Option<String>,
    /// DMARC : SPF aligné.
    pub spf: Option<String>,
    /// DMARC : domaine du champ `From`.
    pub header_from: Option<String>,
    /// DMARC : domaine de l'enveloppe.
    pub envelope_from: Option<String>,
    /// DMARC : résultats d'authentification.
    pub auth: Option<DmarcRowAuth>,
    /// TLS : type de politique.
    pub policy_type: Option<String>,
    /// TLS : domaine de la politique.
    pub policy_domain: Option<String>,
    /// TLS : MX de la politique.
    pub mx_host: Option<Vec<String>>,
    /// TLS : sessions réussies.
    pub success: Option<i64>,
    /// TLS : sessions en échec.
    pub failure: Option<i64>,
    /// TLS : échecs détaillés.
    pub details: Option<Vec<TlsFailureDetail>>,
}

/// Résultat de `fn::mail_report_get`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReportDetail {
    /// Fiche.
    pub report: ReportHeader,
    /// Politique publiée (DMARC).
    pub policy: Option<ReportPolicy>,
    /// Lignes de la page, par rang.
    pub rows: Vec<StoredReportRow>,
    /// Curseur de la page suivante (rang), absent à la fin.
    pub next: Option<i64>,
}

/// Paramètres de `fn::mail_report_summary`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReportSummaryParams {
    /// Domaine (`mail_domain:<clé>`).
    pub domain: String,
    /// Début de la période.
    pub from: MailDatetime,
    /// Fin de la période (90 jours au plus après le début).
    pub to: MailDatetime,
}

/// Sommes d'un jour UTC.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct ReportDay {
    /// Jour (début de la période des rapports).
    pub day: MailDatetime,
    /// Messages et sessions.
    pub messages: i64,
    /// Messages DMARC alignés.
    pub dmarc_pass: i64,
    /// Messages DMARC en échec.
    pub dmarc_fail: i64,
    /// Sessions TLS réussies.
    pub tls_success: i64,
    /// Sessions TLS en échec.
    pub tls_failure: i64,
}

/// Source en échec DMARC.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct FailingSource {
    /// Adresse IP du serveur d'envoi.
    pub source_ip: String,
    /// Messages en échec.
    pub messages: i64,
    /// Rapports distincts.
    pub reports: i64,
}

/// Résultat de `fn::mail_report_summary`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReportSummary {
    /// Jours, du plus ancien au plus récent.
    pub days: Vec<ReportDay>,
    /// Sources en échec DMARC (20 au plus), par messages décroissants.
    pub failing_sources: Vec<FailingSource>,
}

/// Paramètres de `fn::mail_report_purge`.
#[derive(Debug, Clone, Copy, Default, SurrealValue)]
pub struct ReportPurgeParams {
    /// Lignes retirées au plus par appel (1 000 par défaut).
    pub limit: Option<i64>,
}

/// Résultat de `fn::mail_report_purge`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, SurrealValue)]
pub struct ReportsPurged {
    /// Rapports retirés.
    pub reports: i64,
    /// Lignes retirées.
    pub rows: i64,
    /// Dont rapports ouverts abandonnés.
    pub open_abandoned: i64,
    /// Comptes des rapports à émettre retirés (7 jours après leur jour, sous-lot 7b).
    pub tallies: i64,
    /// Lots de comptes retirés (2 jours, sous-lot 7b).
    pub batches: i64,
    /// Travaux d'envoi retirés (clos depuis 30 jours, sous-lot 7c).
    pub jobs: i64,
}

/// Clé d'un compte TLS à émettre (RFC 8460 : politique, résultat, détail d'un échec ; jamais
/// d'adresse de courrier).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, SurrealValue)]
pub struct TlsTallyKey {
    /// Type de politique : `tlsa` (DANE), `sts` ou `no-policy-found`.
    pub policy_type: String,
    /// Identifiant de la politique : `id=` de la politique MTA-STS, empreinte des TLSA (DANE).
    pub policy_id: Option<String>,
    /// `success`, ou type d'échec de la RFC 8460.
    pub result: String,
    /// MX joint (échec seulement).
    pub receiving_mx: Option<String>,
    /// Adresse du MX (échec seulement, forme canonique).
    pub receiving_ip: Option<String>,
    /// Adresse de notre nœud (échec seulement, forme canonique).
    pub sending_ip: Option<String>,
}

/// Compte d'un lot (`fn::mail_report_tally_flush`).
#[derive(Debug, Clone, SurrealValue)]
pub struct TallyItem {
    /// Jour UTC.
    pub day: MailDatetime,
    /// Domaine destinataire extérieur, en minuscules.
    pub domain: String,
    /// Clé du compte.
    pub key: TlsTallyKey,
    /// Connexions comptées (1 au moins).
    pub count: i64,
    /// Lignes de la politique MTA-STS vue (40 au plus).
    pub policy: Option<Vec<String>>,
}

/// Paramètres de `fn::mail_report_tally_flush`.
#[derive(Debug, Clone, SurrealValue)]
pub struct TallyFlushParams {
    /// Identifiant du lot (32 caractères hexadécimaux tirés par `OsRng`).
    pub batch: String,
    /// Sorte : `tls` (sous-lot 7b).
    pub kind: String,
    /// Comptes (1 à 500).
    pub items: Vec<TallyItem>,
}

/// Résultat de `fn::mail_report_tally_flush`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct TallyFlushResult {
    /// Comptes ajoutés.
    pub applied: i64,
    /// Lot déjà ajouté : rien n'a été compté.
    pub duplicate: bool,
    /// Travaux d'envoi ouverts ou tenus par le lot (sous-lot 7c).
    pub jobs: i64,
}

/// Résultat DKIM brut d'un compte DMARC (RFC 7489 annexe C, `auth_results/dkim`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, SurrealValue)]
pub struct DmarcTallyDkim {
    /// Domaine signataire (`d=`), en minuscules.
    pub domain: String,
    /// Sélecteur (`s=`).
    pub selector: Option<String>,
    /// `none`, `pass`, `fail`, `policy`, `neutral`, `temperror`, `permerror`.
    pub result: String,
}

/// Résultat SPF brut d'un compte DMARC (`auth_results/spf`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, SurrealValue)]
pub struct DmarcTallySpf {
    /// Domaine contrôlé (MAIL FROM, ou HELO pour un expéditeur vide), en minuscules.
    pub domain: String,
    /// Identité : `mfrom` ou `helo`.
    pub scope: String,
    /// `none`, `neutral`, `pass`, `fail`, `softfail`, `temperror`, `permerror`.
    pub result: String,
}

/// Résultats bruts d'un compte DMARC (5 signatures DKIM au plus).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord, SurrealValue)]
pub struct DmarcTallyAuth {
    /// Signatures DKIM.
    pub dkim: Vec<DmarcTallyDkim>,
    /// SPF.
    pub spf: Option<DmarcTallySpf>,
}

/// Clé d'un compte DMARC à émettre (RFC 7489 annexe C : source, identifiants, politique
/// appliquée, résultats ; jamais d'adresse de courrier ni de partie locale).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, SurrealValue)]
pub struct DmarcTallyKey {
    /// Adresse IP du serveur d'envoi (forme canonique).
    pub source_ip: String,
    /// Domaine du champ `From`.
    pub header_from: String,
    /// Domaine de l'enveloppe (MAIL FROM, ou HELO pour un expéditeur vide).
    pub envelope_from: Option<String>,
    /// Disposition appliquée : `none`, `quarantine`, `reject`.
    pub disposition: String,
    /// DKIM aligné (résultat DMARC) : `pass` ou `fail`.
    pub dkim: String,
    /// SPF aligné (résultat DMARC) : `pass` ou `fail`.
    pub spf: String,
    /// Résultats bruts.
    pub auth: DmarcTallyAuth,
    /// Dérogation de la politique locale (sous-lot 7d) : commentaire de la raison
    /// `local_policy` (`arc=pass as[i].d=… as[i].s=…`, 512 octets au plus).
    pub reason: Option<String>,
}

/// Politique DMARC publiée, notée sur le travail d'envoi (`policy_published` du rapport).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct DmarcPublished {
    /// `p` : `none`, `quarantine`, `reject`.
    pub p: String,
    /// `sp`.
    pub sp: Option<String>,
    /// `pct` (0 à 100).
    pub pct: i64,
    /// `adkim` : `r` ou `s`.
    pub adkim: String,
    /// `aspf` : `r` ou `s`.
    pub aspf: String,
    /// Adresses `rua` (1 à 8, telles que publiées).
    pub rua: Vec<String>,
}

/// Compte DMARC d'un lot (`fn::mail_report_tally_flush`, sorte `dmarc`).
#[derive(Debug, Clone, SurrealValue)]
pub struct DmarcTallyItem {
    /// Jour UTC.
    pub day: MailDatetime,
    /// Domaine de la politique DMARC, en minuscules.
    pub domain: String,
    /// Clé du compte.
    pub key: DmarcTallyKey,
    /// Messages comptés (1 au moins).
    pub count: i64,
    /// Politique publiée vue.
    pub policy: DmarcPublished,
}

/// Paramètres de `fn::mail_report_tally_flush` pour des comptes DMARC.
#[derive(Debug, Clone, SurrealValue)]
pub struct DmarcTallyFlushParams {
    /// Identifiant du lot (32 caractères hexadécimaux tirés par `OsRng`).
    pub batch: String,
    /// Sorte : `dmarc`.
    pub kind: String,
    /// Comptes (1 à 500).
    pub items: Vec<DmarcTallyItem>,
}

/// Paramètres de `fn::mail_report_due`.
#[derive(Debug, Clone, Copy, Default, SurrealValue)]
pub struct ReportDueParams {
    /// Travaux au plus (100 par défaut, 500 au plus).
    pub limit: Option<i64>,
}

/// Travail d'envoi dû.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReportJob {
    /// Clé du travail (`<sorte>_<AAAAMMJJ>_<domaine>`).
    pub job: String,
    /// Sorte.
    pub kind: ReportKind,
    /// Domaine de la politique.
    pub domain: String,
    /// Jour UTC couvert.
    pub day: MailDatetime,
    /// DMARC : dernière politique publiée vue.
    pub policy: Option<DmarcPublished>,
    /// Essais déjà comptés.
    pub attempts: i64,
}

/// Résultat de `fn::mail_report_due`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReportDue {
    /// Travaux dus, les plus anciens d'abord.
    pub jobs: Vec<ReportJob>,
}

/// Paramètres de `fn::mail_report_rows_read`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReportRowsReadParams {
    /// Clé du travail.
    pub job: String,
    /// Clé du dernier compte de la page précédente.
    pub after: Option<String>,
    /// Comptes au plus (1 000).
    pub limit: Option<i64>,
}

/// Clé d'un compte relu (champs TLS ou DMARC selon la sorte du travail).
#[derive(Debug, Clone, Default, PartialEq, Eq, SurrealValue)]
pub struct StoredTallyKey {
    /// TLS : type de politique.
    pub policy_type: Option<String>,
    /// TLS : identifiant de la politique.
    pub policy_id: Option<String>,
    /// TLS : résultat.
    pub result: Option<String>,
    /// TLS : MX joint.
    pub receiving_mx: Option<String>,
    /// TLS : adresse du MX.
    pub receiving_ip: Option<String>,
    /// TLS : adresse de notre nœud.
    pub sending_ip: Option<String>,
    /// DMARC : adresse IP source.
    pub source_ip: Option<String>,
    /// DMARC : domaine `From`.
    pub header_from: Option<String>,
    /// DMARC : domaine de l'enveloppe.
    pub envelope_from: Option<String>,
    /// DMARC : disposition appliquée.
    pub disposition: Option<String>,
    /// DMARC : DKIM aligné.
    pub dkim: Option<String>,
    /// DMARC : SPF aligné.
    pub spf: Option<String>,
    /// DMARC : résultats bruts.
    pub auth: Option<DmarcTallyAuth>,
    /// DMARC : commentaire de la dérogation `local_policy` (sous-lot 7d).
    pub reason: Option<String>,
}

/// Compte relu d'un travail.
#[derive(Debug, Clone, SurrealValue)]
pub struct EmittedRow {
    /// Clé.
    pub key: StoredTallyKey,
    /// Connexions ou messages.
    pub count: i64,
    /// TLS : lignes de la politique.
    pub policy: Option<Vec<String>>,
}

/// Résultat de `fn::mail_report_rows_read`.
#[derive(Debug, Clone, SurrealValue)]
pub struct EmittedRows {
    /// Comptes de la page.
    pub rows: Vec<EmittedRow>,
    /// Clé à passer en `after` (absente : dernière page).
    pub next: Option<String>,
}

/// Paramètres de `fn::mail_report_sent`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReportSentParams {
    /// Clé du travail.
    pub job: String,
    /// Issue : `sent`, `skipped` ou `failed`.
    pub outcome: String,
    /// Destinations servies (2 au plus).
    pub destinations: i64,
    /// Envois de la file déposés.
    pub submissions: Vec<String>,
}

/// Résultat de `fn::mail_report_sent`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ReportSentResult {
    /// Clé du travail.
    pub job: String,
    /// État : `pending` (repris dans une heure), `sent`, `skipped`, `failed`.
    pub state: String,
    /// Essais comptés.
    pub attempts: i64,
}
