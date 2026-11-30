-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_connect, thème renouvellement
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:CONNECT_REFRESH_IN_PROGRESS) THEN (
    CREATE error_definition:CONNECT_REFRESH_IN_PROGRESS CONTENT {
        code: "CONNECT_REFRESH_IN_PROGRESS",
        module: "connect",
        domain: "renouvellement",
        category: "concurrency",
        severity: "error",
        message: "Token renewal in progress",
        default_language: "fr",
        http_status: 409,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Renouvellement en cours",
                description: "Un autre nœud renouvelle le jeton de cette connexion.",
                resolution: "Attendez quelques secondes puis relisez le secret."
            },
            en: {
                label: "Token renewal in progress",
                description: "Another node is renewing this connection's token.",
                resolution: "Wait a few seconds and read the secret again."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_REFRESH_FENCED) THEN (
    CREATE error_definition:CONNECT_REFRESH_FENCED CONTENT {
        code: "CONNECT_REFRESH_FENCED",
        module: "connect",
        domain: "renouvellement",
        category: "concurrency",
        severity: "error",
        message: "Token renewal reservation lost",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Réservation de renouvellement perdue",
                description: "La réservation du renouvellement a été prise par un autre nœud ou est échue : le résultat n'est pas enregistré.",
                resolution: "Relisez le secret ; un autre nœud a pu renouveler."
            },
            en: {
                label: "Token renewal reservation lost",
                description: "The renewal reservation was taken by another node or expired: the result is not recorded.",
                resolution: "Read the secret again; another node may have renewed it."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_REFRESH_EXHAUSTED) THEN (
    CREATE error_definition:CONNECT_REFRESH_EXHAUSTED CONTENT {
        code: "CONNECT_REFRESH_EXHAUSTED",
        module: "connect",
        domain: "renouvellement",
        category: "business",
        severity: "error",
        message: "Token renewal abandoned",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Renouvellement abandonné",
                description: "Le renouvellement du jeton a échoué sans interruption pendant plusieurs jours : la connexion est en erreur.",
                resolution: "Réautorisez la connexion."
            },
            en: {
                label: "Token renewal abandoned",
                description: "Token renewal failed continuously for several days: the connection is in error.",
                resolution: "Reauthorize the connection."
            }
        }
    }
) END;
