-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- ERREURS : parametres
-- MODULE  : lyxal_calendar
-- ============================================================================

IF !record::exists(error_definition:CALENDAR_INVALID_PARAMETERS) THEN (
    CREATE error_definition:CALENDAR_INVALID_PARAMETERS CONTENT {
        code: "CALENDAR_INVALID_PARAMETERS",
        module: "calendar",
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
                label: "Paramètres refusés",
                description: "Une valeur est absente, inconnue ou mal formée.",
                resolution: "Corrigez les champs signalés."
            },
            en: {
                label: "Invalid parameters",
                description: "A value is missing, unknown or malformed.",
                resolution: "Fix the reported fields."
            }
        }
    }
) END;
