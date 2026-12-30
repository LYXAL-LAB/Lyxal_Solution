-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_reminder_count
-- MODULE : lyxal_calendar
-- RÔLE   : Rappels envoyés à une personne en une heure (UTC)
-- ============================================================================
-- Identifiant : [personne, "AAAA-MM-JJ", heure] ; le compte du jour est une plage d'identifiants.

DEFINE TABLE OVERWRITE calendar_reminder_count
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS FOR select, create, update, delete WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Rappels par personne et par heure";

DEFINE FIELD OVERWRITE identity ON TABLE calendar_reminder_count
    TYPE record<auth_identity>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Personne";

DEFINE FIELD OVERWRITE sent ON TABLE calendar_reminder_count
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    COMMENT "Rappels publiés cette heure-là";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_reminder_count
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE INDEX OVERWRITE calendar_reminder_count_age ON TABLE calendar_reminder_count FIELDS created_at;
