-- lyxal-test: assertions
-- Connecteur ups (lot P11, expédition) : opérations déclarées seulement.
-- connecteurs: ups
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : consultations en POST lues comme des lectures ; Quantum View et engagements en écritures ; environnement d'essai
-- en tant que: runner
{
    LET $pkg = fn::test_connector_ups();
    LET $effect = |$id: string| array::first(array::filter($pkg.operations, |$o| $o.id = $id)).effect;
    RETURN $effect("rate_get") = "read" AND $effect("label_recover") = "read" AND $effect("address_validate") = "read"
        AND $effect("quantum_view_events_read") = "write" AND $effect("shipment_create") = "write" AND $effect("intercept_redirect") = "write"
        AND $pkg.header.address_labels.environment.hosts.test.api = "wwwcie.ups.com"
        AND !string::contains(<string> $pkg.operations, "CreditCard") AND !string::contains(<string> $pkg.operations, "ChargeCard");
};

-- test: suivi : en-têtes demandés posés ; code du refus lu dans la liste des erreurs, sans sa phrase
-- en tant que: runner
{
    LET $track = array::find(fn::test_connector_ups().operations, |$o| $o.id = "tracking_get");
    LET $entries = { inquiry_number: "1Z999AA10123456784", trans_id: "essai-1" };
    LET $request = fn::connect_declared_request($track, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($track, { response: { status: 400, headers: {}, body: { response: { errors: [{ code: "151018", message: "phrase du service" }] } } }, input: $entries, language: "fr" });
    RETURN $request.path = ["track", "v1", "details", "1Z999AA10123456784"]
        AND $request.headers == { transactionsrc: "lyxal", transid: "essai-1" }
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND !string::contains(<string> $refused, "phrase du service");
};
