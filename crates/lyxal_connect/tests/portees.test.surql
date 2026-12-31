-- lyxal-test: assertions
-- Portées OAuth d'un connecteur aux portées fines et larges (Zendesk, lot C10 a) : la portée large
-- « write », qu'aucune opération n'exige, n'est pas offerte ; une écriture exige sa portée fine,
-- et une portée large accordée ne la remplace pas.
-- connecteurs: zendesk
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use", "connect.connection.manage"] }

-- préparation: organisation, identités, sessions ; application et connecteur zendesk enregistrés (release)
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    FOR $n IN ["admin"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    RELATE (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:admin LIMIT 1)->auth_has_role->auth_role:organization_admin;
    LET $schemes = { auth: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "composite_key", "aws_sigv4"], verification: ["hmac", "ed25519", "rsa_sha256", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"] };
    -- Paquet enregistré puis installé (comme PackageRegistry et DefinitionInstaller)
    LET $install = |$pkg: object| {
        LET $package = fn::connect_package_register({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, header: $pkg.header, operations: $pkg.summaries, bundle: "liasse", origin: "release" });
        LET $begin = fn::connect_definition_publish_begin({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, origin: "release" });
        LET $operations = [fn::connect_operations_register({ token: $begin.data.token, connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, operations: $pkg.operations }).ok];
        RETURN $package.ok AND array::all($operations) AND fn::connect_definition_register({ token: $begin.data.token, connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, bundle: "liasse", functions: $pkg.functions, data: $pkg.header, operations: $pkg.profiles, schemes: $schemes }).ok;
    };
    LET $zendesk = $install(fn::test_connector_zendesk());
    LET $app = fn::connect_app_create({ connector: "zendesk", label: "Lyxal", client_id: "lyxal-zendesk" });
    IF !$zendesk OR !$app.ok { THROW "PREPARATION_REFUSEE"; };
};

-- test: ouverture d'un parcours : « write » refusée, portée fine acceptée, « users:read » ajoutée par défaut
-- en tant que: admin
{
    LET $begin = |$scopes: array, $mark: string| fn::connect_oauth_begin({
        tenant: "auth_organization:alpha", connector: "zendesk", config: { subdomain: "exemple" }, scopes: $scopes,
        state_hash: string::repeat($mark, 64), browser_hash: string::repeat("b", 64), code_verifier: string::repeat("v", 43)
    });
    LET $broad = $begin(["users:read", "write"], "1");
    LET $fine = $begin(["tickets:write"], "2");
    -- « read » reste demandable : cinq opérations l'exigent faute de portée fine
    LET $search = $begin(["read"], "3");
    RETURN $broad.error.code = "CONNECT_INVALID_PARAMETERS" AND $broad.error.details.fields.scopes == ["CONNECT_SCOPE_UNKNOWN"]
        AND $fine.ok AND $fine.data.authorize.scopes == ["users:read", "tickets:write"]
        AND $search.ok AND $search.data.authorize.scopes == ["users:read", "read"];
};

-- test: préparation d'une écriture : portée fine acceptée, lecture seule et portée large refusées avec la portée à demander
{
    FOR $c IN [{ key: "fine", scopes: ["users:read", "tickets:write"] }, { key: "lecture", scopes: ["users:read", "tickets:read"] }, { key: "large", scopes: ["users:read", "read"] }] {
        CREATE type::record("connect_connection", $c.key) CONTENT { tenant: auth_organization:alpha, connector: "zendesk", major: 0, auth_mode: "oauth2_code", owner: auth_identity:admin, visibility: "organization", label: $c.key, address: { subdomain: "exemple" }, scopes: $c.scopes, secret_path: "connect/connections/" + $c.key + "/credentials", state: "active", created_by: "system" };
    };
    LET $ask = |$key: string, $operation: string, $input: object| fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: "connect_connection:" + $key, operation: "zendesk@0/" + $operation, input: $input, actor: "auth_identity:admin" });
    LET $new = { ticket: { subject: "Avis", comment: { body: "Bonjour" } } };
    LET $written = $ask("fine", "ticket_create", $new);
    LET $refused = $ask("lecture", "ticket_create", $new);
    LET $listed = $ask("lecture", "ticket_list", {});
    LET $wide = $ask("large", "ticket_list", {});
    RETURN $written.ok
        AND $refused.error.code = "CONNECT_SCOPE_MISSING" AND $refused.error.details.missing == ["tickets:write"]
        AND $listed.ok
        AND $wide.error.code = "CONNECT_SCOPE_MISSING" AND $wide.error.details.missing == ["tickets:read"];
};

-- test: portées en alternatives (scopes_any) : un ensemble entier suffit, sinon portées recommandées annoncées (lot F6)
{
    LET $any = [["sheets"], ["drive.file"], ["read", "export"]];
    LET $missing = |$mode: string, $scopes: any, $alternatives: any| fn::connect_scopes_missing({ auth_mode: $mode, scopes: $scopes }, ["drive.file"], $alternatives);
    RETURN $missing("oauth2_code", ["sheets"], $any) == [] AND $missing("oauth2_jwt_bearer", ["export", "read"], $any) == []
        AND $missing("oauth2_code", ["read"], $any) == ["drive.file"] AND $missing("oauth2_code", NONE, $any) == ["drive.file"]
        AND $missing("oauth2_code", ["sheets"], NONE) == ["drive.file"] AND $missing("oauth2_code", ["drive.file"], NONE) == []
        AND $missing("api_key_header", [], $any) == [];
};
