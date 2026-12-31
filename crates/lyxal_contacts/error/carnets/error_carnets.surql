-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- ERREURS : carnets
-- MODULE  : lyxal_contacts
-- ============================================================================

IF !record::exists(error_definition:CONTACTS_NOT_FOUND) THEN (
    CREATE error_definition:CONTACTS_NOT_FOUND CONTENT {
        code: "CONTACTS_NOT_FOUND",
        module: "contacts",
        domain: "carnets",
        category: "not_found",
        severity: "error",
        message: "Address book not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Carnet introuvable",
                description: "Ce carnet n'existe pas ou n'est pas visible de votre session.",
                resolution: "Vérifiez le carnet choisi."
            },
            en: {
                label: "Address book not found",
                description: "This address book does not exist or is not visible to your session.",
                resolution: "Check the selected address book."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_KEY_EXISTS) THEN (
    CREATE error_definition:CONTACTS_KEY_EXISTS CONTENT {
        code: "CONTACTS_KEY_EXISTS",
        module: "contacts",
        domain: "carnets",
        category: "conflict",
        severity: "error",
        message: "Address book URL already in use",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Adresse déjà prise",
                description: "Un de vos carnets a déjà cette adresse.",
                resolution: "Choisissez une autre adresse."
            },
            en: {
                label: "Address already in use",
                description: "One of your address books already has this address.",
                resolution: "Choose another address."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_BOOK_LIMIT) THEN (
    CREATE error_definition:CONTACTS_BOOK_LIMIT CONTENT {
        code: "CONTACTS_BOOK_LIMIT",
        module: "contacts",
        domain: "carnets",
        category: "business",
        severity: "error",
        message: "Address book limit reached",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Trop de carnets",
                description: "Le nombre maximal de carnets par personne est atteint.",
                resolution: "Supprimez un carnet ou demandez une limite plus haute."
            },
            en: {
                label: "Too many address books",
                description: "The maximum number of address books per person is reached.",
                resolution: "Delete an address book or ask for a higher limit."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_OWNER_PRESENT) THEN (
    CREATE error_definition:CONTACTS_OWNER_PRESENT CONTENT {
        code: "CONTACTS_OWNER_PRESENT",
        module: "contacts",
        domain: "carnets",
        category: "conflict",
        severity: "error",
        message: "Address book owner still present",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Propriétaire présent",
                description: "Le propriétaire de ce carnet est encore dans l'organisation.",
                resolution: "Demandez-lui de partager son carnet."
            },
            en: {
                label: "Owner present",
                description: "The owner of this address book is still in the organization.",
                resolution: "Ask them to share it."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_BOOK_NOT_EMPTY) THEN (
    CREATE error_definition:CONTACTS_BOOK_NOT_EMPTY CONTENT {
        code: "CONTACTS_BOOK_NOT_EMPTY",
        module: "contacts",
        domain: "carnets",
        category: "conflict",
        severity: "error",
        message: "Address book not empty",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Carnet non vide",
                description: "Ce carnet contient encore des contacts.",
                resolution: "Confirmez leur suppression, ou déplacez-les."
            },
            en: {
                label: "Address book not empty",
                description: "This address book still has contacts.",
                resolution: "Confirm their deletion, or move them."
            }
        }
    }
) END;
