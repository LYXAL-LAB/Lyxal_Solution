-- lyxal-test: assertions
-- Connecteur jours_feries (lot C2, administration ouverte) : connecteur entièrement déclaré (aucune
-- fonction propre) ; jours fériés par zone et par année ; zone metropole par défaut (réglages [inputs.defaults]) pour l'essai sans entrée, extension .json jointe au dernier segment.
-- connecteurs: jours_feries
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_jours_feries();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "jours_feries" AND $pkg.header.base_url = "https://calendrier.api.gouv.fr/jours-feries"
        AND $pkg.header.auth.kind == ["none"] AND $pkg.header.auth[0].apply = "none"
        AND $pkg.header.test.operation = "holiday_zone_list" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 2
        AND array::all($pkg.operations, |$o| $o.effect = "read")
        AND ($op("holiday_zone_list")).input.fields IS NOT NONE
        AND ($op("holiday_zone_list")).input.fields.zone.default = "metropole";
};

-- test: opérations déclarées : zone par défaut (contrôle des entrées par le Core), année, refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_jours_feries().operations, |$o| $o.id = $id);
    LET $schema = ($op("holiday_zone_list")).input;
    LET $default = fn::validation_object_execute({}, $schema, 20);
    LET $unknown = fn::validation_object_execute({ zone: "atlantide" }, $schema, 20);
    LET $zone = fn::connect_declared_request($op("holiday_zone_list"), { input: $default.value, config: {}, account: {}, language: "fr" });
    LET $year = fn::connect_declared_request($op("holiday_year_list"), { input: { zone: "alsace-moselle", annee: 2026 }, config: {}, account: {}, language: "fr" });
    LET $absent = fn::connect_declared_response($op("holiday_year_list"), { response: { status: 404, headers: {}, body: { message: "Not Found" } }, input: {}, language: "fr" });
    RETURN $default.valid AND $default.value.zone = "metropole" AND $unknown.valid = false
        AND $zone.path == ["metropole.json"] AND $year.path == ["alsace-moselle", "2026.json"]
        AND $absent.error.code = "CONNECT_REMOTE_REJECTED";
};
