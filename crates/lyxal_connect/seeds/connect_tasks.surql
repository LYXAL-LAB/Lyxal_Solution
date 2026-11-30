-- ============================================================================
-- SEEDS : tâches de lyxal_scheduler
-- MODULE : lyxal_connect
-- ============================================================================
-- Rejouable et non destructif : chaque tâche est créée seulement si elle n'existe pas. Les
-- planifications (connect.refresh toutes les 15 minutes, connect.purge toutes les heures) sont
-- créées par le hook d'installation de ConnectModule ; la tâche handler connect.refresh n'est
-- réservée que par un nœud qui a son code (lyxal-server).

-- Renouvellement de fond : seules les connexions dont le jeton de renouvellement risque
-- d'expirer faute d'usage (fn::connect_refresh_due) sont renouvelées, chacune sous réservation.
IF !record::exists(scheduler_task:⟨connect.refresh⟩) THEN (
    CREATE scheduler_task:⟨connect.refresh⟩ CONTENT {
        module: "lyxal_connect",
        executor: "handler",
        target: "connect.refresh",
        permission: "connect.worker",
        args_schema: NONE,
        queue: scheduler_queue:default,
        priority: 5,
        retry: { max_attempts: 1, strategy: "exponential", initial_delay: 1m, max_delay: 1m },
        timeout: 10m,
        unique_for: 1m,
        scope: "installation",
        state: "active",
        description: { fr: "Renouvellement de fond des jetons OAuth des connexions qui risquent d'expirer faute d'usage", en: "Background refresh of OAuth tokens of connections at risk of expiring for lack of use" },
        created_at: time::now(),
        updated_at: time::now()
    }
) END;

-- Purge : sessions d'autorisation et jetons de publication échus, boîte d'arrivée au-delà de
-- sa conservation, secrets des connexions supprimées restés à détruire (fn::connect_purge_due).
IF !record::exists(scheduler_task:⟨connect.purge⟩) THEN (
    CREATE scheduler_task:⟨connect.purge⟩ CONTENT {
        module: "lyxal_connect",
        executor: "function",
        target: "connect_purge_due",
        permission: "connect.worker",
        args_schema: { fields: {
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 5000 } }] }
        }, unknown_keys: "reject" },
        queue: scheduler_queue:default,
        priority: 7,
        retry: { max_attempts: 3, strategy: "exponential", initial_delay: 1m, max_delay: 30m },
        timeout: 10m,
        unique_for: NONE,
        scope: "installation",
        state: "active",
        description: { fr: "Purge des connecteurs : sessions d'autorisation et jetons de publication échus, messages reçus au-delà de leur conservation, secrets des connexions supprimées restés à détruire", en: "Connectors purge: expired authorization sessions and publication tokens, received messages beyond their retention, leftover secrets of deleted connections" },
        created_at: time::now(),
        updated_at: time::now()
    }
) END;
