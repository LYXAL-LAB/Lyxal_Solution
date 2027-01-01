-- Fonctions propres du connecteur dropbox_sign (CONNECTORS.md §8) :
--
--   * account_whoami : essai et « qui suis-je » ;
--   * signature_request_send_file : demande de signature d'un fichier envoyé ;
--
-- Documentation du fournisseur : https://developers.hellosign.com/api/reference/overview
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_sign_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.error.error_name;
    LET $details = IF fn::validation_required_string($code, 1, 128).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Dropbox Sign : erreur d'une réponse hors 200 (code au pointeur /error/error_name, débit en 429 avec l'attente quand elle est rendue, jeton refusé, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_sign_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["account"], auth: "default" };
} COMMENT "Dropbox Sign GET /account : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_sign_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_dropbox_sign_v0_error($p); };
    LET $who = $p.response.body.account;
    IF !type::is_object($who) OR !fn::validation_required_string($who.account_id, 1, 128).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::result_ok({ output: { account_id: $who.account_id, account_label: $who.account_id } });
} COMMENT "Dropbox Sign GET /account : lit la réponse (identifiant du compte ; libellé : l'identifiant ; jamais son adresse électronique)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- signature_request_send_file
-- ----------------------------------------------------------------------------
-- Formulaire à parties : listes en « signers[0][name] », « cc_email_addresses[0] », fichier en « files[0] ».

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_sign_v0_signature_request_send_file_request($p: object) -> object {
    LET $i = $p.input;
    LET $text = |$v: any| IF type::is_bool($v) { IF $v { "1" } ELSE { "0" } } ELSE { <string> $v };
    LET $simple = array::map(["title", "subject", "message", "allow_decline", "allow_reassign", "use_text_tags", "hide_text_tags", "expires_at", "test_mode"], |$n| [$n, $i[$n]]);
    LET $signers = array::flatten(array::map($i.signers, |$s, $k| array::map(["name", "email_address", "order"], |$n| ["signers[" + <string> $k + "][" + $n + "]", $s[$n]])));
    LET $copies = array::map($i.cc_email_addresses ?? [], |$c, $k| ["cc_email_addresses[" + <string> $k + "]", $c]);
    LET $all = array::filter(array::concat($simple, $signers, $copies), |$e| $e[1] IS NOT NONE AND $e[1] IS NOT NULL);
    RETURN { method: "POST", path: ["signature_request", "send"], body: { encoder: "multipart_form_data", value: { fields: object::from_entries(array::map($all, |$e| [$e[0], $text($e[1])])), file: { field: "files[0]", filename: $i.filename, content_type: $i.content_type, content_base64: $i.content_base64 } } }, auth: "default" };
} COMMENT "Dropbox Sign POST /signature_request/send : construit la requête (un fichier envoyé, signataires, copies, options ; valeurs absentes omises)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_sign_v0_signature_request_send_file_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_dropbox_sign_v0_error($p); };
    LET $body = $p.response.body;
    IF !fn::validation_required_string($body.signature_request.signature_request_id, 1, 128).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::result_ok({ output: $body });
} COMMENT "Dropbox Sign POST /signature_request/send : lit la réponse (demande créée ; adresse de signature déjà retirée) ou l'erreur" PERMISSIONS FULL;
