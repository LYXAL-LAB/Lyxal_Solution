-- ============================================================================
-- FONCTIONS : gabarits d'adresses (décision L42, plan §4.9)
-- MODULE    : lyxal_connect
-- ============================================================================
-- Une adresse de base, d'autorisation, de jeton, de révocation, de connexion ou de déconnexion
-- (moyen session) d'un connecteur peut porter des
-- étiquettes nommées {nom} (https://{shop}.myshopify.com/admin,
-- https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token). L'en-tête déclare chaque
-- étiquette (address_labels) : sa source (config : saisie à la connexion ; app : réglage de
-- l'application OAuth ; token : réponse du point de jeton, avec son pointeur) et ses règles au
-- format de lyxal_core. Les valeurs sont vérifiées ici par le moteur du Core, à la création d'une
-- connexion, au début d'une autorisation et à son retour ; elles sont gardées dans
-- connect_connection.address (config et token ; les valeurs app restent dans l'application) et
-- remises à Rust avec chaque contexte d'appel (address) : Rust remplace les étiquettes, puis
-- contrôle la forme de chaque valeur et l'hôte obtenu (src/address.rs). Jamais de secret.

-- ----------------------------------------------------------------------------
-- fn::connect_address_sample (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_address_sample($url: any) -> any {
    IF !type::is_string($url) { RETURN $url; };
    RETURN string::replace($url, <regex> "\\{[a-z0-9_]+\\}", "x");
} COMMENT "Interne : adresse d'un gabarit dont chaque étiquette {nom} est remplacée par x, pour contrôler sa forme (HTTPS, hôte déclaré) par le Core ; une valeur qui n'est pas un texte est rendue telle quelle";

-- ----------------------------------------------------------------------------
-- fn::connect_address_shape (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_address_shape($data: object) -> object {
    RETURN object::extend($data, fn::connect_declared_compact({
        base_url: fn::connect_address_sample($data.base_url),
        auth: IF type::is_array($data.auth) {
            array::map($data.auth, |$a| IF type::is_object($a) {
                object::extend($a, fn::connect_declared_compact({
                    authorize_url: fn::connect_address_sample($a.authorize_url),
                    token_url: fn::connect_address_sample($a.token_url),
                    revoke_url: fn::connect_address_sample($a.revoke_url),
                    login: IF type::is_object($a.login) { object::extend($a.login, { url: fn::connect_address_sample($a.login.url) }) } ELSE { $a.login },
                    logout: IF type::is_object($a.logout) { object::extend($a.logout, { url: fn::connect_address_sample($a.logout.url) }) } ELSE { $a.logout }
                }))
            } ELSE { $a })
        } ELSE { $data.auth }
    }));
} COMMENT "Interne (fn::connect_definition_check) : en-tête ($data) dont les gabarits d'adresses (base_url, authorize_url, token_url, revoke_url, login.url et logout.url de chaque moyen) sont remplis d'une valeur d'exemple : leur forme est ensuite contrôlée par le Core comme une adresse ordinaire";

-- ----------------------------------------------------------------------------
-- fn::connect_address_needed (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_address_needed($data: object, $mode: any) -> array {
    -- Région d'une signature AWS (aws_sigv4) : littérale ou étiquette
    LET $urls = array::filter([$data.base_url, $mode.authorize_url, $mode.token_url, $mode.revoke_url, $mode.region, $mode.login.url, $mode.logout.url], |$u| type::is_string($u));
    RETURN array::filter(object::keys($data.address_labels ?? {}), |$name| array::any($urls, |$u| string::contains($u, "{" + $name + "}")));
} COMMENT "Interne : étiquettes d'adresse dont une connexion a besoin avec le moyen d'authentification $mode : celles de l'adresse de base, des adresses d'autorisation, de jeton et de révocation, de la région AWS (region) et des adresses de connexion et de déconnexion (login.url, logout.url d'un moyen session) de ce moyen (une étiquette d'un autre moyen n'est pas demandée)";

-- ----------------------------------------------------------------------------
-- fn::connect_address_check (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_address_check($data: object, $needed: array, $source: string, $values: any) -> object {
    LET $labels = $data.address_labels ?? {};
    LET $names = array::filter($needed, |$name| $labels[$name].source = $source);
    IF array::len($names) = 0 { RETURN { valid: true, value: {}, by_field: {}, missing: false }; };
    LET $given = IF type::is_object($values) { $values } ELSE { {} };
    LET $report = fn::validation_object_execute($given, {
        fields: object::from_entries(array::map($names, |$name| [$name, { pipeline: $labels[$name].pipeline, required: true }])),
        unknown_keys: "strip"
    }, 20);
    RETURN {
        valid: $report.valid,
        value: IF $report.valid { $report.value } ELSE { NONE },
        by_field: $report.by_field,
        missing: array::any($names, |$name| $given[$name] IS NONE)
    };
} COMMENT "Interne : vérifie par le moteur de lyxal_core les valeurs ($values) des étiquettes d'adresse de la source $source (config, app, token) parmi celles dont la connexion a besoin ($needed), avec les règles déclarées par l'en-tête ($data.address_labels) ; toutes obligatoires. { valid, value (valeurs vérifiées, sans autre clé), by_field, missing (une valeur absente) }";

-- ----------------------------------------------------------------------------
-- fn::connect_address_prepare (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_address_prepare($data: object, $mode: any, $config: any, $app_settings: any, $language: string) -> object {
    LET $needed = fn::connect_address_needed($data, $mode);
    LET $from_config = fn::connect_address_check($data, $needed, "config", $config);
    IF !$from_config.valid { RETURN { error: fn::error_result("CONNECT_ADDRESS_LABEL_INVALID", $language, { fields: $from_config.by_field }) }; };
    LET $from_app = fn::connect_address_check($data, $needed, "app", $app_settings);
    IF !$from_app.valid {
        RETURN { error: fn::error_result(IF $from_app.missing { "CONNECT_TENANT_REQUIRED" } ELSE { "CONNECT_ADDRESS_LABEL_INVALID" }, $language, { fields: $from_app.by_field }) };
    };
    -- Une étiquette token n'est rendue que par le point de jeton d'une autorisation OAuth
    LET $from_token = array::filter($needed, |$name| $data.address_labels[$name].source = "token");
    IF array::len($from_token) > 0 AND $mode.kind != "oauth2_code" {
        RETURN { error: fn::error_result("CONNECT_ADDRESS_LABEL_INVALID", $language, { fields: object::from_entries(array::map($from_token, |$name| [$name, ["CORE_VALIDATION_REQUIRED"]])) }) };
    };
    LET $given = IF type::is_object($config) { $config } ELSE { {} };
    RETURN {
        address: $from_config.value,
        config: object::remove($given, object::keys($data.address_labels ?? {})),
        token: $from_token
    };
} COMMENT "Interne : étiquettes d'adresse d'une connexion à créer avec le moyen $mode : valeurs config vérifiées par le Core et retirées de la configuration (gardées à part dans address, jamais modifiables ensuite), valeurs app vérifiées dans les réglages de l'application (absentes : CONNECT_TENANT_REQUIRED), étiquettes token permises au seul moyen oauth2_code. { address, config, token (noms des étiquettes token attendues au retour) } ou { error } (CONNECT_ADDRESS_LABEL_INVALID avec fields)";

-- ----------------------------------------------------------------------------
-- fn::connect_address_values (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_address_values($data: object, $address: any, $app_settings: any) -> object {
    LET $labels = $data.address_labels ?? {};
    LET $settings = IF type::is_object($app_settings) { $app_settings } ELSE { {} };
    LET $from_app = object::from_entries(array::filter(
        array::map(array::filter(object::keys($labels), |$name| $labels[$name].source = "app"), |$name| [$name, $settings[$name]]),
        |$e| type::is_string($e[1])
    ));
    RETURN object::extend($from_app, IF type::is_object($address) { $address } ELSE { {} });
} COMMENT "Interne : valeurs des étiquettes d'adresse remises à Rust avec un contexte d'appel : celles de la source app lues dans les réglages de l'application ($app_settings), puis celles gardées avec la connexion ($address : config et token). Rust remplace les étiquettes et contrôle l'hôte obtenu (src/address.rs)";
