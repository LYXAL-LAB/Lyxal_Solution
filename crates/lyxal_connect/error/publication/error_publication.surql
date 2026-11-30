-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_connect, thème publication
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:CONNECT_DEFINITION_FORBIDDEN_STATEMENT) THEN (
    CREATE error_definition:CONNECT_DEFINITION_FORBIDDEN_STATEMENT CONTENT {
        code: "CONNECT_DEFINITION_FORBIDDEN_STATEMENT",
        module: "connect",
        domain: "publication",
        category: "validation",
        severity: "error",
        message: "Forbidden statement in connector file",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Instruction interdite dans le fichier",
                description: "Le fichier du connecteur contient une instruction ou une fonction hors de la liste blanche (détail : règle et ligne).",
                resolution: "Retirez l'instruction signalée : un connecteur ne contient que des fonctions pures (CONNECTORS.md)."
            },
            en: {
                label: "Forbidden statement in connector file",
                description: "The connector file contains a statement or function outside the allow list (detail: rule and line).",
                resolution: "Remove the reported statement: a connector only contains pure functions (CONNECTORS.md)."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_DEFINITION_VERSION_NOT_NEWER) THEN (
    CREATE error_definition:CONNECT_DEFINITION_VERSION_NOT_NEWER CONTENT {
        code: "CONNECT_DEFINITION_VERSION_NOT_NEWER",
        module: "connect",
        domain: "publication",
        category: "conflict",
        severity: "error",
        message: "Version not newer than the one in service",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Version pas plus récente",
                description: "La version publiée doit être plus grande que celle en service pour la même version majeure ; les numéros ne reculent jamais.",
                resolution: "Publiez sous un numéro plus grand (retour arrière : republier un ancien texte sous un nouveau numéro)."
            },
            en: {
                label: "Version not newer",
                description: "The published version must be greater than the one in service for the same major version; numbers never go back.",
                resolution: "Publish under a greater number (rollback: republish an older text under a new number)."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_DEFINITION_PUBLISH_EXPIRED) THEN (
    CREATE error_definition:CONNECT_DEFINITION_PUBLISH_EXPIRED CONTENT {
        code: "CONNECT_DEFINITION_PUBLISH_EXPIRED",
        module: "connect",
        domain: "publication",
        category: "validation",
        severity: "error",
        message: "Publication token expired",
        default_language: "fr",
        http_status: 410,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Jeton de publication échu",
                description: "Le jeton de publication est inconnu, déjà utilisé ou échu (60 secondes).",
                resolution: "Recommencez la publication."
            },
            en: {
                label: "Publication token expired",
                description: "The publication token is unknown, already used or expired (60 seconds).",
                resolution: "Start the publication again."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_DEFINITION_FINGERPRINT_MISMATCH) THEN (
    CREATE error_definition:CONNECT_DEFINITION_FINGERPRINT_MISMATCH CONTENT {
        code: "CONNECT_DEFINITION_FINGERPRINT_MISMATCH",
        module: "connect",
        domain: "publication",
        category: "conflict",
        severity: "error",
        message: "Installed text differs from announced text",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Texte différent de celui annoncé",
                description: "Le connecteur, la version ou l'empreinte du texte installé diffèrent de ceux annoncés à l'ouverture de la publication.",
                resolution: "Recommencez la publication avec le même texte."
            },
            en: {
                label: "Installed text differs from announced text",
                description: "The connector, version or fingerprint of the installed text differ from those announced when the publication was opened.",
                resolution: "Start the publication again with the same text."
            }
        }
    }
) END;
