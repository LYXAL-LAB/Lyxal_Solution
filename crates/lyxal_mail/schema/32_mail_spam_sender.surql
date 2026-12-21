-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : mail_spam_sender
-- MODULE : lyxal_mail
-- RÔLE   : Expéditeurs approuvés et bloqués d'un compte ou d'une organisation
-- ============================================================================
-- Lot 11 (plan du lot 11, §4.7, décision J13). Une fiche par entrée, d'identifiant
-- mail_spam_sender:s<UUID v7> : adresse (jean@exemple.fr) ou domaine (@exemple.fr), en
-- minuscules, validés par lyxal_core. Liste d'un compte (account) ou de l'organisation (account
-- absent) ; portée d'unicité (scope_key : clé du compte, ou organization) avec la valeur : un
-- index unique sur un champ absent ne refuse rien en SurrealDB 3.3.4. « Approuvé » ne vaut que
-- pour un From authentifié (DMARC pass ou DKIM aligné, décidé à la remise) ; « bloqué » donne
-- au moins le dossier Junk, jamais un refus SMTP. 500 entrées par compte, 5 000 pour
-- l'organisation : contrôlées par les fonctions et par la garde (une écriture directe ne les
-- contourne pas). Texte en clair, lisible du titulaire (sa liste), de l'administrateur (liste de
-- l'organisation) et du compte de service ; jamais modifiée (retirer puis ajouter).

DEFINE TABLE OVERWRITE mail_spam_sender
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, create, delete WHERE IF account IS NONE {
            fn::mail_can({ action: "manage", tenant: tenant }) OR fn::mail_can({ action: "worker" })
        } ELSE {
            fn::mail_can({ action: "mailbox", tenant: tenant, account: account })
        }
        FOR update NONE
    COMMENT "Expéditeurs approuvés et bloqués d'un compte ou d'une organisation";

DEFINE FIELD OVERWRITE tenant ON TABLE mail_spam_sender
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE account ON TABLE mail_spam_sender
    TYPE option<record<mail_account>>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Compte de la liste (absent : liste de l'organisation)";

DEFINE FIELD OVERWRITE scope_key ON TABLE mail_spam_sender
    TYPE string
    VALUE IF $this.account IS NONE { "organization" } ELSE { <string> record::id($this.account) }
    COMMENT "Portée d'unicité : clé du compte, ou organization";

DEFINE FIELD OVERWRITE kind ON TABLE mail_spam_sender
    TYPE "allow" | "block"
    READONLY
    COMMENT "allow : expéditeur approuvé (si authentifié) ; block : expéditeur bloqué";

DEFINE FIELD OVERWRITE value ON TABLE mail_spam_sender
    TYPE string
    READONLY
    ASSERT string::len($value) >= 3 AND string::len($value) <= 254 AND $value == string::lowercase($value)
    COMMENT "Adresse (local@domaine) ou domaine (@domaine), en minuscules";

DEFINE FIELD OVERWRITE created_at ON TABLE mail_spam_sender
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE INDEX OVERWRITE mail_spam_sender_unique ON TABLE mail_spam_sender FIELDS tenant, scope_key, value UNIQUE;
DEFINE INDEX OVERWRITE mail_spam_sender_lookup ON TABLE mail_spam_sender FIELDS tenant, value;
