-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_message_receipt
-- MODULE : lyxal_calendar
-- RÔLE   : Courriers d'agenda déjà mis dans la file
-- ============================================================================
-- Même identifiant que le message (calendar_message), écrit avec lui et gardé après lui : un message quitte la
-- boîte d'arrivée dès qu'il est refusé ou effacé, et son courrier peut être annoncé de nouveau, ou d'un autre
-- dossier. Ni personne, ni adresse, ni texte : rien à resceller après une rotation de clé.

DEFINE TABLE OVERWRITE calendar_message_receipt
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS FOR select, create, update, delete WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Reçus des messages d'agenda arrivés par courrier";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_message_receipt
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation : ses reçus partent avec elle";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_message_receipt
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création ; effacé au même âge que le message (fn::calendar_purge)";

DEFINE INDEX OVERWRITE calendar_message_receipt_age ON TABLE calendar_message_receipt FIELDS created_at;
