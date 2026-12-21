-- lyxal-test: assertions
-- Connecteur mon_entreprise (lot C2, administration ouverte) : connecteur entièrement déclaré (aucune
-- fonction propre) ; règles publicodes et évaluations des simulateurs de l'Urssaf ; évaluations par POST en lecture.
-- connecteurs: mon_entreprise
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_mon_entreprise();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "mon_entreprise" AND $pkg.header.base_url = "https://mon-entreprise.urssaf.fr/api/v1"
        AND $pkg.header.auth.kind == ["none"] AND $pkg.header.auth[0].apply = "none"
        AND $pkg.header.test.operation = "rule_list" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 6
        AND array::all($pkg.operations, |$o| $o.effect = "read")
        AND ($op("rule_list")).input.fields IS NOT NONE
        AND ($op("evaluate")).http.method = "POST" AND ($op("model_evaluate")).http.method = "POST";
};

-- test: opérations déclarées : évaluation, règle, refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_mon_entreprise().operations, |$o| $o.id = $id);
    LET $evaluate = fn::connect_declared_request($op("evaluate"), { input: { body: { situation: { "salarié . contrat . salaire brut": "3000 €/mois" }, expressions: ["salarié . coût total employeur"] } }, config: {}, account: {}, language: "fr" });
    LET $rule = fn::connect_declared_request($op("rule_get"), { input: { rule: "salarié . coût total employeur" }, config: {}, account: {}, language: "fr" });
    LET $model = fn::connect_declared_request($op("model_rule_list"), { input: { modele: "ti" }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op("rule_get"), { response: { status: 400, headers: {}, body: { error: { message: "Règle inconnue" } } }, input: {}, language: "fr" });
    RETURN $evaluate.method = "POST" AND $evaluate.path == ["evaluate"] AND $evaluate.body.json.expressions[0] = "salarié . coût total employeur"
        AND $rule.path == ["rules", "salarié . coût total employeur"] AND $model.path == ["modeles", "ti", "rules"]
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED";
};
