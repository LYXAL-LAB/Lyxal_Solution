-- lyxal-test: assertions
-- Connecteur dropbox_sign (lot P14) : demandes de signature, modèles et fax.
-- connecteurs: dropbox_sign
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: account_whoami : identifiant et nom seulement ; réponse sans identifiant refusée
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_dropbox_sign_v0_account_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    RETURN (fn::connect_op_dropbox_sign_v0_account_whoami_request({ input: {} })).path == ["account"]
        AND ($read(200, { account: { account_id: "compte-exemple", email_address: "personne@exemple.test" } })).data.output == { account_id: "compte-exemple", account_label: "compte-exemple" }
        AND array::all([NONE, {}, [], { account: { account_id: 12 } }], |$b: any| ($read(200, $b)).error.code = "CONNECT_RESPONSE_INVALID")
        AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: données : adresse de signature retirée, code d'accès d'un signataire refusé en entrée, aucun parcours embarqué
-- en tant que: runner
{
    LET $ops = (fn::test_connector_dropbox_sign()).operations;
    LET $op = |$id: string| array::first(array::filter($ops, |$o| $o.id = $id));
    LET $send = |$signer: object| (fn::validation_object_execute({ file_urls: ["https://exemple.test/contrat.pdf"], signers: [object::extend({ name: "Camille Exemple", email_address: "personne@exemple.test" }, $signer)] }, ($op("signature_request_send")).input, 20)).valid;
    RETURN array::all(["signature_request_get", "signature_request_list", "signature_request_send", "signature_request_send_file", "signature_request_remind"], |$id| "signing_url" IN ($op($id)).output.redact)
        AND $send({ order: 0 }) AND !$send({ pin: "1234" })
        AND array::len(array::filter($ops, |$o| string::contains($o.id, "embedded") OR string::contains($o.id, "api_key"))) = 0;
};

-- test: signature_request_send_file : fichier en « files[0] », signataires et copies numérotés, options absentes omises
-- en tant que: runner
{
    LET $file = { filename: "contrat.pdf", content_type: "application/pdf", content_base64: "RXhlbXBsZQ==" };
    LET $one = fn::connect_op_dropbox_sign_v0_signature_request_send_file_request({ input: object::extend($file, { signers: [{ name: "Camille", email_address: "a@exemple.test" }, { name: "Dominique", email_address: "b@exemple.test", order: 1 }], cc_email_addresses: ["c@exemple.test"], title: "Contrat", test_mode: true, allow_decline: false }) });
    LET $read = |$status: int, $body: any| fn::connect_op_dropbox_sign_v0_signature_request_send_file_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    RETURN $one.path == ["signature_request", "send"] AND $one.body.value.file == { field: "files[0]", filename: "contrat.pdf", content_type: "application/pdf", content_base64: "RXhlbXBsZQ==" }
        AND $one.body.value.fields == { title: "Contrat", allow_decline: "0", test_mode: "1", "signers[0][name]": "Camille", "signers[0][email_address]": "a@exemple.test", "signers[1][name]": "Dominique", "signers[1][email_address]": "b@exemple.test", "signers[1][order]": "1", "cc_email_addresses[0]": "c@exemple.test" }
        AND ($read(200, { signature_request: { signature_request_id: "sr_exemple" } })).data.output.signature_request.signature_request_id = "sr_exemple"
        AND array::all([{}, [], { signature_request: {} }], |$b: any| ($read(200, $b)).error.code = "CONNECT_RESPONSE_INVALID")
        AND ($read(400, { error: { error_name: "bad_request", error_msg: "texte du service" } })).error.details == { status: 400, provider_code: "bad_request" };
};

-- test: erreurs : débit dépassé avec et sans attente, identifiants refusés, panne, autre refus ; jamais le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $headers: object, $body: any| {
        LET $result = fn::connect_op_dropbox_sign_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" });
        RETURN { code: $result.error.code, details: $result.error.details };
    };
    RETURN $read(401, {}, {}) == { code: "CONNECT_REMOTE_AUTH_FAILED", details: { status: 401 } }
        AND $read(429, { "retry-after": "60" }, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429, retry_after: "60" } }
        AND array::all([{}, { "retry-after": "" }, { "retry-after": "1234567890123" }], |$h| $read(429, $h, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429 } })
        AND array::all([500, 502, 503], |$s| $read($s, {}, NONE) == { code: "CONNECT_REMOTE_UNAVAILABLE", details: { status: $s } })
        AND array::all([400, 403, 404, 422], |$s| $read($s, {}, { detail_text: "texte du service" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: $s } })
        -- Code du service rendu, sauf vide ou trop long
        AND ($read(400, {}, { error: { error_name: "code_exemple" } })).details == { status: 400, provider_code: "code_exemple" }
        AND array::all(["", string::repeat("a", 129), 7], |$e| ($read(400, {}, { error: { error_name: $e } })).details == { status: 400 })
        AND fn::connect_op_dropbox_sign_v0_error({ response: { status: 404, headers: {}, body: {} } }) == fn::connect_op_dropbox_sign_v0_error({ response: { status: 404, headers: {}, body: {} }, language: "fr" });
};
