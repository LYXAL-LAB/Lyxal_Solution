-- lyxal-test: assertions
-- Connecteur bdnb (lot C3, comptes gratuits) : connecteur entièrement déclaré (aucune fonction
-- propre) ; Base de données nationale des bâtiments (CSTB), API BDNB Open, accès libre sans compte ; tables PostgREST.
-- connecteurs: bdnb
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_bdnb();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "bdnb" AND $pkg.header.base_url = "https://api.bdnb.io/v1/bdnb"
        AND $pkg.header.auth.kind == ["none"] AND $pkg.header.auth[0].apply = "none"
        AND $pkg.header.test.operation = "metadata_fournisseur_list" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 53
        AND array::all($pkg.operations, |$o| $o.effect = "read")
        AND ($op("batiment_groupe_list")).pagination.style = "offset_limit";
};

-- test: opérations déclarées : filtres « opérateur.valeur », page suivante par décalage, décalage refusé
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_bdnb().operations, |$o| $o.id = $id);
    LET $list = $op("batiment_groupe_dvf_open_representatif_list");
    LET $request = fn::connect_declared_request($list, { input: { code_departement_insee: "eq.75", date_mutation: "gte.2020-01-01", limit: 2, offset: 0 }, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: [{ batiment_groupe_id: "a" }, { batiment_groupe_id: "b" }] }, input: { limit: 2 }, language: "fr" });
    LET $bad = fn::connect_input_check({ offset: -1 }, $list.input);
    RETURN $request.method = "GET" AND $request.path == ["donnees", "batiment_groupe_dvf_open_representatif"]
        AND $request.query.code_departement_insee = "eq.75" AND $request.query.date_mutation = "gte.2020-01-01"
        AND $request.query.limit = "2" AND $request.query.offset = "0"
        AND $page.ok AND $page.data.next.offset = 2
        AND !$bad.valid;
};
