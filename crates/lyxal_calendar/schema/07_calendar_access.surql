-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_access (relation)
-- MODULE : lyxal_calendar
-- RÔLE   : Partages : personne, rôle ou organisation → agenda
-- ============================================================================
-- Le niveau d'une personne se calcule à chaque appel (fn::calendar_level) : un partage retiré, un rôle
-- perdu ou une adhésion suspendue valent tout de suite. La garde refuse une extrémité absente avec un code
-- (ENFORCED rendrait une erreur sans code). Les partages disparaissent avec l'une des extrémités.

DEFINE TABLE OVERWRITE calendar_access
    TYPE RELATION IN auth_identity | auth_role | auth_organization OUT calendar_collection
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::calendar_can({ action: "shared", tenant: tenant, grantee: in }) OR fn::calendar_can({ action: "share", collection: out }) OR fn::calendar_can({ action: "worker" })
        FOR create, update, delete WHERE fn::calendar_can({ action: "share", collection: out })
    COMMENT "Partage d'un agenda avec une personne, un rôle ou l'organisation";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_access
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE level ON TABLE calendar_access
    TYPE string
    ASSERT $value IN ["freebusy", "read", "respond", "write", "manage"]
    COMMENT "Niveau, du plus faible au plus fort : occupé ou libre, lire, répondre pour soi, écrire, partager";

DEFINE FIELD OVERWRITE name ON TABLE calendar_access
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 255
    COMMENT "Nom proposé au bénéficiaire, qui en change chez lui";

DEFINE FIELD OVERWRITE granted_by ON TABLE calendar_access
    TYPE option<record<auth_identity>>
    REFERENCE ON DELETE UNSET
    COMMENT "Personne qui a partagé (NONE : session système, ou personne supprimée)";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_access
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE calendar_access
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE calendar_access_unique ON TABLE calendar_access FIELDS in, out UNIQUE;
DEFINE INDEX OVERWRITE calendar_access_out ON TABLE calendar_access FIELDS out;
