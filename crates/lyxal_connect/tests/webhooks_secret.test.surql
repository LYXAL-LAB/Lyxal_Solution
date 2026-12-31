-- lyxal-test: assertions
-- Points d'arrivée (PR A4) : adresse réaffichée (droit, compte, journal), rotation sans coupure du
-- secret de signature (demande au nom de l'appelant, une à la fois, bascule et abandon réservés à
-- la session système, ancien secret accepté pendant le chevauchement puis détruit par la purge,
-- rotation restée en attente abandonnée ; nouveau secret envoyé en place : jamais détruit sans
-- confirmation, bascule à issue inconnue et confirmation), secret reçu à la poignée de main
-- (réservation à échéance reprise après un arrêt, confirmée après le rangement, une seule fois),
-- incohérences des déclarations de vérification (HMAC paramétré, signatures asymétriques, jeton
-- à préfixe), écritures directes refusées ; abonnement recréé par une rotation : ancien abonnement
-- gardé et reçu pendant le chevauchement, supprimé à sa fin avant la destruction de l'ancien
-- secret (échec compté et repris, abandon au troisième, rien pendant une issue inconnue), aussi au
-- retrait du point et à la suppression de la connexion (décision du CTO du 2026-12-02).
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
        schemes: { auth: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "composite_key", "aws_sigv4"], verification: ["hmac", "ed25519", "rsa_sha256", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"] }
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
    AND fn::connect_webhook_rotate_remote_mark({ webhook: (SELECT VALUE manual FROM ONLY passe:r) }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_webhook_rotate_settled({ webhook: (SELECT VALUE manual FROM ONLY passe:r) }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_webhook_secret_learn({ webhook: (SELECT VALUE asana FROM ONLY passe:r), step: "reserve" }).error.code == "CONNECT_PERMISSION_DENIED";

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

-- test: nouveau secret envoyé à un abonnement modifié en place (envoi marqué) puis nœud arrêté
-- en tant que: admin
RETURN fn::connect_webhook_rotate_begin({ webhook: (SELECT VALUE manual FROM ONLY passe:r), overlap_seconds: 3600 }).ok;

-- test: envoi marqué : abandon refusé sans confirmation du fournisseur, purge qui bascule à issue inconnue sans rien détruire, ancien secret gardé après le chevauchement
{
    LET $manual = (SELECT VALUE manual FROM ONLY passe:r);
    LET $initial = (SELECT * FROM ONLY <record> $manual);
    LET $pending = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: $initial.rotation.secret_path, kind: "signing_key", consumers: ["lyxal_connect"], visibility: "restricted" });
    LET $marked = fn::connect_webhook_rotate_remote_mark({ webhook: $manual });
    LET $replayed = fn::connect_webhook_rotate_remote_mark({ webhook: $manual });
    LET $refused = fn::connect_webhook_rotate_abort({ webhook: $manual });
    LET $kept = (SELECT * FROM ONLY <record> $manual);
    UPDATE <record> $manual SET rotation.requested_at = time::now() - 20m;
    LET $purged = fn::connect_purge_due({});
    LET $row = (SELECT * FROM ONLY <record> $manual);
    LET $resolved = fn::connect_webhook_resolve({ key_hash: string::repeat("1", 64) });
    UPDATE <record> $manual SET previous_valid_until = time::now() - 1m;
    LET $late = fn::connect_purge_due({});
    LET $finish = fn::connect_webhook_rotate_finish({ webhook: $manual });
    LET $still = fn::connect_webhook_resolve({ key_hash: string::repeat("1", 64) });
    UPSERT passe:r SET unsettled_previous = $row.previous_secret_path, unsettled_fiche = <string> $pending.data.id;
    RETURN $pending.ok AND $marked.ok AND $kept.rotation.remote_at IS NOT NONE AND $replayed.ok
        AND $refused.error.code = "CONNECT_WEBHOOK_STATE_INVALID" AND $kept.rotation IS NOT NONE
        AND $purged.data.rotations_finished = 1 AND $row.rotation IS NONE AND $row.secret_path = $initial.rotation.secret_path
        AND $row.previous_secret_path = $initial.secret_path AND $row.rotation_unsettled_at IS NOT NONE AND $row.rotations_unsettled = 1
        AND record::exists(<record> $pending.data.id)
        AND $resolved.data.secret_path = $row.secret_path AND $resolved.data.previous_secret_path = $initial.secret_path
        AND $late.data.rotations_finished = 0 AND $late.data.rotations_failed = 0
        AND $finish.ok AND !$finish.data.finished AND $still.data.previous_secret_path = $initial.secret_path;
};

-- test: bascule à issue inconnue : nouvelle rotation refusée tant que l'issue n'est pas connue
-- en tant que: admin
RETURN fn::connect_webhook_rotate_begin({ webhook: (SELECT VALUE manual FROM ONLY passe:r) }).error.code == "CONNECT_WEBHOOK_ROTATION_IN_PROGRESS";

-- test: issue confirmée par connect.worker (nouveau secret réécrit chez le fournisseur) : ancien secret accepté une heure au moins
-- en tant que: robot
{
    LET $manual = (SELECT VALUE manual FROM ONLY passe:r);
    LET $settled = fn::connect_webhook_rotate_settled({ webhook: $manual });
    LET $again = fn::connect_webhook_rotate_settled({ webhook: $manual });
    RETURN $settled.ok AND $settled.data.rotation_unsettled_at IS NONE AND $settled.data.rotations_unsettled = 1
        AND $settled.data.previous_valid_until > time::now() + 59m AND $again.ok
        AND fn::connect_webhook_rotate_settled({ webhook: "connect_webhook:absent" }).error.code = "CONNECT_WEBHOOK_NOT_FOUND";
};

-- test: issue confirmée : fin du chevauchement ordinaire, ancien secret détruit par la purge, nouveau gardé
{
    LET $manual = (SELECT VALUE manual FROM ONLY passe:r);
    LET $fiche = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: (SELECT VALUE unsettled_previous FROM ONLY passe:r), kind: "signing_key", consumers: ["lyxal_connect"], visibility: "restricted" });
    UPDATE <record> $manual SET previous_valid_until = time::now() - 1m;
    LET $purged = fn::connect_purge_due({});
    LET $row = (SELECT * FROM ONLY <record> $manual);
    RETURN $fiche.ok AND $purged.data.rotations_finished = 1 AND $row.previous_secret_path IS NONE
        AND !record::exists(<record> $fiche.data.id) AND record::exists(<record> (SELECT VALUE unsettled_fiche FROM ONLY passe:r));
};

-- test: rotation suivante, sans envoi marqué
-- en tant que: admin
RETURN fn::connect_webhook_rotate_begin({ webhook: (SELECT VALUE manual FROM ONLY passe:r), overlap_seconds: 3600 }).ok;

-- test: bascule à issue inconnue sans envoi marqué refusée ; abandon sans envoi permis
{
    LET $manual = (SELECT VALUE manual FROM ONLY passe:r);
    LET $refused = fn::connect_webhook_rotate_commit({ webhook: $manual, settled: false });
    LET $aborted = fn::connect_webhook_rotate_abort({ webhook: $manual });
    RETURN $refused.error.code = "CONNECT_WEBHOOK_STATE_INVALID" AND $aborted.ok AND $aborted.data.rotation_requested_at IS NONE
        AND $aborted.data.rotation_unsettled_at IS NONE;
};

-- test: bascule à issue inconnue et confirmation journalisées, sans valeur
{
    LET $events = (SELECT VALUE event FROM connect_audit WHERE event.target = (SELECT VALUE manual FROM ONLY passe:r) ORDER BY seq ASC);
    LET $actions = array::map($events, |$e| $e.action);
    RETURN array::len(array::filter($actions, |$a| $a = "webhook.rotate_unsettled")) = 1
        AND array::len(array::filter($actions, |$a| $a = "webhook.rotate_settled")) = 1
        AND array::find($events, |$e| $e.action = "webhook.rotate_unsettled").details.unsettled = 1;
};

-- test: secret reçu à la poignée de main : réservation à échéance, confirmée après le rangement, levée, reprise après un arrêt du nœud ; une fois confirmé, plus aucun autre
{
    LET $asana = (SELECT VALUE asana FROM ONLY passe:r);
    LET $waiting = fn::connect_webhook_resolve({ key_hash: string::repeat("3", 64) });
    LET $reserved = fn::connect_webhook_secret_learn({ webhook: $asana, step: "reserve" });
    LET $busy = fn::connect_webhook_secret_learn({ webhook: $asana, step: "reserve" });
    LET $during = fn::connect_webhook_resolve({ key_hash: string::repeat("3", 64) });
    LET $wrong = fn::connect_webhook_secret_learn({ webhook: $asana, step: "confirm", token: "faux" });
    LET $released = fn::connect_webhook_secret_learn({ webhook: $asana, step: "release", token: $reserved.data.token });
    -- Arrêt du nœud entre la réservation et la confirmation : réservation échue, reprise
    LET $crashed = fn::connect_webhook_secret_learn({ webhook: $asana, step: "reserve" });
    UPDATE <record> $asana SET secret_learning.until = time::now() - 1s;
    LET $stuck = fn::connect_webhook_resolve({ key_hash: string::repeat("3", 64) });
    LET $resumed = fn::connect_webhook_secret_learn({ webhook: $asana, step: "reserve" });
    LET $late = fn::connect_webhook_secret_learn({ webhook: $asana, step: "confirm", token: $crashed.data.token });
    LET $confirmed = fn::connect_webhook_secret_learn({ webhook: $asana, step: "confirm", token: $resumed.data.token });
    LET $learned_view = fn::connect_webhook_resolve({ key_hash: string::repeat("3", 64) });
    LET $confirmed_again = fn::connect_webhook_secret_learn({ webhook: $asana, step: "reserve" });
    LET $release_after = fn::connect_webhook_secret_learn({ webhook: $asana, step: "release", token: $resumed.data.token });
    RETURN $waiting.data.awaiting_secret AND $reserved.ok AND string::len($reserved.data.token) > 30
        AND $reserved.data.secret_learning_until > time::now() + 4m AND $reserved.data.secret_learned_at IS NONE
        AND $busy.error.code = "CONNECT_HANDSHAKE_INVALID" AND $during.data.awaiting_secret
        AND $wrong.error.code = "CONNECT_HANDSHAKE_INVALID"
        AND $released.ok AND $released.data.secret_learning_until IS NONE AND $released.data.secret_learned_at IS NONE
        AND $crashed.ok AND $stuck.data.awaiting_secret
        AND $resumed.ok AND $resumed.data.token != $crashed.data.token
        AND $late.error.code = "CONNECT_HANDSHAKE_INVALID"
        AND $confirmed.ok AND $confirmed.data.secret_learned_at IS NOT NONE AND $confirmed.data.secret_learning_until IS NONE
        AND !$learned_view.data.awaiting_secret
        AND $confirmed_again.error.code = "CONNECT_HANDSHAKE_INVALID" AND $release_after.error.code = "CONNECT_HANDSHAKE_INVALID"
        AND fn::connect_webhook_secret_learn({ webhook: $asana }).error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_webhook_secret_learn({ webhook: (SELECT VALUE manual FROM ONLY passe:r), step: "reserve" }).error.code = "CONNECT_HANDSHAKE_INVALID"
        AND fn::connect_webhook_secret_learn({ webhook: "connect_webhook:absent", step: "reserve" }).error.code = "CONNECT_WEBHOOK_NOT_FOUND"
        AND array::len(SELECT id FROM connect_audit WHERE event.action = "webhook.secret_learned" AND event.target = $asana) = 1
        AND array::len(SELECT id FROM connect_audit WHERE event.action = "webhook.secret_learn_undo" AND event.target = $asana) = 1
        AND !string::contains(<string> (SELECT VALUE event FROM connect_audit WHERE event.target = $asana), $resumed.data.token);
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

-- test: déclarations de la vérification Svix : identifiant signé, liste « version,signature », secret saisi encodé et préfixé
{
    LET $svix = { header: "svix-signature", id_header: "svix-id", timestamp_header: "svix-timestamp", content: "id.timestamp.body", encoding: "base64", secret_encoding: "base64", secret_prefix: "whsec_", list: { form: "versioned", signature: "v1" } };
    LET $problems = |$secret: string, $signature: object| fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "hmac", secret: $secret, signature: $signature });
    LET $refused = [["triggers.t", "CONNECT_SIGNATURE_INVALID"]];
    RETURN $problems("supplied", $svix) == []
        -- Contenu à identifiant sans son en-tête, en-tête d'identifiant sans ce contenu
        AND $problems("supplied", object::remove($svix, "id_header")) == $refused
        AND $problems("supplied", object::extend($svix, { content: "timestamp.body" })) == $refused
        -- Horodatage exigé ; liste « version,signature » : jamais d'horodatage dans la liste, ni de préfixe
        AND $problems("supplied", object::remove($svix, "timestamp_header")) == [["triggers.t", "CONNECT_SIGNATURE_REQUIRED"]]
        AND $problems("supplied", object::extend($svix, { list: { form: "versioned", signature: "v1", timestamp: "t" } })) == $refused
        AND $problems("supplied", object::extend($svix, { prefix: "v1," })) == $refused
        -- Liste de paires : l'horodatage reste dans la liste
        AND $problems("supplied", { header: "x-s", timestamp_header: "x-t", content: "timestamp.body", list: { form: "pairs", signature: "v1" } }) == $refused
        -- Secret encodé : saisi (ou rendu par le fournisseur), jamais tiré par Lyxal ; préfixe avec l'encodage seulement
        AND $problems("generated", $svix) == $refused
        AND $problems("supplied", object::remove($svix, "secret_encoding")) == $refused
        -- Paramètres propres au HMAC refusés aux autres schémas
        AND fn::connect_trigger_problems({ id: "t", kind: "webhook_manual", verification: "ed25519", secret: "supplied", signature: { header: "x-s", secret_encoding: "base64" } }) == $refused;
};

-- test: en-tête refusé : forme de liste, encodage ou préfixe de secret hors des listes fermées
{
    LET $base = object::extend(fn::test_connector_test_echo().header, { version: "0.2.0" });
    LET $svix = array::find($base.triggers, |$t| $t.id = "svix");
    LET $check = |$signature: object| fn::connect_definition_check({ data: object::extend($base, { triggers: [object::extend($svix, { signature: object::extend($svix.signature, $signature) })] }), connector: "test_echo", version: "0.2.0", major: 0, operations: fn::test_connector_test_echo().profiles, schemes: { auth: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "composite_key", "aws_sigv4"], verification: ["hmac", "shared_token", "ed25519", "rsa_sha256"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"] } });
    RETURN ($check({})).valid
        AND !($check({ list: { form: "spaced", signature: "v1" } })).valid
        AND !($check({ secret_encoding: "hex" })).valid
        AND !($check({ secret_prefix: "whsec avec espace" })).valid
        AND !($check({ id_header: "Svix Id" })).valid
        AND !($check({ content: "id.body" })).valid;
};

-- test: en-tête refusé : valeur inconnue d'un paramètre de signature, schéma retiré de la liste fermée
{
    LET $base = object::extend(fn::test_connector_test_echo().header, { version: "0.2.0" });
    LET $check = |$data: object, $verification: array| fn::connect_definition_check({ data: $data, connector: "test_echo", version: "0.2.0", major: 0, operations: fn::test_connector_test_echo().profiles, schemes: { auth: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "composite_key", "aws_sigv4"], verification: $verification, handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"] } });
    LET $one = |$trigger: object| object::extend($base, { triggers: [$trigger] });
    LET $sha512 = $check($one({ id: "x", kind: "webhook_manual", verification: "hmac", signature: { header: "x-s", algorithm: "sha512" } }), ["hmac", "shared_token"]);
    LET $content = $check($one({ id: "x", kind: "webhook_manual", verification: "hmac", signature: { header: "x-s", content: "timestamp-body" } }), ["hmac", "shared_token"]);
    LET $old = $check($one({ id: "x", kind: "webhook_manual", verification: "hmac_sha256_hex", signature: { header: "x-s" } }), ["hmac", "shared_token"]);
    LET $form = $check($one({ id: "x", kind: "webhook_manual", verification: "hmac", signature: { header: "x-s" }, body_format: "xml" }), ["hmac", "shared_token"]);
    LET $poll = $check($one({ id: "x", kind: "polling", operation: "changes_list", dedup: "key", body_format: "form" }), ["hmac", "shared_token"]);
    LET $valid = $check($base, ["hmac", "ed25519", "rsa_sha256", "shared_token"]);
    RETURN !$sha512.valid AND !$content.valid AND !$old.valid AND !$form.valid
        AND $poll.by_field["triggers.x"] == ["CONNECT_POLL_WEBHOOK_FIELD"] AND $valid.valid;
};

-- test: déclarations du lot F5 : contenus « corps+horodatage » et « horodatage:corps », horodatage en date ISO 8601, lot à la racine, identifiant réuni de plusieurs champs
{
    LET $base = object::extend(fn::test_connector_test_echo().header, { version: "0.2.0" });
    LET $schemes = { auth: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "composite_key", "aws_sigv4"], verification: ["hmac", "shared_token", "ed25519", "rsa_sha256"], handshake: ["slack_url_verification", "head_ok", "webhook_id_ping"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"] };
    LET $check = |$trigger: object| fn::connect_definition_check({ data: object::extend($base, { triggers: [object::extend({ id: "x", kind: "webhook_manual", verification: "hmac", secret: "supplied", signature: { header: "x-s" }, labels: { name: "connect.test_echo.event" } }, $trigger)] }), connector: "test_echo", version: "0.2.0", major: 0, operations: fn::test_connector_test_echo().profiles, schemes: $schemes });
    LET $signed = |$signature: object| $check({ signature: object::extend({ header: "x-s" }, $signature) });
    LET $box = $signed({ content: "body+timestamp", timestamp_header: "x-t", timestamp_unit: "iso8601" });
    LET $webflow = $signed({ content: "timestamp:body", timestamp_header: "x-t", timestamp_unit: "milliseconds" });
    LET $missing = $signed({ content: "body+timestamp" });
    LET $unit = $signed({ content: "timestamp:body", timestamp_header: "x-t", timestamp_unit: "rfc2822" });
    LET $root = $check({ items: "", event_id_fields: ["/a", "/b/0"] });
    LET $number = $check({ items: 1 });
    LET $single = $check({ event_id_fields: ["/a"] });
    LET $twice = $check({ event_id_fields: ["/a", "/a"] });
    LET $head = $check({ handshake: "head_ok" });
    LET $ping = $check({ handshake: "webhook_id_ping" });
    LET $unknown = $check({ handshake: "head" });
    RETURN $box.valid AND $webflow.valid AND $root.valid AND $head.valid AND $ping.valid
        AND $missing.by_field["triggers.x"] == ["CONNECT_SIGNATURE_REQUIRED"]
        AND !$unit.valid AND !$number.valid AND !$single.valid AND !$twice.valid AND !$unknown.valid;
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

-- test: abonnements chez le fournisseur (canal Google, point Stripe) créés et notés pour la rotation qui les recrée
-- en tant que: admin
{
    LET $watch = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "watch", key_hash: string::repeat("5", 64), config: { list: "chantiers" } });
    LET $graph = fn::connect_webhook_create({ tenant: "auth_organization:alpha", connection: "connect_connection:echo", trigger: "graph", key_hash: string::repeat("6", 64) });
    UPSERT passe:p SET watch = <string> $watch.data.id, graph = <string> $graph.data.id;
    RETURN $watch.ok AND $graph.ok AND $watch.data.previous_subscription_id IS NONE AND $watch.data.previous_subscriptions_abandoned = 0;
};

-- test: abonnement en service noté (session système), rotation commencée au nom de l'appelant
{
    LET $watch = (SELECT VALUE watch FROM ONLY passe:p);
    LET $graph = (SELECT VALUE graph FROM ONLY passe:p);
    LET $a = fn::connect_webhook_renewed({ webhook: $watch, expires_at: time::now() + 5d, subscription_id: "canal-1", subscription_resource: "ressource-1" });
    LET $b = fn::connect_webhook_renewed({ webhook: $graph, expires_at: time::now() + 2d, subscription_id: "abo-1" });
    RETURN $a.ok AND $b.ok;
};

-- test: rotations commencées
-- en tant que: admin
RETURN fn::connect_webhook_rotate_begin({ webhook: (SELECT VALUE watch FROM ONLY passe:p) }).ok
    AND fn::connect_webhook_rotate_begin({ webhook: (SELECT VALUE graph FROM ONLY passe:p), overlap_seconds: 3600 }).ok;

-- test: bascule d'un abonnement recréé : l'ancien est gardé jusqu'à la fin du chevauchement (décision du CTO du 2026-12-02), ses messages reçus avec l'ancien secret
{
    LET $watch = (SELECT VALUE watch FROM ONLY passe:p);
    LET $initial_row = (SELECT * FROM ONLY <record> $watch);
    LET $committed = fn::connect_webhook_rotate_commit({ webhook: $watch, subscription_id: "canal-2", subscription_resource: "ressource-2", expires_at: time::now() + 7d });
    LET $graph = fn::connect_webhook_rotate_commit({ webhook: (SELECT VALUE graph FROM ONLY passe:p), subscription_id: "abo-2", expires_at: time::now() + 3d });
    LET $row = (SELECT * FROM ONLY <record> $watch);
    LET $resolved = fn::connect_webhook_resolve({ key_hash: string::repeat("5", 64) });
    LET $due = fn::connect_webhook_previous_due({});
    LET $renew = fn::connect_webhook_renew_due({ within: 30d });
    RETURN $committed.ok AND $graph.ok AND $committed.data.subscription_id = "canal-2"
        AND $committed.data.previous_subscription_id = "canal-1" AND $committed.data.previous_subscription_resource = "ressource-1"
        AND $committed.data.previous_subscription_expires_at = $initial_row.expires_at AND $committed.data.previous_subscription_attempts = 0
        AND $row.previous_subscription.subscription_id = "canal-1" AND $row.previous_secret_path = $initial_row.secret_path
        AND $resolved.data.previous_subscription_id = "canal-1" AND $resolved.data.previous_secret_path = $initial_row.secret_path
        AND $resolved.data.subscription_id = "canal-2"
        AND $due.data.items == []
        AND array::all($renew.data.items, |$i| $i.subscription_id IN ["canal-2", "abo-2"])
        AND array::len(SELECT id FROM connect_audit WHERE event.action = "webhook.rotate" AND event.target = $watch AND event.details.previous_subscription_kept = true) = 1;
};

-- test: ancien abonnement forcé par écriture directe de l'appelant, refusé
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE watch FROM ONLY passe:p) SET previous_subscription = NONE;

-- test: anciens abonnements et leur issue réservés à la session système
-- en tant que: robot
RETURN fn::connect_webhook_previous_due({}).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_webhook_previous_removed({ webhook: (SELECT VALUE watch FROM ONLY passe:p), outcome: "removed" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: fin du chevauchement : ancien abonnement dû, ancien secret gardé tant qu'il n'est pas supprimé chez le fournisseur ; échec compté et repris, puis suppression et destruction de l'ancien secret
{
    LET $watch = (SELECT VALUE watch FROM ONLY passe:p);
    LET $row = (SELECT * FROM ONLY <record> $watch);
    LET $fiche = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: $row.previous_secret_path, kind: "signing_key", consumers: ["lyxal_connect"], visibility: "restricted" });
    UPDATE <record> $watch SET previous_valid_until = time::now() - 1m;
    LET $due = fn::connect_webhook_previous_due({});
    LET $kept = fn::connect_purge_due({});
    LET $finish = fn::connect_webhook_rotate_finish({ webhook: $watch });
    LET $held = record::exists(<record> $fiche.data.id);
    LET $failed = fn::connect_webhook_previous_removed({ webhook: $watch, outcome: "failed", code: "CONNECT_WEBHOOK_SUBSCRIPTION_FAILED" });
    LET $again = fn::connect_webhook_previous_due({});
    LET $removed = fn::connect_webhook_previous_removed({ webhook: $watch, outcome: "removed" });
    LET $replayed = fn::connect_webhook_previous_removed({ webhook: $watch, outcome: "removed" });
    LET $purged = fn::connect_purge_due({});
    LET $final_row = (SELECT * FROM ONLY <record> $watch);
    LET $events = (SELECT VALUE event FROM connect_audit WHERE event.action = "webhook.remote_delete" AND event.target = $watch ORDER BY seq ASC);
    RETURN $fiche.ok AND $due.data.items.webhook == [<record> $watch] AND $due.data.items[0].subscription_id = "canal-1"
        AND $due.data.items[0].subscription_resource = "ressource-1" AND !$due.data.items[0].expired AND $due.data.items[0].attempts = 0
        AND $kept.data.rotations_finished = 0 AND $finish.ok AND !$finish.data.finished AND $held
        AND $failed.ok AND $failed.data.outcome = "failed" AND $failed.data.previous_subscription_attempts = 1
        AND $again.data.items[0].attempts = 1
        AND $removed.data.outcome = "removed" AND $removed.data.previous_subscription_id IS NONE
        AND $replayed.ok AND $replayed.data.outcome IS NONE
        AND $purged.data.rotations_finished = 1 AND !record::exists(<record> $fiche.data.id)
        AND $final_row.previous_secret_path IS NONE AND $final_row.previous_subscription IS NONE AND $final_row.subscription_id = "canal-2"
        AND array::len($events) = 2 AND $events[0].outcome = "failure" AND $events[0].details.previous = true
        AND $events[0].details.code = "CONNECT_WEBHOOK_SUBSCRIPTION_FAILED" AND $events[1].details.outcome = "removed"
        AND !string::contains(<string> $events, "https://");
};

-- test: bascule à issue inconnue : ancien abonnement jamais dû tant que l'issue n'est pas levée ; ancien abonnement échu : rien à supprimer
{
    LET $graph = (SELECT VALUE graph FROM ONLY passe:p);
    UPDATE <record> $graph SET previous_valid_until = time::now() - 1m, rotation_unsettled_at = time::now();
    LET $unsettled = fn::connect_webhook_previous_due({});
    UPDATE <record> $graph SET rotation_unsettled_at = NONE, previous_subscription.expires_at = time::now() - 1m;
    LET $due = fn::connect_webhook_previous_due({});
    RETURN $unsettled.data.items == [] AND $due.data.items.webhook == [<record> $graph] AND $due.data.items[0].expired;
};

-- test: trois échecs : suppression abandonnée, comptée et journalisée, l'ancien secret peut être détruit
{
    LET $graph = (SELECT VALUE graph FROM ONLY passe:p);
    LET $first = fn::connect_webhook_previous_removed({ webhook: $graph, outcome: "failed" });
    LET $second = fn::connect_webhook_previous_removed({ webhook: $graph, outcome: "failed" });
    LET $third = fn::connect_webhook_previous_removed({ webhook: $graph, outcome: "failed" });
    LET $purged = fn::connect_purge_due({});
    LET $row = (SELECT * FROM ONLY <record> $graph);
    RETURN $first.data.outcome = "failed" AND $second.data.outcome = "failed" AND $third.data.outcome = "abandoned"
        AND $row.previous_subscription IS NONE AND $row.previous_subscriptions_abandoned = 1 AND $row.previous_secret_path IS NONE
        AND $purged.data.rotations_finished = 1
        AND array::len(SELECT id FROM connect_audit WHERE event.action = "webhook.remote_delete" AND event.target = $graph AND event.details.outcome = "abandoned" AND event.details.attempts = 3) = 1
        AND fn::connect_webhook_previous_removed({ webhook: $graph, outcome: "gone" }).error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_webhook_previous_removed({ webhook: "connect_webhook:absent", outcome: "removed" }).error.code = "CONNECT_WEBHOOK_NOT_FOUND";
};

-- test: nouvelle rotation du canal, pour le retrait pendant le chevauchement
-- en tant que: admin
RETURN fn::connect_webhook_rotate_begin({ webhook: (SELECT VALUE watch FROM ONLY passe:p) }).ok;

-- test: point retiré pendant le chevauchement : ancien abonnement dû aussitôt, listé avec la connexion supprimée, confié aux reprises (plan §5.5) au lieu d'être abandonné ; jeton de la connexion gardé
{
    LET $watch = (SELECT VALUE watch FROM ONLY passe:p);
    LET $committed = fn::connect_webhook_rotate_commit({ webhook: $watch, subscription_id: "canal-3", subscription_resource: "ressource-3", expires_at: time::now() + 7d });
    UPDATE connect_connection:echo SET state = "deleted", deleted_at = time::now();
    LET $teardown = fn::connect_webhook_teardown_list({ connection: "connect_connection:echo" });
    UPDATE <record> $watch SET state = "deleted";
    LET $due = fn::connect_webhook_previous_due({});
    LET $deferred = fn::connect_webhook_previous_removed({ webhook: $watch, outcome: "failed", code: "CONNECT_REMOTE_UNAVAILABLE" });
    LET $item = array::find($teardown.data.items, |$i| $i.webhook = <record> $watch);
    LET $cleanup = (SELECT * FROM ONLY $deferred.data.cleanup);
    LET $held = fn::connect_connection_cleanup_hold({ connection: "connect_connection:echo" });
    LET $entry = (SELECT VALUE event FROM connect_audit WHERE event.action = "webhook.remote_delete" AND event.target = $watch ORDER BY seq DESC LIMIT 1)[0];
    RETURN $committed.data.previous_subscription_id = "canal-2" AND $item.previous_subscription_id = "canal-2"
        AND $item.previous_subscription_resource = "ressource-2"
        AND $due.data.items.webhook == [<record> $watch] AND $deferred.data.outcome = "deferred"
        AND $deferred.data.previous_subscription_id IS NONE
        AND (SELECT VALUE previous_subscriptions_abandoned FROM ONLY <record> $watch) = 0
        AND $cleanup.previous AND $cleanup.subscription_id = "canal-2" AND $cleanup.subscription_resource = "ressource-2"
        AND $cleanup.subscription = "google_watch" AND $cleanup.trigger_data.subscription_options.stop_path IS NOT NONE
        AND $cleanup.attempts = 1 AND $cleanup.last_code = "CONNECT_REMOTE_UNAVAILABLE" AND $cleanup.state = "pending"
        AND $cleanup.next_attempt_at > time::now() + 4m AND $cleanup.deadline > time::now() + 6d
        AND $entry.details.outcome = "deferred" AND $entry.details.cleanup = <string> $cleanup.id
        AND $held.ok AND $held.data.cleanup_until > time::now() + 6d AND $held.data.secret_destroyed_at IS NONE;
};

