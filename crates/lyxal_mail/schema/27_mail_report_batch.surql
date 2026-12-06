-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_report_batch
-- MODULE : lyxal_mail
-- RÔLE   : Lots de comptes déjà ajoutés (idempotence de fn::mail_report_tally_flush)
-- ============================================================================
-- Sous-lot 7b (plan du lot 7, §7.3, §12.1). Identifiant mail_report_batch:⟨<identifiant du lot>⟩
-- (32 caractères hexadécimaux tirés par OsRng sur le nœud), inscrit dans la même transaction que
-- les ajouts : un lot rejoué après une réponse perdue n'est pas compté deux fois. Retiré deux jours
-- plus tard par la maintenance (fn::mail_report_purge). Session système et compte de service.

DEFINE TABLE OVERWRITE mail_report_batch
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Lots de comptes des rapports à émettre déjà ajoutés (idempotence)";

DEFINE FIELD OVERWRITE kind ON TABLE mail_report_batch
    TYPE string
    READONLY
    ASSERT $value IN ["tls", "dmarc"]
    COMMENT "Sorte des comptes du lot";

DEFINE FIELD OVERWRITE items ON TABLE mail_report_batch
    TYPE int
    READONLY
    ASSERT $value >= 0 AND $value <= 500
    COMMENT "Comptes du lot";

DEFINE FIELD OVERWRITE at ON TABLE mail_report_batch
    TYPE datetime
    READONLY
    DEFAULT time::now()
    COMMENT "Écriture du lot";

DEFINE INDEX OVERWRITE mail_report_batch_at ON TABLE mail_report_batch FIELDS at
    COMMENT "Lots à retirer après deux jours";
