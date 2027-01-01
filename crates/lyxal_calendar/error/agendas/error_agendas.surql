-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- ERREURS : agendas
-- MODULE  : lyxal_calendar
-- ============================================================================

IF !record::exists(error_definition:CALENDAR_NOT_FOUND) THEN (
    CREATE error_definition:CALENDAR_NOT_FOUND CONTENT {
        code: "CALENDAR_NOT_FOUND",
        module: "calendar",
        domain: "agendas",
        category: "not_found",
        severity: "error",
        message: "Calendar not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Agenda introuvable",
                description: "Cet agenda n'existe pas ou n'est pas visible de votre session.",
                resolution: "Vérifiez l'agenda choisi."
            },
            en: {
                label: "Calendar not found",
                description: "This calendar does not exist or is not visible to your session.",
                resolution: "Check the selected calendar."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_KEY_EXISTS) THEN (
    CREATE error_definition:CALENDAR_KEY_EXISTS CONTENT {
        code: "CALENDAR_KEY_EXISTS",
        module: "calendar",
        domain: "agendas",
        category: "conflict",
        severity: "error",
        message: "Calendar address already in use",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Adresse déjà prise",
                description: "Un de vos agendas a déjà cette adresse.",
                resolution: "Choisissez une autre adresse."
            },
            en: {
                label: "Address already in use",
                description: "One of your calendars already has this address.",
                resolution: "Choose another address."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_COLLECTION_LIMIT) THEN (
    CREATE error_definition:CALENDAR_COLLECTION_LIMIT CONTENT {
        code: "CALENDAR_COLLECTION_LIMIT",
        module: "calendar",
        domain: "agendas",
        category: "business",
        severity: "error",
        message: "Calendar limit reached",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Trop d'agendas",
                description: "Le nombre maximal d'agendas par personne est atteint.",
                resolution: "Supprimez un agenda ou demandez une limite plus haute."
            },
            en: {
                label: "Too many calendars",
                description: "The maximum number of calendars per person is reached.",
                resolution: "Delete a calendar or ask for a higher limit."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_OWNER_PRESENT) THEN (
    CREATE error_definition:CALENDAR_OWNER_PRESENT CONTENT {
        code: "CALENDAR_OWNER_PRESENT",
        module: "calendar",
        domain: "agendas",
        category: "conflict",
        severity: "error",
        message: "Calendar owner still present",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Propriétaire présent",
                description: "Le propriétaire de cet agenda est encore dans l'organisation.",
                resolution: "Demandez-lui de partager son agenda."
            },
            en: {
                label: "Owner present",
                description: "The owner of this calendar is still in the organization.",
                resolution: "Ask them to share it."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_NOT_EMPTY) THEN (
    CREATE error_definition:CALENDAR_NOT_EMPTY CONTENT {
        code: "CALENDAR_NOT_EMPTY",
        module: "calendar",
        domain: "agendas",
        category: "conflict",
        severity: "error",
        message: "Calendar not empty",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Agenda non vide",
                description: "Cet agenda contient encore des événements, des tâches ou des notes.",
                resolution: "Videz-le, ou confirmez la suppression de son contenu."
            },
            en: {
                label: "Calendar not empty",
                description: "This calendar still contains events, tasks or notes.",
                resolution: "Empty it, or confirm the deletion of its content."
            }
        }
    }
) END;
