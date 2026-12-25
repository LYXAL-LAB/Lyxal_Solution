-- lyxal-test: assertions
-- Connecteur Klaviyo (lot C11 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; opérations déclarées, champs secrets
-- retirés et opérations exclues.
-- connecteurs: klaviyo
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_klaviyo();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "klaviyo" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 234 AND array::len($pkg.header.services) = 20
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 128
        AND $pkg.header.test.operation = "account_whoami" AND $pkg.header.whoami.operation = "account_whoami"
        AND ($op("account_whoami")).functions == { request: true, response: true } AND ($op("account_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[0].token_template = "Klaviyo-API-Key {token}" AND $pkg.header.auth[1].pkce = "S256"
        -- Adresse et en-têtes d'une action webhook, adresse d'un webhook : jamais rendus
        AND ($op("flow_action_get")).output.redact CONTAINS "headers"
        AND ($op("webhook_get")).output.redact CONTAINS "endpoint_url"
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_update", "flow_create", "flow_action_create", "flow_action_update"];
};

-- test: opérations déclarées : corps JSON:API, en-tête revision, page suivante, refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_klaviyo().operations, |$o| $o.id = $id);
    LET $list = $op("profile_list");
    LET $sent = fn::connect_declared_request($list, { input: {}, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ type: "profile", id: "a" }], links: { next: "https://a.klaviyo.com/api/profiles?page%5Bcursor%5D=suite" } } }, input: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($list, { response: { status: 400, headers: {}, body: { errors: [{ code: "invalid", detail: "personne@exemple.test" }] } }, input: {}, language: "fr" });
    LET $profile = { type: "profile", attributes: { email: "camille@exemple.test" } };
    RETURN $sent.path == ["api", "profiles"] AND $sent.headers.revision = "2026-10-15"
        AND $page.data.next.url = "https://a.klaviyo.com/api/profiles?page%5Bcursor%5D=suite"
        AND $refused.error.details == { status: 400, provider_code: "invalid" }
        -- Consentement : un seul profil par appel, la réponse ne rendant aucun résultat par profil
        AND fn::connect_input_check({ profiles: { data: [$profile] } }, ($op("profile_suppress")).input).valid
        AND !fn::connect_input_check({ profiles: { data: [$profile, $profile] } }, ($op("profile_suppress")).input).valid;
};

-- test: account_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_klaviyo_v0_account_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { data: [{ type: "account", id: $id, attributes: { contact_information: { organization_name: $name } } }] };
    RETURN fn::connect_op_klaviyo_v0_account_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["api", "accounts"], headers: { revision: "2026-10-15" }, auth: "default" }
        AND ($call(200, {}, $doc("AbC123", "Camille Exemple"))).data == { output: { account_id: "AbC123", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("AbC123", NONE))).data.output.account_label = "AbC123"
        AND ($call(200, {}, $doc("AbC123", string::repeat("x", 201)))).data.output.account_label = "AbC123"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_klaviyo_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
