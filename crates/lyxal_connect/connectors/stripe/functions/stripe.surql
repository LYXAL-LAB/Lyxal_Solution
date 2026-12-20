-- ============================================================================
-- CONNECTEUR : stripe, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Stripe : API complète en opérations déclarées (services/*.json, générées par
-- scripts/connect/generate.py depuis la description OpenAPI de Stripe, PR V1-1 : corps en
-- formulaire à clés imbriquées par l'encodeur form_brackets, pagination par starting_after,
-- recherche par page, erreurs de style stripe, version de l'API fixée par Stripe-Version). Ici,
-- les seuls cas particuliers : « qui suis-je » du compte (essai et compte extérieur) et
-- interrogation des événements (déclencheur events_polled). Authentification : clé secrète ou,
-- de préférence, clé restreinte (Bearer), mode test (sk_test_…, rk_test_…) ou réel.
-- Déclencheur events : signature v1 (Stripe-Signature) ; point d'arrivée créé par l'API si la
-- clé le permet (secret rendu une seule fois, rangé dans lyxal_secrets), sinon secret d'un point
-- créé à la main saisi. Déclencheur events_polled : interrogation de la liste des événements (en
-- complément des webhooks ; curseur = plus grand created vu, déduplication par identifiant
-- d'événement).
--
-- Documentation du fournisseur : https://docs.stripe.com/api (accounts, events),
-- https://docs.stripe.com/api/pagination, https://docs.stripe.com/rate-limits.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $error = $p.response.body.error;
    LET $details = { status: $status, provider_code: $error.code ?? $error.type };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, object::extend($details, { retry_after: $p.response.headers["retry-after"] })); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    IF $status = 400 AND $error.type = "invalid_request_error" AND $error.param IS NOT NONE {
        RETURN fn::error_result("CONNECT_INPUT_INVALID", $language, object::extend($details, { param: $error.param }));
    };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Stripe : erreur d'une réponse hors 2xx (clé refusée, débit, indisponibilité, paramètre refusé, autre refus avec le code de Stripe)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["account"], auth: "default" };
} COMMENT "Stripe GET /v1/account : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_stripe_v0_error($p); };
    LET $account = $p.response.body;
    RETURN fn::result_ok({ output: {
        account_id: $account.id,
        account_label: $account.settings.dashboard.display_name ?? $account.business_profile.name ?? $account.email,
        country: $account.country
    } });
} COMMENT "Stripe GET /v1/account : lit la réponse (identifiant du compte, nom affiché, pays)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- event_changes : nouveaux événements (déclencheur events_polled, en complément des webhooks)
-- ----------------------------------------------------------------------------
-- Curseur : plus grand created (secondes Unix) des événements vus par la passe. Premier passage :
-- les plus récents d'une seule page, rien de signalé (curseur = leur plus grand created, « 0 »
-- s'il n'y en a aucun). Passe suivante : created[gte] = curseur, des plus récents aux plus
-- anciens (starting_after), le plus grand created de la passe porté de page en page (top) et
-- rendu comme curseur sur la dernière page. Un événement de la même seconde que le curseur est
-- relu, puis écarté par sa clé (identifiant de l'événement).

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_event_changes_request($p: object) -> object {
    LET $filter = IF $p.input.types IS NONE { { limit: <string> $p.input.page_size } } ELSE { { limit: <string> $p.input.page_size, "types[]": $p.input.types } };
    IF $p.input.cursor IS NONE { RETURN { method: "GET", path: ["events"], query: $filter, auth: "default" }; };
    LET $query = object::extend($filter, { "created[gte]": $p.input.cursor });
    RETURN {
        method: "GET",
        path: ["events"],
        query: IF $p.page.starting_after IS NONE { $query } ELSE { object::extend($query, { starting_after: $p.page.starting_after }) },
        auth: "default"
    };
} COMMENT "Stripe GET /v1/events : construit la requête ({ input : cursor (created le plus grand déjà vu ; absent : premier passage), types (types d'événements), page_size ; page : { starting_after, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_event_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_stripe_v0_error($p); };
    LET $events = $p.response.body.data;
    IF !type::is_array($events) OR !array::all($events, |$e| type::is_string($e.id) AND type::is_int($e.created)) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    -- Résumé borné : l'objet de l'événement se relit par l'API (jamais tout l'objet, sans borne)
    LET $items = array::map($events, |$e| {
        key: $e.id,
        type: $e.type,
        data: {
            id: $e.id,
            type: $e.type,
            created: $e.created,
            livemode: $e.livemode ?? false,
            api_version: $e.api_version,
            object_id: $e.data.object.id,
            object_type: $e.data.object.object,
            request_id: $e.request.id
        }
    });
    LET $top = math::max(array::concat(array::map($events, |$e| $e.created), [<int> ($p.page.top ?? 0), <int> ($p.input.cursor ?? "0")]));
    -- Premier passage : une seule page, curseur = événement le plus récent
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: $items, cursor: <string> $top } }); };
    IF $p.response.body.has_more = true AND array::len($events) > 0 {
        RETURN fn::result_ok({ output: { items: $items }, next: { starting_after: $events[array::len($events) - 1].id, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: <string> $top } });
} COMMENT "Stripe GET /v1/events : lit la réponse (événements : clé = identifiant de l'événement, type, résumé sans l'objet ; curseur = plus grand created de la passe, sur la dernière page ; page suivante = { starting_after, top } ; premier passage : une page, curseur seul)" PERMISSIONS FULL;
