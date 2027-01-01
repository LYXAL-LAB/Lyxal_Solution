-- lyxal-test: assertions
-- Connecteur systeme_io (lot P12) : opérations déclarées, webhook signé.
-- connecteurs: systeme_io
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : clé en en-tête, webhooks non créés par l'API, modification en merge-patch, liste suivie par le dernier identifiant
-- en tant que: runner
{
    LET $pkg = fn::test_connector_systeme_io();
    LET $by_id = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $list = $by_id("contact_list");
    LET $read = |$items: any, $more: bool| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { items: $items, hasMore: $more } }, input: {}, language: "fr" });
    LET $hook = array::first($pkg.header.triggers);
    LET $patch = fn::connect_declared_request($by_id("contact_update"), { input: { id: "12", fields: [{ slug: "first_name", value: NULL }] }, language: "fr" });
    RETURN $pkg.header.auth.header == ["x-api-key"] AND array::is_empty(array::filter($pkg.operations, |$o| string::contains($o.id, "webhook")))
        AND $hook.verification = "hmac" AND $hook.signature == { header: "x-webhook-signature", content: "body" } AND $hook.event_id_headers == ["x-webhook-message-id"] AND $hook.event_type_header = "x-webhook-event"
        AND $patch.headers == { "content-type": "application/merge-patch+json" } AND $patch.body.json == { fields: [{ slug: "first_name", value: NULL }] }
        AND ($read([{ id: 7 }, { id: 9 }], true)).data.next == { startingAfter: "9" } AND ($read([{ id: 9 }], false)).data.next IS NONE;
};
