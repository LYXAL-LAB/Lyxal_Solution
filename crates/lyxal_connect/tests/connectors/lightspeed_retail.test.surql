-- lyxal-test: assertions
-- Connecteur lightspeed_retail (lot P10, caisse) : opérations déclarées, « qui suis-je » et
-- interrogation des ventes modifiées en fonctions propres.
-- connecteurs: lightspeed_retail
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : ni webhook, ni règle appelant une adresse libre, ni jeton d'abonnement ; adresse de réglage d'un paiement retirée ; pages suivies jusqu'à la page vide
-- en tant que: runner
{
    LET $pkg = fn::test_connector_lightspeed_retail();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $brands = $op("brand_list");
    LET $payments = $op("payment_type_list");
    LET $stocks = $op("inventory_search");
    LET $sale = $op("sale_create");
    LET $stock_order = $op("consignment_create");
    RETURN $brands.pagination == { style: "cursor_param", param: "after", next: "/version/max", items: "/data", stop_on_empty: true }
        AND $brands.input.fields.before IS NONE
        AND "configuration_url" IN $payments.output.redact
        AND $stocks.effect = "read" AND $sale.scopes = ["sales:write"]
        -- Portée selon la sorte de mouvement : exigée par le service, offerte à l'autorisation
        AND $stock_order.scopes IS NONE
        AND !array::any($pkg.operations.id, |$id| string::contains($id, "webhook") OR string::contains($id, "remote_rule") OR string::contains($id, "billing"));
};

-- test: account_whoami : identifiant, nom et réglages de l'entreprise seulement
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_lightspeed_retail_v0_account_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    LET $good = $read(200, { data: { id: "r1", name: "Boutique", domain_prefix: "ma-boutique", currency: { code: "EUR" }, timezone: "Europe/Paris", country: "FR", loyalty: { enabled: true } } });
    LET $bare = $read(200, { data: { id: "r1", domain_prefix: "ma-boutique" } });
    RETURN $good.data.output == { account_id: "r1", account_label: "Boutique", domain_prefix: "ma-boutique", currency: "EUR", timezone: "Europe/Paris", country: "FR" }
        AND $bare.data.output.account_label = "ma-boutique"
        AND ($read(200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: sale_changes : premier passage limité à une vente ; suite depuis la version la plus haute ; boutique choisie
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| fn::connect_op_lightspeed_retail_v0_sale_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" });
    LET $first = $ask({}, NONE);
    LET $from = $ask({ cursor: "10", outlet_id: "o1" }, NONE);
    LET $next = $ask({ cursor: "10" }, { after: "12" });
    RETURN $first.path = ["search"] AND $first.query == { type: "sales", page_size: "1", deleted: "1" }
        AND $from.path = ["sales"] AND $from.query == { after: "10", page_size: "200", outlet_id: "o1" }
        AND $next.query == { after: "12", page_size: "200" };
};

-- test: sale_changes : premier passage sans rien signaler ; page suivante depuis la version lue ; curseur sur la page vide ; page qui n'avance pas refusée ; ni note ni client nommé
-- en tant que: runner
{
    LET $row = |$id: string, $version: int, $state: string| { id: $id, state: $state, note: "Camille", _metadata: { version: $version }, source: { outlet_id: "o1" }, totals: { price_incl_tax: "24.50" } };
    LET $read = |$given: object, $page: any, $rows: any| fn::connect_op_lightspeed_retail_v0_sale_changes_response({ response: { status: 200, headers: {}, body: { data: $rows } }, input: $given, page: $page, language: "fr" });
    LET $first = $read({}, NONE, [$row("a", 12, "closed")]);
    LET $none = $read({}, NONE, []);
    LET $page = $read({ cursor: "12" }, NONE, [$row("b", 13, "closed"), object::extend($row("c", 15, "voided"), { deleted_at: "2026-01-02T00:00:00Z" })]);
    LET $end = $read({ cursor: "12" }, $page.data.next, []);
    RETURN $first.data.output == { items: [], cursor: "12" } AND $first.data.next IS NONE
        AND $none.data.output == { items: [], cursor: "0" }
        AND $page.data.output.items.key == ["b|13", "c|15"] AND $page.data.output.items.type == ["sale.closed", "sale.deleted"]
        AND $page.data.output.cursor IS NONE AND $page.data.next == { after: "15" }
        AND $end.data.output == { items: [], cursor: "15" } AND $end.data.next IS NONE
        AND !string::contains(<string> $page.data.output, "Camille")
        AND ($read({ cursor: "13" }, NONE, [$row("b", 13, "closed")])).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read({ cursor: "13" }, NONE, [{ id: "b" }])).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: fonctions communes : requête du « qui suis-je » sans entrée ; erreur par statut, sans la phrase du service
-- en tant que: runner
{
    LET $r = fn::connect_op_lightspeed_retail_v0_account_whoami_request({ input: {} });
    LET $refused = |$status: int| fn::connect_op_lightspeed_retail_v0_error({ language: "fr", response: { status: $status, headers: {}, body: { message: "phrase du service" } } });
    RETURN $r.method = "GET" AND $r.path = ["retailer"] AND $r.query IS NONE
        AND ($refused(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($refused(404)).error.code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> $refused(404), "phrase");
};

-- test: listes suivies sur plusieurs pages : produits, cartes cadeaux, expéditions, catégories, appareils d'un client, tarifs, moyens de paiement
-- en tant que: runner
{
    LET $pkg = fn::test_connector_lightspeed_retail();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $read = |$id: string, $body: any, $page: any, $given: object| (fn::connect_declared_response($op($id), { response: { status: 200, headers: {}, body: $body }, input: $given, page: $page, language: "fr" })).data;
    LET $ask = |$id: string, $page: any, $given: object| (fn::connect_declared_request($op($id), { input: $given, page: $page, config: {}, account: {}, language: "fr" })).query;
    LET $aisle = |$id: string, $more: bool| { data: { data: { categories: [{ id: $id }] }, page_info: { has_next: $more, last_seen: $id } } };
    RETURN
        -- Produits : version la plus haute ; version omise sur la page vide ; une seule fiche avec sku
        ($read("product_list", { data: [{ id: "p1" }, { id: "p2" }], version: { min: 5, max: 9 } }, NONE, {})).next == { after: "9" }
        AND ($ask("product_list", { after: "9" }, {})).after = "9"
        AND ($read("product_list", { data: [{ id: "p3" }], version: { min: 12, max: 12 } }, { after: "9" }, {})).next == { after: "12" }
        AND ($read("product_list", { data: [] }, { after: "12" }, {})).next IS NONE
        AND ($read("product_list", { data: { id: "p1" } }, NONE, { sku: "ABC" })).next IS NONE
        AND ($read("product_list", { data: { id: "p1" } }, NONE, { sku: "ABC" })).output.data.id = "p1"
        -- Cartes cadeaux : avant la dernière carte lue
        AND ($read("gift_card_list", { data: [{ id: "g9" }, { id: "g5" }] }, NONE, {})).next == { before: "g5" }
        AND ($ask("gift_card_list", { before: "g5" }, { page_size: 2 })) == { before: "g5", page_size: "2" }
        AND ($read("gift_card_list", { data: [{ id: "g1" }] }, { before: "g5" }, {})).next == { before: "g1" }
        AND ($read("gift_card_list", { data: [] }, { before: "g1" }, {})).next IS NONE
        -- Expéditions : numéro de page, page courte suivie, page vide finale
        AND ($read("fulfillment_list", { data: [{ id: "f1" }] }, NONE, {})).next == { page_number: 2 }
        AND ($ask("fulfillment_list", { page_number: 2 }, {})).page_number = "2"
        AND ($read("fulfillment_list", { data: [{ id: "f2" }] }, { page_number: 2 }, {})).next == { page_number: 3 }
        AND ($read("fulfillment_list", { data: [] }, { page_number: 3 }, {})).next IS NONE
        -- Catégories et appareils : suite dite par le service
        AND ($read("product_category_list", $aisle("c1", true), NONE, {})).next == { after: "c1" }
        AND ($read("product_category_list", $aisle("c2", false), { after: "c1" }, {})).next IS NONE
        AND ($read("customer_service_item_list", { job_items: [{ item_id: "i1" }, { item_id: "i2" }], has_next: true }, NONE, {})).next == { after: "i2" }
        AND ($read("customer_service_item_list", { job_items: [{ item_id: "i3" }], has_next: false }, { after: "i2" }, {})).next IS NONE
        -- Tarifs : offset est ignoré sans page_size, qui a donc une valeur par défaut
        AND ($op("price_book_entry_list")).input.fields.page_size.default = 100
        AND ($read("price_book_entry_list", { data: [{ id: "t1" }, { id: "t2" }] }, NONE, { page_size: 2 })).next == { offset: 2 }
        AND ($read("price_book_entry_list", { data: [] }, { offset: 2 }, { page_size: 2 })).next IS NONE
        -- Moyens de paiement : page vidée par un filtre suivie ; borne nulle ou à zéro, fin
        AND ($read("payment_type_list", { data: [{ id: "m1" }], version: { min: 1, max: 4 } }, NONE, { outlet_id: "o1" })).next == { after: "4" }
        AND ($read("payment_type_list", { data: [], version: { min: 5, max: 30 } }, { after: "4" }, { outlet_id: "o1" })).next == { after: "30" }
        AND ($ask("payment_type_list", { after: "30" }, { outlet_id: "o1" })) == { after: "30", outlet_id: "o1" }
        AND ($read("payment_type_list", { data: [{ id: "m2" }], version: { min: 31, max: 31 } }, { after: "30" }, { outlet_id: "o1" })).next == { after: "31" }
        AND ($read("payment_type_list", { data: [], version: { min: 0, max: 0 } }, { after: "31" }, { outlet_id: "o1" })).next IS NONE
        AND ($read("payment_type_list", { data: [], version: { min: NULL, max: NULL } }, { after: "31" }, { outlet_id: "o1" })).next IS NONE;
};
