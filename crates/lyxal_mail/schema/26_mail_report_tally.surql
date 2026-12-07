-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_report_tally
-- MODULE : lyxal_mail
-- RÔLE   : Comptes des rapports que l'installation émet (TLS-RPT et DMARC)
-- ============================================================================
-- Sous-lots 7b et 7c (plan du lot 7, §7.1 à §7.3, §12.1 ; décision W11). Comptes tenus en mémoire
-- de chaque nœud (registre du nœud) et ajoutés ici une fois par minute, par lots de 500, par
-- fn::mail_report_tally_flush, qui ouvre aussi le travail d'envoi du jour (mail_report_job).
-- Identifiant mail_report_tally:⟨<sorte>_<jour>_<empreinte BLAKE3 du domaine et de la clé>⟩ :
-- écriture et lecture directes, plages par jour. domain est le domaine de la politique, extérieur
-- (texte) : TLS, domaine destinataire de nos envois ; DMARC, domaine de la politique DMARC d'un
-- message reçu au port 25. key est la clé du compte : TLS, type de politique, identifiant de la
-- politique, résultat, MX, adresses IP du MX et de notre nœud pour un échec (champs de la RFC
-- 8460) ; DMARC, adresse IP source, domaines From et d'enveloppe, disposition appliquée, résultats
-- DMARC alignés, résultats DKIM et SPF bruts (champs de la RFC 7489 annexe C), commentaire d'une
-- dérogation ARC (raison local_policy, sous-lot 7d). Jamais d'adresse de
-- courrier. Retiré sept jours après l'envoi de son rapport par la maintenance (fn::mail_report_purge ;
-- trente jours après son jour au plus). Session système et compte de service seulement.

DEFINE TABLE OVERWRITE mail_report_tally
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Comptes des rapports à émettre (TLS-RPT, DMARC), ajoutés par lots par les nœuds";

DEFINE FIELD OVERWRITE kind ON TABLE mail_report_tally
    TYPE string
    READONLY
    ASSERT $value IN ["tls", "dmarc"]
    COMMENT "Sorte du rapport à émettre : tls (sous-lot 7b), dmarc (sous-lot 7c)";

DEFINE FIELD OVERWRITE day ON TABLE mail_report_tally
    TYPE datetime
    READONLY
    ASSERT $value = time::floor($value, 1d)
    COMMENT "Jour UTC des connexions ou des messages comptés";

DEFINE FIELD OVERWRITE domain ON TABLE mail_report_tally
    TYPE string
    READONLY
    ASSERT string::len($value) >= 1 AND string::len($value) <= 253
    COMMENT "Domaine de la politique, extérieur, en minuscules (TLS : destinataire ; DMARC : domaine de la politique DMARC)";

DEFINE FIELD OVERWRITE key ON TABLE mail_report_tally
    TYPE object
    READONLY
    COMMENT "Clé du compte (TLS : policy_type, policy_id, result, receiving_mx, receiving_ip, sending_ip ; DMARC : source_ip, header_from, envelope_from, disposition, dkim, spf, auth, reason), contrôlée selon la sorte par fn::mail_report_tally_flush";
-- Clé d'un compte TLS (sous-lot 7b)
DEFINE FIELD OVERWRITE key.policy_type ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR $value IN ["tlsa", "sts", "no-policy-found"];
DEFINE FIELD OVERWRITE key.policy_id ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR (string::len($value) >= 1 AND string::len($value) <= 32);
DEFINE FIELD OVERWRITE key.result ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR $value IN ["success", "starttls-not-supported", "certificate-host-mismatch", "certificate-expired", "certificate-not-trusted", "validation-failure", "tlsa-invalid", "dnssec-invalid", "sts-policy-fetch-error", "sts-policy-invalid", "sts-webpki-invalid"];
DEFINE FIELD OVERWRITE key.receiving_mx ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 253;
DEFINE FIELD OVERWRITE key.receiving_ip ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 45;
DEFINE FIELD OVERWRITE key.sending_ip ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 45;
-- Clé d'un compte DMARC (sous-lot 7c)
DEFINE FIELD OVERWRITE key.source_ip ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 45;
DEFINE FIELD OVERWRITE key.header_from ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 253;
DEFINE FIELD OVERWRITE key.envelope_from ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 253;
DEFINE FIELD OVERWRITE key.disposition ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR $value IN ["none", "quarantine", "reject"];
DEFINE FIELD OVERWRITE key.dkim ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR $value IN ["pass", "fail"];
DEFINE FIELD OVERWRITE key.spf ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR $value IN ["pass", "fail"];
DEFINE FIELD OVERWRITE key.auth ON TABLE mail_report_tally TYPE option<object>;
DEFINE FIELD OVERWRITE key.auth.dkim ON TABLE mail_report_tally TYPE option<array<object>> ASSERT $value IS NONE OR array::len($value) <= 5;
DEFINE FIELD OVERWRITE key.auth.dkim[*].domain ON TABLE mail_report_tally TYPE string ASSERT string::len($value) <= 253;
DEFINE FIELD OVERWRITE key.auth.dkim[*].selector ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 253;
DEFINE FIELD OVERWRITE key.auth.dkim[*].result ON TABLE mail_report_tally TYPE string ASSERT $value IN ["none", "pass", "fail", "policy", "neutral", "temperror", "permerror"];
DEFINE FIELD OVERWRITE key.auth.spf ON TABLE mail_report_tally TYPE option<object>;
DEFINE FIELD OVERWRITE key.auth.spf.domain ON TABLE mail_report_tally TYPE string ASSERT string::len($value) <= 253;
DEFINE FIELD OVERWRITE key.auth.spf.scope ON TABLE mail_report_tally TYPE string ASSERT $value IN ["mfrom", "helo"];
DEFINE FIELD OVERWRITE key.auth.spf.result ON TABLE mail_report_tally TYPE string ASSERT $value IN ["none", "neutral", "pass", "fail", "softfail", "temperror", "permerror"];
-- Dérogation de la politique locale (sous-lot 7d) : commentaire de la raison local_policy
DEFINE FIELD OVERWRITE key.reason ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR (string::len($value) >= 1 AND string::len($value) <= 512);

DEFINE FIELD OVERWRITE count ON TABLE mail_report_tally
    TYPE int
    ASSERT $value >= 0
    COMMENT "Connexions (TLS) ou messages (DMARC) comptés";

DEFINE FIELD OVERWRITE policy ON TABLE mail_report_tally
    TYPE option<array<string>>
    ASSERT $value IS NONE OR array::len($value) <= 40
    COMMENT "TLS : lignes de la dernière politique vue (policy-string de la RFC 8460), sans fin de ligne ; DMARC : NONE (politique notée sur le travail d'envoi)";

DEFINE FIELD OVERWRITE updated_at ON TABLE mail_report_tally
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernier lot ajouté";

DEFINE INDEX OVERWRITE mail_report_tally_kind_day_domain ON TABLE mail_report_tally FIELDS kind, day, domain
    COMMENT "Comptes d'une sorte, d'un jour et d'un domaine (composition des rapports, purge)";
