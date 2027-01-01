-- lyxal-test: assertions
-- Connecteur pdfmonkey (lot P14) : documents et modèles, documents produits ou en échec.
-- connecteurs: pdfmonkey
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: account_whoami : identifiant et nom seulement ; réponse sans identifiant refusée
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_pdfmonkey_v0_account_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    RETURN (fn::connect_op_pdfmonkey_v0_account_whoami_request({ input: {} })).path == ["current_user"]
        AND ($read(200, { current_user: { id: "compte-exemple", desired_name: "Exemple", email: "personne@exemple.test", auth_token: "jeton-exemple" } })).data.output == { account_id: "compte-exemple", account_label: "Exemple" }
        AND array::all([NONE, {}, [], { current_user: { id: 12 } }], |$b: any| ($read(200, $b)).error.code = "CONNECT_RESPONSE_INVALID")
        AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: données : ni adresse de fichier, ni jeton, ni métadonnées rendues ; mot de passe d'un PDF refusé en entrée
-- en tant que: runner
{
    LET $ops = (fn::test_connector_pdfmonkey()).operations;
    LET $op = |$id: string| array::first(array::filter($ops, |$o| $o.id = $id));
    LET $check = |$meta: object| fn::validation_object_execute({ document: { document_template_id: "2903f5b4-623b-4e10-b2e3-dc7e2e67ea39", payload: { client: "Exemple" }, status: "pending", meta: $meta } }, ($op("document_create")).input, 20);
    RETURN array::all(["document_list", "document_get", "document_status_get", "document_create", "document_update"], |$id| array::all(["download_url", "preview_url", "public_share_link"], |$n| $n IN ($op($id)).output.redact))
        AND "/document_cards/*/meta" IN ($op("document_list")).output.redact AND "auth_token" IN ($op("template_get")).output.redact
        AND ($check({ _filename: "facture.pdf" })).valid AND !($check({ _password: "exemple" })).valid;
};

-- test: document_changes : relecture dix minutes avant le curseur, états utiles seulement, plus grande date gardée, premier passage sans rien signaler
-- en tant que: runner
{
    LET $read = |$rows: any, $cursor: any, $page: any, $next: any| fn::connect_op_pdfmonkey_v0_document_changes_response({ response: { status: 200, headers: {}, body: { document_cards: $rows, meta: { next_page: $next } } }, input: { cursor: $cursor }, page: $page, language: "fr" });
    LET $row = |$id: string, $status: string, $at: any| { id: $id, status: $status, updated_at: $at, filename: "f.pdf", download_url: "https://adresse-exemple.test", meta: "{}" };
    LET $first = fn::connect_op_pdfmonkey_v0_document_changes_request({ input: {} });
    LET $cursor = "2026-12-30T10:00:00.000Z";
    LET $one = $read([$row("a", "success", "2026-12-30T12:12:47.579+02:00"), $row("b", "generating", "2026-12-30T10:13:00Z")], $cursor, NONE, 2);
    LET $two = $read([$row("c", "failure", "2026-12-30T10:05:00Z")], $cursor, $one.data.next, NULL);
    RETURN (fn::connect_op_pdfmonkey_v0_document_changes_request({ input: { cursor: $cursor }, page: { number: 2 } })).query == { "q[updated_since]": "2026-12-30T09:50:00Z", "page[number]": "2" }
        AND fn::validation_iso8601($first.query["q[updated_since]"], true).valid AND $first.query["page[number]"] = "1"
        AND $one.data.next == { number: 2, top: "2026-12-30T10:13:00.000Z" } AND $one.data.output == { items: [{ key: "a|success|2026-12-30T10:12:47.579Z", at: "2026-12-30T10:12:47.579Z", type: "document.success", data: { document_id: "a", status: "success", workspace_id: NULL, template_id: NULL, filename: "f.pdf", output_type: NULL, updated_at: "2026-12-30T10:12:47.579Z" } }] }
        AND $two.data.output.cursor = "2026-12-30T10:13:00.000Z" AND $two.data.output.items[0].type = "document.failure" AND $two.data.next IS NONE
        AND !string::contains(<string> [$one, $two], "adresse-exemple")
        AND ($read([$row("a", "success", "2026-12-30T10:12:47Z")], NONE, NONE, NULL)).data == { output: { items: [], cursor: "2026-12-30T10:12:47.000Z" } }
        AND ($read([], NONE, NONE, 2)).data.next == { number: 2 }
        AND fn::validation_iso8601(($read([], NONE, NONE, NULL)).data.output.cursor, true).valid
        -- Page suivante qui n'avance pas, date illisible, état absent : réponse refusée
        AND ($read([], $cursor, { number: 3 }, 3)).error.code = "CONNECT_RESPONSE_INVALID"
        AND array::all([{}, [$row("a", "success", " 2026-12-30T10:12:47Z")], [$row("a", "success", NULL)], [{ id: "a", updated_at: "2026-12-30T10:12:47Z" }]], |$r: any| ($read($r, $cursor, NONE, NULL)).error.code = "CONNECT_RESPONSE_INVALID");
};

-- test: erreurs : débit dépassé avec et sans attente, identifiants refusés, panne, autre refus ; jamais le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $headers: object, $body: any| {
        LET $result = fn::connect_op_pdfmonkey_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" });
        RETURN { code: $result.error.code, details: $result.error.details };
    };
    RETURN $read(401, {}, {}) == { code: "CONNECT_REMOTE_AUTH_FAILED", details: { status: 401 } }
        AND $read(429, { "retry-after": "60" }, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429, retry_after: "60" } }
        AND array::all([{}, { "retry-after": "" }, { "retry-after": "1234567890123" }], |$h| $read(429, $h, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429 } })
        AND array::all([500, 502, 503], |$s| $read($s, {}, NONE) == { code: "CONNECT_REMOTE_UNAVAILABLE", details: { status: $s } })
        AND array::all([400, 403, 404, 422], |$s| $read($s, {}, { detail_text: "texte du service" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: $s } })
        AND fn::connect_op_pdfmonkey_v0_error({ response: { status: 404, headers: {}, body: {} } }) == fn::connect_op_pdfmonkey_v0_error({ response: { status: 404, headers: {}, body: {} }, language: "fr" });
};

-- test: dates : fuseau ramené en UTC, fraction, espace et texte refusés
-- en tant que: runner
{
    RETURN fn::connect_op_pdfmonkey_v0_date("2026-12-30T10:00:00Z") = "2026-12-30T10:00:00.000Z"
        AND fn::connect_op_pdfmonkey_v0_date("2027-01-01T00:30:00+02:00") = "2026-12-31T22:30:00.000Z" AND fn::connect_op_pdfmonkey_v0_date("2026-12-31T20:30:00-05:00") = "2027-01-01T01:30:00.000Z"
        AND fn::connect_op_pdfmonkey_v0_date("2017-08-01T19:15:54.256+02:00") = "2017-08-01T17:15:54.256Z"
        AND array::all([NONE, NULL, "", " ", "hier", 1798624800, "2026-13-01T00:00:00Z", "2026-02-30T00:00:00Z", " 2026-12-30T10:00:00Z", "2026-12-30T10:00:00Z ", "2026-12-30T10:00:00Z\n"], |$d| fn::connect_op_pdfmonkey_v0_date($d) IS NONE);
};
