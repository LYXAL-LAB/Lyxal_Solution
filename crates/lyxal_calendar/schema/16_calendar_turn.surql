-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_turn
-- MODULE : lyxal_calendar
-- RÔLE   : Une création à la fois, là où un plafond est compté
-- ============================================================================
-- Deux créations simultanées comptent chacune sans voir l'autre. Elles écrivent donc la même ligne : une
-- seule est validée, l'autre est rejouée et recompte. Identifiant : [organisation, ce dont on compte].

DEFINE TABLE OVERWRITE calendar_turn
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS NONE
    COMMENT "Tours de création d'agendas, de partages et d'adresses .ics";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_turn
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE place ON TABLE calendar_turn
    TYPE record<auth_identity | calendar_collection>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Personne (agendas) ou agenda (partages, adresses)";

DEFINE FIELD OVERWRITE taken ON TABLE calendar_turn
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Créations tentées";
