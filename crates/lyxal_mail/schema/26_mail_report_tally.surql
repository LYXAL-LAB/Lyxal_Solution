-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_report_tally
-- MODULE : lyxal_mail
-- RÔLE   : Comptes des rapports que l'installation émettra (TLS-RPT au 7b, DMARC au 7c)
-- ============================================================================
-- Sous-lot 7b (plan du lot 7, §7.2, §7.3, §12.1 ; décision W11). Comptes tenus en mémoire de
-- chaque nœud (registre du nœud) et ajoutés ici une fois par minute, par lots de 500, par
-- fn::mail_report_tally_flush. Identifiant mail_report_tally:⟨<sorte>_<jour>_<empreinte BLAKE3
-- du domaine et de la clé>⟩ : écriture et lecture directes, plages par jour. domain est le domaine
-- destinataire extérieur (texte) ; key la clé du compte (TLS : type de politique, identifiant de
-- la politique, résultat, MX, adresses IP du MX et de notre nœud pour un échec : champs prévus par
-- la RFC 8460, jamais d'adresse de courrier). Retiré sept jours après son jour par la maintenance
-- (fn::mail_report_purge) ; l'envoi des rapports arrive au sous-lot 7c. Session système et compte
-- de service seulement.

DEFINE TABLE OVERWRITE mail_report_tally
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Comptes des rapports à émettre (TLS-RPT, DMARC), ajoutés par lots par les nœuds";

DEFINE FIELD OVERWRITE kind ON TABLE mail_report_tally
    TYPE string
    READONLY
    ASSERT $value IN ["tls"]
    COMMENT "Sorte du rapport à émettre : tls (sous-lot 7b) ; dmarc au sous-lot 7c";

DEFINE FIELD OVERWRITE day ON TABLE mail_report_tally
    TYPE datetime
    READONLY
    ASSERT $value = time::floor($value, 1d)
    COMMENT "Jour UTC des connexions comptées";

DEFINE FIELD OVERWRITE domain ON TABLE mail_report_tally
    TYPE string
    READONLY
    ASSERT string::len($value) >= 1 AND string::len($value) <= 253
    COMMENT "Domaine destinataire extérieur, en minuscules (domaine de la politique)";

DEFINE FIELD OVERWRITE key ON TABLE mail_report_tally
    TYPE object
    READONLY
    COMMENT "Clé du compte (TLS : policy_type, policy_id, result, receiving_mx, receiving_ip, sending_ip)";
DEFINE FIELD OVERWRITE key.policy_type ON TABLE mail_report_tally TYPE string ASSERT $value IN ["sts", "no-policy-found"];
DEFINE FIELD OVERWRITE key.policy_id ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR (string::len($value) >= 1 AND string::len($value) <= 32);
DEFINE FIELD OVERWRITE key.result ON TABLE mail_report_tally TYPE string ASSERT $value IN ["success", "starttls-not-supported", "certificate-host-mismatch", "certificate-expired", "certificate-not-trusted", "validation-failure", "sts-policy-fetch-error", "sts-policy-invalid", "sts-webpki-invalid"];
DEFINE FIELD OVERWRITE key.receiving_mx ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 253;
DEFINE FIELD OVERWRITE key.receiving_ip ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 45;
DEFINE FIELD OVERWRITE key.sending_ip ON TABLE mail_report_tally TYPE option<string> ASSERT $value IS NONE OR string::len($value) <= 45;

DEFINE FIELD OVERWRITE count ON TABLE mail_report_tally
    TYPE int
    ASSERT $value >= 0
    COMMENT "Connexions comptées";

DEFINE FIELD OVERWRITE policy ON TABLE mail_report_tally
    TYPE option<array<string>>
    ASSERT $value IS NONE OR array::len($value) <= 40
    COMMENT "Lignes de la dernière politique vue (policy-string de la RFC 8460), sans fin de ligne";

DEFINE FIELD OVERWRITE updated_at ON TABLE mail_report_tally
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernier lot ajouté";

DEFINE INDEX OVERWRITE mail_report_tally_kind_day_domain ON TABLE mail_report_tally FIELDS kind, day, domain
    COMMENT "Comptes d'une sorte, d'un jour et d'un domaine (composition des rapports, purge)";
