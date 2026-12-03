-- ============================================================================
-- FONCTIONS : réservation du renouvellement des jetons
-- MODULE    : lyxal_connect
-- ============================================================================
-- Un seul nœud renouvelle le jeton d'une connexion à la fois : réservation (30 s par défaut) à
-- génération croissante (motif des baux de lyxal_event et lyxal_runtime), prolongée par le nœud
-- tant que l'échange chez le fournisseur dure (fn::connect_refresh_extend) ; le résultat n'est
-- enregistré que si la génération est toujours celle du nœud (CONNECT_REFRESH_FENCED sinon).
-- Le nouveau secret est écrit dans la même transaction que cette garde
-- (fn::connect_refresh_complete) : un nœud qui a perdu sa réservation n'écrit rien.
-- Indispensable pour les fournisseurs qui changent le jeton de renouvellement à chaque usage.
-- Session système ou compte de service connect.worker (l'écriture du secret : session système).

-- ----------------------------------------------------------------------------
-- fn::connect_refresh_fields (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_refresh_fields() -> object {
    RETURN {
        connection: { checks: [|$v: any| fn::validation_record($v, "connect_connection")], required: true },
        node: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        generation: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    };
} COMMENT "Interne : champs communs des fonctions de renouvellement (contrôles par fermetures de lyxal_core)";

-- ----------------------------------------------------------------------------
-- fn::connect_refresh_seconds_field (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_refresh_seconds_field() -> object {
    RETURN { checks: [|$v: any| fn::validation_integer($v, 1, 300)], default: 30 };
} COMMENT "Interne : durée d'une réservation de renouvellement, en secondes (1 à 300, 30 par défaut), pour fn::connect_refresh_claim et fn::connect_refresh_extend";

-- ----------------------------------------------------------------------------
-- fn::connect_refresh_claim
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_refresh_claim($params: object) {
    LET $fields = fn::connect_refresh_fields();
    LET $report = fn::validation_fields_execute($params, { connection: $fields.connection, node: $fields.node, seconds: fn::connect_refresh_seconds_field(), language: $fields.language }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY $p.connection);
    IF $row == NONE { RETURN fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {}); };
    -- Connexion supprimée au jeton gardé (reprises de suppression chez le fournisseur, plan §5.5) :
    -- jeton renouvelable jusqu'à la fin de la garde
    LET $held = $row.state = "deleted" AND $row.secret_destroyed_at IS NONE AND $row.cleanup_until IS NOT NONE AND $row.cleanup_until > time::now();
    IF ($row.state NOT IN ["active", "error"] AND !$held) OR !string::starts_with($row.auth_mode, "oauth2_") {
        RETURN fn::error_result("CONNECT_CONNECTION_STATE_INVALID", $p.language, { state: $row.state });
    };
    IF $row.refresh_exhausted { RETURN fn::error_result("CONNECT_REFRESH_EXHAUSTED", $p.language, {}); };
    LET $now = time::now();
    -- Réservation libre (absente ou échue) ; la garde WHERE rend l'écriture conditionnelle
    LET $claimed = (UPDATE ONLY $row.id SET
        claim_node = $p.node,
        claim_until = $now + duration::from_secs($p.seconds),
        claim_generation = claim_generation + 1
        WHERE claim_until IS NONE OR claim_until <= $now
        RETURN AFTER);
    IF $claimed == NONE { RETURN fn::error_result("CONNECT_REFRESH_IN_PROGRESS", $p.language, { until: $row.claim_until }); };
    RETURN fn::result_ok({
        connection: $claimed.id,
        generation: $claimed.claim_generation,
        until: $claimed.claim_until,
        tenant: $claimed.tenant,
        connector: $claimed.connector,
        major: $claimed.major,
        app: $claimed.app,
        secret_path: $claimed.secret_path,
        token_expires_at: $claimed.token_expires_at
    });
} COMMENT "Réserve le renouvellement du jeton d'une connexion OAuth active ou en erreur, ou supprimée dont le jeton est gardé pour les reprises de suppression chez le fournisseur (cleanup_until à venir) ({ connection, node, seconds (1 à 300, 30 par défaut) }) pour seconds secondes, à génération croissante : { connection, generation, until, tenant, connector, major, app, secret_path, token_expires_at }. Réservation tenue par un autre : CONNECT_REFRESH_IN_PROGRESS (attendre puis relire le secret) ; connexion abandonnée : CONNECT_REFRESH_EXHAUSTED. Session système ou connect.worker";

-- ----------------------------------------------------------------------------
-- fn::connect_refresh_held (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_refresh_held($row: option<object>, $node: string, $generation: int) -> bool {
    RETURN $row IS NOT NONE AND $row.claim_generation = $generation AND $row.claim_node = $node
        AND $row.claim_until IS NOT NONE AND $row.claim_until > time::now();
} COMMENT "Interne : vrai si la réservation de renouvellement de la connexion ($row) est tenue par ce nœud, à cette génération, et n'est pas échue";

-- ----------------------------------------------------------------------------
-- fn::connect_refresh_extend
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_refresh_extend($params: object) {
    LET $report = fn::validation_fields_execute($params, object::extend(fn::connect_refresh_fields(), { seconds: fn::connect_refresh_seconds_field() }), "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    -- Écriture gardée : même génération, même nœud, réservation encore valide (une réservation
    -- échue a pu être reprise : elle n'est jamais rallongée)
    LET $extended = (UPDATE ONLY $p.connection SET claim_until = $now + duration::from_secs($p.seconds)
        WHERE claim_generation = $p.generation AND claim_node = $p.node AND claim_until > $now
        RETURN AFTER);
    IF $extended == NONE { RETURN fn::error_result("CONNECT_REFRESH_FENCED", $p.language, {}); };
    RETURN fn::result_ok({ connection: $extended.id, generation: $extended.claim_generation, until: $extended.claim_until });
} COMMENT "Prolonge la réservation de renouvellement tenue par ce nœud ({ connection, node, generation, seconds (1 à 300, 30 par défaut) }) pendant l'échange chez le fournisseur (reprises sur 429 et Retry-After) : nouvelle échéance maintenant + seconds. Génération dépassée, autre nœud ou réservation échue : CONNECT_REFRESH_FENCED (l'échange est abandonné). { connection, generation, until }. Session système ou connect.worker";

-- ----------------------------------------------------------------------------
-- fn::connect_refresh_complete
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_refresh_complete($params: object) {
    LET $report = fn::validation_fields_execute($params, object::extend(fn::connect_refresh_fields(), {
        version: { checks: [|$v: any| fn::validation_object($v)], required: true },
        token_expires_at: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        scopes: { checks: [|$v: any| fn::validation_array_of_strings($v, true, NONE, NONE)] }
    }), "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    -- Le secret est un managed_token : écrit par la session système seulement
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    -- Garde de la réservation dans la transaction qui écrit le secret : un nœud qui a perdu sa
    -- réservation (échue, reprise, connexion révoquée ou supprimée) n'écrit rien
    LET $row = (SELECT * FROM ONLY $p.connection);
    IF !fn::connect_refresh_held($row, $p.node, $p.generation) { RETURN fn::error_result("CONNECT_REFRESH_FENCED", $p.language, {}); };
    -- La version scellée vise le secret de cette connexion (son enveloppe est liée à ce secret)
    LET $fiche = fn::secrets_secret_get({ tenant: <string> $row.tenant, path: $row.secret_path, language: $p.language });
    IF !$fiche.ok { RETURN fn::error_result("CONNECT_SECRET_UNAVAILABLE", $p.language, { cause: $fiche.error.code }); };
    LET $target = fn::validation_record($p.version.secret, "secrets_secret");
    IF !$target.valid OR $target.value != $fiche.data.id { RETURN fn::connect_invalid($params, { version: [$target.code ?? "CONNECT_SECRET_UNAVAILABLE"] }); };
    -- Contrat public de lyxal_secrets : numéro suivant attendu (une valeur écrite entre-temps
    -- n'est jamais remplacée : SECRETS_VERSION_CONFLICT), clé active de l'organisation
    LET $added = fn::secrets_version_add({
        secret: $p.version.secret,
        number: $p.version.number,
        envelope: $p.version.envelope,
        key_id: $p.version.key_id,
        keys: $p.version.keys,
        stage: "current",
        language: $p.language
    });
    IF !$added.ok { RETURN fn::error_result("CONNECT_SECRET_UNAVAILABLE", $p.language, { cause: $added.error.code }); };
    LET $updated = (UPDATE ONLY $row.id SET
        token_expires_at = $p.token_expires_at,
        scopes = $p.scopes ?? scopes,
        last_refresh_success = time::now(),
        refresh_attempts = 0,
        refresh_failing_since = NONE,
        refresh_exhausted = false,
        last_error_code = NONE,
        state = IF state = "error" { "active" } ELSE { state },
        claim_node = NONE,
        claim_until = NONE
        WHERE claim_generation = $p.generation AND claim_node = $p.node
        RETURN AFTER);
    -- Écriture de la connexion refusée après celle du secret : la transaction est annulée (le
    -- secret ne change jamais sans que le renouvellement soit enregistré)
    IF $updated == NONE { THROW "CONNECT_WRITE_FORBIDDEN"; };
    RETURN fn::result_ok({ connection: $updated.id, state: $updated.state, token_expires_at: $updated.token_expires_at, version: $p.version.number });
} COMMENT "Enregistre un renouvellement réussi et écrit le nouveau jeton dans la même transaction ({ connection, node, generation, version (SealedVersion scellée par lyxal_secrets : secret, number, envelope, key_id, keys), token_expires_at, scopes }) : réservation vérifiée (même génération, même nœud, non échue ; sinon CONNECT_REFRESH_FENCED et rien n'est écrit) ; version ajoutée par le contrat public fn::secrets_version_add (refus : CONNECT_SECRET_UNAVAILABLE, details.cause = code de lyxal_secrets, ex. SECRETS_VERSION_CONFLICT si une valeur a été écrite entre-temps, SECRETS_TENANT_KEY_CONFLICT pour resceller) ; échecs remis à zéro, connexion en erreur réactivée, réservation libérée. { connection, state, token_expires_at, version }. Session système seulement";

-- ----------------------------------------------------------------------------
-- fn::connect_refresh_fail
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_refresh_fail($params: object) {
    LET $fields = fn::connect_refresh_fields();
    LET $report = fn::validation_fields_execute($params, object::extend($fields, {
        code: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        reauth: { checks: [|$v: any| fn::validation_boolean($v)], default: false }
    }), "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY $p.connection);
    LET $now = time::now();
    IF $row == NONE OR $row.claim_generation != $p.generation OR $row.claim_node != $p.node OR $row.claim_until IS NONE OR $row.claim_until <= $now {
        RETURN fn::error_result("CONNECT_REFRESH_FENCED", $p.language, {});
    };
    LET $since = $row.refresh_failing_since ?? $now;
    LET $days = fn::connect_settings_effective({ tenant: $row.tenant }).refresh_failure_days;
    -- Connexion supprimée au jeton gardé : l'état reste deleted (jamais réautorisée ni abandonnée)
    LET $deleted = $row.state = "deleted";
    LET $exhausted = !$deleted AND !$p.reauth AND $now - $since >= duration::from_days($days);
    LET $state = IF $deleted { "deleted" } ELSE IF $p.reauth { "reauth_required" } ELSE IF $exhausted { "error" } ELSE { $row.state };
    LET $updated = (UPDATE ONLY $row.id SET
        state = $state,
        last_refresh_failure = $now,
        refresh_failing_since = $since,
        refresh_attempts = refresh_attempts + 1,
        refresh_exhausted = $exhausted,
        last_error_code = $p.code,
        claim_node = NONE,
        claim_until = NONE
        WHERE claim_generation = $p.generation AND claim_node = $p.node
        RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_REFRESH_FENCED", $p.language, {}); };
    RETURN fn::result_ok({ connection: $updated.id, state: $updated.state, attempts: $updated.refresh_attempts, exhausted: $updated.refresh_exhausted });
} COMMENT "Enregistre un renouvellement en échec ({ connection, node, generation, code, reauth (jeton refusé : invalid_grant, 401 répété) }) : connexion supprimée au jeton gardé, état inchangé ; reauth → état reauth_required ; sinon un échec de plus, et après refresh_failure_days jours d'échecs continus (4 par défaut) connexion abandonnée (refresh_exhausted, état error, événement connect.connection.refresh_failed). Réservation libérée ; génération dépassée : CONNECT_REFRESH_FENCED. Session système ou connect.worker";

-- ----------------------------------------------------------------------------
-- fn::connect_refresh_due
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_refresh_due($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 500)], default: 100 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    -- Connexions dont le jeton de renouvellement risque d'expirer faute d'usage : moyen OAuth à
    -- fenêtre glissante (keep_alive_days dans les données du connecteur), dernier renouvellement
    -- plus ancien que cette fenêtre ; réservation libre ; connexions abandonnées exclues
    LET $rows = (SELECT id, tenant, connector, major, auth_mode, last_refresh_success, created_at, claim_until FROM connect_connection
        WHERE state IN ["active", "error"] AND auth_mode = "oauth2_code" AND refresh_exhausted = false
            AND (claim_until IS NONE OR claim_until <= $now)
        ORDER BY last_refresh_success ASC, id ASC);
    LET $due = array::filter($rows, |$r| {
        LET $definition = fn::connect_definition_current($r.connector, $r.major);
        LET $oauth = array::find($definition.data.auth ?? [], |$a| $a.kind = "oauth2_code");
        RETURN $oauth.keep_alive_days IS NOT NONE AND ($r.last_refresh_success ?? $r.created_at) <= $now - duration::from_days($oauth.keep_alive_days);
    });
    RETURN fn::result_ok({ items: array::map(array::slice($due, 0, $p.limit), |$r| { connection: $r.id, tenant: $r.tenant, connector: $r.connector }) });
} COMMENT "Connexions OAuth à renouveler par la tâche de fond ({ limit (500 au plus) }) : jeton de renouvellement à fenêtre glissante (keep_alive_days de l'authentification oauth2_code du connecteur) non renouvelé depuis cette fenêtre, réservation libre, connexion non abandonnée ; une connexion à jeton durable n'est jamais touchée. { items ({ connection, tenant, connector }) }. Session système ou connect.worker";

-- ----------------------------------------------------------------------------
-- fn::connect_refresh_release
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_refresh_release($params: object) {
    LET $report = fn::validation_fields_execute($params, fn::connect_refresh_fields(), "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    -- Écriture gardée : même génération, même nœud ; rien d'autre ne change (ni succès ni échec)
    LET $released = (UPDATE ONLY $p.connection SET claim_node = NONE, claim_until = NONE
        WHERE claim_generation = $p.generation AND claim_node = $p.node
        RETURN AFTER);
    IF $released == NONE { RETURN fn::error_result("CONNECT_REFRESH_FENCED", $p.language, {}); };
    RETURN fn::result_ok({ connection: $released.id, generation: $released.claim_generation, released: true });
} COMMENT "Libère sans issue la réservation de renouvellement tenue par ce nœud ({ connection, node, generation }) : le jeton a été remplacé entre-temps par une valeur plus récente (nouvelle autorisation ; SECRETS_VERSION_CONFLICT à l'écriture), ce n'est ni un succès ni un échec du renouvellement (aucun compteur ni date de renouvellement ne change). Génération dépassée ou autre nœud : CONNECT_REFRESH_FENCED. { connection, generation, released }. Session système ou connect.worker";
