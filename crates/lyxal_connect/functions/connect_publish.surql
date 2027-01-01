-- ============================================================================
-- FONCTIONS : installation d'un paquet de connecteur (à l'activation ou par publication à chaud)
-- MODULE    : lyxal_connect
-- ============================================================================
-- Un seul chemin pour l'installation d'un paquet enregistré (session système, origine du
-- paquet) et pour la publication à chaud (session de l'appelant, puis session système) :
--   1. le paquet est contrôlé en Rust (ConnectorPackage : disposition, JSON fermé, déclarations,
--      fonctions propres sur liste blanche) et son empreinte calculée ;
--   2. fn::connect_definition_publish_begin rend un jeton (60 s ; 5 minutes pour un paquet de la
--      release installé par la session système) et l'action à mener
--      (install, unchanged, keep_newer) avec la version en service ;
--   3. Rust (DefinitionInstaller) exécute, dans une seule transaction de la session système, les
--      DEFINE FUNCTION OVERWRITE des fonctions propres, les REMOVE FUNCTION des fonctions de la
--      version précédente absentes de la nouvelle, fn::connect_operations_register pour toutes
--      les opérations (connect_package.surql), puis fn::connect_definition_register (en-tête, état en
--      service écrit en dernier) ; tout refus lève une erreur et annule la transaction : les
--      fonctions et la version précédentes restent en place ;
--   4. un échec est journalisé par fn::connect_definition_publish_fail (sans le paquet).

-- ----------------------------------------------------------------------------
-- fn::connect_version_rule (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_version_rule() -> object {
    RETURN { pipeline: [
        { rule: "semantic_version", options: { allow_v_prefix: false } },
        { rule: "regex", options: { pattern: "^[0-9]{1,6}\\.[0-9]{1,6}\\.[0-9]{1,6}$" } }
    ] };
} COMMENT "Interne : règle du moteur de lyxal_core pour une version de connecteur (MAJEURE.MINEURE.CORRECTIF, sans pré-version)";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_plan (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_plan($connector: string, $version: string, $fingerprint: string) -> object {
    LET $major = <int> string::split($version, ".")[0];
    LET $current = fn::connect_definition_current($connector, $major);
    LET $same = (SELECT fingerprint, state FROM ONLY type::record("connect_definition", [$connector, $version]));
    IF $same IS NOT NONE AND $same.fingerprint != $fingerprint {
        RETURN { code: "CONNECT_DEFINITION_CHECKSUM_MISMATCH", major: $major, current: $current };
    };
    IF $current IS NONE { RETURN { action: IF $same IS NONE { "install" } ELSE { "keep_newer" }, major: $major, current: NONE }; };
    LET $order = fn::utils_compare_versions($version, $current.version);
    RETURN {
        action: IF $order = 0 { "unchanged" } ELSE IF $order < 0 OR $same IS NOT NONE { "keep_newer" } ELSE { "install" },
        major: $major,
        current: $current
    };
} COMMENT "Interne : action d'une installation ($connector, $version, $fingerprint) au regard de la version en service de la même majeure : install (aucune, ou plus ancienne), unchanged (même version, même empreinte), keep_newer (version en service plus récente) ; code CONNECT_DEFINITION_CHECKSUM_MISMATCH si la version existe avec une autre empreinte. { action, code, major, current }";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_publish_begin
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_publish_begin($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
            version: object::extend(fn::connect_version_rule(), { required: true }),
            fingerprint: { pipeline: [{ rule: "hexadecimal", options: { min_length: 64, max_length: 64, allow_prefix: false } }], required: true },
            origin: { pipeline: [{ rule: "enum", options: { allowed: ["publication", "release"], case_sensitive: true } }], default: "publication" },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = object::extend($report.value, { fingerprint: string::lowercase($report.value.fingerprint) });
    LET $caller = fn::connect_caller();
    -- Release : session système seulement ; publication : droit propre et assurance la plus haute et récente
    IF $p.origin = "release" AND !$caller.system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    IF !fn::connect_can({ action: "publish" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    IF !$caller.system {
        LET $assurance = fn::auth_assurance_check({ min_aal: "highest_available", fresh: true, language: $p.language });
        IF !$assurance.ok { RETURN $assurance; };
    };
    LET $plan = fn::connect_definition_plan($p.connector, $p.version, $p.fingerprint);
    IF $plan.code IS NOT NONE {
        RETURN fn::error_result($plan.code, $p.language, { connector: $p.connector, version: $p.version });
    };
    IF $p.origin = "publication" AND $plan.action != "install" {
        RETURN fn::error_result("CONNECT_DEFINITION_VERSION_NOT_NEWER", $p.language, { connector: $p.connector, version: $p.version, in_service: $plan.current.version });
    };
    LET $current = IF $plan.current IS NONE { NONE } ELSE { { version: $plan.current.version, fingerprint: $plan.current.fingerprint, functions: $plan.current.functions } };
    IF $plan.action != "install" {
        RETURN fn::result_ok({ token: NONE, action: $plan.action, expires_at: NONE, major: $plan.major, current: $current, actor: $caller.actor });
    };
    LET $ticket = (CREATE ONLY connect_publication CONTENT {
        connector: $p.connector,
        version: $p.version,
        fingerprint: $p.fingerprint,
        origin: $p.origin,
        actor: $caller.actor,
        -- Paquet de la release : session système seulement (contrôlé plus haut) ; un gros paquet
        -- dépasse 60 s sur une machine chargée. Une personne garde 60 s
        expires_at: time::now() + (IF $p.origin = "release" { 5m } ELSE { 60s })
    });
    IF $ticket == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_publication" }); };
    RETURN fn::result_ok({ token: <string> $ticket.id, action: "install", expires_at: $ticket.expires_at, major: $plan.major, current: $current, actor: $caller.actor });
} COMMENT "Ouvre l'installation d'une version de connecteur ({ connector, version (MAJEURE.MINEURE.CORRECTIF), fingerprint (empreinte SHA-256 du paquet, hexadécimal), origin : publication (session de l'appelant : connect.definition.publish et assurance la plus haute et récente) ou release (session système, paquet enregistré installé à l'activation) }) : { token (usage unique, lié au connecteur, à la version et à l'empreinte ; 60 s, 5 minutes pour release ; NONE sans installation), action (install, unchanged, keep_newer), expires_at, major, current ({ version, fingerprint, functions } en service) }. Une publication doit être plus récente que la version en service (CONNECT_DEFINITION_VERSION_NOT_NEWER) ; même numéro et autre empreinte : CONNECT_DEFINITION_CHECKSUM_MISMATCH";

-- ----------------------------------------------------------------------------
-- fn::connect_host_declared (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_host_declared($url: any, $hosts: object) -> bool {
    IF !type::is_string($url) { RETURN false; };
    LET $host = parse::url::host($url);
    IF $host IS NONE { RETURN false; };
    LET $name = string::lowercase($host);
    LET $exact = array::map($hosts.exact ?? [], |$h| string::lowercase($h));
    RETURN $name IN $exact OR array::any($hosts.suffixes ?? [], |$s| $name = string::lowercase($s) OR string::ends_with($name, "." + string::lowercase($s)));
} COMMENT "Interne : vrai si l'hôte d'une adresse est déclaré ({ exact, suffixes } : nom exact, ou suffixe de domaine)";

-- ----------------------------------------------------------------------------
-- fn::connect_trigger_problems (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_trigger_problems($t: object) -> array {
    LET $field = "triggers." + $t.id;
    LET $kept = $t.keep_headers ?? [];
    LET $sig = $t.signature ?? {};
    LET $content = $sig.content ?? "body";
    -- Contenus signés qui portent un horodatage : lu dans un en-tête ou dans la liste de l'en-tête
    LET $timed = $content IN ["timestamp.body", "timestamp+body", "v0:timestamp:body", "body+timestamp", "timestamp:body", "method+url+body+timestamp", "id.timestamp.body"];
    LET $has_stamp = $sig.timestamp_header IS NOT NONE OR $sig.list.timestamp IS NOT NONE;
    -- Liste « version,signature » séparée par des espaces (Svix) : horodatage dans son en-tête
    LET $versioned = $sig.list.form = "versioned";
    -- Paramètres propres au HMAC (algorithme, liste, identifiant signé, forme du secret) ;
    -- communs aux schémas signés
    LET $hmac_only = [$sig.algorithm, $sig.list, $sig.id_header, $sig.secret_encoding, $sig.secret_prefix];
    LET $signed_only = [$sig.encoding, $sig.content, $sig.timestamp_header, $sig.timestamp_unit, $sig.tolerance_seconds];
    -- Poignées de main qui portent le secret de signature (origine handshake)
    LET $learning = $t.handshake IN ["asana_hook_secret", "notion_verification_token"];
    RETURN array::flatten([
        -- HMAC paramétré : en-tête de la signature ; horodatage déclaré pour un contenu horodaté
        IF $t.verification = "hmac" AND $sig.header IS NONE { [[$field, "CONNECT_SIGNATURE_REQUIRED"]] } ELSE { [] },
        IF $t.verification IN ["hmac", "ed25519", "rsa_sha256"] AND $timed AND !$has_stamp { [[$field, "CONNECT_SIGNATURE_REQUIRED"]] } ELSE { [] },
        IF $t.verification = "hmac" AND $sig.pointer IS NOT NONE { [[$field, "CONNECT_SIGNATURE_INVALID"]] } ELSE { [] },
        IF $sig.list IS NOT NONE AND ($sig.prefix IS NOT NONE OR ($sig.timestamp_header IS NOT NONE AND !$versioned) OR ($sig.list.timestamp IS NOT NONE AND $versioned)) { [[$field, "CONNECT_SIGNATURE_INVALID"]] } ELSE { [] },
        -- Identifiant du message signé (Svix) : son en-tête, et lui seul, avec le contenu qui le porte
        IF ($content = "id.timestamp.body") != ($sig.id_header IS NOT NONE) { [[$field, "CONNECT_SIGNATURE_INVALID"]] } ELSE { [] },
        -- Secret encodé (clé du HMAC décodée de Base64) ou préfixé : saisi, jamais tiré par Lyxal
        -- ni appris d'une poignée de main ; préfixe seulement avec l'encodage
        IF ($sig.secret_encoding IS NOT NONE AND $t.secret NOT IN ["supplied", "provider"]) OR ($sig.secret_prefix IS NOT NONE AND $sig.secret_encoding IS NONE) { [[$field, "CONNECT_SIGNATURE_INVALID"]] } ELSE { [] },
        -- Signatures asymétriques (Discord, Wise) : en-tête, clé publique saisie, aucun paramètre du HMAC
        IF $t.verification IN ["ed25519", "rsa_sha256"] AND $sig.header IS NONE { [[$field, "CONNECT_SIGNATURE_REQUIRED"]] } ELSE { [] },
        IF $t.verification IN ["ed25519", "rsa_sha256"] AND (array::any($hmac_only, |$v| $v IS NOT NONE) OR $sig.pointer IS NOT NONE OR $content = "url+sorted_params") { [[$field, "CONNECT_SIGNATURE_INVALID"]] } ELSE { [] },
        IF $t.verification IN ["ed25519", "rsa_sha256"] AND $t.secret != "supplied" { [[$field, "CONNECT_SECRET_SUPPLIED_REQUIRED"]] } ELSE { [] },
        -- Jeton partagé : en-tête (préfixe permis : Bearer) ou pointeur JSON dans chaque élément
        -- reçu (clientState de Microsoft) ; aucun paramètre de signature
        IF $t.verification = "shared_token" AND ($sig.header IS NONE) = ($sig.pointer IS NONE) { [[$field, "CONNECT_SIGNATURE_REQUIRED"]] } ELSE { [] },
        IF $t.verification = "shared_token" AND (array::any(array::concat($hmac_only, $signed_only), |$v| $v IS NOT NONE) OR ($sig.prefix IS NOT NONE AND $sig.header IS NONE)) { [[$field, "CONNECT_SIGNATURE_INVALID"]] } ELSE { [] },
        IF $t.kind = "webhook_subscription" AND $t.subscription IS NONE { [[$field, "CONNECT_SUBSCRIPTION_REQUIRED"]] } ELSE { [] },
        IF $t.kind = "webhook_app" AND $t.route_by IS NONE { [[$field, "CONNECT_ROUTE_REQUIRED"]] } ELSE { [] },
        -- Secret rendu par le fournisseur : seulement à la création d'un abonnement chez lui
        IF $t.secret = "provider" AND $t.subscription IS NONE { [[$field, "CONNECT_SUBSCRIPTION_REQUIRED"]] } ELSE { [] },
        -- Secret d'une application (webhook d'application) : saisi par l'administrateur
        IF $t.kind = "webhook_app" AND $t.secret != "supplied" { [[$field, "CONNECT_SECRET_SUPPLIED_REQUIRED"]] } ELSE { [] },
        -- Secret reçu à la poignée de main : seulement avec une poignée de main qui le porte, et
        -- une telle poignée de main seulement avec cette origine ; vérifié par un HMAC
        IF ($t.secret = "handshake") != $learning { [[$field, "CONNECT_HANDSHAKE_REQUIRED"]] } ELSE { [] },
        IF $t.secret = "handshake" AND $t.verification != "hmac" { [[$field, "CONNECT_SIGNATURE_INVALID"]] } ELSE { [] },
        -- Aucun en-tête de signature, de jeton ni de session gardé dans la boîte d'arrivée
        IF array::len(array::intersect($kept, array::filter([$sig.header, "authorization", "cookie", "proxy-authorization"], |$h| $h IS NOT NONE))) > 0 { [[$field, "CONNECT_HEADER_NOT_KEPT"]] } ELSE { [] }
    ]);
} COMMENT "Interne (fn::connect_definition_check) : incohérences d'un déclencheur de webhook ($t) : en-tête de signature d'un HMAC paramétré ou d'une signature asymétrique, horodatage d'un contenu horodaté, liste de signatures (pairs : horodatage dans la liste ; versioned : dans son en-tête), identifiant signé (id_header avec le contenu id.timestamp.body seulement), secret encodé ou préfixé (saisi seulement ; préfixe avec l'encodage), paramètres propres à un schéma (CONNECT_SIGNATURE_INVALID), clé publique saisie (ed25519, rsa_sha256), en-tête ou pointeur d'un jeton partagé, cycle de vie d'un abonnement, routage d'un webhook d'application, origine du secret (provider : abonnement chez le fournisseur ; webhook d'application : saisi ; handshake : poignée de main qui le porte, sinon CONNECT_HANDSHAKE_REQUIRED), en-têtes gardés sans signature ni jeton. Liste de [champ, code]";

-- ----------------------------------------------------------------------------
-- fn::connect_poll_trigger_problems (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_poll_trigger_problems($t: object, $operations: array) -> array {
    LET $field = "triggers." + $t.id;
    LET $operation = array::find($operations, |$o| $o.id = $t.operation);
    LET $inputs = $operation.inputs ?? [];
    RETURN array::flatten([
        IF $t.operation IS NONE { [[$field, "CONNECT_POLL_OPERATION_REQUIRED"]] } ELSE { [] },
        IF $t.dedup IS NONE { [[$field, "CONNECT_POLL_DEDUP_REQUIRED"]] } ELSE { [] },
        -- Opération de liste : une lecture, qui reçoit le curseur du fournisseur en entrée cursor
        -- et la configuration du déclencheur en entrées
        IF $operation IS NOT NONE AND $operation.effect != "read" { [[$field, "CONNECT_POLL_OPERATION_NOT_READ"]] } ELSE { [] },
        IF $operation IS NOT NONE AND "cursor" NOT IN $inputs { [[$field, "CONNECT_POLL_CURSOR_INPUT_REQUIRED"]] } ELSE { [] },
        IF $operation IS NOT NONE AND array::len(array::complement(object::keys($t.config.fields ?? {}), $inputs)) > 0 { [[$field, "CONNECT_POLL_CONFIG_NOT_INPUT"]] } ELSE { [] },
        -- Rien d'un webhook : ni vérification, ni abonnement, ni poignée de main, ni routage
        IF array::any([$t.verification, $t.subscription, $t.handshake, $t.route_by, $t.signature, $t.items, $t.body_format], |$v| $v IS NOT NONE) { [[$field, "CONNECT_POLL_WEBHOOK_FIELD"]] } ELSE { [] }
    ]);
} COMMENT "Interne (fn::connect_definition_check) : incohérences d'un déclencheur polling ($t) au regard des profils des opérations ($operations : { id, effect, scopes, inputs }) : opération de liste et déduplication (key ou timestamp) déclarées, opération en lecture, entrée cursor (curseur du fournisseur) et entrées de chaque champ de la configuration du déclencheur, aucun champ propre aux webhooks. Liste de [champ, code]";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_check (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_check($params: object) -> object {
    LET $schemes = $params.schemes;
    LET $apply = $schemes.apply;
    LET $https = { pipeline: [{ rule: "http_url", options: { allow_http: false, allow_https: true } }] };
    LET $text = { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 512 } }] };
    LET $names = { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_length", options: { max_length: 50 } }, { rule: "array_unique" }, { rule: "each", options: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 256 } }] } }], default: [] };
    -- Nom d'en-tête HTTP en minuscules (lu par Rust à la réception d'un webhook)
    LET $header = { pipeline: [{ rule: "regex", options: { pattern: "^[a-z0-9][a-z0-9-]{0,63}$" } }] };
    LET $headers = { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_length", options: { max_length: 10 } }, { rule: "array_unique" }, { rule: "each", options: { pipeline: [{ rule: "regex", options: { pattern: "^[a-z0-9][a-z0-9-]{0,63}$" } }] } }], default: [] };
    LET $labels = { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: {
        name: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 128 } }], required: true },
        description: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 128 } }] }
    }, unknown_keys: "reject" } } }] };
    -- Gabarits d'adresses (décision L42) remplis d'une valeur d'exemple : forme contrôlée comme
    -- une adresse ordinaire, gabarit d'origine gardé ensuite
    LET $report = fn::validation_object_execute(fn::connect_address_shape($params.data), {
        fields: {
            id: { pipeline: [{ rule: "enum", options: { allowed: [$params.connector], case_sensitive: true } }], required: true },
            version: { pipeline: [{ rule: "enum", options: { allowed: [$params.version], case_sensitive: true } }], required: true },
            labels: object::extend($labels, { required: true }),
            categories: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_unique" }, { rule: "each", options: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }] } }], default: [] },
            stability: { pipeline: [{ rule: "enum", options: { allowed: ["beta", "stable"], case_sensitive: true } }], default: "beta" },
            maintainers: $names,
            documentation: $https,
            destination: { pipeline: [{ rule: "enum", options: { allowed: ["declared", "user_chosen", "none"], case_sensitive: true } }], default: "declared" },
            hosts: object::extend(fn::connect_hosts_rule(), { default: { exact: [], suffixes: [] } }),
            base_url: $https,
            address_labels: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 65536 } }], default: {} },
            auth: { pipeline: [
                { rule: "array_objects", options: { allow_empty_objects: false } },
                { rule: "array_length", options: { min_length: 1, max_length: 10 } },
                { rule: "each", options: { pipeline: [{ rule: "object", options: { schema: { fields: {
                    kind: { pipeline: [{ rule: "enum", options: { allowed: $schemes.auth, case_sensitive: true } }], required: true },
                    apply: { pipeline: [{ rule: "enum", options: { allowed: $apply, case_sensitive: true } }] },
                    authorize_url: $https,
                    token_url: $https,
                    revoke_url: $https,
                    default_scopes: $names,
                    -- Portées offertes à l'autorisation, exigées par aucune opération (exigences
                    -- alternatives d'une description : HubSpot), 500 au plus
                    offered_scopes: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_length", options: { max_length: 500 } }, { rule: "array_unique" }, { rule: "each", options: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 256 } }] } }] },
                    pkce: { pipeline: [{ rule: "enum", options: { allowed: ["S256", "none"], case_sensitive: true } }], default: "S256" },
                    -- Gabarit de l'en-tête du jeton (décision L47) ; appels de connexion et de
                    -- déconnexion d'un moyen session (décision L48) : leur détail (corps,
                    -- parties, pointeurs) est contrôlé par ConnectorPackage
                    token_template: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 256 } }] },
                    -- Champs de formulaire non secrets de la demande de jeton client_credentials
                    -- ou de l'échange du code, en plus de ceux de la RFC 6749 (lots CM3, F5) :
                    -- source de liste fermée (identifiant du client de l'application) ou texte
                    -- fixe du connecteur, jamais un secret ni une valeur venue d'une personne
                    token_params: { pipeline: [{ rule: "array_objects", options: { allow_empty_objects: false } }, { rule: "array_length", options: { min_length: 1, max_length: 4 } }, { rule: "each", options: { pipeline: [{ rule: "object", options: { schema: { fields: {
                        name: { pipeline: [{ rule: "regex", options: { pattern: "^[a-z][a-z0-9_]{0,63}$" } }, { rule: "forbidden_values", options: { forbidden_values: ["grant_type", "scope", "client_id", "client_secret", "assertion", "client_assertion", "client_assertion_type", "code", "code_verifier", "redirect_uri", "refresh_token", "token", "token_type_hint"], case_sensitive: true, trim_value: false } }], required: true },
                        source: { pipeline: [{ rule: "enum", options: { allowed: ["client_id"], case_sensitive: true } }] },
                        value: { pipeline: [{ rule: "regex", options: { pattern: "^(?:[A-Za-z0-9_.-]{1,64}|https://(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\\.)+[a-z](?:[a-z0-9-]{0,61}[a-z0-9])?(?:/[A-Za-z0-9._~-]+)*/?)$" } }, { rule: "max_length", options: { max_length: 256 } }] }
                    }, unknown_keys: "reject" } } }] } }] },
                    -- Signature HTTP de chaque requête, en plus du jeton (décision L50) : schéma
                    -- de la liste fermée du binaire ; composants signés fixés par le schéma
                    request_signature: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: {
                        scheme: { pipeline: [{ rule: "enum", options: { allowed: $schemes.signature, case_sensitive: true } }], required: true },
                        key_id: { pipeline: [{ rule: "enum", options: { allowed: ["app.client_id"], case_sensitive: true } }], required: true },
                        digest: { pipeline: [{ rule: "enum", options: { allowed: ["sha-256"], case_sensitive: true } }], required: true },
                        request_id_header: { pipeline: [{ rule: "regex", options: { pattern: "^[a-z0-9][a-z0-9-]{0,63}$" } }] }
                    }, unknown_keys: "reject" } } }] },
                    -- Parties saisies et en-têtes composés (clé composée, jeton de session,
                    -- en-têtes joints à un jeton, décision L49) : forme bornée ici, gabarits,
                    -- encodage et usage des parties contrôlés par ConnectorPackage
                    parts: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: false } }, { rule: "array_length", options: { min_length: 1, max_length: 4 } }, { rule: "array_unique" }, { rule: "each", options: { pipeline: [{ rule: "regex", options: { pattern: "^[a-z][a-z0-9_]{0,63}$" } }] } }] },
                    headers: { pipeline: [{ rule: "array_objects", options: { allow_empty_objects: false } }, { rule: "array_length", options: { min_length: 1, max_length: 4 } }, { rule: "each", options: { pipeline: [{ rule: "object", options: { schema: { fields: {
                        name: { pipeline: [{ rule: "regex", options: { pattern: "^[a-z0-9][a-z0-9-]{0,63}$" } }], required: true },
                        template: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 256 } }], required: true },
                        encoding: { pipeline: [{ rule: "enum", options: { allowed: ["base64"], case_sensitive: true } }] },
                        -- Hôtes déclarés auxquels l'en-tête est réservé (lot F6 ; clé composée comprise)
                        hosts: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: false } }, { rule: "array_length", options: { min_length: 1, max_length: 8 } }, { rule: "array_unique" }] },
                        -- Posé aussi sur les demandes de jeton et de révocation (moyen oauth2_code)
                        token_request: { pipeline: [{ rule: "boolean" }] }
                    }, unknown_keys: "reject" } } }] } }] },
                    -- Champs du corps où Rust pose les parties saisies (moyen body_key) : noms et
                    -- usage des parties contrôlés par ConnectorPackage
                    body_key: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: {
                        format: { pipeline: [{ rule: "enum", options: { allowed: ["form", "json"], case_sensitive: true } }], required: true },
                        fields: { pipeline: [{ rule: "is_object" }], required: true }
                    }, unknown_keys: "reject" } } }] },
                    login: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: {
                        url: object::extend($https, { required: true }),
                        method: { pipeline: [{ rule: "enum", options: { allowed: ["POST", "GET"], case_sensitive: true } }] },
                        token: { pipeline: [{ rule: "required_string", options: { min_length: 2, max_length: 256 } }], required: true },
                        ttl_seconds: { pipeline: [{ rule: "integer", options: { min_value: 60, max_value: 86400 } }], required: true }
                    }, unknown_keys: "keep" } } }] },
                    logout: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: {
                        method: { pipeline: [{ rule: "enum", options: { allowed: ["POST", "DELETE"], case_sensitive: true } }], required: true },
                        url: object::extend($https, { required: true })
                    }, unknown_keys: "reject" } } }] }
                }, unknown_keys: "keep" } } }] } }
            ], required: true },
            rate_limit: { pipeline: [{ rule: "is_object" }] },
            pagination: { pipeline: [{ rule: "is_object" }] },
            test: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: {
                operation: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true }
            }, unknown_keys: "reject" } } }] },
            whoami: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: {
                operation: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true }
            }, unknown_keys: "reject" } } }] },
            -- Services : libellés du paquet (fr, en), décision L39
            services: { pipeline: [
                { rule: "array_objects", options: { allow_empty_objects: false } },
                { rule: "array_length", options: { max_length: 64 } },
                { rule: "each", options: { pipeline: [{ rule: "object", options: { schema: { fields: {
                    id: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
                    labels: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: {
                        fr: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 200 } }], required: true },
                        en: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 200 } }], required: true }
                    }, unknown_keys: "reject" } } }], required: true }
                }, unknown_keys: "reject" } } }] } }
            ], default: [] },
            triggers: { pipeline: [
                { rule: "array_objects", options: { allow_empty_objects: false } },
                { rule: "array_length", options: { max_length: 200 } },
                { rule: "each", options: { pipeline: [{ rule: "object", options: { schema: { fields: {
                    id: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
                    kind: { pipeline: [{ rule: "enum", options: { allowed: ["webhook_app", "webhook_subscription", "webhook_manual", "polling"], case_sensitive: true } }], required: true },
                    verification: { pipeline: [{ rule: "enum", options: { allowed: $schemes.verification, case_sensitive: true } }] },
                    handshake: { pipeline: [{ rule: "enum", options: { allowed: $schemes.handshake, case_sensitive: true } }] },
                    subscription: { pipeline: [{ rule: "enum", options: { allowed: $schemes.subscription, case_sensitive: true } }] },
                    subscription_options: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 4096 } }] },
                    signature: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: {
                        header: $header,
                        prefix: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 32 } }] },
                        timestamp_header: $header,
                        pointer: $text,
                        algorithm: { pipeline: [{ rule: "enum", options: { allowed: ["sha256", "sha1"], case_sensitive: true } }] },
                        encoding: { pipeline: [{ rule: "enum", options: { allowed: ["hex", "base64"], case_sensitive: true } }] },
                        content: { pipeline: [{ rule: "enum", options: { allowed: ["body", "timestamp.body", "timestamp+body", "v0:timestamp:body", "body+timestamp", "timestamp:body", "url+body", "body+url", "method+url+body+timestamp", "url+sorted_params", "id.timestamp.body"], case_sensitive: true } }] },
                        id_header: $header,
                        secret_encoding: { pipeline: [{ rule: "enum", options: { allowed: ["base64"], case_sensitive: true } }] },
                        secret_prefix: { pipeline: [{ rule: "regex", options: { pattern: "^[A-Za-z0-9_-]{1,16}$" } }] },
                        list: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: {
                            form: { pipeline: [{ rule: "enum", options: { allowed: ["pairs", "versioned"], case_sensitive: true } }] },
                            timestamp: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 16 } }] },
                            signature: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 16 } }], required: true }
                        }, unknown_keys: "reject" } } }] },
                        timestamp_unit: { pipeline: [{ rule: "enum", options: { allowed: ["seconds", "milliseconds", "iso8601"], case_sensitive: true } }] },
                        tolerance_seconds: { pipeline: [{ rule: "integer", options: { min_value: 30, max_value: 3600 } }] }
                    }, unknown_keys: "reject" } } }] },
                    secret: { pipeline: [{ rule: "enum", options: { allowed: ["generated", "supplied", "provider", "handshake"], case_sensitive: true } }], default: "generated" },
                    scopes: $names,
                    config: { pipeline: [{ rule: "is_object" }] },
                    -- Pointeur du lot ; vide : le corps est lui-même un tableau
                    items: { pipeline: [{ rule: "max_length", options: { max_length: 256 } }] },
                    body_format: { pipeline: [{ rule: "enum", options: { allowed: ["json", "form"], case_sensitive: true } }] },
                    event_id: $text,
                    event_id_fields: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: false } }, { rule: "array_length", options: { min_length: 2, max_length: 6 } }, { rule: "array_unique" }, { rule: "each", options: { pipeline: [{ rule: "regex", options: { pattern: "^(/[^/]{1,128}){1,16}$" } }] } }] },
                    event_id_headers: $headers,
                    event_type: $text,
                    event_type_header: $header,
                    keep_headers: $headers,
                    route_by: $text,
                    operation: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }] },
                    dedup: { pipeline: [{ rule: "enum", options: { allowed: ["key", "timestamp"], case_sensitive: true } }] },
                    interval_seconds: { pipeline: [{ rule: "integer", options: { min_value: 60, max_value: 86400 } }] },
                    labels: $labels
                }, unknown_keys: "reject" } } }] } }
            ], default: [] }
        },
        unknown_keys: "reject"
    }, 400);
    IF !$report.valid { RETURN { valid: false, by_field: $report.by_field, value: NONE }; };
    LET $data = object::extend($report.value, fn::connect_declared_compact({
        base_url: $params.data.base_url,
        auth: array::map($report.value.auth, |$a, $i| object::extend($a, fn::connect_declared_compact({
            authorize_url: $params.data.auth[$i].authorize_url,
            token_url: $params.data.auth[$i].token_url,
            revoke_url: $params.data.auth[$i].revoke_url,
            login: IF $a.login IS NONE { NONE } ELSE { object::extend($a.login, { url: $params.data.auth[$i].login.url }) },
            logout: IF $a.logout IS NONE { NONE } ELSE { object::extend($a.logout, { url: $params.data.auth[$i].logout.url }) }
        })))
    }));
    LET $profiles = $params.operations ?? [];
    LET $label_sources = ["config", "app", "token"];
    LET $operations = $profiles.id;
    LET $problems = array::flatten([
        IF $data.destination = "declared" AND (array::len($data.hosts.exact) + array::len($data.hosts.suffixes) = 0 OR $data.base_url IS NONE) { [["hosts", "CONNECT_HOSTS_REQUIRED"]] } ELSE { [] },
        IF $data.base_url IS NOT NONE AND !array::all(fn::connect_address_urls($data.base_url, $data.address_labels), |$u| fn::connect_host_declared($u, $data.hosts)) { [["base_url", "CONNECT_HOST_NOT_DECLARED"]] } ELSE { [] },
        -- Étiquettes d'adresse : source connue, pointeur de la seule source token, règles du
        -- Core ; ou choix fermé d'hôtes (hosts), chaque hôte déclaré
        array::map(array::filter(object::entries($data.address_labels), |$e| IF type::is_object($e[1]) AND $e[1].hosts IS NOT NONE { !fn::connect_address_choice_valid($e[1], $data.hosts) } ELSE { !type::is_object($e[1]) OR $e[1].default IS NOT NONE OR $e[1].source NOT IN $label_sources OR (($e[1].source = "token") != type::is_string($e[1].pointer)) OR !type::is_array($e[1].pipeline) OR array::len($e[1].pipeline) = 0 }), |$e| ["address_labels." + $e[0], "CONNECT_ADDRESS_LABEL_INVALID"]),
        -- Une étiquette d'adresse n'existe que pour un connecteur à hôtes déclarés
        IF $data.destination != "declared" AND !object::is_empty($data.address_labels) { [["address_labels", "CONNECT_ADDRESS_LABEL_INVALID"]] } ELSE { [] },
        array::flatten(array::map($data.auth, |$a, $i| array::flatten([
            IF $a.kind = "oauth2_code" AND $data.destination = "declared" AND ($a.authorize_url IS NONE OR $a.token_url IS NONE) { [["auth[" + <string> $i + "]", "CONNECT_OAUTH_URLS_REQUIRED"]] } ELSE { [] },
            -- Compte de service : point de jeton déclaré (audience de l'assertion), sans adresse
            -- d'autorisation ni de révocation (aucun navigateur, aucun jeton de renouvellement)
            IF $a.kind = "oauth2_jwt_bearer" AND $data.destination = "declared" AND $a.token_url IS NONE { [["auth[" + <string> $i + "]", "CONNECT_OAUTH_URLS_REQUIRED"]] } ELSE { [] },
            IF $a.kind = "oauth2_jwt_bearer" AND ($a.authorize_url IS NOT NONE OR $a.revoke_url IS NOT NONE) { [["auth[" + <string> $i + "]", "CONNECT_OAUTH_URLS_FORBIDDEN"]] } ELSE { [] },
            -- Connecteur à adresse choisie : adresses OAuth saisies dans l'application propre de
            -- chaque connexion, jamais déclarées par le paquet
            IF $data.destination = "user_chosen" AND string::starts_with($a.kind, "oauth2_") AND array::any([$a.authorize_url, $a.token_url, $a.revoke_url, $a.default_scopes[0], $a.offered_scopes[0]], |$u| $u IS NOT NONE) { [["auth[" + <string> $i + "]", "CONNECT_OAUTH_URLS_FORBIDDEN"]] } ELSE { [] },
            IF $data.destination = "user_chosen" AND $a.kind = "oauth2_jwt_bearer" { [["auth[" + <string> $i + "]", "CONNECT_AUTH_MODE_UNSUPPORTED"]] } ELSE { [] },
            -- Application GitHub (PR A7) : point de jeton d'installation déclaré (gabarit à
            -- étiquette d'adresse), sans autorisation, révocation ni portée ; jamais à adresse choisie
            IF $a.kind = "github_app_installation" AND $data.destination = "declared" AND $a.token_url IS NONE { [["auth[" + <string> $i + "]", "CONNECT_OAUTH_URLS_REQUIRED"]] } ELSE { [] },
            IF $a.kind = "github_app_installation" AND array::any([$a.authorize_url, $a.revoke_url, $a.default_scopes[0], $a.offered_scopes[0]], |$u| $u IS NOT NONE) { [["auth[" + <string> $i + "]", "CONNECT_OAUTH_URLS_FORBIDDEN"]] } ELSE { [] },
            IF $a.kind = "github_app_installation" AND $data.destination != "declared" { [["auth[" + <string> $i + "]", "CONNECT_AUTH_MODE_UNSUPPORTED"]] } ELSE { [] },
            -- Clé composée, champs du corps et signature AWS : aucun point OAuth
            IF $a.kind IN ["composite_key", "body_key", "aws_sigv4"] AND array::any([$a.authorize_url, $a.token_url, $a.revoke_url, $a.default_scopes[0], $a.offered_scopes[0]], |$u| $u IS NOT NONE) { [["auth[" + <string> $i + "]", "CONNECT_OAUTH_URLS_FORBIDDEN"]] } ELSE { [] },
            -- Jeton de session (décision L48) : appel de connexion déclaré, à hôtes déclarés
            -- seulement, sans point OAuth ni portée ; login et logout réservés à ce moyen
            IF $a.kind = "session" AND $a.login IS NONE { [["auth[" + <string> $i + "]", "CONNECT_OAUTH_URLS_REQUIRED"]] } ELSE { [] },
            IF $a.kind = "session" AND array::any([$a.authorize_url, $a.token_url, $a.revoke_url, $a.default_scopes[0], $a.offered_scopes[0]], |$u| $u IS NOT NONE) { [["auth[" + <string> $i + "]", "CONNECT_OAUTH_URLS_FORBIDDEN"]] } ELSE { [] },
            IF ($a.kind = "session" AND $data.destination != "declared") OR ($a.kind != "session" AND ($a.login IS NOT NONE OR $a.logout IS NOT NONE)) { [["auth[" + <string> $i + "]", "CONNECT_AUTH_MODE_UNSUPPORTED"]] } ELSE { [] },
            -- En-têtes secrets joints à un jeton (décision L49) : parts et headers réservés à la
            -- clé composée (parts : aussi aux champs du corps), au jeton de session et aux jetons OAuth 2.0 (code, client_credentials,
            -- compte de service : lot F6) ; joints à un jeton OAuth, à hôtes déclarés seulement
            -- (jamais le connecteur à adresse choisie), chaque hôte réservé étant déclaré
            IF ($a.kind NOT IN ["composite_key", "body_key", "session", "oauth2_client_credentials", "oauth2_code", "oauth2_jwt_bearer"] AND $a.parts IS NOT NONE) OR ($a.kind NOT IN ["composite_key", "session", "oauth2_client_credentials", "oauth2_code", "oauth2_jwt_bearer"] AND $a.headers IS NOT NONE) OR ($a.kind = "body_key") != ($a.body_key IS NOT NONE) { [["auth[" + <string> $i + "]", "CONNECT_AUTH_MODE_UNSUPPORTED"]] } ELSE { [] },
            IF $a.kind NOT IN ["composite_key", "body_key"] AND ($a.parts IS NOT NONE OR $a.headers IS NOT NONE) AND $data.destination != "declared" { [["auth[" + <string> $i + "]", "CONNECT_AUTH_MODE_UNSUPPORTED"]] } ELSE { [] },
            IF !array::all(array::flatten(array::map($a.headers ?? [], |$h| $h.hosts ?? [])), |$h| fn::connect_host_declared("https://" + $h, $data.hosts)) { [["auth[" + <string> $i + "].headers", "CONNECT_HOST_NOT_DECLARED"]] } ELSE { [] },
            -- En-tête posé aussi sur les demandes de jeton et de révocation : parcours OAuth seulement
            IF $a.kind != "oauth2_code" AND array::any($a.headers ?? [], |$h| $h.token_request IS NOT NONE) { [["auth[" + <string> $i + "].headers", "CONNECT_AUTH_MODE_UNSUPPORTED"]] } ELSE { [] },
            -- Champs supplémentaires de la demande de jeton (lots CM3, F5) : connexion
            -- d'application ou parcours OAuth, à hôtes déclarés seulement, noms distincts,
            -- source ou texte fixe
            IF $a.token_params IS NOT NONE AND ($a.kind NOT IN ["oauth2_client_credentials", "oauth2_code"] OR array::any($a.token_params, |$f| ($f.source IS NONE) = ($f.value IS NONE)) OR $data.destination != "declared" OR array::len(array::distinct($a.token_params.name)) != array::len($a.token_params)) { [["auth[" + <string> $i + "]", "CONNECT_AUTH_MODE_UNSUPPORTED"]] } ELSE { [] },
            -- Signature des requêtes (décision L50) : clé rangée avec l'application, donc moyens
            -- OAuth d'une application seulement, à hôtes déclarés (jamais l'adresse choisie)
            IF $a.request_signature IS NOT NONE AND ($a.kind NOT IN ["oauth2_code", "oauth2_client_credentials"] OR $data.destination != "declared") { [["auth[" + <string> $i + "]", "CONNECT_AUTH_MODE_UNSUPPORTED"]] } ELSE { [] },
            array::map(array::filter([$a.authorize_url, $a.token_url, $a.revoke_url, $a.login.url, $a.logout.url], |$u| $u IS NOT NONE AND $data.destination = "declared" AND !array::all(fn::connect_address_urls($u, $data.address_labels), |$url| fn::connect_host_declared($url, $data.hosts))), |$u| ["auth[" + <string> $i + "]", "CONNECT_HOST_NOT_DECLARED"]),
            -- Essai et « qui suis-je » propres au moyen : opérations existantes
            array::map(array::filter([$a.test.operation, $a.whoami.operation], |$o| $o IS NOT NONE AND $o NOT IN $operations), |$o| ["auth[" + <string> $i + "]", "CONNECT_OPERATION_NOT_FOUND"]),
            IF $a.header_config IS NOT NONE AND ($a.kind != "api_key_header" OR $data.destination != "user_chosen") { [["auth[" + <string> $i + "]", "CONNECT_AUTH_MODE_UNSUPPORTED"]] } ELSE { [] }
        ]))),
        IF array::len(array::distinct($operations)) != array::len($operations) { [["operations", "CONNECT_DUPLICATE_ID"]] } ELSE { [] },
        IF array::len(array::distinct($data.triggers.id)) != array::len($data.triggers.id) { [["triggers", "CONNECT_DUPLICATE_ID"]] } ELSE { [] },
        IF array::len(array::distinct($data.services.id)) != array::len($data.services.id) { [["services", "CONNECT_DUPLICATE_ID"]] } ELSE { [] },
        IF $data.test IS NOT NONE AND $data.test.operation NOT IN $operations { [["test.operation", "CONNECT_OPERATION_NOT_FOUND"]] } ELSE { [] },
        IF $data.whoami IS NOT NONE AND $data.whoami.operation NOT IN $operations { [["whoami.operation", "CONNECT_OPERATION_NOT_FOUND"]] } ELSE { [] },
        array::map(array::filter($data.triggers, |$t| $t.operation IS NOT NONE AND $t.operation NOT IN $operations), |$t| ["triggers." + $t.id, "CONNECT_OPERATION_NOT_FOUND"]),
        array::map(array::filter($data.triggers, |$t| $t.kind != "polling" AND $t.verification IS NONE), |$t| ["triggers." + $t.id, "CONNECT_VERIFICATION_REQUIRED"]),
        -- Connecteur de réception seule (webhook générique) : rien à appeler, aucun secret de connexion
        IF $data.destination = "none" AND (array::len($operations) > 0 OR $data.base_url IS NOT NONE OR array::len($data.hosts.exact) + array::len($data.hosts.suffixes) > 0 OR array::any($data.auth, |$a| $a.kind != "none")) { [["destination", "CONNECT_DESTINATION_NONE_INVALID"]] } ELSE { [] },
        array::flatten(array::map($data.triggers, |$t| fn::connect_trigger_problems($t))),
        array::flatten(array::map(array::filter($data.triggers, |$t| $t.kind = "polling"), |$t| fn::connect_poll_trigger_problems($t, $profiles)))
    ]);
    IF array::len($problems) > 0 {
        LET $keys = array::distinct(array::map($problems, |$e| $e[0]));
        RETURN { valid: false, by_field: object::from_entries(array::map($keys, |$k| [$k, array::distinct(array::map(array::filter($problems, |$e| $e[0] = $k), |$e| $e[1]))])), value: NONE };
    };
    -- Schémas de configuration des déclencheurs : un schéma invalide est refusé par lyxal_core
    -- (CORE_INVALID_ARGUMENT, transaction annulée) ; ceux des opérations le sont par
    -- fn::connect_operations_register
    FOR $trigger IN $data.triggers { fn::connect_input_check({}, $trigger.config ?? { fields: {}, unknown_keys: "reject" }); };
    -- Règles des étiquettes d'adresse : même contrôle par le Core
    IF !object::is_empty($data.address_labels) {
        fn::connect_input_check({}, { fields: object::from_entries(array::map(object::entries($data.address_labels), |$e| [$e[0], { pipeline: (fn::connect_address_rule($e[1])).pipeline }])), unknown_keys: "keep" });
    };
    RETURN { valid: true, by_field: {}, value: $data };
} COMMENT "Interne (fn::connect_definition_register) : contrôle l'en-tête d'un paquet ({ data (connector.json), connector, version, major, operations (profils { id, effect, scopes, inputs }), schemes }) contre le format (moteur de lyxal_core), puis la cohérence : hôtes déclarés (adresse de base, adresses OAuth), identifiants uniques (opérations, services, déclencheurs), opérations d'essai et « qui suis-je » (whoami) existantes, schéma de vérification de chaque webhook, opération de liste, déduplication et entrées de chaque déclencheur polling, point de jeton d'une application GitHub (déclaré, sans autorisation ni révocation ni portée, jamais à adresse choisie), aucun point OAuth pour une clé composée ou une signature AWS (parties, en-têtes, service et région contrôlés par ConnectorPackage en Rust), gabarit de l'en-tête du jeton (token_template : texte borné), signature des requêtes d'un moyen OAuth d'application à hôtes déclarés (request_signature { scheme (liste fermée schemes.signature), key_id : app.client_id, digest : sha-256, request_id_header } ; autre moyen ou adresse choisie : CONNECT_AUTH_MODE_UNSUPPORTED), parties saisies et en-têtes composés (parts : 1 à 4 noms ; headers : 1 à 4 { name, template, encoding : base64, hosts : hôtes déclarés auxquels l'en-tête est réservé, token_request : posé aussi sur les demandes de jeton et de révocation, oauth2_code seulement } ; réservés à la clé composée, au jeton de session et à client_credentials, CONNECT_AUTH_MODE_UNSUPPORTED sinon ; joints à un jeton client_credentials, à hôtes déclarés seulement ; gabarits et usage des parties contrôlés par ConnectorPackage en Rust), jeton de session (login exigé : adresse HTTPS d'un hôte déclaré, pointeur du jeton, ttl_seconds de 60 à 86 400 ; logout : POST ou DELETE ; à hôtes déclarés seulement, sans point OAuth ni portée ; login et logout refusés aux autres moyens ; corps, parties et pointeurs contrôlés par ConnectorPackage en Rust), schémas spéciaux connus du binaire (schemes : moyens auth et façons de les appliquer apply). Les opérations sont contrôlées par fn::connect_operations_register, une fois pour le paquet. { valid, by_field, value (en-tête normalisé) }";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_register
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_register($params: object) {
    LET $names = { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_unique" }] };
    LET $report = fn::validation_object_execute($params, {
        fields: {
            token: { pipeline: [{ rule: "record", options: { expected_table: "connect_publication" } }], required: true },
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
            version: object::extend(fn::connect_version_rule(), { required: true }),
            fingerprint: { pipeline: [{ rule: "hexadecimal", options: { min_length: 64, max_length: 64, allow_prefix: false } }], required: true },
            -- Liasse gardée telle quelle (son empreinte est celle du paquet) : type et taille seulement
            bundle: { pipeline: [{ rule: "max_length", options: { max_length: 33554432 } }], required: true },
            functions: object::extend($names, { required: true }),
            data: { pipeline: [{ rule: "is_object" }], required: true },
            operations: { pipeline: [{ rule: "array_objects", options: { allow_empty_objects: false } }, { rule: "array_length", options: { max_length: 3000 } }], default: [] },
            schemes: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: {
                auth: object::extend($names, { required: true }),
                apply: object::extend($names, { required: true }),
                verification: object::extend($names, { required: true }),
                handshake: object::extend($names, { required: true }),
                encoder: object::extend($names, { required: true }),
                subscription: object::extend($names, { required: true }),
                signature: object::extend($names, { required: true })
            }, unknown_keys: "reject" } } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 40);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $ticket = fn::connect_publication_ticket($p.token, $p.connector, $p.version, $p.fingerprint);
    IF $ticket.code IS NOT NONE { RETURN fn::error_result($ticket.code, $p.language, { connector: $p.connector, version: $p.version }); };
    -- Même contrôle qu'à l'ouverture : une autre installation a pu passer entre-temps
    LET $plan = fn::connect_definition_plan($p.connector, $p.version, $ticket.fingerprint);
    IF $plan.code IS NOT NONE { RETURN fn::error_result($plan.code, $p.language, { connector: $p.connector, version: $p.version }); };
    IF $plan.action != "install" {
        RETURN fn::error_result("CONNECT_DEFINITION_VERSION_NOT_NEWER", $p.language, { connector: $p.connector, version: $p.version, in_service: $plan.current.version });
    };
    LET $checked = fn::connect_definition_check({ data: $p.data, connector: $p.connector, version: $p.version, major: $plan.major, operations: $p.operations, schemes: $p.schemes });
    IF !$checked.valid {
        RETURN fn::error_result("CONNECT_DEFINITION_INVALID", $p.language, { connector: $p.connector, version: $p.version, fields: $checked.by_field });
    };
    -- Chaque opération déclarée a été enregistrée dans la même transaction
    LET $declared = array::sort($p.operations.id);
    LET $connector = $p.connector;
    LET $version = $p.version;
    LET $registered = array::sort((SELECT VALUE operation FROM connect_operation:[$connector, $version, NONE]..[$connector, $version, ..] WHERE installed_at IS NOT NONE));
    IF $registered != $declared {
        RETURN fn::error_result("CONNECT_DEFINITION_INVALID", $p.language, { connector: $p.connector, version: $p.version, fields: { operations: ["CONNECT_OPERATION_NOT_FOUND"] } });
    };
    -- Fermeture sur une variable courte (une fermeture recopie son contexte à chaque appel)
    LET $per_service = $p.operations.service;
    LET $services = array::map($checked.value.services, |$s| object::extend($s, { operations: array::len($per_service[WHERE $this = $s.id]) }));
    -- Texte de la recherche plein texte : libellés traduits par lyxal_i18n (fr et en réunis) et services
    LET $search = fn::connect_definition_search($p.connector, $checked.value);
    IF $plan.current IS NOT NONE {
        LET $previous = (UPDATE ONLY $plan.current.id SET state = "superseded", service_key = NONE, superseded_at = time::now() RETURN AFTER);
        IF $previous == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_definition" }); };
    };
    LET $row = (CREATE ONLY type::record("connect_definition", [$p.connector, $p.version]) CONTENT {
        connector: $p.connector,
        version: $p.version,
        major: $plan.major,
        fingerprint: $ticket.fingerprint,
        bundle: $p.bundle,
        functions: array::sort($p.functions),
        data: $checked.value,
        services: $services,
        operation_count: array::len($p.operations),
        scopes: array::distinct(array::flatten($p.operations.scopes)),
        origin: $ticket.origin,
        author: $ticket.actor,
        state: "in_service",
        service_key: $p.connector + "@" + <string> $plan.major,
        search: $search
    });
    IF $row == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_definition" }); };
    LET $consumed = (UPDATE ONLY $ticket.id SET consumed_at = time::now() RETURN AFTER);
    IF $consumed == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_publication" }); };
    RETURN fn::result_ok({
        connector: $p.connector,
        version: $p.version,
        major: $plan.major,
        fingerprint: $ticket.fingerprint,
        origin: $ticket.origin,
        operations: array::len($p.operations),
        previous_version: $plan.current.version
    });
} COMMENT "Session système (DefinitionInstaller, en dernier dans la transaction d'installation) : enregistre une version de connecteur ({ token, connector, version, fingerprint (du paquet), bundle (liasse du paquet), functions (fonctions propres relevées par le contrôle du paquet), data (en-tête connector.json), operations (profils { id, service, effect, scopes, inputs } de chaque opération), schemes (schémas spéciaux connus du binaire : auth, apply, verification, handshake, encoder, subscription, signature) }) : jeton valide et conforme, version plus récente que celle en service, en-tête conforme au format (CONNECT_DEFINITION_INVALID), opérations enregistrées dans la même transaction par fn::connect_operations_register ; services et nombre d'opérations, portées connues, texte de recherche (libellés traduits en fr et en, services) ; l'ancienne version passe en superseded, la nouvelle en service ; journal et événement connect.definition.published. { connector, version, major, fingerprint, origin, operations, previous_version }";

-- ----------------------------------------------------------------------------
-- fn::connect_publication_ticket (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_publication_ticket($token: any, $connector: string, $version: string, $fingerprint: string) -> object {
    LET $ticket = (SELECT * FROM ONLY $token);
    IF $ticket == NONE OR $ticket.consumed_at IS NOT NONE OR $ticket.expires_at <= time::now() {
        RETURN { code: "CONNECT_DEFINITION_PUBLISH_EXPIRED" };
    };
    IF $ticket.connector != $connector OR $ticket.version != $version OR $ticket.fingerprint != string::lowercase($fingerprint) {
        RETURN { code: "CONNECT_DEFINITION_FINGERPRINT_MISMATCH" };
    };
    RETURN $ticket;
} COMMENT "Interne (fn::connect_definition_register, fn::connect_operations_register) : jeton de publication ($token) valide (ni consommé ni échu) et conforme au connecteur, à la version et à l'empreinte annoncés : le jeton, ou { code } (CONNECT_DEFINITION_PUBLISH_EXPIRED, CONNECT_DEFINITION_FINGERPRINT_MISMATCH)";

-- ----------------------------------------------------------------------------
-- fn::connect_definition_publish_fail
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_publish_fail($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            token: { pipeline: [{ rule: "record", options: { expected_table: "connect_publication" } }] },
            connector: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 64 } }], required: true },
            version: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 32 } }] },
            fingerprint: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 64 } }] },
            code: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 128 } }], required: true },
            rule: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 64 } }] },
            file: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 256 } }] },
            line: { pipeline: [{ rule: "integer", options: { min_value: 1 } }] },
            actor: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 128 } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 30);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $ticket = IF $p.token IS NONE { NONE } ELSE { (SELECT * FROM ONLY $p.token) };
    IF $ticket IS NOT NONE AND $ticket.consumed_at IS NONE {
        UPDATE $ticket.id SET consumed_at = time::now();
    };
    LET $entry = fn::connect_audit_write({
        tenant: NONE,
        action: "definition.publish",
        outcome: "failure",
        actor: $ticket.actor ?? $p.actor ?? "system",
        target: $p.connector + "@" + ($p.version ?? "?"),
        details: { code: $p.code, rule: $p.rule, file: $p.file, line: $p.line, fingerprint: $p.fingerprint, origin: $ticket.origin }
    });
    RETURN fn::result_ok({ recorded: true, seq: $entry.seq });
} COMMENT "Session système : journalise une installation ou publication refusée ou interrompue ({ token, connector, version, fingerprint, code, rule, file et line (règle du contrôle du paquet, fichier et ligne), actor (auteur, sans jeton) }) ; le jeton est consommé ; jamais le contenu du paquet. { recorded, seq }";

-- ----------------------------------------------------------------------------
-- fn::connect_publication_write_allowed (interne, garde de la table)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_publication_write_allowed($new_row: object) -> bool {
    RETURN $new_row.origin = "publication" AND $new_row.actor = fn::connect_caller().actor
        AND $new_row.consumed_at IS NONE AND $new_row.expires_at <= time::now() + 60s
        AND fn::auth_assurance_check({ min_aal: "highest_available", fresh: true }).ok;
} COMMENT "Interne (garde de connect_publication, création hors session système) : vrai si le jeton est une publication de l'appelant, neuve (60 s au plus, non consommée), ouverte avec l'assurance exigée par fn::connect_definition_publish_begin (la plus haute disponible et récente)";
