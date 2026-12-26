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

IF !record::exists(error_definition:CONNECT_DESTINATION_FORBIDDEN) THEN (
    CREATE error_definition:CONNECT_DESTINATION_FORBIDDEN CONTENT {
        code: "CONNECT_DESTINATION_FORBIDDEN",
        module: "connect",
        domain: "appels",
        category: "authorization",
        severity: "error",
        message: "Destination forbidden",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Destination refusée",
                description: "L'adresse appelée n'est pas permise : hôte non déclaré ou non autorisé par les réglages, adresse interne, privée ou réservée, ou adresse non HTTPS. Rien n'a été envoyé.",
                resolution: "Vérifiez l'adresse de la connexion et la liste des hôtes permis."
            },
            en: {
                label: "Destination forbidden",
                description: "The called address is not allowed: host not declared or not allowed by the settings, internal, private or reserved address, or non-HTTPS address. Nothing was sent.",
                resolution: "Check the connection's address and the list of allowed hosts."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_OUTCOME_UNKNOWN) THEN (
    CREATE error_definition:CONNECT_OUTCOME_UNKNOWN CONTENT {
        code: "CONNECT_OUTCOME_UNKNOWN",
        module: "connect",
        domain: "appels",
        category: "timeout",
        severity: "error",
        message: "Write outcome unknown",
        default_language: "fr",
        http_status: 504,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Issue de l'écriture inconnue",
                description: "L'écriture est partie chez le service extérieur sans réponse lisible (coupure, délai, erreur du service) : elle a pu être appliquée. Elle n'est jamais rejouée automatiquement.",
                resolution: "Vérifiez chez le service avant de recommencer, ou utilisez une clé d'idempotence."
            },
            en: {
                label: "Write outcome unknown",
                description: "The write reached the remote service without a readable answer (cut, timeout, service error): it may have been applied. It is never replayed automatically.",
                resolution: "Check at the service before trying again, or use an idempotency key."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_RESPONSE_TOO_LARGE) THEN (
    CREATE error_definition:CONNECT_RESPONSE_TOO_LARGE CONTENT {
        code: "CONNECT_RESPONSE_TOO_LARGE",
        module: "connect",
        domain: "appels",
        category: "dependency",
        severity: "error",
        message: "Remote response too large",
        default_language: "fr",
        http_status: 502,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Réponse trop volumineuse",
                description: "La réponse du service extérieur dépasse la taille permise (4 Mio par défaut), ou la liste des comptes de la personne ne tient pas dans une page.",
                resolution: "Demandez moins d'éléments par page. À la connexion : utilisez une clé d'API du compte voulu, ou une personne qui a moins de comptes."
            },
            en: {
                label: "Remote response too large",
                description: "The remote service's answer exceeds the allowed size (4 MiB by default), or the person's account list does not fit in one page.",
                resolution: "Ask for fewer items per page. When connecting: use an API key of the wanted account, or a person with fewer accounts."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_CANCELLED) THEN (
    CREATE error_definition:CONNECT_CANCELLED CONTENT {
        code: "CONNECT_CANCELLED",
        module: "connect",
        domain: "appels",
        category: "business",
        severity: "error",
        message: "Call cancelled",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Appel annulé",
                description: "L'appel a été arrêté à la demande de l'appelant avant sa fin.",
                resolution: "Relancez l'appel si nécessaire."
            },
            en: {
                label: "Call cancelled",
                description: "The call was stopped at the caller's request before its end.",
                resolution: "Start the call again if needed."
            }
        }
    }
) END;
