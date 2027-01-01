-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_inbox
-- MODULE : lyxal_calendar
-- RÔLE   : Réglages de la boîte d'arrivée d'une personne dans une organisation
-- ============================================================================
-- Agenda qui reçoit ses invitations et heures de travail (RFC 7953, texte chiffré). Rien à lire ici pour
-- un collègue : l'hôte seul ouvre les heures d'un autre, et n'en rend que des périodes.

DEFINE TABLE OVERWRITE calendar_inbox
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS FOR select, create, update, delete WHERE fn::calendar_can({ action: "access", tenant: tenant, owner: identity }) OR fn::calendar_can({ action: "worker" })
    COMMENT "Réglages de la boîte d'arrivée";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_inbox
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE identity ON TABLE calendar_inbox
    TYPE record<auth_identity>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Personne";

DEFINE FIELD OVERWRITE default_calendar ON TABLE calendar_inbox
    TYPE option<record<calendar_collection>>
    REFERENCE ON DELETE UNSET
    COMMENT "Agenda choisi pour les invitations ; rejugé à chaque lecture (fn::calendar_inbox_default)";

DEFINE FIELD OVERWRITE size ON TABLE calendar_inbox
    TYPE option<int>
    ASSERT $value IS NONE OR ($value >= 1 AND $value <= 65536)
    COMMENT "Taille des heures de travail, en octets, avant chiffrement ; absente : aucune";

DEFINE FIELD OVERWRITE content ON TABLE calendar_inbox
    TYPE option<bytes>
    ASSERT ($value IS NONE) = ($this.size IS NONE) AND ($value IS NONE OR (bytes::len($value) >= 1 AND bytes::len($value) <= 131072))
    COMMENT "Heures de travail, chiffrées";

DEFINE FIELD OVERWRITE sealed_key ON TABLE calendar_inbox
    TYPE option<string>
    ASSERT ($value IS NONE) = ($this.size IS NONE) AND ($value IS NONE OR (string::starts_with($value, "enc:v2:") AND string::len($value) <= 1024))
    COMMENT "Clé du texte, scellée (enc:v2)";

DEFINE FIELD OVERWRITE key_id ON TABLE calendar_inbox
    TYPE option<string>
    VALUE IF $this.sealed_key IS NONE { NONE } ELSE { string::split($this.sealed_key, ":")[2] }
    COMMENT "Clé « fichiers » que nomme l'enveloppe";

DEFINE FIELD OVERWRITE personal_seq ON TABLE calendar_inbox
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    PERMISSIONS FOR update WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Numéro de la dernière écriture de ses valeurs personnelles (calendar_personal)";

DEFINE FIELD OVERWRITE personal_size ON TABLE calendar_inbox
    TYPE int
    DEFAULT 0
    ASSERT $value >= 0
    PERMISSIONS FOR update WHERE fn::calendar_can({ action: "worker" })
    COMMENT "Volume de ses valeurs personnelles, en octets, compté dans son quota";

DEFINE FIELD OVERWRITE departed_at ON TABLE calendar_inbox
    TYPE option<datetime>
    COMMENT "Premier constat que la personne n'est plus dans l'organisation (fn::calendar_purge, étape settings)";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_inbox
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE calendar_inbox
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE calendar_inbox_person ON TABLE calendar_inbox FIELDS identity, tenant UNIQUE;
DEFINE INDEX OVERWRITE calendar_inbox_key ON TABLE calendar_inbox FIELDS tenant, key_id;
