-- lyxal-test: assertions
-- Connecteur docusign (lot P14) : enveloppes, destinataires et déclencheur des changements d'état.
-- connecteurs: docusign
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: user_whoami : identifiant et nom de la personne, ni adresse électronique ni comptes ; réponse sans identifiant refusée
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_docusign_v0_user_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    RETURN ($read(200, { sub: "u-1", name: "Camille Exemple", email: "personne@exemple.test", accounts: [{ account_id: "c-1" }] })).data.output == { account_id: "u-1", account_label: "Camille Exemple" }
        AND ($read(200, { sub: "u-1" })).data.output == { account_id: "u-1", account_label: "u-1" }
        AND array::all([NONE, {}, [], { sub: 12 }], |$b: any| ($read(200, $b)).error.code = "CONNECT_RESPONSE_INVALID")
        AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: données : codes d'accès et adresses de signature retirés ; signataire embarqué et code d'accès refusés en entrée ; aucune vue
-- en tant que: runner
{
    LET $ops = (fn::test_connector_docusign()).operations;
    LET $op = |$id: string| array::first(array::filter($ops, |$o| $o.id = $id));
    LET $send = |$signer: object| (fn::validation_object_execute({ status: "sent", email_subject: "Contrat", documents: [{ documentId: "1", name: "Contrat.pdf", documentBase64: "RXhlbXBsZQ==" }], recipients: { signers: [object::extend({ recipientId: "1", name: "Camille Exemple", email: "personne@exemple.test" }, $signer)] } }, ($op("envelope_create")).input, 20)).valid;
    RETURN array::all(["envelope_create", "envelope_get", "envelope_list", "recipient_list", "recipient_update", "template_get", "bulk_send_list_get"], |$id| ["accessCode", "embeddedRecipientStartURL", "recipientSigningUri"] ALLINSIDE ($op($id)).output.redact)
        AND $send({ routingOrder: "1" }) AND !$send({ accessCode: "1234" }) AND !$send({ clientUserId: "1" }) AND !$send({ embeddedRecipientStartURL: "SIGN_AT_DOCUSIGN" })
        AND array::len(array::filter($ops, |$o| string::contains($o.id, "view"))) = 0;
};

-- test: envelope_changes : relecture une minute avant le curseur, pages qui se recouvrent, premier passage sans rien signaler
-- en tant que: runner
{
    LET $cursor = "2026-12-30T10:00:00.000Z";
    LET $ask = |$input: object, $page: any| (fn::connect_op_docusign_v0_envelope_changes_request({ input: $input, page: $page })).query;
    LET $read = |$body: any, $cursor: any, $page: any| fn::connect_op_docusign_v0_envelope_changes_response({ response: { status: 200, headers: {}, body: $body }, input: { cursor: $cursor }, page: $page, language: "fr" });
    LET $row = |$id: any, $status: any, $at: any| { envelopeId: $id, status: $status, statusChangedDateTime: $at, emailSubject: "Contrat", sender: { email: "personne@exemple.test" } };
    LET $full = array::map(array::range(0, 100), |$n| $row("e-" + <string> $n, "sent", "2026-12-30T10:01:00.5000000Z"));
    LET $one = $read({ envelopes: $full }, $cursor, NONE);
    LET $two = $read({ envelopes: [$row("e-99", "completed", "2026-12-30T12:12:14.5430000+02:00")] }, $cursor, $one.data.next);
    LET $same = $read({ envelopes: [$row("e-1", "sent", "2026-12-30T10:01:00.1000000Z"), $row("e-1", "completed", "2026-12-30T10:01:00.9000000Z")] }, $cursor, NONE);
    RETURN $ask({ cursor: $cursor }, NONE) == { from_date: "2026-12-30T09:59:00.000Z", order: "asc", count: "100", from_to_status: "Changed", order_by: "status_changed" }
        AND ($ask({ cursor: $cursor }, { start: 90 })).start_position = "90"
        AND ($ask({}, NONE)).order = "desc" AND ($ask({}, NONE)).count = "1"
        AND array::len($one.data.output.items) = 100 AND $one.data.output.cursor IS NONE AND $one.data.next == { start: 90, top: "2026-12-30T10:01:00.500Z" }
        AND $two.data.output.items == [{ key: "e-99|2026-12-30T12:12:14.5430000+02:00", at: "2026-12-30T10:12:14.543Z", type: "envelope.completed", data: { envelope_id: "e-99", status: "completed", subject: "Contrat", changed_at: "2026-12-30T10:12:14.543Z" } }]
        AND $two.data.output.cursor = "2026-12-30T10:12:14.543Z" AND $two.data.next IS NONE
        -- Deux changements dans la même seconde : deux clés
        AND array::len(array::distinct($same.data.output.items.key)) = 2
        AND ($read({ envelopes: [$row("e-1", "sent", "2026-12-30T10:12:47Z")] }, NONE, NONE)).data == { output: { items: [], cursor: "2026-12-30T10:12:47.000Z" } }
        AND ($read({ resultSetSize: "0" }, NONE, NONE)).data.output.cursor = "2003-01-01T00:00:00.000Z"
        AND ($read({ resultSetSize: "0" }, $cursor, NONE)).data == { output: { items: [], cursor: $cursor } }
        AND array::all([NONE, [], {}, { resultSetSize: "3" }, { envelopes: [$row("e-1", "sent", " 2026-12-30T10:12:47Z")] }, { envelopes: [$row("e-1", "sent", NULL)] }, { envelopes: [$row(NULL, "sent", "2026-12-30T10:12:47Z")] }, { envelopes: [$row("e-1", NULL, "2026-12-30T10:12:47Z")] }], |$b: any| ($read($b, $cursor, NONE)).error.code = "CONNECT_RESPONSE_INVALID");
};

-- test: erreurs : débit dépassé avec et sans attente, identifiants refusés, panne, autre refus ; jamais le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $headers: object, $body: any| {
        LET $result = fn::connect_op_docusign_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" });
        RETURN { code: $result.error.code, details: $result.error.details };
    };
    RETURN $read(401, {}, {}) == { code: "CONNECT_REMOTE_AUTH_FAILED", details: { status: 401 } }
        AND $read(429, { "retry-after": "60" }, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429, retry_after: "60" } }
        AND array::all([{}, { "retry-after": "" }, { "retry-after": "1234567890123" }], |$h| $read(429, $h, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429 } })
        AND array::all([500, 502, 503], |$s| $read($s, {}, NONE) == { code: "CONNECT_REMOTE_UNAVAILABLE", details: { status: $s } })
        AND array::all([400, 403, 404, 422], |$s| $read($s, {}, { detail_text: "texte du service" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: $s } })
        -- Code du service rendu, sauf vide ou trop long
        AND ($read(400, {}, { errorCode: "code_exemple" })).details == { status: 400, provider_code: "code_exemple" }
        AND array::all(["", string::repeat("a", 129), 7], |$e| ($read(400, {}, { errorCode: $e })).details == { status: 400 })
        AND fn::connect_op_docusign_v0_error({ response: { status: 404, headers: {}, body: {} } }) == fn::connect_op_docusign_v0_error({ response: { status: 404, headers: {}, body: {} }, language: "fr" });
};

-- test: dates : fuseau ramené en UTC, fraction, espace et texte refusés
-- en tant que: runner
{
    RETURN fn::connect_op_docusign_v0_date("2026-12-30T10:00:00Z") = "2026-12-30T10:00:00.000Z"
        AND fn::connect_op_docusign_v0_date("2027-01-01T00:30:00+02:00") = "2026-12-31T22:30:00.000Z" AND fn::connect_op_docusign_v0_date("2026-12-31T20:30:00-05:00") = "2027-01-01T01:30:00.000Z"
        AND fn::connect_op_docusign_v0_date("2017-08-01T19:15:54.256+02:00") = "2017-08-01T17:15:54.256Z"
        AND array::all([NONE, NULL, "", " ", "hier", 1798624800, "2026-13-01T00:00:00Z", "2026-02-30T00:00:00Z", " 2026-12-30T10:00:00Z", "2026-12-30T10:00:00Z ", "2026-12-30T10:00:00Z\n"], |$d| fn::connect_op_docusign_v0_date($d) IS NONE);
};
