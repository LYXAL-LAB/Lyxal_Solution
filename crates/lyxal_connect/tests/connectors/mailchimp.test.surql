-- lyxal-test: assertions
-- Connecteur Mailchimp (lot C8 b) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; centre
-- de données en étiquette d'adresse, contenu d'une campagne, liens personnels déclarés retirés,
-- webhook signé.
-- connecteurs: mailchimp
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_mailchimp();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "mailchimp" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 288 AND array::len($pkg.header.services) = 10
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 144
        AND $pkg.header.test.operation = "account_whoami" AND $pkg.header.whoami.operation = "account_whoami"
        AND ($op("account_whoami")).functions == { request: true, response: true } AND ($op("account_whoami")).http IS NONE
        AND $pkg.header.hosts == { exact: ["login.mailchimp.com"], suffixes: ["api.mailchimp.com"] }
        AND $pkg.header.base_url = "https://{dc}.api.mailchimp.com/3.0" AND $pkg.header.address_labels.dc.source = "config"
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].pkce = "none"
        AND $pkg.header.triggers[0].signature == { header: "x-mailchimp-signature", content: "timestamp.body", list: { timestamp: "t", signature: "v1" } }
        AND $pkg.header.triggers[0].body_format = "form"
        -- Identifiant des liens personnels, partage d'un rapport, adresses de paiement et de rappel
        AND ($op("list_member_add")).output.redact CONTAINS "unique_email_id"
        AND array::all(["campaign_report_list", "campaign_report_get"], |$id| ($op($id)).output.redact CONTAINSALL ["share_url", "share_password"])
        AND array::all(["list_webhook_list", "list_webhook_get"], |$id| ($op($id)).output.redact CONTAINS "url")
        AND $pkg.operations.id CONTAINSNONE ["list_webhook_create", "list_webhook_add", "batch_create"];
};

-- test: opérations déclarées : contact ajouté, contenu long, page suivante, entrées refusées
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_mailchimp().operations, |$o| $o.id = $id);
    LET $add = $op("list_member_add");
    LET $member = { list_id: "a1", email_address: "personne@exemple.test", status: "subscribed" };
    LET $sent = fn::connect_declared_request($add, { input: $member, config: {}, account: {}, language: "fr" });
    LET $content = $op("campaign_content_set");
    LET $list = $op("list_list");
    LET $asked = { count: 1 };
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { lists: [{ id: "a1" }], total_items: 2 } }, input: $asked, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $page.data.next, language: "fr" });
    RETURN $sent.path == ["lists", "a1", "members"] AND $sent.body.json == { email_address: "personne@exemple.test", status: "subscribed" }
        AND !fn::connect_input_check(object::extend($member, { status: "inconnu" }), $add.input).valid
        AND fn::connect_input_check({ campaign_id: "c1", html: string::repeat("x", 100000) }, $content.input).valid
        AND $page.data.next.offset != NONE AND $second.query.offset = "1" AND $second.query.count = "1";
};

-- test: account_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_mailchimp_v0_account_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { account_id: $id, account_name: $name, email: "personne@exemple.test" };
    RETURN fn::connect_op_mailchimp_v0_account_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", url: "/3.0/?fields=account_id%2Caccount_name", auth: "default" }
        AND ($call(200, {}, $doc("AAAA", "Camille Exemple"))).data == { output: { account_id: "AAAA", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("AAAA", NONE))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc("AAAA", string::repeat("x", 201)))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 65), "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_mailchimp_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
