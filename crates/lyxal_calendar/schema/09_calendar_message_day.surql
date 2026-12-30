-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_message_day
-- MODULE : lyxal_calendar
-- RÔLE   : Messages d'invitation d'une personne en un jour (UTC)
-- ============================================================================
-- À part des messages : un destinataire qui efface les siens ne rend pas de place à l'expéditeur.
-- Identifiant : [personne, "AAAA-MM-JJ"].

DEFINE TABLE OVERWRITE calendar_message_day
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS FOR select, create, update, delete WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Messages d'invitation par personne et par jour";

DEFINE FIELD OVERWRITE origin ON TABLE calendar_message_day
    TYPE record<auth_identity>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Personne qui les a envoyés, ou reçus par courrier";

DEFINE FIELD OVERWRITE sent ON TABLE calendar_message_day
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Messages rangés par ses écritures ce jour-là";

DEFINE FIELD OVERWRITE received ON TABLE calendar_message_day
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Messages reçus par courrier ce jour-là";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_message_day
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE INDEX OVERWRITE calendar_message_day_age ON TABLE calendar_message_day FIELDS created_at;
