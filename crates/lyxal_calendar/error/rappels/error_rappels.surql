-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- ERREURS : rappels
-- MODULE  : lyxal_calendar
-- ============================================================================

IF !record::exists(error_definition:CALENDAR_REMINDERS_DISABLED) THEN (
    CREATE error_definition:CALENDAR_REMINDERS_DISABLED CONTENT {
        code: "CALENDAR_REMINDERS_DISABLED",
        module: "calendar",
        domain: "reminders",
        category: "authorization",
        severity: "error",
        message: "Reminders are disabled in this organization",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Rappels désactivés",
                description: "Votre organisation ne permet pas les rappels d'agenda.",
                resolution: "Demandez à un administrateur de les permettre dans les réglages des agendas."
            },
            en: {
                label: "Reminders disabled",
                description: "Your organization does not allow calendar reminders.",
                resolution: "Ask an administrator to allow them in the calendar settings."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_ALARM_STALE) THEN (
    CREATE error_definition:CALENDAR_ALARM_STALE CONTENT {
        code: "CALENDAR_ALARM_STALE",
        module: "calendar",
        domain: "reminders",
        category: "conflict",
        severity: "warning",
        message: "The event changed while its reminders were being read",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Rappel périmé",
                description: "L'événement a changé, ou un autre serveur s'occupe de ses rappels.",
                resolution: "Rien à faire : ses rappels sont examinés de nouveau."
            },
            en: {
                label: "Outdated reminder",
                description: "The event changed, or another server is handling its reminders.",
                resolution: "Nothing to do: its reminders are examined again."
            }
        }
    }
) END;
