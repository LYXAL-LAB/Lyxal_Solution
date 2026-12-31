-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- ERREURS : objets
-- MODULE  : lyxal_calendar
-- ============================================================================

IF !record::exists(error_definition:CALENDAR_OBJECT_NOT_FOUND) THEN (
    CREATE error_definition:CALENDAR_OBJECT_NOT_FOUND CONTENT {
        code: "CALENDAR_OBJECT_NOT_FOUND",
        module: "calendar",
        domain: "objets",
        category: "not_found",
        severity: "error",
        message: "Calendar object not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Événement introuvable",
                description: "Cet événement ou cette tâche n'existe pas dans l'agenda.",
                resolution: "Actualisez l'agenda."
            },
            en: {
                label: "Event not found",
                description: "This event or task does not exist in the calendar.",
                resolution: "Refresh the calendar."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_NAME_EXISTS) THEN (
    CREATE error_definition:CALENDAR_NAME_EXISTS CONTENT {
        code: "CALENDAR_NAME_EXISTS",
        module: "calendar",
        domain: "objets",
        category: "conflict",
        severity: "error",
        message: "Calendar object name already in use",
        default_language: "fr",
        http_status: 412,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Nom déjà pris",
                description: "Un objet porte déjà ce nom dans l'agenda de destination.",
                resolution: "Choisissez un autre nom ou autorisez le remplacement."
            },
            en: {
                label: "Name already in use",
                description: "An object already has this name in the target calendar.",
                resolution: "Choose another name or allow overwriting."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_UID_CONFLICT) THEN (
    CREATE error_definition:CALENDAR_UID_CONFLICT CONTENT {
        code: "CALENDAR_UID_CONFLICT",
        module: "calendar",
        domain: "objets",
        category: "conflict",
        severity: "error",
        message: "UID already in use",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Événement déjà présent",
                description: "Un autre objet de cet agenda porte le même identifiant (UID).",
                resolution: "Modifiez l'objet existant."
            },
            en: {
                label: "Event already present",
                description: "Another object of this calendar has the same identifier (UID).",
                resolution: "Edit the existing object."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_CHANGED) THEN (
    CREATE error_definition:CALENDAR_CHANGED CONTENT {
        code: "CALENDAR_CHANGED",
        module: "calendar",
        domain: "objets",
        category: "conflict",
        severity: "error",
        message: "State changed since it was read",
        default_language: "fr",
        http_status: 412,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Modifié entre-temps",
                description: "L'agenda ou l'objet a changé depuis sa lecture ; rien n'a été écrit.",
                resolution: "Relisez puis recommencez."
            },
            en: {
                label: "Changed meanwhile",
                description: "The calendar or object changed since it was read; nothing was written.",
                resolution: "Read again, then retry."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_COMPONENT_NOT_SUPPORTED) THEN (
    CREATE error_definition:CALENDAR_COMPONENT_NOT_SUPPORTED CONTENT {
        code: "CALENDAR_COMPONENT_NOT_SUPPORTED",
        module: "calendar",
        domain: "objets",
        category: "validation",
        severity: "error",
        message: "Component not supported by this calendar",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Sorte non acceptée",
                description: "Cet agenda n'accepte pas cette sorte d'objet (événement, tâche ou note).",
                resolution: "Choisissez un agenda qui l'accepte."
            },
            en: {
                label: "Kind not accepted",
                description: "This calendar does not accept this kind of object (event, task or note).",
                resolution: "Choose a calendar that accepts it."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_OBJECT_TOO_LARGE) THEN (
    CREATE error_definition:CALENDAR_OBJECT_TOO_LARGE CONTENT {
        code: "CALENDAR_OBJECT_TOO_LARGE",
        module: "calendar",
        domain: "objets",
        category: "business",
        severity: "error",
        message: "Calendar object too large",
        default_language: "fr",
        http_status: 413,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Événement trop volumineux",
                description: "L'objet dépasse la taille maximale.",
                resolution: "Retirez ses pièces jointes."
            },
            en: {
                label: "Event too large",
                description: "The object exceeds the maximum size.",
                resolution: "Remove its attachments."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_OBJECT_LIMIT) THEN (
    CREATE error_definition:CALENDAR_OBJECT_LIMIT CONTENT {
        code: "CALENDAR_OBJECT_LIMIT",
        module: "calendar",
        domain: "objets",
        category: "business",
        severity: "error",
        message: "Calendar object limit reached",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Agenda plein",
                description: "Le nombre maximal d'objets de l'agenda est atteint.",
                resolution: "Créez un autre agenda ou supprimez d'anciens événements."
            },
            en: {
                label: "Calendar full",
                description: "The maximum number of objects of the calendar is reached.",
                resolution: "Create another calendar or delete old events."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_QUOTA_EXCEEDED) THEN (
    CREATE error_definition:CALENDAR_QUOTA_EXCEEDED CONTENT {
        code: "CALENDAR_QUOTA_EXCEEDED",
        module: "calendar",
        domain: "objets",
        category: "business",
        severity: "error",
        message: "Calendar quota exceeded",
        default_language: "fr",
        http_status: 507,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Espace épuisé",
                description: "Le volume maximal de vos agendas est atteint.",
                resolution: "Supprimez d'anciens événements ou demandez un quota plus grand."
            },
            en: {
                label: "Storage exhausted",
                description: "The maximum volume of your calendars is reached.",
                resolution: "Delete old events or ask for a larger quota."
            }
        }
    }
) END;

IF !record::exists(error_definition:CALENDAR_UID_EXISTS) THEN (
    CREATE error_definition:CALENDAR_UID_EXISTS CONTENT {
        code: "CALENDAR_UID_EXISTS",
        module: "calendar",
        domain: "objets",
        category: "conflict",
        severity: "error",
        message: "Event already exists in this account",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Événement déjà présent",
                description: "Un des agendas de ce compte contient déjà cet événement.",
                resolution: "Modifiez l'événement existant."
            },
            en: {
                label: "Event already present",
                description: "One of the calendars of this account already contains this event.",
                resolution: "Edit the existing event."
            }
        }
    }
) END;
