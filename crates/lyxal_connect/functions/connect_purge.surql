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
    -- Compteurs d'utilisation au-delà de la conservation de l'installation (400 jours par défaut)
    LET $usage_until = time::floor($now, 1d) - duration::from_days(fn::connect_settings_effective({}).usage_retention_days);
    LET $usage = (DELETE (SELECT VALUE id FROM connect_usage WHERE day < $usage_until ORDER BY day ASC LIMIT $p.limit) RETURN BEFORE);
    -- Lots de compteurs inscrits depuis plus de 7 jours (déduplication des réécritures d'un nœud)
    LET $usage_batches = (DELETE (SELECT VALUE id FROM connect_usage_batch WHERE at < $now - 7d ORDER BY at ASC LIMIT $p.limit) RETURN BEFORE);
    -- Éléments déjà vus par l'interrogation et plus rendus pendant 7 jours de passes réussies, ou
    -- d'un abonnement supprimé (un abonnement à l'arrêt garde les siens)
    LET $poll_seen = (DELETE (SELECT VALUE id FROM connect_poll_seen WHERE seen_at < $now - 7d
        AND (poll.id IS NONE OR (poll.last_success_at IS NOT NONE AND seen_at < poll.last_success_at - 7d))
        ORDER BY seen_at ASC LIMIT $p.limit) RETURN BEFORE);
    -- Secrets des connexions supprimées non détruits (destruction en échec chez l'hôte), après
    -- 15 minutes (une suppression en cours révoque d'abord chez le fournisseur avec le secret)
    -- (jeton gardé pour des reprises de suppression chez le fournisseur : attendu jusqu'à la fin de
    -- la garde ; avant, la tâche connect.purge révoque puis détruit en Rust à la fin des reprises)
    LET $leftovers = (SELECT * FROM connect_connection WHERE state = "deleted" AND secret_destroyed_at IS NONE AND deleted_at < $now - 15m
            AND (cleanup_until IS NONE OR cleanup_until <= $now)
        ORDER BY deleted_at ASC, id ASC LIMIT $p.limit);
    -- Secrets de signature des points d'arrivée retirés ou expirés non détruits (suppression de
    -- l'abonnement chez le fournisseur en cours ou en échec), après 15 minutes
    LET $hooks = (SELECT * FROM connect_webhook WHERE state IN ["deleted", "expired"] AND secret_destroyed_at IS NONE AND updated_at < $now - 15m
        ORDER BY updated_at ASC, id ASC LIMIT $p.limit);
    -- Applications propres à une connexion jamais servies (parcours abandonné), après un jour
    LET $orphans = (SELECT * FROM connect_app WHERE dedicated AND created_at < $now - 1d
        AND array::len((SELECT VALUE id FROM connect_connection WHERE app = $parent.id LIMIT 1)) = 0
        ORDER BY created_at ASC, id ASC LIMIT $p.limit);
    LET $cleanups = array::concat(
        array::map($leftovers, |$row| fn::connect_connection_secret_cleanup($row)),
        array::map($hooks, |$row| fn::connect_webhook_secret_cleanup($row)),
        array::map($orphans, |$app| fn::connect_app_cleanup($app))
    );
    LET $destroyed = array::len(array::filter($cleanups, |$c| $c.done));
    LET $held = array::len(array::filter($cleanups, |$c| $c.held ?? false));
    -- Rotations des points d'arrivée actifs : ancien secret détruit à la fin du chevauchement,
    -- sauf bascule à issue inconnue ou ancien abonnement recréé pas encore supprimé chez le
    -- fournisseur (supprimé d'abord par la tâche connect.purge : fn::connect_webhook_previous_due) ; rotation restée en attente plus de 15 minutes abandonnée, ou
    -- basculée à issue inconnue si son nouveau secret a été envoyé au fournisseur (fn::connect_webhook_rotation_cleanup)
    LET $rotating = (SELECT * FROM connect_webhook WHERE state = "active"
        AND ((previous_valid_until IS NOT NONE AND previous_valid_until <= $now AND rotation_unsettled_at IS NONE AND previous_subscription IS NONE) OR (rotation IS NOT NONE AND rotation.requested_at < $now - 15m))
        ORDER BY previous_valid_until ASC, id ASC LIMIT $p.limit);
    LET $rotations = array::map($rotating, |$row| fn::connect_webhook_rotation_cleanup($row));
    LET $finished = array::len(array::filter($rotations, |$c| $c.done));
    RETURN fn::result_ok({
        oauth_sessions: array::len($sessions),
        publications: array::len($tickets),
        inbox: array::len($messages),
        usage: array::len($usage),
        usage_batches: array::len($usage_batches),
        poll_seen: array::len($poll_seen),
        secrets_destroyed: $destroyed,
        secrets_held: $held,
        secrets_failed: array::len($cleanups) - $destroyed - $held,
        rotations_finished: $finished,
        rotations_failed: array::len($rotations) - $finished
    });
} COMMENT "Purge ({ limit par sorte, 5 000 au plus }) : sessions d'autorisation et jetons de publication échus depuis plus d'une heure, messages de la boîte d'arrivée au-delà de la conservation de leur organisation (inbox_retention_days, 7 jours par défaut), compteurs d'utilisation au-delà de la conservation de l'installation (usage_retention_days, 400 jours par défaut ; lignes supprimées, usage), lots de compteurs inscrits depuis plus de 7 jours (connect_usage_batch, usage_batches), éléments déjà vus par l'interrogation et plus rendus pendant 7 jours de passes réussies ou d'un abonnement supprimé (connect_poll_seen, poll_seen), secrets des connexions supprimées et des points d'arrivée retirés ou expirés depuis plus de 15 minutes et pas encore détruits (fn::connect_connection_secret_cleanup, fn::connect_webhook_secret_cleanup), connexion supprimée dont des suppressions chez le fournisseur restent à reprendre : jeton gardé, rien de détruit (secrets_held ; fin de garde : reprises restantes abandonnées puis destruction sans révocation), applications propres à une connexion jamais servies depuis plus d'un jour (fn::connect_app_cleanup : secret client et ligne), rotations des points d'arrivée (ancien secret détruit à la fin du chevauchement sauf bascule à issue inconnue ou ancien abonnement recréé pas encore supprimé chez le fournisseur — la tâche connect.purge le supprime d'abord en Rust, fn::connect_webhook_previous_due et _previous_removed —, rotation en attente depuis plus de 15 minutes abandonnée, ou basculée à issue inconnue si son nouveau secret a été envoyé à un abonnement modifié en place : fn::connect_webhook_rotation_cleanup) ; session système seulement, refus comptés dans secrets_failed et rotations_failed. { oauth_sessions, publications, inbox, usage, usage_batches, poll_seen, secrets_destroyed, secrets_held, secrets_failed, rotations_finished, rotations_failed }. Session système ou connect.worker";
