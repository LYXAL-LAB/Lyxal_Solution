-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_object_state
-- MODULE : lyxal_mail
-- RÔLE   : États JMAP des objets d'un compte autres que ses messages
-- ============================================================================
-- Identités, envois, réponse d'absence et scripts Sieve.
-- Une fiche par compte, à la clé du compte, à part de mail_account : l'issue de chaque destinataire
-- change un envoi JMAP, et ne doit ni bloquer une remise ni réveiller les clients IMAP. Compteurs
-- avancés dans la transaction de chaque changement (fn::mail_object_state_next). Planchers :
-- numéro du dernier objet détruit dont la fiche a été supprimée ; un état plus ancien ne se calcule plus.

DEFINE TABLE OVERWRITE mail_object_state
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::mail_can({ action: "mailbox", tenant: tenant, identity: owner })
        FOR create, update, delete WHERE fn::mail_can({ action: "worker" })
    COMMENT "États JMAP d'un compte : identités, envois, réponse d'absence, scripts Sieve";

DEFINE FIELD OVERWRITE account ON TABLE mail_object_state TYPE record<mail_account> REFERENCE ON DELETE CASCADE READONLY COMMENT "Compte ; la fiche disparaît avec lui";
DEFINE FIELD OVERWRITE tenant ON TABLE mail_object_state TYPE record<auth_organization> VALUE $before ?? account.tenant COMMENT "Organisation recopiée du compte";
DEFINE FIELD OVERWRITE owner ON TABLE mail_object_state TYPE option<record<auth_identity>> VALUE $before ?? account.identity COMMENT "Titulaire recopié du compte : clé de la lecture par fiche";
DEFINE FIELD OVERWRITE identity ON TABLE mail_object_state TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Dernier numéro des identités";
DEFINE FIELD OVERWRITE submission ON TABLE mail_object_state TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Dernier numéro des envois";
DEFINE FIELD OVERWRITE identity_floor ON TABLE mail_object_state TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Plancher des changements d'identités";
DEFINE FIELD OVERWRITE submission_floor ON TABLE mail_object_state TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Plancher des changements d'envois";
DEFINE FIELD OVERWRITE vacation ON TABLE mail_object_state TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Dernier numéro de la réponse d'absence (aucun /changes, donc sans plancher)";
DEFINE FIELD OVERWRITE sieve ON TABLE mail_object_state TYPE int DEFAULT 0 ASSERT $value >= 0 COMMENT "Dernier numéro des scripts Sieve (aucun /changes, donc sans plancher)";
