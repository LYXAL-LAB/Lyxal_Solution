-- Fonctions propres du connecteur goodflag (CONNECTORS.md §8) :
--
--   * account_whoami : essai et « qui suis-je » ;
--   * document_upload : envoi d'un fichier dans un parapheur ;
--
-- Documentation du fournisseur : https://docs.goodflag.com/wm
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_goodflag_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.code;
    LET $details = IF fn::validation_required_string($code, 1, 128).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Goodflag : erreur d'une réponse hors 200 (code au pointeur /code, débit en 429 avec l'attente quand elle est rendue, jeton refusé, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_goodflag_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["api", "users", "me"], auth: "default" };
} COMMENT "Goodflag GET /api/users/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_goodflag_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_goodflag_v0_error($p); };
    LET $who = $p.response.body;
    IF !type::is_object($who) OR !fn::validation_required_string($who.id, 1, 128).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $who.id, account_label: IF $name.valid { $name.value } ELSE { $who.id } } });
} COMMENT "Goodflag GET /api/users/me : lit la réponse (identifiant de l'utilisateur du jeton, à donner à workflow_create et contact_create ; libellé : son nom, sinon l'identifiant ; jamais son adresse électronique)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- document_upload
-- ----------------------------------------------------------------------------
-- signatureProfileId vide : le document devient une pièce jointe ; absent : Goodflag cherche un profil adapté.

DEFINE FUNCTION OVERWRITE fn::connect_op_goodflag_v0_document_upload_request($p: object) -> object {
    LET $i = $p.input;
    LET $query = object::from_entries(array::filter([
        ["createDocuments", <string> ($i.create_documents ?? true)], ["unzip", IF $i.unzip IS NONE { NONE } ELSE { <string> $i.unzip }], ["convertToPdf", IF $i.convert_to_pdf IS NONE { NONE } ELSE { <string> $i.convert_to_pdf }], ["pdf2pdfa", $i.pdf2pdfa],
        ["signatureProfileId", IF $i.as_attachment = true { "" } ELSE { $i.signature_profile_id }]
    ], |$e| $e[1] IS NOT NONE));
    RETURN { method: "POST", path: ["api", "workflows", $i.workflow_id, "parts"], query: $query, body: { encoder: "multipart_form_data", value: { fields: {}, file: { field: "document", filename: $i.filename, content_type: $i.content_type, content_base64: $i.content_base64 } } }, auth: "default" };
} COMMENT "Goodflag POST /api/workflows/{workflowId}/parts : construit la requête (un fichier, partie document ; document créé aussitôt sauf create_documents faux ; as_attachment : pièce jointe, sans signature)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_goodflag_v0_document_upload_response($p: object) -> object {
    IF !($p.response.status IN [200, 201]) { RETURN fn::connect_op_goodflag_v0_error($p); };
    LET $body = $p.response.body;
    IF !type::is_object($body) OR !type::is_array($body.parts) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: $p.response.status }); };
    RETURN fn::result_ok({ output: $body });
} COMMENT "Goodflag POST /api/workflows/{workflowId}/parts : lit la réponse (fichiers enregistrés, documents créés) ou l'erreur" PERMISSIONS FULL;
