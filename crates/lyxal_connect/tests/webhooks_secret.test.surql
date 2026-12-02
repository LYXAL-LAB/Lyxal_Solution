-- lyxal-test: assertions
-- Points d'arrivée (PR A4) : adresse réaffichée (droit, compte, journal), rotation sans coupure du
-- secret de signature (demande au nom de l'appelant, une à la fois, bascule et abandon réservés à
-- la session système, ancien secret accepté pendant le chevauchement puis détruit par la purge,
-- rotation restée en attente abandonnée), secret reçu à la poignée de main (une seule fois),
-- incohérences des déclarations de vérification (HMAC paramétré, signatures asymétriques, jeton
-- à préfixe), écritures directes refusées.
-- connecteurs: test_echo
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.manage", "connect.webhook.manage"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["connect.webhook.manage"] }
-- identité robot: { "id": "auth_session:robot", "pv": 1, "permissions": ["connect.worker"] }

-- préparation: organisations, identités, sessions ; connecteur test_echo publié ; connexion active
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $n IN ["admin", "membre"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    RELATE (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:admin LIMIT 1)->auth_has_role->auth_role:organization_admin;
    CREATE auth_identity:autre CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "autre@lyxal.test" } };
    RELATE auth_identity:autre->auth_member_of->auth_organization:beta;
    CREATE auth_session:autre CONTENT { identity: auth_identity:autre, organization: auth_organization:beta, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_identity:robot CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "robot@lyxal.test" } };
    CREATE auth_session:robot CONTENT { identity: auth_identity:robot, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    LET $pkg = fn::test_connector_test_echo();
    LET $package = fn::connect_package_register({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, header: $pkg.header, operations: $pkg.summaries, bundle: "liasse", origin: "release" });
    LET $begin = fn::connect_definition_publish_begin({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, origin: "release" });
    LET $operations = [fn::connect_operations_register({ token: $begin.data.token, connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, operations: $pkg.operations }).ok];
    LET $registered = fn::connect_definition_register({
        token: $begin.data.token, connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, bundle: "liasse",
        functions: $pkg.functions, data: $pkg.header, operations: $pkg.profiles,
        schemes: { auth: ["none", "api_key_header", "api_key_query", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer"], verification: ["hmac", "ed25519", "rsa_sha256", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"] }
    });
    IF !$package.ok OR !array::all($operations) OR !$registered.ok { THROW "PREPARATION_REFUSEE"; };
    CREATE connect_connection:echo CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:admin, label: "Écho", secret_path: "connect/connections/echo/credentials", state: "active", created_by: "system" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- test: points d'arrivée créés : origines du secret (tiré par Lyxal, saisi, reçu à la poignée de main) et poignées de main rendues
-- en tant que: admin
{
    LET $manual = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "event", key_hash: string::repeat("1", 64) });
    LET $meta = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "meta", key_hash: string::repeat("2", 64) });
    LET $asana = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "asana", key_hash: string::repeat("3", 64) });
    LET $discord = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "discord", key_hash: string::repeat("4", 64) });
    UPSERT passe:r SET manual = <string> $manual.data.id, meta = <string> $meta.data.id, asana = <string> $asana.data.id, discord = <string> $discord.data.id;
    RETURN $manual.ok AND $manual.data.secret = "generated" AND $manual.data.handshake IS NONE AND $manual.data.verification = "hmac"
        AND $manual.data.rotations = 0 AND $manual.data.previous_secret_path IS NONE AND $manual.data.url_revealed_at IS NONE
        AND $meta.data.secret = "supplied" AND $meta.data.handshake = "meta_hub_challenge"
        AND $asana.data.secret = "handshake" AND $asana.data.handshake = "asana_hook_secret"
        AND $discord.data.secret = "supplied" AND $discord.data.verification = "ed25519";
};

-- test: adresse réaffichée au nom de l'appelant : comptée, datée, chemin de la fiche rendu, jamais la clé
-- en tant que: admin
{
    LET $manual = (SELECT VALUE manual FROM ONLY passe:r);
    LET $first = fn::connect_webhook_url_reveal({ webhook: $manual });
    LET $second = fn::connect_webhook_url_reveal({ webhook: $manual });
    RETURN $first.ok AND $first.data.url_revealed_at IS NOT NONE AND $first.data.secret = "generated" AND $first.data.handshake IS NONE
        AND string::ends_with($first.data.secret_path, "/signing_secret")
        AND $first.data.key_hash IS NONE AND $first.data.key IS NONE
        AND (SELECT VALUE url_reveals FROM ONLY <record> $manual) = 2
        AND $second.data.url_revealed_at >= $first.data.url_revealed_at
        AND fn::connect_webhook_url_reveal({ webhook: "connect_webhook:absent" }).error.code = "CONNECT_WEBHOOK_NOT_FOUND"
        AND fn::connect_webhook_url_reveal({ webhook: $manual, inconnu: 1 }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: réaffichage refusé : membre sans connect.webhook.manage, autre organisation
-- en tant que: membre
RETURN fn::connect_webhook_url_reveal({ webhook: (SELECT VALUE manual FROM ONLY passe:r) }).error.code == "CONNECT_WEBHOOK_NOT_FOUND"
    AND fn::connect_webhook_rotate_begin({ webhook: (SELECT VALUE manual FROM ONLY passe:r) }).error.code == "CONNECT_WEBHOOK_NOT_FOUND";

-- test: une autre organisation ne réaffiche rien et ne fait rien tourner
-- en tant que: autre
RETURN fn::connect_webhook_url_reveal({ webhook: (SELECT VALUE manual FROM ONLY passe:r) }).error.code == "CONNECT_WEBHOOK_NOT_FOUND"
    AND fn::connect_webhook_rotate_begin({ webhook: (SELECT VALUE manual FROM ONLY passe:r) }).error.code == "CONNECT_WEBHOOK_NOT_FOUND";

-- test: réaffichage journalisé (webhook.url_reveal), sans clé ni secret
{
    LET $entries = (SELECT VALUE event FROM connect_audit WHERE event.action = "webhook.url_reveal" AND event.target = (SELECT VALUE manual FROM ONLY passe:r) ORDER BY seq ASC);
    RETURN array::len($entries) = 2 AND $entries[1].details.reveals = 2 AND $entries[0].actor = "auth_identity:admin"
        AND $entries[0].details.connector = "test_echo" AND !string::contains(<string> $entries, "signing_secret");
};

-- test: compteur de réaffichages forcé par écriture directe, refusé
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE manual FROM ONLY passe:r) SET url_reveals = 10, url_revealed_at = time::now();

-- test: rotation commencée au nom de l'appelant : chemin suivant réservé, chevauchement de 24 h par défaut ; bornes du chevauchement
-- en tant que: admin
{
    LET $manual = (SELECT VALUE manual FROM ONLY passe:r);
    LET $short = fn::connect_webhook_rotate_begin({ webhook: $manual, overlap_seconds: 60 });
    LET $long = fn::connect_webhook_rotate_begin({ webhook: $manual, overlap_seconds: 604801 });
    LET $begun = fn::connect_webhook_rotate_begin({ webhook: $manual });
    LET $again = fn::connect_webhook_rotate_begin({ webhook: $manual });
    RETURN $short.error.code = "CONNECT_INVALID_PARAMETERS" AND $long.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $begun.ok AND $begun.data.overlap_seconds = 86400 AND $begun.data.rotations = 1
        AND $begun.data.pending_secret_path = $begun.data.secret_path + "_r1"
        AND $begun.data.rotation_requested_at IS NOT NONE AND $begun.data.secret = "generated"
        AND $again.error.code = "CONNECT_WEBHOOK_ROTATION_IN_PROGRESS";
};

-- test: rotation en attente : nouveau secret accepté à la réception dès son rangement, ancien en service
{
    LET $resolved = fn::connect_webhook_resolve({ key_hash: string::repeat("1", 64) });
    RETURN $resolved.ok AND string::ends_with($resolved.data.pending_secret_path, "_r1")
        AND string::ends_with($resolved.data.secret_path, "/signing_secret") AND $resolved.data.previous_secret_path IS NONE
        AND !$resolved.data.awaiting_secret;
};

-- test: bascule, abandon et fin d'une rotation réservés à la session système
-- en tant que: admin
RETURN fn::connect_webhook_rotate_commit({ webhook: (SELECT VALUE manual FROM ONLY passe:r) }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_webhook_rotate_abort({ webhook: (SELECT VALUE manual FROM ONLY passe:r) }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_webhook_rotate_finish({ webhook: (SELECT VALUE manual FROM ONLY passe:r) }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_webhook_secret_learn({ webhook: (SELECT VALUE asana FROM ONLY passe:r) }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: bascule par écriture directe de l'appelant (chemin du secret), refusée
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE manual FROM ONLY passe:r) SET secret_path = "connect/webhooks/autre/signing_secret", rotation = NONE;

-- test: bascule : nouveau secret en service, ancien accepté jusqu'à la fin du chevauchement ; nouvelle rotation refusée pendant le chevauchement
{
    LET $manual = (SELECT VALUE manual FROM ONLY passe:r);
    LET $base = "connect/webhooks/" + record::id(<record> $manual) + "/signing_secret";
    LET $committed = fn::connect_webhook_rotate_commit({ webhook: $manual });
    LET $twice = fn::connect_webhook_rotate_commit({ webhook: $manual });
    LET $resolved = fn::connect_webhook_resolve({ key_hash: string::repeat("1", 64) });
    RETURN $committed.ok AND $committed.data.secret_path = $base + "_r1" AND $committed.data.previous_secret_path = $base
        AND $committed.data.previous_valid_until > time::now() + 23h AND $committed.data.previous_valid_until <= time::now() + 24h
        AND $committed.data.rotation_requested_at IS NONE
        AND $twice.error.code = "CONNECT_WEBHOOK_STATE_INVALID"
        AND $resolved.data.secret_path = $base + "_r1" AND $resolved.data.previous_secret_path = $base AND $resolved.data.pending_secret_path IS NONE;
};

-- test: nouvelle rotation pendant le chevauchement : refusée
-- en tant que: admin
RETURN fn::connect_webhook_rotate_begin({ webhook: (SELECT VALUE manual FROM ONLY passe:r) }).error.code == "CONNECT_WEBHOOK_ROTATION_IN_PROGRESS";

-- test: fin de rotation avant la fin du chevauchement : rien ; après : ancien secret détruit aussitôt, chevauchement effacé
{
    LET $manual = (SELECT VALUE manual FROM ONLY passe:r);
    LET $base = "connect/webhooks/" + record::id(<record> $manual) + "/signing_secret";
    LET $early = fn::connect_webhook_rotate_finish({ webhook: $manual });
    LET $fiche = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: $base, kind: "signing_key", consumers: ["lyxal_connect"], visibility: "restricted" });
    UPDATE <record> $manual SET previous_valid_until = time::now() - 1m;
    LET $resolved = fn::connect_webhook_resolve({ key_hash: string::repeat("1", 64) });
    LET $finished = fn::connect_webhook_rotate_finish({ webhook: $manual });
    LET $row = (SELECT * FROM ONLY <record> $manual);
    RETURN $early.ok AND !$early.data.finished AND $early.data.previous_secret_path = $base
        AND $fiche.ok AND $resolved.data.previous_secret_path IS NONE
        AND $finished.ok AND $finished.data.finished AND $row.previous_secret_path IS NONE AND $row.previous_valid_until IS NONE
        AND !record::exists(<record> $fiche.data.id) AND $row.secret_path = $base + "_r1";
};

-- test: rotation abandonnée après un échec de l'hôte : nouveau secret détruit, secret en service inchangé
-- en tant que: admin
{
    LET $begun = fn::connect_webhook_rotate_begin({ webhook: (SELECT VALUE manual FROM ONLY passe:r), overlap_seconds: 3600 });
    UPSERT passe:r SET pending = $begun.data.pending_secret_path;
    RETURN $begun.ok AND string::ends_with($begun.data.pending_secret_path, "_r2") AND $begun.data.overlap_seconds = 3600;
};

-- test: abandon par la session système (fiche du nouveau secret détruite), puis abandon rejoué sans effet
{
    LET $manual = (SELECT VALUE manual FROM ONLY passe:r);
    LET $fiche = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: (SELECT VALUE pending FROM ONLY passe:r), kind: "signing_key", consumers: ["lyxal_connect"], visibility: "restricted" });
    LET $aborted = fn::connect_webhook_rotate_abort({ webhook: $manual });
    LET $again = fn::connect_webhook_rotate_abort({ webhook: $manual });
    RETURN $fiche.ok AND $aborted.ok AND $aborted.data.rotation_requested_at IS NONE AND string::ends_with($aborted.data.secret_path, "_r1")
        AND !record::exists(<record> $fiche.data.id) AND $again.ok AND $aborted.data.rotations = 2;
};

-- test: rotation restée en attente plus de 15 minutes (arrêt du nœud) : abandonnée par la purge
-- en tant que: admin
RETURN fn::connect_webhook_rotate_begin({ webhook: (SELECT VALUE manual FROM ONLY passe:r) }).ok;

-- test: purge : rotation en attente ancienne abandonnée, rotation récente gardée
{
    LET $manual = (SELECT VALUE manual FROM ONLY passe:r);
    LET $recent = fn::connect_purge_due({});
    UPDATE <record> $manual SET rotation.requested_at = time::now() - 20m;
    LET $stale = fn::connect_purge_due({});
    LET $row = (SELECT * FROM ONLY <record> $manual);
    RETURN $recent.data.rotations_finished = 0 AND $recent.data.rotations_failed = 0
        AND $stale.data.rotations_finished = 1 AND $stale.data.rotations_failed = 0 AND $row.rotation IS NONE AND string::ends_with($row.secret_path, "_r1");
};

-- test: étapes d'une rotation journalisées (demande, bascule, fin, abandons), sans valeur
{
    LET $actions = (SELECT VALUE event.action FROM connect_audit WHERE event.target = (SELECT VALUE manual FROM ONLY passe:r) ORDER BY seq ASC);
    RETURN array::len(array::filter($actions, |$a| $a = "webhook.rotate_begin")) = 3
        AND array::len(array::filter($actions, |$a| $a = "webhook.rotate")) = 1
        AND array::len(array::filter($actions, |$a| $a = "webhook.rotate_finish")) = 1
        AND array::len(array::filter($actions, |$a| $a = "webhook.rotate_abort")) = 2;
};

-- test: secret reçu à la poignée de main : attendu, réservé une seule fois, réservation levée si l'écriture échoue ; jamais changé par une rotation
{
    LET $asana = (SELECT VALUE asana FROM ONLY passe:r);
    LET $waiting = fn::connect_webhook_resolve({ key_hash: string::repeat("3", 64) });
    LET $learned = fn::connect_webhook_secret_learn({ webhook: $asana });
    LET $twice = fn::connect_webhook_secret_learn({ webhook: $asana });
    LET $learned_view = fn::connect_webhook_resolve({ key_hash: string::repeat("3", 64) });
    LET $undone = fn::connect_webhook_secret_learn({ webhook: $asana, undo: true });
    LET $again = fn::connect_webhook_resolve({ key_hash: string::repeat("3", 64) });
    LET $relearned = fn::connect_webhook_secret_learn({ webhook: $asana });
    RETURN $waiting.data.awaiting_secret AND $learned.ok AND $learned.data.secret_learned_at IS NOT NONE
        AND $twice.error.code = "CONNECT_HANDSHAKE_INVALID" AND !$learned_view.data.awaiting_secret
        AND $undone.ok AND $undone.data.secret_learned_at IS NONE AND $again.data.awaiting_secret AND $relearned.ok
        AND fn::connect_webhook_secret_learn({ webhook: (SELECT VALUE manual FROM ONLY passe:r) }).error.code = "CONNECT_HANDSHAKE_INVALID"
        AND fn::connect_webhook_secret_learn({ webhook: "connect_webhook:absent" }).error.code = "CONNECT_WEBHOOK_NOT_FOUND"
        AND array::len(SELECT id FROM connect_audit WHERE event.action = "webhook.secret_learned" AND event.target = $asana) = 2;
};

-- test: secret reçu à la poignée de main : rotation refusée
-- en tant que: admin
RETURN fn::connect_webhook_rotate_begin({ webhook: (SELECT VALUE asana FROM ONLY passe:r) }).error.code == "CONNECT_WEBHOOK_STATE_INVALID";

-- test: point retiré : réaffichage et rotation refusés ; ses secrets (en service, ancien, nouveau) détruits ensemble
-- en tant que: admin
{
    LET $discord = (SELECT VALUE discord FROM ONLY passe:r);
    LET $begun = fn::connect_webhook_rotate_begin({ webhook: $discord });
    LET $deleted = fn::connect_webhook_delete({ webhook: $discord });
    RETURN $begun.ok AND $deleted.ok
        AND fn::connect_webhook_url_reveal({ webhook: $discord }).error.code = "CONNECT_WEBHOOK_STATE_INVALID"
        AND fn::connect_webhook_rotate_begin({ webhook: $discord }).error.code = "CONNECT_WEBHOOK_STATE_INVALID";
};

-- test: destruction des secrets d'un point retiré : secret en service et nouveau secret d'une rotation en attente
{
    LET $discord = (SELECT VALUE discord FROM ONLY passe:r);
    LET $row = (SELECT * FROM ONLY <record> $discord);
    LET $current = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: $row.secret_path, kind: "signing_key", consumers: ["lyxal_connect"], visibility: "restricted" });
    LET $pending = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: $row.rotation.secret_path, kind: "signing_key", consumers: ["lyxal_connect"], visibility: "restricted" });
    LET $destroyed = fn::connect_webhook_secret_destroy({ webhook: $discord });
    RETURN $current.ok AND $pending.ok AND $destroyed.ok AND $destroyed.data.secret_destroyed_at IS NOT NONE
        AND !record::exists(<record> $current.data.id) AND !record::exists(<record> $pending.data.id)
        AND $destroyed.data.rotation_requested_at IS NONE;
};

-- test: déclarations des vérifications : HMAC paramétré, signatures asymétriques, jeton à préfixe, secret de la poignée de main
RETURN fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "hmac", secret: "generated", signature: { header: "x-s", content: "timestamp.body" } }) == [["triggers.t", "CONNECT_SIGNATURE_REQUIRED"]]
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "hmac", secret: "generated", signature: { header: "x-s", content: "v0:timestamp:body", timestamp_header: "x-t" } }) == []
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "hmac", secret: "generated", signature: { header: "x-s", list: { timestamp: "t", signature: "v1" }, content: "timestamp.body" } }) == []
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "hmac", secret: "generated", signature: { header: "x-s", list: { signature: "v1" }, prefix: "v1=" } }) == [["triggers.t", "CONNECT_SIGNATURE_INVALID"]]
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "hmac", secret: "generated", signature: { header: "x-s", pointer: "/a" } }) == [["triggers.t", "CONNECT_SIGNATURE_INVALID"]]
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "ed25519", secret: "generated", signature: { header: "x-s" } }) == [["triggers.t", "CONNECT_SECRET_SUPPLIED_REQUIRED"]]
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "rsa_sha256", secret: "supplied", signature: { header: "x-s", algorithm: "sha1" } }) == [["triggers.t", "CONNECT_SIGNATURE_INVALID"]]
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "ed25519", secret: "supplied" }) == [["triggers.t", "CONNECT_SIGNATURE_REQUIRED"]]
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "shared_token", secret: "generated", signature: { header: "authorization", prefix: "Bearer " } }) == []
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "shared_token", secret: "generated", signature: { header: "x-t", encoding: "hex" } }) == [["triggers.t", "CONNECT_SIGNATURE_INVALID"]]
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "hmac", secret: "handshake", signature: { header: "x-s" } }) == [["triggers.t", "CONNECT_HANDSHAKE_REQUIRED"]]
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "hmac", secret: "generated", handshake: "notion_verification_token", signature: { header: "x-s" } }) == [["triggers.t", "CONNECT_HANDSHAKE_REQUIRED"]]
    AND fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "shared_token", secret: "handshake", handshake: "asana_hook_secret", signature: { header: "x-s" } }) == [["triggers.t", "CONNECT_SIGNATURE_INVALID"]]
    AND array::all(fn::test_connector_test_echo().header.triggers, |$t| $t.kind = "polling" OR fn::connect_trigger_problems(object::extend({ secret: "generated" }, $t)) == []);

-- test: en-tête refusé : valeur inconnue d'un paramètre de signature, schéma retiré de la liste fermée
{
    LET $base = object::extend(fn::test_connector_test_echo().header, { version: "0.2.0" });
    LET $check = |$data: object, $verification: array| fn::connect_definition_check({ data: $data, connector: "test_echo", version: "0.2.0", major: 0, operations: fn::test_connector_test_echo().profiles, schemes: { auth: ["none", "api_key_header", "api_key_query", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer"], verification: $verification, handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"] } });
    LET $one = |$trigger: object| object::extend($base, { triggers: [$trigger] });
    LET $sha512 = $check($one({ id: "x", kind: "webhook_manual", verification: "hmac", signature: { header: "x-s", algorithm: "sha512" } }), ["hmac", "shared_token"]);
    LET $content = $check($one({ id: "x", kind: "webhook_manual", verification: "hmac", signature: { header: "x-s", content: "body+timestamp" } }), ["hmac", "shared_token"]);
    LET $old = $check($one({ id: "x", kind: "webhook_manual", verification: "hmac_sha256_hex", signature: { header: "x-s" } }), ["hmac", "shared_token"]);
    LET $form = $check($one({ id: "x", kind: "webhook_manual", verification: "hmac", signature: { header: "x-s" }, body_format: "xml" }), ["hmac", "shared_token"]);
    LET $poll = $check($one({ id: "x", kind: "polling", operation: "changes_list", dedup: "key", body_format: "form" }), ["hmac", "shared_token"]);
    LET $valid = $check($base, ["hmac", "ed25519", "rsa_sha256", "shared_token"]);
    RETURN !$sha512.valid AND !$content.valid AND !$old.valid AND !$form.valid
        AND $poll.by_field["triggers.x"] == ["CONNECT_POLL_WEBHOOK_FIELD"] AND $valid.valid;
};

-- test: aides internes : chemin du premier secret, déclencheur en service, destruction d'une fiche, fin de rotation sans rien de dû
{
    LET $manual = <record> (SELECT VALUE manual FROM ONLY passe:r);
    LET $row = (SELECT * FROM ONLY $manual);
    RETURN fn::connect_webhook_secret_base($manual) = "connect/webhooks/" + <string> record::id($manual) + "/signing_secret"
        AND fn::connect_webhook_trigger($row).id = "event"
        AND fn::connect_webhook_trigger(object::extend($row, { trigger: "retire" })) IS NONE
        AND fn::connect_webhook_fiche_destroy($row, NONE) IS NONE
        AND fn::connect_webhook_fiche_destroy($row, "connect/webhooks/absent/signing_secret") IS NONE
        AND fn::connect_webhook_rotation_cleanup($row).acted = false
        AND fn::connect_webhook_rotation_cleanup($row).done;
};

-- test: fin de rotation hors session système : refusée sans rien détruire
-- en tant que: robot
RETURN fn::connect_webhook_rotation_cleanup({ previous_secret_path: "p", previous_valid_until: time::now() - 1h }).code == "CONNECT_PERMISSION_DENIED";
