-- lyxal-test: assertions
-- Connecteur http (HTTP générique) : la fonction de requête ne donne qu'un chemin relatif à
-- l'adresse de base de la connexion (jamais un hôte), la fonction de réponse rend statut,
-- en-têtes et corps ; joués sous l'identité sans droits des fonctions de connecteurs. L'adresse
-- choisie elle-même est contrôlée par fn::connect_operation_prepare (tests/execution.test.surql)
-- et par lyxal_outbound (essais Rust).
-- connecteurs: http
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : adresse choisie, moyens d'authentification, opération request (écriture)
-- en tant que: runner
{
    LET $pkg = fn::test_connector_http();
    LET $data = object::extend($pkg.header, { operations: $pkg.operations });
    RETURN $data.id = "http" AND $data.destination = "user_chosen" AND $data.base_url IS NONE
        AND $data.auth.kind == ["none", "bearer", "basic", "api_key_header", "api_key_query", "oauth2_code", "oauth2_client_credentials"]
        -- Adresses OAuth jamais déclarées : saisies dans l'application propre de chaque connexion
        AND array::all(array::filter($data.auth, |$a| string::starts_with($a.kind, "oauth2_")), |$a| $a.token_url IS NONE AND $a.authorize_url IS NONE AND $a.revoke_url IS NONE)
        AND $data.operations.id == ["request"] AND $data.operations[0].effect = "write" AND $data.test.operation = "request";
};

-- test: request : requête d'essai (GET sur l'adresse de base), requête complète (segments, paramètres, en-têtes, corps JSON)
-- en tant que: runner
RETURN fn::connect_op_http_v0_request_request({ input: { method: "GET", query: {}, headers: {} }, config: { base_url: "https://api.exemple.fr" }, account: {}, language: "fr" })
        == { method: "GET", path: [], query: {}, headers: { accept: "application/json" }, auth: "default" }
    AND fn::connect_op_http_v0_request_request({ input: { method: "POST", path: "/v2//commandes/42/", query: { tri: "date" }, headers: { "x-trace": "t1" }, body: { quantite: 3 } }, config: {}, account: {}, language: "fr" })
        == {
            method: "POST",
            path: ["v2", "commandes", "42"],
            query: { tri: "date" },
            headers: { accept: "application/json", "x-trace": "t1" },
            body: { json: { quantite: 3 } },
            auth: "default"
        };

-- test: request : réponse rendue telle quelle ; identifiants refusés ; débit ; panne ; autre refus
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_http_v0_request_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    RETURN ($call(201, { "content-type": "application/json" }, { id: 7 })).data == { output: { status: 201, headers: { "content-type": "application/json" }, body: { id: 7 } } }
        AND ($call(403, {}, "interdit")).error.code == "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(429, { "retry-after": "3" }, {})).error.details == { status: 429, retry_after: "3" }
        AND ($call(502, {}, {})).error.code == "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(404, {}, {})).error.details == { status: 404 };
};
