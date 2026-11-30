-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_connect, thème appels
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:CONNECT_REMOTE_UNAVAILABLE) THEN (
    CREATE error_definition:CONNECT_REMOTE_UNAVAILABLE CONTENT {
        code: "CONNECT_REMOTE_UNAVAILABLE",
        module: "connect",
        domain: "appels",
        category: "dependency",
        severity: "error",
        message: "Remote service unavailable",
        default_language: "fr",
        http_status: 503,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Service extérieur indisponible",
                description: "Le service extérieur est indisponible ou n'a pas répondu à temps.",
                resolution: "Réessayez plus tard."
            },
            en: {
                label: "Remote service unavailable",
                description: "The remote service is unavailable or did not answer in time.",
                resolution: "Try again later."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_REMOTE_RATE_LIMITED) THEN (
    CREATE error_definition:CONNECT_REMOTE_RATE_LIMITED CONTENT {
        code: "CONNECT_REMOTE_RATE_LIMITED",
        module: "connect",
        domain: "appels",
        category: "rate_limit",
        severity: "error",
        message: "Remote service rate limit",
        default_language: "fr",
        http_status: 429,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Débit du service dépassé",
                description: "Le service extérieur limite le débit (détail : retry_after).",
                resolution: "Réessayez après le délai indiqué."
            },
            en: {
                label: "Remote service rate limit",
                description: "The remote service limits the rate (detail: retry_after).",
                resolution: "Try again after the indicated delay."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_REMOTE_REJECTED) THEN (
    CREATE error_definition:CONNECT_REMOTE_REJECTED CONTENT {
        code: "CONNECT_REMOTE_REJECTED",
        module: "connect",
        domain: "appels",
        category: "dependency",
        severity: "error",
        message: "Remote service refused the request",
        default_language: "fr",
        http_status: 502,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Refus du service extérieur",
                description: "Le service extérieur a refusé la requête (détail : status, provider_code).",
                resolution: "Vérifiez les entrées et les droits du compte extérieur."
            },
            en: {
                label: "Remote service refused the request",
                description: "The remote service refused the request (detail: status, provider_code).",
                resolution: "Check the input and the external account rights."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_REMOTE_AUTH_FAILED) THEN (
    CREATE error_definition:CONNECT_REMOTE_AUTH_FAILED CONTENT {
        code: "CONNECT_REMOTE_AUTH_FAILED",
        module: "connect",
        domain: "appels",
        category: "authentication",
        severity: "error",
        message: "Remote service refused the credentials",
        default_language: "fr",
        http_status: 502,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Identifiants refusés par le service",
                description: "Le service extérieur a refusé les identifiants de la connexion.",
                resolution: "Vérifiez la clé ou réautorisez la connexion."
            },
            en: {
                label: "Remote service refused the credentials",
                description: "The remote service refused the connection credentials.",
                resolution: "Check the key or reauthorize the connection."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_RESPONSE_INVALID) THEN (
    CREATE error_definition:CONNECT_RESPONSE_INVALID CONTENT {
        code: "CONNECT_RESPONSE_INVALID",
        module: "connect",
        domain: "appels",
        category: "dependency",
        severity: "error",
        message: "Remote response unreadable",
        default_language: "fr",
        http_status: 502,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Réponse illisible",
                description: "La réponse du service extérieur ne peut pas être lue par le connecteur.",
                resolution: "Réessayez ; si l'erreur persiste, le connecteur doit être corrigé."
            },
            en: {
                label: "Remote response unreadable",
                description: "The remote service response cannot be read by the connector.",
                resolution: "Try again; if the error persists, the connector must be fixed."
            }
        }
    }
) END;
