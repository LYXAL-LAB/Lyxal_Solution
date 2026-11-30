-- ============================================================================
-- FONCTIONS : maintenance
-- MODULE    : lyxal_connect
-- ============================================================================

-- ----------------------------------------------------------------------------
-- fn::connect_purge_due
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_purge_due($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 5000)], default: 1000 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    -- Sessions d'autorisation et jetons de publication échus depuis plus d'une heure
    LET $sessions = (SELECT VALUE id FROM connect_oauth_session WHERE expires_at < $now - 1h ORDER BY expires_at ASC LIMIT $p.limit);
    DELETE $sessions;
    LET $tickets = (SELECT VALUE id FROM connect_publication WHERE expires_at < $now - 1h ORDER BY expires_at ASC LIMIT $p.limit);
    DELETE $tickets;
    -- Boîte d'arrivée : conservation de l'organisation (1 jour au moins)
    LET $candidates = (SELECT id, tenant, received_at FROM connect_inbox WHERE received_at < $now - 1d ORDER BY received_at ASC LIMIT $p.limit);
    LET $messages = array::map(array::filter($candidates, |$m| $m.received_at < $now - duration::from_days(fn::connect_settings_effective({ tenant: $m.tenant }).inbox_retention_days)), |$m| $m.id);
    DELETE $messages;
    RETURN fn::result_ok({ oauth_sessions: array::len($sessions), publications: array::len($tickets), inbox: array::len($messages) });
} COMMENT "Purge ({ limit par sorte, 5 000 au plus }) : sessions d'autorisation et jetons de publication échus depuis plus d'une heure, messages de la boîte d'arrivée au-delà de la conservation de leur organisation (inbox_retention_days, 7 jours par défaut). { oauth_sessions, publications, inbox }. Session système ou connect.worker";
