-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- ERREURS : imports
-- MODULE  : lyxal_contacts
-- ============================================================================

IF !record::exists(error_definition:CONTACTS_IMPORT_NOT_FOUND) THEN (
    CREATE error_definition:CONTACTS_IMPORT_NOT_FOUND CONTENT {
        code: "CONTACTS_IMPORT_NOT_FOUND",
        module: "contacts",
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

IF !record::exists(error_definition:CONTACTS_IMPORT_BUSY) THEN (
    CREATE error_definition:CONTACTS_IMPORT_BUSY CONTENT {
        code: "CONTACTS_IMPORT_BUSY",
        module: "contacts",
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
                description: "Un autre de vos imports de contacts n'est pas fini.",
                resolution: "Attendez sa fin, puis recommencez."
            },
            en: {
                label: "Import already running",
                description: "Another of your contact imports is not finished.",
                resolution: "Wait for it to finish, then try again."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_IMPORT_TOO_LARGE) THEN (
    CREATE error_definition:CONTACTS_IMPORT_TOO_LARGE CONTENT {
        code: "CONTACTS_IMPORT_TOO_LARGE",
        module: "contacts",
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
                description: "Le fichier dépasse 20 Mio ou 10 000 contacts.",
                resolution: "Importez-le en plusieurs fichiers."
            },
            en: {
                label: "File too large",
                description: "The file exceeds 20 MiB or 10,000 contacts.",
                resolution: "Import it as several files."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_IMPORT_UNREADABLE) THEN (
    CREATE error_definition:CONTACTS_IMPORT_UNREADABLE CONTENT {
        code: "CONTACTS_IMPORT_UNREADABLE",
        module: "contacts",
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
                description: "Ce fichier ne contient aucun contact au format vCard (.vcf).",
                resolution: "Exportez-le de nouveau depuis l'ancien logiciel, sans compression."
            },
            en: {
                label: "File not readable",
                description: "This file has no contact in vCard (.vcf) format.",
                resolution: "Export it again from the former application, without compression."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_IMPORT_ITEM_INVALID) THEN (
    CREATE error_definition:CONTACTS_IMPORT_ITEM_INVALID CONTENT {
        code: "CONTACTS_IMPORT_ITEM_INVALID",
        module: "contacts",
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
                label: "Contact illisible",
                description: "Cet élément du fichier est mal formé ; les autres ne sont pas touchés.",
                resolution: "Recréez-le à la main, ou exportez-le de nouveau."
            },
            en: {
                label: "Contact not readable",
                description: "This item of the file is malformed; the others are not affected.",
                resolution: "Create it by hand, or export it again."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONTACTS_IMPORT_SIMILAR) THEN (
    CREATE error_definition:CONTACTS_IMPORT_SIMILAR CONTENT {
        code: "CONTACTS_IMPORT_SIMILAR",
        module: "contacts",
        domain: "imports",
        category: "conflict",
        severity: "error",
        message: "Import contact looks like another",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Contact semblable",
                description: "Un autre contact du carnet a le même nom et la même adresse électronique.",
                resolution: "Comparez les deux contacts et gardez le bon."
            },
            en: {
                label: "Similar contact",
                description: "Another contact of the address book has the same name and email address.",
                resolution: "Compare both contacts and keep the right one."
            }
        }
    }
) END;
