-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_submission_state
-- MODULE : lyxal_mail
-- RÔLE   : États JMAP des identités et des envois d'un compte
-- ============================================================================
-- Une fiche par compte, à la clé du compte, à part de mail_account : l'issue de chaque destinataire
-- change un envoi JMAP, et ne doit ni bloquer une remise ni réveiller les clients IMAP. Compteurs
-- avancés dans la transaction de chaque changement (fn::mail_submission_state_next). Planchers :
-- numéro du dernier objet détruit dont la fiche a été supprimée ; un état plus ancien ne se calcule plus.

DEFINE TABLE OVERWRITE mail_submission_state
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::mail_can({ action: "mailbox", tenant: tenant, identity: owner })
        FOR create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "États JMAP des identités et des envois d'un compte";

DEFINE FIELD OVERWRITE account ON TABLE mail_submission_state TYPE record<mail_account> REFERENCE ON DELETE CASCADE READONLY COMMENT "Compte ; la fiche disparaît avec lui";
DEFINE FIELD OVERWRITE tenant ON TABLE mail_submission_state TYPE record<auth_organization> VALUE $before.tenant ?? account.tenant COMMENT "Organisation recopiée du compte";
DEFINE FIELD OVERWRITE owner ON TABLE mail_submission_state TYPE option<record<auth_identity>> VALUE $before.owner ?? account.identity COMMENT "Titulaire recopié du compte : clé de la lecture par fiche";
DEFINE FIELD OVERWRITE identity ON TABLE mail_submission_state TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Dernier numéro des identités";
DEFINE FIELD OVERWRITE submission ON TABLE mail_submission_state TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Dernier numéro des envois";
DEFINE FIELD OVERWRITE identity_floor ON TABLE mail_submission_state TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Plancher des changements d'identités";
DEFINE FIELD OVERWRITE submission_floor ON TABLE mail_submission_state TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Plancher des changements d'envois";
