-- lyxal-test: assertions
-- Connecteur yousign : connecteur entièrement déclaré (aucune fonction propre) ; en-tête (adresse
-- paramétrée par l'environnement, production ou bac à sable ; clé d'API en Bearer ; essai par la
-- liste des espaces de travail) ; opérations déclarées : curseur after, erreur au pointeur /type,
-- abonnements de webhook exclus (secret de signature dans la réponse).
-- connecteurs: yousign
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, étiquette d'adresse, moyen, essai, opérations déclarées et exclues
-- en tant que: runner
{
    LET $pkg = fn::test_connector_yousign();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "yousign" AND $pkg.header.base_url = "https://{environment}.yousign.app/v3"
        AND $pkg.header.hosts == { exact: [], suffixes: ["yousign.app"] }
        AND $pkg.header.address_labels.environment.pipeline[0].options.allowed == ["api", "api-sandbox"]
        AND $pkg.header.auth.kind == ["bearer"]
        AND $pkg.header.test.operation = "workspace_list" AND $pkg.header.whoami IS NONE
        AND $pkg.operations.id CONTAINSALL ["signature_request_create", "signature_request_activate", "signature_request_signer_create", "signature_request_document_download", "electronic_seal_create", "verification_company_create", "webhook_delete"]
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_list", "webhook_get", "webhook_update"]
        AND ($op("signature_request_list")).pagination == { style: "page_token", param: "after", next: "/meta/next_cursor" }
        AND ($op("signature_request_list")).errors == { style: "json_pointer", code: "/type" }
        AND ($op("signature_request_activate")).effect = "write";
};

-- test: opérations déclarées : requête, page suivante, dernière page, refus avec code
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_yousign().operations, |$o| $o.id = "signature_request_list");
    LET $request = fn::connect_declared_request($list, { input: { limit: 10 }, config: {}, account: {}, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { meta: { next_cursor: "c2" }, data: [{ id: "s1" }] } }, input: {}, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { meta: { next_cursor: NULL }, data: [] } }, input: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($list, { response: { status: 400, headers: {}, body: { type: "invalid_request_error", detail: "limit" } }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["signature_requests"] AND $request.query.limit = "10"
        AND $more.data.output == { signature_requests: [{ id: "s1" }] } AND $more.data.next IS NOT NONE
        AND $last.data.next IS NONE
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "invalid_request_error";
};
