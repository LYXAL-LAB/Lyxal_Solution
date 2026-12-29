-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- ERREURS : synchronisation
-- MODULE  : lyxal_calendar
-- ============================================================================

IF !record::exists(error_definition:CALENDAR_SYNC_TOKEN_EXPIRED) THEN (
    CREATE error_definition:CALENDAR_SYNC_TOKEN_EXPIRED CONTENT {
        code: "CALENDAR_SYNC_TOKEN_EXPIRED",
        module: "calendar",
        domain: "synchronisation",
        category: "conflict",
        severity: "error",
        message: "Synchronisation token expired",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Synchronisation à refaire",
                description: "Le point de reprise est trop ancien ou d'une autre époque de l'agenda.",
                resolution: "Relancez une synchronisation complète."
            },
            en: {
                label: "Full synchronisation needed",
                description: "The resume point is too old or from another epoch of the calendar.",
                resolution: "Run a full synchronisation."
            }
        }
    }
) END;
