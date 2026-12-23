-- lyxal-test: assertions
-- Connecteur infomaniak (lot C7 quater, hébergeurs) : connecteur entièrement déclaré (aucune
-- fonction propre) ; API d'Infomaniak, jeton d'API en Bearer, listes par pages page / per_page,
-- erreurs lues dans /error/code.
-- connecteurs: infomaniak
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, débit, essai, services, opérations, secrets et achats écartés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_infomaniak();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "infomaniak" AND $pkg.header.base_url = "https://api.infomaniak.com"
        AND $pkg.header.hosts == { exact: ["api.infomaniak.com"], suffixes: [] }
        AND $pkg.header.categories == ["hosting"]
        AND $pkg.header.auth == [{ kind: "bearer", apply: "bearer" }]
        AND $pkg.header.rate_limit == { per_second: 1 }
        AND $pkg.header.test.operation = "profile_get" AND $pkg.header.whoami IS NONE
        AND $pkg.header.triggers IS NONE
        AND array::sort($pkg.header.services.id) == ["account", "dns", "domains", "mail", "public_cloud", "reference", "swiss_backup", "web_hosting"]
        AND array::len($pkg.operations) = 225
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 121
        AND $pkg.operations.id CONTAINSALL ["profile_get", "account_list", "domain_list", "zone_get", "zone_record_list", "zone_record_create", "mailbox_list", "mailbox_create", "redirection_create", "cloud_list", "kubernetes_get", "swiss_backup_list"]
        -- Mots de passe (application, boîte, base, utilisateur OpenStack), kubeconfig,
        -- identifiants S3, configuration rclone : absents
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path CONTAINSANY ["passwords", "update_password", "request_password", "reset_password", "kube_config", "credentials", "openrc", "authentication", "rclone"] AND $o.http.method != "DELETE")) = 0
        -- Achat et transfert de nom de domaine : absents
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path CONTAINSANY ["create", "transfer"])) = 0
        AND !($pkg.operations.id CONTAINSANY ["profile_update", "cloud_user_create", "database_create", "web_hosting_site_list"])
        AND array::all($pkg.operations, |$o| $o.errors == { style: "json_pointer", code: "/error/code" })
        -- POST qui ne font que lire
        AND ($op("domain_check")).http.method = "POST" AND ($op("domain_check")).effect = "read"
        AND ($op("account_product_assignment_search")).effect = "read"
        AND ($op("mailbox_list")).pagination == { style: "page_number", param: "page", size: "input.per_page" }
        AND ($op("mailbox_list")).output == { pointer: "/data", key: "mailboxes" }
        -- limit, skip, order_for et return : non repris
        AND array::len(array::filter($pkg.operations, |$o| object::keys($o.input.fields) CONTAINSANY ["limit", "skip", "order_for", "return"])) = 0;
};

-- test: opérations déclarées : boîtes, enregistrement DNS, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_infomaniak().operations, |$o| $o.id = $id);
    LET $list = $op("mailbox_list");
    LET $entries = { mail_hosting_id: 4242, search: "contact", per_page: 50 };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { result: "success", data: [{ mailbox_name: "contact", mailbox: "contact@exemple.test" }], total: 1, page: 1, pages: 1, items_per_page: 50 } }, input: $entries, language: "fr" });
    LET $create = $op("zone_record_create");
    LET $record = { zone: "exemple.test", source: "www", type: "A", target: "192.0.2.10", ttl: 3600 };
    LET $post = fn::connect_declared_request($create, { input: $record, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($create, { response: { status: 422, headers: {}, body: { result: "error", error: { code: "validation_failed", description: "refusé" } } }, input: $record, language: "fr" });
    LET $limited = fn::connect_declared_response($list, { response: { status: 429, headers: {}, body: {} }, input: $entries, language: "fr" });
    LET $expired = fn::connect_declared_response($list, { response: { status: 401, headers: {}, body: { result: "error", error: { code: "not_authorized" } } }, input: $entries, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["1", "mail_hostings", "4242", "mailboxes"]
        AND $request.query.search = "contact" AND $request.query.per_page = "50"
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ mail_hosting_id: 4242, per_page: 0 }, $list.input).valid
        AND !fn::connect_input_check({ mail_hosting_id: 4242, limit: 10 }, $list.input).valid
        AND $page.ok AND $page.data.output == { mailboxes: [{ mailbox_name: "contact", mailbox: "contact@exemple.test" }] }
        AND $post.method = "POST" AND $post.path == ["2", "zones", "exemple.test", "records"]
        AND $post.body.json == { source: "www", type: "A", target: "192.0.2.10", ttl: 3600 }
        AND fn::connect_input_check($record, $create.input).valid
        -- Nom d'enregistrement : motif sans anticipation ; durée de vie bornée
        AND fn::connect_input_check({ zone: "exemple.test", source: ".", type: "A", target: "192.0.2.10", ttl: 3600 }, $create.input).valid
        AND !fn::connect_input_check({ zone: "exemple.test", source: "www exemple", type: "A", target: "192.0.2.10", ttl: 3600 }, $create.input).valid
        AND !fn::connect_input_check({ zone: "exemple.test", source: "www", type: "A", target: "192.0.2.10", ttl: 10 }, $create.input).valid
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "validation_failed"
        AND !$limited.ok AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND !$expired.ok AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED";
};
