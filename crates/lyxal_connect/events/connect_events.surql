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

-- Une écriture de garde seule (guarded_at : rattachement d'une connexion, fermeture rejouée d'une
-- application déjà désactivée) n'est ni journalisée ni publiée ; une écriture qui change aussi un
-- autre champ modifiable l'est toujours
DEFINE EVENT OVERWRITE connect_app_event ON TABLE connect_app
WHEN $event IN ["CREATE", "DELETE"] OR ($event = "UPDATE" AND ($before.guarded_at == $after.guarded_at OR [$before.label, $before.client_id, $before.settings, $before.state, $before.secret_path, $before.signing_key_path, $before.signing_key_configured] != [$after.label, $after.client_id, $after.settings, $after.state, $after.secret_path, $after.signing_key_path, $after.signing_key_configured]))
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
-- Points d'arrivée : réaffichage de l'adresse, étapes d'une rotation du secret de signature,
-- secret reçu à la poignée de main (journal seulement : chemins, dates et rangs, jamais de valeur)
-- ----------------------------------------------------------------------------

DEFINE EVENT OVERWRITE connect_webhook_secret_event ON TABLE connect_webhook
WHEN $event = "UPDATE" AND (
    $before.url_reveals != $after.url_reveals
    OR $before.rotation != $after.rotation
    OR $before.previous_secret_path != $after.previous_secret_path
    OR $before.rotation_unsettled_at != $after.rotation_unsettled_at
    OR $before.secret_learned_at != $after.secret_learned_at
    OR $before.secret_learning != $after.secret_learning
)
THEN {
    LET $base = { connector: $after.connector, trigger: $after.trigger, kind: $after.kind };
    LET $actions = array::filter([
        IF $before.url_reveals != $after.url_reveals { { action: "webhook.url_reveal", details: { reveals: $after.url_reveals } } } ELSE { NONE },
        IF $before.rotation IS NONE AND $after.rotation IS NOT NONE { { action: "webhook.rotate_begin", details: { rank: $after.rotations, overlap: <string> $after.rotation.overlap } } } ELSE { NONE },
        IF $before.rotation IS NOT NONE AND $after.rotation IS NONE AND $before.secret_path != $after.secret_path { { action: "webhook.rotate", details: { rank: $after.rotations, previous_valid_until: $after.previous_valid_until, previous_subscription_kept: $after.previous_subscription IS NOT NONE } } } ELSE { NONE },
        IF $before.rotation IS NOT NONE AND $after.rotation IS NONE AND $before.secret_path = $after.secret_path AND $after.secret_destroyed_at IS NONE { { action: "webhook.rotate_abort", details: { rank: $before.rotations } } } ELSE { NONE },
        IF $before.previous_secret_path IS NOT NONE AND $after.previous_secret_path IS NONE AND $after.secret_destroyed_at IS NONE { { action: "webhook.rotate_finish", details: { rank: $after.rotations } } } ELSE { NONE },
        IF $before.rotation_unsettled_at IS NONE AND $after.rotation_unsettled_at IS NOT NONE { { action: "webhook.rotate_unsettled", details: { rank: $after.rotations, unsettled: $after.rotations_unsettled } } } ELSE { NONE },
        IF $before.rotation_unsettled_at IS NOT NONE AND $after.rotation_unsettled_at IS NONE AND $after.secret_destroyed_at IS NONE { { action: "webhook.rotate_settled", details: { rank: $after.rotations, previous_valid_until: $after.previous_valid_until } } } ELSE { NONE },
        IF $before.secret_learned_at IS NONE AND $after.secret_learned_at IS NOT NONE { { action: "webhook.secret_learned", details: {} } } ELSE { NONE },
        IF $before.secret_learning IS NOT NONE AND $after.secret_learning IS NONE AND $after.secret_learned_at IS NONE { { action: "webhook.secret_learn_undo", details: {} } } ELSE { NONE }
    ], |$a| $a IS NOT NONE);
    FOR $a IN $actions {
        fn::connect_audit_write({
            tenant: $after.tenant,
            action: $a.action,
            target: <string> $after.id,
            details: object::extend($base, $a.details)
        });
    };
};

-- ----------------------------------------------------------------------------
-- connect.webhook.received (les éléments trouvés par interrogation sont signalés par lot :
-- connect.trigger.items)
-- ----------------------------------------------------------------------------

DEFINE EVENT OVERWRITE connect_inbox_received_event ON TABLE connect_inbox
WHEN $event = "CREATE" AND $after.webhook IS NOT NONE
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

-- ----------------------------------------------------------------------------
-- Abonnements d'interrogation : abonnement, intervalle modifié et désabonnement journalisés ;
-- connect.trigger.items (nouveautés d'une passe, en un lot) ; connect.trigger.cursor_reset
-- (curseur refusé par le fournisseur, repris neuf : des changements peuvent manquer)
-- ----------------------------------------------------------------------------

DEFINE EVENT OVERWRITE connect_poll_state_event ON TABLE connect_poll_state
WHEN $event IN ["CREATE", "DELETE"]
    OR ($event = "UPDATE" AND ($after.batch_seq != $before.batch_seq OR $after.cursor_resets != $before.cursor_resets OR $after.interval_seconds != $before.interval_seconds))
THEN {
    LET $row = IF $event = "DELETE" { $before } ELSE { $after };
    LET $payload = {
        poll: <string> $row.id,
        tenant: <string> $row.tenant,
        connection: <string> $row.connection,
        connector: $row.connector,
        trigger: $row.trigger,
        subscriber: $row.subscriber.module
    };
    IF $event IN ["CREATE", "DELETE"] {
        fn::connect_audit_write({
            tenant: $row.tenant,
            action: IF $event = "CREATE" { "trigger.subscribe" } ELSE { "trigger.unsubscribe" },
            target: <string> $row.id,
            details: { connector: $row.connector, trigger: $row.trigger, connection: <string> $row.connection, interval_seconds: $row.interval_seconds }
        });
    };
    IF $event = "UPDATE" AND $after.interval_seconds != $before.interval_seconds {
        fn::connect_audit_write({
            tenant: $row.tenant,
            action: "trigger.update",
            target: <string> $row.id,
            details: { connector: $row.connector, trigger: $row.trigger, connection: <string> $row.connection, interval_seconds: $after.interval_seconds, previous_interval_seconds: $before.interval_seconds }
        });
    };
    IF $event = "UPDATE" AND $after.batch_seq != $before.batch_seq {
        fn::connect_emit("connect.trigger.items", $after.id, object::extend($payload, {
            batch: $after.batch.seq,
            count: $after.batch.count,
            inbox: $after.batch.inbox
        }));
    };
    IF $event = "UPDATE" AND $after.cursor_resets != $before.cursor_resets {
        fn::connect_emit("connect.trigger.cursor_reset", $after.id, object::extend($payload, { code: "CONNECT_POLL_CURSOR_INVALID" }));
    };
};

-- ----------------------------------------------------------------------------
-- connect.webhook.remote_cleanup_failed (suppression chez le fournisseur abandonnée après les
-- reprises, plan §5.5) ; abandon journalisé
-- ----------------------------------------------------------------------------

DEFINE EVENT OVERWRITE connect_remote_cleanup_event ON TABLE connect_remote_cleanup
WHEN $event = "UPDATE" AND $before.state = "pending" AND $after.state = "abandoned"
THEN {
    fn::connect_audit_write({
        tenant: $after.tenant,
        action: "webhook.remote_cleanup_abandon",
        outcome: "failure",
        target: <string> $after.webhook,
        details: {
            connector: $after.connector,
            trigger: $after.trigger,
            connection: <string> $after.connection,
            previous: $after.previous,
            attempts: $after.attempts,
            code: "CONNECT_CLEANUP_EXHAUSTED",
            last_code: $after.last_code
        }
    });
    fn::connect_emit("connect.webhook.remote_cleanup_failed", $after.id, {
        cleanup: <string> $after.id,
        webhook: <string> $after.webhook,
        tenant: <string> $after.tenant,
        connection: <string> $after.connection,
        connector: $after.connector,
        trigger: $after.trigger,
        attempts: $after.attempts,
        code: "CONNECT_CLEANUP_EXHAUSTED",
        last_code: $after.last_code
    });
};
