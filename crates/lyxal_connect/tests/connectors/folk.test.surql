-- lyxal-test: assertions
-- Connecteur folk (lot P2) : opérations déclarées, lots exclus, champs secrets retirés, pages,
-- refus, déclencheur signé. Aucune fonction propre.
-- connecteurs: folk
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, opérations, exclusions, champs retirés, déclencheur signé
-- en tant que: runner
{
    LET $pkg = fn::test_connector_folk();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "folk" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 90 AND $pkg.header.test.operation = "user_me_get"
        AND $pkg.header.auth.kind == ["bearer"]
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "people_create", "people_update", "people_delete", "person_batch_create", "campaign_message_batch_update"]
        AND ($op("webhook_list")).output.redact CONTAINSALL ["redactedSigningSecret", "targetUrl"]
        AND ($op("webhook_get")).output.redact CONTAINSALL ["redactedSigningSecret", "targetUrl"]
        AND ($op("webhook_update")).input.fields.target_url = NONE
        AND ($op("person_list")).input.fields.filter = NONE
        AND ($op("person_search")).effect = "read" AND ($op("campaign_launch")).effect = "write"
        AND ($op("campaign_launch")).idempotency_header = "idempotency-key"
        AND $pkg.header.triggers[0].verification = "hmac" AND $pkg.header.triggers[0].signature.header = "webhook-signature"
        AND $pkg.header.triggers[0].signature.secret_prefix = "whsec_";
};

-- test: listes : page suivante par adresse complète, dernière page sans adresse, page vide
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_folk().operations, |$o| $o.id = "person_list");
    LET $read = |$data: object| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: $data } }, input: {}, language: "fr" });
    LET $first = $read({ items: [{ id: "per_1" }], pagination: { nextLink: "https://api.folk.app/v1/people?limit=20&cursor=suite" } });
    RETURN $first.data.output == { people: [{ id: "per_1" }] }
        AND string::contains(<string> $first.data.next, "https://api.folk.app/v1/people?limit=20&cursor=suite")
        AND ($read({ items: [{ id: "per_2" }], pagination: {} })).data.next = NONE
        AND ($read({ items: [], pagination: {} })).data.output == { people: [] }
        AND (fn::connect_input_check({ limit: 100 }, $list.input)).valid AND !(fn::connect_input_check({ limit: 101 }, $list.input)).valid;
};

-- test: recherche : filtre dans le corps ; version fixée ; refus sans détail
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_folk().operations, |$o| $o.id = "person_search");
    LET $filter = { emails: { eq: "personne@exemple.test" } };
    LET $sent = fn::connect_declared_request($op, { input: { filter: $filter, limit: 10 }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op, { response: { status: 422, headers: {}, body: { error: { code: "UNPROCESSABLE_ENTITY", message: "personne@exemple.test" } } }, input: {}, language: "fr" });
    RETURN $sent.body.json == { filter: $filter } AND <string> $sent.query.limit = "10" AND $sent.headers["x-api-version"] = "2025-06-09"
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND !string::contains(<string> $refused.error.details, "personne@exemple.test");
};
