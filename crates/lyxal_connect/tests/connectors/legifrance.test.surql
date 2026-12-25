-- lyxal-test: assertions
-- Connecteur legifrance (lot C3, comptes gratuits) : connecteur entièrement déclaré (aucune fonction
-- propre) ; API Légifrance de la DILA (PISTE), connexion d'application OAuth 2.0 client_credentials ; lectures en POST.
-- connecteurs: legifrance
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_legifrance();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "legifrance" AND $pkg.header.base_url = "https://{environment.api}/dila/legifrance/lf-engine-app"
        -- Production par défaut ; environnement de test : hôtes écrits dans le paquet
        AND $pkg.header.address_labels.environment == { source: "config", default: "production", hosts: { production: { api: "api.piste.gouv.fr", oauth: "oauth.piste.gouv.fr" }, sandbox: { api: "sandbox-api.piste.gouv.fr", oauth: "sandbox-oauth.piste.gouv.fr" } } }
        AND $pkg.header.auth.kind == ["oauth2_client_credentials"] AND $pkg.header.auth[0].apply = "bearer"
        AND $pkg.header.test.operation = "consult_ping_get" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 61
        AND $pkg.header.auth[0].token_url = "https://{environment.oauth}/api/oauth/token"
        AND array::all($pkg.operations, |$o| $o.effect = "read");
};

-- test: opérations déclarées : lecture en POST à corps JSON, refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_legifrance().operations, |$o| $o.id = $id);
    LET $ping = $op("consult_ping_get");
    LET $request = fn::connect_declared_request($ping, { input: {}, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($ping, { response: { status: 401, headers: {}, body: { error: "invalid_token" } }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["consult", "ping"]
        AND array::len(array::filter(fn::test_connector_legifrance().operations, |$o| $o.http.method = "POST")) = 52
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_AUTH_FAILED";
};
