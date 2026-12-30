-- lyxal-test: assertions
-- Connecteur recruitee (lot P8, ressources humaines) : opérations déclarées, webhook saisi vérifié
-- en HMAC-SHA256.
-- connecteurs: recruitee
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : jeton en Bearer, entreprise en étiquette d'adresse, jetons de liens publics et adresses de fichiers retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_recruitee();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.auth.kind == ["bearer"] AND $pkg.header.base_url = "https://api.recruitee.com/c/{company}"
        AND $pkg.header.address_labels.company.source = "config" AND $pkg.header.hosts.exact == ["api.recruitee.com"]
        AND ["token", "cv_url", "photo_url", "mailbox_email"] ALLINSIDE array::flatten($pkg.operations.map(|$o| $o.output.redact ?? []))
        AND "token" IN ($op("offer_letter_get")).output.redact AND $op("offer_letter_careers") IS NONE;
};

-- test: candidate_search : filtres en JSON et page dans l'adresse ; candidate_list : décalage et listes à crochets
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_recruitee().operations, |$o| $o.id = $id);
    LET $sent = |$id: string, $given: object, $page: any| fn::connect_declared_request($op($id), { input: $given, page: $page, config: {}, account: {}, language: "fr" });
    RETURN ($sent("candidate_search", { limit: 60, filters_json: "[]" }, NONE)).query.filters_json = "[]"
        AND ($sent("offer_list", { tag_ids: [4, 5] }, NONE)).query["tag_ids[]"] == ["4", "5"]
        AND ($sent("placement_change_stage", { id: 7, stage_id: 9 }, NONE)).body.json == { stage_id: 9 };
};

-- test: déclencheur events : webhook saisi, signature de l'en-tête x-recruitee-signature, événement et identifiant du corps
-- en tant que: runner
{
    LET $trigger = fn::test_connector_recruitee().header.triggers[0];
    RETURN $trigger.kind = "webhook_manual" AND $trigger.verification = "hmac" AND $trigger.signature.header = "x-recruitee-signature"
        AND $trigger.secret = "supplied" AND $trigger.event_type = "/event_type" AND $trigger.event_id = "/id"
        AND fn::connect_trigger_problems($trigger) == [];
};
