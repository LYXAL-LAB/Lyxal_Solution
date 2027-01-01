-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- EVENTS : lyxal_calendar — publications
-- MODULE : lyxal_calendar
-- RÔLE   : calendar.collection.created, .updated, .deleted ; calendar.object.changed ;
--          calendar.access.granted, .revoked ; calendar.schedule.received, .failed ;
--          calendar.feed.created, .revoked
-- ============================================================================
-- Publiés par fn::event_publish dans la transaction de la mutation ; une publication refusée l'annule.
-- Identifiants, organisation, sorte et numéro seulement : ni nom, ni UID, ni adresse. L'effacement par
-- étapes d'un agenda supprimé, ou d'une organisation, ne publie rien.

DEFINE EVENT OVERWRITE calendar_collection_created_event ON TABLE calendar_collection
WHEN $event = "CREATE"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "calendar.collection.created",
        producer: "lyxal_calendar",
        source: $after.id,
        payload: { collection_id: <string> $after.id, tenant: <string> $after.tenant },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE calendar_collection_deleted_event ON TABLE calendar_collection
WHEN $event = "UPDATE" AND $before.state = "active" AND $after.state = "deleting"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "calendar.collection.deleted",
        producer: "lyxal_calendar",
        source: $after.id,
        payload: { collection_id: <string> $after.id, tenant: <string> $after.tenant },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE calendar_collection_updated_event ON TABLE calendar_collection
WHEN $event = "UPDATE" AND $after.state = "active" AND record::exists($after.tenant) AND ($before.owner != $after.owner OR $before.timezone != $after.timezone)
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "calendar.collection.updated",
        producer: "lyxal_calendar",
        source: $after.id,
        payload: { collection_id: <string> $after.id, tenant: <string> $after.tenant },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE calendar_view_updated_event ON TABLE calendar_view
WHEN $event = "UPDATE"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "calendar.collection.updated",
        producer: "lyxal_calendar",
        source: $after.collection,
        payload: { collection_id: <string> $after.collection, tenant: <string> $after.tenant },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE calendar_object_changed_event ON TABLE calendar_object
WHEN $event IN ["CREATE", "UPDATE", "DELETE"] AND (SELECT VALUE state FROM ONLY ($after ?? $before).collection) = "active" AND record::exists(($after ?? $before).tenant)
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "calendar.object.changed",
        producer: "lyxal_calendar",
        source: ($after ?? $before).id,
        payload: { object_id: <string> ($after ?? $before).id, collection_id: <string> ($after ?? $before).collection, tenant: <string> ($after ?? $before).tenant, change: IF $event = "CREATE" { "created" } ELSE IF $event = "UPDATE" { "updated" } ELSE { "deleted" }, seq: (SELECT VALUE seq FROM ONLY ($after ?? $before).collection) },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE calendar_access_event ON TABLE calendar_access
WHEN $event IN ["CREATE", "UPDATE", "DELETE"] AND (SELECT VALUE state FROM ONLY ($after ?? $before).out) = "active" AND record::exists(($after ?? $before).tenant)
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: IF $event = "DELETE" { "calendar.access.revoked" } ELSE { "calendar.access.granted" },
        producer: "lyxal_calendar",
        source: ($after ?? $before).out,
        payload: { collection_id: <string> ($after ?? $before).out, tenant: <string> ($after ?? $before).tenant, grantee_id: <string> ($after ?? $before).in, level: ($after ?? $before).level },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE calendar_message_event ON TABLE calendar_message
WHEN $event = "UPDATE" AND $before.state = "pending" AND $after.state = "delivered"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "calendar.schedule.received",
        producer: "lyxal_calendar",
        source: $after.id,
        payload: { message_id: <string> $after.id, identity: <string> $after.recipient, tenant: <string> $after.tenant, method: $after.method },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE calendar_message_failed_event ON TABLE calendar_message
WHEN $event = "UPDATE" AND $after.author IS NOT NONE AND $before.state IN ["pending", "sent"] AND $after.state IN ["failed", "refused"]
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "calendar.schedule.failed",
        producer: "lyxal_calendar",
        source: $after.id,
        payload: { message_id: <string> $after.id, identity: <string> $after.author, tenant: <string> $after.tenant, object_id: IF $after.object IS NONE { NONE } ELSE { <string> $after.object }, method: $after.method, status: $after.status },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE calendar_import_event ON TABLE calendar_import
WHEN $event = "UPDATE" AND $before.state = "running" AND $after.state != "running"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "calendar.import.finished",
        producer: "lyxal_calendar",
        source: $after.id,
        payload: { import_id: <string> $after.id, identity: <string> $after.identity, tenant: <string> $after.tenant, state: $after.state, error: $after.error, total: $after.total, counts: $after.counts },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE calendar_feed_event ON TABLE calendar_feed
WHEN ($event = "CREATE" OR ($event = "UPDATE" AND $before.revoked_at IS NONE AND $after.revoked_at IS NOT NONE)) AND record::exists($after.tenant)
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: IF $event = "CREATE" { "calendar.feed.created" } ELSE { "calendar.feed.revoked" },
        producer: "lyxal_calendar",
        source: $after.id,
        payload: {
            feed_id: <string> $after.id, collection_id: <string> $after.collection, tenant: <string> $after.tenant, level: $after.level,
            -- Coupée par la maintenance ou la fin de l'agenda : personne
            actor: IF $event = "CREATE" { <string> $after.created_by } ELSE IF $auth.identity IS NOT NONE { <string> $auth.identity } ELSE { NONE }
        },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};
