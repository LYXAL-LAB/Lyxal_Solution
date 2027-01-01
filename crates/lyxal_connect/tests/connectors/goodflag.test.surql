-- lyxal-test: assertions
-- Connecteur goodflag (lot P14) : parapheurs, documents et preuves, événements par webhook.
-- connecteurs: goodflag
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: account_whoami : identifiant et nom seulement ; réponse sans identifiant refusée
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_goodflag_v0_account_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    RETURN (fn::connect_op_goodflag_v0_account_whoami_request({ input: {} })).path == ["api", "users", "me"]
        AND ($read(200, { id: "usr_exemple", name: "Camille Exemple", email: "personne@exemple.test", phoneNumber: "+33100000000" })).data.output == { account_id: "usr_exemple", account_label: "Camille Exemple" }
        AND array::all([NONE, {}, [], { id: 12 }], |$b: any| ($read(200, $b)).error.code = "CONNECT_RESPONSE_INVALID")
        AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: données : adresse d'invitation et phrase secrète d'une page de consentement retirées ; un parapheur ne se déclare jamais « fini »
-- en tant que: runner
{
    LET $ops = (fn::test_connector_goodflag()).operations;
    LET $op = |$id: string| array::first(array::filter($ops, |$o| $o.id = $id));
    LET $status = |$wanted: string| (fn::validation_object_execute({ workflow_id: "wfl_exemple", workflow_status: $wanted }, ($op("workflow_update")).input, 20)).valid;
    RETURN "inviteUrl" IN ($op("workflow_invite_send")).output.redact AND "sharedPassphrase" IN ($op("consent_page_get")).output.redact
        AND $status("started") AND $status("stopped") AND !$status("finished") AND !$status("archived");
};

-- test: document_upload : partie « document », document créé par défaut, pièce jointe par un profil vide, options absentes omises
-- en tant que: runner
{
    LET $file = { workflow_id: "wfl_exemple", filename: "contrat.pdf", content_type: "application/pdf", content_base64: "RXhlbXBsZQ==" };
    LET $send = |$more: object| fn::connect_op_goodflag_v0_document_upload_request({ input: object::extend($file, $more) });
    LET $read = |$status: int, $body: any| fn::connect_op_goodflag_v0_document_upload_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    RETURN ($send({})).path == ["api", "workflows", "wfl_exemple", "parts"] AND ($send({})).query == { createDocuments: "true" }
        AND ($send({})).body.value == { fields: {}, file: { field: "document", filename: "contrat.pdf", content_type: "application/pdf", content_base64: "RXhlbXBsZQ==" } }
        AND ($send({ as_attachment: true, signature_profile_id: "sip_a", create_documents: false })).query == { createDocuments: "false", signatureProfileId: "" }
        AND ($send({ signature_profile_id: "sip_a", unzip: false, convert_to_pdf: true, pdf2pdfa: "auto" })).query == { createDocuments: "true", unzip: "false", convertToPdf: "true", pdf2pdfa: "auto", signatureProfileId: "sip_a" }
        AND ($read(200, { parts: [], documents: [], ignoredAttachments: 0 })).data == { output: { parts: [], documents: [], ignoredAttachments: 0 } }
        AND array::all([{}, [], { parts: "x" }], |$b: any| ($read(200, $b)).error.code = "CONNECT_RESPONSE_INVALID")
        AND ($read(400, { code: "MaxDocumentSizeExceeded" })).error.details == { status: 400, provider_code: "MaxDocumentSizeExceeded" };
};

-- test: erreurs : débit dépassé avec et sans attente, identifiants refusés, panne, autre refus ; jamais le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $headers: object, $body: any| {
        LET $result = fn::connect_op_goodflag_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" });
        RETURN { code: $result.error.code, details: $result.error.details };
    };
    RETURN $read(401, {}, {}) == { code: "CONNECT_REMOTE_AUTH_FAILED", details: { status: 401 } }
        AND $read(429, { "retry-after": "60" }, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429, retry_after: "60" } }
        AND array::all([{}, { "retry-after": "" }, { "retry-after": "1234567890123" }], |$h| $read(429, $h, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429 } })
        AND array::all([500, 502, 503], |$s| $read($s, {}, NONE) == { code: "CONNECT_REMOTE_UNAVAILABLE", details: { status: $s } })
        AND array::all([400, 403, 404, 422], |$s| $read($s, {}, { detail_text: "texte du service" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: $s } })
        -- Code du service rendu, sauf vide ou trop long
        AND ($read(400, {}, { code: "code_exemple" })).details == { status: 400, provider_code: "code_exemple" }
        AND array::all(["", string::repeat("a", 129), 7], |$e| ($read(400, {}, { code: $e })).details == { status: 400 })
        AND fn::connect_op_goodflag_v0_error({ response: { status: 404, headers: {}, body: {} } }) == fn::connect_op_goodflag_v0_error({ response: { status: 404, headers: {}, body: {} }, language: "fr" });
};
