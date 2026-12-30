-- ============================================================================
-- CONNECTEUR : stancer, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Opérations déclarées de l'API v2 : services/*.json (générées, generate.toml). Ici, ce qui ne se
-- déclare pas :
--   * payment_changes : nouveaux paiements (déclencheur payments_polled). Les alertes de Stancer
--     sont signées par une clé donnée en hexadécimal, décodage que la vérification hmac n'offre
--     pas : l'interrogation les remplace.
--
-- Documentation du fournisseur : https://docs.stancer.com/en/API.html et
-- https://docs.stancer.com/api/redoc.html.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_stancer_v0_error($p: object) -> object {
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
} COMMENT "Stancer : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After, clé refusée, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- payment_changes : nouveaux paiements (déclencheur payments_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de création du paiement le plus récent, reprise telle que Stancer la rend.
-- Premier passage : une page, rien de signalé (« 0 », premier instant Unix, sans paiement). Passe
-- suivante : created = curseur (paiements créés à cet instant ou après), des plus récents aux plus
-- anciens, page suivante par le rang (start), la date la plus récente portée de page en page (top)
-- et rendue sur la dernière. Le paiement du curseur est relu, puis écarté par sa clé.

DEFINE FUNCTION OVERWRITE fn::connect_op_stancer_v0_payment_changes_request($p: object) -> object {
    LET $query = { field: "created", order: "desc", limit: <string> $p.input.page_size };
    LET $since = IF $p.input.cursor IS NONE { $query } ELSE { object::extend($query, { created: $p.input.cursor }) };
    RETURN {
        method: "GET",
        path: ["v2", "payments"],
        trailing_slash: true,
        query: IF $p.page.start IS NONE { $since } ELSE { object::extend($since, { start: <string> $p.page.start }) },
        auth: "basic"
    };
} COMMENT "Stancer GET /v2/payments/ : construit la requête ({ input : cursor (date de création du dernier paiement vu ; absent : premier passage), page_size ; page : { start, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_stancer_v0_payment_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_stancer_v0_error($p); };
    LET $payments = $p.response.body.payments;
    -- Date rendue en texte ISO 8601 ou en secondes Unix (la description et son exemple diffèrent)
    IF !type::is_array($payments) OR !array::all($payments, |$x| fn::validation_required_string($x.id, 1, 64).valid AND (fn::validation_required_string($x.created, 1, 64).valid OR fn::validation_integer($x.created).valid)) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    -- Résumé borné : ni client, ni moyen de paiement ; le paiement se relit par l'API
    LET $items = array::map($payments, |$x| {
        key: $x.id,
        type: "payment.created",
        data: { id: $x.id, created: $x.created, amount: $x.amount, currency: $x.currency, status: $x.status, order_id: $x.order_id, payment_intent: $x.payment_intent }
    });
    LET $top = $p.page.top ?? (IF array::len($payments) > 0 { <string> $payments[0].created } ELSE { $p.input.cursor ?? "0" });
    -- Premier passage : une seule page, curseur = paiement le plus récent
    IF $p.input.cursor IS NOT NONE AND $p.response.body.range.has_more = true AND array::len($payments) > 0 {
        RETURN fn::result_ok({ output: { items: $items }, next: { start: ($p.page.start ?? 0) + array::len($payments), top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Stancer GET /v2/payments/ : lit la réponse (paiements : clé = identifiant, résumé sans client ni moyen de paiement ; curseur = date de création du plus récent de la passe, sur la dernière page ; page suivante = { start, top } ; premier passage : une page, curseur seul)" PERMISSIONS FULL;
