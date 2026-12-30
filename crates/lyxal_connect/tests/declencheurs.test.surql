-- lyxal-test: assertions
-- Déclencheurs par interrogation (PR 5) : abonnement d'une connexion à un
-- déclencheur polling (droits, état, portées, configuration, unicité), liste, désabonnement ;
-- réservation sous bail à génération par la session système ; passes : premier passage sans rien
-- signaler, nouveautés rangées une fois dans la boîte d'arrivée et signalées en un lot,
-- déduplication par clé et par horodatage (repère fixe pendant une passe paginée), réservation
-- au fur et à mesure, curseur gardé à la fin de la passe, page suivante
-- reprise, garde de génération, échecs comptés et repoussés, curseur refusé repris neuf ;
-- suppression d'une connexion (abonnements d'interrogation supprimés, abonnements chez le
-- fournisseur à supprimer d'abord) ; sonde ; écritures directes refusées.
-- connecteurs: test_echo
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.use", "connect.connection.manage", "connect.webhook.manage"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.use"] }
-- identité gerant: { "id": "auth_session:gerant", "pv": 1, "permissions": ["connect.connection.read", "connect.webhook.manage"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["connect.webhook.manage", "connect.connection.manage"] }
-- identité robot: { "id": "auth_session:robot", "pv": 1, "permissions": ["connect.worker"] }

-- préparation: organisations, identités, sessions ; connecteur test_echo publié ; connexions
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $n IN ["admin", "membre", "gerant"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_identity:autre CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "autre@lyxal.test" } };
    RELATE auth_identity:autre->auth_member_of->auth_organization:beta;
    CREATE auth_session:autre CONTENT { identity: auth_identity:autre, organization: auth_organization:beta, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_identity:robot CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "robot@lyxal.test" } };
    CREATE auth_session:robot CONTENT { identity: auth_identity:robot, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    -- Paquet test_echo enregistré puis installé (comme PackageRegistry et DefinitionInstaller)
    LET $begin_pkg = fn::test_connector_test_echo();
    LET $begin_package = fn::connect_package_register({ connector: $begin_pkg.connector, version: $begin_pkg.version, fingerprint: $begin_pkg.fingerprint, header: $begin_pkg.header, operations: $begin_pkg.summaries, bundle: "liasse", origin: "release" });
    LET $begin = fn::connect_definition_publish_begin({ connector: $begin_pkg.connector, version: $begin_pkg.version, fingerprint: $begin_pkg.fingerprint, origin: "release" });
    LET $begin_operations = [fn::connect_operations_register({ token: $begin.data.token, connector: $begin_pkg.connector, version: $begin_pkg.version, fingerprint: $begin_pkg.fingerprint, operations: $begin_pkg.operations }).ok];
    LET $registered = fn::connect_definition_register({
        token: $begin.data.token, connector: $begin_pkg.connector, version: $begin_pkg.version, fingerprint: $begin_pkg.fingerprint, bundle: "liasse",
        functions: $begin_pkg.functions, data: $begin_pkg.header, operations: $begin_pkg.profiles,
        schemes: { auth: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "composite_key", "aws_sigv4"], verification: ["hmac", "ed25519", "rsa_sha256", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"] }
    });
    IF !$begin_package.ok OR !array::all($begin_operations) OR !$registered.ok { THROW "PREPARATION_REFUSEE"; };
    CREATE connect_connection:echo CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:admin, label: "Écho", secret_path: "connect/connections/echo/credentials", state: "active", created_by: "system" };
    CREATE connect_connection:privee CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:admin, visibility: "private", label: "Privée", secret_path: "connect/connections/privee/credentials", state: "active", created_by: "system" };
    CREATE connect_connection:oauth CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "oauth2_code", owner: auth_identity:admin, visibility: "organization", label: "OAuth", scopes: [], secret_path: "connect/connections/oauth/credentials", state: "active", created_by: "system" };
    CREATE connect_connection:attente CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:admin, label: "Attente", secret_path: "connect/connections/attente/credentials", state: "pending", created_by: "system" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- test: abonnement d'une connexion au déclencheur changes : première passe due aussitôt, sans curseur, journal
-- en tant que: admin
{
    LET $created = fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "changes", config: { list: "commandes" }, subscriber: { module: "lyxal_automation", ref: "flux-1" } });
    UPSERT passe:p SET changes = <string> $created.data.id;
    RETURN $created.ok AND $created.data.trigger = "changes" AND $created.data.dedup = "key" AND $created.data.interval_seconds = 300
        AND !$created.data.primed AND $created.data.next_run_at <= time::now() AND $created.data.config == { list: "commandes" }
        AND $created.data.created_by = "auth_identity:admin" AND $created.data.subscriber == { module: "lyxal_automation", ref: "flux-1" }
        AND $created.data.cursor IS NONE
        AND fn::connect_trigger_list({ tenant: "auth_organization:alpha" }).data.total = 1
        AND fn::connect_trigger_list({ tenant: "auth_organization:alpha", connection: "connect_connection:privee" }).data.total = 0;
};

-- test: second abonnement (déduplication par horodatage, intervalle choisi) ; même abonnement : refusé
-- en tant que: admin
{
    LET $recent = fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "recent", config: { list: "commandes" }, interval_seconds: 120 });
    UPSERT passe:p SET recent = <string> $recent.data.id;
    LET $twice = fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "changes", config: { list: "commandes" } });
    RETURN $recent.ok AND $recent.data.dedup = "timestamp" AND $recent.data.interval_seconds = 120
        AND $twice.error.code = "CONNECT_TRIGGER_EXISTS" AND $twice.error.details.poll = <record> (SELECT VALUE changes FROM ONLY passe:p);
};

-- test: abonnement refusé : déclencheur inconnu ou webhook, configuration invalide, intervalle, connexion absente, en attente, d'une autre organisation, portée manquante
-- en tant que: admin
RETURN fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "absent", config: { list: "a" } }).error.code == "CONNECT_TRIGGER_NOT_FOUND"
    AND fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "event" }).error.code == "CONNECT_TRIGGER_NOT_FOUND"
    AND fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "changes" }).error.code == "CONNECT_INPUT_INVALID"
    AND fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "changes", config: { list: "Pas Valide" } }).error.code == "CONNECT_INPUT_INVALID"
    AND fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "changes", config: { list: "a" }, interval_seconds: 10 }).error.code == "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:absente", trigger: "changes", config: { list: "a" } }).error.code == "CONNECT_CONNECTION_NOT_FOUND"
    AND fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:attente", trigger: "changes", config: { list: "a" } }).error.code == "CONNECT_CONNECTION_STATE_INVALID"
    AND fn::connect_trigger_subscribe({ tenant: "auth_organization:beta", connection: "connect_connection:echo", trigger: "changes", config: { list: "a" } }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:oauth", trigger: "changes", config: { list: "a" } }).error.details.missing == ["echo:read"]
    AND fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "changes", config: { list: "a" }, inconnu: 1 }).error.code == "CONNECT_INVALID_PARAMETERS";

-- préparation: connecteur désactivé pour l'organisation
{
    UPSERT connect_settings:alpha MERGE { tenant: auth_organization:alpha, disabled_connectors: ["test_echo"] };
};

-- test: connecteur désactivé pour l'organisation : abonnement refusé
-- en tant que: admin
RETURN fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "changes", config: { list: "autre" } }).error.code == "CONNECT_DEFINITION_DISABLED";

-- préparation: connecteur permis de nouveau ; connexion visible de toute l'organisation
{
    UPDATE connect_settings:alpha SET disabled_connectors = [];
    CREATE connect_connection:partagee CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:admin, visibility: "organization", label: "Partagée", secret_path: "connect/connections/partagee/credentials", state: "active", created_by: "system" };
};

-- test: une personne qui gère les déclencheurs sans droit d'usage de la connexion : refusé ; connexion qu'elle ne voit pas : introuvable
-- en tant que: gerant
RETURN fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:partagee", trigger: "changes", config: { list: "a" } }).error.code == "CONNECT_CONNECTION_NOT_USABLE"
    AND fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:privee", trigger: "changes", config: { list: "a" } }).error.code == "CONNECT_CONNECTION_NOT_FOUND"
    AND fn::connect_trigger_list({ tenant: "auth_organization:alpha" }).data.total = 2;

-- test: sans connect.webhook.manage : ni abonnement, ni liste, ni désabonnement
-- en tant que: membre
RETURN fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "changes", config: { list: "a" } }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_trigger_list({ tenant: "auth_organization:alpha" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_trigger_unsubscribe({ poll: (SELECT VALUE changes FROM ONLY passe:p) }).error.code == "CONNECT_POLL_NOT_FOUND";

-- test: une autre organisation ne voit pas l'abonnement
-- en tant que: autre
RETURN fn::connect_trigger_unsubscribe({ poll: (SELECT VALUE changes FROM ONLY passe:p) }).error.code == "CONNECT_POLL_NOT_FOUND"
    AND fn::connect_trigger_list({ tenant: "auth_organization:beta" }).data.total = 0
    AND fn::connect_trigger_list({ tenant: "auth_organization:alpha" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: réservation et passes réservées à la session système
-- en tant que: robot
RETURN fn::connect_poll_claim({ node: "n1" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_poll_commit({ poll: (SELECT VALUE changes FROM ONLY passe:p), generation: 1 }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_trigger_list({ tenant: "auth_organization:alpha" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: réservation des abonnements dus : génération, nœud, opération du déclencheur ; déjà réservés : rien de plus
{
    LET $claim = fn::connect_poll_claim({ node: "n1", limit: 10 });
    LET $again = fn::connect_poll_claim({ node: "n2", limit: 10 });
    LET $changes = array::find($claim.data.items, |$i| $i.trigger = "changes");
    UPSERT passe:p SET generation = $changes.generation;
    RETURN $claim.ok AND array::len($claim.data.items) = 2 AND $changes.generation = 1 AND $changes.operation = "test_echo@0/changes_list"
        AND $changes.dedup = "key" AND $changes.config == { list: "commandes" } AND $changes.cursor IS NONE AND !$changes.primed
        AND $changes.actor = "auth_identity:admin" AND $changes.connection = connect_connection:echo AND $changes.claim_until > time::now()
        AND $again.ok AND array::len($again.data.items) = 0
        AND fn::connect_poll_claim({ node: "n2", poll: (SELECT VALUE changes FROM ONLY passe:p) }).error.code = "CONNECT_POLL_IN_PROGRESS"
        AND fn::connect_poll_claim({ node: "n2", poll: "connect_poll_state:absent" }).error.code = "CONNECT_POLL_NOT_FOUND"
        AND fn::connect_poll_claim({}).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: premier passage : curseur courant pris, réservation gardée pour la seconde lecture ; rien n'est signalé, clés notées comme vues
{
    LET $poll = (SELECT VALUE changes FROM ONLY passe:p);
    LET $first = fn::connect_poll_commit({ poll: $poll, generation: 1, cursor: "c1", items: [{ key: "a", type: "created", data: { id: "a" } }] });
    LET $between = (SELECT * FROM ONLY <record> $poll);
    -- Seconde lecture, depuis le curseur : l'existant qu'un curseur inclusif rend encore
    LET $again = fn::connect_poll_commit({ poll: $poll, generation: 1, cursor: "c1", items: [{ key: "a", data: { id: "a" } }, { key: "a2", data: { id: "a2" } }] });
    LET $row = (SELECT * FROM ONLY <record> $poll);
    RETURN $first.ok AND $first.data.emitted = 0 AND !$first.data.primed AND $first.data.duplicates = 1
        AND $between.cursor = "c1" AND $between.claim_until > time::now() AND $between.primed_at IS NONE AND $between.last_success_at IS NONE
        AND $again.ok AND $again.data.emitted = 0 AND $again.data.primed
        AND $row.cursor = "c1" AND (SELECT VALUE record::id(id)[1] FROM connect_poll_seen WHERE poll = $row.id ORDER BY id) == ["a", "a2"] AND $row.claim_until IS NONE AND $row.next_run_at > time::now() + 4m
        AND count(SELECT id FROM connect_inbox) = 0 AND count(SELECT id FROM event_outbox WHERE event_type = "connect.trigger.items") = 0
        AND fn::connect_poll_commit({ poll: $poll, generation: 1, cursor: "c1" }).error.code = "CONNECT_POLL_FENCED";
};

-- test: passe suivante : nouveautés rangées une fois, doublons et éléments déjà vus écartés, lot signalé sans corps
{
    LET $poll = (SELECT VALUE changes FROM ONLY passe:p);
    UPDATE <record> $poll SET next_run_at = time::now() - 1s;
    LET $claim = fn::connect_poll_claim({ node: "n1", poll: $poll });
    LET $generation = $claim.data.items[0].generation;
    LET $page = fn::connect_poll_commit({ poll: $poll, generation: $generation, cursor: "c2", items: [
        { key: "a", type: "created", data: { id: "a" } },
        { key: "b", type: "created", data: { id: "b", secret_data: "corps-confidentiel" } },
        { key: "b", type: "created", data: { id: "b" } },
        { key: "c", type: "updated", data: { id: "c" } }
    ] });
    UPSERT passe:p SET inbox = $page.data.inbox;
    LET $events = (SELECT VALUE payload FROM event_outbox WHERE event_type = "connect.trigger.items");
    LET $rows = (SELECT provider_event_id, event_type, poll, webhook, source, connection FROM connect_inbox ORDER BY provider_event_id);
    RETURN $claim.data.items[0].generation = 2 AND $claim.data.items[0].cursor = "c1" AND $claim.data.items[0].primed
        AND $page.ok AND $page.data.emitted = 2 AND $page.data.duplicates = 2 AND array::len($page.data.inbox) = 2
        AND $rows.provider_event_id == ["b", "c"] AND $rows[0].poll = <record> $poll AND $rows[0].source = <record> $poll AND $rows[0].webhook IS NONE
        AND $rows[0].connection = connect_connection:echo
        AND array::len($events) = 1 AND $events[0].count = 2 AND $events[0].batch = 1 AND $events[0].connector = "test_echo" AND $events[0].trigger = "changes"
        AND $events[0].subscriber = "lyxal_automation" AND array::len($events[0].inbox) = 2 AND !string::contains(<string> $events, "corps-confidentiel")
        AND count(SELECT id FROM event_outbox WHERE event_type = "connect.webhook.received") = 0
        AND (SELECT VALUE [cursor, items_total, failures] FROM ONLY <record> $poll) == ["c2", 2, 0];
};

-- test: l'abonné lit l'élément avec ses droits et note son traitement
-- en tant que: admin
{
    LET $inbox = (SELECT VALUE inbox FROM ONLY passe:p);
    LET $read = fn::connect_inbox_get({ inbox: <string> $inbox[0] });
    LET $listed = fn::connect_inbox_list({ tenant: "auth_organization:alpha", poll: (SELECT VALUE changes FROM ONLY passe:p) });
    RETURN $read.ok AND $read.data.poll = <record> (SELECT VALUE changes FROM ONLY passe:p) AND $read.data.body.id IN ["b", "c"]
        AND $listed.data.total = 2 AND fn::connect_inbox_ack({ inbox: <string> $inbox[0] }).data.state = "dispatched";
};

-- test: intervalle modifié (fn::connect_trigger_update) : prochaine passe recalculée depuis la dernière passe réussie, journal
-- en tant que: admin
{
    LET $poll = (SELECT VALUE changes FROM ONLY passe:p);
    LET $initial = (SELECT last_success_at, next_run_at FROM ONLY <record> $poll);
    LET $longer = fn::connect_trigger_update({ poll: $poll, interval_seconds: 3600 });
    LET $shorter = fn::connect_trigger_update({ poll: $poll, interval_seconds: 60 });
    RETURN $longer.ok AND $longer.data.interval_seconds = 3600 AND $longer.data.next_run_at = $initial.last_success_at + 1h
        AND $shorter.ok AND $shorter.data.interval_seconds = 60
        AND $shorter.data.next_run_at >= $initial.last_success_at + 1m AND $shorter.data.next_run_at <= time::now() + 1m;
};

-- test: intervalle modifié : journalisé (trigger.update, ancien et nouvel intervalle)
{
    LET $poll = (SELECT VALUE changes FROM ONLY passe:p);
    LET $entries = (SELECT VALUE event.details FROM connect_audit WHERE event.action = "trigger.update" AND event.target = $poll ORDER BY seq ASC);
    RETURN $entries.interval_seconds == [3600, 60] AND $entries.previous_interval_seconds == [300, 3600]
        AND $entries[0].connector = "test_echo" AND $entries[0].trigger = "changes";
};

-- test: intervalle modifié avant le premier passage : prochaine passe inchangée ; refus (intervalle hors bornes, clé inconnue, abonnement absent)
-- en tant que: admin
{
    LET $recent = (SELECT VALUE recent FROM ONLY passe:p);
    LET $next = (SELECT VALUE next_run_at FROM ONLY <record> $recent);
    LET $updated = fn::connect_trigger_update({ poll: $recent, interval_seconds: 900 });
    RETURN $updated.ok AND $updated.data.interval_seconds = 900 AND $updated.data.next_run_at = $next
        AND fn::connect_trigger_update({ poll: $recent, interval_seconds: 30 }).error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_trigger_update({ poll: $recent, interval_seconds: 90000 }).error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_trigger_update({ poll: $recent }).error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_trigger_update({ poll: $recent, interval_seconds: 120, inconnu: 1 }).error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_trigger_update({ poll: "connect_poll_state:absent", interval_seconds: 120 }).error.code = "CONNECT_POLL_NOT_FOUND";
};

-- test: intervalle modifié sans connect.webhook.manage, ou par une autre organisation : abonnement introuvable
-- en tant que: membre
RETURN fn::connect_trigger_update({ poll: (SELECT VALUE changes FROM ONLY passe:p), interval_seconds: 120 }).error.code == "CONNECT_POLL_NOT_FOUND";

-- test: intervalle modifié par une autre organisation : abonnement introuvable
-- en tant que: autre
RETURN fn::connect_trigger_update({ poll: (SELECT VALUE changes FROM ONLY passe:p), interval_seconds: 120 }).error.code == "CONNECT_POLL_NOT_FOUND";

-- test: intervalle modifié par une personne qui gère les déclencheurs sans droit d'usage de la connexion : permis (l'auteur reste celui de l'abonnement)
-- en tant que: gerant
{
    LET $updated = fn::connect_trigger_update({ poll: (SELECT VALUE changes FROM ONLY passe:p), interval_seconds: 300 });
    RETURN $updated.ok AND $updated.data.interval_seconds = 300 AND $updated.data.created_by = "auth_identity:admin";
};

-- test: intervalle remis : prochaine passe recalculée
RETURN (SELECT VALUE interval_seconds FROM ONLY <record> (SELECT VALUE changes FROM ONLY passe:p)) = 300
    AND fn::connect_trigger_update({ poll: (SELECT VALUE recent FROM ONLY passe:p), interval_seconds: 120 }).data.interval_seconds = 120;

-- test: page suivante gardée (passe inachevée), reprise au même curseur, curseur gardé à la fin seulement
{
    LET $poll = (SELECT VALUE changes FROM ONLY passe:p);
    UPDATE <record> $poll SET next_run_at = time::now() - 1s;
    LET $generation = fn::connect_poll_claim({ node: "n1", limit: 1 }).data.items[0].generation;
    LET $p1 = fn::connect_poll_commit({ poll: $poll, generation: $generation, cursor: "ignoré", page: { page_token: "p2" }, done: false, items: [{ key: "d", data: { id: "d" } }] });
    LET $mid = (SELECT cursor, page, claim_until FROM ONLY <record> $poll);
    LET $p2 = fn::connect_poll_commit({ poll: $poll, generation: $generation, cursor: "c3", items: [{ key: "e", data: { id: "e" } }] });
    LET $end = (SELECT cursor, page, claim_until, items_total FROM ONLY <record> $poll);
    RETURN $p1.ok AND $p1.data.emitted = 1 AND $mid.cursor = "c2" AND $mid.page == { page_token: "p2" } AND $mid.claim_until > time::now()
        AND $p2.ok AND $end.cursor = "c3" AND $end.page IS NONE AND $end.claim_until IS NONE AND $end.items_total = 4
        AND count(SELECT id FROM event_outbox WHERE event_type = "connect.trigger.items") = 3;
};

-- test: passe arrêtée au plafond de pages : page gardée, prochaine passe due aussitôt
{
    LET $poll = (SELECT VALUE changes FROM ONLY passe:p);
    UPDATE <record> $poll SET next_run_at = time::now() - 1s;
    LET $generation = fn::connect_poll_claim({ node: "n1", poll: $poll }).data.items[0].generation;
    LET $stopped = fn::connect_poll_commit({ poll: $poll, generation: $generation, page: { page_token: "p9" }, items: [] });
    LET $row = (SELECT * FROM ONLY <record> $poll);
    LET $next = fn::connect_poll_claim({ node: "n1", poll: $poll }).data.items[0];
    LET $closed = fn::connect_poll_commit({ poll: $poll, generation: $next.generation, cursor: "c4", items: [] });
    RETURN $stopped.ok AND $row.page == { page_token: "p9" } AND $row.cursor = "c3" AND $row.next_run_at <= time::now() AND $row.claim_until IS NONE
        AND $next.page == { page_token: "p9" } AND $next.cursor = "c3"
        AND $closed.ok AND (SELECT VALUE [cursor, page] FROM ONLY <record> $poll) == ["c4", NONE];
};

-- test: réservation au fur et à mesure : instant rendu ; abonnement déjà réservé depuis le début de l'exécution (since) écarté, repris à l'exécution suivante
{
    LET $poll = (SELECT VALUE changes FROM ONLY passe:p);
    UPDATE <record> $poll SET next_run_at = time::now() - 1s;
    LET $first = fn::connect_poll_claim({ node: "n1", limit: 1 });
    -- Passe arrêtée au plafond de pages : de nouveau due aussitôt
    LET $stopped = fn::connect_poll_commit({ poll: $poll, generation: $first.data.items[0].generation, page: { page_token: "p10" }, items: [] });
    LET $same_run = fn::connect_poll_claim({ node: "n1", limit: 1, since: $first.data.at });
    LET $next_run = fn::connect_poll_claim({ node: "n1", limit: 1 });
    LET $closed = fn::connect_poll_commit({ poll: $poll, generation: $next_run.data.items[0].generation, items: [] });
    RETURN $first.ok AND type::is_datetime($first.data.at) AND $first.data.items[0].poll = <record> $poll
        AND $stopped.ok AND $same_run.ok AND array::len($same_run.data.items) = 0
        AND $next_run.data.items[0].poll = <record> $poll AND $next_run.data.items[0].page == { page_token: "p10" }
        AND $closed.ok AND (SELECT VALUE [cursor, page] FROM ONLY <record> $poll) == ["c4", NONE]
        AND fn::connect_poll_claim({ node: "n1", since: "hier" }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: déduplication par horodatage : plus ancien que le plus grand vu écarté, horodatage exigé
{
    LET $poll = (SELECT VALUE recent FROM ONLY passe:p);
    LET $g1 = (SELECT VALUE generation FROM ONLY passe:p);
    LET $first = fn::connect_poll_commit({ poll: $poll, generation: (SELECT VALUE claim_generation FROM ONLY <record> $poll), items: [{ key: "x", at: "2026-12-01T10:00:00Z", data: {} }] });
    UPDATE <record> $poll SET next_run_at = time::now() - 1s;
    LET $g = fn::connect_poll_claim({ node: "n1", poll: $poll }).data.items[0].generation;
    LET $missing = fn::connect_poll_commit({ poll: $poll, generation: $g, items: [{ key: "z", data: {} }] });
    LET $second = fn::connect_poll_commit({ poll: $poll, generation: $g, items: [
        { key: "y", at: "2026-12-01T09:00:00Z", data: {} },
        { key: "x", at: "2026-12-01T10:00:00Z", data: {} },
        { key: "w", at: "2026-12-01T10:00:00Z", data: {} },
        { key: "v", at: "2026-12-01T11:00:00.500Z", data: {} }
    ] });
    RETURN $first.ok AND $first.data.emitted = 0 AND $first.data.primed
        AND $missing.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $second.ok AND $second.data.emitted = 2
        AND (SELECT VALUE provider_event_id FROM connect_inbox WHERE poll = <record> $poll ORDER BY provider_event_id) == ["v", "w"]
        AND (SELECT VALUE high_water FROM ONLY <record> $poll) = d"2026-12-01T11:00:00.500Z";
};

-- test: déduplication par horodatage, pages des plus récents aux plus anciens : repère fixé au début de la passe, plus grand horodatage promu à la fin de la passe, même reprise à une autre exécution
{
    LET $poll = (SELECT VALUE recent FROM ONLY passe:p);
    UPDATE <record> $poll SET next_run_at = time::now() - 1s;
    LET $g1 = fn::connect_poll_claim({ node: "n1", poll: $poll }).data.items[0].generation;
    -- Page 1 (les plus récents), passe arrêtée au plafond de pages
    LET $p1 = fn::connect_poll_commit({ poll: $poll, generation: $g1, page: { page_token: "q2" }, items: [
        { key: "r3", at: "2026-12-01T14:00:00Z", data: {} },
        { key: "r2", at: "2026-12-01T13:00:00Z", data: {} }
    ] });
    LET $mid = (SELECT high_water, pass_high_water FROM ONLY <record> $poll);
    -- Page 2 reprise à l'exécution suivante : plus anciens que la page 1, plus récents que la
    -- passe précédente (11:00:00.500) sauf r0
    LET $g2 = fn::connect_poll_claim({ node: "n2", poll: $poll }).data.items[0].generation;
    LET $p2 = fn::connect_poll_commit({ poll: $poll, generation: $g2, items: [
        { key: "r1", at: "2026-12-01T12:00:00Z", data: {} },
        { key: "r0", at: "2026-12-01T11:00:00Z", data: {} }
    ] });
    LET $end = (SELECT high_water, pass_high_water FROM ONLY <record> $poll);
    RETURN $p1.ok AND $p1.data.emitted = 2 AND $mid.high_water = d"2026-12-01T11:00:00.500Z" AND $mid.pass_high_water = d"2026-12-01T14:00:00Z"
        AND $g2 = $g1 + 1 AND $p2.ok AND $p2.data.emitted = 1 AND $p2.data.duplicates = 1
        AND $end.high_water = d"2026-12-01T14:00:00Z" AND $end.pass_high_water IS NONE
        AND (SELECT VALUE provider_event_id FROM connect_inbox WHERE poll = <record> $poll ORDER BY provider_event_id) == ["r1", "r2", "r3", "v", "w"];
};

-- test: éléments hors contrat refusés (clé absente, données qui ne sont pas un objet) ; rien n'est écrit
{
    LET $poll = (SELECT VALUE changes FROM ONLY passe:p);
    UPDATE <record> $poll SET next_run_at = time::now() - 1s;
    LET $g = fn::connect_poll_claim({ node: "n1", poll: $poll }).data.items[0].generation;
    LET $refused = fn::connect_poll_commit({ poll: $poll, generation: $g, items: [{ data: {} }, { key: "k", data: "texte" }] });
    LET $failed = fn::connect_poll_commit({ poll: $poll, generation: $g, error: "CONNECT_RESPONSE_INVALID" });
    UPSERT passe:p SET failed_at = time::now();
    RETURN $refused.error.code = "CONNECT_INVALID_PARAMETERS" AND array::len($refused.error.details.fields.items) = 2
        AND $failed.ok AND $failed.data.failures = 1 AND $failed.data.next_run_at > time::now() + 4m
        AND (SELECT VALUE [last_error_code, cursor, claim_until] FROM ONLY <record> $poll) == ["CONNECT_RESPONSE_INVALID", "c4", NONE];
};

-- test: échecs répétés : intervalle doublé, 6 heures au plus ; une passe réussie remet le compte à zéro
{
    LET $poll = (SELECT VALUE changes FROM ONLY passe:p);
    UPDATE <record> $poll SET failures = 9, next_run_at = time::now() - 1s;
    LET $g = fn::connect_poll_claim({ node: "n1", poll: $poll }).data.items[0].generation;
    LET $failed = fn::connect_poll_commit({ poll: $poll, generation: $g, error: "CONNECT_REMOTE_UNAVAILABLE" });
    LET $g2 = fn::connect_poll_claim({ node: "n1", poll: $poll }).data.items[0].generation;
    LET $ok = fn::connect_poll_commit({ poll: $poll, generation: $g2, cursor: "c5" });
    RETURN $failed.data.failures = 10 AND $failed.data.next_run_at <= time::now() + 6h AND $failed.data.next_run_at > time::now() + 5h
        AND $ok.data.failures = 0 AND (SELECT VALUE last_error_code FROM ONLY <record> $poll) IS NONE;
};

-- test: curseur refusé par le fournisseur : repris neuf, premier passage refait sans rien signaler, avertissement
{
    LET $poll = (SELECT VALUE changes FROM ONLY passe:p);
    UPDATE <record> $poll SET next_run_at = time::now() - 1s;
    LET $g = fn::connect_poll_claim({ node: "n1", poll: $poll }).data.items[0].generation;
    LET $reset = fn::connect_poll_commit({ poll: $poll, generation: $g, reset: true });
    LET $row = (SELECT * FROM ONLY <record> $poll);
    LET $baseline = fn::connect_poll_commit({ poll: $poll, generation: $g, cursor: "neuf", items: [{ key: "f", data: {} }] });
    LET $second = fn::connect_poll_commit({ poll: $poll, generation: $g, cursor: "neuf", items: [{ key: "f", data: {} }, { key: "a", data: {} }] });
    LET $warning = (SELECT VALUE payload FROM event_outbox WHERE event_type = "connect.trigger.cursor_reset");
    RETURN $reset.ok AND !$reset.data.primed AND $row.cursor IS NONE AND $row.primed_at IS NONE AND $row.claim_until > time::now() AND $row.cursor_resets = 1
        AND $baseline.ok AND $baseline.data.emitted = 0 AND !$baseline.data.primed AND $second.data.emitted = 0 AND $second.data.primed
        AND array::len($warning) = 1 AND $warning[0].code = "CONNECT_POLL_CURSOR_INVALID" AND $warning[0].poll = <string> $poll;
};

-- test: connexion inutilisable : l'abonnement attend sans être réservé ni compté en échec
{
    UPDATE connect_connection:echo SET state = "reauth_required";
    UPDATE connect_poll_state SET next_run_at = time::now() - 1h;
    LET $claim = fn::connect_poll_claim({ node: "n1" });
    LET $one = fn::connect_poll_claim({ node: "n1", poll: (SELECT VALUE changes FROM ONLY passe:p) });
    LET $health = fn::connect_health({}).data;
    UPDATE connect_connection:echo SET state = "active";
    RETURN array::len($claim.data.items) = 0 AND array::len($one.data.items) = 0
        AND $health.polls_active = 0 AND $health.polls_overdue = 0 AND $health.polls_failing = 0;
};

-- test: sonde : abonnements en retard (dus depuis plus de 15 minutes) et en échec répété (5 de suite)
-- en tant que: robot
{
    LET $health = fn::connect_health({}).data;
    RETURN $health.polls_active = 2 AND $health.polls_overdue = 2 AND $health.polls_failing = 0;
};

-- test: sonde : échec répété compté
{
    UPDATE <record> (SELECT VALUE recent FROM ONLY passe:p) SET failures = 5, next_run_at = time::now() + 1h;
    LET $health = fn::connect_health({}).data;
    RETURN $health.polls_failing = 1 AND $health.polls_overdue = 1;
};

-- test: désabonnement : abonnement supprimé, passe en cours sans effet, éléments rangés gardés, journal
-- en tant que: admin
{
    LET $poll = (SELECT VALUE recent FROM ONLY passe:p);
    LET $deleted = fn::connect_trigger_unsubscribe({ poll: $poll });
    RETURN $deleted.ok AND $deleted.data.trigger = "recent" AND !record::exists(<record> $poll)
        AND fn::connect_trigger_unsubscribe({ poll: $poll }).error.code = "CONNECT_POLL_NOT_FOUND"
        AND fn::connect_inbox_list({ tenant: "auth_organization:alpha", poll: $poll }).data.total = 5;
};

-- test: désabonné pendant une passe : la passe n'écrit rien ; journal de l'abonnement et du désabonnement
{
    LET $poll = (SELECT VALUE recent FROM ONLY passe:p);
    RETURN fn::connect_poll_commit({ poll: $poll, generation: 1 }).error.code = "CONNECT_POLL_NOT_FOUND"
        AND count(SELECT id FROM connect_audit WHERE event.action = "trigger.subscribe") = 2
        AND count(SELECT id FROM connect_audit WHERE event.action = "trigger.unsubscribe") = 1;
};

-- test: abonnement créé directement hors de la fonction (curseur, réservation, autre auteur) : refusé
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_poll_state CONTENT {
    tenant: auth_organization:alpha, connection: connect_connection:echo, connector: "test_echo", major: 0, trigger: "changes",
    config: { list: "pirate" }, config_key: string::repeat("0", 64), dedup: "key", interval_seconds: 60, cursor: "falsifié",
    next_run_at: time::now(), created_by: "auth_identity:admin"
};

-- test: abonnement modifié directement (curseur, réservation) : refusé par la garde des champs
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE changes FROM ONLY passe:p) SET cursor = "falsifié", claim_generation = 99;

-- test: abonnement modifié directement (prochaine passe avancée sans changer l'intervalle) : refusé
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE changes FROM ONLY passe:p) SET next_run_at = time::now() - 1h;

-- test: abonnement modifié directement : rien n'a changé
RETURN (SELECT VALUE [cursor, claim_generation > 90] FROM ONLY <record> (SELECT VALUE changes FROM ONLY passe:p)) == ["neuf", false];

-- test: garde interne de création, vue et déclencheur polling
RETURN fn::connect_poll_write_allowed(NONE, { tenant: auth_organization:alpha, connection: connect_connection:echo, created_by: "system", claim_generation: 0, failures: 0, items_total: 0, batch_seq: 0, cursor_resets: 0, next_run_at: time::now() })
    AND !fn::connect_poll_write_allowed(NONE, { tenant: auth_organization:beta, connection: connect_connection:echo, created_by: "system", claim_generation: 0, failures: 0, items_total: 0, batch_seq: 0, cursor_resets: 0, next_run_at: time::now() })
    AND fn::connect_poll_view({ id: connect_poll_state:x, cursor: "secret", primed_at: time::now() }).primed
    AND fn::connect_poll_view({ id: connect_poll_state:x, cursor: "secret" }).cursor IS NONE
    AND fn::connect_poll_trigger(fn::connect_definition_current("test_echo", 0), "changes").reference = "test_echo@0/changes_list"
    AND fn::connect_poll_trigger(fn::connect_definition_current("test_echo", 0), "event") IS NONE
    AND fn::connect_poll_trigger(NONE, "changes") IS NONE
    AND fn::connect_poll_items({ dedup: "key" }, [{ key: "a" }, { key: "b" }, { key: "b" }], ["a"]).fresh == [{ key: "b" }];

-- test: déclencheur polling mal déclaré : refusé à l'enregistrement (opération, déduplication, entrée cursor, configuration, champs de webhook)
{
    LET $operations = [
        { id: "liste", effect: "read", inputs: ["list", "cursor"] },
        { id: "ecrit", effect: "write", inputs: ["list"] }
    ];
    RETURN fn::connect_poll_trigger_problems({ id: "t", kind: "polling", operation: "liste", dedup: "key", config: { fields: { list: {} } } }, $operations) == []
        AND fn::connect_poll_trigger_problems({ id: "t", kind: "polling" }, $operations) == [["triggers.t", "CONNECT_POLL_OPERATION_REQUIRED"], ["triggers.t", "CONNECT_POLL_DEDUP_REQUIRED"]]
        AND fn::connect_poll_trigger_problems({ id: "t", kind: "polling", operation: "ecrit", dedup: "key", config: { fields: { autre: {} } } }, $operations)
            == [["triggers.t", "CONNECT_POLL_OPERATION_NOT_READ"], ["triggers.t", "CONNECT_POLL_CURSOR_INPUT_REQUIRED"], ["triggers.t", "CONNECT_POLL_CONFIG_NOT_INPUT"]]
        AND fn::connect_poll_trigger_problems({ id: "t", kind: "polling", operation: "liste", dedup: "key", verification: "shared_token" }, $operations) == [["triggers.t", "CONNECT_POLL_WEBHOOK_FIELD"]]
        AND fn::connect_definition_check({
            data: object::extend(fn::test_connector_test_echo().header, { version: "0.2.0", triggers: [{ id: "t", kind: "polling", operation: "message_send", dedup: "key" }] }),
            connector: "test_echo", version: "0.2.0", major: 0,
            operations: fn::test_connector_test_echo().profiles,
            schemes: { auth: ["bearer", "api_key_header", "oauth2_code"], apply: ["bearer", "api_key_header"], verification: [], handshake: [], encoder: [], subscription: [], signature: [] }
        }).by_field["triggers.t"] == ["CONNECT_POLL_OPERATION_NOT_READ", "CONNECT_POLL_CURSOR_INPUT_REQUIRED"];
};

-- préparation: point d'arrivée à abonnement d'une connexion à supprimer
{
    CREATE connect_connection:quitte CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:admin, label: "Quittée", secret_path: "connect/connections/quitte/credentials", state: "active", created_by: "system" };
    CREATE connect_webhook:abonne CONTENT {
        tenant: auth_organization:alpha, connection: connect_connection:quitte, connector: "test_echo", major: 0, trigger: "watch",
        kind: "webhook_subscription", verification: "shared_token", key_hash: string::repeat("7", 64), config: { list: "commandes" },
        secret_path: "connect/webhooks/abonne/signing_secret", subscription_id: "canal-1", subscription_resource: "res-1",
        expires_at: time::now() + 1d, state: "active", created_by: "auth_identity:admin"
    };
    CREATE connect_webhook:manuel CONTENT {
        tenant: auth_organization:alpha, connection: connect_connection:quitte, connector: "test_echo", major: 0, trigger: "event",
        kind: "webhook_manual", verification: "hmac", key_hash: string::repeat("8", 64),
        secret_path: "connect/webhooks/manuel/signing_secret", state: "active", created_by: "auth_identity:admin"
    };
};

-- test: abonnement d'interrogation de la connexion à supprimer
-- en tant que: admin
RETURN fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:quitte", trigger: "changes", config: { list: "commandes" } }).ok;

-- test: avant la suppression : aucun démontage possible (connexion active)
RETURN fn::connect_webhook_teardown_list({ connection: "connect_connection:quitte" }).error.code == "CONNECT_CONNECTION_STATE_INVALID"
    AND fn::connect_webhook_call_prepare({ webhook: "connect_webhook:abonne", teardown: true }).error.code == "CONNECT_CONNECTION_STATE_INVALID";

-- test: suppression d'une connexion : abonnements d'interrogation supprimés, points d'arrivée retirés
-- en tant que: admin
{
    LET $deleted = fn::connect_connection_delete({ connection: "connect_connection:quitte" });
    RETURN $deleted.ok AND count(SELECT id FROM connect_poll_state WHERE connection = connect_connection:quitte) = 0;
};

-- test: abonnements chez le fournisseur à supprimer d'abord (décision du CTO) : liste, contexte de suppression, journal de l'issue
{
    LET $list = fn::connect_webhook_teardown_list({ connection: "connect_connection:quitte" });
    LET $prepared = fn::connect_webhook_call_prepare({ webhook: "connect_webhook:abonne", teardown: true });
    LET $normal = fn::connect_webhook_call_prepare({ webhook: "connect_webhook:abonne" });
    LET $removed = fn::connect_webhook_remote_delete_record({ webhook: "connect_webhook:abonne", outcome: "removed" });
    LET $failed = fn::connect_webhook_remote_delete_record({ webhook: "connect_webhook:abonne", outcome: "failed", code: "CONNECT_REMOTE_UNAVAILABLE" });
    LET $entries = (SELECT VALUE event FROM connect_audit WHERE event.action = "webhook.remote_delete" ORDER BY seq);
    RETURN $list.ok AND count(SELECT id FROM connect_audit WHERE event.action = "trigger.unsubscribe") = 2 AND $list.data.items == [{ webhook: connect_webhook:abonne, connector: "test_echo", trigger: "watch", previous_subscription_id: NONE, previous_subscription_resource: NONE }]
        AND $prepared.ok AND $prepared.data.call.state = "deleted" AND $prepared.data.webhook.subscription_id = "canal-1"
        AND $prepared.data.call.base_url = "https://echo.lyxal.test/v1"
        AND $normal.error.code = "CONNECT_CONNECTION_STATE_INVALID"
        AND $removed.ok AND $failed.ok AND array::len($entries) = 2 AND $entries[0].details.previous = false
        AND $entries[0].outcome = "success" AND $entries[1].outcome = "failure" AND $entries[1].details.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND fn::connect_webhook_remote_delete_record({ webhook: "connect_webhook:absent", outcome: "removed" }).error.code = "CONNECT_WEBHOOK_NOT_FOUND"
        AND fn::connect_webhook_remote_delete_record({ webhook: "connect_webhook:abonne", outcome: "autre" }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: démontage réservé à la session système
-- en tant que: admin
RETURN fn::connect_webhook_teardown_list({ connection: "connect_connection:quitte" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_webhook_remote_delete_record({ webhook: "connect_webhook:abonne", outcome: "removed" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: secrets détruits : plus rien à démonter
{
    LET $cleaned = fn::connect_connection_secret_destroy({ connection: "connect_connection:quitte" });
    RETURN $cleaned.ok AND fn::connect_webhook_teardown_list({ connection: "connect_connection:quitte" }).error.code = "CONNECT_CONNECTION_STATE_INVALID"
        AND fn::connect_webhook_call_prepare({ webhook: "connect_webhook:abonne", teardown: true }).error.code = "CONNECT_CONNECTION_STATE_INVALID"
        AND fn::connect_webhook_teardown_list({ connection: "connect_connection:absente" }).error.code = "CONNECT_CONNECTION_NOT_FOUND";
};

-- test: 501 puis 1 200 éléments d'une même date (curseur inclusif) : rien au premier passage ni à la passe suivante, un seul signalé pour un vrai nouvel élément, même après un curseur repris neuf
{
    FOR $total IN [501, 1200] {
        LET $poll = type::record("connect_poll_state", "masse" + <string> $total);
        CREATE $poll CONTENT { tenant: auth_organization:alpha, connection: connect_connection:echo, connector: "test_echo", major: 0, trigger: "changes",
            config: { list: "m" }, config_key: "m" + <string> $total, dedup: "key", interval_seconds: 300, next_run_at: time::now(), created_by: "auth_identity:admin" };
        LET $lots = array::clump(array::map(array::range(0, $total), |$n| { key: "saisie-" + <string> $n + "|2026-12-01 10:00:00", at: "2026-12-01T10:00:00Z", data: {} }), 500);
        -- Lecture complète de l'existant : un lot de 500 par enregistrement, curseur au dernier
        LET $g1 = fn::connect_poll_claim({ node: "n1", poll: <string> $poll }).data.items[0].generation;
        LET $silent = array::map(array::concat($lots, $lots), |$lot, $n| fn::connect_poll_commit({ poll: <string> $poll, generation: $g1, items: $lot,
            cursor: "2026-12-01 10:00:00", done: ($n + 1) % array::len($lots) = 0 }));
        LET $g2 = fn::connect_poll_claim({ node: "n1", poll: <string> $poll }).data.items[0].generation;
        LET $next = array::map($lots, |$lot, $n| fn::connect_poll_commit({ poll: <string> $poll, generation: $g2, items: $lot,
            cursor: "2026-12-01 10:00:00", done: $n + 1 = array::len($lots) }));
        LET $g3 = fn::connect_poll_claim({ node: "n1", poll: <string> $poll }).data.items[0].generation;
        LET $reset = fn::connect_poll_commit({ poll: <string> $poll, generation: $g3, reset: true });
        LET $again = array::map(array::concat($lots, $lots), |$lot, $n| fn::connect_poll_commit({ poll: <string> $poll, generation: $g3, items: $lot,
            cursor: "2026-12-01 10:00:00", done: ($n + 1) % array::len($lots) = 0 }));
        LET $g4 = fn::connect_poll_claim({ node: "n1", poll: <string> $poll }).data.items[0].generation;
        LET $real = array::map(array::concat([[{ key: "nouvelle|2026-12-01 10:00:00", at: "2026-12-01T10:00:00Z", data: {} }]], $lots), |$lot, $n| fn::connect_poll_commit({
            poll: <string> $poll, generation: $g4, items: $lot, cursor: "2026-12-01 10:00:00", done: $n = array::len($lots) }));
        UPSERT type::record("passe", "masse" + <string> $total) SET emitted = [math::sum($silent.data.emitted), math::sum($next.data.emitted), math::sum($again.data.emitted), math::sum($real.data.emitted)],
            ok = array::all(array::flatten([$silent, $next, [$reset], $again, $real]).ok), noted = count(SELECT id FROM connect_poll_seen WHERE poll = $poll);
    };
    RETURN (SELECT emitted, ok, noted FROM ONLY passe:masse501) == { emitted: [0, 0, 0, 1], ok: true, noted: 502 }
        AND (SELECT emitted, ok, noted FROM ONLY passe:masse1200) == { emitted: [0, 0, 0, 1], ok: true, noted: 1201 };
};

-- test: purge des éléments vus : plus rendus pendant 7 jours de passes réussies ou abonnement supprimé ; abonnement à l'arrêt : gardés ; élément encore rendu : date rafraîchie
{
    UPDATE connect_poll_state:masse501 SET last_success_at = time::now() - 20d;
    DELETE connect_poll_state:masse1200;
    UPDATE connect_poll_seen SET seen_at = time::now() - 10d WHERE poll IN [connect_poll_state:masse501, connect_poll_state:masse1200];
    LET $stopped = fn::connect_purge_due({ limit: 5000 }).data.poll_seen;
    UPDATE connect_poll_state:masse501 SET last_success_at = time::now(), next_run_at = time::now();
    LET $g = fn::connect_poll_claim({ node: "n1", poll: "connect_poll_state:masse501" }).data.items[0].generation;
    LET $seen = fn::connect_poll_commit({ poll: "connect_poll_state:masse501", generation: $g, items: [{ key: "saisie-7|2026-12-01 10:00:00", data: {} }] });
    LET $running = fn::connect_purge_due({ limit: 5000 }).data.poll_seen;
    LET $left = (SELECT VALUE record::id(id)[1] FROM connect_poll_seen WHERE poll = connect_poll_state:masse501);
    DELETE connect_poll_state:masse501;
    DELETE connect_poll_seen WHERE poll = connect_poll_state:masse501;
    RETURN $stopped = 1201 AND $seen.data.emitted = 0 AND $running = 501 AND $left == ["saisie-7|2026-12-01 10:00:00"];
};

-- préparation: écritures des abonnements d'interrogation refusées par la table
{
    DEFINE TABLE OVERWRITE connect_poll_state TYPE NORMAL SCHEMAFULL PERMISSIONS FOR select FULL FOR create, update, delete NONE;
};

-- test: écritures refusées par la table, erreur explicite
-- en tant que: admin
RETURN fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "changes", config: { list: "nouvelle" } }).error.code == "CONNECT_WRITE_FORBIDDEN"
    AND fn::connect_trigger_update({ poll: (SELECT VALUE changes FROM ONLY passe:p), interval_seconds: 600 }).error.code == "CONNECT_WRITE_FORBIDDEN"
    AND fn::connect_trigger_unsubscribe({ poll: (SELECT VALUE changes FROM ONLY passe:p) }).error.code == "CONNECT_WRITE_FORBIDDEN";
