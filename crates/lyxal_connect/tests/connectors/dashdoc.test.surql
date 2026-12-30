-- lyxal-test: assertions
-- Connecteur dashdoc (lot P6, terrain) : opérations déclarées, adresse par environnement et
-- déclencheur à jeton partagé.
-- connecteurs: dashdoc
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : gabarit de l'en-tête, environnements, déclencheur saisi chez Dashdoc
-- en tant que: runner
{
    LET $pkg = fn::test_connector_dashdoc();
    LET $trigger = $pkg.header.triggers[0];
    RETURN $pkg.header.base_url = "https://{environment.api}/api/v4" AND $pkg.header.auth[0].token_template = "Token {token}"
        AND $pkg.header.address_labels.environment.default = "production" AND $pkg.header.address_labels.environment.hosts.sandbox.api = "sandbox.dashdoc.eu"
        AND $trigger.kind = "webhook_manual" AND $trigger.verification = "shared_token" AND $trigger.signature.header = "authorization"
        AND array::len($pkg.operations) = 169;
};

-- test: transport_list : page suivante par l'adresse rendue, fin sans adresse, plusieurs statuts à virgules, code d'invitation retiré
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_dashdoc().operations, |$o| $o.id = "transport_list");
    LET $read = |$next: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { count: 1, next: $next, previous: NULL, results: [{ uid: "a" }] } }, input: {}, language: "fr" });
    RETURN ($read("https://api.dashdoc.eu/api/v4/transports/?page=2")).data.next IS NOT NONE AND ($read(NULL)).data.next IS NONE
        AND ($read(NULL)).data.output.transports == [{ uid: "a" }]
        AND (fn::connect_input_check({ status_in: "done,invoiced", updated_gte: "2026-12-01T00:00:00Z" }, $op.input)).valid
        AND "invite_code" IN $op.output.redact;
};

-- test: transport_get : identifiant de Dashdoc ou de l'appelant ; barre oblique finale ; erreur sans le texte du service
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_dashdoc().operations, |$o| $o.id = "transport_get");
    LET $refused = fn::connect_declared_response($op, { response: { status: 403, headers: {}, body: { detail: "texte" } }, input: {}, language: "fr" });
    RETURN (fn::connect_input_check({ uid_or_remote_id: "ERP-5678", lookup_field: "remote_id" }, $op.input)).valid
        AND $op.http.trailing_slash = true AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 403 };
};
