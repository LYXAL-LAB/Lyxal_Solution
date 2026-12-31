-- ============================================================================
-- CONNECTEUR : edusign, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API d'Edusign (https://ext.edusign.fr) : le service est déclaré (services/*.json, généré depuis
-- les blocs OpenAPI de la référence). Ici, la seule opération dont la réponse ne se déclare pas :
--   * school_whoami : essai et « qui suis-je », GET /v3/school. La réponse entière porte aussi les
--     webhooks de l'établissement : seuls l'identifiant et le nom en sont rendus.
--
-- Documentation du fournisseur : https://developers.edusign.com/reference (Schools, Get your
-- school's information).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- school_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_edusign_v0_school_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["v3", "school"], headers: { accept: "application/json" }, auth: "default" };
} COMMENT "Edusign GET /v3/school : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_edusign_v0_school_whoami_response($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status != 200 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN IF $status = 429 {
            fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { { status: 429, retry_after: $wait } } ELSE { { status: 429 } })
        } ELSE IF $status = 401 {
            fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: 401 })
        } ELSE IF $status >= 500 {
            fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status })
        } ELSE {
            fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status })
        };
    };
    LET $school = $p.response.body;
    IF !fn::validation_required_string($school.ID, 1, 128).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 });
    };
    LET $name = fn::validation_required_string($school.NAME, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $school.ID, account_label: IF $name.valid { $name.value } ELSE { $school.ID } } });
} COMMENT "Edusign GET /v3/school : lit la réponse (identifiant de l'établissement de la clé, texte de 1 à 128 caractères ; libellé : son nom s'il est un texte de 1 à 200 caractères, sinon l'identifiant ; aucun autre renseignement) ; erreurs lues dans le statut HTTP" PERMISSIONS FULL;
