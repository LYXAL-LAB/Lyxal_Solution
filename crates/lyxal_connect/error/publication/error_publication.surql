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
        message: "Forbidden statement in a connector SurrealQL file",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Instruction interdite dans un fichier SurrealQL du connecteur",
                description: "Un fichier SurrealQL du paquet (functions/*.surql) contient une instruction ou une fonction hors de la liste blanche (détail : règle, fichier et ligne).",
                resolution: "Retirez l'instruction signalée : les fonctions propres d'un connecteur sont pures (CONNECTORS.md)."
            },
            en: {
                label: "Forbidden statement in a connector SurrealQL file",
                description: "A SurrealQL file of the package (functions/*.surql) contains a statement or function outside the allow list (detail: rule, file and line).",
                resolution: "Remove the reported statement: a connector's own functions are pure (CONNECTORS.md)."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_PACKAGE_INVALID) THEN (
    CREATE error_definition:CONNECT_PACKAGE_INVALID CONTENT {
        code: "CONNECT_PACKAGE_INVALID",
        module: "connect",
        domain: "publication",
        category: "validation",
        severity: "error",
        message: "Connector package refused",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Paquet de connecteur refusé",
                description: "Le paquet ne respecte pas le format (disposition des fichiers, JSON fermé, déclaration d'une opération, taille) ; détail : règle, fichier et ligne.",
                resolution: "Corrigez le fichier signalé (CONNECTORS.md) puis republiez le paquet."
            },
            en: {
                label: "Connector package refused",
                description: "The package does not follow the format (file layout, closed JSON, operation declaration, size); detail: rule, file and line.",
                resolution: "Fix the reported file (CONNECTORS.md) and publish the package again."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_OPERATION_DECLARATION_INVALID) THEN (
    CREATE error_definition:CONNECT_OPERATION_DECLARATION_INVALID CONTENT {
        code: "CONNECT_OPERATION_DECLARATION_INVALID",
        module: "connect",
        domain: "publication",
        category: "validation",
        severity: "error",
        message: "Operation declaration refused",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Déclaration d'opération refusée",
                description: "La déclaration HTTP d'une opération est refusée à l'installation (champ, liaison, style de pagination ou d'erreur, corps) ; détail par champ.",
                resolution: "Corrigez la déclaration de l'opération dans services/<service>.json (CONNECTORS.md)."
            },
            en: {
                label: "Operation declaration refused",
                description: "The HTTP declaration of an operation is refused at installation (field, binding, pagination or error style, body); detail per field.",
                resolution: "Fix the operation declaration in services/<service>.json (CONNECTORS.md)."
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
