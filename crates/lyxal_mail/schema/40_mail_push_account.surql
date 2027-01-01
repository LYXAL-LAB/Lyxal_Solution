-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_push_account
-- MODULE : lyxal_mail
-- RÔLE   : Créations d'abonnements de notification d'un compte, une à la fois
-- ============================================================================
-- Une fiche par compte, à la clé du compte, écrite par chaque création : deux créations
-- simultanées écrivent la même fiche, une seule est validée et l'autre rejouée. Compte aussi les
-- créations de l'heure : détruire un abonnement ne rend pas sa création.

DEFINE TABLE OVERWRITE mail_push_account
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "Créations d'abonnements de notification d'un compte, une à la fois";

DEFINE FIELD OVERWRITE account ON TABLE mail_push_account TYPE record<mail_account> REFERENCE ON DELETE CASCADE READONLY COMMENT "Compte ; la fiche disparaît avec lui";
DEFINE FIELD OVERWRITE since ON TABLE mail_push_account TYPE datetime COMMENT "Début de l'heure comptée";
DEFINE FIELD OVERWRITE created ON TABLE mail_push_account TYPE int ASSERT $value >= 1 COMMENT "Abonnements créés depuis";
