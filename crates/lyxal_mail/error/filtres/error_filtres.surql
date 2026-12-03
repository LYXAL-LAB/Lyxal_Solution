-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_mail, thème filtres Sieve (lot 10)
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:MAIL_SIEVE_SCRIPT_NOT_FOUND) THEN (
    CREATE error_definition:MAIL_SIEVE_SCRIPT_NOT_FOUND CONTENT {
        code: "MAIL_SIEVE_SCRIPT_NOT_FOUND",
        module: "mail",
        domain: "sieve",
        category: "not_found",
        severity: "error",
        message: "Sieve script not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Script de filtrage introuvable",
                description: "Ce script n'existe pas ou n'est pas visible.",
                resolution: "Vérifiez le nom ou l'identifiant du script."
            },
            en: {
                label: "Sieve script not found",
                description: "This script does not exist or is not visible.",
                resolution: "Check the script name or identifier."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SIEVE_SCRIPT_EXISTS) THEN (
    CREATE error_definition:MAIL_SIEVE_SCRIPT_EXISTS CONTENT {
        code: "MAIL_SIEVE_SCRIPT_EXISTS",
        module: "mail",
        domain: "sieve",
        category: "conflict",
        severity: "error",
        message: "Sieve script name already used",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Nom de script déjà pris",
                description: "Un autre script du compte porte déjà ce nom (sans tenir compte de la casse).",
                resolution: "Choisissez un autre nom."
            },
            en: {
                label: "Script name already used",
                description: "Another script of the account already has this name (case-insensitive).",
                resolution: "Choose another name."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SIEVE_SCRIPT_ACTIVE) THEN (
    CREATE error_definition:MAIL_SIEVE_SCRIPT_ACTIVE CONTENT {
        code: "MAIL_SIEVE_SCRIPT_ACTIVE",
        module: "mail",
        domain: "sieve",
        category: "conflict",
        severity: "error",
        message: "Active Sieve script cannot be deleted",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Script actif",
                description: "Le script actif du compte ne peut pas être supprimé.",
                resolution: "Désactivez-le ou activez-en un autre, puis supprimez-le."
            },
            en: {
                label: "Active script",
                description: "The active script of the account cannot be deleted.",
                resolution: "Deactivate it or activate another one, then delete it."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SIEVE_SCRIPT_LIMIT) THEN (
    CREATE error_definition:MAIL_SIEVE_SCRIPT_LIMIT CONTENT {
        code: "MAIL_SIEVE_SCRIPT_LIMIT",
        module: "mail",
        domain: "sieve",
        category: "business",
        severity: "error",
        message: "Too many Sieve scripts",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Trop de scripts",
                description: "Le nombre de scripts permis pour le compte est atteint.",
                resolution: "Supprimez un script inutile."
            },
            en: {
                label: "Too many scripts",
                description: "The number of scripts allowed for the account has been reached.",
                resolution: "Delete a script you no longer need."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SIEVE_SCRIPT_TOO_LARGE) THEN (
    CREATE error_definition:MAIL_SIEVE_SCRIPT_TOO_LARGE CONTENT {
        code: "MAIL_SIEVE_SCRIPT_TOO_LARGE",
        module: "mail",
        domain: "sieve",
        category: "validation",
        severity: "error",
        message: "Sieve script too large",
        default_language: "fr",
        http_status: 413,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Script trop grand",
                description: "Le script dépasse la taille permise par l'organisation.",
                resolution: "Raccourcissez le script."
            },
            en: {
                label: "Script too large",
                description: "The script exceeds the size allowed by the organization.",
                resolution: "Shorten the script."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SIEVE_SPACE_EXCEEDED) THEN (
    CREATE error_definition:MAIL_SIEVE_SPACE_EXCEEDED CONTENT {
        code: "MAIL_SIEVE_SPACE_EXCEEDED",
        module: "mail",
        domain: "sieve",
        category: "business",
        severity: "error",
        message: "Sieve script space exceeded",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Espace des scripts épuisé",
                description: "Le volume total des scripts du compte dépasserait la limite de l'organisation.",
                resolution: "Supprimez ou raccourcissez des scripts."
            },
            en: {
                label: "Script space exceeded",
                description: "The total size of the account's scripts would exceed the organization's limit.",
                resolution: "Delete or shorten scripts."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SIEVE_NAME_INVALID) THEN (
    CREATE error_definition:MAIL_SIEVE_NAME_INVALID CONTENT {
        code: "MAIL_SIEVE_NAME_INVALID",
        module: "mail",
        domain: "sieve",
        category: "validation",
        severity: "error",
        message: "Invalid Sieve script name",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Nom de script invalide",
                description: "Le nom est vide, trop long (128 caractères au plus), contient un caractère de contrôle ou est réservé (vacation).",
                resolution: "Choisissez un autre nom."
            },
            en: {
                label: "Invalid script name",
                description: "The name is empty, too long (128 characters at most), contains a control character or is reserved (vacation).",
                resolution: "Choose another name."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SIEVE_SCRIPT_INVALID) THEN (
    CREATE error_definition:MAIL_SIEVE_SCRIPT_INVALID CONTENT {
        code: "MAIL_SIEVE_SCRIPT_INVALID",
        module: "mail",
        domain: "sieve",
        category: "validation",
        severity: "error",
        message: "Invalid Sieve script",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Script invalide",
                description: "Le script ne compile pas, ou ne compile plus et ne peut pas être activé.",
                resolution: "Corrigez le script à la ligne indiquée et enregistrez-le de nouveau."
            },
            en: {
                label: "Invalid script",
                description: "The script does not compile, or no longer compiles and cannot be activated.",
                resolution: "Fix the script at the reported line and save it again."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SIEVE_VERSION_CONFLICT) THEN (
    CREATE error_definition:MAIL_SIEVE_VERSION_CONFLICT CONTENT {
        code: "MAIL_SIEVE_VERSION_CONFLICT",
        module: "mail",
        domain: "sieve",
        category: "conflict",
        severity: "error",
        message: "Sieve script changed meanwhile",
        default_language: "fr",
        http_status: 409,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Script modifié entre-temps",
                description: "Le script a été modifié depuis sa lecture.",
                resolution: "Relisez le script puis enregistrez de nouveau vos changements."
            },
            en: {
                label: "Script changed meanwhile",
                description: "The script has been changed since it was read.",
                resolution: "Read the script again, then save your changes again."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SIEVE_REDIRECT_FORBIDDEN) THEN (
    CREATE error_definition:MAIL_SIEVE_REDIRECT_FORBIDDEN CONTENT {
        code: "MAIL_SIEVE_REDIRECT_FORBIDDEN",
        module: "mail",
        domain: "sieve",
        category: "authorization",
        severity: "error",
        message: "External redirect forbidden",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Redirection extérieure interdite",
                description: "L'organisation n'autorise pas la redirection d'un message par un script vers une adresse hors des domaines de l'installation.",
                resolution: "Redirigez vers une adresse de l'installation, ou demandez à l'administrateur d'ouvrir la redirection extérieure."
            },
            en: {
                label: "External redirect forbidden",
                description: "The organization does not allow a script to redirect a message to an address outside the installation's domains.",
                resolution: "Redirect to an address of the installation, or ask the administrator to allow external redirects."
            }
        }
    }
) END;
