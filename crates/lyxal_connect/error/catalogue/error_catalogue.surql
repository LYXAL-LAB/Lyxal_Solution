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
                description: "Les données du connecteur ne respectent pas le format (champ hors format, opération sans ses deux fonctions, schéma spécial inconnu du binaire ; détail : fields).",
                resolution: "Corrigez le fichier du connecteur (voir CONNECTORS.md) et publiez une nouvelle version."
            },
            en: {
                label: "Connector definition invalid",
                description: "The connector data does not match the format (field out of format, operation without its two functions, special scheme unknown to the binary; detail: fields).",
                resolution: "Fix the connector file (see CONNECTORS.md) and publish a new version."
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
