-- ============================================================================
-- CONNECTEUR : sumup, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de SumUp : le service est déclaré (services/*.json, généré depuis la description OpenAPI,
-- erreurs lues dans le statut HTTP). Ici, la seule réponse qui ne se déclare pas :
--   * merchant_whoami : « qui suis-je » d'une autorisation OAuth. La réponse du point de jeton
--     ne porte aucun identifiant de compte et aucune lecture ne rend la personne : le compte
--     extérieur est son compte marchand (accès acceptés, kind=merchant), le plus ancien quand
--     elle en a plusieurs ; les autres restent utilisables (merchant_code en entrée de chaque
--     opération). La liste entière doit tenir dans la page lue (25 accès au plus, ordre non
--     documenté) : au-delà, le plus ancien ne serait pas certain, et la connexion est refusée.
--
-- Documentation du fournisseur : https://developer.sumup.com/resources/account/choose-merchant/
-- (List memberships, portée user.profile_readonly ou user.profile).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_sumup_v0_error($p: object) -> object {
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
} COMMENT "SumUp : erreur d'une réponse hors 200, lue dans le statut HTTP comme le style http_status (débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- merchant_whoami : « qui suis-je » d'une autorisation OAuth
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_sumup_v0_merchant_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_sumup_v0_error($p); };
    LET $memberships = IF type::is_array($p.response.body.items) { $p.response.body.items } ELSE { [] };
    LET $total = $p.response.body.total_count;
    LET $merchants = array::filter($memberships, |$m| fn::validation_required_string($m.resource.id, 1, 128).valid AND fn::validation_required_string($m.created_at, 1, 64).valid);
    -- Aucun accès, ou un accès ou un total illisible : le choix ne serait pas certain
    IF array::len($merchants) = 0 OR array::len($merchants) != array::len($memberships) OR !fn::validation_integer($total).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    IF $total > array::len($merchants) { RETURN fn::error_result("CONNECT_RESPONSE_TOO_LARGE", $p.language ?? "fr", { status: 200, total: $total }); };
    -- Le plus ancien accès : le même à chaque lecture, quel que soit l'ordre de la réponse
    LET $first = array::sort(array::map($merchants, |$m| [$m.created_at, $m.resource.id]))[0];
    LET $who = array::find($merchants, |$m| $m.resource.id = $first[1]).resource;
    LET $name = fn::validation_required_string($who.name, 1, 200);
    LET $label = IF $name.valid { $name.value } ELSE { $who.id };
    LET $others = array::len(array::distinct($merchants.resource.id)) - 1;
    RETURN fn::result_ok({ output: { account_id: $who.id, account_label: IF $others > 0 { string::concat($label, " (+", $others, ")") } ELSE { $label } } });
} COMMENT "SumUp GET /v0.1/memberships : lit la réponse (code marchand du plus ancien accès accepté de la personne, texte de 1 à 128 caractères ; libellé : son nom, sinon son code, suivi du nombre d'autres comptes marchands accessibles ; aucun autre renseignement ; accès au-delà de la page lue : refus CONNECT_RESPONSE_TOO_LARGE)" PERMISSIONS FULL;
