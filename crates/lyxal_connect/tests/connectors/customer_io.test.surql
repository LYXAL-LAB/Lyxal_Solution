-- lyxal-test: assertions
-- Connecteur customer_io (lot P12) : opérations déclarées sur deux hôtes d'une même région, webhook signé.
-- connecteurs: customer_io
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : hôtes de la région, attributs libres, suites des listes, refus lu dans errors, webhook signé avec son horodatage
-- en tant que: runner
{
    LET $pkg = fn::test_connector_customer_io();
    LET $by_id = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $hosts = $pkg.header.address_labels.region.hosts;
    LET $person = fn::connect_declared_request($by_id("person_update"), { input: { identifier: "client@exemple.test", body: { created_at: 1735689600, formule: "annuelle" } }, language: "fr" });
    LET $event_sent = fn::connect_declared_request($by_id("person_event_send"), { input: { identifier: "42", name: "achat", data: { montant: 12.5, lignes: [{ sku: "A-1" }] } }, language: "fr" });
    LET $search = $by_id("person_search");
    LET $read = |$body: object| fn::connect_declared_response($search, { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $rows = fn::connect_declared_response($by_id("collection_row_list"), { response: { status: 200, headers: {}, body: { rows: [{ sku: "A-1" }], next_cursor: "c2" } }, input: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($by_id("email_send"), { response: { status: 422, headers: {}, body: { errors: [{ code: "invalid_recipient", detail: "to", status: "422" }] } }, input: {}, language: "fr" });
    LET $hook = array::first($pkg.header.triggers);
    RETURN $hosts.eu == { api: "api-eu.customer.io", track: "track-eu.customer.io" } AND $hosts.us == { api: "api.customer.io", track: "track.customer.io" }
        AND $pkg.header.base_url = "https://{region.api}" AND ($by_id("person_update")).http.base_url = "https://{region.track}" AND ($by_id("email_send")).http.base_url IS NONE
        AND $person.path == ["api", "v1", "customers", "client@exemple.test"] AND $person.body.json == { created_at: 1735689600, formule: "annuelle" }
        AND $event_sent.body.json == { name: "achat", data: { montant: 12.5, lignes: [{ sku: "A-1" }] } }
        AND ($read({ identifiers: [{ id: "42" }], ids: ["42"], next: "suite" })).data.next == { start: "suite" } AND ($read({ identifiers: [{ id: "42" }], ids: ["42"], next: "" })).data.next IS NONE
        AND $rows.data.next == { cursor: "c2" }
        AND $refused.ok = false AND $refused.error.details.provider_code = "invalid_recipient"
        AND array::is_empty(array::filter($pkg.operations, |$o| string::contains($o.id, "webhook") OR string::contains($o.id, "preview_link")))
        AND $hook.verification = "hmac" AND $hook.signature == { header: "x-cio-signature", timestamp_header: "x-cio-timestamp", content: "v0:timestamp:body" } AND $hook.event_id = "/event_id" AND $hook.event_type = "/metric";
};
