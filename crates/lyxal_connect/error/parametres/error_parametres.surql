-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_connect, thème parametres
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:CONNECT_INVALID_PARAMETERS) THEN (
    CREATE error_definition:CONNECT_INVALID_PARAMETERS CONTENT {
        code: "CONNECT_INVALID_PARAMETERS",
        module: "connect",
        domain: "parametres",
        category: "validation",
        severity: "error",
        message: "Invalid parameters",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Paramètres invalides",
                description: "Les paramètres fournis ne respectent pas le format attendu (détail par champ : fields).",
                resolution: "Corrigez les champs signalés."
            },
            en: {
                label: "Invalid parameters",
                description: "The supplied parameters do not match the expected format (per-field detail: fields).",
                resolution: "Fix the reported fields."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_INPUT_INVALID) THEN (
    CREATE error_definition:CONNECT_INPUT_INVALID CONTENT {
        code: "CONNECT_INPUT_INVALID",
        module: "connect",
        domain: "parametres",
        category: "validation",
        severity: "error",
        message: "Operation input invalid",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Entrées de l'opération invalides",
                description: "Les entrées ne respectent pas le schéma de l'opération du connecteur (détail par champ : fields).",
                resolution: "Corrigez les entrées signalées."
            },
            en: {
                label: "Operation input invalid",
                description: "The input does not match the connector operation schema (per-field detail: fields).",
                resolution: "Fix the reported input fields."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_USAGE_RANGE_INVALID) THEN (
    CREATE error_definition:CONNECT_USAGE_RANGE_INVALID CONTENT {
        code: "CONNECT_USAGE_RANGE_INVALID",
        module: "connect",
        domain: "parametres",
        category: "validation",
        severity: "error",
        message: "Usage period invalid",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Période des compteurs invalide",
                description: "La période demandée commence après sa fin ou dépasse 400 jours (max_days).",
                resolution: "Demandez une période de 400 jours au plus, dont le début précède la fin."
            },
            en: {
                label: "Usage period invalid",
                description: "The requested period starts after its end or exceeds 400 days (max_days).",
                resolution: "Request a period of 400 days at most, whose start precedes its end."
            }
        }
    }
) END;
