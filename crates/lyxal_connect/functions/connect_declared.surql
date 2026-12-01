-- ============================================================================
-- FONCTIONS : opérations déclarées (décision L33)
-- MODULE    : lyxal_connect
-- ============================================================================
-- Une opération déclarée décrit sa forme HTTP comme une donnée (services/<service>.json d'un
-- paquet) ; deux fonctions du module, pures, la lisent pour tout le catalogue :
--   * fn::connect_declared_request($op, $p) construit la description de requête (même contrat
--     que la fonction de requête propre d'un connecteur, CONNECTORS.md §5) ;
--   * fn::connect_declared_response($op, $p) lit la réponse (même contrat que la fonction de
--     réponse propre, CONNECTORS.md §6).
-- $op est la déclaration remise par Rust (préparation de l'appel), $p les paramètres habituels
-- ({ input, config, account, page, language } pour la requête ; { response, input, page,
-- language } pour la réponse). Exécutées sous l'accès sans droits lyxal_connect_runner
-- (ConnectorRunner) : ni lecture ni écriture de table, ni secret ; aucune boucle (fermetures et
-- appels bornés par la taille de la déclaration, gabarits de 8 niveaux au plus).
--
-- Liaisons : un texte "input.<champ>", "config.<champ>", "account.<champ>", "page.<champ>"
-- (chemin dans $p) ; tout autre texte, nombre ou booléen est un littéral ; { "$value": x } est le
-- littéral x tel quel. Une valeur absente (NONE) est omise des paramètres, des en-têtes, des
-- formulaires et des corps JSON.

-- ----------------------------------------------------------------------------
-- fn::connect_declared_compact (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_compact($value: object) -> object {
    RETURN object::from_entries(array::filter(object::entries($value), |$e| $e[1] IS NOT NONE));
} COMMENT "Interne (opérations déclarées) : objet sans ses champs absents (NONE)";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_bind (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_bind($value: any, $p: object) -> any {
    IF type::is_object($value) AND object::keys($value) = ["$value"] { RETURN $value["$value"]; };
    IF type::is_string($value) AND string::matches($value, "^(input|config|account|page)(\\.[A-Za-z0-9_-]{1,64})+$") {
        RETURN array::fold(string::split($value, "."), $p, |$at, $key| IF type::is_object($at) { $at[$key] } ELSE { NONE });
    };
    RETURN $value;
} COMMENT "Interne (opérations déclarées) : valeur d'une liaison ($value) dans les paramètres ($p) : chemin input.…, config.…, account.…, page.… (NONE si absent), littéral { \"$value\": x }, sinon le littéral lui-même";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_text (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_text($value: any) -> any {
    IF $value IS NONE OR $value = NULL { RETURN NONE; };
    IF type::is_string($value) { RETURN $value; };
    IF type::is_bool($value) { RETURN IF $value { "true" } ELSE { "false" }; };
    IF type::is_int($value) { RETURN <string> $value; };
    IF type::is_number($value) { RETURN <string> <decimal> $value; };
    IF type::is_array($value) { RETURN array::filter(array::map($value, |$item| fn::connect_declared_text($item)), |$item| $item IS NOT NONE); };
    -- Objet : rendu tel quel, refusé par le contrôle de la description en Rust
    RETURN $value;
} COMMENT "Interne (opérations déclarées) : texte d'un paramètre, d'un en-tête ou d'un segment : texte tel quel, booléen true / false, entier, nombre décimal sans suffixe, liste de textes ; NONE et NULL : NONE (omis)";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_fields (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_fields($fields: any, $p: object) -> object {
    RETURN object::from_entries(array::filter(
        array::map(object::entries($fields ?? {}), |$e| [$e[0], fn::connect_declared_text(fn::connect_declared_bind($e[1], $p))]),
        |$e| $e[1] IS NOT NONE
    ));
} COMMENT "Interne (opérations déclarées) : paramètres, en-têtes ou champs de formulaire déclarés ($fields : nom → liaison ou littéral) en textes, valeurs absentes omises";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_template (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_template($value: any, $p: object, $depth: int) -> any {
    -- Profondeur bornée (le contrôle du paquet refuse un gabarit de plus de 8 niveaux)
    IF $depth > 8 { RETURN NONE; };
    IF type::is_object($value) {
        IF object::keys($value) = ["$value"] { RETURN $value["$value"]; };
        RETURN object::from_entries(array::filter(
            array::map(object::entries($value), |$e| [$e[0], fn::connect_declared_template($e[1], $p, $depth + 1)]),
            |$e| $e[1] IS NOT NONE
        ));
    };
    IF type::is_array($value) {
        RETURN array::filter(array::map($value, |$item| fn::connect_declared_template($item, $p, $depth + 1)), |$item| $item IS NOT NONE);
    };
    RETURN fn::connect_declared_bind($value, $p);
} COMMENT "Interne (opérations déclarées) : gabarit d'un corps JSON, d'une valeur d'encodeur ou d'un en-tête JSON ($value) rempli par les paramètres ($p) : liaisons aux feuilles, littéraux gardés, valeurs absentes omises ; une valeur liée (objet, liste) est rendue telle quelle, jamais relue comme gabarit";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_pointer (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_pointer($document: any, $pointer: any) -> any {
    IF $pointer IS NONE OR $pointer = "" { RETURN $document; };
    LET $segments = array::map(array::slice(string::split($pointer, "/"), 1), |$s| string::replace(string::replace($s, "~1", "/"), "~0", "~"));
    RETURN array::fold($segments, $document, |$at, $segment|
        IF type::is_array($at) {
            IF $segment = "-1" { array::last($at) } ELSE IF string::is_numeric($segment) { $at[<int> $segment] } ELSE { NONE }
        } ELSE IF type::is_object($at) { $at[$segment] } ELSE { NONE }
    );
} COMMENT "Interne (opérations déclarées) : valeur au pointeur JSON (RFC 6901, ~0 et ~1 décodés ; -1 : dernier élément d'une liste) d'un document ; vide : le document ; NONE si le chemin manque";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_link_next (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_link_next($link: any) -> any {
    IF !type::is_string($link) { RETURN NONE; };
    LET $part = array::find(string::split($link, ","), |$l| string::contains(string::lowercase($l), "rel=\"next\""));
    IF $part IS NONE OR !string::contains($part, "<") { RETURN NONE; };
    LET $url = string::split(string::split($part, "<")[1], ">")[0];
    RETURN IF string::len($url) > 0 { $url } ELSE { NONE };
} COMMENT "Interne (opérations déclarées) : adresse de la page suivante d'un en-tête Link (RFC 8288, rel=\"next\") ; NONE sans page suivante";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_failure (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_failure($errors: object, $response: object) -> any {
    LET $style = $errors.style ?? "http_status";
    LET $status = $response.status;
    LET $body = $response.body;
    LET $graphql_errors = $style = "graphql_errors" AND type::is_array($body.errors) AND array::len($body.errors) > 0;
    LET $success = $status >= 200 AND $status < 300 AND ($style != "slack_ok" OR $body.ok = true) AND !$graphql_errors;
    IF $success { RETURN NONE; };
    LET $found = IF $style = "stripe" { $body.error.code ?? $body.error.type }
        ELSE IF $style = "google" { $body.error.errors[0].reason ?? $body.error.details[0].reason ?? $body.error.status }
        ELSE IF $style = "graph" { $body.error.code }
        ELSE IF $style = "slack_ok" { $body.error }
        ELSE IF $style = "graphql_errors" { $body.errors[0].extensions.code }
        ELSE IF $style = "json_pointer" { fn::connect_declared_pointer($body, $errors.code) }
        ELSE { NONE };
    LET $provider = fn::connect_declared_text($found);
    LET $details = fn::connect_declared_compact({ status: $status, provider_code: IF type::is_string($provider) { $provider } ELSE { NONE } });
    LET $retry = fn::connect_declared_compact({ retry_after: $response.headers["retry-after"] });
    LET $rate = $status = 429
        OR ($style = "slack_ok" AND $provider = "ratelimited")
        OR ($style = "google" AND $status = 403 AND $provider IN ["rateLimitExceeded", "userRateLimitExceeded", "RATE_LIMIT_EXCEEDED"])
        OR ($style = "graphql_errors" AND $provider = "THROTTLED");
    IF $rate { RETURN { code: "CONNECT_REMOTE_RATE_LIMITED", details: object::extend($details, $retry) }; };
    IF $status >= 500 { RETURN { code: "CONNECT_REMOTE_UNAVAILABLE", details: object::extend($details, $retry) }; };
    LET $refused = $status = 401
        OR ($style = "slack_ok" AND $provider IN ["invalid_auth", "not_authed", "token_revoked", "token_expired", "account_inactive"])
        OR ($style = "graphql_errors" AND $provider = "UNAUTHENTICATED");
    IF $refused { RETURN { code: "CONNECT_REMOTE_AUTH_FAILED", details: $details }; };
    LET $scope = ($style = "slack_ok" AND $provider = "missing_scope")
        OR ($style = "google" AND $status = 403 AND $provider IN ["insufficientPermissions", "ACCESS_TOKEN_SCOPE_INSUFFICIENT"])
        OR ($style = "graph" AND $status = 403 AND $provider IN ["Authorization_RequestDenied", "ErrorAccessDenied", "AccessDenied"]);
    IF $scope { RETURN { code: "CONNECT_SCOPE_MISSING", details: $details }; };
    IF $style = "stripe" AND $status = 400 AND $body.error.type = "invalid_request_error" AND type::is_string($body.error.param) {
        RETURN { code: "CONNECT_INPUT_INVALID", details: object::extend($details, { param: $body.error.param }) };
    };
    RETURN { code: "CONNECT_REMOTE_REJECTED", details: $details };
} COMMENT "Interne (opérations déclarées) : échec d'une réponse lu selon le style déclaré ($errors : http_status, stripe, google, graph, slack_ok, graphql_errors, json_pointer avec le pointeur code) : NONE pour un succès (2xx ; ok vrai pour slack_ok ; sans errors pour graphql_errors), sinon { code (liste fermée : débit avec retry_after, indisponibilité, identifiants refusés, portée manquante, paramètre refusé par Stripe, refus), details ({ status, provider_code, retry_after, param }) }";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_next (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_next($pagination: any, $p: object, $value: any) -> any {
    IF $pagination IS NONE OR $pagination.style = "none" { RETURN NONE; };
    LET $style = $pagination.style;
    LET $body = $p.response.body;
    IF $pagination.has_more IS NOT NONE AND fn::connect_declared_pointer($body, $pagination.has_more) != true { RETURN NONE; };
    IF $style IN ["cursor_param", "page_token", "body_cursor", "continue_operation"] {
        LET $cursor = fn::connect_declared_text(fn::connect_declared_pointer($body, $pagination.next));
        IF !type::is_string($cursor) OR string::len($cursor) = 0 { RETURN NONE; };
        LET $key = IF $style = "body_cursor" { $pagination.field } ELSE IF $style = "continue_operation" { "cursor" } ELSE { $pagination.param };
        RETURN object::from_entries([[$key, $cursor]]);
    };
    IF $style IN ["next_url", "link_header"] {
        LET $url = IF $style = "next_url" { fn::connect_declared_pointer($body, $pagination.next) } ELSE { fn::connect_declared_link_next($p.response.headers.link) };
        RETURN IF type::is_string($url) AND string::len($url) > 0 { { url: $url } } ELSE { NONE };
    };
    IF $style IN ["offset_limit", "page_number"] {
        LET $items = IF $pagination.items IS NONE { $value } ELSE { fn::connect_declared_pointer($body, $pagination.items) };
        IF !type::is_array($items) OR array::len($items) = 0 { RETURN NONE; };
        LET $size = IF type::is_number($pagination.size) { $pagination.size } ELSE { fn::connect_declared_bind($pagination.size, $p) };
        IF type::is_number($size) AND array::len($items) < $size { RETURN NONE; };
        LET $current = $p.page[$pagination.param];
        LET $next = IF $style = "offset_limit" { ($current ?? $pagination.start ?? 0) + array::len($items) } ELSE { ($current ?? $pagination.start ?? 1) + 1 };
        RETURN object::from_entries([[$pagination.param, $next]]);
    };
    RETURN NONE;
} COMMENT "Interne (opérations déclarées) : page suivante selon la pagination déclarée ($pagination), la réponse ($p) et la sortie ($value) : { <param> : curseur ou jeton } (cursor_param, page_token), { <field> : curseur } (body_cursor), { cursor } (continue_operation), { url } (next_url, link_header), { <param> : décalage ou numéro } (offset_limit, page_number : page pleine seulement) ; NONE sur la dernière page (has_more faux, valeur absente ou vide)";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_body (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_body($body: any, $p: object, $cursor: any) -> any {
    IF $body IS NONE { RETURN NONE; };
    IF $body.json IS NOT NONE {
        LET $json = fn::connect_declared_template($body.json, $p, 0);
        RETURN { json: IF $cursor IS NONE { $json } ELSE { object::extend($json, $cursor) } };
    };
    IF $body.form IS NOT NONE { RETURN { form: fn::connect_declared_fields($body.form, $p) }; };
    RETURN { encoder: $body.encoder, value: fn::connect_declared_template($body.value, $p, 0) };
} COMMENT "Interne (opérations déclarées) : corps déclaré ($body : json, form, ou encoder et value) rempli par les paramètres ($p) ; $cursor (body_cursor) : champs ajoutés au corps JSON";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_request
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_request($op: object, $p: object) -> object {
    LET $http = $op.http;
    LET $pagination = $op.pagination;
    LET $style = $pagination.style;
    LET $page = $p.page;
    LET $json_headers = fn::connect_declared_template($http.json_headers ?? {}, $p, 0);
    LET $base = fn::connect_declared_compact({
        method: $http.method,
        headers: fn::connect_declared_fields($http.headers, $p),
        json_headers: IF object::is_empty($json_headers) { NONE } ELSE { $json_headers },
        auth: $http.auth ?? "default"
    });
    -- Page suivante donnée par une adresse complète (next_url, link_header)
    IF $page IS NOT NONE AND $style IN ["next_url", "link_header"] {
        RETURN object::extend($base, { url: $page.url });
    };
    LET $query = fn::connect_declared_fields($http.query, $p);
    LET $paged = $page IS NOT NONE AND $style IN ["cursor_param", "page_token", "offset_limit", "page_number"] AND $page[$pagination.param] IS NOT NONE;
    LET $cursor = IF $page IS NOT NONE AND $style = "body_cursor" AND $page[$pagination.field] IS NOT NONE { object::from_entries([[$pagination.field, $page[$pagination.field]]]) } ELSE { NONE };
    LET $request = object::extend($base, {
        path: array::map($http.path ?? [], |$segment| fn::connect_declared_text(fn::connect_declared_bind($segment, $p))),
        query: IF $paged { object::extend($query, object::from_entries([[$pagination.param, fn::connect_declared_text($page[$pagination.param])]])) } ELSE { $query }
    });
    LET $body = fn::connect_declared_body($http.body, $p, $cursor);
    RETURN IF $body IS NONE { $request } ELSE { object::extend($request, { body: $body }) };
} COMMENT "Opérations déclarées (accès lyxal_connect_runner, appelée par ConnectorRunner) : description de requête d'une opération déclarée ($op : http, pagination) avec les paramètres ($p : input, config, account, page, language) : méthode, segments, paramètres et en-têtes liés (valeurs absentes omises), en-têtes JSON (json_headers, sérialisés par Rust), corps (json, form, encoder), auth ; page suivante ajoutée selon la pagination (paramètre, champ du corps, ou adresse complète url)";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_response
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_response($op: object, $p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $failure = fn::connect_declared_failure($op.errors ?? { style: "http_status" }, $p.response);
    IF $failure IS NOT NONE { RETURN fn::error_result($failure.code, $language, $failure.details); };
    LET $pointer = $op.output.pointer ?? "";
    LET $value = fn::connect_declared_pointer($p.response.body, $pointer);
    IF $pointer != "" AND $value IS NONE { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: $p.response.status }); };
    LET $output = IF $op.output.key IS NONE { $value } ELSE { object::from_entries([[$op.output.key, $value]]) };
    LET $next = fn::connect_declared_next($op.pagination, $p, $value);
    RETURN fn::result_ok(IF $next IS NONE { { output: $output } } ELSE { { output: $output, next: $next } });
} COMMENT "Opérations déclarées (accès lyxal_connect_runner, appelée par ConnectorRunner) : lit la réponse d'une opération déclarée ($op : errors, output, pagination) avec les paramètres ($p : response, input, page, language) : échec selon le style d'erreur (code de la liste fermée), sinon fn::result_ok({ output (valeur au pointeur, sous la clé déclarée ; corps entier par défaut ; pointeur sans valeur : CONNECT_RESPONSE_INVALID), next (page suivante déclarée) })";
