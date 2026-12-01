-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_connect, thème renouvellement
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:CONNECT_REFRESH_IN_PROGRESS) THEN (
    CREATE error_definition:CONNECT_REFRESH_IN_PROGRESS CONTENT {
        code: "CONNECT_REFRESH_IN_PROGRESS",
        module: "connect",
        domain: "renouvellement",
        category: "conflict",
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
        category: "conflict",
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

IF !record::exists(error_definition:CONNECT_SECRET_UNAVAILABLE) THEN (
    CREATE error_definition:CONNECT_SECRET_UNAVAILABLE CONTENT {
        code: "CONNECT_SECRET_UNAVAILABLE",
        module: "connect",
        domain: "renouvellement",
        category: "dependency",
        severity: "error",
        message: "Connection credentials unavailable",
        default_language: "fr",
        http_status: 503,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Identifiants de la connexion indisponibles",
                description: "Le coffre-fort a refusé de lire, d'écrire ou de détruire les identifiants de la connexion (code de lyxal_secrets dans le détail).",
                resolution: "Vérifiez le coffre-fort ; le nettoyage d'une connexion supprimée est repris par la tâche connect.purge."
            },
            en: {
                label: "Connection credentials unavailable",
                description: "The vault refused to read, write or destroy the connection's credentials (lyxal_secrets code in the details).",
                resolution: "Check the vault; the cleanup of a deleted connection is resumed by the connect.purge task."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_REFRESH_FAILED) THEN (
    CREATE error_definition:CONNECT_REFRESH_FAILED CONTENT {
        code: "CONNECT_REFRESH_FAILED",
        module: "connect",
        domain: "renouvellement",
        category: "dependency",
        severity: "error",
        message: "Token renewal failed",
        default_language: "fr",
        http_status: 502,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Renouvellement du jeton en échec",
                description: "Le fournisseur a refusé ou n'a pas pu renouveler le jeton d'accès de la connexion ; l'échec est compté et la connexion est abandonnée après plusieurs jours d'échecs continus.",
                resolution: "Réessayez plus tard ; si l'échec persiste, réautorisez la connexion."
            },
            en: {
                label: "Token renewal failed",
                description: "The provider refused or could not renew the connection's access token; the failure is counted and the connection is abandoned after several days of continuous failures.",
                resolution: "Try again later; if the failure persists, authorize the connection again."
            }
        }
    }
) END;
