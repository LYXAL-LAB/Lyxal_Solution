-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_connect, thème catalogue
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:CONNECT_DEFINITION_NOT_FOUND) THEN (
    CREATE error_definition:CONNECT_DEFINITION_NOT_FOUND CONTENT {
        code: "CONNECT_DEFINITION_NOT_FOUND",
        module: "connect",
        domain: "catalogue",
        category: "not_found",
        severity: "error",
        message: "Connector not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Connecteur introuvable",
                description: "Aucune version en service de ce connecteur (ou de cette version majeure).",
                resolution: "Vérifiez l'identifiant du connecteur et sa version majeure."
            },
            en: {
                label: "Connector not found",
                description: "No version of this connector (or of this major version) is in service.",
                resolution: "Check the connector identifier and its major version."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_DEFINITION_DISABLED) THEN (
    CREATE error_definition:CONNECT_DEFINITION_DISABLED CONTENT {
        code: "CONNECT_DEFINITION_DISABLED",
        module: "connect",
        domain: "catalogue",
        category: "business",
        severity: "error",
        message: "Connector disabled",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Connecteur désactivé",
                description: "Ce connecteur est désactivé pour l'installation ou pour l'organisation.",
                resolution: "Demandez à l'administrateur de le réactiver."
            },
            en: {
                label: "Connector disabled",
                description: "This connector is disabled for the installation or the organization.",
                resolution: "Ask the administrator to enable it again."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_DEFINITION_INVALID) THEN (
    CREATE error_definition:CONNECT_DEFINITION_INVALID CONTENT {
        code: "CONNECT_DEFINITION_INVALID",
        module: "connect",
        domain: "catalogue",
        category: "validation",
        severity: "error",
        message: "Connector definition invalid",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Définition de connecteur invalide",
                description: "L'en-tête du paquet ne respecte pas le format (champ hors format, opération inconnue, schéma spécial inconnu du binaire ; détail : fields), ou l'installation a été refusée par la base.",
                resolution: "Corrigez le paquet du connecteur (voir CONNECTORS.md) et publiez une nouvelle version."
            },
            en: {
                label: "Connector definition invalid",
                description: "The package header does not match the format (field out of format, unknown operation, special scheme unknown to the binary; detail: fields), or the installation was refused by the database.",
                resolution: "Fix the connector package (see CONNECTORS.md) and publish a new version."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_DEFINITION_INSTALL_REQUIRED) THEN (
    CREATE error_definition:CONNECT_DEFINITION_INSTALL_REQUIRED CONTENT {
        code: "CONNECT_DEFINITION_INSTALL_REQUIRED",
        module: "connect",
        domain: "catalogue",
        category: "business",
        severity: "warning",
        message: "Connector not installed yet",
        default_language: "fr",
        http_status: 409,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Connecteur pas encore installé",
                description: "Le connecteur est au catalogue (paquet enregistré) mais pas encore installé dans cette base : l'hôte l'installe à sa première activation.",
                resolution: "Réessayez : la création d'une connexion ou la réactivation du connecteur l'installe."
            },
            en: {
                label: "Connector not installed yet",
                description: "The connector is in the catalogue (registered package) but not yet installed in this database: the host installs it on first activation.",
                resolution: "Try again: creating a connection or enabling the connector installs it."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_PACKAGE_NOT_FOUND) THEN (
    CREATE error_definition:CONNECT_PACKAGE_NOT_FOUND CONTENT {
        code: "CONNECT_PACKAGE_NOT_FOUND",
        module: "connect",
        domain: "catalogue",
        category: "not_found",
        severity: "error",
        message: "Connector package not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Paquet de connecteur introuvable",
                description: "Aucun paquet enregistré pour ce connecteur (ou cette version majeure).",
                resolution: "Vérifiez l'identifiant du connecteur et sa version majeure dans le catalogue."
            },
            en: {
                label: "Connector package not found",
                description: "No registered package for this connector (or this major version).",
                resolution: "Check the connector identifier and its major version in the catalogue."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_DEFINITION_CHECKSUM_MISMATCH) THEN (
    CREATE error_definition:CONNECT_DEFINITION_CHECKSUM_MISMATCH CONTENT {
        code: "CONNECT_DEFINITION_CHECKSUM_MISMATCH",
        module: "connect",
        domain: "catalogue",
        category: "conflict",
        severity: "error",
        message: "Connector version already published with another content",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Version déjà publiée avec un autre contenu",
                description: "Ce numéro de version existe déjà avec une autre empreinte : une version publiée n'est jamais modifiée.",
                resolution: "Publiez le nouveau contenu sous un numéro plus grand."
            },
            en: {
                label: "Version already published with another content",
                description: "This version number already exists with another fingerprint: a published version is never changed.",
                resolution: "Publish the new content under a greater number."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_OPERATION_NOT_FOUND) THEN (
    CREATE error_definition:CONNECT_OPERATION_NOT_FOUND CONTENT {
        code: "CONNECT_OPERATION_NOT_FOUND",
        module: "connect",
        domain: "catalogue",
        category: "not_found",
        severity: "error",
        message: "Operation not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Opération introuvable",
                description: "L'opération n'existe pas dans la version en service du connecteur de la connexion.",
                resolution: "Vérifiez la désignation <connecteur>@<majeure>/<opération>."
            },
            en: {
                label: "Operation not found",
                description: "The operation does not exist in the in-service version of the connection's connector.",
                resolution: "Check the <connector>@<major>/<operation> designation."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_TRIGGER_NOT_FOUND) THEN (
    CREATE error_definition:CONNECT_TRIGGER_NOT_FOUND CONTENT {
        code: "CONNECT_TRIGGER_NOT_FOUND",
        module: "connect",
        domain: "catalogue",
        category: "not_found",
        severity: "error",
        message: "Trigger not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Déclencheur introuvable",
                description: "Le déclencheur n'existe pas dans les données du connecteur, ou ne convient pas (webhook d'application rattaché à une application, autres à une connexion).",
                resolution: "Vérifiez le déclencheur demandé."
            },
            en: {
                label: "Trigger not found",
                description: "The trigger does not exist in the connector data, or does not fit (application webhook bound to an application, others to a connection).",
                resolution: "Check the requested trigger."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_CATALOG_REGISTERING) THEN (
    CREATE error_definition:CONNECT_CATALOG_REGISTERING CONTENT {
        code: "CONNECT_CATALOG_REGISTERING",
        module: "connect",
        domain: "catalogue",
        category: "dependency",
        severity: "warning",
        message: "Connector catalogue registration in progress",
        default_language: "fr",
        http_status: 503,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Catalogue en cours d'enregistrement",
                description: "Le connecteur fait partie de cette version de Lyxal, mais son paquet n'est pas encore enregistré dans cette base.",
                resolution: "Réessayez dans quelques minutes : l'enregistrement du catalogue se poursuit en arrière-plan."
            },
            en: {
                label: "Catalogue registration in progress",
                description: "The connector is part of this Lyxal release, but its package is not registered in this database yet.",
                resolution: "Try again in a few minutes: the catalogue registration continues in the background."
            }
        }
    }
) END;
