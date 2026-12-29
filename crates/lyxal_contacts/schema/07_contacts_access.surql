-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : contacts_access (relation)
-- MODULE : lyxal_contacts
-- RÔLE   : Partages : personne, rôle ou organisation → carnet
-- ============================================================================
-- Le niveau d'une personne se calcule à chaque appel (fn::contacts_level) : un partage retiré, un rôle
-- perdu ou une adhésion suspendue valent tout de suite. La garde refuse une extrémité absente avec un code
-- (ENFORCED rendrait une erreur sans code). Les partages disparaissent avec l'une des extrémités.

DEFINE TABLE OVERWRITE contacts_access
    TYPE RELATION IN auth_identity | auth_role | auth_organization OUT contacts_book
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE fn::contacts_can({ action: "shared", tenant: tenant, grantee: in }) OR fn::contacts_can({ action: "share", book: out }) OR fn::contacts_can({ action: "worker" })
        FOR create, update, delete WHERE fn::contacts_can({ action: "share", book: out })
    COMMENT "Partage d'un carnet avec une personne, un rôle ou l'organisation";

DEFINE FIELD OVERWRITE tenant ON TABLE contacts_access
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE level ON TABLE contacts_access
    TYPE string
    ASSERT $value IN ["read", "write", "manage"]
    COMMENT "Niveau, du plus faible au plus fort : lire, écrire, partager";

DEFINE FIELD OVERWRITE name ON TABLE contacts_access
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 255
    COMMENT "Nom proposé au bénéficiaire, qui en change chez lui";

DEFINE FIELD OVERWRITE granted_by ON TABLE contacts_access
    TYPE option<record<auth_identity>>
    REFERENCE ON DELETE UNSET
    COMMENT "Personne qui a partagé (NONE : session système, ou personne supprimée)";

DEFINE FIELD OVERWRITE created_at ON TABLE contacts_access
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE contacts_access
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE contacts_access_unique ON TABLE contacts_access FIELDS in, out UNIQUE;
DEFINE INDEX OVERWRITE contacts_access_out ON TABLE contacts_access FIELDS out;
