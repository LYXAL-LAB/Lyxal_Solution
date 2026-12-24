-- lyxal-test: assertions
-- Connecteur MailerLite (lot C9 a) : opérations déclarées jouées sous l'identité sans droits des
-- fonctions de connecteurs : abonné créé, pages
-- par numéro et par curseur, secret d'une étape webhook et adresses d'aperçu déclarés retirés,
-- webhook signé.
-- connecteurs: mailerlite
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_mailerlite();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "mailerlite" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 61 AND array::len($pkg.header.services) = 5
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 28
        AND $pkg.header.auth == [{ kind: "bearer", apply: "bearer" }] AND $pkg.header.test.operation = "group_list" AND !$pkg.header.whoami
        AND $pkg.header.base_url = "https://connect.mailerlite.com/api" AND $pkg.header.hosts == { exact: ["connect.mailerlite.com"], suffixes: [] }
        AND $pkg.header.triggers == [{ id: "events", kind: "webhook_manual", verification: "hmac", signature: { header: "signature", algorithm: "sha256", encoding: "hex", content: "body" }, secret: "supplied", labels: { name: "connect.mailerlite.events" } }]
        AND fn::connect_trigger_problems($pkg.header.triggers[0]) == []
        -- Secret et adresse d'une étape webhook, aperçus ouverts sans connexion
        AND array::all(["automation_list", "automation_get", "automation_run_list"], |$id| ($op($id)).output.redact CONTAINSALL ["secret", "url", "preview_url"])
        AND array::all(["campaign_list", "subscriber_activity_list"], |$id| ($op($id)).output.redact CONTAINS "preview_url")
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_list", "batch_run", "automation_step_create"];
};

-- test: opérations déclarées : abonné créé, pages par numéro et par curseur, entrées et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_mailerlite().operations, |$o| $o.id = $id);
    LET $ask = |$o: object, $given: object, $page: any| fn::connect_declared_request($o, { input: $given, config: {}, account: {}, page: $page, language: "fr" });
    LET $read = |$o: object, $given: object, $status: int, $headers: object, $body: any| fn::connect_declared_response($o, { response: { status: $status, headers: $headers, body: $body }, input: $given, language: "fr" });
    LET $create = $op("subscriber_upsert");
    LET $new = { email: "personne@exemple.test", fields: { name: "Camille" }, groups: ["42"], status: "active" };
    LET $sent = $ask($create, $new, NONE);
    LET $groups = $op("group_list");
    LET $page = $read($groups, { limit: 2 }, 200, {}, { data: [{ id: "1" }, { id: "2" }], meta: { total: 3 } });
    LET $people = $op("subscriber_list");
    LET $first = $read($people, {}, 200, {}, { data: [{ id: "1" }], meta: { next_cursor: "suite" } });
    RETURN fn::connect_input_check($new, $create.input).valid
        AND $sent.method = "POST" AND $sent.path == ["subscribers"] AND $sent.body.json == $new
        AND $page.data == { output: { items: [{ id: "1" }, { id: "2" }] }, next: { page: 2 } } AND ($ask($groups, { limit: 2 }, $page.data.next)).query == { limit: "2", page: "2" }
        AND !($read($groups, { limit: 2 }, 200, {}, { data: [{ id: "1" }, { id: "2" }], meta: { total: 2 } })).data.next
        AND ($ask($people, { filter_status: "active,junk" }, $first.data.next)).query == { "filter[status]": "active,junk", cursor: "suite" }
        AND !($read($people, {}, 200, {}, { data: [{ id: "1" }], meta: { next_cursor: NULL } })).data.next
        -- Taille de page par défaut : la suite d'une liste par numéro en dépend
        AND $groups.input.fields.limit.default = 1000
        AND !fn::connect_input_check({ email: "personne" }, $create.input).valid
        AND !fn::connect_input_check(object::extend($new, { status: "inconnu" }), $create.input).valid
        AND ($read($create, {}, 422, {}, { message: "personne@exemple.test", errors: { email: ["x"] } })).error.details == { status: 422 };
};
