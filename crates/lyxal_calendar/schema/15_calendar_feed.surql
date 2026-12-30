-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_feed
-- MODULE : lyxal_calendar
-- RÔLE   : Adresses .ics secrètes d'un agenda
-- ============================================================================
-- L'adresse elle-même n'est rangée nulle part : seule l'empreinte de son jeton l'est, et aucune session de
-- personne ne la lit. Créée et effacée par l'hôte ; tout y est figé, sauf la coupure et le jour de lecture.

DEFINE TABLE OVERWRITE calendar_feed
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select, update WHERE fn::calendar_can({ action: "share", collection: collection }) OR fn::calendar_can({ action: "manage", tenant: tenant })
        FOR create, delete NONE
    COMMENT "Adresses .ics secrètes";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_feed
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE collection ON TABLE calendar_feed
    TYPE record<calendar_collection>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Agenda";

DEFINE FIELD OVERWRITE created_by ON TABLE calendar_feed
    TYPE record<auth_identity>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Personne qui l'a créée ; l'adresse ne vaut que tant qu'elle peut partager l'agenda";

DEFINE FIELD OVERWRITE label ON TABLE calendar_feed
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 64
    READONLY
    PERMISSIONS FOR select WHERE fn::calendar_can({ action: "share", collection: collection })
    COMMENT "À quoi elle sert, écrit par son créateur ; caché à l'administrateur";

DEFINE FIELD OVERWRITE digest ON TABLE calendar_feed
    TYPE string
    ASSERT string::len($value) = 64
    READONLY
    PERMISSIONS FOR select NONE
    COMMENT "Empreinte BLAKE3 de son jeton";

DEFINE FIELD OVERWRITE level ON TABLE calendar_feed
    TYPE string
    ASSERT $value IN ["busy", "details"]
    READONLY
    COMMENT "Ce qu'elle montre : occupé ou libre, ou les détails";

DEFINE FIELD OVERWRITE expires_at ON TABLE calendar_feed
    TYPE option<datetime>
    READONLY
    COMMENT "Fin choisie à la création";

DEFINE FIELD OVERWRITE revoked_at ON TABLE calendar_feed
    TYPE option<datetime>
    VALUE IF $before IS NOT NONE { $before } ELSE IF $value IS NOT NONE { time::now() } ELSE { NONE }
    COMMENT "Coupure, définitive";

DEFINE FIELD OVERWRITE last_read_on ON TABLE calendar_feed
    TYPE option<datetime>
    PERMISSIONS FOR select FULL, FOR create, update NONE
    COMMENT "Jour (UTC) de la dernière lecture";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_feed
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE INDEX OVERWRITE calendar_feed_digest ON TABLE calendar_feed FIELDS digest UNIQUE;
DEFINE INDEX OVERWRITE calendar_feed_collection ON TABLE calendar_feed FIELDS collection;
DEFINE INDEX OVERWRITE calendar_feed_tenant ON TABLE calendar_feed FIELDS tenant;
