-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_announced
-- MODULE : lyxal_calendar
-- RÔLE   : Dernière version envoyée aux invités, quand l'objet a changé sans qu'ils soient prévenus
-- ============================================================================
-- Même clé que la fiche de l'objet, et même texte chiffré que calendar_body avant la première écriture non annoncée : rien
-- n'est rescellé, la clé du texte est liée à l'objet. La prochaine écriture qui prévient compare à elle, puis l'efface.

DEFINE TABLE OVERWRITE calendar_announced
    TYPE NORMAL
    SCHEMAFULL
    PERMISSIONS
        FOR select WHERE (type::is_record($auth, "auth_session") AND $auth.state = "active" AND $auth.expires_at > time::now() AND $auth.idle_expires_at > time::now()
            AND ((collection.owner IS NOT NONE AND $auth.identity = collection.owner AND $auth.organization = tenant AND $token.permissions CONTAINS "calendar.access") OR $token.permissions CONTAINS "calendar.worker")
            AND ($auth.identity ?? $auth.application).state = "active"
            AND (($auth.identity ?? $auth.application).not_before IS NONE OR $auth.created_at >= ($auth.identity ?? $auth.application).not_before)
            AND type::is_int($token.pv) AND $token.pv >= ($auth.identity ?? $auth.application).permissions_version)
            OR fn::calendar_can({ action: "write", collection: collection })
        FOR create, update, delete WHERE fn::calendar_can({ action: "access", tenant: tenant, owner: collection.owner }) OR fn::calendar_can({ action: "write", collection: collection }) OR fn::calendar_can({ action: "worker" })
    COMMENT "Dernière version envoyée aux invités, quand l'objet a changé sans qu'ils soient prévenus";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_announced
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE object ON TABLE calendar_announced
    TYPE record<calendar_object>
    REFERENCE ON DELETE CASCADE
    READONLY
    ASSERT record::id($value) = record::id($this.id)
    COMMENT "Objet";

DEFINE FIELD OVERWRITE collection ON TABLE calendar_announced
    TYPE record<calendar_collection>
    REFERENCE ON DELETE CASCADE
    COMMENT "Agenda, recopié de l'objet : clé du droit de lecture";

DEFINE FIELD OVERWRITE content ON TABLE calendar_announced
    TYPE option<bytes>
    READONLY
    ASSERT $value IS NONE OR (bytes::len($value) >= 1 AND bytes::len($value) <= 1114112)
    COMMENT "Texte chiffré ; absent : les invités n'ont encore rien reçu";

DEFINE FIELD OVERWRITE sealed_key ON TABLE calendar_announced
    TYPE option<string>
    ASSERT ($value IS NONE) = ($this.content IS NONE) AND ($value IS NONE OR (string::starts_with($value, "enc:v2:") AND string::len($value) <= 1024))
    COMMENT "Clé du texte, scellée (enc:v2)";

DEFINE FIELD OVERWRITE key_id ON TABLE calendar_announced
    TYPE option<string>
    VALUE IF $this.sealed_key IS NONE { NONE } ELSE { string::split($this.sealed_key, ":")[2] }
    COMMENT "Clé « fichiers » que nomme l'enveloppe";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_announced
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE calendar_announced
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE calendar_announced_object ON TABLE calendar_announced FIELDS object UNIQUE;
DEFINE INDEX OVERWRITE calendar_announced_key ON TABLE calendar_announced FIELDS tenant, key_id;
