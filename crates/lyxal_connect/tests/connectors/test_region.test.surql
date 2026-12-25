-- lyxal-test: assertions
-- Choix fermé d'hôtes par connexion (lot M4), connecteur d'essai test_region : valeurs courtes
-- us, eu (par défaut) et au, hôtes complets écrits dans le paquet (https://{region.api}/v1) ;
-- valeur vérifiée par l'énumération de lyxal_core, fixée à la création, textes d'hôte rendus avec
-- le contexte d'un appel, d'une autorisation OAuth et du moyen ; publication refusée quand un
-- choix est mal formé ou mène à un hôte non déclaré ; page suivante d'une lecture en POST.
-- connecteurs: test_region
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use", "connect.connection.manage", "connect.app.manage"] }
-- identité runner: { "id": "connect_runner:runner" }

-- préparation: organisation, identité, session ; connecteur installé (release)
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_identity:admin CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "admin@lyxal.test" } };
    RELATE auth_identity:admin->auth_member_of->auth_organization:alpha;
    CREATE auth_session:admin CONTENT { identity: auth_identity:admin, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    LET $schemes = { auth: ["none", "api_key_header", "api_key_query", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "basic", "bearer", "composite_key", "aws_sigv4"], verification: ["hmac", "ed25519", "rsa_sha256", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"] };
    LET $pkg = fn::test_connector_test_region();
    LET $package = fn::connect_package_register({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, header: $pkg.header, operations: $pkg.summaries, bundle: "liasse", origin: "release" });
    LET $begin = fn::connect_definition_publish_begin({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, origin: "release" });
    LET $operations = fn::connect_operations_register({ token: $begin.data.token, connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, operations: $pkg.operations });
    LET $registered = fn::connect_definition_register({
        token: $begin.data.token, connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, bundle: "liasse",
        functions: $pkg.functions, data: $pkg.header, operations: $pkg.profiles, schemes: $schemes
    });
    IF !$package.ok OR !$operations.ok OR !$registered.ok { THROW "PREPARATION_REFUSEE"; };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- test: aides : exemple d'adresse, adresses possibles, règle, étiquettes nécessaires, textes d'hôte de la valeur gardée
{
    LET $data = (fn::connect_definition_current("test_region", 0)).data;
    LET $labels = $data.address_labels;
    LET $bearer = array::find($data.auth, |$a| $a.kind = "bearer");
    RETURN fn::connect_address_sample("https://{region.api}/v1/{compte}") = "https://x.example.com/v1/x"
        AND array::sort(fn::connect_address_urls("https://{region.api}/v1", $labels)) == ["https://api.eu.region.lyxal.test/v1", "https://api.region.lyxal.com.test/v1", "https://api.region.lyxal.test/v1"]
        AND fn::connect_address_urls("https://{autre.api}/v1", $labels) == [NONE]
        -- Choix qui suit une étiquette ordinaire ({compte}.{environment.domaine})
        AND fn::connect_address_place("https://{compte}.{region.api}/v1/{compte}") = "region.api"
        AND fn::connect_address_place("https://{compte}.region.lyxal.test/v1") IS NONE
        AND fn::connect_address_place("https://{region.api}.lyxal.test/v1") IS NONE
        AND fn::connect_address_sample("https://{compte}.{region.api}/v1") = "https://x.x.example.com/v1"
        AND array::sort(fn::connect_address_urls("https://{compte}.{region.api}/v1", $labels)) == ["https://x.api.eu.region.lyxal.test/v1", "https://x.api.region.lyxal.com.test/v1", "https://x.api.region.lyxal.test/v1"]
        AND fn::connect_address_urls("https://{shop}.shop.lyxal.test/a", {}) == ["https://x.shop.lyxal.test/a"]
        AND fn::connect_address_rule($labels.region) == { pipeline: [{ rule: "enum", options: { allowed: ["au", "eu", "us"], case_sensitive: true } }], required: false, default: "eu" }
        AND fn::connect_address_rule({ source: "config", pipeline: [{ rule: "slug" }] }) == { pipeline: [{ rule: "slug" }], required: true }
        AND fn::connect_address_needed($data, $bearer) == ["region"]
        AND fn::connect_address_values($data, { region: "au" }, NONE) == { region: { api: "api.region.lyxal.com.test", comptes: "comptes.region.lyxal.com.test" } }
        -- Valeur retirée du paquet : aucun hôte, l'appel est refusé par Rust
        AND fn::connect_address_values($data, { region: "cn" }, NONE) == {};
};

-- test: choix mal formé : source, pointeur, règle, valeurs, textes, hôte, valeur par défaut
{
    LET $data = (fn::connect_definition_current("test_region", 0)).data;
    LET $region = $data.address_labels.region;
    LET $valid = |$change: object| fn::connect_address_choice_valid(object::extend($region, $change), $data.hosts);
    RETURN ($valid({})) AND $valid({ default: NONE })
        AND !$valid({ source: "app" }) AND !$valid({ pointer: "/region" }) AND !$valid({ pipeline: [{ rule: "slug" }] })
        AND !$valid({ default: "cn" }) AND !$valid({ hosts: {}, default: NONE }) AND !$valid({ hosts: "eu", default: NONE })
        AND !$valid({ hosts: { eu: "api.eu.region.lyxal.test" } })
        AND !$valid({ hosts: { eu: { api: "api.eu.region.lyxal.test" }, us: { comptes: "comptes.region.lyxal.test" } } })
        AND !$valid({ hosts: { eu: { api: "pirate.test" } } }) AND !$valid({ hosts: { eu: { api: "api.eu.region.lyxal.test/chemin" } } })
        AND !$valid({ hosts: { "E U": { api: "api.eu.region.lyxal.test" } }, default: NONE });
};

-- test: publication refusée : choix à hôte non déclaré, adresse OAuth d'un texte absent
{
    LET $pkg = fn::test_connector_test_region();
    LET $schemes = { auth: ["none", "api_key_header", "api_key_query", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "basic", "bearer", "composite_key", "aws_sigv4"], verification: ["hmac", "ed25519", "rsa_sha256", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"] };
    LET $check = |$header: object| fn::connect_definition_check({ data: $header, connector: "test_region", version: "0.1.0", major: 0, operations: $pkg.profiles, schemes: $schemes });
    LET $elsewhere = $check(object::extend($pkg.header, { hosts: { exact: array::filter($pkg.header.hosts.exact, |$h| $h != "api.region.lyxal.com.test"), suffixes: [] } }));
    LET $oauth = array::find($pkg.header.auth, |$a| $a.kind = "oauth2_code");
    LET $text = $check(object::extend($pkg.header, { auth: [object::extend($oauth, { token_url: "https://{region.jetons}/oauth/token" })] }));
    -- En-tête exigé des demandes de jeton (token_request) : parcours OAuth seulement, hôtes déclarés
    LET $header = $oauth.headers[0];
    LET $kind = $check(object::extend($pkg.header, { auth: [{ kind: "composite_key", apply: "composite_key", parts: ["acces_essai"], headers: [$header] }] }));
    LET $reserved = $check(object::extend($pkg.header, { auth: [object::extend($oauth, { headers: [object::extend($header, { hosts: ["pirate.test"] })] })] }));
    RETURN ($check($pkg.header)).valid AND $header.token_request
        AND !$kind.valid AND string::contains(<string> $kind.by_field, "CONNECT_AUTH_MODE_UNSUPPORTED")
        AND !$reserved.valid AND string::contains(<string> $reserved.by_field, "CONNECT_HOST_NOT_DECLARED")
        AND !$elsewhere.valid AND string::contains(<string> $elsewhere.by_field, "CONNECT_ADDRESS_LABEL_INVALID") AND string::contains(<string> $elsewhere.by_field, "CONNECT_HOST_NOT_DECLARED")
        AND !$text.valid AND string::contains(<string> $text.by_field, "CONNECT_HOST_NOT_DECLARED");
};

-- test: création : valeur choisie, valeur par défaut, valeur inconnue, casse ou hôte saisi refusés (jamais la valeur dans l'erreur)
-- en tant que: admin
{
    LET $base = { tenant: "auth_organization:alpha", connector: "test_region", auth_mode: "bearer", label: "Région" };
    LET $chosen = fn::connect_connection_create(object::extend($base, { config: { region: "au", note: "chantier" } }));
    LET $default = fn::connect_connection_create($base);
    LET $unknown = fn::connect_connection_create(object::extend($base, { config: { region: "cn" } }));
    LET $upper = fn::connect_connection_create(object::extend($base, { config: { region: "EU" } }));
    LET $host = fn::connect_connection_create(object::extend($base, { config: { region: "pirate.test" } }));
    LET $object = fn::connect_connection_create(object::extend($base, { config: { region: { api: "pirate.test" } } }));
    UPSERT passe:c SET region = <string> $chosen.data.id;
    RETURN $chosen.ok AND $chosen.data.address == { region: "au" } AND $chosen.data.config == { note: "chantier" }
        AND $default.ok AND $default.data.address == { region: "eu" }
        AND $unknown.error.code = "CONNECT_ADDRESS_LABEL_INVALID" AND $upper.error.code = "CONNECT_ADDRESS_LABEL_INVALID"
        AND $host.error.code = "CONNECT_ADDRESS_LABEL_INVALID" AND !string::contains(<string> $host.error, "pirate")
        AND $object.error.code = "CONNECT_ADDRESS_LABEL_INVALID";
};

-- test: région fixée après la création
-- en tant que: admin
{
    LET $connection = (SELECT VALUE region FROM ONLY passe:c);
    LET $updated = fn::connect_connection_update({ connection: $connection, config: { region: "us" } });
    RETURN $updated.error.code = "CONNECT_ADDRESS_LABEL_INVALID" AND $updated.error.details.fields.region == ["CORE_VALIDATION_NOT_ALLOWED"]
        AND fn::connect_connection_get({ connection: $connection }).data.address == { region: "au" };
};

-- préparation: connexion activée (session système)
{
    fn::connect_connection_activate({ connection: (SELECT VALUE region FROM ONLY passe:c) });
};

-- test: préparation d'un appel : gabarit et textes d'hôte de la région rendus à Rust
-- en tant que: admin
{
    LET $prepared = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE region FROM ONLY passe:c), operation: "test_region@0/item_list", input: {} });
    RETURN $prepared.ok AND $prepared.data.base_url = "https://{region.api}/v1"
        AND $prepared.data.address == { region: { api: "api.region.lyxal.com.test", comptes: "comptes.region.lyxal.com.test" } };
};

-- test: autorisation OAuth par région : adresse et textes d'hôte de la région choisie ou par défaut ; valeur inconnue refusée
-- en tant que: admin
{
    LET $app = fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "test_region", label: "Région", client_id: "lyxal-region" });
    LET $us = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_region", state_hash: string::repeat("1", 64), browser_hash: string::repeat("2", 64), code_verifier: string::repeat("v", 64), config: { region: "us" } });
    LET $default = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_region", state_hash: string::repeat("3", 64), browser_hash: string::repeat("4", 64), code_verifier: string::repeat("v", 64) });
    LET $unknown = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_region", state_hash: string::repeat("5", 64), browser_hash: string::repeat("6", 64), code_verifier: string::repeat("v", 64), config: { region: "cn" } });
    RETURN $app.ok AND $us.ok AND $us.data.authorize.authorize_url = "https://{region.comptes}/oauth/authorize"
        AND $us.data.authorize.address.region.comptes = "comptes.region.lyxal.test"
        AND $default.ok AND $default.data.authorize.address.region.comptes = "comptes.eu.region.lyxal.test"
        AND $unknown.error.code = "CONNECT_ADDRESS_LABEL_INVALID";
};

-- test: retour OAuth : point de jeton de la région du parcours
{
    LET $consumed = fn::connect_oauth_consume({ state_hash: string::repeat("1", 64), browser_hash: string::repeat("2", 64) });
    RETURN $consumed.ok AND $consumed.data.address.region.comptes = "comptes.region.lyxal.test";
};

-- test: opérations : lecture en POST suivie par une adresse, filtres renvoyés avec la deuxième page ; GET sans corps
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_test_region().operations, |$o| $o.id = $id);
    LET $next = "https://api.eu.region.lyxal.test/v1/items/search?page=2";
    LET $ask = |$o: object, $given: object, $page: any| fn::connect_declared_request($o, { input: $given, config: {}, account: {}, page: $page, language: "fr" });
    RETURN $ask($op("item_search"), { status: ["draft"] }, { url: $next }) == { method: "POST", headers: {}, auth: "default", url: $next, body: { json: { status: ["draft"] } } }
        AND $ask($op("item_list"), {}, { url: "/v1/items?page=2" }) == { method: "GET", headers: {}, auth: "default", url: "/v1/items?page=2" };
};
