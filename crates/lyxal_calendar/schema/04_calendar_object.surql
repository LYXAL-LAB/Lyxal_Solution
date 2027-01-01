-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- TABLE  : calendar_object
-- MODULE : lyxal_calendar
-- RÔLE   : Événements, tâches et notes d'un agenda
-- ============================================================================
-- Ce qui sert à trouver et à synchroniser un objet ; son texte est à part, chiffré (calendar_body).
-- Bornes toujours présentes : série sans fin, ends_at en l'an 9999 ; tâche sans date, de l'an 1 à
-- l'an 9999 (RFC 4791 §9.9 : elle répond à toute période). Le nom et l'UID peuvent contenir une adresse :
-- jamais dans un événement ni un journal. Droit de lecture par fiche : règle allégée, par le propriétaire
-- de l'agenda, puis par qui peut y écrire ; un transfert ne réécrit donc qu'une ligne. Un lecteur seul
-- n'ouvre aucune fiche : l'hôte lit en son nom et masque les événements privés.

DEFINE TABLE OVERWRITE calendar_object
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
    COMMENT "Événements, tâches et notes d'un agenda";

DEFINE FIELD OVERWRITE tenant ON TABLE calendar_object
    TYPE record<auth_organization>
    REFERENCE ON DELETE CASCADE
    READONLY
    COMMENT "Organisation";

DEFINE FIELD OVERWRITE collection ON TABLE calendar_object
    TYPE record<calendar_collection>
    REFERENCE ON DELETE CASCADE
    COMMENT "Agenda";

DEFINE FIELD OVERWRITE name ON TABLE calendar_object
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 255
    COMMENT "Nom de la ressource (dernier segment de l'adresse)";

DEFINE FIELD OVERWRITE uid ON TABLE calendar_object
    TYPE string
    ASSERT string::len($value) >= 1 AND string::len($value) <= 1024
    COMMENT "UID iCalendar : unique dans l'agenda";

DEFINE FIELD OVERWRITE component ON TABLE calendar_object
    TYPE string
    ASSERT $value IN ["VEVENT", "VTODO", "VJOURNAL"]
    COMMENT "Composant";

DEFINE FIELD OVERWRITE seq ON TABLE calendar_object
    TYPE int
    ASSERT $value >= 1
    COMMENT "Numéro de la dernière modification dans l'agenda (ETag avec l'époque)";

DEFINE FIELD OVERWRITE schedule_seq ON TABLE calendar_object
    TYPE option<int>
    ASSERT $value IS NONE OR ($value >= 1 AND $value <= $this.seq)
    COMMENT "Réunion de son propriétaire : seq de la dernière modification autre qu'une réponse d'invité (Schedule-Tag avec l'époque) ; absent : pas une réunion";

DEFINE FIELD OVERWRITE create_seq ON TABLE calendar_object
    TYPE int
    DEFAULT $this.seq
    ASSERT $value >= 1 AND $value <= $this.seq
    COMMENT "Numéro de son arrivée dans l'agenda actuel, ou de son changement de composant : ce qu'un client JMAP n'a pas encore reçu ; vérifié par la garde";

DEFINE FIELD OVERWRITE size ON TABLE calendar_object
    TYPE int
    ASSERT $value >= 1
    COMMENT "Taille du texte, en octets, avant chiffrement";

DEFINE FIELD OVERWRITE starts_at ON TABLE calendar_object
    TYPE datetime
    COMMENT "Début de la première occurrence, au plus tôt";

DEFINE FIELD OVERWRITE ends_at ON TABLE calendar_object
    TYPE datetime
    ASSERT $value >= $this.starts_at
    COMMENT "Fin de la dernière occurrence, au plus tard";

DEFINE FIELD OVERWRITE recurring ON TABLE calendar_object
    TYPE bool
    COMMENT "Objet récurrent : les occurrences sont développées à la lecture";

DEFINE FIELD OVERWRITE alarm ON TABLE calendar_object
    TYPE bool
    DEFAULT false
    COMMENT "Porte une alarme (VALARM) : ses rappels sont suivis par calendar_alarm";

DEFINE FIELD OVERWRITE privacy ON TABLE calendar_object
    TYPE string
    ASSERT $value IN ["public", "private", "secret"]
    COMMENT "Classe la plus restrictive de ses dates, lue dans le texte par l'hôte ; jamais de valeur par défaut. secret : en JMAP, n'existe que pour le propriétaire";

DEFINE FIELD OVERWRITE instances ON TABLE calendar_object
    TYPE option<array<object>>
    ASSERT $value IS NONE OR (array::len($value) >= 1 AND array::len($value) <= 1000)
    COMMENT "Dates reçues sans leur série, un événement chacune en JMAP ; absent : une série ou un événement simple";

DEFINE FIELD OVERWRITE instances[*].key ON TABLE calendar_object
    TYPE string
    COMMENT "Date d'origine, à l'heure de la série (20250305T090000)";

DEFINE FIELD OVERWRITE instances[*].create_seq ON TABLE calendar_object
    TYPE int
    COMMENT "Numéro de son arrivée, comme create_seq";

DEFINE FIELD OVERWRITE clear_bytes ON TABLE calendar_object
    TYPE int
    VALUE bytes::len(<bytes> $this.uid) + 64 * array::len($this.instances ?? [])
    COMMENT "Octets de ce qui se lit en clair, 64 par date reçue sans sa série : borne une page d'événements légers";

DEFINE FIELD OVERWRITE exact ON TABLE calendar_object
    TYPE option<array<datetime>>
    ASSERT $value IS NONE OR (array::len($value) = 2 AND $value[0] <= $value[1])
    COMMENT "Début et fin d'un événement à une seule occurrence, avec un fuseau : jugé et trié sans ouvrir son texte. starts_at et ends_at, eux, sont plus larges ; absent : ouvrir le texte";

DEFINE FIELD OVERWRITE event_created ON TABLE calendar_object
    TYPE option<datetime>
    COMMENT "Création dite par le texte (CREATED)";

DEFINE FIELD OVERWRITE event_updated ON TABLE calendar_object
    TYPE option<datetime>
    COMMENT "Modification dite par le texte (DTSTAMP, sinon LAST-MODIFIED)";

DEFINE FIELD OVERWRITE announced ON TABLE calendar_object
    TYPE option<int>
    ASSERT $value IS NONE OR $value >= 0
    COMMENT "Écrit sans prévenir les invités : taille de la version qu'ils ont (calendar_announced), 0 s'ils n'en ont aucune ; absent : tout est annoncé";

DEFINE FIELD OVERWRITE draft ON TABLE calendar_object
    TYPE option<bool>
    COMMENT "Brouillon demandé par son auteur (isDraft)";

DEFINE FIELD OVERWRITE created_at ON TABLE calendar_object
    TYPE datetime
    DEFAULT time::now()
    READONLY
    COMMENT "Création";

DEFINE FIELD OVERWRITE updated_at ON TABLE calendar_object
    TYPE datetime
    VALUE time::now()
    COMMENT "Dernière modification";

DEFINE INDEX OVERWRITE calendar_object_name ON TABLE calendar_object FIELDS collection, name UNIQUE;
DEFINE INDEX OVERWRITE calendar_object_uid ON TABLE calendar_object FIELDS collection, uid UNIQUE;
DEFINE INDEX OVERWRITE calendar_object_seq ON TABLE calendar_object FIELDS collection, seq;
DEFINE INDEX OVERWRITE calendar_object_starts ON TABLE calendar_object FIELDS collection, starts_at;
DEFINE INDEX OVERWRITE calendar_object_ends ON TABLE calendar_object FIELDS collection, ends_at;
