-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- EVENTS : lyxal_contacts — publications
-- MODULE : lyxal_contacts
-- RÔLE   : contacts.book.created, .updated, .deleted ; contacts.card.changed ;
--          contacts.access.granted, .revoked
-- ============================================================================
-- Publiés par fn::event_publish dans la transaction de la mutation ; une publication refusée l'annule.
-- Identifiants, organisation, sorte et numéro seulement : ni nom, ni UID, ni adresse. L'effacement par
-- étapes d'un carnet supprimé, ou d'une organisation, ne publie rien.

DEFINE EVENT OVERWRITE contacts_book_created_event ON TABLE contacts_book
WHEN $event = "CREATE"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "contacts.book.created",
        producer: "lyxal_contacts",
        source: $after.id,
        payload: { book_id: <string> $after.id, tenant: <string> $after.tenant },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE contacts_book_deleted_event ON TABLE contacts_book
WHEN $event = "UPDATE" AND $before.state = "active" AND $after.state = "deleting"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "contacts.book.deleted",
        producer: "lyxal_contacts",
        source: $after.id,
        payload: { book_id: <string> $after.id, tenant: <string> $after.tenant },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE contacts_book_updated_event ON TABLE contacts_book
WHEN $event = "UPDATE" AND $after.state = "active" AND record::exists($after.tenant) AND $before.owner != $after.owner
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "contacts.book.updated",
        producer: "lyxal_contacts",
        source: $after.id,
        payload: { book_id: <string> $after.id, tenant: <string> $after.tenant },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE contacts_view_updated_event ON TABLE contacts_view
WHEN $event = "UPDATE"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "contacts.book.updated",
        producer: "lyxal_contacts",
        source: $after.book,
        payload: { book_id: <string> $after.book, tenant: <string> $after.tenant },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE contacts_card_changed_event ON TABLE contacts_card
WHEN $event IN ["CREATE", "UPDATE", "DELETE"] AND (SELECT VALUE state FROM ONLY ($after ?? $before).book) = "active" AND record::exists(($after ?? $before).tenant)
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "contacts.card.changed",
        producer: "lyxal_contacts",
        source: ($after ?? $before).id,
        payload: { card_id: <string> ($after ?? $before).id, book_id: <string> ($after ?? $before).book, tenant: <string> ($after ?? $before).tenant, change: IF $event = "CREATE" { "created" } ELSE IF $event = "UPDATE" { "updated" } ELSE { "deleted" }, seq: (SELECT VALUE seq FROM ONLY ($after ?? $before).book) },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE contacts_access_event ON TABLE contacts_access
WHEN $event IN ["CREATE", "UPDATE", "DELETE"] AND (SELECT VALUE state FROM ONLY ($after ?? $before).out) = "active" AND record::exists(($after ?? $before).tenant)
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: IF $event = "DELETE" { "contacts.access.revoked" } ELSE { "contacts.access.granted" },
        producer: "lyxal_contacts",
        source: ($after ?? $before).out,
        payload: { book_id: <string> ($after ?? $before).out, tenant: <string> ($after ?? $before).tenant, grantee_id: <string> ($after ?? $before).in, level: ($after ?? $before).level },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE contacts_import_event ON TABLE contacts_import
WHEN $event = "UPDATE" AND $before.state = "running" AND $after.state != "running"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "contacts.import.finished",
        producer: "lyxal_contacts",
        source: $after.id,
        payload: { import_id: <string> $after.id, identity: <string> $after.identity, tenant: <string> $after.tenant, state: $after.state, error: $after.error, total: $after.total, counts: $after.counts },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};
