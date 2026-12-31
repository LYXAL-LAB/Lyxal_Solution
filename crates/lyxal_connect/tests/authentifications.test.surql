-- lyxal-test: assertions
-- Authentifications du catalogue (PR A7, plan §5.7) avec le connecteur d'essai test_auth :
-- installation d'application GitHub (github_app_installation : identifiant de l'application
-- vérifié par le Core et gardé en clair, installation en étiquette d'adresse du point de jeton,
-- droit connect.connection.manage), clé composée (composite_key : noms des parties saisies
-- comparés aux parties déclarées, jamais leurs valeurs) et signature AWS SigV4 (aws_sigv4 :
-- région en étiquette d'adresse) ; contrôle des moyens à la publication ; garde de la table ;
-- contexte d'un appel rendu à Rust. Lot M1 : gabarit de l'en-tête du jeton (token_template) et
-- jeton de session (session : appel de connexion déclaré, parties saisies comparées aux parties
-- déclarées, jamais leurs valeurs ; déconnexion rendue à l'hôte). Lot M2 : en-têtes secrets joints
-- à un jeton (parts et headers d'un moyen oauth2_client_credentials ou session, encodage base64
-- d'un en-tête composé ; noms des parties d'une connexion d'application comparés aux parties
-- déclarées, jamais leurs valeurs). Lot M3 : signature des requêtes (request_signature d'un moyen
-- OAuth d'application à hôtes déclarés ; chemin de la clé de signature de l'application posé à la
-- création, état de la clé posé en session système seulement, clé détruite avant la suppression
-- de l'application ; jamais la clé).
-- connecteurs: test_auth
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use", "connect.connection.manage"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use"] }
-- identité lecteur: { "id": "auth_session:lecteur", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read"] }
-- identité gestionnaire: { "id": "auth_session:gestionnaire", "pv": 1, "permissions": ["connect.catalog.read", "connect.app.manage"] }

-- préparation: organisation, identités, sessions ; connecteur test_auth installé (release)
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    FOR $n IN ["admin", "membre", "lecteur"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    LET $schemes = { auth: ["none", "api_key_header", "api_key_query", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "body_key", "aws_sigv4", "session"], apply: ["none", "api_key_header", "api_key_query", "basic", "bearer", "composite_key", "body_key", "aws_sigv4"], verification: ["hmac", "ed25519", "rsa_sha256", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"] };
    LET $pkg = fn::test_connector_test_auth();
    LET $package = fn::connect_package_register({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, header: $pkg.header, operations: $pkg.summaries, bundle: "liasse", origin: "release" });
    LET $begin = fn::connect_definition_publish_begin({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, origin: "release" });
    LET $operations = fn::connect_operations_register({ token: $begin.data.token, connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, operations: $pkg.operations });
    LET $registered = fn::connect_definition_register({
        token: $begin.data.token, connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, bundle: "liasse",
        functions: $pkg.functions, data: $pkg.header, operations: $pkg.profiles, schemes: $schemes
    });
    IF !$package.ok OR !$operations.ok OR !$registered.ok { THROW "PREPARATION_REFUSEE"; };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    UPSERT passe:schemes CONTENT $schemes;
};

-- test: moyens déclarés : point de jeton de l'installation, parties et en-têtes, service et région ; étiquettes nécessaires
{
    LET $data = (fn::connect_definition_current("test_auth", 0)).data;
    LET $github = array::find($data.auth, |$a| $a.kind = "github_app_installation");
    LET $composite = array::find($data.auth, |$a| $a.kind = "composite_key");
    LET $aws = array::find($data.auth, |$a| $a.kind = "aws_sigv4");
    RETURN $github.token_url = "https://api.auth.lyxal.test/app/installations/{installation_id}/access_tokens" AND $github.apply = "bearer"
        AND $composite.parts == ["key", "token"] AND array::len($composite.headers) = 2
        AND $aws.service = "execute-api" AND $aws.region = "{region}"
        AND fn::connect_address_needed($data, $github) == ["installation_id"]
        AND fn::connect_address_needed($data, $composite) == []
        AND fn::connect_address_needed($data, $aws) == ["region"];
};

-- test: moyens du lot M1 déclarés : gabarit de l'en-tête d'un jeton fixe ; appel de connexion et de déconnexion d'un jeton de session, sans étiquette d'adresse
{
    LET $data = (fn::connect_definition_current("test_auth", 0)).data;
    LET $bearer = array::find($data.auth, |$a| $a.kind = "bearer");
    LET $ses = array::find($data.auth, |$a| $a.kind = "session");
    RETURN $bearer.token_template = "Lyxal-Auth {token}"
        AND $ses.apply = "bearer" AND $ses.parts == ["public_key", "secret_key"]
        AND $ses.login.url = "https://api.auth.lyxal.test/v1/login"
        AND $ses.login.body.json == { public_key: "secret.public_key", secret_key: "secret.secret_key", account: "config.account", grant: "session" }
        AND $ses.login.token = "/data/access_token" AND $ses.login.expires_in = "/data/expires_in" AND $ses.login.ttl_seconds = 1200
        AND $ses.logout == { method: "DELETE", url: "https://api.auth.lyxal.test/v1/token" }
        AND fn::connect_address_needed($data, $ses) == []
        AND fn::connect_address_needed($data, object::extend($ses, { login: object::extend($ses.login, { url: "https://api.auth.lyxal.test/{installation_id}/login" }) })) == ["installation_id"]
        AND fn::connect_address_needed($data, object::extend($ses, { logout: { method: "POST", url: "https://{region}.auth.lyxal.test/out" } })) == ["region"];
};

-- test: publication : champs du corps (body_key) à parties et champs déclarés, point OAuth, en-têtes, format inconnu ou déclaration absente refusés, body_key refusé aux autres moyens ; connexion d'un jeton de session en GET acceptée, autre méthode refusée
{
    LET $pkg = fn::test_connector_test_auth();
    LET $schemes = (SELECT * OMIT id FROM ONLY passe:schemes);
    LET $with = |$entry: object| fn::connect_definition_check({ data: object::extend($pkg.header, { auth: [$entry] }), connector: "test_auth", version: "0.1.0", major: 0, operations: $pkg.profiles, schemes: $schemes });
    LET $key = array::find($pkg.header.auth, |$a| $a.kind = "body_key");
    LET $ses = array::find($pkg.header.auth, |$a| $a.kind = "session");
    LET $changed = |$change: object| $with(object::extend($key, $change));
    LET $absent = $with(object::remove($key, "body_key"));
    LET $format = $changed({ body_key: { format: "xml", fields: { wstoken: "token" } } });
    LET $token_url = $changed({ token_url: "https://api.auth.lyxal.test/t" });
    LET $headers = $changed({ headers: [{ name: "x-auth-key", template: "{token}" }] });
    LET $other = $with({ kind: "bearer", apply: "bearer", body_key: $key.body_key });
    LET $get = $with(object::extend($ses, { login: object::extend(object::remove($ses.login, "body"), { method: "GET" }) }));
    LET $put = $with(object::extend($ses, { login: object::extend($ses.login, { method: "PUT" }) }));
    LET $form = $with($key);
    LET $json = $changed({ body_key: { format: "json", fields: { Jeton: "token" } } });
    RETURN $form.valid AND $json.valid
        AND $absent.by_field["auth[0]"] == ["CONNECT_AUTH_MODE_UNSUPPORTED"]
        AND !$format.valid
        AND $token_url.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"]
        AND $headers.by_field["auth[0]"] == ["CONNECT_AUTH_MODE_UNSUPPORTED"]
        AND $other.by_field["auth[0]"] == ["CONNECT_AUTH_MODE_UNSUPPORTED"]
        AND $get.valid AND !$put.valid;
};

-- test: publication : jeton de session sans appel de connexion, avec un point OAuth ou des portées, à adresse choisie, à hôte non déclaré, à durée ou méthode hors bornes refusé ; login et logout refusés aux autres moyens ; étiquette d'adresse acceptée
{
    LET $pkg = fn::test_connector_test_auth();
    LET $schemes = (SELECT * OMIT id FROM ONLY passe:schemes);
    LET $check = |$data: object| fn::connect_definition_check({ data: $data, connector: "test_auth", version: "0.1.0", major: 0, operations: $pkg.profiles, schemes: $schemes });
    LET $with = |$entry: object| $check(object::extend($pkg.header, { auth: [$entry] }));
    LET $ses = array::find($pkg.header.auth, |$a| $a.kind = "session");
    LET $login = |$change: object| $with(object::extend($ses, { login: object::extend($ses.login, $change) }));
    LET $no_login = $with(object::remove($ses, "login"));
    LET $token_url = $with(object::extend($ses, { token_url: "https://api.auth.lyxal.test/t" }));
    LET $scopes = $with(object::extend($ses, { default_scopes: ["lecture"] }));
    LET $host = $login({ url: "https://ailleurs.lyxal.test/login" });
    LET $http = $login({ url: "http://api.auth.lyxal.test/v1/login" });
    LET $logout_host = $with(object::extend($ses, { logout: { method: "DELETE", url: "https://ailleurs.lyxal.test/token" } }));
    LET $logout_method = $with(object::extend($ses, { logout: { method: "GET", url: "https://api.auth.lyxal.test/v1/token" } }));
    LET $ttl = $login({ ttl_seconds: 30 });
    LET $pointer = $login({ token: NONE });
    LET $other = $with({ kind: "bearer", apply: "bearer", login: $ses.login });
    LET $other_logout = $with({ kind: "composite_key", apply: "composite_key", parts: ["key", "token"], headers: [{ name: "x-auth-key", template: "{key}{token}" }], logout: $ses.logout });
    LET $template = $with({ kind: "bearer", apply: "bearer", token_template: string::repeat("a", 257) });
    LET $chosen = $check(object::extend($pkg.header, { destination: "user_chosen", hosts: { exact: [], suffixes: [] }, base_url: NONE, address_labels: {}, auth: [$ses] }));
    LET $labelled = $check(object::extend($pkg.header, { auth: array::concat(array::filter($pkg.header.auth, |$a| $a.kind != "session"), [object::extend($ses, { login: object::extend($ses.login, { url: "https://api.auth.lyxal.test/{installation_id}/login" }) })]) }));
    LET $kept = array::find($labelled.value.auth, |$a| $a.kind = "session");
    RETURN $no_login.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_REQUIRED"]
        AND $token_url.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"]
        AND $scopes.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"]
        AND $host.by_field["auth[0]"] == ["CONNECT_HOST_NOT_DECLARED"]
        AND !$http.valid
        AND $logout_host.by_field["auth[0]"] == ["CONNECT_HOST_NOT_DECLARED"]
        AND !$logout_method.valid AND !$ttl.valid AND !$pointer.valid AND !$template.valid
        AND $other.by_field["auth[0]"] == ["CONNECT_AUTH_MODE_UNSUPPORTED"]
        AND $other_logout.by_field["auth[0]"] == ["CONNECT_AUTH_MODE_UNSUPPORTED"]
        AND "CONNECT_AUTH_MODE_UNSUPPORTED" IN $chosen.by_field["auth[0]"]
        -- Gabarit gardé tel quel (l'adresse d'exemple ne sert qu'au contrôle de sa forme)
        AND $labelled.valid AND $kept.login.url = "https://api.auth.lyxal.test/{installation_id}/login"
        AND $kept.login.body.json.grant = "session" AND $kept.logout.url = "https://api.auth.lyxal.test/v1/token";
};

-- test: moyens du lot M2 déclarés : en-tête composé et encodé joint au jeton d'une connexion d'application, en-tête joint au jeton de session
{
    LET $data = (fn::connect_definition_current("test_auth", 0)).data;
    LET $application = array::find($data.auth, |$a| $a.kind = "oauth2_client_credentials");
    LET $ses = array::find($data.auth, |$a| $a.kind = "session");
    RETURN $application.apply = "bearer" AND $application.token_url = "https://api.auth.lyxal.test/oauth/token"
        AND $application.parts == ["login", "password"]
        AND $application.headers == [{ name: "x-account", template: "{login}:{password}", encoding: "base64" }]
        AND $application.token_params == [{ name: "app_id", source: "client_id" }]
        AND $ses.headers == [{ name: "x-client-id", template: "{public_key}" }]
        AND fn::connect_address_needed($data, $application) == [];
};

-- test: publication : parties et en-têtes joints réservés à la clé composée et aux moyens à jeton (session, client_credentials, code d'autorisation, compte de service) ; en-tête joint à des hôtes déclarés seulement (hosts, lot F6) ; refusés à adresse choisie ; forme des en-têtes (nom, gabarit, encodage de liste fermée, clé inconnue) et des parties vérifiée par le Core
{
    LET $pkg = fn::test_connector_test_auth();
    LET $schemes = (SELECT * OMIT id FROM ONLY passe:schemes);
    LET $check = |$data: object| fn::connect_definition_check({ data: $data, connector: "test_auth", version: "0.1.0", major: 0, operations: $pkg.profiles, schemes: $schemes });
    LET $with = |$entry: object| $check(object::extend($pkg.header, { auth: [$entry] }));
    LET $application = array::find($pkg.header.auth, |$a| $a.kind = "oauth2_client_credentials");
    LET $header = |$change: object| $with(object::extend($application, { headers: [object::extend($application.headers[0], $change)] }));
    LET $bearer = $with({ kind: "bearer", apply: "bearer", parts: ["login"], headers: [{ name: "x-account", template: "{login}" }] });
    LET $key = $with({ kind: "api_key_header", apply: "api_key_header", header: "x-api-key", headers: [{ name: "x-account", template: "fixe" }] });
    LET $delegated = |$headers: any| $with({ kind: "oauth2_code", apply: "bearer", authorize_url: "https://api.auth.lyxal.test/a", token_url: "https://api.auth.lyxal.test/t", parts: ["login"], headers: $headers });
    LET $code = $delegated([{ name: "x-account", template: "{login}", hosts: ["api.auth.lyxal.test"] }]);
    LET $elsewhere = $delegated([{ name: "x-account", template: "{login}", hosts: ["ailleurs.lyxal.test"] }]);
    LET $nowhere = $delegated([{ name: "x-account", template: "{login}", hosts: [] }]);
    LET $service = $with({ kind: "oauth2_jwt_bearer", apply: "bearer", token_url: "https://api.auth.lyxal.test/t", parts: ["login"], headers: [{ name: "x-account", template: "{login}" }] });
    LET $chosen = $check(object::extend($pkg.header, { destination: "user_chosen", hosts: { exact: [], suffixes: [] }, base_url: NONE, address_labels: {}, auth: [{ kind: "oauth2_client_credentials", apply: "bearer", parts: ["login"], headers: [{ name: "x-account", template: "{login}" }] }] }));
    LET $encoding = $header({ encoding: "hex" });
    LET $name = $header({ name: "X-Account" });
    LET $template = $header({ template: "" });
    LET $unknown = $header({ prefix: "Basic" });
    LET $many = $with(object::extend($application, { parts: ["a", "b", "c", "d", "e"] }));
    LET $twice = $with(object::extend($application, { parts: ["login", "login"] }));
    LET $shape = $with(object::extend($application, { parts: ["Login", "password"] }));
    LET $declared = $with($application);
    RETURN $declared.valid
        AND $bearer.by_field["auth[0]"] == ["CONNECT_AUTH_MODE_UNSUPPORTED"]
        AND $key.by_field["auth[0]"] == ["CONNECT_AUTH_MODE_UNSUPPORTED"]
        AND $code.valid AND $service.valid
        AND "CONNECT_HOST_NOT_DECLARED" IN $elsewhere.by_field["auth[0].headers"] AND !$nowhere.valid
        AND "CONNECT_AUTH_MODE_UNSUPPORTED" IN $chosen.by_field["auth[0]"]
        AND !$encoding.valid AND !$name.valid AND !$template.valid AND !$unknown.valid
        AND !$many.valid AND !$twice.valid AND !$shape.valid;
};

-- test: publication : champs supplémentaires de la demande de jeton (token_params, lots CM3 et F5) réservés à client_credentials et au code d'autorisation à hôtes déclarés ; source de liste fermée (client_id) ou texte fixe du connecteur, nom contrôlé, jamais un champ de la demande, 4 au plus, noms distincts, clé inconnue refusée
{
    LET $pkg = fn::test_connector_test_auth();
    LET $schemes = (SELECT * OMIT id FROM ONLY passe:schemes);
    LET $check = |$data: object| fn::connect_definition_check({ data: $data, connector: "test_auth", version: "0.1.0", major: 0, operations: $pkg.profiles, schemes: $schemes });
    LET $with = |$entry: object| $check(object::extend($pkg.header, { auth: [$entry] }));
    LET $application = array::find($pkg.header.auth, |$a| $a.kind = "oauth2_client_credentials");
    LET $params = |$list: any| $with(object::extend($application, { token_params: $list }));
    LET $field = |$name: string| { name: $name, source: "client_id" };
    LET $declared = $params([$field("app_id")]);
    LET $four = $params([$field("a"), $field("b"), $field("c"), $field("d")]);
    LET $secret = $params([{ name: "app_secret", source: "client_secret" }]);
    LET $free = $params([{ name: "app_id", source: "client_id", value: "libre" }]);
    LET $config = $params([{ name: "app_id", source: "config.app_id" }]);
    -- Texte fixe : lettres, chiffres, « _ », « . » et « - », 64 au plus ; ni source ni texte : refusé
    LET $fixed = $params([{ name: "expiring", value: "1" }]);
    LET $wild = $params([{ name: "expiring", value: "a b" }]);
    LET $long = $params([{ name: "expiring", value: string::repeat("a", 65) }]);
    LET $none = $params([{ name: "expiring" }]);
    -- Adresse HTTPS fixe (audience) : hôte DNS, ni IP, ni port, ni identifiant, ni paramètre, ni fragment, 256 au plus
    LET $audience = |$url: string| ($params([{ name: "audience", value: $url }])).valid;
    LET $urls = [$audience("https://api.exemple.test"), $audience("https://api.exemple.test/v1/")];
    LET $bad_a = [$audience("http://api.exemple.test"), $audience("https://192.0.2.1/v1"), $audience("https://api.exemple.test:8443"), $audience("https://moi@api.exemple.test")];
    LET $bad_b = [$audience("https://api.exemple.test/?a=1"), $audience("https://api.exemple.test/#a"), $audience("https://{region}.exemple.test"), $audience("https://API.exemple.test"), $audience("https://localhost")];
    LET $bad_c = [$audience("https://api.exemple.test//v1"), $audience("https://api.exemple.test/" + string::repeat("a", 240))];
    LET $r0 = $params([$field("grant_type")]);
    LET $r1 = $params([$field("scope")]);
    LET $r2 = $params([$field("client_id")]);
    LET $r3 = $params([$field("client_secret")]);
    LET $r4 = $params([$field("assertion")]);
    LET $r5 = $params([$field("refresh_token")]);
    LET $r6 = $params([$field("code")]);
    LET $s0 = $params([$field("App_Id")]);
    LET $s1 = $params([$field("app-id")]);
    LET $s2 = $params([$field("9a")]);
    LET $s3 = $params([$field("")]);
    LET $reserved = [$r0.valid, $r1.valid, $r2.valid, $r3.valid, $r4.valid, $r5.valid, $r6.valid];
    LET $shape = [$s0.valid, $s1.valid, $s2.valid, $s3.valid];
    LET $empty = $params([]);
    LET $many = $params([$field("a"), $field("b"), $field("c"), $field("d"), $field("e")]);
    LET $twice = $params([$field("app_id"), $field("app_id")]);
    LET $code = $with({ kind: "oauth2_code", apply: "bearer", authorize_url: "https://api.auth.lyxal.test/a", token_url: "https://api.auth.lyxal.test/t", token_params: [$field("app_id")] });
    LET $sessioned = $with(object::extend(array::find($pkg.header.auth, |$a| $a.kind = "session"), { token_params: [$field("app_id")] }));
    LET $chosen = $check(object::extend($pkg.header, { destination: "user_chosen", hosts: { exact: [], suffixes: [] }, base_url: NONE, address_labels: {}, auth: [{ kind: "oauth2_client_credentials", apply: "bearer", token_params: [$field("app_id")] }] }));
    RETURN $declared.valid AND $four.valid
        AND !$secret.valid AND !$free.valid AND !$config.valid
        AND $fixed.valid AND !$wild.valid AND !$long.valid AND !$none.valid
        AND array::all($urls) AND !array::any($bad_a) AND !array::any($bad_b) AND !array::any($bad_c)
        AND !array::any($reserved) AND !array::any($shape)
        AND !$empty.valid AND !$many.valid
        AND $twice.by_field["auth[0]"] == ["CONNECT_AUTH_MODE_UNSUPPORTED"]
        AND $code.valid
        AND "CONNECT_AUTH_MODE_UNSUPPORTED" IN $sessioned.by_field["auth[0]"]
        AND "CONNECT_AUTH_MODE_UNSUPPORTED" IN $chosen.by_field["auth[0]"];
};

-- test: aide interne : parties jointes au jeton d'une connexion d'application comparées aux parties déclarées, exigées par le moyen qui en déclare, refusées à celui qui n'en déclare pas
{
    LET $data = (fn::connect_definition_current("test_auth", 0)).data;
    LET $application = array::find($data.auth, |$a| $a.kind = "oauth2_client_credentials");
    LET $plain = object::remove(object::remove($application, "parts"), "headers");
    LET $parts = { auth_mode: "oauth2_client_credentials", language: "fr", credential_parts: ["password", "login"] };
    LET $unknown = { auth_mode: "oauth2_client_credentials", language: "fr", credential_parts: ["login", "autre"] };
    LET $absent = { auth_mode: "oauth2_client_credentials", language: "fr" };
    RETURN fn::connect_catalog_auth_check($parts, $application, false, $parts) == { app_installation: NONE }
        AND fn::connect_catalog_auth_check($unknown, $application, false, $unknown).error.error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_catalog_auth_check($absent, $application, false, $absent).error.error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_catalog_auth_check($absent, $plain, false, $absent) == { app_installation: NONE }
        AND fn::connect_catalog_auth_check($parts, $plain, false, $parts).error.error.details.fields == { credential_parts: ["CORE_VALIDATION_NOT_ALLOWED"] };
};

-- test: publication : application GitHub sans point de jeton, avec autorisation ou portées (par défaut ou offertes), ou à adresse choisie refusée ; clé composée et AWS sans point OAuth ; façon d'appliquer connue du binaire
{
    LET $pkg = fn::test_connector_test_auth();
    LET $schemes = (SELECT * OMIT id FROM ONLY passe:schemes);
    LET $check = |$data: object| fn::connect_definition_check({ data: $data, connector: "test_auth", version: "0.1.0", major: 0, operations: $pkg.profiles, schemes: $schemes });
    LET $with = |$entry: object| $check(object::extend($pkg.header, { auth: [$entry] }));
    LET $no_token = $with({ kind: "github_app_installation", apply: "bearer" });
    LET $authorize = $with({ kind: "github_app_installation", apply: "bearer", token_url: "https://api.auth.lyxal.test/t", authorize_url: "https://api.auth.lyxal.test/a" });
    LET $scopes = $with({ kind: "github_app_installation", apply: "bearer", token_url: "https://api.auth.lyxal.test/t", default_scopes: ["repo"] });
    LET $offered = $with({ kind: "github_app_installation", apply: "bearer", token_url: "https://api.auth.lyxal.test/t", offered_scopes: ["repo"] });
    LET $composite = $with({ kind: "composite_key", apply: "composite_key", token_url: "https://api.auth.lyxal.test/t" });
    LET $aws = $with({ kind: "aws_sigv4", apply: "aws_sigv4", revoke_url: "https://api.auth.lyxal.test/r" });
    LET $apply = $with({ kind: "composite_key", apply: "github_app_installation" });
    LET $chosen = $check(object::extend($pkg.header, { destination: "user_chosen", hosts: { exact: [], suffixes: [] }, base_url: NONE, address_labels: {}, auth: [{ kind: "github_app_installation", apply: "bearer" }] }));
    LET $declared = $check($pkg.header);
    RETURN $declared.valid
        AND $no_token.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_REQUIRED"]
        AND $authorize.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"]
        AND $scopes.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"]
        AND $offered.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"]
        AND $composite.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"]
        AND $aws.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"]
        AND !$apply.valid
        AND "CONNECT_AUTH_MODE_UNSUPPORTED" IN $chosen.by_field["auth[0]"];
};

-- test: aide interne : application GitHub et parties d'une clé composée, droit exigé, autres moyens refusés
{
    LET $data = (fn::connect_definition_current("test_auth", 0)).data;
    LET $github = array::find($data.auth, |$a| $a.kind = "github_app_installation");
    LET $composite = array::find($data.auth, |$a| $a.kind = "composite_key");
    LET $p = { auth_mode: "github_app_installation", language: "fr", app_installation: { app_id: "123456" } };
    LET $client_id = { auth_mode: "github_app_installation", language: "fr", app_installation: { app_id: "Iv23li.AbCd" } };
    LET $parts = { auth_mode: "composite_key", language: "fr", credential_parts: ["token", "key"] };
    RETURN fn::connect_catalog_auth_check($p, $github, true, $p) == { app_installation: { app_id: "123456" } }
        AND fn::connect_catalog_auth_check($client_id, $github, true, $client_id) == { app_installation: { app_id: "Iv23li.AbCd" } }
        AND fn::connect_catalog_auth_check($p, $github, false, $p).error.error.code = "CONNECT_PERMISSION_DENIED"
        AND fn::connect_catalog_auth_check($parts, $composite, false, $parts) == { app_installation: NONE }
        AND fn::connect_catalog_auth_check({ auth_mode: "aws_sigv4", language: "fr" }, NONE, false, {}) == { app_installation: NONE };
};

-- test: aide interne : parties d'un jeton de session comparées aux parties déclarées, application GitHub refusée
{
    LET $data = (fn::connect_definition_current("test_auth", 0)).data;
    LET $ses = array::find($data.auth, |$a| $a.kind = "session");
    LET $parts = { auth_mode: "session", language: "fr", credential_parts: ["secret_key", "public_key"] };
    LET $unknown = { auth_mode: "session", language: "fr", credential_parts: ["public_key", "autre"] };
    LET $app = { auth_mode: "session", language: "fr", credential_parts: ["secret_key", "public_key"], app_installation: { app_id: "123456" } };
    RETURN fn::connect_catalog_auth_check($parts, $ses, false, $parts) == { app_installation: NONE }
        AND fn::connect_catalog_auth_check($unknown, $ses, false, $unknown).error.error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_catalog_auth_check($app, $ses, true, $app).error.error.details.fields == { app_installation: ["CORE_VALIDATION_NOT_ALLOWED"] };
};

-- test: création d'une connexion à jeton de session refusée sans connect.connection.create
-- en tant que: lecteur
RETURN fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "session", label: "Session", config: { account: "compte-1" }, credential_parts: ["public_key", "secret_key"] }).error.code = "CONNECT_PERMISSION_DENIED";

-- test: jeton de session : parties saisies exactement celles du moyen (ordre libre), sinon refus ; aucune valeur saisie gardée en base
-- en tant que: membre
{
    LET $create = |$parts: any| fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "session", label: "Session", config: { account: "compte-1" }, credential_parts: $parts });
    LET $missing = $create(["public_key"]);
    LET $unknown = $create(["public_key", "autre"]);
    LET $twice = $create(["public_key", "public_key"]);
    LET $absent = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "session", label: "Session", config: { account: "compte-1" } });
    LET $app = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "session", label: "Session", credential_parts: ["public_key", "secret_key"], app_installation: { app_id: "123456" } });
    LET $created = $create(["secret_key", "public_key"]);
    UPSERT passe:c SET session = <string> $created.data.id;
    RETURN $missing.error.code = "CONNECT_INVALID_PARAMETERS" AND $missing.error.details.fields.credential_parts IS NOT NONE
        AND $unknown.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $twice.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $absent.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $app.error.code = "CONNECT_INVALID_PARAMETERS" AND $app.error.details.fields == { app_installation: ["CORE_VALIDATION_NOT_ALLOWED"] }
        AND $created.ok AND $created.data.state = "pending" AND $created.data.auth_mode = "session"
        AND $created.data.config == { account: "compte-1" } AND $created.data.address == {}
        AND $created.data.app_installation IS NONE AND $created.data.service_account IS NONE AND $created.data.scopes == []
        AND count(SELECT id FROM connect_connection WHERE auth_mode = "session") = 1;
};

-- test: jeton fixe à gabarit : connexion Bearer créée, parties refusées à ce moyen
-- en tant que: membre
{
    LET $refused = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "bearer", label: "Jeton", credential_parts: ["public_key", "secret_key"] });
    LET $created = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "bearer", label: "Jeton" });
    UPSERT passe:c SET bearer = <string> $created.data.id;
    RETURN $refused.error.code = "CONNECT_INVALID_PARAMETERS" AND $refused.error.details.fields == { credential_parts: ["CORE_VALIDATION_NOT_ALLOWED"] }
        AND $created.ok AND $created.data.state = "pending";
};

-- préparation: application OAuth de l'organisation pour test_auth (session système)
{
    LET $app = fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "test_auth", label: "Portail", client_id: "lyxal-portail" });
    IF !$app.ok { THROW "PREPARATION_REFUSEE"; };
    UPSERT passe:c SET app = <string> $app.data.id;
};

-- test: connexion d'application à parties jointes : parties saisies exactement celles du moyen (ordre libre), exigées, sinon refus ; aucune valeur saisie gardée en base
-- en tant que: membre
{
    LET $app = (SELECT * FROM ONLY passe:c).app;
    LET $create = |$parts: any| fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "oauth2_client_credentials", label: "Portail", app: $app, credential_parts: $parts });
    LET $missing = $create(["login"]);
    LET $unknown = $create(["login", "autre"]);
    LET $twice = $create(["login", "login"]);
    LET $absent = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "oauth2_client_credentials", label: "Portail", app: $app });
    LET $created = $create(["password", "login"]);
    LET $id = <string> $created.data.id;
    UPSERT passe:c SET application = $id;
    LET $row = (SELECT * FROM ONLY type::record($id));
    RETURN $missing.error.code = "CONNECT_INVALID_PARAMETERS" AND $unknown.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $twice.error.code = "CONNECT_INVALID_PARAMETERS" AND $absent.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $created.ok AND $created.data.state = "pending" AND $created.data.auth_mode = "oauth2_client_credentials"
        AND $row.secret_path = "connect/connections/" + string::split($id, ":")[1] + "/credentials"
        AND $row.credential_parts IS NONE AND $row.parts IS NONE
        AND count(SELECT id FROM connect_connection WHERE auth_mode = "oauth2_client_credentials") = 1;
};

-- test: le rattachement d'une connexion écrit la ligne de l'application (garde, sans le droit connect.app.manage du membre), sans journal ni événement de modification
{
    LET $app = <record> (SELECT * FROM ONLY passe:c).app;
    RETURN (SELECT VALUE guarded_at FROM ONLY $app) IS NOT NONE AND (SELECT VALUE state FROM ONLY $app) = "active"
        AND count(SELECT id FROM connect_audit WHERE event.action = "app.updated" AND event.target = <string> $app) = 0
        AND count(SELECT id FROM event_outbox WHERE event_type = "connect.app.updated" AND payload.app = <string> $app) = 0;
};

-- test: création d'une connexion GitHub refusée à un membre sans connect.connection.manage
-- en tant que: membre
RETURN fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "github_app_installation", label: "Dépôts", config: { installation_id: "42" }, app_installation: { app_id: "123456" } }).error.code = "CONNECT_PERMISSION_DENIED";

-- test: création GitHub refusée : application absente, identifiant refusé par le Core, installation absente ou hors règle
-- en tant que: admin
{
    LET $create = |$extra: object| fn::connect_connection_create(object::extend({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "github_app_installation", label: "Dépôts", config: { installation_id: "42" } }, $extra));
    LET $absent = $create({});
    LET $app_id = $create({ app_installation: { app_id: "0123" } });
    LET $extra = $create({ app_installation: { app_id: "123456", private_key: "x" } });
    LET $installation = $create({ app_installation: { app_id: "123456" }, config: {} });
    LET $bad_installation = $create({ app_installation: { app_id: "123456" }, config: { installation_id: "../1" } });
    RETURN $absent.error.code = "CONNECT_INVALID_PARAMETERS" AND $absent.error.details.fields.app_installation == ["CORE_VALIDATION_REQUIRED"]
        AND $app_id.error.code = "CONNECT_APP_KEY_INVALID" AND $app_id.error.details.fields.app_id IS NOT NONE
        AND $extra.error.code = "CONNECT_APP_KEY_INVALID"
        AND $installation.error.code = "CONNECT_ADDRESS_LABEL_INVALID"
        AND $bad_installation.error.code = "CONNECT_ADDRESS_LABEL_INVALID" AND !string::contains(<string> $bad_installation, "../1")
        AND count(SELECT id FROM connect_connection WHERE auth_mode = "github_app_installation") = 0;
};

-- test: application GitHub et parties refusées pour un autre moyen
-- en tant que: admin
{
    LET $refused = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "aws_sigv4", label: "AWS", config: { region: "eu-west-3" }, app_installation: { app_id: "123456" }, credential_parts: ["key"] });
    RETURN $refused.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $refused.error.details.fields == { app_installation: ["CORE_VALIDATION_NOT_ALLOWED"], credential_parts: ["CORE_VALIDATION_NOT_ALLOWED"] };
};

-- test: connexion GitHub créée pending : application gardée en clair sans clé, installation gardée à part (address)
-- en tant que: admin
{
    LET $created = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "github_app_installation", label: "Dépôts", config: { installation_id: "42" }, app_installation: { app_id: "123456" } });
    UPSERT passe:c SET github = <string> $created.data.id;
    RETURN $created.ok AND $created.data.state = "pending" AND $created.data.app_installation == { app_id: "123456" }
        AND $created.data.address == { installation_id: "42" } AND $created.data.config == {}
        AND $created.data.scopes == [] AND $created.data.service_account IS NONE;
};

-- test: clé composée : parties saisies exactement celles du moyen (ordre libre), sinon refus
-- en tant que: membre
{
    LET $create = |$parts: any| fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "composite_key", label: "Clé", credential_parts: $parts });
    LET $missing = $create(["key"]);
    LET $unknown = $create(["key", "autre"]);
    LET $twice = $create(["key", "key"]);
    LET $absent = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "composite_key", label: "Clé" });
    LET $created = $create(["token", "key"]);
    UPSERT passe:c SET composite = <string> $created.data.id;
    RETURN $missing.error.code = "CONNECT_INVALID_PARAMETERS" AND $missing.error.details.fields.credential_parts IS NOT NONE
        AND $unknown.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $twice.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $absent.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $created.ok AND $created.data.state = "pending" AND $created.data.app_installation IS NONE;
};

-- test: signature AWS : région vérifiée par la règle du connecteur et gardée à part
-- en tant que: membre
{
    LET $create = |$config: object| fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "aws_sigv4", label: "AWS", config: $config });
    LET $absent = $create({});
    LET $bad = $create({ region: "EU WEST" });
    LET $created = $create({ region: "eu-west-3" });
    UPSERT passe:c SET aws = <string> $created.data.id;
    RETURN $absent.error.code = "CONNECT_ADDRESS_LABEL_INVALID" AND $bad.error.code = "CONNECT_ADDRESS_LABEL_INVALID"
        AND $created.ok AND $created.data.address == { region: "eu-west-3" };
};

-- test: application GitHub fixée : la modification d'une connexion ne la change pas
-- en tant que: admin
{
    LET $connection = (SELECT VALUE github FROM ONLY passe:c);
    LET $refused = fn::connect_connection_update({ connection: $connection, app_installation: { app_id: "999" } });
    LET $installation = fn::connect_connection_update({ connection: $connection, config: { installation_id: "43" } });
    LET $label = fn::connect_connection_update({ connection: $connection, label: "Dépôts (Alpha)" });
    RETURN $refused.error.code = "CONNECT_INVALID_PARAMETERS" AND $installation.error.code = "CONNECT_ADDRESS_LABEL_INVALID"
        AND $label.ok AND $label.data.app_installation == { app_id: "123456" } AND $label.data.address == { installation_id: "42" };
};

-- test: écriture directe : application GitHub sur un autre moyen refusée par la table
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:direct_cle CONTENT { tenant: auth_organization:alpha, connector: "test_auth", major: 0, auth_mode: "composite_key", owner: auth_identity:admin, label: "X", secret_path: "connect/connections/direct_cle/credentials", created_by: "auth_identity:admin", app_installation: { app_id: "123456" } };

-- test: écriture directe : identifiant d'application refusé par le Core dans la garde de la table
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:direct_github CONTENT { tenant: auth_organization:alpha, connector: "test_auth", major: 0, auth_mode: "github_app_installation", owner: auth_identity:admin, label: "X", secret_path: "connect/connections/direct_github/credentials", created_by: "auth_identity:admin", app_installation: { app_id: "pas un identifiant" } };

-- test: écriture directe : connexion GitHub sans application refusée par la table
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:direct_vide CONTENT { tenant: auth_organization:alpha, connector: "test_auth", major: 0, auth_mode: "github_app_installation", owner: auth_identity:admin, label: "X", secret_path: "connect/connections/direct_vide/credentials", created_by: "auth_identity:admin" };

-- test: écriture directe : connexion à jeton de session déjà active refusée par la table
-- en tant que: membre
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:direct_session CONTENT { tenant: auth_organization:alpha, connector: "test_auth", major: 0, auth_mode: "session", owner: auth_identity:membre, label: "X", state: "active", secret_path: "connect/connections/direct_session/credentials", created_by: "auth_identity:membre" };

-- test: écriture directe : connexion à jeton de session au chemin de secret d'une autre connexion refusée par la table
-- en tant que: membre
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:direct_session_chemin CONTENT { tenant: auth_organization:alpha, connector: "test_auth", major: 0, auth_mode: "session", owner: auth_identity:membre, label: "X", secret_path: "connect/connections/autre/credentials", created_by: "auth_identity:membre" };

-- test: écriture directe : connexion à jeton de session filtrée par les permissions de la table pour qui n'a pas le droit de créer (rien n'est écrit)
-- en tant que: lecteur
RETURN array::len(CREATE connect_connection:direct_session_lecteur CONTENT { tenant: auth_organization:alpha, connector: "test_auth", major: 0, auth_mode: "session", owner: auth_identity:lecteur, label: "X", secret_path: "connect/connections/direct_session_lecteur/credentials", created_by: "auth_identity:lecteur" }) = 0;

-- préparation: connexions activées par la session système (comme après leur essai)
{
    FOR $k IN ["github", "composite", "aws", "session", "bearer", "application"] {
        LET $activated = fn::connect_connection_activate({ connection: (SELECT * FROM ONLY passe:c)[$k] });
        IF !$activated.ok { THROW "PREPARATION_REFUSEE"; };
    };
};

-- test: préparation d'un appel : application GitHub, façon d'appliquer et valeurs des étiquettes rendues à Rust, jamais de clé
-- en tant que: admin
{
    LET $c = (SELECT * FROM ONLY passe:c);
    LET $prepare = |$connection: string| fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, operation: "test_auth@0/me_get" });
    LET $github = $prepare($c.github);
    LET $composite = $prepare($c.composite);
    LET $aws = $prepare($c.aws);
    RETURN $github.ok AND $github.data.auth_mode = "github_app_installation" AND $github.data.apply = "bearer"
        AND $github.data.app_installation == { app_id: "123456" } AND $github.data.address == { installation_id: "42" }
        AND $github.data.auth.token_url = "https://api.auth.lyxal.test/app/installations/{installation_id}/access_tokens"
        AND $composite.ok AND $composite.data.apply = "composite_key" AND $composite.data.auth.parts == ["key", "token"] AND $composite.data.app_installation IS NONE
        AND $aws.ok AND $aws.data.apply = "aws_sigv4" AND $aws.data.auth.service = "execute-api" AND $aws.data.address == { region: "eu-west-3" };
};

-- test: préparation d'un appel : jeton de session appliqué en bearer, appel de connexion et configuration rendus à Rust ; gabarit du jeton fixe rendu ; jamais de valeur saisie
-- en tant que: membre
{
    LET $c = (SELECT * FROM ONLY passe:c);
    LET $prepare = |$connection: string| fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, operation: "test_auth@0/me_get" });
    LET $ses = $prepare($c.session);
    LET $bearer = $prepare($c.bearer);
    RETURN $ses.ok AND $ses.data.auth_mode = "session" AND $ses.data.apply = "bearer"
        AND $ses.data.auth.parts == ["public_key", "secret_key"]
        AND $ses.data.auth.login.url = "https://api.auth.lyxal.test/v1/login" AND $ses.data.auth.login.ttl_seconds = 1200
        AND $ses.data.config == { account: "compte-1" } AND $ses.data.address == {}
        AND $ses.data.secret_path = "connect/connections/" + string::split($c.session, ":")[1] + "/credentials"
        AND $bearer.ok AND $bearer.data.apply = "bearer" AND $bearer.data.auth.token_template = "Lyxal-Auth {token}";
};

-- test: préparation d'un appel : parties et en-têtes joints au jeton rendus à Rust avec le chemin des parties ; jamais de valeur saisie
-- en tant que: membre
{
    LET $c = (SELECT * FROM ONLY passe:c);
    LET $prepare = |$connection: string| fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, operation: "test_auth@0/me_get" });
    LET $application = $prepare($c.application);
    LET $ses = $prepare($c.session);
    RETURN $application.ok AND $application.data.auth_mode = "oauth2_client_credentials" AND $application.data.apply = "bearer"
        AND $application.data.auth.parts == ["login", "password"]
        AND $application.data.auth.headers == [{ name: "x-account", template: "{login}:{password}", encoding: "base64" }]
        AND $application.data.secret_path = "connect/connections/" + string::split($c.application, ":")[1] + "/credentials"
        AND $ses.ok AND $ses.data.auth.headers == [{ name: "x-client-id", template: "{public_key}" }];
};

-- test: moyen rendu à l'hôte pour la déconnexion d'une connexion à jeton de session ; moyen inconnu refusé par le Core
{
    LET $c = (SELECT * FROM ONLY passe:c);
    LET $mode = fn::connect_definition_auth({ connector: "test_auth", major: 0, kind: "session", connection: $c.session });
    LET $unknown = fn::connect_definition_auth({ connector: "test_auth", major: 0, kind: "composite_key" });
    RETURN $mode.ok AND $mode.data.destination = "declared" AND $mode.data.auth.kind = "session"
        AND $mode.data.auth.logout == { method: "DELETE", url: "https://api.auth.lyxal.test/v1/token" }
        AND $mode.data.address == {} AND $mode.data.hosts.exact == ["api.auth.lyxal.test"]
        AND $unknown.error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: moyen signé déclaré : schéma, identifiant de la clé, empreinte et en-tête de l'identifiant de requête ; moyens et chemin de la clé lus par les fonctions internes
{
    LET $data = (fn::connect_definition_current("test_auth", 0)).data;
    LET $code = array::find($data.auth, |$a| $a.kind = "oauth2_code");
    RETURN $code.request_signature == { scheme: "http_signature_rsa_sha256", key_id: "app.client_id", digest: "sha-256", request_id_header: "x-request-id" }
        AND array::len(fn::connect_app_methods("test_auth")) = array::len($data.auth)
        AND fn::connect_app_methods("inconnu") IS NONE AND fn::connect_app_methods(12) IS NONE
        AND fn::connect_app_signing_path("test_auth", "abc") = "connect/apps/abc/signing_key"
        AND fn::connect_app_signing_path("inconnu", "abc") IS NONE;
};

-- test: publication : signature des requêtes réservée aux moyens OAuth d'une application, à hôtes déclarés ; schéma, identifiant de clé et empreinte de listes fermées, en-tête en minuscules, clé inconnue refusée par le Core
{
    LET $pkg = fn::test_connector_test_auth();
    LET $schemes = (SELECT * OMIT id FROM ONLY passe:schemes);
    LET $check = |$data: object| fn::connect_definition_check({ data: $data, connector: "test_auth", version: "0.1.0", major: 0, operations: $pkg.profiles, schemes: $schemes });
    LET $with = |$entry: object| $check(object::extend($pkg.header, { auth: [$entry] }));
    LET $signed = array::find($pkg.header.auth, |$a| $a.kind = "oauth2_code");
    LET $change = |$c: object| $with(object::extend($signed, { request_signature: object::extend($signed.request_signature, $c) }));
    LET $declared = $with($signed);
    LET $application = $with({ kind: "oauth2_client_credentials", apply: "bearer", token_url: "https://api.auth.lyxal.test/oauth/token", request_signature: $signed.request_signature });
    LET $bearer = $with({ kind: "bearer", apply: "bearer", request_signature: $signed.request_signature });
    LET $key = $with({ kind: "api_key_header", apply: "api_key_header", header: "x-api-key", request_signature: $signed.request_signature });
    LET $chosen = $check(object::extend($pkg.header, { destination: "user_chosen", hosts: { exact: [], suffixes: [] }, base_url: NONE, address_labels: {}, auth: [{ kind: "oauth2_code", apply: "bearer", request_signature: $signed.request_signature }] }));
    LET $unknown_scheme = fn::connect_definition_check({ data: object::extend($pkg.header, { auth: [$signed] }), connector: "test_auth", version: "0.1.0", major: 0, operations: $pkg.profiles, schemes: object::extend($schemes, { signature: ["autre_schema"] }) });
    LET $scheme = $change({ scheme: "http_signature_hmac" });
    LET $key_id = $change({ key_id: "config.key" });
    LET $digest = $change({ digest: "sha-512" });
    LET $name = $change({ request_id_header: "X-Request-ID" });
    LET $extra = $change({ headers: ["host"] });
    LET $bare = $with(object::extend($signed, { request_signature: { scheme: "http_signature_rsa_sha256", key_id: "app.client_id", digest: "sha-256" } }));
    LET $missing = $with(object::extend($signed, { request_signature: { scheme: "http_signature_rsa_sha256" } }));
    RETURN $declared.valid AND $application.valid AND $bare.valid
        AND $bearer.by_field["auth[0]"] == ["CONNECT_AUTH_MODE_UNSUPPORTED"]
        AND $key.by_field["auth[0]"] == ["CONNECT_AUTH_MODE_UNSUPPORTED"]
        AND "CONNECT_AUTH_MODE_UNSUPPORTED" IN $chosen.by_field["auth[0]"]
        AND !$unknown_scheme.valid AND !$scheme.valid AND !$key_id.valid AND !$digest.valid
        AND !$name.valid AND !$extra.valid AND !$missing.valid;
};

-- préparation: session du gestionnaire des applications
{
    CREATE auth_identity:gestionnaire CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "gestionnaire@lyxal.test" } };
    RELATE auth_identity:gestionnaire->auth_member_of->auth_organization:alpha;
    CREATE auth_session:gestionnaire CONTENT { identity: auth_identity:gestionnaire, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
};

-- test: application d'un connecteur qui signe ses requêtes : chemin de sa clé de signature rendu à la création, clé pas encore rangée ; jamais de clé
-- en tant que: gestionnaire
{
    LET $app = fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "test_auth", label: "Signée", client_id: "lyxal-signe" });
    UPSERT passe:s SET app = <string> $app.data.id;
    LET $got = fn::connect_app_get({ app: <string> $app.data.id });
    RETURN $app.ok AND $app.data.signing_key_path = "connect/apps/" + <string> record::id($app.data.id) + "/signing_key"
        AND $app.data.signing_key_configured = false
        AND $got.data.signing_key_path = $app.data.signing_key_path AND $got.data.signing_key_configured = false;
};

-- test: clé de signature notée rangée hors session système : refusée
-- en tant que: gestionnaire
RETURN fn::connect_app_signing_key_stored({ app: (SELECT VALUE app FROM ONLY passe:s) }).error.code = "CONNECT_PERMISSION_DENIED"
    AND fn::connect_app_signing_key_destroy({ app: (SELECT VALUE app FROM ONLY passe:s) }).error.code = "CONNECT_PERMISSION_DENIED";

-- test: état de la clé de signature changé directement hors session système : refusé par la garde
-- en tant que: gestionnaire
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE app FROM ONLY passe:s) SET signing_key_configured = true;

-- test: application créée directement au chemin de la clé de signature d'une autre, refusée
-- en tant que: gestionnaire
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_app:voleuse CONTENT {
    tenant: auth_organization:alpha, connector: "test_auth", label: "Voleuse", client_id: "x",
    secret_path: "connect/apps/voleuse/client_secret",
    signing_key_path: (SELECT VALUE signing_key_path FROM ONLY <record> (SELECT VALUE app FROM ONLY passe:s)),
    state: "active", created_by: "auth_identity:gestionnaire"
};

-- test: application créée directement avec une clé déjà dite rangée, refusée
-- en tant que: gestionnaire
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_app:menteuse CONTENT {
    tenant: auth_organization:alpha, connector: "test_auth", label: "Menteuse", client_id: "x",
    secret_path: "connect/apps/menteuse/client_secret", signing_key_path: "connect/apps/menteuse/signing_key",
    signing_key_configured: true, state: "active", created_by: "auth_identity:gestionnaire"
};

-- test: session système : clé notée rangée (fiche du coffre-fort créée par l'hôte) ; application sans signature refusée ; application inconnue
{
    LET $app = (SELECT VALUE app FROM ONLY passe:s);
    LET $row = (SELECT * FROM ONLY type::record($app));
    LET $fiche = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: $row.signing_key_path, kind: "signing_key", consumers: ["lyxal_connect"], visibility: "restricted" });
    LET $stored = fn::connect_app_signing_key_stored({ app: $app });
    CREATE connect_app:sans_signature CONTENT { tenant: auth_organization:alpha, connector: "autre", label: "Sans signature", client_id: "x", secret_path: "connect/apps/sans_signature/client_secret", created_by: "system" };
    LET $unsigned = fn::connect_app_signing_key_stored({ app: "connect_app:sans_signature" });
    LET $unsigned_destroy = fn::connect_app_signing_key_destroy({ app: "connect_app:sans_signature" });
    LET $unknown = fn::connect_app_signing_key_stored({ app: "connect_app:inconnue" });
    LET $invalid = fn::connect_app_signing_key_destroy({ app: 12 });
    RETURN $fiche.ok AND $stored.ok AND $stored.data.signing_key_configured = true
        AND !string::contains(<string> $stored.data, "PRIVATE")
        AND $unsigned.error.code = "CONNECT_INVALID_PARAMETERS" AND $unsigned_destroy.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $unknown.error.code = "CONNECT_APP_NOT_FOUND" AND $invalid.error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: application dont la clé de signature est rangée : suppression directe refusée (l'hôte détruit d'abord la clé)
-- en tant que: gestionnaire
RETURN fn::connect_app_delete({ app: (SELECT VALUE app FROM ONLY passe:s) }).error.code = "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_app_get({ app: (SELECT VALUE app FROM ONLY passe:s) }).data.signing_key_configured = true;

-- test: session système : clé gardée tant qu'une connexion non supprimée se sert de l'application, puis détruite dans le coffre-fort ; destruction rejouable
{
    LET $app = (SELECT VALUE app FROM ONLY passe:s);
    LET $row = (SELECT * FROM ONLY type::record($app));
    CREATE connect_connection:signee CONTENT { tenant: auth_organization:alpha, connector: "test_auth", major: 0, auth_mode: "oauth2_code", app: $row.id, owner: auth_identity:membre, label: "Signée", secret_path: "connect/connections/signee/credentials", state: "active", created_by: "system" };
    LET $served = fn::connect_app_signing_key_destroy({ app: $app });
    LET $kept = fn::secrets_secret_get({ tenant: "auth_organization:alpha", path: $row.signing_key_path });
    UPDATE connect_connection:signee SET state = "deleted";
    LET $destroyed = fn::connect_app_signing_key_destroy({ app: $app });
    LET $gone = fn::secrets_secret_get({ tenant: "auth_organization:alpha", path: $row.signing_key_path });
    LET $again = fn::connect_app_signing_key_destroy({ app: $app });
    RETURN $served.error.code = "CONNECT_APP_IN_USE" AND $kept.ok
        AND $destroyed.ok AND $destroyed.data.signing_key_configured = false
        AND $gone.error.code = "SECRETS_SECRET_NOT_FOUND"
        AND $again.ok;
};

-- test: secret client : destruction réservée à la session système
-- en tant que: gestionnaire
RETURN fn::connect_app_secret_destroy({ app: (SELECT VALUE app FROM ONLY passe:s) }).error.code = "CONNECT_PERMISSION_DENIED";

-- test: session système : secret client gardé tant qu'une connexion non supprimée se sert de l'application, puis détruit dans le coffre-fort ; rejouable ; fiche d'un autre consommateur jamais détruite ; application propre, inconnue ou mal désignée refusées
{
    LET $app = (SELECT VALUE app FROM ONLY passe:s);
    LET $row = (SELECT * FROM ONLY type::record($app));
    LET $fiche = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: $row.secret_path, kind: "oauth_client", consumers: ["lyxal_connect"], visibility: "restricted" });
    -- Fermée par la destruction de sa clé de signature : rouverte pour servir une connexion
    LET $was_closed = $row.state = "disabled";
    LET $reopened = fn::connect_app_update({ app: $app, state: "active" });
    CREATE connect_connection:servie CONTENT { tenant: auth_organization:alpha, connector: "test_auth", major: 0, auth_mode: "oauth2_code", app: $row.id, owner: auth_identity:membre, label: "Servie", secret_path: "connect/connections/servie/credentials", state: "active", created_by: "system" };
    LET $served = fn::connect_app_secret_destroy({ app: $app });
    LET $kept = fn::secrets_secret_get({ tenant: "auth_organization:alpha", path: $row.secret_path });
    UPDATE connect_connection:servie SET state = "deleted";
    LET $destroyed = fn::connect_app_secret_destroy({ app: $app });
    LET $gone = fn::secrets_secret_get({ tenant: "auth_organization:alpha", path: $row.secret_path });
    LET $again = fn::connect_app_secret_destroy({ app: $app });
    -- Fiche partagée avec un autre module au chemin du secret client d'une application : laissée
    LET $shared = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: "connect/apps/sans_signature/client_secret", kind: "oauth_client", consumers: ["lyxal_connect", "lyxal_notification"], visibility: "restricted" });
    LET $foreign = fn::connect_app_secret_destroy({ app: "connect_app:sans_signature" });
    LET $foreign_kept = fn::secrets_secret_get({ tenant: "auth_organization:alpha", path: "connect/apps/sans_signature/client_secret" });
    CREATE connect_app:propre CONTENT { tenant: auth_organization:alpha, connector: "autre", label: "Propre", client_id: "x", dedicated: true, secret_path: "connect/apps/propre/client_secret", created_by: "system" };
    LET $dedicated = fn::connect_app_secret_destroy({ app: "connect_app:propre" });
    DELETE connect_app:propre;
    RETURN $fiche.ok AND $was_closed AND $reopened.data.state = "active" AND $served.error.code = "CONNECT_APP_IN_USE" AND $kept.ok
        AND $destroyed.ok AND $destroyed.data.destroyed = true AND (SELECT VALUE state FROM ONLY type::record($app)) = "disabled"
        AND $gone.error.code = "SECRETS_SECRET_NOT_FOUND"
        AND $again.ok AND $again.data.destroyed = false
        AND $shared.ok AND $foreign.ok AND $foreign.data.destroyed = false AND $foreign_kept.ok
        AND $dedicated.error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_app_secret_destroy({ app: "connect_app:inconnue" }).error.code = "CONNECT_APP_NOT_FOUND"
        AND fn::connect_app_secret_destroy({ app: 12 }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: clé et secret client détruits : l'application se supprime, aucun chemin de secret rendu
-- en tant que: gestionnaire
{
    LET $app = (SELECT VALUE app FROM ONLY passe:s);
    LET $deleted = fn::connect_app_delete({ app: $app });
    RETURN $deleted.ok AND $deleted.data.secret_path IS NONE AND !record::exists(type::record($app));
};

-- test: fermeture avant destruction : application servie laissée active ; libre, fermée (disabled) dans l'écriture du contrôle, une seule fois journalisée ; fermeture réservée à la session système
{
    LET $app = <record> (SELECT * FROM ONLY passe:c).app;
    LET $row = (SELECT * FROM ONLY $app);
    LET $served = fn::connect_app_secret_destroy({ app: <string> $app });
    LET $still = (SELECT VALUE state FROM ONLY $app);
    UPDATE connect_connection SET state = "deleted" WHERE app = $app;
    LET $closed = fn::connect_app_secret_destroy({ app: <string> $app });
    LET $again = fn::connect_app_secret_destroy({ app: <string> $app });
    LET $direct = fn::connect_app_close($row);
    RETURN $served.error.code = "CONNECT_APP_IN_USE" AND $still = "active"
        AND $closed.ok AND $again.ok AND $direct == { closed: true, code: NONE }
        AND (SELECT VALUE state FROM ONLY $app) = "disabled"
        AND count(SELECT id FROM connect_audit WHERE event.action = "app.disabled" AND event.target = <string> $app) = 1
        AND count(SELECT id FROM connect_audit WHERE event.action = "app.updated" AND event.target = <string> $app) = 0;
};

-- test: fermeture d'une application hors session système : refusée
-- en tant que: gestionnaire
RETURN fn::connect_app_close((SELECT * FROM ONLY <record> (SELECT * FROM ONLY passe:c).app)) == { closed: false, code: "CONNECT_PERMISSION_DENIED" };

-- test: application fermée : plus aucune connexion d'application créée sur elle
-- en tant que: membre
RETURN fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "oauth2_client_credentials", label: "Trop tard", app: (SELECT * FROM ONLY passe:c).app, credential_parts: ["password", "login"] }).error.code = "CONNECT_APP_DISABLED";

-- test: connexion écrite directement sur une application fermée : refusée par la garde
-- attendu-erreur: CONNECT_APP_DISABLED
CREATE connect_connection:tardive CONTENT { tenant: auth_organization:alpha, connector: "test_auth", major: 0, auth_mode: "oauth2_code", app: <record> (SELECT * FROM ONLY passe:c).app, owner: auth_identity:membre, label: "Tardive", secret_path: "connect/connections/tardive/credentials", state: "active", created_by: "system" };

-- test: connexion existante rattachée directement à une application fermée : refusée par la garde
-- attendu-erreur: CONNECT_APP_DISABLED
{
    CREATE connect_connection:deplacee CONTENT { tenant: auth_organization:alpha, connector: "test_auth", major: 0, auth_mode: "bearer", owner: auth_identity:membre, label: "Déplacée", secret_path: "connect/connections/deplacee/credentials", state: "active", created_by: "system" };
    UPDATE connect_connection:deplacee SET app = <record> (SELECT * FROM ONLY passe:c).app;
};

-- test: aucune connexion rattachée à l'application fermée ; rouverte par son gestionnaire, elle sert de nouveau
{
    LET $app = <record> (SELECT * FROM ONLY passe:c).app;
    LET $none = count(SELECT id FROM connect_connection WHERE app = $app AND state != "deleted");
    LET $reopened = fn::connect_app_update({ app: <string> $app, state: "active" });
    LET $created = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "oauth2_client_credentials", label: "Rouverte", app: <string> $app, credential_parts: ["password", "login"] });
    RETURN $none = 0 AND !record::exists(connect_connection:tardive) AND $reopened.data.state = "active" AND $created.ok
        AND fn::connect_app_secret_destroy({ app: <string> $app }).error.code = "CONNECT_APP_IN_USE"
        AND (SELECT VALUE state FROM ONLY $app) = "active";
};
