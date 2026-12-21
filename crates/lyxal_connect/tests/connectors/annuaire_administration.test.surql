-- lyxal-test: assertions
-- Connecteur annuaire_administration (lot C2, administration ouverte) : connecteur entièrement déclaré (aucune
-- fonction propre) ; portail Opendatasoft (Annuaire de l'administration), API Explore v2.1 en lecture (exports exclus).
-- connecteurs: annuaire_administration
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_annuaire_administration();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "annuaire_administration" AND $pkg.header.base_url = "https://api-lannuaire.service-public.gouv.fr/api/explore/v2.1"
        AND $pkg.header.auth.kind == ["none"] AND $pkg.header.auth[0].apply = "none"
        AND $pkg.header.test.operation = "dataset_list" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 7
        AND array::all($pkg.operations, |$o| $o.effect = "read")
        AND ($op("dataset_list")).input.fields IS NOT NONE
        AND ($op("record_list")).pagination.style = "offset_limit";
};

-- test: opérations déclarées : enregistrements d'un jeu, page suivante par décalage, refus, débit
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_annuaire_administration().operations, |$o| $o.id = $id);
    LET $list = $op("record_list");
    LET $request = fn::connect_declared_request($list, { input: { dataset_id: "jeu-essai", where: "annee = 2025", limit: 20 }, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { total_count: 45, results: [{ id: 1 }, { id: 2 }] } }, input: { limit: 2 }, language: "fr" });
    LET $absent = fn::connect_declared_response($list, { response: { status: 404, headers: {}, body: { error_code: "UnknownDatasetError", message: "Unknown dataset" } }, input: {}, language: "fr" });
    LET $throttled = fn::connect_declared_response($list, { response: { status: 429, headers: {}, body: { error_code: "TooManyRequests" } }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["catalog", "datasets", "jeu-essai", "records"]
        AND $request.query.where = "annee = 2025" AND $request.query.limit = "20"
        AND $page.ok AND array::len($page.data.output.records) = 2 AND $page.data.next IS NOT NONE
        AND $absent.error.code = "CONNECT_REMOTE_REJECTED" AND $throttled.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};
