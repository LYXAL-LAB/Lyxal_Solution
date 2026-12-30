-- ============================================================================
-- SEEDS : tâches de lyxal_scheduler
-- MODULE : lyxal_connect
-- ============================================================================
-- Rejouable et non destructif : chaque tâche est créée seulement si elle n'existe pas. Les
-- planifications (connect.poll chaque minute, connect.refresh toutes les 15 minutes,
-- connect.webhook_renew et connect.purge toutes les heures, connect.catalog_install chaque nuit)
-- sont créées par le hook d'installation de ConnectModule ; les tâches handler connect.refresh,
-- connect.webhook_renew, connect.poll, connect.catalog_install et connect.purge ne sont réservées
-- que par un nœud qui a leur code (lyxal-server).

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

-- Renouvellement des abonnements des webhooks chez les fournisseurs (canal Google, abonnement
-- Microsoft) avant leur échéance ou à la demande du fournisseur (fn::connect_webhook_renew_due).
IF !record::exists(scheduler_task:⟨connect.webhook_renew⟩) THEN (
    CREATE scheduler_task:⟨connect.webhook_renew⟩ CONTENT {
        module: "lyxal_connect",
        executor: "handler",
        target: "connect.webhook_renew",
        permission: "connect.worker",
        args_schema: NONE,
        queue: scheduler_queue:default,
        priority: 5,
        retry: { max_attempts: 1, strategy: "exponential", initial_delay: 1m, max_delay: 1m },
        timeout: 10m,
        unique_for: 1m,
        scope: "installation",
        state: "active",
        description: { fr: "Renouvellement des abonnements des webhooks chez les fournisseurs avant leur échéance", en: "Renewal of webhook subscriptions at providers before they expire" },
        created_at: time::now(),
        updated_at: time::now()
    }
) END;

-- Interrogation : abonnements d'interrogation dus réservés sous bail à génération
-- (fn::connect_poll_claim), opération de liste du déclencheur appelée page par page,
-- nouveautés rangées et signalées (fn::connect_poll_commit). Lancée chaque minute par sa
-- planification, et tout de suite pour un abonnement neuf (args : { poll }).
IF !record::exists(scheduler_task:⟨connect.poll⟩) THEN (
    CREATE scheduler_task:⟨connect.poll⟩ CONTENT {
        module: "lyxal_connect",
        executor: "handler",
        target: "connect.poll",
        permission: "connect.worker",
        args_schema: { fields: {
            poll: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 128 } }] }
        }, unknown_keys: "reject" },
        queue: scheduler_queue:default,
        priority: 5,
        retry: { max_attempts: 1, strategy: "exponential", initial_delay: 1m, max_delay: 1m },
        timeout: 10m,
        unique_for: 1m,
        scope: "installation",
        state: "active",
        description: { fr: "Interrogation des services extérieurs pour les déclencheurs polling : nouveautés rangées dans la boîte d'arrivée et signalées", en: "Polling of external services for polling triggers: new items stored in the inbox and announced" },
        created_at: time::now(),
        updated_at: time::now()
    }
) END;

-- Catalogue : paquets annoncés par la release enregistrés un par un (plan §17.52), puis
-- connecteurs installés dont un paquet plus récent d'une autre empreinte est enregistré
-- réinstallés (décision L36), un à la fois. Lancée par l'annonce de la release, par un nœud qui
-- démarre et trouve des paquets en attente, et chaque nuit (heures creuses). Une tentative
-- interrompue (arrêt du nœud, nœud d'une autre release) est reprise vite : seuls les paquets en
-- attente sont relus.
IF !record::exists(scheduler_task:⟨connect.catalog_install⟩) THEN (
    CREATE scheduler_task:⟨connect.catalog_install⟩ CONTENT {
        module: "lyxal_connect",
        executor: "handler",
        target: "connect.catalog_install",
        permission: "connect.worker",
        args_schema: NONE,
        queue: scheduler_queue:default,
        priority: 7,
        retry: { max_attempts: 5, strategy: "exponential", initial_delay: 5s, max_delay: 5m },
        timeout: 1h,
        unique_for: 10m,
        scope: "installation",
        state: "active",
        description: { fr: "Enregistrement des paquets de connecteurs de la release, puis réinstallation des connecteurs installés dont un paquet plus récent est enregistré", en: "Registration of the release connector packages, then reinstallation of installed connectors that have a newer registered package" },
        created_at: time::now(),
        updated_at: time::now()
    }
) END;

-- Purge : anciens abonnements recréés par une rotation supprimés au mieux chez le fournisseur à
-- la fin du chevauchement (fn::connect_webhook_previous_due, décision du CTO du 2026-12-02), puis
-- sessions d'autorisation et jetons de publication échus, boîte d'arrivée au-delà de sa
-- conservation, secrets des connexions supprimées et des points d'arrivée retirés restés à
-- détruire, anciens secrets des rotations (fn::connect_purge_due).
IF !record::exists(scheduler_task:⟨connect.purge⟩) THEN (
    CREATE scheduler_task:⟨connect.purge⟩ CONTENT {
        module: "lyxal_connect",
        executor: "handler",
        target: "connect.purge",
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
        description: { fr: "Purge des connecteurs : anciens abonnements des rotations supprimés chez le fournisseur à la fin du chevauchement, sessions d'autorisation et jetons de publication échus, messages reçus au-delà de leur conservation, secrets restés à détruire", en: "Connectors purge: previous subscriptions of rotations deleted at the provider at the end of the overlap, expired authorization sessions and publication tokens, received messages beyond their retention, leftover secrets" },
        created_at: time::now(),
        updated_at: time::now()
    }
) END;
