-- lyxal-test: assertions
-- Connecteur ovhcloud (lot C7 quater, hébergeurs) : connecteur entièrement déclaré (aucune
-- fonction propre) ; API v1 d'OVHcloud (point d'accès Europe), compte de service OAuth 2.0
-- client_credentials (portée all), aucune signature propre des requêtes, listes rendues
-- entières, erreurs lues dans le statut HTTP.
-- connecteurs: ovhcloud
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai, services, opérations, secrets et achats écartés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_ovhcloud();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "ovhcloud" AND $pkg.header.base_url = "https://eu.api.ovh.com/v1"
        AND $pkg.header.hosts == { exact: ["eu.api.ovh.com", "www.ovh.com"], suffixes: [] }
        AND $pkg.header.categories == ["hosting"]
        AND $pkg.header.auth == [{ kind: "oauth2_client_credentials", apply: "bearer", token_url: "https://www.ovh.com/auth/oauth2/token", client_auth: "client_secret_post", default_scopes: ["all"] }]
        AND $pkg.header.test.operation = "me_get" AND $pkg.header.whoami IS NONE
        AND $pkg.header.triggers IS NONE
        AND array::sort($pkg.header.services.id) == ["account", "dns", "domains", "vps"]
        AND array::len($pkg.operations) = 165
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 91
        AND $pkg.operations.id CONTAINSALL ["me_get", "domain_list", "domain_get", "zone_list", "zone_record_list", "zone_record_create", "zone_refresh", "vps_list", "vps_get", "vps_reboot"]
        -- API me : GET /me seul
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path[0] = "me")) = 1
        -- Code de transfert, mots de passe DynHost, jetons de résiliation, console et
        -- téléchargement d'instantané, commande de domaine : absents
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path CONTAINSANY ["authInfo", "changePassword", "confirmTermination", "getConsoleUrl", "openConsoleAccess", "download", "password", "setPassword"])) = 0
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path[0] = "domain" AND $o.http.path[1] = "order")) = 0
        AND !($pkg.operations.id CONTAINSANY ["zone_dynhost_login_create", "domain_smd_get", "domain_smd_create"])
        AND array::all($pkg.operations, |$o| $o.errors == { style: "http_status" })
        AND array::all($pkg.operations, |$o| $o.pagination IS NONE)
        AND ($op("zone_record_list")).http.query == { fieldType: "input.field_type", subDomain: "input.sub_domain" };
};

-- test: opérations déclarées : enregistrements DNS, redémarrage d'un VPS, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_ovhcloud().operations, |$o| $o.id = $id);
    LET $list = $op("zone_record_list");
    LET $entries = { zone_name: "exemple.test", field_type: "A", sub_domain: "www" };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $ids = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: [5001, 5002] }, input: $entries, language: "fr" });
    LET $create = $op("zone_record_create");
    LET $record = { zone_name: "exemple.test", field_type: "A", sub_domain: "www", target: "192.0.2.10", ttl: 3600 };
    LET $post = fn::connect_declared_request($create, { input: $record, config: {}, account: {}, language: "fr" });
    LET $reboot = fn::connect_declared_request($op("vps_reboot"), { input: { service_name: "vps-exemple.vps.ovh.net" }, config: {}, account: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($list, { response: { status: 429, headers: {}, body: {} }, input: $entries, language: "fr" });
    LET $expired = fn::connect_declared_response($list, { response: { status: 401, headers: {}, body: { class: "Client::Unauthorized", message: "refusé" } }, input: $entries, language: "fr" });
    LET $missing = fn::connect_declared_response($list, { response: { status: 404, headers: {}, body: { class: "Client::NotFound", message: "absent" } }, input: $entries, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["domain", "zone", "exemple.test", "record"]
        AND $request.query == { fieldType: "A", subDomain: "www" }
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ field_type: "A" }, $list.input).valid
        AND !fn::connect_input_check({ zone_name: "exemple.test", field_type: "INCONNU" }, $list.input).valid
        AND $ids.ok AND $ids.data.output == [5001, 5002]
        AND $post.method = "POST" AND $post.path == ["domain", "zone", "exemple.test", "record"]
        AND $post.body.json == { fieldType: "A", subDomain: "www", target: "192.0.2.10", ttl: 3600 }
        AND !fn::connect_input_check({ zone_name: "exemple.test", field_type: "A" }, $create.input).valid
        AND $reboot.method = "POST" AND $reboot.path == ["vps", "vps-exemple.vps.ovh.net", "reboot"]
        AND !$limited.ok AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND !$expired.ok AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND !$missing.ok AND $missing.error.code = "CONNECT_REMOTE_REJECTED";
};
