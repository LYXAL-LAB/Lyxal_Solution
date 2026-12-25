-- ============================================================================
-- CONNECTEUR : pipedrive, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de Pipedrive (https://<entreprise>.pipedrive.com/api, versions 1 et 2) : le service est
-- déclaré (services/*.json, généré depuis les descriptions du fournisseur). Ici, la seule
-- opération dont la réponse ne se déclare pas :
--   * user_whoami : essai et « qui suis-je » (GET /v1/users/me), portée base. Le compte
--     extérieur est la personne dans son entreprise (« entreprise:personne ») : une même personne
--     peut en avoir plusieurs. Ni son adresse, ni ses droits ne sont rendus.
--
-- Documentation du fournisseur : https://developers.pipedrive.com/docs/api/v1/Users#getCurrentUser.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_pipedrive_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Pipedrive : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_pipedrive_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["v1", "users", "me"], auth: "default" };
} COMMENT "Pipedrive GET /v1/users/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_pipedrive_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_pipedrive_v0_error($p); };
    LET $language = $p.language ?? "fr";
    LET $body = $p.response.body;
    -- Refus rendu dans une réponse 200 (success différent de true)
    IF $body.success != true { RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: 200 }); };
    LET $who = $body.data;
    -- Identifiants numériques de la personne et de son entreprise
    IF !fn::validation_integer($who.id, 1, NONE).valid OR !fn::validation_integer($who.company_id, 1, NONE).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 });
    };
    LET $id = { value: string::concat(<string> $who.company_id, ":", <string> $who.id) };
    LET $name = fn::validation_required_string($who.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Pipedrive GET /v1/users/me : lit la réponse (success faux en refus ; identifiants numériques de l'entreprise et de la personne, rendus « entreprise:personne » ; libellé : nom de la personne, texte de 1 à 200 caractères, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
