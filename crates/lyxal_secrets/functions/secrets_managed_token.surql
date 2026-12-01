-- ============================================================================
-- FONCTIONS : sorte managed_token (jeton écrit et renouvelé par un module de l'hôte)
-- MODULE    : lyxal_secrets
-- ============================================================================
-- Un managed_token est créé par la session système, pour un seul consommateur (le module qui
-- renouvelle le jeton, ex. lyxal_connect), en visibilité restricted, sans période de rotation.
-- Il garde 2 versions (current et previous). Les écritures de versions et les lectures du
-- consommateur par la session système ne laissent ni entrée de journal ni événement chacune :
-- elles sont comptées sur la fiche, et la maintenance écrit une entrée token.activity par jour
-- d'activité. La première version, la création, la suppression et tout refus restent journalisés.

-- ----------------------------------------------------------------------------
-- fn::secrets_versions_kept (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::secrets_versions_kept($secret: object) -> int {
    IF $secret.kind = "managed_token" { RETURN 2; };
    RETURN fn::secrets_settings_effective({ tenant: $secret.tenant }).max_versions;
} COMMENT "Interne : nombre de versions conservées d'un secret ($secret : { kind, tenant }) : 2 pour un managed_token, sinon le réglage max_versions de sa portée";

-- ----------------------------------------------------------------------------
-- fn::secrets_managed_token_quiet (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::secrets_managed_token_quiet($kind: string) -> bool {
    RETURN $kind = "managed_token" AND fn::secrets_caller().system;
} COMMENT "Interne : vrai si l'opération courante porte sur un managed_token par la session système (écriture ou lecture du consommateur, sans entrée de journal par opération)";

-- ----------------------------------------------------------------------------
-- fn::secrets_managed_token_refusal (interne, gardes et fonctions)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::secrets_managed_token_refusal($before: option<object>, $after: object) -> option<string> {
    LET $system = fn::secrets_caller().system;
    -- La sorte managed_token ne se prend ni ne se quitte après la création
    IF $before IS NOT NONE AND $before.kind != $after.kind AND ($before.kind = "managed_token" OR $after.kind = "managed_token") {
        RETURN "SECRETS_KIND_RESERVED";
    };
    -- Compteurs d'activité : posés par la session système ; le worker les remet seulement à zéro
    -- (résumé journalier) ; une fiche neuve les a à zéro
    LET $counters = ["token_writes", "token_reads", "token_activity_from", "last_token_write_at", "last_token_read_at"];
    IF !$system AND array::any($counters, |$f| ($before[$f] ?? NONE) != $after[$f]) {
        LET $reset = $after.token_writes = 0 AND $after.token_reads = 0 AND $after.token_activity_from IS NONE
            AND ($before.last_token_write_at ?? NONE) = $after.last_token_write_at AND ($before.last_token_read_at ?? NONE) = $after.last_token_read_at;
        LET $fresh = $before IS NONE AND ($after.token_writes ?? 0) = 0 AND ($after.token_reads ?? 0) = 0
            AND $after.token_activity_from IS NONE AND $after.last_token_write_at IS NONE AND $after.last_token_read_at IS NONE;
        IF !$fresh AND !($reset AND $before IS NOT NONE AND fn::secrets_can({ action: "worker", tenant: $after.tenant })) {
            RETURN "SECRETS_PERMISSION_DENIED";
        };
    };
    IF $after.kind != "managed_token" { RETURN NONE; };
    IF $before IS NONE AND !$system { RETURN "SECRETS_KIND_RESERVED"; };
    IF array::len($after.consumers) != 1 OR $after.visibility != "restricted" OR $after.rotation_period IS NOT NONE {
        RETURN "SECRETS_KIND_RESERVED";
    };
    -- Consommateur et visibilité figés hors session système
    IF $before IS NOT NONE AND !$system AND $before.consumers != $after.consumers { RETURN "SECRETS_KIND_RESERVED"; };
    RETURN NONE;
} COMMENT "Interne : refus propre à la sorte managed_token ($before : fiche d'avant, NONE à la création ; $after) : sorte figée après la création (ni vers managed_token, ni depuis) ; création par la session système seulement, un seul consommateur, visibilité restricted, sans période de rotation ; consommateur figé hors session système ; compteurs d'activité (token_*) écrits par la session système seulement, quelle que soit la sorte (le worker les remet à zéro). NONE ou code d'erreur";

-- ----------------------------------------------------------------------------
-- fn::secrets_managed_token_read
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::secrets_managed_token_read($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        secret: { checks: [|$v: any| fn::validation_record($v, "secrets_secret")] },
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")] },
        path: { checks: [|$v: any| fn::validation_lyxal_storage_path($v, NONE, true, 256)] },
        consumer: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid OR ($params.secret IS NONE AND $params.path IS NONE) {
        RETURN fn::error_result("SECRETS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field ?? {} });
    };
    LET $p = $report.value;
    IF !fn::auth_session_valid({}).system { RETURN fn::error_result("SECRETS_PERMISSION_DENIED", $p.language, {}); };
    LET $scope = IF $p.tenant IS NONE { "installation" } ELSE { <string> record::id(<record> $p.tenant) };
    LET $id = IF $p.secret IS NOT NONE { <record> $p.secret } ELSE { (SELECT VALUE id FROM ONLY secrets_secret WHERE scope_key = $scope AND path = $p.path LIMIT 1) };
    LET $secret = IF $id IS NONE { NONE } ELSE { (SELECT * FROM ONLY $id) };
    IF $secret == NONE { RETURN fn::error_result("SECRETS_SECRET_NOT_FOUND", $p.language, { path: $p.path }); };
    IF $secret.kind != "managed_token" { RETURN fn::error_result("SECRETS_KIND_RESERVED", $p.language, { kind: $secret.kind }); };
    IF $p.consumer NOTINSIDE $secret.consumers { RETURN fn::error_result("SECRETS_CONSUMER_NOT_ALLOWED", $p.language, { consumer: $p.consumer }); };
    IF $secret.state = "deleted" { RETURN fn::error_result("SECRETS_SECRET_DELETED", $p.language, {}); };
    IF $secret.state = "disabled" { RETURN fn::error_result("SECRETS_SECRET_DISABLED", $p.language, {}); };
    IF $secret.expires_at IS NOT NONE AND $secret.expires_at <= time::now() {
        RETURN fn::error_result("SECRETS_SECRET_EXPIRED", $p.language, { expires_at: $secret.expires_at });
    };
    LET $number = $secret.labels.current;
    LET $version = IF $number IS NONE { NONE } ELSE { (SELECT number, state, envelope, key_id FROM ONLY secrets_version WHERE secret = $secret.id AND number = $number LIMIT 1) };
    IF $version == NONE { RETURN fn::error_result("SECRETS_VERSION_NOT_FOUND", $p.language, { label: "current" }); };
    IF $version.state != "enabled" OR $version.envelope IS NONE { RETURN fn::error_result("SECRETS_VERSION_STATE_INVALID", $p.language, { state: $version.state }); };
    -- Lecture comptée au plus une fois par minute (pas d'écriture à chaque lecture)
    LET $now = time::now();
    IF $secret.last_token_read_at IS NONE OR $secret.last_token_read_at <= $now - 1m {
        LET $counted = (UPDATE ONLY $secret.id SET token_reads += 1, last_token_read_at = $now, token_activity_from = token_activity_from ?? $now);
        IF $counted == NONE { RETURN fn::error_result("SECRETS_WRITE_FORBIDDEN", $p.language, { table: "secrets_secret" }); };
    };
    RETURN fn::result_ok({
        secret: $secret.id,
        envelope: $version.envelope,
        key_id: $version.key_id,
        number: $version.number,
        context: {
            tenant: IF $secret.tenant IS NONE { "lyxal_installation" } ELSE { <string> record::id($secret.tenant) },
            module: "lyxal_secrets",
            resource: "secrets_version",
            record_id: string::concat(<string> record::id($secret.id), ":", <string> $version.number),
            field: "value"
        }
    });
} COMMENT "Lecture d'un managed_token par son consommateur ({ secret ou tenant et path, consumer }), sans ticket ni entrée de journal par lecture : secret de sorte managed_token (SECRETS_KIND_RESERVED sinon), consommateur annoncé dans la liste, secret actif et non expiré, version current active ; lecture comptée sur la fiche (token_reads, last_token_read_at) au plus une fois par minute. Rend { secret, envelope, key_id, number, context }. Un refus est journalisé par le service Rust (fn::secrets_audit_denied). Session système seulement";

-- ----------------------------------------------------------------------------
-- fn::secrets_managed_token_activity
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::secrets_managed_token_activity($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 1000 } }], default: 100 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("SECRETS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::secrets_can({ action: "worker" }) { RETURN fn::error_result("SECRETS_PERMISSION_DENIED", $p.language, {}); };
    -- Activité commencée un jour précédent (UTC) : le jour est clos, son résumé est écrit
    LET $day = time::floor(time::now(), 1d);
    LET $due = (SELECT VALUE id FROM secrets_secret WHERE kind = "managed_token" AND token_activity_from IS NOT NONE
        AND token_activity_from < $day ORDER BY token_activity_from ASC LIMIT $p.limit);
    -- La remise à zéro écrit l'entrée token.activity (événement secrets_secret_journal)
    LET $done = array::filter(array::map($due, |$id| (UPDATE ONLY $id SET token_writes = 0, token_reads = 0, token_activity_from = NONE)), |$s| $s IS NOT NONE);
    IF array::len($done) != array::len($due) { RETURN fn::error_result("SECRETS_WRITE_FORBIDDEN", $p.language, { table: "secrets_secret" }); };
    RETURN fn::result_ok({ summarized: array::len($done) });
} COMMENT "Résumé journalier des managed_token ({ limit (1000 au plus) }) : pour chaque jeton dont l'activité comptée a commencé un jour précédent (UTC), une entrée token.activity au journal (écritures, lectures inscrites, première et dernière heure, versions en cours) puis compteurs remis à zéro. { summarized }. Droit : worker";

-- ----------------------------------------------------------------------------
-- fn::secrets_owned_secret_destroy (interne)
-- ----------------------------------------------------------------------------
-- Destruction immédiate d'un secret par le module qui en est le consommateur, après la
-- révocation de ce qu'il protège : la fiche passe par l'état deleted (entrée secret.delete) avec
-- une date de purge égale à la suppression, puis est purgée aussitôt avec ses versions (entrée
-- secret.purge). La protection contre la purge ne retient que les fiches dont la date de purge
-- n'est pas échue (garde secrets_secret_delete_guard) : elle ne s'applique donc pas ici.

DEFINE FUNCTION OVERWRITE fn::secrets_owned_secret_destroy($secret: object, $language: string) {
    LET $now = time::now();
    LET $deleted = IF $secret.state != "deleted" {
        (UPDATE ONLY $secret.id SET state = "deleted", state_before_delete = $secret.state, deleted_at = $now, purge_at = $now)
    } ELSE {
        -- Déjà supprimée (suppression douce) : la session système avance sa date de purge
        (UPDATE ONLY $secret.id SET purge_at = $now)
    };
    IF $deleted == NONE { RETURN fn::error_result("SECRETS_WRITE_FORBIDDEN", $language, { table: "secrets_secret" }); };
    LET $purged = (DELETE ONLY $secret.id RETURN BEFORE);
    IF $purged == NONE { RETURN fn::error_result("SECRETS_WRITE_FORBIDDEN", $language, { table: "secrets_secret" }); };
    RETURN fn::result_ok({ purged: true, secret: <string> $secret.id, path: $secret.path });
} COMMENT "Interne (session système) : supprime ($secret) et purge aussitôt une fiche et ses versions, date de purge égale à la suppression (une fiche déjà supprimée voit sa date de purge avancée) ; entrées secret.delete et secret.purge ; la protection contre la purge ne s'applique pas. { purged, secret, path }";

-- ----------------------------------------------------------------------------
-- fn::secrets_owned_secret_find (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::secrets_owned_secret_find($params: object) -> object {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            secret: { pipeline: [{ rule: "record", options: { expected_table: "secrets_secret" } }] },
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            path: { pipeline: [{ rule: "lyxal_storage_path", options: { allow_file_extension: true, max_length: 256 } }] },
            consumer: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 128 } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid OR ($params.secret IS NONE AND $params.path IS NONE) {
        RETURN { error: fn::error_result("SECRETS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field ?? {} }) };
    };
    LET $p = $report.value;
    IF !fn::auth_session_valid({}).system { RETURN { error: fn::error_result("SECRETS_PERMISSION_DENIED", $p.language, {}) }; };
    LET $scope = IF $p.tenant IS NONE { "installation" } ELSE { <string> record::id($p.tenant) };
    LET $id = $p.secret ?? (SELECT VALUE id FROM ONLY secrets_secret WHERE scope_key = $scope AND path = $p.path LIMIT 1);
    LET $secret = IF $id IS NONE { NONE } ELSE { (SELECT * FROM ONLY $id) };
    IF $secret == NONE { RETURN { error: fn::error_result("SECRETS_SECRET_NOT_FOUND", $p.language, { path: $p.path }) }; };
    RETURN { secret: $secret, consumer: $p.consumer, language: $p.language };
} COMMENT "Interne : fiche désignée ({ secret ou tenant et path, consumer }) pour sa destruction par son consommateur, session système seulement ; { secret, consumer, language } ou { error } (paramètres, droit, fiche absente)";

-- ----------------------------------------------------------------------------
-- fn::secrets_consumer_secret_destroy
-- ----------------------------------------------------------------------------
-- Décision du CTO (plan des connecteurs §8.6, PR 4) : à la suppression de ce qu'il protège (une
-- connexion, un point d'arrivée de webhook), le secret ordinaire qu'un module a rangé pour lui
-- seul (clé d'API, mot de passe, secret de signature) est détruit aussitôt, comme un
-- managed_token. Réservé au seul consommateur d'une fiche restricted : un secret partagé avec
-- d'autres modules, ou lisible plus largement, garde la suppression douce.

DEFINE FUNCTION OVERWRITE fn::secrets_consumer_secret_destroy($params: object) {
    LET $found = fn::secrets_owned_secret_find($params);
    IF $found.error IS NOT NONE { RETURN $found.error; };
    IF $found.secret.kind = "managed_token" { RETURN fn::error_result("SECRETS_KIND_RESERVED", $found.language, { kind: $found.secret.kind }); };
    IF $found.secret.consumers != [$found.consumer] OR $found.secret.visibility != "restricted" {
        RETURN fn::error_result("SECRETS_CONSUMER_NOT_ALLOWED", $found.language, { consumer: $found.consumer });
    };
    RETURN fn::secrets_owned_secret_destroy($found.secret, $found.language);
} COMMENT "Destruction immédiate d'un secret ordinaire par son seul consommateur ({ secret ou tenant et path, consumer }), après la suppression de ce qu'il protège (décision du CTO, plan des connecteurs §8.6) : fiche restricted dont la liste des consommateurs est exactement [consumer] ; passée en deleted (entrée secret.delete ; une fiche déjà supprimée voit sa date de purge avancée) puis purgée aussitôt avec ses versions (entrée secret.purge), sans protection contre la purge. managed_token : SECRETS_KIND_RESERVED (fn::secrets_managed_token_delete) ; autre consommateur, consommateurs multiples ou visibilité plus large : SECRETS_CONSUMER_NOT_ALLOWED. { purged, secret, path }. Session système seulement";

-- ----------------------------------------------------------------------------
-- fn::secrets_managed_token_delete
-- ----------------------------------------------------------------------------
-- Point 5 du sous-plan §8.8 (validé par le CTO le 2026-11-30) : le jeton vient d'être révoqué
-- chez le fournisseur ; le garder 30 jours prolongerait le risque sans rien apporter. La fiche
-- passe par l'état deleted (entrée secret.delete) puis est purgée aussitôt avec ses versions
-- (entrée secret.purge), sans protection contre la purge.

DEFINE FUNCTION OVERWRITE fn::secrets_managed_token_delete($params: object) {
    LET $found = fn::secrets_owned_secret_find($params);
    IF $found.error IS NOT NONE { RETURN $found.error; };
    IF $found.secret.kind != "managed_token" { RETURN fn::error_result("SECRETS_KIND_RESERVED", $found.language, { kind: $found.secret.kind }); };
    IF $found.consumer NOTINSIDE $found.secret.consumers { RETURN fn::error_result("SECRETS_CONSUMER_NOT_ALLOWED", $found.language, { consumer: $found.consumer }); };
    RETURN fn::secrets_owned_secret_destroy($found.secret, $found.language);
} COMMENT "Suppression d'un managed_token par son consommateur ({ secret ou tenant et path, consumer }), après sa révocation chez le fournisseur : fiche passée en deleted (entrée secret.delete) puis purgée aussitôt avec ses versions (entrée secret.purge), sans protection contre la purge (point 5 du sous-plan §8.8, validé par le CTO). Autre sorte : SECRETS_KIND_RESERVED ; consommateur absent de la liste : SECRETS_CONSUMER_NOT_ALLOWED. { purged, secret, path }. Session système seulement";
