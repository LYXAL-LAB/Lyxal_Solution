-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- ERREURS : adresses .ics
-- MODULE  : lyxal_calendar
-- ============================================================================

IF !record::exists(error_definition:CALENDAR_FEED_NOT_FOUND) THEN (
    CREATE error_definition:CALENDAR_FEED_NOT_FOUND CONTENT {
        code: "CALENDAR_FEED_NOT_FOUND",
        module: "calendar",
        domain: "feeds",
        category: "not_found",
        severity: "error",
        message: "Calendar address not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Adresse introuvable",
                description: "Cette adresse d'agenda n'existe pas ou ne vaut plus.",
                resolution: "Demandez-en une nouvelle à la personne qui vous l'a donnée."
            },
            en: {
                label: "Address not found",
                description: "This calendar address does not exist or is no longer valid.",
                resolution: "Ask the person who gave it to you for a new one."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_FEED_LIMIT) THEN (
    CREATE error_definition:CALENDAR_FEED_LIMIT CONTENT {
        code: "CALENDAR_FEED_LIMIT",
        module: "calendar",
        domain: "feeds",
        category: "conflict",
        severity: "error",
        message: "Too many calendar addresses",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Trop d'adresses",
                description: "Cet agenda a déjà 10 adresses en cours.",
                resolution: "Coupez-en une qui ne sert plus."
            },
            en: {
                label: "Too many addresses",
                description: "This calendar already has 10 active addresses.",
                resolution: "Revoke one that is no longer used."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_FEED_LEVEL_FORBIDDEN) THEN (
    CREATE error_definition:CALENDAR_FEED_LEVEL_FORBIDDEN CONTENT {
        code: "CALENDAR_FEED_LEVEL_FORBIDDEN",
        module: "calendar",
        domain: "feeds",
        category: "authorization",
        severity: "error",
        message: "This organization does not allow such a calendar address",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Adresse non permise",
                description: "Votre organisation ne laisse pas sortir ce niveau de détail par une adresse d'agenda.",
                resolution: "Choisissez « occupé ou libre », ou demandez à un administrateur de l'ouvrir dans les réglages des agendas."
            },
            en: {
                label: "Address not allowed",
                description: "Your organization does not let this level of detail out through a calendar address.",
                resolution: "Choose busy or free, or ask an administrator to allow it in the calendar settings."
            }
        }
    }
) END;
