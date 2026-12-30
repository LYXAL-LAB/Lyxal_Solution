-- lyxal-test: assertions
-- Connecteur myunisoft (lot P4, comptabilité et facturation) : opérations déclarées,
-- « qui suis-je » et interrogation des écritures en fonctions propres.
-- connecteurs: myunisoft
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, déclencheurs, jeton retiré, écritures sensibles, opérations à secret absentes
-- en tant que: runner
{
    LET $pkg = fn::test_connector_myunisoft();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "myunisoft" AND $pkg.header.base_url = "https://api.myunisoft.fr"
        AND $pkg.header.auth.kind == ["composite_key", "session"] AND $pkg.header.auth[1].login.token = "/api_token"
        AND $pkg.header.triggers.id == ["events", "entries_polled"] AND $pkg.header.triggers[0].signature.content = "body+timestamp"
        AND $pkg.header.triggers[1].operation = "entry_changes"
        AND array::len($pkg.operations) = 153
        AND ["token", "link"] ALLINSIDE ($op("pending_document_list")).output.redact
        AND ($op("general_ledger_download")).output.format = "binary"
        AND ($op("entry_search")).effect = "read" AND ($op("mad_export_start")).effect = "write"
        AND $op("webhook_create") IS NONE AND $op("edi_account_create") IS NONE;
};

-- test: entry_create : dossier en en-tête, type exigé, écriture sans ligne ou champ inconnu refusés, pièce jointe en Base64, refus de MyUnisoft
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_myunisoft().operations, |$o| $o.id = "entry_create");
    LET $row = { deadline: "2026-01-31", credit: 0, debit: 120.5, account_id: 1, label: "Écriture exemple" };
    LET $given = { type: "e", society_id: 409, date_piece: "2026-01-31", etablissement_id: 3, diary_id: 42, entry_list: [$row], comment: { content: "Vu, à classer" }, pj_list: [{ content: "ZXhlbXBsZQ==", name: "piece.pdf", type: "application/pdf" }] };
    LET $checked = fn::connect_input_check($given, $op.input);
    LET $sent = fn::connect_declared_request($op, { input: $checked.value, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op, { response: { status: 400, headers: {}, body: { error: { code: "ERR-EXEMPLE", message: "texte" } } }, input: $checked.value, language: "fr" });
    RETURN $checked.valid AND $sent.path == ["api", "v1", "entry"] AND $sent.query == { type: "e" }
        AND $sent.headers["society-id"] = "409" AND $sent.body.json.entry_list[0].debit = 120.5
        AND !(fn::connect_input_check(object::extend($given, { entry_list: [] }), $op.input)).valid
        AND !(fn::connect_input_check(object::extend($given, { montant: 1 }), $op.input)).valid
        AND !(fn::connect_input_check(object::remove($given, "type"), $op.input)).valid
        AND !(fn::connect_input_check(object::extend($given, { pj_list: [{ content: "pas du base64", name: "a", type: "application/pdf" }] }), $op.input)).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 400, provider_code: "ERR-EXEMPLE" };
};

-- test: key_whoami : clé de dossier, clé de cabinet, réponse sans portée et clé refusées
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_myunisoft_v0_key_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN ($call(200, { target: { type: "api", schemaId: 1, societyId: 409 } })).data.output == { account_id: "1:409", account_label: "Cabinet 1, dossier 409" }
        AND ($call(200, { target: { type: "firm", schemaId: 1 } })).data.output == { account_id: "1", account_label: "Cabinet 1" }
        AND ($call(200, { target: {} })).error.code = "CONNECT_RESPONSE_INVALID" AND ($call(200, [])).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: entry_changes : premier passage sans rien signaler, veille du curseur demandée, écritures plus anciennes écartées, curseur gardé sans nouveauté, réponse sans date refusée
-- en tant que: runner
{
    LET $ask = |$given: object| fn::connect_op_myunisoft_v0_entry_changes_request({ input: $given, page: NONE, config: {}, account: {}, language: "fr" });
    LET $call = |$given: object, $rows: any| fn::connect_op_myunisoft_v0_entry_changes_response({ response: { status: 200, headers: {}, body: $rows }, input: $given, page: NONE, language: "fr" });
    LET $new = { producerId: "45", date: "2026-12-01", journal: { customerReferenceCode: "VT" }, movements: [{ debit: 120 }], additionalProducerProperties: { createdAt: time::unix(d"2026-12-02T09:30:00Z"), source: { name: "API" } } };
    LET $old = { producerId: "44", additionalProducerProperties: { createdAt: time::unix(d"2026-12-02T07:00:00Z") } };
    LET $first = $call({}, [{ producerId: "7" }]);
    RETURN $ask({}) == { method: "GET", path: ["api", "v1", "mad", "exercices"], query: { version: "1.0.0" }, headers: {}, auth: "default" }
        AND $ask({ cursor: "2026-12-02T08:00:00Z", society_id: 409 }) == { method: "GET", path: ["api", "v1", "mad", "entries"], query: { version: "1.0.0", dateFilter: "myunisoft", startDate: "2026-12-01" }, headers: { "society-id": "409" }, auth: "default" }
        AND $first.data.output.items == [] AND <datetime> $first.data.output.cursor > time::now() - 1m
        AND ($call({ cursor: "2026-12-02T08:00:00Z" }, [$old, $new])).data.output == { items: [{ key: "45", at: "2026-12-02T09:30:00Z", type: "entry", data: { id: "45", created_at: "2026-12-02T09:30:00Z", date: "2026-12-01", journal: "VT", source: "API" } }], cursor: "2026-12-02T09:30:00Z" }
        AND ($call({ cursor: "2026-12-02T08:00:00Z" }, [$old])).data.output == { items: [], cursor: "2026-12-02T08:00:00Z" }
        AND ($call({ cursor: "2026-12-02T08:00:00Z" }, [{ producerId: "46" }])).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call({}, { a: 1 })).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: error : débit avec Retry-After, indisponibilité, autre refus
-- en tant que: runner
{
    LET $of = |$status: int, $headers: object, $body: any| (fn::connect_op_myunisoft_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" })).error;
    LET $slow = $of(429, { "retry-after": "5" }, { error: { code: "ERR-TOO-MANY-REQUEST" } });
    RETURN $slow.code = "CONNECT_REMOTE_RATE_LIMITED" AND $slow.details == { status: 429, provider_code: "ERR-TOO-MANY-REQUEST", retry_after: "5" }
        AND ($of(503, {}, NONE)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($of(404, {}, {})).code = "CONNECT_REMOTE_REJECTED";
};
