-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- ERREURS : invitations
-- MODULE  : lyxal_calendar
-- ============================================================================

IF !record::exists(error_definition:CALENDAR_MESSAGE_LIMIT) THEN (
    CREATE error_definition:CALENDAR_MESSAGE_LIMIT CONTENT {
        code: "CALENDAR_MESSAGE_LIMIT",
        module: "calendar",
        domain: "invitations",
        category: "rate_limit",
        severity: "warning",
        message: "Daily invitation limit reached",
        default_language: "fr",
        http_status: 507,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Trop d'invitations",
                description: "Vous avez atteint le nombre maximal d'invitations de la journée.",
                resolution: "Réessayez demain ou invitez moins de personnes."
            },
            en: {
                label: "Too many invitations",
                description: "You reached the maximum number of invitations of the day.",
                resolution: "Try again tomorrow or invite fewer people."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_SCHEDULE_CONFLICT) THEN (
    CREATE error_definition:CALENDAR_SCHEDULE_CONFLICT CONTENT {
        code: "CALENDAR_SCHEDULE_CONFLICT",
        module: "calendar",
        domain: "invitations",
        category: "conflict",
        severity: "warning",
        message: "Meeting already present in another calendar",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Réunion déjà présente",
                description: "Cette réunion est déjà dans un autre de vos agendas.",
                resolution: "Déplacez-la au lieu de la copier."
            },
            en: {
                label: "Meeting already present",
                description: "This meeting is already in another of your calendars.",
                resolution: "Move it instead of copying it."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_MESSAGE_NOT_FOUND) THEN (
    CREATE error_definition:CALENDAR_MESSAGE_NOT_FOUND CONTENT {
        code: "CALENDAR_MESSAGE_NOT_FOUND",
        module: "calendar",
        domain: "invitations",
        category: "not_found",
        severity: "warning",
        message: "Invitation message not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Message introuvable",
                description: "Ce message d'invitation n'existe pas ou n'existe plus.",
                resolution: "Actualisez votre agenda."
            },
            en: {
                label: "Message not found",
                description: "This invitation message does not exist or no longer exists.",
                resolution: "Refresh your calendar."
            }
        }
    }
) END;
