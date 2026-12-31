-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- ERREURS : contacts
-- MODULE  : lyxal_contacts
-- ============================================================================

IF !record::exists(error_definition:CONTACTS_CARD_NOT_FOUND) THEN (
    CREATE error_definition:CONTACTS_CARD_NOT_FOUND CONTENT {
        code: "CONTACTS_CARD_NOT_FOUND",
        module: "contacts",
        domain: "contacts",
        category: "not_found",
        severity: "error",
        message: "Contact not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Contact introuvable",
                description: "Ce contact n'existe pas dans le carnet.",
                resolution: "Actualisez le carnet."
            },
            en: {
                label: "Contact not found",
                description: "This contact does not exist in the address book.",
                resolution: "Refresh the address book."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_NAME_EXISTS) THEN (
    CREATE error_definition:CONTACTS_NAME_EXISTS CONTENT {
        code: "CONTACTS_NAME_EXISTS",
        module: "contacts",
        domain: "contacts",
        category: "conflict",
        severity: "error",
        message: "Contact name already in use",
        default_language: "fr",
        http_status: 412,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Nom déjà pris",
                description: "Un contact porte déjà ce nom dans le carnet de destination.",
                resolution: "Choisissez un autre nom ou autorisez le remplacement."
            },
            en: {
                label: "Name already in use",
                description: "A contact already has this name in the target address book.",
                resolution: "Choose another name or allow overwriting."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_UID_CONFLICT) THEN (
    CREATE error_definition:CONTACTS_UID_CONFLICT CONTENT {
        code: "CONTACTS_UID_CONFLICT",
        module: "contacts",
        domain: "contacts",
        category: "conflict",
        severity: "error",
        message: "UID already in use",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Contact déjà présent",
                description: "Un autre contact de ce carnet porte le même identifiant (UID).",
                resolution: "Modifiez le contact existant."
            },
            en: {
                label: "Contact already present",
                description: "Another contact of this address book has the same identifier (UID).",
                resolution: "Edit the existing contact."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_CHANGED) THEN (
    CREATE error_definition:CONTACTS_CHANGED CONTENT {
        code: "CONTACTS_CHANGED",
        module: "contacts",
        domain: "contacts",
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
                description: "Le carnet ou le contact a changé depuis sa lecture ; rien n'a été écrit.",
                resolution: "Relisez puis recommencez."
            },
            en: {
                label: "Changed meanwhile",
                description: "The address book or contact changed since it was read; nothing was written.",
                resolution: "Read again, then retry."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_CARD_TOO_LARGE) THEN (
    CREATE error_definition:CONTACTS_CARD_TOO_LARGE CONTENT {
        code: "CONTACTS_CARD_TOO_LARGE",
        module: "contacts",
        domain: "contacts",
        category: "business",
        severity: "error",
        message: "Contact too large",
        default_language: "fr",
        http_status: 413,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Contact trop volumineux",
                description: "Le contact dépasse la taille maximale.",
                resolution: "Réduisez sa photo."
            },
            en: {
                label: "Contact too large",
                description: "The contact exceeds the maximum size.",
                resolution: "Reduce its photo."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_CARD_LIMIT) THEN (
    CREATE error_definition:CONTACTS_CARD_LIMIT CONTENT {
        code: "CONTACTS_CARD_LIMIT",
        module: "contacts",
        domain: "contacts",
        category: "business",
        severity: "error",
        message: "Contact limit reached",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Carnet plein",
                description: "Le nombre maximal de contacts du carnet est atteint.",
                resolution: "Créez un autre carnet ou supprimez d'anciens contacts."
            },
            en: {
                label: "Address book full",
                description: "The maximum number of contacts of the address book is reached.",
                resolution: "Create another address book or delete old contacts."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_QUOTA_EXCEEDED) THEN (
    CREATE error_definition:CONTACTS_QUOTA_EXCEEDED CONTENT {
        code: "CONTACTS_QUOTA_EXCEEDED",
        module: "contacts",
        domain: "contacts",
        category: "business",
        severity: "error",
        message: "Address book quota exceeded",
        default_language: "fr",
        http_status: 507,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Espace épuisé",
                description: "Le volume maximal de vos carnets est atteint.",
                resolution: "Supprimez d'anciens contacts ou demandez un quota plus grand."
            },
            en: {
                label: "Storage exhausted",
                description: "The maximum volume of your address books is reached.",
                resolution: "Delete old contacts or ask for a larger quota."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_UID_EXISTS) THEN (
    CREATE error_definition:CONTACTS_UID_EXISTS CONTENT {
        code: "CONTACTS_UID_EXISTS",
        module: "contacts",
        domain: "contacts",
        category: "conflict",
        severity: "error",
        message: "UID already in use in another address book",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Contact déjà présent",
                description: "Un contact d'un de ces carnets porte le même identifiant (UID).",
                resolution: "Modifiez le contact existant."
            },
            en: {
                label: "Contact already present",
                description: "A contact of one of these address books has the same identifier (UID).",
                resolution: "Edit the existing contact."
            }
        }
    }
) END;
