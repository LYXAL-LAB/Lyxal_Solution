-- lyxal-test: assertions
-- Connecteur vosfactures (lot P4, comptabilité et facturation) : opérations déclarées,
-- « qui suis-je » et interrogation des documents en fonctions propres.
-- connecteurs: vosfactures
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, adresse du compte, moyen, déclencheur, liens ouverts retirés, écritures sensibles
-- en tant que: runner
{
    LET $pkg = fn::test_connector_vosfactures();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "vosfactures" AND $pkg.header.base_url = "https://{account}.vosfactures.fr"
        AND $pkg.header.address_labels.account.source = "config" AND $pkg.header.auth.kind == ["bearer"]
        AND $pkg.header.triggers.id == ["documents_polled"] AND $pkg.header.triggers[0].operation = "invoice_changes"
        AND array::len($pkg.operations) = 64
        AND "token" INSIDE ($op("invoice_get")).output.redact AND "panel_url" INSIDE ($op("client_get")).output.redact
        AND "api_token" INSIDE ($op("webhook_list")).output.redact
        AND ($op("invoice_pdf_download")).output.format = "binary"
        AND $op("webhook_create") IS NONE AND $op("login") IS NONE;
};

-- test: invoice_list : taille par défaut, sortes de document répétées, page suivante tant que la page est pleine, refus sans texte
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_vosfactures().operations, |$o| $o.id = "invoice_list");
    LET $checked = fn::connect_input_check({ kinds: ["vat", "estimate"], per_page: 2 }, $op.input);
    LET $sent = fn::connect_declared_request($op, { input: $checked.value, config: { account: "exemple" }, account: {}, language: "fr" });
    LET $read = |$rows: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: $rows }, input: $checked.value, page: NONE, language: "fr" });
    LET $refused = fn::connect_declared_response($op, { response: { status: 422, headers: {}, body: { code: "error", message: { seller_bank_account: ["texte"] } } }, input: $checked.value, language: "fr" });
    RETURN $checked.valid AND (fn::connect_input_check({}, $op.input)).value.per_page = 100
        AND !(fn::connect_input_check({ per_page: 101 }, $op.input)).valid AND !(fn::connect_input_check({ kinds: ["facture"] }, $op.input)).valid
        AND $sent.path == ["invoices.json"] AND $sent.query["kinds[]"] == ["vat", "estimate"]
        AND <int> ($read([{ id: 1 }, { id: 2 }])).data.next.page = 2 AND ($read([{ id: 3 }])).data.next IS NONE
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 422 };
};

-- test: invoice_create : montant en nombre ou en texte, champ inconnu refusé
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_vosfactures().operations, |$o| $o.id = "invoice_create");
    LET $of = |$line: object| (fn::connect_input_check({ invoice: { kind: "vat", client_id: 1, positions: [$line] } }, $op.input)).valid;
    RETURN $of({ name: "Produit A", tax: 20, total_price_gross: 10.2, quantity: 1 }) AND $of({ name: "Produit A", tax: "20", total_price_gross: "10.20", quantity: 1 })
        AND !$of({ name: "Produit A", prix: 10 });
};

-- test: department_whoami : département principal, sinon le premier ; aucun département refusé
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_vosfactures_v0_department_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN ($call(200, [{ id: 1, name: "Autre" }, { id: 2, name: "Entreprise Exemple", main: true }])).data.output == { account_id: "2", account_label: "Entreprise Exemple" }
        AND ($call(200, [{ id: 1 }])).data.output == { account_id: "1", account_label: "1" }
        AND ($call(200, [])).error.code = "CONNECT_RESPONSE_INVALID" AND ($call(200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: invoice_changes : premier passage, arrêt au curseur, page suivante, heure locale ramenée en UTC, réponse sans date refusée
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| fn::connect_op_vosfactures_v0_invoice_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" });
    LET $call = |$given: object, $page: any, $rows: any| fn::connect_op_vosfactures_v0_invoice_changes_response({ response: { status: 200, headers: {}, body: $rows }, input: $given, page: $page, language: "fr" });
    LET $recent = { id: 100, updated_at: "2026-12-01T11:00:00.000+01:00", kind: "vat", status: "issued", number: "F-1", buyer_name: "Atelier Exemple", price_gross: "120.0" };
    LET $old = { id: 99, updated_at: "2026-11-01T11:00:00.000+01:00", kind: "vat" };
    LET $full = $call({ cursor: "2026-12-01T08:00:00Z" }, NONE, array::repeat($recent, 100));
    RETURN $ask({}, NONE) == { method: "GET", path: ["invoices.json"], query: { order: "updated_at.desc", period: "all", per_page: "25", page: "1" }, auth: "default" }
        AND ($ask({ cursor: "2026-12-01T08:00:00Z", income: "1" }, { page: 2 })).query == { order: "updated_at.desc", period: "all", per_page: "100", page: "2", income: "1" }
        AND ($call({}, NONE, [$recent, $old])).data.output.cursor = "2026-12-01T10:00:00Z" AND array::len(($call({}, NONE, [$recent, $old])).data.output.items) = 2
        AND ($call({ cursor: "2026-12-01T08:00:00Z" }, NONE, [$recent, $old])).data.output == { items: [{ key: "100|2026-12-01T11:00:00.000+01:00", at: "2026-12-01T11:00:00.000+01:00", type: "invoice", data: { id: 100, updated_at: "2026-12-01T11:00:00.000+01:00", kind: "vat", status: "issued", number: "F-1" } }], cursor: "2026-12-01T10:00:00Z" }
        AND $full.data.next == { page: 2, top: "2026-12-01T10:00:00Z" } AND $full.data.output.cursor IS NONE
        AND ($call({ cursor: "2026-12-01T08:00:00Z" }, { page: 2, top: "2026-12-01T10:00:00Z" }, [$old])).data == { output: { items: [], cursor: "2026-12-01T10:00:00Z" } }
        AND ($call({}, NONE, [{ id: 1 }])).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: error : débit avec Retry-After, indisponibilité, autre refus
-- en tant que: runner
{
    LET $of = |$status: int, $headers: object| fn::connect_op_vosfactures_v0_error({ response: { status: $status, headers: $headers, body: NONE }, language: "fr" });
    RETURN ($of(429, { "retry-after": "30" })).error.details == { status: 429, retry_after: "30" }
        AND ($of(502, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($of(422, {})).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: invoice_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_vosfactures_v0_invoice_changes_response({
        response: { status: 200, headers: {}, body: [{ id: 100, number: "F-2026-12", kind: "vat", status: "issued", issue_date: "2026-12-01", updated_at: $date, buyer_name: "Atelier Exemple" }] },
        input: { cursor: "2026-12-01T08:00:00Z", income: "1" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01T11:15:30.000+01:00")).ok
        AND ($read("2026-13-01T11:15:30.000+01:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01T11:15:30.000+01:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01T11:15:30.000+01:00 ")).error.code = "CONNECT_RESPONSE_INVALID";
};
