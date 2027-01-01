-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_collection
-- MODULE : lyxal_calendar
-- RÔLE   : Agendas
-- ============================================================================
-- Un agenda appartient à une personne (owner). Ce qu'elle en voit (adresse, nom, couleur) est dans
-- calendar_view. seq avance d'un à chaque objet écrit ou supprimé : il ordonne la synchronisation, et
-- deux écritures simultanées se heurtent sur cette ligne, donc un numéro plus petit n'apparaît jamais
-- après un plus grand. epoch change après une restauration de la base : les ETag et les jetons d'avant
-- ne valent plus rien. Compteurs et seq tenus par la garde des objets.

DEFINE TABLE OVERWRITE calendar_collection
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE (type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((owner IS NOT NONE AND $auth.identity = owner AND $auth.organization = tenant AND $token.permissions CONTAINS "calendar.access") OR $token.permissions CONTAINS "calendar.worker")
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version)
            OR fn::calendar_can({ action: "manage", tenant: tenant }) OR fn::calendar_can({ action: "read", collection: id })
        FOR create WHERE fn::calendar_can({ action: "access", tenant: tenant, owner: owner })
        FOR update WHERE fn::calendar_can({ action: "access", tenant: tenant, owner: owner }) OR fn::calendar_can({ action: "worker" }) OR fn::calendar_can({ action: "manage", tenant: tenant })
        FOR delete WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Agendas";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_collection
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE owner ON TABLE calendar_collection
    TYPE option<record<auth_identity>>
    REFERENCE ON DELETE UNSET
    COMMENT "Propriétaire (NONE : personne supprimée)";

DEFINE FIELD OVERWRITE components ON TABLE calendar_collection
    TYPE array<string>
    READONLY
    ASSERT array::len($value) >= 1 AND array::all($value, |$c| $c IN ["VEVENT", "VTODO", "VJOURNAL"])
    COMMENT "Composants acceptés (supported-calendar-component-set)";

DEFINE FIELD OVERWRITE timezone ON TABLE calendar_collection
    TYPE option<string>
    ASSERT $value IS NONE OR string::len($value) <= 64
    COMMENT "Fuseau de l'agenda, nom IANA : heures sans fuseau d'une recherche";

DEFINE FIELD OVERWRITE epoch ON TABLE calendar_collection
    TYPE string
    ASSERT string::len($value) = 12
    PERMISSIONS FOR update WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Époque des numéros : tirée au sort, changée après une restauration";

DEFINE FIELD OVERWRITE seq ON TABLE calendar_collection
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    PERMISSIONS FOR update WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Numéro de la dernière modification d'un objet";

DEFINE FIELD OVERWRITE floor ON TABLE calendar_collection
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    PERMISSIONS FOR update WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Plus grand numéro d'une suppression oubliée : un jeton plus ancien est refusé";

DEFINE FIELD OVERWRITE object_count ON TABLE calendar_collection
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    PERMISSIONS FOR update WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Nombre d'objets";

DEFINE FIELD OVERWRITE total_size ON TABLE calendar_collection
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    PERMISSIONS FOR update WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Volume des textes, versions envoyées gardées comprises (calendar_announced), en octets, avant chiffrement";

DEFINE FIELD OVERWRITE state ON TABLE calendar_collection
    TYPE string
    DEFAULT "active"
    ASSERT $value IN ["active", "deleting"]
    COMMENT "active, ou deleting : invisible, effacé par étapes par la maintenance";

DEFINE FIELD OVERWRITE departed_at ON TABLE calendar_collection
    TYPE option<datetime>
    PERMISSIONS FOR update WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Départ du propriétaire constaté par la maintenance (supprimé, ou plus membre de l'organisation)";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_collection
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE calendar_collection
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE calendar_collection_owner ON TABLE calendar_collection FIELDS owner, state;
DEFINE INDEX OVERWRITE calendar_collection_tenant ON TABLE calendar_collection FIELDS tenant;
DEFINE INDEX OVERWRITE calendar_collection_state ON TABLE calendar_collection FIELDS state;
