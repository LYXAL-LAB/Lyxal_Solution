-- ============================================================================
-- CONNECTEUR : paypal, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Opérations déclarées de l'API REST : services/*.json (générées, generate.toml). Ici, ce qui ne se
-- déclare pas :
--   * transaction_changes : transactions arrivées (déclencheur transactions_polled). Les alertes de
--     PayPal sont signées par un certificat à télécharger, sur une somme de contrôle CRC32 du corps :
--     vérification que lyxal_connect n'offre pas ; l'interrogation les remplace.
--
-- Documentation du fournisseur : https://developer.paypal.com/api/transaction-search/v1/.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_paypal_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $name = $p.response.body.name;
    LET $details = IF fn::validation_required_string($name, 1, 64).valid { { status: $status, provider_code: $name } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "PayPal : erreur d'une réponse hors 200 (débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus ; code du fournisseur au pointeur /name, jamais son message)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- transaction_changes : transactions arrivées (déclencheur transactions_polled)
-- ----------------------------------------------------------------------------
-- PayPal montre une transaction trois heures au plus après son exécution. Chaque passe lit donc une
-- tranche close, du curseur (fin de la passe précédente) à l'heure d'il y a trois heures, d'un jour
-- au plus : une transaction est signalée une fois, avec le statut lu à ce moment. Fin de la tranche :
-- celle que PayPal dit avoir servie (end_date), portée de page en page (end), curseur de la passe
-- suivante. Premier passage : une minute lue, rien de signalé.

DEFINE FUNCTION OVERWRITE fn::connect_op_paypal_v0_transaction_changes_request($p: object) -> object {
    LET $shown = time::now() - 3h;
    LET $start = IF $p.input.cursor IS NONE { $shown - 1m } ELSE { <datetime> $p.input.cursor };
    LET $until = IF $start + 1d < $shown { $start + 1d } ELSE { $shown };
    LET $end = $p.page.end ?? time::format($until, "%Y-%m-%dT%H:%M:%SZ");
    RETURN {
        method: "GET",
        path: ["v1", "reporting", "transactions"],
        query: {
            start_date: time::format($start, "%Y-%m-%dT%H:%M:%SZ"),
            end_date: $end,
            fields: "transaction_info",
            page_size: <string> $p.input.page_size,
            page: <string> ($p.page.page ?? 1)
        },
        headers: { "paypal-enforce-iso8601-format": "true" },
        auth: "default"
    };
} COMMENT "PayPal GET /v1/reporting/transactions : construit la requête ({ input : cursor (fin de la tranche déjà lue ; absent : premier passage), page_size ; page : { page, end } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_paypal_v0_transaction_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_paypal_v0_error($p); };
    LET $body = $p.response.body;
    -- Aucune transaction : liste vide ou absente
    LET $details = $body.transaction_details ?? [];
    LET $end = $p.page.end ?? $body.end_date;
    IF !fn::validation_iso8601($end, true).valid OR string::trim($end) != $end OR !type::is_array($details)
        OR !array::all($details, |$d| fn::validation_required_string($d.transaction_info.transaction_id, 1, 64).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    -- Curseur jamais plus ancien que le précédent
    LET $top = IF $p.input.cursor IS NOT NONE AND <datetime> $end < <datetime> $p.input.cursor { $p.input.cursor } ELSE { time::format(<datetime> $end, "%Y-%m-%dT%H:%M:%SZ") };
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: $top } }); };
    -- Un identifiant n'est pas unique dans les relevés : la nature du mouvement entre dans la clé.
    -- Résumé borné : ni payeur, ni note ; la transaction se relit par transaction_search
    LET $items = array::map($details, |$d| {
        key: string::concat($d.transaction_info.transaction_id, "|", <string> ($d.transaction_info.transaction_event_code ?? "")),
        type: "transaction.created",
        data: {
            transaction_id: $d.transaction_info.transaction_id,
            event_code: $d.transaction_info.transaction_event_code,
            reference_id: $d.transaction_info.paypal_reference_id,
            reference_type: $d.transaction_info.paypal_reference_id_type,
            initiated_at: $d.transaction_info.transaction_initiation_date,
            amount: $d.transaction_info.transaction_amount,
            fee: $d.transaction_info.fee_amount,
            status: $d.transaction_info.transaction_status,
            invoice_id: $d.transaction_info.invoice_id
        }
    });
    LET $page = $p.page.page ?? 1;
    IF fn::validation_integer($body.total_pages).valid AND $page < $body.total_pages {
        RETURN fn::result_ok({ output: { items: $items }, next: { page: $page + 1, end: $end } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "PayPal GET /v1/reporting/transactions : lit la réponse (transactions : clé = identifiant et code de mouvement, résumé sans payeur ; curseur = fin de la tranche lue, sur la dernière page ; page suivante = { page, end } ; premier passage : curseur seul)" PERMISSIONS FULL;
