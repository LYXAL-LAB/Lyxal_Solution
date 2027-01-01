-- lyxal-test: assertions
-- Connecteur universign (lot P14) : transactions de signature, modèles, transactions terminées.
-- connecteurs: universign
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : ni adresse d'action d'un participant, ni accès sans contrôle, ni cachet ; envoi, annulation et relance sensibles
-- en tant que: runner
{
    LET $ops = (fn::test_connector_universign()).operations;
    LET $op = |$id: string| array::first(array::filter($ops, |$o| $o.id = $id));
    LET $participant = |$more: object| fn::validation_object_execute(object::extend({ transaction_id: "tx_exemple", email: "personne@exemple.test" }, $more), ($op("participant_set")).input, 20);
    RETURN array::all(["transaction_get", "transaction_start", "transaction_create_full", "transaction_create_from_template", "participant_set", "participant_remind"], |$id| "url" IN ($op($id)).output.redact)
        AND ($participant({ full_name: "Camille Exemple" })).valid AND !($participant({ access_control: "none" })).valid
        AND array::len(array::filter($ops, |$o| string::contains($o.id, "seal") OR string::contains($o.id, "captur"))) = 0;
};

-- test: file_upload : une seule partie « file », identifiant rendu, réponse sans identifiant refusée
-- en tant que: runner
{
    LET $request = fn::connect_op_universign_v0_file_upload_request({ input: { filename: "contrat.pdf", content_type: "application/pdf", content_base64: "RXhlbXBsZQ==" } });
    LET $read = |$status: int, $body: any| fn::connect_op_universign_v0_file_upload_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    RETURN $request.path == ["v1", "files"] AND $request.body.value == { fields: {}, file: { field: "file", filename: "contrat.pdf", content_type: "application/pdf", content_base64: "RXhlbXBsZQ==" } }
        AND ($read(200, { object: "file", id: "file_exemple" })).data == { output: { id: "file_exemple" } } AND ($read(201, { id: "file_exemple" })).ok
        AND array::all([{}, { id: 12 }, { id: "" }], |$b| ($read(200, $b)).error.code = "CONNECT_RESPONSE_INVALID")
        AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: transaction_create_from_template : un champ de formulaire par valeur du modèle, valeurs absentes omises
-- en tant que: runner
{
    LET $request = fn::connect_op_universign_v0_transaction_create_from_template_request({ input: {
        template_id: "tpl_exemple", autostart: false,
        participants: [{ id: "$1740", email: "personne@exemple.test" }, { id: "autre@exemple.test", remove: true }],
        documents: [{ id: "doc_a", file: "file_a", name: "Contrat.pdf" }], fields: [{ id: "fld_a", page: 2, x: 64, y: 0 }], metadata: [{ key: "dossier", value: "D-12" }]
    } });
    LET $read = |$status: int, $body: any| fn::connect_op_universign_v0_transaction_create_from_template_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    RETURN $request.body.form == { template_id: "tpl_exemple", autostart: "false", "participants[$1740].email": "personne@exemple.test", "participants[autre@exemple.test].remove": "true", "documents[doc_a].file": "file_a", "documents[doc_a].name": "Contrat.pdf", "fields[fld_a].page": "2", "fields[fld_a].x": "64", "fields[fld_a].y": "0", "metadata[dossier]": "D-12" }
        AND (fn::connect_op_universign_v0_transaction_create_from_template_request({ input: { template_id: "tpl_exemple" } })).body.form == { template_id: "tpl_exemple" }
        AND ($read(200, { id: "tx_exemple", state: "draft" })).data == { output: { id: "tx_exemple", state: "draft" } }
        AND array::all([{}, [], { id: NULL }], |$b: any| ($read(200, $b)).error.code = "CONNECT_RESPONSE_INVALID")
        AND ($read(404, { error: "resource_missing" })).error.details == { status: 404, provider_code: "resource_missing" };
};

-- test: transaction_changes : relecture une heure avant le curseur, suite par identifiant, plus grande date gardée, premier passage sans rien signaler
-- en tant que: runner
{
    LET $read = |$rows: any, $cursor: any, $page: any, $more: any| fn::connect_op_universign_v0_transaction_changes_response({ response: { status: 200, headers: {}, body: { content: $rows, has_more: $more } }, input: { cursor: $cursor }, page: $page, language: "fr" });
    LET $row = |$id: any, $state: any, $at: any| { id: $id, state: $state, closed_at: $at, name: "Contrat", participants: [{ email: "personne@exemple.test" }] };
    LET $cursor = "2026-12-30T10:00:00.000Z";
    LET $first = fn::connect_op_universign_v0_transaction_changes_request({ input: {} });
    LET $one = $read([$row("tx_a", "completed", "2026-12-30T12:12:47.579+02:00"), $row("tx_b", "expired", "2026-12-30T10:05:00Z")], $cursor, NONE, true);
    LET $two = $read([$row("tx_c", "cancelled", "2026-12-30T10:06:00Z")], $cursor, $one.data.next, false);
    RETURN (fn::connect_op_universign_v0_transaction_changes_request({ input: { cursor: $cursor }, page: { after: "tx_b" } })).query == { size: "100", closed_at_gt: "2026-12-30T09:00:00.000Z", starting_after: "tx_b" }
        AND fn::validation_iso8601($first.query.closed_at_gt, true).valid AND $first.query.starting_after IS NONE
        AND $one.data.next == { after: "tx_b", top: "2026-12-30T10:12:47.579Z" } AND $one.data.output.cursor IS NONE
        AND $one.data.output.items[0] == { key: "tx_a", at: "2026-12-30T10:12:47.579Z", type: "transaction.completed", data: { transaction_id: "tx_a", state: "completed", name: "Contrat", folder_id: NULL, closed_at: "2026-12-30T10:12:47.579Z" } }
        AND $two.data.output.cursor = "2026-12-30T10:12:47.579Z" AND $two.data.output.items[0].type = "transaction.cancelled" AND $two.data.next IS NONE
        AND !string::contains(<string> [$one, $two], "personne@")
        AND ($read([$row("tx_a", "completed", "2026-12-30T10:12:47Z")], NONE, NONE, false)).data == { output: { items: [], cursor: "2026-12-30T10:12:47.000Z" } }
        AND ($read([], $cursor, NONE, false)).data == { output: { items: [], cursor: $cursor } }
        AND fn::validation_iso8601(($read([], NONE, NONE, false)).data.output.cursor, true).valid
        -- Suite vide ou qui n'avance pas, date illisible, état ou identifiant absent : réponse refusée
        AND ($read([], $cursor, NONE, true)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read([$row("tx_b", "expired", "2026-12-30T10:05:00Z")], $cursor, { after: "tx_b" }, true)).error.code = "CONNECT_RESPONSE_INVALID"
        AND array::all([{}, [$row("tx_a", "completed", " 2026-12-30T10:12:47Z")], [$row("tx_a", "completed", NULL)], [$row("tx_a", NULL, "2026-12-30T10:12:47Z")], [$row(NULL, "completed", "2026-12-30T10:12:47Z")]], |$r: any| ($read($r, $cursor, NONE, false)).error.code = "CONNECT_RESPONSE_INVALID");
};

-- test: erreurs : débit dépassé avec et sans attente, identifiants refusés, panne, autre refus ; jamais le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $headers: object, $body: any| {
        LET $result = fn::connect_op_universign_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" });
        RETURN { code: $result.error.code, details: $result.error.details };
    };
    RETURN $read(401, {}, {}) == { code: "CONNECT_REMOTE_AUTH_FAILED", details: { status: 401 } }
        AND $read(429, { "retry-after": "60" }, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429, retry_after: "60" } }
        AND array::all([{}, { "retry-after": "" }, { "retry-after": "1234567890123" }], |$h| $read(429, $h, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429 } })
        AND array::all([500, 502, 503], |$s| $read($s, {}, NONE) == { code: "CONNECT_REMOTE_UNAVAILABLE", details: { status: $s } })
        AND array::all([400, 403, 404, 422], |$s| $read($s, {}, { detail_text: "texte du service" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: $s } })
        -- Code du service rendu, sauf vide ou trop long
        AND ($read(400, {}, { error: "code_exemple" })).details == { status: 400, provider_code: "code_exemple" }
        AND array::all(["", string::repeat("a", 129), 7], |$e| ($read(400, {}, { error: $e })).details == { status: 400 })
        AND fn::connect_op_universign_v0_error({ response: { status: 404, headers: {}, body: {} } }) == fn::connect_op_universign_v0_error({ response: { status: 404, headers: {}, body: {} }, language: "fr" });
};

-- test: dates : fuseau ramené en UTC, fraction, espace et texte refusés
-- en tant que: runner
{
    RETURN fn::connect_op_universign_v0_date("2026-12-30T10:00:00Z") = "2026-12-30T10:00:00.000Z"
        AND fn::connect_op_universign_v0_date("2027-01-01T00:30:00+02:00") = "2026-12-31T22:30:00.000Z" AND fn::connect_op_universign_v0_date("2026-12-31T20:30:00-05:00") = "2027-01-01T01:30:00.000Z"
        AND fn::connect_op_universign_v0_date("2017-08-01T19:15:54.256+02:00") = "2017-08-01T17:15:54.256Z"
        AND array::all([NONE, NULL, "", " ", "hier", 1798624800, "2026-13-01T00:00:00Z", "2026-02-30T00:00:00Z", " 2026-12-30T10:00:00Z", "2026-12-30T10:00:00Z ", "2026-12-30T10:00:00Z\n"], |$d| fn::connect_op_universign_v0_date($d) IS NONE);
};
