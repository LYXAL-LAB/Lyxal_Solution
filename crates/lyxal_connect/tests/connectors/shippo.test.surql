-- lyxal-test: assertions
-- Connecteur shippo (lot P11, expédition) : opérations déclarées, écritures dont l'échec est rendu
-- dans un succès et interrogation des étiquettes en fonctions propres.
-- connecteurs: shippo
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : listes par l'adresse suivante ; ni webhook ni compte de transporteur créé
-- en tant que: runner
{
    LET $pkg = fn::test_connector_shippo();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $shipments = $op("shipment_list");
    RETURN $shipments.pagination.style = "next_url" AND $shipments.pagination.next = "/next"
        AND !array::any($pkg.operations.id, |$id| string::contains($id, "webhook") OR $id = "carrier_account_create");
};

-- test: écritures confiées au transporteur : statut ERROR d'un 201 lu comme un refus, sans la phrase du service ; en cours ou réussi rendu tel quel
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| [
        fn::connect_op_shippo_v0_transaction_create_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" }),
        fn::connect_op_shippo_v0_refund_create_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" }),
        fn::connect_op_shippo_v0_pickup_create_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" }),
        fn::connect_op_shippo_v0_manifest_create_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" })
    ];
    LET $refused = $read(201, { object_id: "a", status: "ERROR", messages: [{ text: "phrase du service" }] });
    LET $queued = $read(201, { object_id: "a", status: "QUEUED" });
    LET $empty = $read(201, {});
    LET $denied = $read(401, {});
    RETURN array::all($refused, |$r| $r.error.code = "CONNECT_REMOTE_REJECTED" AND !string::contains(<string> $r, "phrase"))
        AND array::all($queued, |$r| $r.data.output == { object_id: "a", status: "QUEUED" })
        AND array::all($empty, |$r| $r.error.code = "CONNECT_RESPONSE_INVALID")
        AND array::all($denied, |$r| $r.error.code = "CONNECT_REMOTE_AUTH_FAILED");
};

-- test: transaction_changes : relecture une heure avant le curseur ; page demandée ; premier passage sur la veille
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| fn::connect_op_shippo_v0_transaction_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" });
    LET $from = $ask({ cursor: "2026-01-02T00:00:00Z" }, NONE);
    LET $next = $ask({ cursor: "2026-01-02T00:00:00Z" }, { number: 3, top: "x" });
    LET $first = $ask({}, NONE);
    RETURN $from.path = ["transactions"] AND $from.headers == { "shippo-api-version": "2018-02-08" }
        AND $from.query == { object_created_gte: "2026-01-01T23:00:00Z", results: "100", page: "1" }
        AND $next.query.page = "3"
        AND <datetime> $first.query.object_created_gte > time::now() - 26h AND <datetime> $first.query.object_created_gte < time::now() - 23h;
};

-- test: transaction_changes : premier passage sans rien signaler ; curseur au plus récent, sur la dernière page seulement ; ni adresse ni lien de l'étiquette
-- en tant que: runner
{
    LET $row = |$id: any, $state: any, $on: any| { object_id: $id, status: $state, object_created: $on, label_url: "https://exemple.test/etiquette.pdf", parcel: { street1: "rue de l'Essai" } };
    LET $read = |$given: object, $page: any, $rows: any, $following: any| fn::connect_op_shippo_v0_transaction_changes_response({ response: { status: 200, headers: {}, body: { results: $rows, next: $following } }, input: $given, page: $page, language: "fr" });
    LET $from = { cursor: "2026-01-02T00:00:00.000Z" };
    LET $first = $read({}, NONE, [$row("a", "SUCCESS", "2026-01-05T00:00:00Z")], NULL);
    LET $page = $read($from, NONE, [$row("a", "QUEUED", "2026-01-01T23:30:00.5Z"), $row("b", "ERROR", "2026-01-03T00:00:00Z")], "https://api.goshippo.com/transactions?page=2");
    LET $end = $read($from, $page.data.next, [$row("a", "SUCCESS", "2026-01-01T23:30:00.5Z")], NULL);
    LET $quiet = $read($from, NONE, [], NULL);
    RETURN $first.data.output == { items: [], cursor: "2026-01-05T00:00:00.000Z" }
        AND $page.data.next == { number: 2, top: "2026-01-03T00:00:00.000Z" } AND $page.data.output.cursor IS NONE
        AND $page.data.output.items.type == ["label.queued", "label.error"]
        AND $end.data.output.items.key == ["a|SUCCESS"] AND $end.data.output.cursor = "2026-01-03T00:00:00.000Z"
        AND $quiet.data.output == { items: [], cursor: "2026-01-02T00:00:00.000Z" }
        AND !string::contains(<string> $page.data.output, "etiquette") AND !string::contains(<string> $page.data.output, "Essai")
        AND array::all(["hier", "2026-13-01T00:00:00Z", " 2026-01-02T00:00:00Z"], |$on| ($read($from, NONE, [$row("a", "SUCCESS", $on)], NULL)).error.code = "CONNECT_RESPONSE_INVALID")
        AND ($read($from, NONE, NONE, NULL)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: erreurs : statut lu, phrase du service jamais recopiée
-- en tant que: runner
{
    LET $refused = |$status: int| fn::connect_op_shippo_v0_error({ language: "fr", response: { status: $status, headers: {}, body: { message: "phrase du service" } } });
    RETURN ($refused(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($refused(422)).error.code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> $refused(422), "phrase");
};

-- test: écritures confiées au transporteur : réponse commune sans identifiant ni statut invalide
-- en tant que: runner
{
    LET $read = |$body: any| fn::connect_op_shippo_v0_settled({ response: { status: 201, headers: {}, body: $body }, language: "fr" });
    RETURN ($read({ object_id: "a" })).error.code = "CONNECT_RESPONSE_INVALID" AND ($read({ status: "SUCCESS" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read({ object_id: "a", status: "ERROR" })).error.details.provider_code = "ERROR";
};
