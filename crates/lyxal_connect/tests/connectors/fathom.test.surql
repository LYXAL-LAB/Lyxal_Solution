-- lyxal-test: assertions
-- Connecteur Fathom (lot C11 b) : opérations déclarées jouées sous l'identité sans droits des
-- fonctions de connecteurs ; champs secrets retirés et opérations exclues.
-- connecteurs: fathom
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_fathom();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "fathom" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 8 AND array::len($pkg.header.services) = 4
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 7
        AND $pkg.header.test.operation = "team_list" AND $pkg.header.whoami IS NONE
        AND $pkg.header.auth.kind == ["api_key_header"] AND $pkg.header.auth[0].header = "x-api-key"
        AND $pkg.header.triggers.id == ["events"] AND $pkg.header.triggers[0].signature.content = "id.timestamp.body" AND $pkg.header.triggers[0].signature.secret_prefix = "whsec_" AND $pkg.header.triggers[0].secret = "supplied"
        AND ($op("meeting_list")).output.redact CONTAINSALL ["share_url", "meeting_url"]
        AND array::len(array::filter($pkg.operations.id, |$id| string::contains($id, "download"))) = 0
        AND $pkg.operations.id CONTAINSNONE ["webhook_create"];
};

-- test: opérations déclarées : requête, page suivante par curseur, adresse de destination refusée, refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_fathom().operations, |$o| $o.id = $id);
    LET $list = $op("meeting_list");
    LET $summary = $op("recording_summary_get");
    LET $sent = fn::connect_declared_request($summary, { input: { recording_id: 12 }, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { items: [{ title: "Point" }], next_cursor: "suite", limit: 10 } }, input: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($list, { response: { status: 403, headers: {}, body: { message: "personne@exemple.test" } }, input: {}, language: "fr" });
    RETURN $sent.method = "GET" AND $sent.path[0] = "recordings" AND $sent.path[2] = "summary"
        AND $page.ok AND $page.data.output.meetings[0].title = "Point" AND $page.data.next IS NOT NONE
        AND !fn::connect_input_check({ recording_id: 12, destination_url: "https://exemple.test" }, $summary.input).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND !string::contains(<string> $refused.error.details, "personne@exemple.test");
};
