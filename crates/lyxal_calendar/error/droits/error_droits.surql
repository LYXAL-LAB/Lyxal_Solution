-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- ERREURS : droits
-- MODULE  : lyxal_calendar
-- ============================================================================

IF !record::exists(error_definition:CALENDAR_PERMISSION_DENIED) THEN (
    CREATE error_definition:CALENDAR_PERMISSION_DENIED CONTENT {
        code: "CALENDAR_PERMISSION_DENIED",
        module: "calendar",
        domain: "droits",
        category: "authorization",
        severity: "error",
        message: "Permission denied",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Accès refusé",
                description: "Votre session n'a pas ce droit sur les agendas.",
                resolution: "Demandez l'accès à votre administrateur."
            },
            en: {
                label: "Permission denied",
                description: "Your session does not have this right on calendars.",
                resolution: "Ask your administrator for access."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_WRITE_FORBIDDEN) THEN (
    CREATE error_definition:CALENDAR_WRITE_FORBIDDEN CONTENT {
        code: "CALENDAR_WRITE_FORBIDDEN",
        module: "calendar",
        domain: "droits",
        category: "authorization",
        severity: "error",
        message: "Write forbidden",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Écriture refusée",
                description: "L'écriture a été refusée par les droits ou les règles de la base ; rien n'a été modifié.",
                resolution: "Vérifiez vos droits sur cet agenda."
            },
            en: {
                label: "Write forbidden",
                description: "The write was refused by the database rights or rules; nothing changed.",
                resolution: "Check your rights on this calendar."
            }
        }
    }
) END;
