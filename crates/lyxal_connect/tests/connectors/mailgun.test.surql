-- lyxal-test: assertions
-- Connecteur Mailgun (lot C10 b) : opérations déclarées jouées sous l'identité sans droits des
-- fonctions de connecteurs ; message envoyé en formulaire, listes suivies par l'adresse rendue
-- jusqu'à la page vide, région choisie, mot de passe SMTP et adresses d'un message conservé retirés.
-- connecteurs: mailgun
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, régions, essai, services, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_mailgun();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "mailgun" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 118 AND array::len($pkg.header.services) = 9
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 44
        AND $pkg.header.auth.kind == ["basic"] AND $pkg.header.test.operation = "domain_list" AND !$pkg.header.whoami AND !$pkg.header.triggers
        AND $pkg.header.base_url = "https://{region.api}"
        AND $pkg.header.address_labels.region.hosts == { eu: { api: "api.eu.mailgun.net" }, us: { api: "api.mailgun.net" } }
        AND !$pkg.header.address_labels.region.default
        -- Mot de passe SMTP et adresse d'archivage d'un domaine, adresses d'un événement
        AND array::all(["domain_list", "domain_get", "domain_create"], |$id| ($op($id)).output.redact CONTAINSALL ["smtp_password", "archive_to"])
        AND ($op("event_list")).output.redact CONTAINS "url"
        AND !($op("domain_create")).input.fields.smtp_password AND !($op("domain_create")).input.fields.archive_to
        AND !($op("message_send")).input.fields.o_archive_to
        -- Webhooks, clés d'API, identifiants SMTP, utilisateurs, réacheminements, messages conservés
        AND array::is_empty(array::filter($pkg.operations, |$o| $o.http.path CONTAINSANY ["webhooks", "keys/public", "credentials", "users", "ip_whitelist", "forwards", "routes", "signing_key"] OR $o.http.path[1] = "keys"));
};

-- test: message_send : plusieurs destinataires en un texte, variables d'un envoi groupé, refus
-- en tant que: runner
{
    LET $send = array::find(fn::test_connector_mailgun().operations, |$o| $o.id = "message_send");
    LET $given = {
        domain_name: "courriel.exemple.test", from: "Atelier <atelier@exemple.test>", to: "camille@exemple.test, claude@exemple.test",
        subject: "Avis", text: "Bonjour %recipient.prenom%", recipient_variables: "{\"camille@exemple.test\":{\"prenom\":\"Camille\"}}", o_tag: "avis", o_testmode: "yes"
    };
    LET $sent = fn::connect_declared_request($send, { input: $given, config: { region: "eu" }, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($send, { response: { status: 400, headers: {}, body: { message: "personne@exemple.test" } }, input: $given, language: "fr" });
    RETURN fn::connect_input_check($given, $send.input).valid AND $send.effect = "write"
        AND $sent.method = "POST" AND $sent.path == ["v3", "courriel.exemple.test", "messages"]
        AND $sent.body.form == {
            from: "Atelier <atelier@exemple.test>", to: "camille@exemple.test, claude@exemple.test", subject: "Avis", text: "Bonjour %recipient.prenom%",
            "o:tag": "avis", "o:testmode": "yes", "recipient-variables": "{\"camille@exemple.test\":{\"prenom\":\"Camille\"}}"
        }
        AND !fn::connect_input_check(object::remove($given, "to"), $send.input).valid
        AND !fn::connect_input_check(object::extend($given, { to: ["camille@exemple.test"] }), $send.input).valid
        AND fn::connect_input_check(object::extend($given, { to: string::repeat("camille@exemple.test, ", 1000) + "claude@exemple.test" }), $send.input).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 400 };
};

-- test: event_list : pages suivies par l'adresse rendue, fin à la page vide, adresses retirées
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_mailgun().operations, |$o| $o.id = "event_list");
    LET $asked = { domain_name: "courriel.exemple.test", limit: 2, event: "delivered" };
    LET $suite = "https://api.eu.mailgun.net/v3/courriel.exemple.test/events/suite";
    LET $answer = |$items: array| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { items: $items, paging: { next: $suite, previous: $suite, first: $suite, last: $suite } } }, input: $asked, language: "fr" });
    LET $page = $answer([{ id: "e1" }, { id: "e2" }]);
    LET $first = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $page.data.next, language: "fr" });
    RETURN fn::connect_input_check($asked, $list.input).valid
        AND $first.path == ["v3", "courriel.exemple.test", "events"] AND $first.query == { limit: "2", event: "delivered" }
        AND $page.data.output == { events: [{ id: "e1" }, { id: "e2" }] } AND $page.data.next == { url: $suite }
        AND $second.url = $suite AND !$second.query
        -- Mailgun rend encore une adresse suivante après la dernière page
        AND !($answer([])).data.next;
};

-- test: domain_list : pages par décalage jusqu'au total rendu
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_mailgun().operations, |$o| $o.id = "domain_list");
    LET $next = |$given: object, $total: int| (fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { total_count: $total, items: [{ name: "a.test" }, { name: "b.test" }] } }, input: $given, language: "fr" })).data.next;
    RETURN $next({ limit: 2 }, 3) == { skip: 2 } AND !$next({ limit: 2 }, 2) AND !$next({ limit: 2, skip: 2 }, 4);
};
