-- ============================================================================
-- CONNECTEUR : payplug, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Opérations déclarées de l'API : services/*.json (générées, generate.toml). Ici, ce qui ne se
-- déclare pas :
--   * payment_changes : paiements encaissés (déclencheur payments_polled). Les alertes de PayPlug ne
--     sont pas signées (la documentation demande de relire l'objet) : l'interrogation les remplace.
--
-- Documentation du fournisseur : https://docs.payplug.com/api/apiref.html.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_payplug_v0_error($p: object) -> object {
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
} COMMENT "PayPlug : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After, clé refusée, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- payment_changes : paiements encaissés (déclencheur payments_polled)
-- ----------------------------------------------------------------------------
-- La liste n'a ni filtre ni tri : elle rend d'abord les paiements créés en dernier. Curseur : date
-- d'encaissement (paid_at, secondes Unix) la plus récente déjà vue. Chaque passe relit les paiements
-- créés jusqu'à 15 jours avant le curseur (lien valable 7 jours, puis capture possible pendant
-- 7 jours) et garde ceux encaissés depuis le curseur, à dix minutes près ; la clé écarte ceux déjà
-- signalés. La limite part du curseur, jamais de l'heure de la passe : après une interruption, aucun
-- paiement n'est sauté. Date la plus récente portée de page en page (top). Premier passage : une
-- page, curseur = maintenant.

DEFINE FUNCTION OVERWRITE fn::connect_op_payplug_v0_payment_changes_request($p: object) -> object {
    RETURN {
        method: "GET",
        path: ["v1", "payments"],
        query: { per_page: <string> $p.input.page_size, page: <string> ($p.page.page ?? 0) },
        headers: { "payplug-version": "2019-08-06" },
        auth: "bearer"
    };
} COMMENT "PayPlug GET /v1/payments : construit la requête ({ input : cursor (date d'encaissement la plus récente vue ; absent : premier passage), page_size ; page : { page, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_payplug_v0_payment_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_payplug_v0_error($p); };
    LET $payments = $p.response.body.data;
    IF !type::is_array($payments) OR !array::all($payments, |$x| fn::validation_required_string($x.id, 1, 64).valid AND fn::validation_integer($x.created_at).valid AND type::is_bool($x.is_paid)) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: <string> time::unix(time::now()) } }); };
    LET $since = <int> $p.input.cursor;
    LET $paid = array::filter($payments, |$x| $x.is_paid AND fn::validation_integer($x.paid_at).valid AND $x.paid_at >= $since - 600);
    -- Résumé borné : ni payeur, ni carte, ni adresse de paiement ; le paiement se relit par payment_get
    LET $items = array::map($paid, |$x| {
        key: $x.id,
        type: "payment.paid",
        data: { id: $x.id, paid_at: $x.paid_at, created_at: $x.created_at, amount: $x.amount, currency: $x.currency, is_live: $x.is_live, installment_plan_id: $x.installment_plan_id, description: $x.description }
    });
    LET $top = math::max(array::concat([$p.page.top ?? $since], array::map($paid, |$x| $x.paid_at)));
    LET $oldest = $since - 600 - duration::secs(15d);
    IF $p.response.body.has_more = true AND array::len($payments) > 0 AND !array::all($payments, |$x| $x.created_at < $oldest) {
        RETURN fn::result_ok({ output: { items: $items }, next: { page: ($p.page.page ?? 0) + 1, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: <string> $top } });
} COMMENT "PayPlug GET /v1/payments : lit la réponse (paiements encaissés depuis le curseur : clé = identifiant, résumé sans payeur ni carte ; curseur = date d'encaissement la plus récente de la passe, sur la dernière page ; page suivante = { page, top }, tant qu'une page contient un paiement créé moins de 15 jours (et dix minutes) avant le curseur ; premier passage : curseur seul)" PERMISSIONS FULL;
