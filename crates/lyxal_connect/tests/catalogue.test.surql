-- lyxal-test: assertions
-- Annonce de la release (en attente, soldée, refusée, rejouée), catalogue publié et installation : enregistrement des paquets (release, rejeu, paquet plus
-- récent gardé, même numéro et autre empreinte), lecture du catalogue publié, recherche par
-- opération ; ouverture d'une installation (release, publication à droit propre et assurance
-- récente) ; opérations enregistrées une à une (déclaration contrôlée par lyxal_core), en-tête
-- contrôlé et version mise en service (jeton, empreinte, ancienne version remplacée) ; échec
-- journalisé, version qui ne recule pas ; lecture des connecteurs installés, des versions et de
-- la liasse ; installation demandée à l'activation.
-- connecteurs: test_echo
--
-- identité auteur: { "id": "auth_session:auteur", "pv": 1, "permissions": ["connect.definition.publish"] }
-- identité perime: { "id": "auth_session:perime", "pv": 1, "permissions": ["connect.definition.publish"] }
-- identité plateforme: { "id": "auth_session:plateforme", "pv": 1, "permissions": ["connect.installation.manage"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read"] }
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.settings.manage"] }
-- identité exterieur: { "id": "auth_session:exterieur", "pv": 1, "permissions": [] }

-- préparation: organisations, identités, sessions ; paquet d'essai et schémas spéciaux du binaire
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    FOR $n IN ["auteur", "perime", "plateforme", "membre", "admin", "exterieur"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    -- Authentification ancienne : assurance non récente
    UPDATE auth_session:perime SET authenticated_at = time::now() - 2h;
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    CREATE passe:schemes CONTENT {
        auth: ["none", "api_key_header", "api_key_query", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "body_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "basic", "bearer", "composite_key", "body_key", "aws_sigv4"],
        verification: ["hmac", "ed25519", "rsa_sha256", "shared_token"],
        handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"],
        encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"],
        subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"]
    };
    CREATE passe:pkg CONTENT fn::test_connector_test_echo();
};

-- test: règle de version et désignation d'une opération
RETURN fn::validation_object_execute({ v: "0.1.0" }, { fields: { v: fn::connect_version_rule() }, unknown_keys: "reject" }, 10).valid
    AND !fn::validation_object_execute({ v: "0.1.0-beta" }, { fields: { v: fn::connect_version_rule() }, unknown_keys: "reject" }, 10).valid
    AND fn::connect_operation_ref("test_echo@0/ping") == { connector: "test_echo", major: 0, operation: "ping" }
    AND fn::connect_operation_ref("Test@0/ping") IS NONE AND fn::connect_operation_ref("test_echo/ping") IS NONE;

-- test: hôte déclaré : nom exact ou suffixe, jamais un autre domaine
RETURN fn::connect_host_declared("https://echo.lyxal.test/v1", { exact: ["echo.lyxal.test"], suffixes: [] })
    AND fn::connect_host_declared("https://a.zendesk.com/api", { exact: [], suffixes: ["zendesk.com"] })
    AND !fn::connect_host_declared("https://evilzendesk.com/api", { exact: [], suffixes: ["zendesk.com"] })
    AND !fn::connect_host_declared(NONE, { exact: ["x.test"], suffixes: [] });

-- test: rien enregistré ni installé : connecteur introuvable, plan d'installation vide
RETURN fn::connect_definition_plan("test_echo", "0.1.0", string::repeat("a", 64)) == { action: "install", major: 0, current: NONE }
    AND fn::connect_definition_current("test_echo", NONE) IS NONE
    AND fn::connect_definition_missing("test_echo", 0, "fr").error.code = "CONNECT_DEFINITION_NOT_FOUND"
    AND fn::connect_package_get({ connector: "test_echo" }).error.code = "CONNECT_PACKAGE_NOT_FOUND";

-- test: aucune release annoncée : ni avancement, ni refus noté
RETURN fn::connect_catalog_progress() IS NONE
    AND fn::connect_catalog_status({}).data == { progress: NONE, reduced: false, announced_at: NONE, pending: [], refused: [] }
    AND fn::connect_health({}).data.catalog IS NONE
    AND fn::connect_catalog_refuse({ connector: "test_echo", digest: string::repeat("a", 64), code: "CONNECT_PACKAGE_INVALID" }).data == { connector: "test_echo", noted: false };

-- test: annonce de la release : paquets en attente, tâche lancée une seule fois, rejouable
{
    LET $packages = [{ connector: "test_echo", digest: string::repeat("a", 64) }, { connector: "test_autre", digest: string::repeat("b", 64) }];
    LET $first = fn::connect_catalog_announce({ packages: $packages, reduced: true });
    LET $again = fn::connect_catalog_announce({ packages: $packages, reduced: true });
    LET $status = fn::connect_catalog_status({}).data;
    RETURN $first.data == { state: "registering", registered: 0, refused: 0, total: 2 } AND $again.data == $first.data
        AND $status.reduced AND $status.refused == [] AND $status.pending == [$packages[1], $packages[0]]
        AND $status.progress == $first.data
        AND count(SELECT id FROM scheduler_run WHERE task = scheduler_task:⟨connect.catalog_install⟩) = 1;
};

-- test: annonce refusée par lyxal_core : empreinte, identifiant, doublon
{
    LET $code = |$packages: any| fn::connect_catalog_announce({ packages: $packages }).error.code;
    RETURN $code([{ connector: "test_echo", digest: "abc" }]) = "CONNECT_INVALID_PARAMETERS"
        AND $code([{ connector: "Test Echo", digest: string::repeat("a", 64) }]) = "CONNECT_INVALID_PARAMETERS"
        AND $code([{ connector: "test_echo", digest: string::repeat("a", 64) }, { connector: "test_echo", digest: string::repeat("b", 64) }]) = "CONNECT_INVALID_PARAMETERS"
        AND $code([{ connector: "test_echo" }]) = "CONNECT_INVALID_PARAMETERS"
        AND $code("test_echo") = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_catalog_progress().total = 2;
};

-- test: paquet annoncé pas encore enregistré : « en cours », jamais « introuvable »
{
    LET $missing = fn::connect_definition_missing("test_echo", NONE, "fr");
    RETURN $missing.error.code = "CONNECT_CATALOG_REGISTERING" AND $missing.error.retryable
        AND fn::connect_package_get({ connector: "test_echo" }).error.code = "CONNECT_CATALOG_REGISTERING"
        AND fn::connect_package_get({ connector: "inconnu" }).error.code = "CONNECT_PACKAGE_NOT_FOUND";
};

-- test: annonce et refus réservés à la session système ; état lu par la plateforme
-- en tant que: plateforme
RETURN fn::connect_catalog_announce({ packages: [] }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_catalog_refuse({ connector: "test_echo", digest: string::repeat("a", 64), code: "X" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_catalog_status({}).data.progress.total = 2;

-- test: état du catalogue refusé à un membre ; avancement montré avec la liste et la recherche ; aucune écriture
-- en tant que: membre
RETURN fn::connect_catalog_status({}).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_package_list({ tenant: "auth_organization:alpha" }).data.catalog == { state: "registering", registered: 0, refused: 0, total: 2 }
    AND fn::connect_operation_search({ tenant: "auth_organization:alpha", query: "message" }).data.catalog.state = "registering"
    AND (UPDATE connect_catalog SET total = 0) == [] AND (UPDATE connect_catalog_entry SET state = "registered") == [];

-- test: état du catalogue caché à une personne sans droit
-- en tant que: exterieur
RETURN (SELECT * FROM connect_catalog) == [] AND (SELECT * FROM connect_catalog_entry) == [];

-- test: paquet refusé : noté une fois, au journal, sorti de l'attente ; autre liasse sans effet
{
    LET $other = fn::connect_catalog_refuse({ connector: "test_autre", digest: string::repeat("c", 64), code: "CONNECT_PACKAGE_INVALID" });
    LET $noted = fn::connect_catalog_refuse({ connector: "test_autre", digest: string::repeat("b", 64), code: "CONNECT_PACKAGE_INVALID" });
    LET $again = fn::connect_catalog_refuse({ connector: "test_autre", digest: string::repeat("b", 64), code: "CONNECT_PACKAGE_INVALID" });
    LET $status = fn::connect_catalog_status({}).data;
    RETURN !$other.data.noted AND $noted.data.noted AND !$again.data.noted
        AND $status.refused == [{ connector: "test_autre", code: "CONNECT_PACKAGE_INVALID" }] AND $status.pending.connector == ["test_echo"]
        AND $status.progress == { state: "registering", registered: 0, refused: 1, total: 2 }
        AND fn::connect_package_get({ connector: "test_autre" }).error.code = "CONNECT_PACKAGE_NOT_FOUND"
        AND count(SELECT id FROM connect_audit WHERE event.action = "package.refuse") = 1;
};

-- test: enregistrement d'un paquet réservé à la session système
-- en tant que: plateforme
RETURN fn::connect_package_register({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), header: {}, operations: [], bundle: "x", origin: "release" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: paquet enregistré à la release : opérations cherchables, rien d'installé, journal
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    LET $register = |$digest: string| fn::connect_package_register({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, header: $pkg.header, operations: $pkg.summaries, bundle: "liasse-0.1.0", origin: "release", digest: $digest });
    -- Liasse d'une autre release que celle annoncée : rien n'est écrit
    LET $foreign = $register(string::repeat("c", 64));
    LET $unwritten = (SELECT * FROM ONLY connect_package:["test_echo", 0]) IS NONE;
    LET $registered = $register(string::repeat("a", 64));
    LET $row = (SELECT * FROM ONLY connect_package:["test_echo", 0]);
    RETURN $foreign.data.action = "not_announced" AND $unwritten
        AND fn::connect_catalog_status({}).data.pending == []
        AND fn::connect_catalog_progress() == { state: "failed", registered: 1, refused: 1, total: 2 }
        AND fn::connect_health({}).data.catalog == { state: "failed", registered: 1, refused: 1, total: 2, reduced: true, overdue: false }
        AND !fn::connect_package_get({ connector: "test_echo" }).data.pending
        AND $registered.ok AND $registered.data.action = "registered" AND $registered.data.major = 0
        AND $row.version = "0.1.0" AND $row.bundle = "liasse-0.1.0" AND $row.operations == $pkg.summaries.id
        AND $row.services == [{ id: "echo", labels: { fr: "Écho d'essai", en: "Test echo" }, operations: array::len($pkg.operations) }]
        AND count(SELECT id FROM connect_operation WHERE connector = "test_echo" AND listed = true AND installed_at IS NONE) = array::len($pkg.operations)
        AND fn::connect_definition_current("test_echo", 0) IS NONE
        AND fn::connect_definition_missing("test_echo", NONE, "fr") == fn::error_result("CONNECT_DEFINITION_INSTALL_REQUIRED", "fr", { connector: "test_echo", major: 0 })
        AND count(SELECT id FROM connect_audit WHERE event.action = "package.register") = 1;
};

-- test: release suivante : liasse inchangée gardée, liasse changée et refus d'hier en attente, paquet retiré gardé au catalogue
{
    LET $next = fn::connect_catalog_announce({ packages: [{ connector: "test_echo", digest: string::repeat("a", 64) }, { connector: "test_autre", digest: string::repeat("b", 64) }] });
    LET $changed = fn::connect_catalog_announce({ packages: [{ connector: "test_echo", digest: string::repeat("d", 64) }] });
    LET $view = fn::connect_package_get({ connector: "test_echo" }).data;
    LET $withdrawn = fn::connect_catalog_announce({ packages: [] });
    RETURN $next.data == { state: "registering", registered: 1, refused: 0, total: 2 }
        AND $changed.data == { state: "registering", registered: 0, refused: 0, total: 1 }
        AND $view.version = "0.1.0" AND $view.pending
        AND $withdrawn.data == { state: "ready", registered: 0, refused: 0, total: 0 }
        AND fn::connect_package_get({ connector: "test_echo" }).data.version = "0.1.0"
        AND !fn::connect_catalog_status({}).data.reduced;
};

-- test: enregistrement en cours depuis plus de 30 minutes : signalé par la sonde
{
    fn::connect_catalog_announce({ packages: [{ connector: "test_autre", digest: string::repeat("b", 64) }] });
    LET $fresh = fn::connect_health({}).data.catalog.overdue;
    UPDATE connect_catalog:current SET announced_at = time::now() - 31m;
    LET $late = fn::connect_health({}).data.catalog;
    fn::connect_catalog_announce({ packages: [] });
    RETURN !$fresh AND $late.overdue AND $late.state = "registering" AND !fn::connect_health({}).data.catalog.overdue;
};

-- test: solde d'une annonce : seulement si elle attend
{
    fn::connect_catalog_announce({ packages: [{ connector: "test_autre", digest: string::repeat("b", 64) }] });
    LET $entry = (SELECT * FROM ONLY connect_catalog_entry:test_autre);
    LET $settled = fn::connect_catalog_settle($entry);
    LET $again = fn::connect_catalog_settle((SELECT * FROM ONLY connect_catalog_entry:test_autre));
    fn::connect_catalog_announce({ packages: [] });
    RETURN $settled AND !$again AND !fn::connect_catalog_settle(NONE);
};

-- test: rejeu de la release (même paquet) ; même numéro, autre empreinte refusé ; plus ancien : le plus récent gardé
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    LET $register = |$version: string, $fingerprint: string| fn::connect_package_register({ connector: "test_echo", version: $version, fingerprint: $fingerprint, header: $pkg.header, operations: $pkg.summaries, bundle: "liasse", origin: "release" });
    RETURN ($register("0.1.0", $pkg.fingerprint)).data.action = "unchanged"
        AND ($register("0.1.0", string::repeat("b", 64))).error.code = "CONNECT_DEFINITION_CHECKSUM_MISMATCH"
        AND ($register("0.0.9", string::repeat("c", 64))).data == { connector: "test_echo", major: 0, version: "0.1.0", fingerprint: $pkg.fingerprint, action: "keep_newer" };
};

-- test: liasse lue par l'installation seulement
-- en tant que: membre
RETURN fn::connect_package_get({ connector: "test_echo" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND (SELECT VALUE bundle FROM ONLY connect_package:["test_echo", 0]) IS NONE;

-- test: paquet lu par la plateforme, avec sa liasse ; pas encore installé
-- en tant que: plateforme
{
    LET $view = fn::connect_package_get({ connector: "test_echo", major: 0 });
    RETURN $view.ok AND $view.data.version = "0.1.0" AND $view.data.bundle = "liasse-0.1.0" AND $view.data.installed IS NONE AND $view.data.origin = "release";
};

-- test: catalogue publié lu par un membre : paquet pas encore installé ; recherche ; pages
-- en tant que: membre
{
    LET $list = fn::connect_package_list({ tenant: "auth_organization:alpha" });
    LET $item = $list.data.items[0];
    RETURN $list.ok AND $list.data.total = 1 AND $list.data.next IS NONE
        AND $item.connector = "test_echo" AND $item.install_state = "none" AND $item.installed_version IS NONE
        AND $item.categories == ["test"] AND $item.operation_count = array::len((SELECT VALUE operations FROM ONLY passe:pkg))
        AND fn::connect_package_list({ tenant: "auth_organization:alpha", query: "écho" }).data.total = 1
        AND fn::connect_package_list({ tenant: "auth_organization:alpha", query: "facture" }).data.total = 0
        AND fn::connect_package_list({ tenant: "auth_organization:alpha", installed: true }).data.total = 0
        AND fn::connect_package_list({ tenant: "auth_organization:alpha", category: "payment" }).data.total = 0
        AND fn::connect_package_list({ tenant: "auth_organization:alpha", limit: 1, cursor: 2 }).data.items == [];
};

-- test: recherche par opération (libellés du paquet en français et en anglais, identifiants)
-- en tant que: membre
{
    LET $find = |$query: string| fn::connect_operation_search({ tenant: "auth_organization:alpha", query: $query }).data.items.operation;
    LET $hit = fn::connect_operation_search({ tenant: "auth_organization:alpha", query: "téléverser", language: "en" }).data.items[0];
    RETURN "test_echo@0/file_upload" IN $find("téléverser fichier") AND "test_echo@0/file_upload" IN $find("upload")
        AND "test_echo@0/items_list" IN $find("items list") AND $find("facture") == []
        AND $hit.operation = "test_echo@0/file_upload" AND $hit.label = "Upload a test file" AND $hit.service = "echo" AND !$hit.installed
        AND fn::connect_operation_search({ tenant: "auth_organization:alpha", query: "fichier", service: "autre" }).data.items == []
        AND fn::connect_operation_search({ tenant: "auth_organization:alpha", query: "fichier", category: "payment" }).data.items == []
        AND fn::connect_operation_search({ tenant: "auth_organization:alpha", query: "" }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: application OAuth créée pour un paquet enregistré pas encore installé (moyens lus dans son en-tête)
{
    LET $created = fn::connect_app_create({ connector: "test_echo", label: "Lyxal", client_id: "lyxal-echo" });
    LET $unknown = fn::connect_app_create({ connector: "inconnu", label: "Lyxal", client_id: "x" });
    LET $installed = (SELECT VALUE id FROM connect_definition WHERE connector = "test_echo");
    DELETE connect_app WHERE connector = "test_echo";
    RETURN $created.ok AND $created.data.connector = "test_echo" AND $installed == []
        AND $unknown.error.code = "CONNECT_DEFINITION_NOT_FOUND";
};

-- test: recherche : un connecteur désactivé est écarté avant la limite (il ne masque pas les autres)
{
    -- 300 opérations cherchables d'un connecteur « aaa » (trié avant test_echo), désactivé
    FOR $i IN 0..300 {
        CREATE type::record("connect_operation", ["aaa", "0.1.0", "items_list_n" + <string> $i]) CONTENT {
            connector: "aaa", major: 0, version: "0.1.0", operation: "items_list_n" + <string> $i, service: "echo",
            effect: "read", scopes: [], labels: { fr: "Lister des éléments", en: "List items" }, listed: true,
            search: "lister des éléments list items"
        };
    };
    UPSERT connect_settings:alpha MERGE { tenant: auth_organization:alpha, disabled_connectors: ["aaa"] };
    LET $found = fn::connect_operation_search({ tenant: "auth_organization:alpha", query: "items list", limit: 1 }).data.items.operation;
    LET $all = fn::connect_operation_search({ query: "items list", limit: 1 }).data.items.operation;
    UPDATE connect_settings:alpha SET disabled_connectors = [];
    DELETE connect_operation WHERE connector = "aaa";
    RETURN array::len($found) = 1 AND string::starts_with($found[0], "test_echo@0/") AND $all == ["aaa@0/items_list_n0"];
};

-- test: recherche : tri par pertinence (BM25) ; plus de 500 opérations trouvées : les 500 premières classées (partial)
{
    LET $row = |$operation: string, $search: string| {
        connector: "bbb", major: 0, version: "0.1.0", operation: $operation, service: "echo",
        effect: "read", scopes: [], labels: { fr: "Rapport", en: "Report" }, listed: true, search: $search
    };
    CREATE type::record("connect_operation", ["bbb", "0.1.0", "aa_long"]) CONTENT $row("aa_long", "export trimestriel des données comptables et analytiques du dossier client");
    CREATE type::record("connect_operation", ["bbb", "0.1.0", "zz_court"]) CONTENT $row("zz_court", "export trimestriel");
    FOR $i IN 0..1100 {
        CREATE type::record("connect_operation", ["bbb", "0.1.0", "bulk_n" + <string> $i]) CONTENT $row("bulk_n" + <string> $i, "lot massif");
    };
    LET $ranked = fn::connect_operation_search({ query: "export trimestriel" }).data;
    LET $bulk = fn::connect_operation_search({ query: "massif", limit: 50 }).data;
    DELETE connect_operation WHERE connector = "bbb";
    RETURN $ranked.items.operation == ["bbb@0/zz_court", "bbb@0/aa_long"] AND !$ranked.partial
        AND $bulk.partial AND array::len($bulk.items) = 50;
};

-- test: release réservée à la session système
-- en tant que: auteur
RETURN fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), origin: "release" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: publication refusée sans le droit propre
-- en tant que: plateforme
RETURN fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64) }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: publication refusée sans authentification récente
-- en tant que: perime
RETURN fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64) }).error.code == "AUTH_REAUTHENTICATION_REQUIRED";

-- test: jeton de publication créé directement sans authentification récente, refusé
-- en tant que: perime
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_publication CONTENT { connector: "test_echo", version: "9.0.0", fingerprint: string::repeat("b", 64), origin: "publication", actor: "auth_identity:perime", expires_at: time::now() + 60s };

-- test: jeton de publication créé directement comme une release, refusé
-- en tant que: auteur
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_publication CONTENT { connector: "test_echo", version: "9.0.0", fingerprint: string::repeat("b", 64), origin: "release", actor: "system", expires_at: time::now() + 1d };

-- test: paramètres refusés par lyxal_core
RETURN fn::connect_definition_publish_begin({ connector: "Echo", version: "1.0", fingerprint: "zz" }).error.code == "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), extra: 1 }).error.code == "CONNECT_INVALID_PARAMETERS";

-- test: installation ouverte par la session système : jeton de 5 minutes
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    LET $begin = fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: $pkg.fingerprint, origin: "release" });
    UPSERT passe:token SET value = $begin.data.token;
    RETURN $begin.ok AND $begin.data.action = "install" AND $begin.data.current IS NONE AND $begin.data.major = 0 AND $begin.data.actor = "system"
        AND $begin.data.expires_at > time::now() + 4m AND $begin.data.expires_at <= time::now() + 5m
        AND (SELECT VALUE origin FROM ONLY <record> $begin.data.token) = "release";
};

-- test: en-tête du paquet contrôlé : conforme
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    RETURN fn::connect_definition_check({ data: $pkg.header, connector: "test_echo", version: "0.1.0", major: 0, operations: $pkg.profiles, schemes: (SELECT * OMIT id FROM ONLY passe:schemes) }).valid;
};

-- test: en-tête refusé : hôte non déclaré, schéma inconnu du binaire, opération inconnue, services en double, clé inconnue
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    LET $schemes = (SELECT * OMIT id FROM ONLY passe:schemes);
    LET $check = |$data: object, $operations: array, $schemes: object| fn::connect_definition_check({ data: $data, connector: "test_echo", version: "0.1.0", major: 0, operations: $operations, schemes: $schemes });
    LET $host = $check(object::extend($pkg.header, { base_url: "https://ailleurs.test/v1" }), $pkg.profiles, $schemes);
    LET $scheme = $check($pkg.header, $pkg.profiles, object::extend($schemes, { verification: ["shared_token"] }));
    LET $test_op = $check(object::extend($pkg.header, { test: { operation: "absente" } }), $pkg.profiles, $schemes);
    LET $twice = $check(object::extend($pkg.header, { services: array::concat($pkg.header.services, $pkg.header.services) }), $pkg.profiles, $schemes);
    LET $other = $check(object::extend($pkg.header, { id: "autre", inconnu: 1 }), $pkg.profiles, $schemes);
    LET $dup = $check($pkg.header, array::concat($pkg.profiles, [$pkg.profiles[0]]), $schemes);
    -- Opération de liste d'un déclencheur polling sans entrée cursor
    LET $poll = $check($pkg.header, array::map($pkg.profiles, |$o| IF $o.id = "changes_list" { object::extend($o, { inputs: ["list"] }) } ELSE { $o }), $schemes);
    RETURN !$host.valid AND $host.by_field.base_url == ["CONNECT_HOST_NOT_DECLARED"]
        AND !$scheme.valid AND !$test_op.valid AND $test_op.by_field["test.operation"] == ["CONNECT_OPERATION_NOT_FOUND"]
        AND !$twice.valid AND !$other.valid
        AND !$dup.valid AND $dup.by_field.operations == ["CONNECT_DUPLICATE_ID"]
        AND !$poll.valid AND $poll.by_field["triggers.changes"] == ["CONNECT_POLL_CURSOR_INPUT_REQUIRED"];
};

-- test: enregistrement des opérations refusé hors de la session système
-- en tant que: plateforme
RETURN fn::connect_operations_register({ token: "connect_publication:x", connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), operations: [] }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: opérations refusées : jeton d'une autre empreinte, déclaration hors forme, identifiant en double
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    LET $ticket = (SELECT VALUE value FROM ONLY passe:token);
    LET $op = $pkg.operations[0];
    LET $register = |$fingerprint: string, $operations: array| fn::connect_operations_register({ token: $ticket, connector: "test_echo", version: "0.1.0", fingerprint: $fingerprint, operations: $operations });
    LET $fingerprint = $register(string::repeat("b", 64), [$op]);
    LET $shape = $register($pkg.fingerprint, [$pkg.operations[1], object::extend($op, { effect: "delete", max_pages: 500 })]);
    LET $format = $register($pkg.fingerprint, [object::extend($op, { output: { format: "multipart/mixed" } })]);
    LET $twice = $register($pkg.fingerprint, [$op, $op]);
    -- Page suivante posée dans un champ que le corps ne déclare pas (lot F8)
    LET $misplaced = $register($pkg.fingerprint, [$op, object::extend($op, { id: "essai", pagination: { style: "page_number", field: "pageNumber" } })]);
    RETURN $misplaced.error.code = "CONNECT_OPERATION_DECLARATION_INVALID" AND $misplaced.error.details.fields == { "pagination.field": ["essai"] }
        AND $fingerprint.error.code = "CONNECT_DEFINITION_FINGERPRINT_MISMATCH"
        AND fn::connect_publication_ticket(<record> $ticket, "test_echo", "0.1.0", string::repeat("b", 64)) == { code: "CONNECT_DEFINITION_FINGERPRINT_MISMATCH" }
        AND fn::connect_publication_ticket(<record> $ticket, "test_echo", "0.1.0", $pkg.fingerprint).connector = "test_echo"
        AND $shape.error.code = "CONNECT_OPERATION_DECLARATION_INVALID" AND array::any(object::keys($shape.error.details.fields), |$k| string::starts_with($k, "effect["))
        AND array::any(object::keys($shape.error.details.fields), |$k| string::starts_with($k, "max_pages["))
        AND $format.error.code = "CONNECT_OPERATION_DECLARATION_INVALID" AND object::keys($format.error.details.fields) == ["output_format[0]"]
        AND $twice.error.code = "CONNECT_OPERATION_DECLARATION_INVALID" AND $twice.error.details.fields.id IS NOT NONE
        AND count(SELECT id FROM connect_operation WHERE version = "0.1.0" AND installed_at IS NOT NONE) = 0;
};

-- test: schéma d'entrée invalide refusé par lyxal_core
-- attendu-erreur: CORE_UNSUPPORTED_OPTION
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    RETURN fn::connect_operations_register({ token: (SELECT VALUE value FROM ONLY passe:token), connector: "test_echo", version: "0.1.0", fingerprint: $pkg.fingerprint,
        operations: [$pkg.operations[0], object::extend($pkg.operations[1], { input: { fields: { x: { pipeline: [{ rule: "inconnue" }] } }, unknown_keys: "reject" } })] });
};

-- test: enregistrement de l'en-tête refusé hors de la session système
-- en tant que: plateforme
RETURN fn::connect_definition_register({
    token: "connect_publication:x", connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), bundle: "--",
    functions: [], data: {}, schemes: { auth: [], apply: [], verification: [], handshake: [], encoder: [], subscription: [], signature: [] }
}).error.code == "CONNECT_PERMISSION_DENIED";

-- test: en-tête refusé tant que les opérations ne sont pas enregistrées
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    LET $refused = fn::connect_definition_register({
        token: (SELECT VALUE value FROM ONLY passe:token), connector: "test_echo", version: "0.1.0", fingerprint: $pkg.fingerprint, bundle: "liasse-0.1.0",
        functions: $pkg.functions, data: $pkg.header, operations: $pkg.profiles, schemes: (SELECT * OMIT id FROM ONLY passe:schemes)
    });
    RETURN $refused.error.code = "CONNECT_DEFINITION_INVALID" AND $refused.error.details.fields.operations == ["CONNECT_OPERATION_NOT_FOUND"];
};

-- test: opérations enregistrées avec leur déclaration
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    LET $ticket = (SELECT VALUE value FROM ONLY passe:token);
    LET $done = fn::connect_operations_register({ token: $ticket, connector: "test_echo", version: "0.1.0", fingerprint: $pkg.fingerprint, operations: $pkg.operations });
    LET $items = (SELECT * FROM ONLY connect_operation:["test_echo", "0.1.0", "items_list"]);
    RETURN $done.ok AND $done.data == { connector: "test_echo", version: "0.1.0", operations: array::len($pkg.operations) }
        AND $items.declaration.http.path == ["items"] AND $items.declaration.pagination.style = "cursor_param"
        AND $items.input.fields.limit IS NOT NONE AND $items.listed AND $items.installed_at IS NOT NONE
        AND (SELECT VALUE declaration.functions FROM ONLY connect_operation:["test_echo", "0.1.0", "message_send"]) == { request: true, response: true };
};

-- test: enregistrement refusé : empreinte différente de celle annoncée
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    RETURN fn::connect_definition_register({
        token: (SELECT VALUE value FROM ONLY passe:token), connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("b", 64), bundle: "--",
        functions: $pkg.functions, data: $pkg.header, operations: $pkg.profiles, schemes: (SELECT * OMIT id FROM ONLY passe:schemes)
    }).error.code == "CONNECT_DEFINITION_FINGERPRINT_MISMATCH";
};

-- test: version 0.1.0 enregistrée en service ; services, portées ; journal et événement sans la liasse
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    LET $registered = fn::connect_definition_register({
        token: (SELECT VALUE value FROM ONLY passe:token), connector: "test_echo", version: "0.1.0", fingerprint: $pkg.fingerprint, bundle: "liasse-0.1.0",
        functions: $pkg.functions, data: $pkg.header, operations: $pkg.profiles, schemes: (SELECT * OMIT id FROM ONLY passe:schemes)
    });
    LET $row = (SELECT * FROM ONLY connect_definition:["test_echo", "0.1.0"]);
    LET $published = (SELECT VALUE payload FROM event_outbox WHERE event_type = "connect.definition.published")[0];
    RETURN $registered.ok AND $registered.data == { connector: "test_echo", version: "0.1.0", major: 0, fingerprint: $pkg.fingerprint, origin: "release", operations: array::len($pkg.operations), previous_version: NONE }
        AND $row.state = "in_service" AND $row.service_key = "test_echo@0" AND $row.origin = "release" AND $row.author = "system"
        AND $row.functions == $pkg.functions AND $row.data.destination = "declared" AND $row.data.stability = "beta"
        AND $row.operation_count = array::len($pkg.operations) AND $row.services[0].id = "echo"
        AND "echo:write" IN $row.scopes AND "echo:read" IN $row.scopes
        AND $published == { connector: "test_echo", version: "0.1.0", major: 0, fingerprint: $pkg.fingerprint, origin: "release" }
        AND !string::contains(<string> $published, "liasse")
        AND count(SELECT id FROM connect_audit WHERE event.action = "definition.publish" AND event.outcome = "success") = 1
        AND (SELECT VALUE consumed_at FROM ONLY <record> (SELECT VALUE value FROM ONLY passe:token)) IS NOT NONE;
};

-- test: jeton consommé : un second enregistrement est refusé
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    RETURN fn::connect_definition_register({
        token: (SELECT VALUE value FROM ONLY passe:token), connector: "test_echo", version: "0.1.0", fingerprint: $pkg.fingerprint, bundle: "--",
        functions: $pkg.functions, data: $pkg.header, operations: $pkg.profiles, schemes: (SELECT * OMIT id FROM ONLY passe:schemes)
    }).error.code == "CONNECT_DEFINITION_PUBLISH_EXPIRED";
};

-- test: rejeu de l'installation : même version, même empreinte, rien à faire ; paquet installé
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    LET $begin = fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: $pkg.fingerprint, origin: "release" });
    RETURN $begin.ok AND $begin.data.action = "unchanged" AND $begin.data.token IS NONE AND $begin.data.current.version = "0.1.0"
        AND $begin.data.current.functions == $pkg.functions
        AND fn::connect_package_get({ connector: "test_echo" }).data.installed == { version: "0.1.0", fingerprint: $pkg.fingerprint };
};

-- test: même numéro, autre empreinte : refusé
RETURN fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("b", 64), origin: "release" }).error.code == "CONNECT_DEFINITION_CHECKSUM_MISMATCH";

-- test: une publication ne recule pas ni ne répète la version en service
-- en tant que: auteur
RETURN fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.0.9", fingerprint: string::repeat("c", 64) }).error.code == "CONNECT_DEFINITION_VERSION_NOT_NEWER"
    AND fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: (SELECT VALUE fingerprint FROM ONLY passe:pkg) }).error.code == "CONNECT_DEFINITION_VERSION_NOT_NEWER";

-- test: publication à chaud ouverte par l'auteur (droit propre, assurance récente) : jeton de 60 s
-- en tant que: auteur
{
    LET $begin = fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.2.0", fingerprint: string::repeat("d", 64) });
    UPSERT passe:token2 SET value = $begin.data.token;
    RETURN $begin.ok AND $begin.data.action = "install" AND $begin.data.current.version = "0.1.0" AND $begin.data.actor = "auth_identity:auteur"
        AND $begin.data.expires_at > time::now() + 30s AND $begin.data.expires_at <= time::now() + 60s;
};

-- test: paquet 0.2.0 enregistré par la publication : opérations de 0.1.0 (installée) gardées, plus montrées
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    LET $registered = fn::connect_package_register({ connector: "test_echo", version: "0.2.0", fingerprint: string::repeat("d", 64), header: object::extend($pkg.header, { version: "0.2.0" }), operations: $pkg.summaries, bundle: "liasse-0.2.0", origin: "publication", actor: "auth_identity:auteur" });
    RETURN $registered.ok AND $registered.data.action = "registered" AND $registered.data.previous_version = "0.1.0"
        AND count(SELECT id FROM connect_operation WHERE version = "0.1.0" AND listed = false) = array::len($pkg.operations)
        AND count(SELECT id FROM connect_operation WHERE version = "0.2.0" AND listed = true) = array::len($pkg.operations)
        AND (SELECT VALUE author FROM ONLY connect_package:["test_echo", 0]) = "auth_identity:auteur";
};

-- test: version 0.2.0 installée : 0.1.0 remplacée, une seule version en service, auteur gardé
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    LET $ticket = (SELECT VALUE value FROM ONLY passe:token2);
    LET $done = [fn::connect_operations_register({ token: $ticket, connector: "test_echo", version: "0.2.0", fingerprint: string::repeat("d", 64), operations: $pkg.operations }).ok];
    LET $registered = fn::connect_definition_register({
        token: $ticket, connector: "test_echo", version: "0.2.0", fingerprint: string::repeat("d", 64), bundle: "liasse-0.2.0",
        functions: $pkg.functions, data: object::extend($pkg.header, { version: "0.2.0" }), operations: $pkg.profiles, schemes: (SELECT * OMIT id FROM ONLY passe:schemes)
    });
    RETURN array::all($done) AND $registered.ok AND $registered.data.previous_version = "0.1.0" AND $registered.data.origin = "publication"
        AND (SELECT VALUE state FROM ONLY connect_definition:["test_echo", "0.1.0"]) = "superseded"
        AND (SELECT VALUE superseded_at FROM ONLY connect_definition:["test_echo", "0.1.0"]) IS NOT NONE
        AND (SELECT VALUE service_key FROM ONLY connect_definition:["test_echo", "0.1.0"]) IS NONE
        AND (SELECT VALUE author FROM ONLY connect_definition:["test_echo", "0.2.0"]) = "auth_identity:auteur"
        AND fn::connect_definition_current("test_echo", 0).version = "0.2.0";
};

-- test: release d'un binaire plus ancien : la version publiée à chaud est gardée
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    LET $begin = fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: $pkg.fingerprint, origin: "release" });
    RETURN $begin.ok AND $begin.data.action = "keep_newer" AND $begin.data.current.version = "0.2.0" AND $begin.data.token IS NONE;
};

-- test: jeton échu refusé ; échec journalisé sans le paquet, jeton consommé
{
    LET $begin = fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.3.0", fingerprint: string::repeat("e", 64), origin: "release" });
    UPDATE <record> $begin.data.token SET consumed_at = NONE;
    LET $late = fn::connect_definition_register({
        token: "connect_publication:inconnu", connector: "test_echo", version: "0.3.0", fingerprint: string::repeat("e", 64), bundle: "--",
        functions: [], data: {}, schemes: (SELECT * OMIT id FROM ONLY passe:schemes)
    });
    LET $failed = fn::connect_definition_publish_fail({ token: $begin.data.token, connector: "test_echo", version: "0.3.0", fingerprint: string::repeat("e", 64), code: "CONNECT_PACKAGE_INVALID", rule: "declaration", file: "services/echo.json", line: 1 });
    LET $entry = (SELECT VALUE event FROM connect_audit WHERE event.outcome = "failure" ORDER BY seq DESC LIMIT 1)[0];
    RETURN $late.error.code = "CONNECT_DEFINITION_PUBLISH_EXPIRED" AND $failed.ok AND $failed.data.recorded
        AND $entry.action = "definition.publish" AND $entry.target = "test_echo@0.3.0" AND $entry.details.rule = "declaration"
        AND $entry.details.file = "services/echo.json" AND $entry.details.line = 1 AND $entry.details.origin = "release"
        AND (SELECT VALUE consumed_at FROM ONLY <record> $begin.data.token) IS NOT NONE;
};

-- test: échec journalisé réservé à la session système
-- en tant que: auteur
RETURN fn::connect_definition_publish_fail({ connector: "test_echo", code: "X_Y" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: connecteurs installés lus par un membre : résumé de la version en service ; catalogue publié à jour
-- en tant que: membre
{
    LET $list = fn::connect_definition_list({ tenant: "auth_organization:alpha" });
    LET $item = $list.data.items[0];
    LET $package = fn::connect_package_list({ tenant: "auth_organization:alpha", installed: true }).data.items[0];
    RETURN $list.ok AND $list.data.total = 1 AND $item.connector = "test_echo" AND $item.version = "0.2.0" AND $item.enabled
        AND $item.services[0].id = "echo" AND $item.operation_count = array::len((SELECT VALUE operations FROM ONLY passe:pkg))
        AND $item.auth == ["bearer", "api_key_header", "oauth2_code"]
        AND $item.triggers == [{ id: "event", kind: "webhook_manual" }, { id: "app_event", kind: "webhook_app" }, { id: "watch", kind: "webhook_subscription" }, { id: "graph", kind: "webhook_subscription" }, { id: "payments", kind: "webhook_manual" }, { id: "changes", kind: "polling" }, { id: "recent", kind: "polling" }, { id: "meta", kind: "webhook_manual" }, { id: "dropbox", kind: "webhook_manual" }, { id: "zoom", kind: "webhook_manual" }, { id: "asana", kind: "webhook_manual" }, { id: "notion", kind: "webhook_manual" }, { id: "crc", kind: "webhook_manual" }, { id: "discord", kind: "webhook_manual" }, { id: "wise", kind: "webhook_manual" }, { id: "twilio", kind: "webhook_manual" }, { id: "svix", kind: "webhook_manual" }, { id: "repo", kind: "webhook_subscription" }, { id: "brevo", kind: "webhook_subscription" }, { id: "shop", kind: "webhook_subscription" }, { id: "bank", kind: "webhook_subscription" }] AND $item.categories == ["test"]
        AND fn::connect_definition_list({ tenant: "auth_organization:alpha", category: "payment" }).data.total = 0
        AND fn::connect_definition_list({}).data.total = 1
        AND $package.install_state = "current" AND $package.installed_version = "0.2.0"
        AND fn::connect_operation_search({ tenant: "auth_organization:alpha", query: "upload" }).data.items[0].installed;
};

-- test: version, opération et en-tête ; aucune liasse lisible
-- en tant que: membre
{
    LET $definition = fn::connect_definition_get({ tenant: "auth_organization:alpha", connector: "test_echo" });
    LET $operation = fn::connect_definition_operation_get({ tenant: "auth_organization:alpha", operation: "test_echo@0/message_send" });
    RETURN $definition.ok AND $definition.data.data.base_url = "https://echo.lyxal.test/v1" AND $definition.data.fingerprint = string::repeat("d", 64)
        AND $operation.ok AND $operation.data.definition.effect = "write" AND $operation.data.version = "0.2.0"
        AND $operation.data.definition.service = "echo" AND $operation.data.definition.input.fields.channel IS NOT NONE
        AND $operation.data.definition.labels.fr = "Envoyer un message"
        AND fn::connect_definition_operation_get({ tenant: "auth_organization:alpha", operation: "test_echo@0/absente" }).error.code = "CONNECT_OPERATION_NOT_FOUND"
        AND fn::connect_definition_operation_get({ tenant: "auth_organization:alpha", operation: "mauvais" }).error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_definition_get({ tenant: "auth_organization:alpha", connector: "absent" }).error.code = "CONNECT_DEFINITION_NOT_FOUND"
        AND count(SELECT id FROM connect_definition) = 2 AND array::all((SELECT bundle FROM connect_definition), |$r| $r.bundle IS NONE);
};

-- test: vue et appel d'une opération : fonctions déclarées ou propres, suite d'une pagination continue_operation
{
    LET $definition = fn::connect_definition_current("test_echo", 0);
    LET $items = fn::connect_operation_call($definition, "items_list", true);
    LET $send = fn::connect_operation_call($definition, "message_send", true);
    LET $folder = fn::connect_operation_call($definition, "folder_list", true);
    LET $ping = fn::connect_operation_call($definition, "ping", false);
    RETURN $items.request_function = "connect_declared_request" AND $items.response_function = "connect_declared_response" AND $items.max_pages = 5
        AND $send.request_function = "connect_op_test_echo_v0_message_send_request" AND $send.idempotency_header = "idempotency-key"
        AND $ping.request_function = "connect_declared_request" AND $ping.response_function = "connect_op_test_echo_v0_ping_response"
        AND $folder.continuation.operation = "folder_list_continue" AND $folder.continuation.declaration.http.path == ["folders", "list", "continue"]
        AND $folder.continuation.continuation IS NONE
        AND fn::connect_operation_call($definition, "absente", true) IS NONE
        AND fn::connect_operation_view((SELECT * FROM ONLY connect_operation:["test_echo", "0.2.0", "ping"])).id = "ping";
};

-- test: versions et liasse réservées à connect.installation.manage
-- en tant que: membre
RETURN fn::connect_definition_versions({ connector: "test_echo" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_definition_source_get({ connector: "test_echo", version: "0.1.0" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: versions et liasse d'une version (retour arrière)
-- en tant que: plateforme
{
    LET $versions = fn::connect_definition_versions({ connector: "test_echo" });
    LET $source = fn::connect_definition_source_get({ connector: "test_echo", version: "0.1.0" });
    RETURN $versions.ok AND $versions.data.total = 2 AND $versions.data.items.version == ["0.2.0", "0.1.0"]
        AND $versions.data.items.origin == ["publication", "release"]
        AND $source.ok AND $source.data.bundle = "liasse-0.1.0"
        AND fn::connect_definition_source_get({ connector: "test_echo", version: "9.9.9" }).error.code = "CONNECT_DEFINITION_NOT_FOUND";
};

-- test: désactivation par l'organisation : absent du catalogue de l'organisation, montré à l'administration ; réactivation
-- en tant que: admin
{
    LET $off = fn::connect_definition_disable({ tenant: "auth_organization:alpha", connector: "test_echo" });
    LET $hidden = fn::connect_definition_list({ tenant: "auth_organization:alpha" }).data.total;
    LET $admin_view = fn::connect_definition_list({ tenant: "auth_organization:alpha", include_disabled: true }).data.items;
    LET $get = fn::connect_definition_get({ tenant: "auth_organization:alpha", connector: "test_echo" }).error.code;
    LET $packages = fn::connect_package_list({ tenant: "auth_organization:alpha" }).data.total;
    LET $on = fn::connect_definition_enable({ tenant: "auth_organization:alpha", connector: "test_echo" });
    RETURN $off.ok AND !$off.data.enabled AND $hidden = 0 AND array::len($admin_view) = 1 AND !$admin_view[0].enabled
        AND $get = "CONNECT_DEFINITION_DISABLED" AND $packages = 0 AND $on.data.enabled AND $on.data.install_required = false AND $on.data.major = 0
        AND fn::connect_definition_list({ tenant: "auth_organization:alpha" }).data.total = 1;
};

-- test: nouveau paquet enregistré : la réactivation demande l'installation
{
    LET $pkg = (SELECT * OMIT id FROM ONLY passe:pkg);
    LET $registered = fn::connect_package_register({ connector: "test_echo", version: "0.3.0", fingerprint: string::repeat("f", 64), header: object::extend($pkg.header, { version: "0.3.0" }), operations: $pkg.summaries, bundle: "liasse-0.3.0", origin: "release" });
    LET $on = fn::connect_definition_enable({ connector: "test_echo" });
    RETURN $registered.data.action = "registered" AND $on.ok AND $on.data.install_required AND $on.data.major = 0
        -- Opérations de 0.2.0 (installée) gardées, plus montrées ; celles d'aucune version jamais installée retirées
        AND count(SELECT id FROM connect_operation WHERE version = "0.2.0") = array::len($pkg.operations)
        AND count(SELECT id FROM connect_operation WHERE listed = true AND version = "0.3.0") = array::len($pkg.operations)
        AND fn::connect_package_list({}).data.items[0].install_state = "stale";
};

-- test: activation refusée sans droit ; catalogue fermé sans connect.catalog.read
-- en tant que: exterieur
RETURN fn::connect_definition_disable({ tenant: "auth_organization:alpha", connector: "test_echo" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_definition_list({ tenant: "auth_organization:alpha" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_definition_get({ tenant: "auth_organization:alpha", connector: "test_echo" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_package_list({ tenant: "auth_organization:alpha" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_operation_search({ tenant: "auth_organization:alpha", query: "upload" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND array::len(SELECT * FROM connect_definition) = 0 AND array::len(SELECT * FROM connect_package) = 0
    AND array::len(SELECT * FROM connect_operation) = 0;

-- test: résumés d'une version et d'un paquet
RETURN fn::connect_definition_summary((SELECT * FROM ONLY connect_definition:["test_echo", "0.2.0"])).services[0].labels == { fr: "Écho d'essai", en: "Test echo" }
    AND fn::connect_package_summary((SELECT * FROM ONLY connect_package:["test_echo", 0])).installed_version = "0.2.0"
    AND string::contains(fn::connect_operation_search_text("test_echo", { id: "file_upload", service: "echo", labels: { fr: "Téléverser", en: "Upload" } }), "Téléverser Upload file upload test echo echo");
