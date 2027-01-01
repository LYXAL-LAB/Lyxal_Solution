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
-- littéral x tel quel ; { "$optional": { … } } est un objet omis quand toutes ses valeurs sont
-- absentes. Une valeur absente (NONE) est omise des paramètres, des en-têtes, des formulaires et
-- des corps JSON.

-- ----------------------------------------------------------------------------
-- fn::connect_declared_compact (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_compact($data: object) -> object {
    RETURN object::from_entries(array::filter(object::entries($data), |$e| $e[1] IS NOT NONE));
} COMMENT "Interne (opérations déclarées) : objet sans ses champs absents (NONE)";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_bind (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_bind($data: any, $p: object) -> any {
    IF type::is_object($data) AND object::keys($data) = ["$value"] { RETURN $data["$value"]; };
    IF type::is_string($data) AND string::matches($data, "^(input|config|account|page)(\\.[A-Za-z0-9_-]{1,64})+$") {
        RETURN array::fold(string::split($data, "."), $p, |$at, $key| IF type::is_object($at) { $at[$key] } ELSE { NONE });
    };
    RETURN $data;
} COMMENT "Interne (opérations déclarées) : valeur d'une liaison ($data) dans les paramètres ($p) : chemin input.…, config.…, account.…, page.… (NONE si absent), littéral { \"$value\": x }, sinon le littéral lui-même";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_text (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_text($data: any) -> any {
    IF $data IS NONE OR $data = NULL { RETURN NONE; };
    IF type::is_string($data) { RETURN $data; };
    IF type::is_bool($data) { RETURN IF $data { "true" } ELSE { "false" }; };
    IF type::is_int($data) { RETURN <string> $data; };
    IF type::is_number($data) { RETURN <string> <decimal> $data; };
    IF type::is_array($data) { RETURN array::filter(array::map($data, |$item| fn::connect_declared_text($item)), |$item| $item IS NOT NONE); };
    -- Objet : rendu tel quel, refusé par le contrôle de la description en Rust
    RETURN $data;
} COMMENT "Interne (opérations déclarées) : texte d'un paramètre, d'un en-tête ou d'un segment : texte tel quel, booléen true / false, entier, nombre décimal sans suffixe, liste de textes ; NONE et NULL : NONE (omis)";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_segment (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_segment($segment: any, $p: object) -> any {
    IF type::is_object($segment) AND object::keys($segment) = ["join"] {
        -- Segment composé (identifiant suivi d'une action, {name}:batchUpdate de Google) : une
        -- partie absente rend le segment absent (refusé par le contrôle de la description)
        LET $parts = array::map($segment.join, |$part| fn::connect_declared_text(fn::connect_declared_bind($part, $p)));
        RETURN IF array::any($parts, |$part| !type::is_string($part)) { NONE } ELSE { array::join($parts, "") };
    };
    IF type::is_object($segment) AND object::keys($segment) = ["double_encode"] {
        -- Valeur que le service veut encodée deux fois quand elle commence par « / » ou contient
        -- « // » (UUID de réunion de Zoom) : premier encodage ici, second par le transport
        LET $text = fn::connect_declared_text(fn::connect_declared_bind($segment.double_encode, $p));
        IF !type::is_string($text) OR !(string::starts_with($text, "/") OR string::contains($text, "//")) { RETURN $text; };
        RETURN fn::utils_encode_uri($text);
    };
    RETURN fn::connect_declared_text(fn::connect_declared_bind($segment, $p));
} COMMENT "Interne (opérations déclarées) : texte d'un segment de chemin : liaison ou littéral, valeur { double_encode: liaison } encodée une première fois si elle commence par « / » ou contient « // » (le transport encode la seconde), ou segment composé { join: [parties] } dont les textes sont mis bout à bout (NONE si une partie manque)";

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

DEFINE FUNCTION OVERWRITE fn::connect_declared_template($data: any, $p: object, $depth: int) -> any {
    -- Profondeur bornée (le contrôle du paquet refuse un gabarit de plus de 8 niveaux)
    IF $depth > 8 { RETURN NONE; };
    IF type::is_object($data) {
        IF object::keys($data) = ["$value"] { RETURN $data["$value"]; };
        IF object::keys($data) = ["$optional"] {
            -- Objet facultatif (relationships d'un document JSON:API) : jamais envoyé vide
            LET $filled = fn::connect_declared_template($data["$optional"], $p, $depth + 1);
            RETURN IF type::is_object($filled) AND object::is_empty($filled) { NONE } ELSE { $filled };
        };
        RETURN object::from_entries(array::filter(
            array::map(object::entries($data), |$e| [$e[0], fn::connect_declared_template($e[1], $p, $depth + 1)]),
            |$e| $e[1] IS NOT NONE
        ));
    };
    IF type::is_array($data) {
        RETURN array::filter(array::map($data, |$item| fn::connect_declared_template($item, $p, $depth + 1)), |$item| $item IS NOT NONE);
    };
    RETURN fn::connect_declared_bind($data, $p);
} COMMENT "Interne (opérations déclarées) : gabarit d'un corps JSON, d'une valeur d'encodeur ou d'un en-tête JSON ($data) rempli par les paramètres ($p) : liaisons aux feuilles, littéraux gardés, valeurs absentes omises, objet { \"$optional\": … } omis s'il reste vide ; une valeur liée (objet, liste) est rendue telle quelle, jamais relue comme gabarit";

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
    -- Erreurs d'utilisateur d'une mutation GraphQL (userErrors de Shopify, pointeur déclaré)
    LET $user_errors = IF $style = "graphql_errors" AND $errors.user_errors IS NOT NONE { fn::connect_declared_pointer($body, $errors.user_errors) } ELSE { NONE };
    LET $user_failed = type::is_array($user_errors) AND array::len($user_errors) > 0;
    -- Code rendu dans un succès (success_code : codeRetour de Chorus Pro) : toute valeur au
    -- pointeur autre que la valeur de réussite est un refus ; pointeur sans valeur : succès
    LET $returned = IF $style = "success_code" { fn::connect_declared_pointer($body, $errors.code) } ELSE { NONE };
    LET $code_failed = $returned IS NOT NONE AND $returned != NULL AND $returned != $errors.success;
    -- Membre rendu d'une union (rejection : résultat d'une mutation GraphQL, succès ou rejets
    -- typés de Swan) : un type rendu hors des succès déclarés est un refus ; seul le nom du
    -- type est lu, jamais le libellé du rejet
    LET $result = IF $style = "graphql_errors" AND $errors.rejection IS NOT NONE { fn::connect_declared_pointer($body, $errors.rejection.pointer) } ELSE { NONE };
    LET $member = IF type::is_object($result) { $result["__typename"] } ELSE { NONE };
    LET $rejected = type::is_string($member) AND $member NOTINSIDE $errors.rejection.success;
    -- Refus partiel dans un succès (partial) : liste des éléments refusés (insertErrors de
    -- BigQuery), ou erreur qui les décrit (partialFailureError de Google Ads)
    LET $refused_items = IF $errors.partial IS NONE { NONE } ELSE { fn::connect_declared_pointer($body, $errors.partial) };
    LET $refused_error = IF type::is_object($refused_items) AND object::len($refused_items) > 0 { $refused_items } ELSE { NONE };
    LET $partly = $refused_error IS NOT NONE OR (type::is_array($refused_items) AND array::len($refused_items) > 0);
    LET $success = $status >= 200 AND $status < 300 AND ($style != "slack_ok" OR $body.ok = true) AND !$graphql_errors AND !$user_failed AND !$code_failed AND !$rejected AND !$partly;
    IF $success { RETURN NONE; };
    IF $partly AND $status >= 200 AND $status < 300 {
        -- Nombre d'éléments refusés et raison du premier : jamais leur contenu
        LET $first = $refused_error ?? $refused_items[0];
        LET $reason = fn::connect_declared_text($first.errors[0].reason ?? $first.reason ?? $first.status ?? $first.code);
        RETURN { code: "CONNECT_REMOTE_REJECTED", details: fn::connect_declared_compact({ status: $status, refused_items: IF $refused_error IS NONE { array::len($refused_items) } ELSE { NONE }, provider_code: IF type::is_string($reason) AND string::len($reason) <= 128 { $reason } ELSE { NONE } }) };
    };
    IF $status >= 200 AND $status < 300 AND !$graphql_errors AND $rejected {
        RETURN { code: "CONNECT_REMOTE_REJECTED", details: fn::connect_declared_compact({ status: $status, provider_code: IF string::matches($member, "^[A-Za-z_][A-Za-z0-9_]{0,127}$") { $member } ELSE { NONE } }) };
    };
    IF $status >= 200 AND $status < 300 AND $user_failed {
        LET $user_code = fn::connect_declared_text($user_errors[0].code);
        RETURN { code: "CONNECT_REMOTE_REJECTED", details: fn::connect_declared_compact({ status: $status, provider_code: IF type::is_string($user_code) { $user_code } ELSE { NONE } }) };
    };
    LET $found = IF $style = "stripe" { $body.error.code ?? $body.error.type }
        ELSE IF $style = "google" { $body.error.errors[0].reason ?? $body.error.details[0].reason ?? $body.error.status }
        ELSE IF $style = "graph" { $body.error.code }
        ELSE IF $style = "slack_ok" { $body.error }
        ELSE IF $style = "graphql_errors" { $body.errors[0].extensions.code }
        ELSE IF $style = "json_pointer" { fn::connect_declared_pointer($body, $errors.code) }
        ELSE IF $style = "success_code" { $returned }
        ELSE IF $style = "github" { $body.errors[0].code }
        ELSE IF $style = "meta" { $body.error.code }
        ELSE IF $style = "hubspot" { $body.category }
        ELSE { NONE };
    LET $provider = fn::connect_declared_text($found);
    LET $details = fn::connect_declared_compact({ status: $status, provider_code: IF type::is_string($provider) AND ($style != "success_code" OR string::len($provider) <= 128) { $provider } ELSE { NONE } });
    -- Refus rendu dans une réponse 2xx : jamais repris, quel que soit le code
    IF $code_failed AND $status >= 200 AND $status < 300 { RETURN { code: "CONNECT_REMOTE_REJECTED", details: $details }; };
    -- Attente : en-tête Retry-After, sinon coût GraphQL (extensions.cost : coût demandé moins
    -- coût disponible, divisé par le débit de reconstitution, en secondes entières)
    LET $cost = $body.extensions.cost;
    LET $throttle = $cost.throttleStatus;
    LET $by_cost = IF $style = "graphql_errors" AND type::is_number($cost.requestedQueryCost) AND type::is_number($throttle.currentlyAvailable) AND type::is_number($throttle.restoreRate) AND $throttle.restoreRate > 0 {
        math::max([1, <int> math::ceil(<float> ($cost.requestedQueryCost - $throttle.currentlyAvailable) / $throttle.restoreRate)])
    } ELSE { NONE };
    -- GitHub : fin de la fenêtre de débit (x-ratelimit-reset, secondes Unix) moins maintenant
    LET $reset = $response.headers["x-ratelimit-reset"];
    LET $by_reset = IF $style = "github" AND type::is_string($reset) AND string::is_numeric($reset) AND string::len($reset) <= 12 {
        <string> math::max([1, <int> $reset - time::unix(time::now())])
    } ELSE { NONE };
    LET $retry = fn::connect_declared_compact({ retry_after: $response.headers["retry-after"] ?? $by_cost ?? $by_reset });
    LET $rate = $status = 429
        OR ($style = "slack_ok" AND $provider = "ratelimited")
        OR ($style = "google" AND $status = 403 AND $provider IN ["rateLimitExceeded", "userRateLimitExceeded", "RATE_LIMIT_EXCEEDED"])
        OR ($style = "graphql_errors" AND $provider = "THROTTLED")
        OR ($style = "github" AND $status = 403 AND ($response.headers["x-ratelimit-remaining"] = "0" OR $response.headers["retry-after"] IS NOT NONE))
        OR ($style = "meta" AND $body.error.code IN [4, 17, 32, 613, 80007, 130429, 131048, 131056])
        OR ($style = "hubspot" AND $provider = "RATE_LIMITS");
    IF $rate { RETURN { code: "CONNECT_REMOTE_RATE_LIMITED", details: object::extend($details, $retry) }; };
    IF $status >= 500 { RETURN { code: "CONNECT_REMOTE_UNAVAILABLE", details: object::extend($details, $retry) }; };
    LET $refused = $status = 401
        OR ($style = "slack_ok" AND $provider IN ["invalid_auth", "not_authed", "token_revoked", "token_expired", "account_inactive"])
        OR ($style = "graphql_errors" AND $provider = "UNAUTHENTICATED")
        OR ($style = "meta" AND $body.error.code = 190);
    IF $refused { RETURN { code: "CONNECT_REMOTE_AUTH_FAILED", details: $details }; };
    LET $scope = ($style = "slack_ok" AND $provider = "missing_scope")
        OR ($style = "google" AND $status = 403 AND $provider IN ["insufficientPermissions", "ACCESS_TOKEN_SCOPE_INSUFFICIENT"])
        OR ($style = "graph" AND $status = 403 AND $provider IN ["Authorization_RequestDenied", "ErrorAccessDenied", "AccessDenied"])
        OR ($style = "meta" AND ($body.error.code = 10 OR (type::is_number($body.error.code) AND $body.error.code >= 200 AND $body.error.code <= 299)))
        OR ($style = "hubspot" AND $provider = "MISSING_SCOPES")
        OR ($style = "graphql_errors" AND $provider = "ACCESS_DENIED");
    IF $scope { RETURN { code: "CONNECT_SCOPE_MISSING", details: $details }; };
    IF $style = "stripe" AND $status = 400 AND $body.error.type = "invalid_request_error" AND type::is_string($body.error.param) {
        RETURN { code: "CONNECT_INPUT_INVALID", details: object::extend($details, { param: $body.error.param }) };
    };
    IF $style = "github" AND $status = 422 AND type::is_string($body.errors[0].field) {
        RETURN { code: "CONNECT_INPUT_INVALID", details: object::extend($details, { param: $body.errors[0].field }) };
    };
    RETURN { code: "CONNECT_REMOTE_REJECTED", details: $details };
} COMMENT "Interne (opérations déclarées) : échec d'une réponse lu selon le style déclaré ($errors : http_status, stripe, google, graph, slack_ok, graphql_errors avec le pointeur user_errors facultatif et la lecture rejection facultative du membre rendu d'une union ({ pointer : résultat de la mutation, success : noms des types de succès } ; __typename hors des succès : refus, CONNECT_REMOTE_REJECTED avec le nom du type, jamais le libellé du rejet), json_pointer avec le pointeur code, github, meta (Graph API de Meta : error.code), hubspot (category), success_code avec le pointeur code et la valeur de réussite success (code rendu dans une réponse 2xx : toute autre valeur est un refus, CONNECT_REMOTE_REJECTED avec ce code de 128 caractères au plus, jamais le libellé) ; pointeur partial de tout style (liste non vide d'éléments refusés dans une réponse 2xx : refus, CONNECT_REMOTE_REJECTED avec leur nombre refused_items et la raison du premier, jamais leur contenu)) : NONE pour un succès (2xx ; ok vrai pour slack_ok ; sans errors, userErrors ni type de rejet pour graphql_errors ; code égal à success ou absent pour success_code), sinon { code (liste fermée : refus pour des userErrors non vides avec le code du premier ; débit avec retry_after, lu dans Retry-After, calculé par le coût GraphQL extensions.cost ou par x-ratelimit-reset de GitHub (403 ou 429 avec x-ratelimit-remaining à 0 ou Retry-After), indisponibilité, identifiants refusés (Meta : code 190), portée manquante (Meta : codes 10 et 200 à 299 ; HubSpot : MISSING_SCOPES ; GraphQL : ACCESS_DENIED de Shopify), débit de Meta (codes 4, 17, 32, 613, 80007, 130429, 131048, 131056) et de HubSpot (RATE_LIMITS), paramètre refusé par Stripe ou par la validation de GitHub (422, champ du premier élément de errors), refus), details ({ status, provider_code, retry_after, param, refused_items }) }";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_advances (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_advances($cursor: any, $reached: any) -> bool {
    LET $whole = |$v: any| fn::validation_regex($v, "^[0-9]{1,18}$").valid;
    IF !type::is_string($cursor) OR !$whole($cursor) { RETURN false; };
    LET $floor = IF type::is_string($reached) AND $whole($reached) { <int> $reached } ELSE { 0 };
    RETURN <int> $cursor > $floor;
} COMMENT "Interne (opérations déclarées) : vrai si le curseur lu ($cursor, texte) est un entier plus grand que celui de la page demandée ($reached, texte ; zéro s'il est absent ou n'est pas un entier positif)";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_given (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_given($op: object, $p: object) -> any {
    LET $body = $op.http.body;
    LET $place = IF $op.pagination.field IS NONE { $op.http.query } ELSE IF $body.graphql IS NOT NONE { $body.graphql.variables } ELSE { $body.json };
    RETURN IF type::is_object($place) { fn::connect_declared_bind($place[$op.pagination.field ?? $op.pagination.param], $p) } ELSE { NONE };
} COMMENT "Interne (opérations déclarées) : page demandée par l'appelant pour la première lecture : valeur de l'entrée liée au paramètre de requête param, au champ field du corps JSON ou à la variable GraphQL field de la pagination ($op, $p) ; NONE si elle n'est pas donnée";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_page_valid (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_page_valid($op: object) -> bool {
    LET $pagination = $op.pagination;
    LET $style = $pagination.style;
    LET $body = $op.http.body;
    LET $named = |$v: any| fn::validation_required_string($v, 1, 64).valid;
    LET $pointed = |$v: any| type::is_string($v) AND string::starts_with($v, "/");
    IF $pagination.tie IS NOT NONE AND !(
        $style = "cursor_param" AND $pagination.increasing != true AND $pointed($pagination.next)
        AND $named($pagination.tie.param) AND $pagination.tie.param != $pagination.param AND $pointed($pagination.tie.next)
    ) { RETURN false; };
    IF $pagination.increasing = true AND !($style IN ["cursor_param", "body_cursor"] AND $pointed($pagination.next)) { RETURN false; };
    IF $pagination.field IS NONE { RETURN true; };
    IF $pagination.param IS NOT NONE OR !$named($pagination.field) { RETURN false; };
    IF $style IN ["body_cursor", "graphql_cursor"] { RETURN true; };
    IF $style NOTINSIDE ["page_number", "offset_limit"] { RETURN false; };
    LET $place = IF $body.graphql IS NOT NONE { $body.graphql.variables } ELSE { $body.json };
    RETURN type::is_object($place) AND type::is_string($place[$pagination.field]) AND string::starts_with($place[$pagination.field], "input.");
} COMMENT "Interne (fn::connect_operations_register) : vrai si la page suivante d'une opération déclarée ($op : http, pagination) est bien placée : field (champ du corps JSON ou variable GraphQL, lié à une entrée pour page_number et offset_limit) jamais avec param, increasing de cursor_param ou body_cursor, tie ({ param, next }) de cursor_param avec un paramètre distinct ; mêmes règles que ConnectorPackage";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_next (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_next($pagination: any, $p: object, $data: any) -> any {
    IF $pagination IS NONE OR $pagination.style = "none" { RETURN NONE; };
    LET $style = $pagination.style;
    LET $body = $p.response.body;
    IF $pagination.has_more IS NOT NONE AND fn::connect_declared_pointer($body, $pagination.has_more) != true { RETURN NONE; };
    -- Fin par page vide (stop_on_empty : HelloAsso rend encore un jeton sur la dernière page,
    -- Mailgun une adresse)
    IF $pagination.stop_on_empty = true {
        LET $listed = IF $pagination.items IS NONE { $data } ELSE { fn::connect_declared_pointer($body, $pagination.items) };
        IF !type::is_array($listed) OR array::len($listed) = 0 { RETURN NONE; };
    };
    IF $style IN ["cursor_param", "page_token", "body_cursor", "continue_operation", "graphql_cursor"] {
        -- Curseur d'un en-tête (next_header) : déjà contrôlé par fn::connect_declared_response
        LET $cursor = IF $pagination.next_header IS NOT NONE { $p.response.headers[$pagination.next_header] } ELSE { fn::connect_declared_text(fn::connect_declared_pointer($body, $pagination.next)) };
        IF !type::is_string($cursor) OR string::len($cursor) = 0 { RETURN NONE; };
        -- Borne entière qui n'avance pas (zéro compris) : aucune suite (increasing)
        IF $pagination.increasing = true AND !fn::connect_declared_advances($cursor, $pagination.reached) { RETURN NONE; };
        -- Curseur et départage (tie) : les deux valeurs du même élément, toujours ensemble ; une
        -- seconde valeur absente est refusée par fn::connect_declared_response
        IF $pagination.tie IS NOT NONE {
            RETURN object::from_entries([[$pagination.param, $cursor], [$pagination.tie.param, fn::connect_declared_text(fn::connect_declared_pointer($body, $pagination.tie.next))]]);
        };
        -- Rang rendu par le service (increasing) : écrit en nombre dans le corps
        IF $style = "body_cursor" AND $pagination.increasing = true { RETURN object::from_entries([[$pagination.field, <int> $cursor]]); };
        LET $slot = IF $style IN ["body_cursor", "graphql_cursor"] { $pagination.field } ELSE IF $style = "continue_operation" { "cursor" } ELSE { $pagination.param };
        RETURN object::from_entries([[$slot, $cursor]]);
    };
    IF $style IN ["next_url", "link_header"] {
        LET $url = IF $style = "next_url" { fn::connect_declared_pointer($body, $pagination.next) } ELSE { fn::connect_declared_link_next($p.response.headers.link) };
        -- Adresse au pointeur : complète (« schéma://… ») ou chemin absolu (« /… ») ; un mot nu
        -- (« null » en texte) n'est pas une adresse et n'annonce aucune suite
        LET $address = $style = "link_header" OR (type::is_string($url) AND (string::starts_with($url, "/") OR string::contains($url, "://")));
        -- Une adresse égale à celle de la page lue ne fait pas tourner l'appelant en rond
        RETURN IF type::is_string($url) AND string::len($url) > 0 AND $address AND $url != $p.page.url { { url: $url } } ELSE { NONE };
    };
    -- Rang et total comptés avant que le service réunisse des lignes (step_by_size) : ni une page
    -- courte ni une page vide ne finit la liste, seul le total la finit
    IF $pagination.step_by_size = true {
        LET $step = IF type::is_number($pagination.size) { $pagination.size } ELSE { fn::connect_declared_bind($pagination.size, $p) };
        LET $slot = $pagination.param ?? $pagination.field;
        LET $total = fn::connect_declared_pointer($body, $pagination.total);
        IF !type::is_number($step) OR $step <= 0 OR !type::is_number($total) { RETURN NONE; };
        LET $rank = ($p.page[$slot] ?? $pagination.start ?? 0) + $step;
        RETURN IF $rank < $total { object::from_entries([[$slot, $rank]]) } ELSE { NONE };
    };
    IF $style IN ["offset_limit", "page_number"] {
        LET $items = IF $pagination.items IS NONE { $data } ELSE { fn::connect_declared_pointer($body, $pagination.items) };
        IF !type::is_array($items) OR array::len($items) = 0 { RETURN NONE; };
        LET $size = IF type::is_number($pagination.size) { $pagination.size } ELSE { fn::connect_declared_bind($pagination.size, $p) };
        -- Paramètre de requête, ou champ du corps JSON ou variable GraphQL
        LET $slot = $pagination.param ?? $pagination.field;
        LET $current = $p.page[$slot];
        -- Total déclaré (Spendesk : une page demandée après la dernière est une erreur) : la
        -- suite s'arrête quand les éléments lus atteignent le total, jamais sur la taille de la page
        IF $pagination.total IS NOT NONE {
            LET $total = fn::connect_declared_pointer($body, $pagination.total);
            IF !type::is_number($total) { RETURN NONE; };
            IF $style = "offset_limit" {
                LET $seen = ($current ?? $pagination.start ?? 0) + array::len($items);
                RETURN IF $seen < $total { object::from_entries([[$slot, $seen]]) } ELSE { NONE };
            };
            IF !type::is_number($size) OR $size <= 0 { RETURN NONE; };
            LET $first_page = $pagination.declared_start ?? 1;
            LET $number = $current ?? $pagination.start ?? $first_page;
            RETURN IF ($number - $first_page + 1) * $size < $total { object::from_entries([[$slot, $number + 1]]) } ELSE { NONE };
        };
        IF type::is_number($size) AND array::len($items) < $size { RETURN NONE; };
        LET $next = IF $style = "offset_limit" { ($current ?? $pagination.start ?? 0) + array::len($items) } ELSE { ($current ?? $pagination.start ?? 1) + 1 };
        RETURN object::from_entries([[$slot, $next]]);
    };
    RETURN NONE;
} COMMENT "Interne (opérations déclarées) : page suivante selon la pagination déclarée ($pagination), la réponse ($p) et la sortie ($data) : { <param> : curseur ou jeton } (cursor_param, page_token ; next_header de cursor_param : lu dans cet en-tête de la réponse), { <field> : curseur } (body_cursor, graphql_cursor : variable), { cursor } (continue_operation), tie (cursor_param) : le curseur et sa valeur de départage, lue au pointeur tie.next, sous tie.param, stop_on_empty (cursor_param, page_token, next_url) : aucune suite après une page sans élément, increasing (cursor_param ; body_cursor, curseur écrit en nombre) : aucune suite si le curseur entier ne dépasse pas celui de la page demandée ($pagination.reached) ; { url } (next_url, link_header : adresse complète, ou chemin absolu « /… » que Rust rend complet sur l'adresse de base ; un texte au pointeur de next_url qui n'est ni l'un ni l'autre n'annonce aucune suite ; jamais l'adresse de la page lue), { <param> ou <field> : décalage ou numéro, un nombre } (offset_limit, page_number : page pleine seulement, ou toute page non vide sans size (service qui rend moins que demandé) ; avec le pointeur total : tant que les éléments lus, décalage plus éléments ou rang de la page fois sa taille, restent sous le total) ; NONE sur la dernière page (has_more faux, valeur absente ou vide, total atteint ou illisible)";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_beyond (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_beyond($pagination: object, $p: object, $data: any, $next: any) -> bool {
    LET $size = IF type::is_number($pagination.size) { $pagination.size } ELSE { fn::connect_declared_bind($pagination.size, $p) };
    -- Taille laissée au service : la page suivante en compte autant que celle qui vient d'être lue
    LET $items = IF $pagination.items IS NONE { $data } ELSE { fn::connect_declared_pointer($p.response.body, $pagination.items) };
    LET $step = IF type::is_number($size) AND $size > 0 { $size } ELSE IF type::is_array($items) { array::len($items) } ELSE { 0 };
    LET $slot = $pagination.param ?? $pagination.field;
    IF $next IS NONE {
        -- Plus de suite d'après un total que le service plafonne lui-même au rang refusé
        LET $total = IF $pagination.total IS NONE { NONE } ELSE { fn::connect_declared_pointer($p.response.body, $pagination.total) };
        IF !type::is_number($total) OR $total < $pagination.max_rank { RETURN false; };
        LET $current = $p.page[$slot] ?? $pagination.start ?? IF $pagination.style = "offset_limit" { 0 } ELSE { $pagination.declared_start };
        RETURN IF $pagination.style = "offset_limit" { $current + $step >= $pagination.max_rank } ELSE { ($current - $pagination.declared_start + 1) * $step >= $pagination.max_rank };
    };
    LET $at = $next[$slot];
    RETURN IF $pagination.style = "offset_limit" { $at + $step > $pagination.max_rank } ELSE { ($at - $pagination.declared_start + 1) * $step > $pagination.max_rank };
} COMMENT "Interne (opérations déclarées) : vrai si la page suivante ($next) dépasserait le rang $pagination.max_rank au-delà duquel le service refuse de lire (décalage plus taille, ou numéro de page fois taille ; sans taille demandée, celle de la page lue, $data), ou si la liste finit sur ce rang alors que son total l'atteint (total plafonné par le service) : la liste est incomplète";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_body (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_body($body: any, $p: object, $cursor: any) -> any {
    IF $body IS NONE { RETURN NONE; };
    -- GraphQL (décision L44) : document littéral, variables liées, curseur dans les variables
    IF $body.graphql IS NOT NONE {
        LET $variables = fn::connect_declared_template($body.graphql.variables ?? {}, $p, 0);
        RETURN { json: fn::connect_declared_compact({
            query: $body.graphql.query,
            variables: IF $cursor IS NONE { $variables } ELSE { object::extend($variables, $cursor) },
            operationName: $body.graphql.operation_name
        }) };
    };
    IF $body.json IS NOT NONE {
        LET $json = fn::connect_declared_template($body.json, $p, 0);
        RETURN { json: IF $cursor IS NONE { $json } ELSE { object::extend($json, $cursor) } };
    };
    IF $body.form IS NOT NONE { RETURN { form: fn::connect_declared_fields($body.form, $p) }; };
    RETURN { encoder: $body.encoder, value: fn::connect_declared_template($body.value, $p, 0) };
} COMMENT "Interne (opérations déclarées) : corps déclaré ($body : json, form, graphql, ou encoder et value) rempli par les paramètres ($p) ; GraphQL : corps JSON { query (document littéral), variables (gabarit rempli), operationName } ; $cursor (page suivante posée dans le corps : champ du corps JSON, ou variable GraphQL)";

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
        -- Chemin absolu « /… » : rendu complet par Rust sur l'adresse de base, celle de
        -- l'opération si elle en déclare une
        LET $relative = type::is_string($page.url) AND string::starts_with($page.url, "/");
        -- Lecture en POST : le corps (filtres, type de contenu) repart avec chaque page
        RETURN object::extend($base, fn::connect_declared_compact({
            url: $page.url,
            base_url: IF $relative { $http.base_url } ELSE { NONE },
            body: fn::connect_declared_body($http.body, $p, NONE)
        }));
    };
    -- Première page demandée à une adresse gardée par l'appelant (resume : lien de suite d'une
    -- lecture « delta »), appelée telle quelle : elle porte déjà les paramètres de la première lecture
    LET $resumed = IF $page IS NONE AND $pagination.resume IS NOT NONE { fn::connect_declared_bind($pagination.resume, $p) } ELSE { NONE };
    IF type::is_string($resumed) { RETURN object::extend($base, { url: $resumed }); };
    LET $query = fn::connect_declared_fields($http.query, $p);
    LET $paged = $page IS NOT NONE AND $style IN ["cursor_param", "page_token", "offset_limit", "page_number"] AND $pagination.param IS NOT NONE AND $page[$pagination.param] IS NOT NONE;
    -- Curseur et départage (tie) : deux paramètres
    LET $slots = IF $pagination.tie IS NONE { [$pagination.param] } ELSE { [$pagination.param, $pagination.tie.param] };
    -- Curseur, numéro ou rang posé dans le corps JSON ou dans les variables GraphQL (field)
    LET $cursor = IF $page IS NOT NONE AND $style IN ["body_cursor", "graphql_cursor", "offset_limit", "page_number"] AND $pagination.field IS NOT NONE AND $page[$pagination.field] IS NOT NONE { object::from_entries([[$pagination.field, $page[$pagination.field]]]) } ELSE { NONE };
    LET $request = object::extend($base, fn::connect_declared_compact({
        base_url: $http.base_url,
        path: array::map($http.path ?? [], |$segment| fn::connect_declared_segment($segment, $p)),
        trailing_slash: IF $http.trailing_slash = true { true } ELSE { NONE },
        query: IF $paged { object::extend($query, fn::connect_declared_compact(object::from_entries(array::map($slots, |$slot| [$slot, fn::connect_declared_text($page[$slot])])))) } ELSE { $query }
    }));
    LET $body = fn::connect_declared_body($http.body, $p, $cursor);
    RETURN IF $body IS NONE { $request } ELSE { object::extend($request, { body: $body }) };
} COMMENT "Opérations déclarées (accès lyxal_connect_runner, appelée par ConnectorRunner) : description de requête d'une opération déclarée ($op : http, pagination) avec les paramètres ($p : input, config, account, page, language) : méthode, adresse de base propre à l'opération (base_url : autre hôte déclaré du connecteur), segments (trailing_slash : barre oblique finale exigée par le fournisseur, chemins de Django REST Framework), paramètres et en-têtes liés (valeurs absentes omises), en-têtes JSON (json_headers, sérialisés par Rust), corps (json, form, graphql, encoder), auth ; page suivante ajoutée selon la pagination (paramètre, champ du corps, variable GraphQL, ou adresse url : complète, ou chemin absolu « /… » rendu complet par Rust sur l'adresse de base ; le corps déclaré repart avec elle), ou première page à l'adresse gardée par l'appelant (pagination.resume : lien de suite d'une lecture « delta », appelé tel quel)";

-- ----------------------------------------------------------------------------
-- fn::connect_declared_response
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_declared_response($op: object, $p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $failure = fn::connect_declared_failure($op.errors ?? { style: "http_status" }, $p.response);
    IF $failure IS NOT NONE { RETURN fn::error_result($failure.code, $language, $failure.details); };
    -- Plusieurs parties attendues : un document JSON seul n'est lu que pour son refus
    IF $op.output.format = "multipart" AND $p.response.status != 204 AND !string::starts_with(string::lowercase($p.response.headers["content-type"] ?? ""), "multipart/") {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: $p.response.status });
    };
    LET $pointer = $op.output.pointer ?? "";
    LET $found = fn::connect_declared_pointer($p.response.body, $pointer);
    -- Liste vide que le service omet de sa réponse (empty : forme JSON de protobuf, Google)
    LET $data = IF ($found IS NONE OR $found = NULL) AND $op.output.empty IS NOT NONE AND type::is_object($p.response.body) { $op.output.empty } ELSE { $found };
    IF $pointer != "" AND $data IS NONE { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: $p.response.status }); };
    LET $rendered = IF $op.output.key IS NONE { $data } ELSE { object::from_entries([[$op.output.key, $data]]) };
    -- Champs gardés à côté de la liste (keep) et en-têtes de réponse rendus (headers) : absents, omis
    LET $kept = fn::connect_declared_compact(object::extend(
        object::from_entries(array::map(object::entries($op.output.keep ?? {}), |$e| [$e[0], fn::connect_declared_pointer($p.response.body, $e[1])])),
        object::from_entries(array::map(object::entries($op.output.headers ?? {}), |$e| [$e[0], $p.response.headers[$e[1]]]))
    ));
    LET $output = IF object::is_empty($kept) { $rendered } ELSE { object::extend(IF type::is_object($rendered) { $rendered } ELSE { {} }, $kept) };
    -- Départ donné par l'appelant : la page liée à une entrée (offset, page ; requête, corps ou variable) sert de départ à la première page
    LET $first = IF $op.pagination.style IN ["offset_limit", "page_number"] OR $op.pagination.increasing = true { fn::connect_declared_given($op, $p) } ELSE { NONE };
    -- Rang de la première page de la liste (declared_start) : gardé pour compter les pages lues sous un total
    LET $declared = object::extend($op.pagination ?? {}, { declared_start: $op.pagination.start ?? 1 });
    LET $pagination = IF $op.pagination IS NONE { NONE } ELSE IF type::is_int($first) { object::extend($declared, { start: $first }) } ELSE { $declared };
    -- Curseur rendu dans un en-tête (next_header) : borné, imprimable, jamais celui de la page lue (l'appelant
    -- tournerait en rond) ; absent ou vide : fin de la liste
    LET $given = IF $pagination.next_header IS NONE { NONE } ELSE { $p.response.headers[$pagination.next_header] };
    IF $given IS NOT NONE AND $given != "" AND (!fn::validation_regex($given, "^[\\x21-\\x7E]{1,2048}$").valid OR $given = $p.page[$pagination.param]) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: $p.response.status });
    };
    -- Curseur qui doit avancer (increasing) : comparé à celui de la page demandée, ou à l'entrée de l'appelant sur
    -- la première ; une page qui porte des éléments sans avancer est incomplète, une page vide finit la liste
    LET $reached = IF $pagination.increasing = true { fn::connect_declared_text($p.page[$pagination.param ?? $pagination.field] ?? $first) } ELSE { NONE };
    LET $pagination = IF $pagination.increasing = true { object::extend($pagination, { reached: $reached }) } ELSE { $pagination };
    IF $pagination.increasing = true {
        LET $bound = fn::connect_declared_text(fn::connect_declared_pointer($p.response.body, $pagination.next));
        LET $listed = IF $pagination.items IS NONE { $data } ELSE { fn::connect_declared_pointer($p.response.body, $pagination.items) };
        IF $bound IS NOT NONE AND $bound != "" AND type::is_array($listed) AND array::len($listed) > 0 AND !fn::connect_declared_advances($bound, $reached) {
            RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: $p.response.status });
        };
    };
    LET $next = fn::connect_declared_next($pagination, $p, $data);
    -- Curseur sans sa valeur de départage (tie) : la page suivante sauterait ou répéterait des éléments
    IF $pagination.tie IS NOT NONE AND $next IS NOT NONE AND (!type::is_string($next[$pagination.tie.param]) OR $next[$pagination.tie.param] = "") {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: $p.response.status });
    };
    -- Curseur du corps égal à celui de la page lue : la suite n'avancerait plus. Page vide : fin de la liste (le
    -- curseur désigne le dernier élément déjà rendu) ; page qui porte des éléments : erreur, la liste est incomplète
    IF $pagination.style IN ["cursor_param", "page_token"] AND $next IS NOT NONE AND $next[$pagination.param] = fn::connect_declared_text($p.page[$pagination.param])
        AND ($pagination.tie IS NONE OR $next[$pagination.tie.param] = fn::connect_declared_text($p.page[$pagination.tie.param])) {
        LET $listed = IF $pagination.items IS NONE { $data } ELSE { fn::connect_declared_pointer($p.response.body, $pagination.items) };
        RETURN IF type::is_array($listed) AND array::len($listed) = 0 { fn::result_ok({ output: $output }) } ELSE { fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: $p.response.status }) };
    };
    IF $pagination.max_rank IS NOT NONE AND fn::connect_declared_beyond($pagination, $p, $data, $next) {
        RETURN fn::result_ok({ output: $output, truncated: true });
    };
    RETURN fn::result_ok(IF $next IS NONE { { output: $output } } ELSE { { output: $output, next: $next } });
} COMMENT "Opérations déclarées (accès lyxal_connect_runner, appelée par ConnectorRunner) : lit la réponse d'une opération déclarée ($op : errors, output, pagination) avec les paramètres ($p : response, input, page, language) : échec selon le style d'erreur (code de la liste fermée), sinon fn::result_ok({ output (valeur au pointeur, sous la clé déclarée ; corps entier par défaut ; pointeur sans valeur : liste vide si output.empty la déclare et que le corps est un objet, sinon CONNECT_RESPONSE_INVALID ; à côté de la clé, champs de output.keep lus dans le corps et en-têtes de output.headers, omis quand ils manquent), next (page suivante déclarée ; curseur d'un en-tête next_header mal formé ou égal à celui de la page lue : CONNECT_RESPONSE_INVALID ; curseur du corps de cursor_param ou page_token égal (valeur de départage tie comprise) à celui de la page lue, ou curseur rendu sans sa valeur de départage : même erreur, ou fin de la liste si la page est vide ; de même pour un curseur increasing qui ne dépasse pas celui de la page demandée), truncated (vrai : la suite dépasserait le rang max_rank que le service refuse, liste incomplète) }). Les propriétés de output.redact sont déjà retirées de la réponse par Rust, avant tout appel";
