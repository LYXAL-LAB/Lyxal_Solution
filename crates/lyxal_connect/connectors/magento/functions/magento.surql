-- ============================================================================
-- CONNECTEUR : magento, fonctions propres (cas particulier)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Opérations déclarées : services/*.json (générées, generate.toml). Ici, record_list : fiches d'une
-- ressource d'une liste fermée, par les critères de recherche de Magento
-- (searchCriteria[filter_groups][…]), que le format déclaré n'écrit pas depuis une liste de filtres.
-- Fin de liste d'après total_count : une page après la dernière est rendue par Magento comme la
-- dernière, une seconde fois ; attendre une page vide ne finirait jamais.
--
-- Documentation du fournisseur :
-- https://developer.adobe.com/commerce/webapi/rest/use-rest/performing-searches.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_magento_v0_record_list_request($p: object) -> object {
    -- Chemin et champ identifiant de chaque ressource
    LET $resource = {
        attribute_sets: { path: ["products", "attribute-sets", "sets", "list"], id: "attribute_set_id" },
        attributes: { path: ["products", "attributes"], id: "attribute_id" },
        cart_price_rules: { path: ["salesRules", "search"], id: "rule_id" },
        categories: { path: ["categories", "list"], id: "entity_id" },
        cms_blocks: { path: ["cmsBlock", "search"], id: "block_id" },
        cms_pages: { path: ["cmsPage", "search"], id: "page_id" },
        coupons: { path: ["coupons", "search"], id: "coupon_id" },
        credit_memos: { path: ["creditmemos"], id: "entity_id" },
        customer_groups: { path: ["customerGroups", "search"], id: "id" },
        customers: { path: ["customers", "search"], id: "entity_id" },
        invoices: { path: ["invoices"], id: "entity_id" },
        orders: { path: ["orders"], id: "entity_id" },
        products: { path: ["products"], id: "entity_id" },
        shipments: { path: ["shipments"], id: "entity_id" },
        source_items: { path: ["inventory", "source-items"], id: "source_item_id" },
        sources: { path: ["inventory", "sources"], id: "source_code" },
        stocks: { path: ["inventory", "stocks"], id: "stock_id" }
    }[$p.input.resource];
    LET $filters = $p.input.filters ?? [];
    -- Champ demandé ou cherché qui porte un secret (mot de passe, jeton, code de protection, carte)
    LET $clean = !array::any(array::concat($p.input.fields ?? [], $filters.field), |$name| fn::validation_regex($name, "pass|token|secret|hash|confirmation|protect_code|^cc_|_enc$|additional_|gift_cards$|created_codes").valid);
    -- Un groupe par filtre : tous doivent être vrais
    LET $groups = array::flatten(array::map($filters, |$filter, $i| {
        LET $prefix = string::concat("searchCriteria[filter_groups][", $i, "][filters][0]");
        RETURN [[string::concat($prefix, "[field]"), $filter.field], [string::concat($prefix, "[value]"), $filter.value], [string::concat($prefix, "[condition_type]"), $filter.condition ?? "eq"]];
    }));
    LET $fields = IF $p.input.fields IS NONE { [] } ELSE { [["fields", string::concat("items[", array::join($p.input.fields, ","), "],total_count")]] };
    RETURN {
        method: "GET",
        -- Champ refusé : segment absent, requête refusée par Rust (CONNECT_REQUEST_INVALID)
        path: IF $clean { array::concat(["V1"], $resource.path) } ELSE { ["V1", NONE] },
        query: object::from_entries(array::concat($groups, $fields, [
            -- Tri sur l'identifiant : sans ordre, deux pages peuvent rendre la même fiche
            ["searchCriteria[sortOrders][0][field]", $resource.id],
            ["searchCriteria[sortOrders][0][direction]", $p.input.direction],
            ["searchCriteria[pageSize]", <string> $p.input.page_size],
            ["searchCriteria[currentPage]", <string> ($p.page.page ?? $p.input.page ?? 1)]
        ])),
        auth: "bearer"
    };
} COMMENT "Magento, liste d'une ressource : construit la requête (filtres, champs, tri sur l'identifiant, page depuis 1) ; un champ qui porte un secret est refusé (rien n'est envoyé)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_magento_v0_record_list_response($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, { status: $status }); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: $status }); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status }); };
    IF $status != 200 { RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status }); };
    LET $total = $p.response.body.total_count;
    -- Aucune fiche : items peut être rendu null
    LET $items = IF $total = 0 { $p.response.body.items ?? [] } ELSE { $p.response.body.items };
    IF !type::is_array($items) OR !type::is_int($total) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $page = $p.page.page ?? $p.input.page ?? 1;
    -- Page après la dernière demandée par l'appelant : Magento rend la dernière, déjà lue
    LET $previous = ($page - 1) * $p.input.page_size;
    LET $output = { records: IF $previous >= $total { [] } ELSE { $items }, total: $total };
    IF array::len($items) = 0 OR $previous + $p.input.page_size >= $total { RETURN fn::result_ok({ output: $output }); };
    RETURN fn::result_ok({ output: $output, next: { page: $page + 1 } });
} COMMENT "Magento, liste d'une ressource : lit la réponse (fiches et nombre total ; page suivante tant que le total n'est pas atteint ; page après la dernière rendue vide)" PERMISSIONS FULL;
