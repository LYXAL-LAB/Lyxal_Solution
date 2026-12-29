-- ============================================================================
-- CONNECTEUR : gocardless, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de GoCardless : le service est déclaré (services/*.json, généré depuis la description
-- OpenAPI, erreurs lues par le style json_pointer). Ici, la seule réponse qui ne se déclare pas :
--   * creditor_whoami : « qui suis-je » d'un jeton ou d'une autorisation OAuth. Le compte
--     extérieur est le créancier (l'entreprise qui encaisse) ; un compte GoCardless peut en avoir
--     plusieurs : le plus ancien est retenu, les autres restent utilisables (creditor en entrée
--     des opérations). La liste entière doit tenir dans la page lue (500 créanciers, le plus
--     permis par GoCardless) : au-delà, le plus ancien ne serait pas certain, et la connexion est
--     refusée.
--
-- Documentation du fournisseur : https://docs.gocardless.com/docs/api-reference (Creditors, List).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_gocardless_v0_error($p: object) -> object {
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
} COMMENT "GoCardless : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- creditor_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_gocardless_v0_creditor_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_gocardless_v0_error($p); };
    LET $listed = IF type::is_array($p.response.body.creditors) { $p.response.body.creditors } ELSE { [] };
    LET $creditors = array::filter($listed, |$c| fn::validation_required_string($c.id, 1, 128).valid AND fn::validation_required_string($c.created_at, 1, 64).valid);
    -- Aucun créancier, ou un créancier illisible : le choix ne serait pas certain
    IF array::len($creditors) = 0 OR array::len($creditors) != array::len($listed) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    IF fn::validation_required_string($p.response.body.meta.cursors.after, 1, 1024).valid { RETURN fn::error_result("CONNECT_RESPONSE_TOO_LARGE", $p.language ?? "fr", { status: 200 }); };
    -- Le plus ancien créancier : le même à chaque lecture, quel que soit l'ordre de la réponse
    LET $first = array::sort(array::map($creditors, |$c| [$c.created_at, $c.id]))[0];
    LET $who = array::find($creditors, |$c| $c.id = $first[1]);
    LET $name = fn::validation_required_string($who.name, 1, 200);
    LET $label = IF $name.valid { $name.value } ELSE { $who.id };
    LET $others = array::len($creditors) - 1;
    RETURN fn::result_ok({ output: { account_id: $who.id, account_label: IF $others > 0 { string::concat($label, " (+", $others, ")") } ELSE { $label } } });
} COMMENT "GoCardless GET /creditors : lit la réponse (identifiant du plus ancien créancier du compte, texte de 1 à 128 caractères ; libellé : son nom, sinon son identifiant, suivi du nombre d'autres créanciers ; ni adresse ni compte bancaire ; créanciers au-delà de la page lue : refus CONNECT_RESPONSE_TOO_LARGE)" PERMISSIONS FULL;
