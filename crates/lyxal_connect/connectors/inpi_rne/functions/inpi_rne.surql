-- ============================================================================
-- CONNECTEUR : inpi_rne, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Registre national des entreprises de l'INPI
-- (https://registre-national-entreprises.inpi.fr/api) : le service est déclaré
-- (services/*.json, écrit à la main depuis les documentations techniques publiques de l'INPI,
-- lectures seulement). Ici, ce qui ne se déclare pas :
--   * listes à curseur (company_diff_list, acte_list, bilan_list, bilan_saisi_list) : la suite
--     d'une liste est demandée par le paramètre searchAfter, dont la valeur est rendue par le
--     service dans l'en-tête de réponse pagination-search-after (aucun style de pagination déclaré
--     ne lit un en-tête autre que Link).
--
-- Documentation du fournisseur : « API formalités » (version 3.0, janvier 2024), « API Actes »
-- (version 3.0, mai 2024), « API comptes annuels » (version 4, mai 2024), INPI.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, requête et réponse d'une liste à curseur
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_inpi_rne_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF type::is_string($wait) AND string::len($wait) <= 12 { { status: $status, retry_after: $wait } } ELSE { { status: $status } });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: $status }); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status }); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status });
} COMMENT "INPI RNE : erreur d'une réponse hors 2xx (quota journalier dépassé en 429, jeton refusé en 401, indisponibilité, autre refus ; aucun code propre documenté)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_inpi_rne_v0_cursor_request($p: object, $segment: string, $filters: object) -> object {
    LET $cursor = $p.page.search_after;
    LET $query = object::extend($filters, {
        pageSize: IF $p.input.page_size IS NONE { NONE } ELSE { <string> $p.input.page_size },
        "siren[]": $p.input.siren,
        searchAfter: IF type::is_string($cursor) { $cursor } ELSE { NONE }
    });
    RETURN {
        method: "GET",
        path: string::split($segment, "/"),
        query: object::from_entries(array::filter(object::entries($query), |$e| $e[1] IS NOT NONE)),
        auth: "default"
    };
} COMMENT "INPI RNE : requête d'une liste à curseur ($segment : chemin de la liste ; $filters : paramètres propres à la liste) avec pageSize, siren[] et, pour une page suivante, searchAfter (valeur rendue par le service avec la page précédente) ; paramètres absents omis" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_inpi_rne_v0_cursor_response($p: object, $key: string) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_inpi_rne_v0_error($p); };
    LET $items = $p.response.body;
    IF !type::is_array($items) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $output = object::from_entries([[$key, $items]]);
    LET $cursor = $p.response.headers["pagination-search-after"];
    -- Suite : curseur rendu, page non vide, et curseur différent de celui de la requête (un
    -- service qui rendrait toujours le même curseur ne fait pas tourner l'appelant en rond)
    IF type::is_string($cursor) AND string::len($cursor) >= 1 AND string::len($cursor) <= 64 AND array::len($items) > 0 AND $cursor != $p.page.search_after {
        RETURN fn::result_ok({ output: $output, next: { search_after: $cursor } });
    };
    RETURN fn::result_ok({ output: $output });
} COMMENT "INPI RNE : réponse d'une liste à curseur (liste rendue sous la clé $key ; page suivante { search_after } lue dans l'en-tête pagination-search-after, absente si l'en-tête manque, si la page est vide ou si le curseur n'avance pas ; corps qui n'est pas une liste refusé)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- company_diff_list : entreprises modifiées entre deux dates
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_inpi_rne_v0_company_diff_list_request($p: object) -> object {
    RETURN fn::connect_op_inpi_rne_v0_cursor_request($p, "companies/diff", {
        from: $p.input.from,
        to: $p.input.to,
        companyName: $p.input.company_name,
        numnat: $p.input.numnat,
        activitySectors: $p.input.activity_sector,
        codeCategory: $p.input.code_category,
        "zipCodes[]": $p.input.zip_codes
    });
} COMMENT "INPI RNE GET /api/companies/diff : construit la requête (dates de modification from et to, filtres, taille de page, curseur de la page suivante)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_inpi_rne_v0_company_diff_list_response($p: object) -> object {
    RETURN fn::connect_op_inpi_rne_v0_cursor_response($p, "companies");
} COMMENT "INPI RNE GET /api/companies/diff : lit la réponse ({ companies }, page suivante par l'en-tête pagination-search-after)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- acte_list, bilan_list, bilan_saisi_list : pièces déposées ou modifiées entre deux dates
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_inpi_rne_v0_acte_list_request($p: object) -> object {
    RETURN fn::connect_op_inpi_rne_v0_cursor_request($p, "actes", { dateFrom: $p.input.date_from, dateTo: $p.input.date_to });
} COMMENT "INPI RNE GET /api/actes : construit la requête (dates dateFrom et dateTo, SIREN, taille de page, curseur de la page suivante)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_inpi_rne_v0_acte_list_response($p: object) -> object {
    RETURN fn::connect_op_inpi_rne_v0_cursor_response($p, "actes");
} COMMENT "INPI RNE GET /api/actes : lit la réponse ({ actes }, page suivante par l'en-tête pagination-search-after)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_inpi_rne_v0_bilan_list_request($p: object) -> object {
    RETURN fn::connect_op_inpi_rne_v0_cursor_request($p, "bilans", { dateFrom: $p.input.date_from, dateTo: $p.input.date_to });
} COMMENT "INPI RNE GET /api/bilans : construit la requête (dates dateFrom et dateTo, SIREN, taille de page, curseur de la page suivante)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_inpi_rne_v0_bilan_list_response($p: object) -> object {
    RETURN fn::connect_op_inpi_rne_v0_cursor_response($p, "bilans");
} COMMENT "INPI RNE GET /api/bilans : lit la réponse ({ bilans }, page suivante par l'en-tête pagination-search-after)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_inpi_rne_v0_bilan_saisi_list_request($p: object) -> object {
    RETURN fn::connect_op_inpi_rne_v0_cursor_request($p, "bilans-saisis", { dateFrom: $p.input.date_from, dateTo: $p.input.date_to });
} COMMENT "INPI RNE GET /api/bilans-saisis : construit la requête (dates dateFrom et dateTo, SIREN, taille de page, curseur de la page suivante)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_inpi_rne_v0_bilan_saisi_list_response($p: object) -> object {
    RETURN fn::connect_op_inpi_rne_v0_cursor_response($p, "bilans_saisis");
} COMMENT "INPI RNE GET /api/bilans-saisis : lit la réponse ({ bilans_saisis }, page suivante par l'en-tête pagination-search-after)" PERMISSIONS FULL;
