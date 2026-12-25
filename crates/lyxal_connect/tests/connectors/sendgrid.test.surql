-- lyxal-test: assertions
-- Connecteur SendGrid (lot C10 a) : aucune fonction propre ; courriel envoyé, listes suivies par rang et
-- par adresse complète, adresse du fichier d'erreurs d'un ajout de contacts déclarée retirée.
-- connecteurs: sendgrid
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_sendgrid();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "sendgrid" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 187 AND array::len($pkg.header.services) = 11 AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 100
        AND $pkg.header.test.operation = "scope_list" AND !$pkg.header.whoami
        AND $pkg.header.auth.kind == ["bearer"] AND $pkg.header.base_url = "https://{region.api}" AND $pkg.header.address_labels.region.hosts == { eu: { api: "api.eu.sendgrid.com" }, global: { api: "api.sendgrid.com" } } AND !$pkg.header.triggers
        AND array::all($pkg.operations, |$o| !$o.functions)
        -- Clés d'API, sous-utilisateurs, coéquipiers, webhooks et action au nom d'un sous-utilisateur
        AND array::all($pkg.operations, |$o| object::keys($o.input.fields) CONTAINSNONE ["on_behalf_of", "password"])
        AND array::all($pkg.operations, |$o| !string::contains($o.id, "api_key") AND !string::contains($o.id, "subuser") AND !string::contains($o.id, "teammate") AND !string::contains($o.id, "webhook"))
        AND ($op("contact_import_get")).output.redact == ["errors_url"];
};

-- test: opérations déclarées : requêtes, listes suivies, entrées et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_sendgrid().operations, |$o| $o.id = $id);
    LET $ask = |$o: object, $given: object, $page: any| fn::connect_declared_request($o, { input: $given, config: {}, account: {}, page: $page, language: "fr" });
    LET $read = |$o: object, $given: object, $status: int, $body: any| fn::connect_declared_response($o, { response: { status: $status, headers: {}, body: $body }, input: $given, language: "fr" });
    LET $send = $op("email_send");
    LET $given = { personalizations: [{ to: [{ email: "camille@exemple.test" }] }], from: { email: "atelier@exemple.test" }, subject: "Avis", content: [{ type: "text/plain", value: "Bonjour" }] };
    LET $sent = $ask($send, $given, NONE);
    LET $list = $op("list_list");
    -- Recherche en POST : la deuxième page renvoie les filtres
    LET $filters = { status: ["draft", "scheduled"], categories: ["shoes"] };
    LET $second = $ask($op("singlesend_search"), $filters, { url: "https://api.eu.sendgrid.com/v3/marketing/singlesends/search?page_token=suite" });
    LET $page = $read($list, {}, 200, { result: [{ id: "a" }], _metadata: { next: "https://api.sendgrid.com/v3/marketing/lists?page_token=suite" } });
    RETURN fn::connect_input_check($given, $send.input).valid
        AND $sent.method = "POST" AND $sent.path == ["v3", "mail", "send"] AND $sent.body.json == $given
        AND ($read($send, $given, 202, "")).ok
        AND $page.data == { output: { lists: [{ id: "a" }] }, next: { url: "https://api.sendgrid.com/v3/marketing/lists?page_token=suite" } }
        AND !($read($list, {}, 200, { result: [], _metadata: {} })).data.next
        AND $second == { method: "POST", headers: {}, auth: "default", url: "https://api.eu.sendgrid.com/v3/marketing/singlesends/search?page_token=suite", body: { json: $filters } }
        AND !fn::connect_input_check({ subject: "Avis" }, $send.input).valid
        AND ($read($send, $given, 400, { errors: [{ message: "personne@exemple.test" }] })).error.details == { status: 400 };
};
