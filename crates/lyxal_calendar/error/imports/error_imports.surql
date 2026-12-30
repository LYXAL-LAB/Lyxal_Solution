-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- ERREURS : imports
-- MODULE  : lyxal_calendar
-- ============================================================================

IF !record::exists(error_definition:CALENDAR_IMPORT_NOT_FOUND) THEN (
    CREATE error_definition:CALENDAR_IMPORT_NOT_FOUND CONTENT {
        code: "CALENDAR_IMPORT_NOT_FOUND",
        module: "calendar",
        domain: "imports",
        category: "not_found",
        severity: "error",
        message: "Import not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Import introuvable",
                description: "Cet import n'existe pas, ou son suivi a plus de 30 jours.",
                resolution: "Remettez le fichier si besoin : rien n'est importé deux fois."
            },
            en: {
                label: "Import not found",
                description: "This import does not exist, or its report is more than 30 days old.",
                resolution: "Send the file again if needed: nothing is imported twice."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_IMPORT_BUSY) THEN (
    CREATE error_definition:CALENDAR_IMPORT_BUSY CONTENT {
        code: "CALENDAR_IMPORT_BUSY",
        module: "calendar",
        domain: "imports",
        category: "conflict",
        severity: "error",
        message: "Another import is running",
        default_language: "fr",
        http_status: 409,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Import déjà en cours",
                description: "Un autre de vos imports d'agenda n'est pas fini.",
                resolution: "Attendez sa fin, puis recommencez."
            },
            en: {
                label: "Import already running",
                description: "Another of your calendar imports is not finished.",
                resolution: "Wait for it to finish, then try again."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_IMPORT_TOO_LARGE) THEN (
    CREATE error_definition:CALENDAR_IMPORT_TOO_LARGE CONTENT {
        code: "CALENDAR_IMPORT_TOO_LARGE",
        module: "calendar",
        domain: "imports",
        category: "validation",
        severity: "error",
        message: "Import file too large",
        default_language: "fr",
        http_status: 413,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Fichier trop grand",
                description: "Le fichier dépasse 20 Mio ou 10 000 événements ou tâches.",
                resolution: "Importez-le en plusieurs fichiers."
            },
            en: {
                label: "File too large",
                description: "The file exceeds 20 MiB or 10,000 events or tasks.",
                resolution: "Import it as several files."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_IMPORT_UNREADABLE) THEN (
    CREATE error_definition:CALENDAR_IMPORT_UNREADABLE CONTENT {
        code: "CALENDAR_IMPORT_UNREADABLE",
        module: "calendar",
        domain: "imports",
        category: "validation",
        severity: "error",
        message: "Import file not readable",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Fichier illisible",
                description: "Ce fichier ne contient aucun agenda au format iCalendar (.ics).",
                resolution: "Exportez-le de nouveau depuis l'ancien logiciel, sans compression."
            },
            en: {
                label: "File not readable",
                description: "This file has no event in iCalendar (.ics) format.",
                resolution: "Export it again from the former application, without compression."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_IMPORT_ITEM_INVALID) THEN (
    CREATE error_definition:CALENDAR_IMPORT_ITEM_INVALID CONTENT {
        code: "CALENDAR_IMPORT_ITEM_INVALID",
        module: "calendar",
        domain: "imports",
        category: "validation",
        severity: "error",
        message: "Import item not valid",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Événement illisible",
                description: "Cet élément du fichier est mal formé ; les autres ne sont pas touchés.",
                resolution: "Recréez-le à la main, ou exportez-le de nouveau."
            },
            en: {
                label: "Event not readable",
                description: "This item of the file is malformed; the others are not affected.",
                resolution: "Create it by hand, or export it again."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_IMPORT_METHOD) THEN (
    CREATE error_definition:CALENDAR_IMPORT_METHOD CONTENT {
        code: "CALENDAR_IMPORT_METHOD",
        module: "calendar",
        domain: "imports",
        category: "validation",
        severity: "error",
        message: "Import file is a meeting message",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Réponse ou annulation",
                description: "Ce fichier est une réponse, une annulation ou une proposition d'invitation, pas un agenda : il n'est pas importé.",
                resolution: "Ouvrez-le depuis le courrier qui l'a apporté."
            },
            en: {
                label: "Reply or cancellation",
                description: "This file is a reply, a cancellation or a proposal for a meeting, not a calendar: it is not imported.",
                resolution: "Open it from the email that brought it."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_IMPORT_MEETING) THEN (
    CREATE error_definition:CALENDAR_IMPORT_MEETING CONTENT {
        code: "CALENDAR_IMPORT_MEETING",
        module: "calendar",
        domain: "imports",
        category: "conflict",
        severity: "error",
        message: "Import does not replace a managed meeting",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Réunion gardée",
                description: "Cette réunion est gérée ici : l'import ne la remplace pas, car ses participants ont été prévenus de la version actuelle.",
                resolution: "Modifiez la réunion dans l'agenda."
            },
            en: {
                label: "Meeting kept",
                description: "This meeting is managed here: the import does not replace it, because its attendees were told about the current version.",
                resolution: "Change the meeting in the calendar."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_IMPORT_ATTENDEES) THEN (
    CREATE error_definition:CALENDAR_IMPORT_ATTENDEES CONTENT {
        code: "CALENDAR_IMPORT_ATTENDEES",
        module: "calendar",
        domain: "imports",
        category: "validation",
        severity: "error",
        message: "Import item has too many attendees",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Trop de participants",
                description: "Cette réunion a trop de participants pour être rangée.",
                resolution: "Recréez-la avec moins de participants."
            },
            en: {
                label: "Too many attendees",
                description: "This meeting has too many attendees to be stored.",
                resolution: "Create it again with fewer attendees."
            }
        }
    }
) END;
