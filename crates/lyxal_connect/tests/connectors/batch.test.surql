-- lyxal-test: assertions
-- Connecteur batch (lot P12) : opérations déclarées, clé et projet en en-têtes, refus partiel, webhooks simple et par lots.
-- connecteurs: batch
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : clé et projet en deux en-têtes, un seul profil par appel, attribut refusé dans un 202 jamais annoncé comme un succès, suite des listes, événements simples et par lots
-- en tant que: runner
{
    LET $pkg = fn::test_connector_batch();
    LET $by_id = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $update = $by_id("profile_update");
    LET $sent = fn::connect_declared_request($update, { input: { identifiers: { custom_id: "client-1" }, attributes: { "$language": "fr", panier: 2 } }, language: "fr" });
    LET $answer = |$body: object| fn::connect_declared_response($update, { response: { status: 202, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $list = $by_id("segment_list");
    LET $read = |$more: bool| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { segments: [{ code: "s1" }], count: 1, has_more: $more, next_from: "s2" } }, input: {}, language: "fr" });
    LET $hooks = $pkg.header.triggers;
    RETURN $pkg.header.auth[0].headers == [{ name: "authorization", template: "Bearer {api_key}" }, { name: "x-batch-project", template: "{project_key}" }]
        AND $sent.body.json == [{ identifiers: { custom_id: "client-1" }, attributes: { "$language": "fr", panier: 2 } }]
        AND ($answer({ code: "SUCCESS" })).ok AND ($answer({ code: "SUCCESS_WITH_PARTIAL_ERRORS", errors: [{ category: "attribute", bulk_index: 0, reason: "x" }] })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($read(true)).data.next == { from: "s2" } AND ($read(false)).data.next IS NONE
        AND $hooks.id == ["events", "event_batches"] AND $hooks[1].items = "/events" AND $hooks.signature.header == ["x-authorization", "x-authorization"];
};
