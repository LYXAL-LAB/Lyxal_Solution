-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : contacts_turn
-- MODULE : lyxal_contacts
-- RÔLE   : Une création à la fois, là où elle dépend de ce qui existe déjà
-- ============================================================================
-- Plafond compté, UID cherché dans tous les carnets d'une personne : deux créations simultanées lisent sans se voir. Elles écrivent donc la même ligne : une
-- seule est validée, l'autre est rejouée et recompte. Identifiant : [organisation, ce dont on compte].

DEFINE TABLE OVERWRITE contacts_turn
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS NONE
    COMMENT "Tours de création de carnets, de partages et de contacts d'UID seul";

DEFINE FIELD OVERWRITE tenant ON TABLE contacts_turn
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE place ON TABLE contacts_turn
    TYPE record<auth_identity | contacts_book>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Personne (carnets, contacts) ou carnet (partages)";

DEFINE FIELD OVERWRITE taken ON TABLE contacts_turn
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Créations tentées";
