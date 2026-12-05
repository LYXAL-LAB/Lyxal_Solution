-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_report
-- MODULE : lyxal_mail
-- RÔLE   : Rapports DMARC agrégés et TLS SMTP reçus sur les adresses de rapport d'un domaine
-- ============================================================================
-- Sous-lot 7a (plan du lot 7, §6, §12.1). Un rapport reçu par domaine de courrier, d'identifiant
-- mail_report:r<UUID v7 sans tirets>, ouvert par fn::mail_report_open, rempli par lots de lignes
-- (mail_report_row, fn::mail_report_rows) et clos par fn::mail_report_close (mail.report.received).
-- Idempotence (décision W6 et §17.1) : report_key, empreinte BLAKE3 du domaine, de la sorte, du nom
-- de l'émetteur en minuscules et de son identifiant de rapport, unique : un rapport déjà clos rend
-- duplicate sans rien écrire. Écriture réservée à la session système et au compte de service ;
-- lecture : droit mail.report.read de l'organisation du domaine (question Q15). Conservé
-- report_retention_days (180 jours par défaut, question Q11), puis retiré avec ses lignes par la
-- maintenance (fn::mail_report_purge) ; un rapport resté ouvert plus d'une heure (lecture
-- interrompue) est retiré de même. Aucune adresse IP ici : elles ne sont que dans les lignes.

DEFINE TABLE OVERWRITE mail_report
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::mail_can({ action: "report", tenant: tenant }) OR fn::mail_can({ action: "worker" })
        FOR create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Rapports DMARC agrégés et TLS SMTP reçus sur les adresses de rapport d'un domaine";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_report
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation du domaine";

DEFINE FIELD OVERWRITE domain ON TABLE mail_report
    TYPE record<mail_domain>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Domaine de courrier dont l'adresse de rapport a reçu le rapport (domaine de la politique)";

DEFINE FIELD OVERWRITE kind ON TABLE mail_report
    TYPE string
    READONLY
    ASSERT $value IN ["dmarc", "tls"]
    COMMENT "Sorte : dmarc (RFC 7489, RFC 9990) ou tls (RFC 8460)";

DEFINE FIELD OVERWRITE report_key ON TABLE mail_report
    TYPE string
    READONLY
    ASSERT string::len($value) = 64 AND string::is_hexadecimal($value)
    COMMENT "Clé d'idempotence (fn::mail_report_key) : BLAKE3 du domaine, de la sorte, du nom de l'émetteur en minuscules et de son identifiant de rapport";

DEFINE FIELD OVERWRITE reporter ON TABLE mail_report
    TYPE object
    READONLY
    COMMENT "Émetteur du rapport, tel qu'il se nomme";
DEFINE FIELD OVERWRITE reporter.org_name ON TABLE mail_report TYPE string ASSERT string::len($value) >= 1 AND string::len($value) <= 256;
DEFINE FIELD OVERWRITE reporter.contact ON TABLE mail_report TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 254;
DEFINE FIELD OVERWRITE reporter.report_id ON TABLE mail_report TYPE string ASSERT string::len($value) >= 1 AND string::len($value) <= 256;

DEFINE FIELD OVERWRITE period ON TABLE mail_report
    TYPE object
    READONLY
    ASSERT $value.end > $value.begin AND $value.end - $value.begin >= 1h AND $value.end - $value.begin <= 7d
    COMMENT "Période couverte par le rapport (d'une heure à sept jours)";
DEFINE FIELD OVERWRITE period.begin ON TABLE mail_report TYPE datetime;
DEFINE FIELD OVERWRITE period.end ON TABLE mail_report TYPE datetime;

DEFINE FIELD OVERWRITE day ON TABLE mail_report
    TYPE datetime
    VALUE time::floor($this.period.begin, 1d)
    COMMENT "Jour UTC du début de la période (consultation par jour)";

DEFINE FIELD OVERWRITE policy ON TABLE mail_report
    TYPE option<object>
    READONLY
    COMMENT "Politique publiée lue dans un rapport DMARC (p, sp, pct, adkim, aspf) ; NONE pour un rapport TLS";
DEFINE FIELD OVERWRITE policy.p ON TABLE mail_report TYPE option<string> ASSERT $value IS NONE OR $value IN ["none", "quarantine", "reject"];
DEFINE FIELD OVERWRITE policy.sp ON TABLE mail_report TYPE option<string> ASSERT $value IS NONE OR $value IN ["none", "quarantine", "reject"];
DEFINE FIELD OVERWRITE policy.pct ON TABLE mail_report TYPE option<int> ASSERT $value IS NONE OR ($value >= 0 AND $value <= 100);
DEFINE FIELD OVERWRITE policy.adkim ON TABLE mail_report TYPE option<string> ASSERT $value IS NONE OR $value IN ["r", "s"];
DEFINE FIELD OVERWRITE policy.aspf ON TABLE mail_report TYPE option<string> ASSERT $value IS NONE OR $value IN ["r", "s"];

DEFINE FIELD OVERWRITE authenticated ON TABLE mail_report
    TYPE bool
    READONLY
    COMMENT "Message du rapport authentifié (DMARC pass de son expéditeur) ; faux : rangé quand même, marqué (plan §6.2)";

DEFINE FIELD OVERWRITE state ON TABLE mail_report
    TYPE string
    DEFAULT "open"
    ASSERT $value IN ["open", "closed"]
    COMMENT "État : open (lignes en cours d'écriture), closed (complet, consultable) ; jamais rouvert (garde)";

DEFINE FIELD OVERWRITE rows_expected ON TABLE mail_report
    TYPE int
    READONLY
    ASSERT $value >= 0 AND $value <= 100000
    COMMENT "Lignes annoncées à l'ouverture (100 000 au plus) ; la clôture exige qu'elles soient toutes écrites";

DEFINE FIELD OVERWRITE rows ON TABLE mail_report
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0 AND $value <= $this.rows_expected
    COMMENT "Lignes écrites (rang suivant la dernière écrite)";

DEFINE FIELD OVERWRITE messages ON TABLE mail_report
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Messages (DMARC) ou sessions (TLS) du rapport, calculés à la clôture depuis les lignes";

DEFINE FIELD OVERWRITE failures ON TABLE mail_report
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0 AND $value <= $this.messages
    COMMENT "Messages en échec DMARC (ni DKIM ni SPF alignés) ou sessions TLS en échec, calculés à la clôture";

DEFINE FIELD OVERWRITE received_at ON TABLE mail_report
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Réception (ouverture)";

DEFINE FIELD OVERWRITE closed_at ON TABLE mail_report
    TYPE option<datetime>
    COMMENT "Clôture";

DEFINE INDEX OVERWRITE mail_report_key ON TABLE mail_report FIELDS report_key UNIQUE;
DEFINE INDEX OVERWRITE mail_report_domain_day ON TABLE mail_report FIELDS domain, day;
DEFINE INDEX OVERWRITE mail_report_domain_received ON TABLE mail_report FIELDS domain, received_at;
DEFINE INDEX OVERWRITE mail_report_state_received ON TABLE mail_report FIELDS state, received_at;
