-- ============================================================================
-- EVENTS : lyxal_connect
-- MODULE : lyxal_connect
-- RÔLE   : Journal chaîné et publication des événements connect.* (fn::event_publish vérifié)
-- ============================================================================
-- Exécutés dans la transaction de la mutation (.agents/AGENTS.md §5.6.1) : sans entrée au
-- journal ni événement publié, pas de mutation. Charges sans jeton, sans corps de webhook, sans
-- adresse, sans compte extérieur ni libellé : identifiants opaques, connecteur et codes
-- (décision L18). lyxal_connect ne connaît aucun consommateur ; le corps d'un message reçu se
-- lit par fn::connect_inbox_get, avec les droits du consommateur.

-- ----------------------------------------------------------------------------
-- connect.definition.published
-- ----------------------------------------------------------------------------

DEFINE EVENT OVERWRITE connect_definition_published_event ON TABLE connect_definition
WHEN $event = "CREATE"
THEN {
    fn::connect_audit_write({
        tenant: NONE,
        action: "definition.publish",
        actor: $after.author,
        target: $after.connector + "@" + $after.version,
        details: { fingerprint: $after.fingerprint, origin: $after.origin, major: $after.major }
    });
    fn::connect_emit("connect.definition.published", $after.id, {
        connector: $after.connector,
        version: $after.version,
        major: $after.major,
        fingerprint: $after.fingerprint,
        origin: $after.origin
    });
};

-- ----------------------------------------------------------------------------
-- connect.app.created, connect.app.updated, connect.app.disabled ; suppression journalisée
-- ----------------------------------------------------------------------------

DEFINE EVENT OVERWRITE connect_app_event ON TABLE connect_app
WHEN $event IN ["CREATE", "UPDATE", "DELETE"]
THEN {
    LET $row = IF $event = "DELETE" { $before } ELSE { $after };
    LET $kind = IF $event = "CREATE" { "created" }
        ELSE IF $event = "DELETE" { "deleted" }
        ELSE IF $before.state != $after.state AND $after.state = "disabled" { "disabled" }
        ELSE { "updated" };
    fn::connect_audit_write({
        tenant: $row.tenant,
        action: "app." + $kind,
        target: <string> $row.id,
        details: { connector: $row.connector, state: $row.state }
    });
    IF $kind != "deleted" {
        fn::connect_emit("connect.app." + $kind, $row.id, {
            app: <string> $row.id,
            tenant: fn::connect_tenant_text($row.tenant),
            connector: $row.connector,
            state: $row.state
        });
    };
};

-- ----------------------------------------------------------------------------
-- connect.connection.created
-- ----------------------------------------------------------------------------

DEFINE EVENT OVERWRITE connect_connection_created_event ON TABLE connect_connection
WHEN $event = "CREATE"
THEN {
    fn::connect_audit_write({
        tenant: $after.tenant,
        action: "connection.create",
        target: <string> $after.id,
        details: { connector: $after.connector, major: $after.major, auth_mode: $after.auth_mode, state: $after.state, scopes: $after.scopes }
    });
    fn::connect_emit("connect.connection.created", $after.id, {
        connection: <string> $after.id,
        tenant: <string> $after.tenant,
        connector: $after.connector,
        auth_mode: $after.auth_mode,
        state: $after.state
    });
};

-- ----------------------------------------------------------------------------
-- connect.connection.activated, .reauth_required, .error, .revoked, .deleted, .updated,
-- .refresh_failed ; portées changées et partages journalisés
-- ----------------------------------------------------------------------------
-- Les écritures du renouvellement réussi, des réservations et du dernier usage ne changent ni
-- l'état, ni le partage, ni les portées : elles ne produisent ni entrée ni événement.

DEFINE EVENT OVERWRITE connect_connection_changed_event ON TABLE connect_connection
WHEN $event = "UPDATE"
THEN {
    LET $payload = { connection: <string> $after.id, tenant: <string> $after.tenant, connector: $after.connector, state: $after.state };
    IF $before.state != $after.state {
        LET $kind = IF $after.state = "active" { "activated" } ELSE { $after.state };
        fn::connect_audit_write({
            tenant: $after.tenant,
            action: "connection." + $kind,
            target: <string> $after.id,
            details: { connector: $after.connector, from: $before.state, code: $after.last_error_code }
        });
        IF $kind != "pending" {
            fn::connect_emit("connect.connection." + $kind, $after.id, object::extend($payload, { code: $after.last_error_code }));
        };
    };
    IF !$before.refresh_exhausted AND $after.refresh_exhausted {
        fn::connect_emit("connect.connection.refresh_failed", $after.id, object::extend($payload, { code: $after.last_error_code, attempts: $after.refresh_attempts }));
    };
    IF $before.scopes != $after.scopes AND $before.state = $after.state {
        fn::connect_audit_write({
            tenant: $after.tenant,
            action: "connection.scopes",
            target: <string> $after.id,
            details: { added: array::complement($after.scopes, $before.scopes), removed: array::complement($before.scopes, $after.scopes) }
        });
    };
    IF $before.visibility != $after.visibility OR $before.roles != $after.roles OR $before.label != $after.label OR $before.config != $after.config {
        fn::connect_audit_write({
            tenant: $after.tenant,
            action: IF $before.visibility != $after.visibility OR $before.roles != $after.roles { "connection.share" } ELSE { "connection.update" },
            target: <string> $after.id,
            details: { visibility: $after.visibility, roles: $after.roles }
        });
        fn::connect_emit("connect.connection.updated", $after.id, object::extend($payload, { visibility: $after.visibility }));
    };
};

-- ----------------------------------------------------------------------------
-- connect.webhook.created, connect.webhook.expired, connect.webhook.deleted
-- ----------------------------------------------------------------------------

DEFINE EVENT OVERWRITE connect_webhook_event ON TABLE connect_webhook
WHEN $event = "CREATE" OR ($event = "UPDATE" AND $before.state != $after.state)
THEN {
    LET $kind = IF $event = "CREATE" { "created" } ELSE { $after.state };
    fn::connect_audit_write({
        tenant: $after.tenant,
        action: "webhook." + $kind,
        target: <string> $after.id,
        details: { connector: $after.connector, trigger: $after.trigger, kind: $after.kind, verification: $after.verification }
    });
    fn::connect_emit("connect.webhook." + $kind, $after.id, {
        webhook: <string> $after.id,
        tenant: fn::connect_tenant_text($after.tenant),
        connection: IF $after.connection IS NONE { NONE } ELSE { <string> $after.connection },
        connector: $after.connector,
        trigger: $after.trigger,
        subscriber: $after.subscriber.module
    });
};

-- ----------------------------------------------------------------------------
-- connect.webhook.received
-- ----------------------------------------------------------------------------

DEFINE EVENT OVERWRITE connect_inbox_received_event ON TABLE connect_inbox
WHEN $event = "CREATE"
THEN {
    LET $webhook = (SELECT connector, trigger, subscriber FROM ONLY $after.webhook);
    fn::connect_emit("connect.webhook.received", $after.id, {
        inbox: <string> $after.id,
        webhook: <string> $after.webhook,
        tenant: fn::connect_tenant_text($after.tenant),
        connection: IF $after.connection IS NONE { NONE } ELSE { <string> $after.connection },
        connector: $webhook.connector,
        trigger: $webhook.trigger,
        subscriber: $webhook.subscriber.module,
        provider_event_type: $after.event_type
    });
};
