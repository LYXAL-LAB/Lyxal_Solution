-- lyxal-test: assertions
-- Connecteur mapotempo (lot P6, terrain) : opérations déclarées, corps JSON tirés d'une description
-- de formulaires à crochets.
-- connecteurs: mapotempo
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : clé telle quelle dans Authorization, clé d'un utilisateur ni rendue ni saisie
-- en tant que: runner
{
    LET $pkg = fn::test_connector_mapotempo();
    LET $user = array::find($pkg.operations, |$o| $o.id = "user_update");
    RETURN $pkg.header.base_url = "https://app.mapotempo.com/api" AND $pkg.header.auth[0].token_template = "{token}"
        AND $pkg.header.triggers IS NONE AND array::len($pkg.operations) = 182
        AND "api_key" IN $user.output.redact AND $user.input.fields.api_key IS NONE;
};

-- test: visit_update : quantités en liste d'objets, référence de l'appelant à la place d'un identifiant
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_mapotempo().operations, |$o| $o.id = "visit_update");
    LET $check = |$quantities: any| fn::connect_input_check({ destination_id: "ref:D-1", id: "ref:V-1", quantities: $quantities }, $op.input).valid;
    RETURN $check([{ deliverable_unit_id: "ref:palette", quantity: 2.5 }]) AND !$check([{ inconnu: 1 }]) AND !$check("2");
};

-- test: visit_search : suite par décalage jusqu'à la page vide ; erreur sans le texte du service
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_mapotempo().operations, |$o| $o.id = "visit_search");
    LET $read = |$items: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { data: $items } }, input: { limit: 2 }, page: { offset: 2 }, language: "fr" });
    LET $refused = fn::connect_declared_response($op, { response: { status: 403, headers: {}, body: { message: "texte" } }, input: { limit: 2 }, language: "fr" });
    RETURN <int> ($read([{ id: 1 }, { id: 2 }])).data.next.offset = 4 AND ($read([])).data.next IS NONE
        AND ($read([{ id: 1 }])).data.output.visits == [{ id: 1 }]
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 403 };
};
