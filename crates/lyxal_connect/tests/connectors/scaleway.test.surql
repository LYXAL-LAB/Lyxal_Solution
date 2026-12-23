-- lyxal-test: assertions
-- Connecteur scaleway (lot C7 quater, hébergeurs) : connecteur entièrement déclaré (aucune
-- fonction propre) ; treize API de Scaleway réunies sous api.scaleway.com, clé d'API dans
-- l'en-tête X-Auth-Token, listes par pages page / page_size, erreurs lues dans le statut HTTP.
-- connecteurs: scaleway
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai, services, opérations, secrets et produits écartés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_scaleway();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "scaleway" AND $pkg.header.base_url = "https://api.scaleway.com"
        AND $pkg.header.hosts == { exact: ["api.scaleway.com"], suffixes: [] }
        AND $pkg.header.address_labels IS NONE
        AND $pkg.header.categories == ["hosting"]
        AND $pkg.header.auth == [{ kind: "api_key_header", apply: "api_key_header", header: "x-auth-token" }]
        AND $pkg.header.test.operation = "iam_ssh_key_list" AND $pkg.header.whoami IS NONE
        AND $pkg.header.triggers IS NONE
        AND array::sort($pkg.header.services.id) == ["billing", "block", "database", "dns", "iam", "ipam", "kubernetes", "load_balancer", "marketplace", "public_gateway", "registry", "transactional_email", "vpc"]
        AND array::len($pkg.operations) = 331
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 138
        AND $pkg.operations.id CONTAINSALL ["iam_ssh_key_list", "dns_zone_list", "dns_zone_record_list", "dns_zone_record_update", "block_volume_list", "block_volume_delete", "k8s_cluster_get", "k8s_cluster_create"]
        -- Clés d'API et jetons d'IAM, kubeconfig, clés TSIG, création d'instance de base de
        -- données et de ses utilisateurs (mots de passe) : absents
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path CONTAINSANY ["api-keys", "jwts", "kubeconfig", "tsig-key", "users-and-roles", "scim-tokens"])) = 0
        -- Instances, Elastic Metal, Serverless, Secret Manager : produits écartés
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path[0] INSIDE ["instance", "baremetal", "containers", "functions", "secret-manager", "key-manager"])) = 0
        AND array::all($pkg.operations, |$o| $o.errors == { style: "http_status" })
        AND ($op("dns_zone_record_list")).pagination == { style: "page_number", param: "page", size: "input.page_size" }
        AND ($op("dns_zone_record_list")).output == { pointer: "/records", key: "records" }
        AND ($op("block_volume_delete")).effect = "write" AND ($op("block_volume_delete")).http.method = "DELETE";
};

-- test: opérations déclarées : enregistrements DNS, cluster, suppression d'un volume, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_scaleway().operations, |$o| $o.id = $id);
    LET $list = $op("dns_zone_record_list");
    LET $entries = { dns_zone: "exemple.test", name: "www", type: "A", page_size: 50 };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { total_count: 1, records: [{ id: "enr-1", name: "www", type: "A", data: "192.0.2.10", ttl: 3600 }] } }, input: $entries, language: "fr" });
    LET $cluster = fn::connect_declared_request($op("k8s_cluster_get"), { input: { region: "fr-par", cluster_id: "grappe-1" }, config: {}, account: {}, language: "fr" });
    LET $delete = fn::connect_declared_request($op("block_volume_delete"), { input: { zone: "fr-par-1", volume_id: "volume-1" }, config: {}, account: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($list, { response: { status: 429, headers: {}, body: {} }, input: $entries, language: "fr" });
    LET $expired = fn::connect_declared_response($list, { response: { status: 401, headers: {}, body: { type: "denied_authentication", message: "refusé" } }, input: $entries, language: "fr" });
    LET $missing = fn::connect_declared_response($op("k8s_cluster_get"), { response: { status: 404, headers: {}, body: { type: "not_found" } }, input: { region: "fr-par", cluster_id: "grappe-1" }, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["domain", "v2beta1", "dns-zones", "exemple.test", "records"]
        AND $request.query.name = "www" AND $request.query.type = "A" AND $request.query.page_size = "50"
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ dns_zone: "exemple.test", name: "www", type: "INCONNU" }, $list.input).valid
        AND !fn::connect_input_check({ dns_zone: "exemple.test", name: "www", inconnu: 1 }, $list.input).valid
        AND $page.ok AND $page.data.output == { records: [{ id: "enr-1", name: "www", type: "A", data: "192.0.2.10", ttl: 3600 }] }
        AND $cluster.method = "GET" AND $cluster.path == ["k8s", "v1", "regions", "fr-par", "clusters", "grappe-1"]
        AND !fn::connect_input_check({ region: "us-east", cluster_id: "grappe-1" }, ($op("k8s_cluster_get")).input).valid
        AND $delete.method = "DELETE" AND $delete.path == ["block", "v1", "zones", "fr-par-1", "volumes", "volume-1"]
        AND !$limited.ok AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND !$expired.ok AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND !$missing.ok AND $missing.error.code = "CONNECT_REMOTE_REJECTED";
};
