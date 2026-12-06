-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_report_job
-- MODULE : lyxal_mail
-- RÔLE   : Travaux d'envoi des rapports émis (un par sorte, jour UTC et domaine)
-- ============================================================================
-- Sous-lot 7c (plan du lot 7, §7.4, §12.1). Identifiant mail_report_job:⟨<sorte>_<jour>_<domaine>⟩,
-- ouvert par fn::mail_report_tally_flush au premier compte du jour (politique DMARC publiée
-- notée à chaque lot : la dernière vue), réservé par la tâche mail.report_send une heure après
-- la fin du jour (fn::mail_report_due), clos par fn::mail_report_sent : sent (rapport déposé ou
-- remis), skipped (aucune destination valable), failed (trois essais, repris d'heure en heure).
-- Ses comptes sont retirés sept jours après la clôture, le travail trente jours après
-- (fn::mail_report_purge). Aucune adresse de destination n'y est gardée : seulement leur nombre.
-- Session système et compte de service seulement.

DEFINE TABLE OVERWRITE mail_report_job
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Travaux d'envoi des rapports DMARC et TLS émis par l'installation";

DEFINE FIELD OVERWRITE kind ON TABLE mail_report_job
    TYPE string
    READONLY
    ASSERT $value IN ["tls", "dmarc"]
    COMMENT "Sorte du rapport : tls (RFC 8460), dmarc (RFC 7489 annexe C)";

DEFINE FIELD OVERWRITE day ON TABLE mail_report_job
    TYPE datetime
    READONLY
    ASSERT $value = time::floor($value, 1d)
    COMMENT "Jour UTC couvert par le rapport";

DEFINE FIELD OVERWRITE domain ON TABLE mail_report_job
    TYPE string
    READONLY
    ASSERT string::len($value) >= 1 AND string::len($value) <= 253
    COMMENT "Domaine de la politique, extérieur, en minuscules";

DEFINE FIELD OVERWRITE policy ON TABLE mail_report_job
    TYPE option<object>
    COMMENT "DMARC : dernière politique publiée vue ({ p, sp, pct, adkim, aspf, rua }) ; TLS : NONE (enregistrement _smtp._tls relu à l'envoi)";
DEFINE FIELD OVERWRITE policy.p ON TABLE mail_report_job TYPE string ASSERT $value IN ["none", "quarantine", "reject"];
DEFINE FIELD OVERWRITE policy.sp ON TABLE mail_report_job TYPE option<string> ASSERT $value IS NONE OR $value IN ["none", "quarantine", "reject"];
DEFINE FIELD OVERWRITE policy.pct ON TABLE mail_report_job TYPE int ASSERT $value >= 0 AND $value <= 100;
DEFINE FIELD OVERWRITE policy.adkim ON TABLE mail_report_job TYPE string ASSERT $value IN ["r", "s"];
DEFINE FIELD OVERWRITE policy.aspf ON TABLE mail_report_job TYPE string ASSERT $value IN ["r", "s"];
DEFINE FIELD OVERWRITE policy.rua ON TABLE mail_report_job TYPE array<string> ASSERT array::len($value) >= 1 AND array::len($value) <= 8;
DEFINE FIELD OVERWRITE policy.rua[*] ON TABLE mail_report_job TYPE string ASSERT string::len($value) >= 1 AND string::len($value) <= 512;

DEFINE FIELD OVERWRITE state ON TABLE mail_report_job
    TYPE string
    DEFAULT "pending"
    ASSERT $value IN ["pending", "sent", "skipped", "failed"]
    COMMENT "État : pending (à envoyer), sent (déposé ou remis à une destination au moins), skipped (aucune destination valable), failed (trois essais en échec)";

DEFINE FIELD OVERWRITE attempts ON TABLE mail_report_job
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0 AND $value <= 3
    COMMENT "Essais d'envoi comptés";

DEFINE FIELD OVERWRITE next_at ON TABLE mail_report_job
    TYPE datetime
    COMMENT "Échéance du prochain essai (une heure après la fin du jour, puis une heure après un échec)";

DEFINE FIELD OVERWRITE destinations ON TABLE mail_report_job
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0 AND $value <= 2
    COMMENT "Destinations servies au dernier essai (deux au plus)";

DEFINE FIELD OVERWRITE submissions ON TABLE mail_report_job
    TYPE array<record<mail_submission>>
    DEFAULT []
    ASSERT array::len($value) <= 2
    COMMENT "Envois de la file déposés pour ce rapport (destinations mailto:)";

DEFINE FIELD OVERWRITE tallies_purged ON TABLE mail_report_job
    TYPE bool
    DEFAULT false
    COMMENT "Comptes du jour retirés par la maintenance";

DEFINE FIELD OVERWRITE created_at ON TABLE mail_report_job
    TYPE datetime
    READONLY
    DEFAULT time::now()
    COMMENT "Ouverture (premier compte du jour)";

DEFINE FIELD OVERWRITE finished_at ON TABLE mail_report_job
    TYPE option<datetime>
    COMMENT "Clôture (sent, skipped, failed)";

DEFINE INDEX OVERWRITE mail_report_job_state_next ON TABLE mail_report_job FIELDS state, next_at
    COMMENT "Travaux dus (fn::mail_report_due)";
DEFINE INDEX OVERWRITE mail_report_job_finished ON TABLE mail_report_job FIELDS finished_at
    COMMENT "Travaux clos à purger (comptes à sept jours, travail à trente)";
