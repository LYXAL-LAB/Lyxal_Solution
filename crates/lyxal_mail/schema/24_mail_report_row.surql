-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_report_row
-- MODULE : lyxal_mail
-- RÔLE   : Lignes d'un rapport reçu (source DMARC, ou politique TLS)
-- ============================================================================
-- Sous-lot 7a (plan du lot 7, §12.1). Une ligne par élément record d'un rapport DMARC (source
-- d'envoi, nombre, résultats alignés et bruts) ou par politique d'un rapport TLS (sorte, domaine,
-- MX, sessions réussies et en échec, détails des échecs), d'identifiant
-- mail_report_row:⟨<clé du rapport>_<10^6 + rang>⟩ : une ligne réécrite après une lecture
-- interrompue retombe sur le même identifiant (INSERT IGNORE). messages et failures sont calculés
-- à l'écriture (DMARC : count, et count si ni DKIM ni SPF ne passent alignés ; TLS : sessions
-- réussies et en échec, et sessions en échec) et sommés à la clôture. Les adresses IP d'envoi
-- (de tiers comme des nôtres) ne sont rangées qu'ici, lisibles du seul droit mail.report.read,
-- jamais dans un événement ni au journal (plan §6.3). Retirées avec leur rapport.

DEFINE TABLE OVERWRITE mail_report_row
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::mail_can({ action: "report", tenant: tenant }) OR fn::mail_can({ action: "worker" })
        FOR create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Lignes d'un rapport reçu (source DMARC, ou politique TLS)";

DEFINE FIELD OVERWRITE report ON TABLE mail_report_row
    TYPE record<mail_report>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Rapport de la ligne";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_report_row
    TYPE record<auth_organization>
    READONLY
    COMMENT "Organisation du domaine (recopiée du rapport)";

DEFINE FIELD OVERWRITE domain ON TABLE mail_report_row
    TYPE record<mail_domain>
    READONLY
    COMMENT "Domaine du rapport (recopié)";

DEFINE FIELD OVERWRITE kind ON TABLE mail_report_row
    TYPE string
    READONLY
    ASSERT $value IN ["dmarc", "tls"]
    COMMENT "Sorte du rapport (recopiée)";

DEFINE FIELD OVERWRITE day ON TABLE mail_report_row
    TYPE datetime
    READONLY
    COMMENT "Jour UTC du début de la période du rapport (recopié)";

DEFINE FIELD OVERWRITE rank ON TABLE mail_report_row
    TYPE int
    READONLY
    ASSERT $value >= 0 AND $value < 100000
    COMMENT "Rang de la ligne dans le rapport, à partir de 0";

DEFINE FIELD OVERWRITE messages ON TABLE mail_report_row
    TYPE int
    READONLY
    ASSERT $value >= 0
    COMMENT "Messages (DMARC : count) ou sessions (TLS : réussies et en échec) de la ligne";

DEFINE FIELD OVERWRITE failures ON TABLE mail_report_row
    TYPE int
    READONLY
    ASSERT $value >= 0 AND $value <= $this.messages
    COMMENT "Messages en échec DMARC (ni DKIM ni SPF alignés) ou sessions TLS en échec de la ligne";

-- Rapport DMARC : élément record (RFC 7489 annexe C, RFC 9990)

DEFINE FIELD OVERWRITE source_ip ON TABLE mail_report_row
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR string::len($value) <= 45
    COMMENT "DMARC : adresse IP d'envoi (texte normalisé) ; NONE si absente ou illisible";

DEFINE FIELD OVERWRITE disposition ON TABLE mail_report_row
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR $value IN ["none", "pass", "quarantine", "reject", "unspecified"]
    COMMENT "DMARC : action appliquée par l'émetteur";

DEFINE FIELD OVERWRITE dkim ON TABLE mail_report_row
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR $value IN ["pass", "fail", "unspecified"]
    COMMENT "DMARC : DKIM aligné";

DEFINE FIELD OVERWRITE spf ON TABLE mail_report_row
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR $value IN ["pass", "fail", "unspecified"]
    COMMENT "DMARC : SPF aligné";

DEFINE FIELD OVERWRITE header_from ON TABLE mail_report_row
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR string::len($value) <= 255
    COMMENT "DMARC : domaine du champ From";

DEFINE FIELD OVERWRITE envelope_from ON TABLE mail_report_row
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR string::len($value) <= 255
    COMMENT "DMARC : domaine de l'expéditeur de l'enveloppe";

DEFINE FIELD OVERWRITE auth ON TABLE mail_report_row
    TYPE option<object>
    READONLY
    COMMENT "DMARC : résultats bruts avant alignement (5 signatures DKIM et 1 contrôle SPF au plus)";
DEFINE FIELD OVERWRITE auth.dkim ON TABLE mail_report_row TYPE array<object> ASSERT array::len($value) <= 5;
DEFINE FIELD OVERWRITE auth.dkim[*].domain ON TABLE mail_report_row TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 255;
DEFINE FIELD OVERWRITE auth.dkim[*].selector ON TABLE mail_report_row TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 255;
DEFINE FIELD OVERWRITE auth.dkim[*].result ON TABLE mail_report_row TYPE string ASSERT $value IN ["none", "pass", "fail", "policy", "neutral", "temperror", "permerror"];
DEFINE FIELD OVERWRITE auth.spf ON TABLE mail_report_row TYPE array<object> ASSERT array::len($value) <= 1;
DEFINE FIELD OVERWRITE auth.spf[*].domain ON TABLE mail_report_row TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 255;
DEFINE FIELD OVERWRITE auth.spf[*].scope ON TABLE mail_report_row TYPE string ASSERT $value IN ["helo", "mfrom", "unspecified"];
DEFINE FIELD OVERWRITE auth.spf[*].result ON TABLE mail_report_row TYPE string ASSERT $value IN ["none", "neutral", "pass", "fail", "softfail", "temperror", "permerror"];

-- Rapport TLS : élément de policies (RFC 8460 §4)

DEFINE FIELD OVERWRITE policy_type ON TABLE mail_report_row
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR $value IN ["tlsa", "sts", "no-policy-found", "other"]
    COMMENT "TLS : sorte de politique appliquée par l'émetteur";

DEFINE FIELD OVERWRITE policy_domain ON TABLE mail_report_row
    TYPE option<string>
    READONLY
    ASSERT $value IS NONE OR string::len($value) <= 255
    COMMENT "TLS : domaine de la politique";

DEFINE FIELD OVERWRITE mx_host ON TABLE mail_report_row
    TYPE option<array<string>>
    READONLY
    ASSERT $value IS NONE OR (array::len($value) <= 32 AND array::all($value, |$h| string::len($h) <= 255))
    COMMENT "TLS : modèles d'hôtes MX d'une politique MTA-STS (32 premiers)";

DEFINE FIELD OVERWRITE success ON TABLE mail_report_row
    TYPE option<int>
    READONLY
    ASSERT $value IS NONE OR $value >= 0
    COMMENT "TLS : sessions établies";

DEFINE FIELD OVERWRITE failure ON TABLE mail_report_row
    TYPE option<int>
    READONLY
    ASSERT $value IS NONE OR $value >= 0
    COMMENT "TLS : sessions en échec";

DEFINE FIELD OVERWRITE details ON TABLE mail_report_row
    TYPE option<array<object>>
    READONLY
    ASSERT $value IS NONE OR array::len($value) <= 1000
    COMMENT "TLS : échecs regroupés (1 000 au plus)";
DEFINE FIELD OVERWRITE details[*].result_type ON TABLE mail_report_row TYPE string ASSERT $value IN ["starttls-not-supported", "certificate-host-mismatch", "certificate-expired", "certificate-not-trusted", "validation-failure", "tlsa-invalid", "dnssec-invalid", "dane-required", "sts-policy-fetch-error", "sts-policy-invalid", "sts-webpki-invalid", "other"];
DEFINE FIELD OVERWRITE details[*].sending_ip ON TABLE mail_report_row TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 45;
DEFINE FIELD OVERWRITE details[*].receiving_mx ON TABLE mail_report_row TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 255;
DEFINE FIELD OVERWRITE details[*].receiving_ip ON TABLE mail_report_row TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 45;
DEFINE FIELD OVERWRITE details[*].count ON TABLE mail_report_row TYPE int ASSERT $value >= 0;

DEFINE INDEX OVERWRITE mail_report_row_report ON TABLE mail_report_row FIELDS report, rank;
DEFINE INDEX OVERWRITE mail_report_row_domain_day ON TABLE mail_report_row FIELDS domain, day;
DEFINE INDEX OVERWRITE mail_report_row_domain_source ON TABLE mail_report_row FIELDS domain, source_ip;
