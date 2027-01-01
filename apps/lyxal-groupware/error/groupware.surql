-- ============================================================================
-- MASTER DATA : définitions d'erreurs de l'hôte lyxal-groupware
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- Vérifiées contre le catalogue Rust (src/error.rs) par un test.
-- ============================================================================

IF !record::exists(error_definition:GROUPWARE_CONFIGURATION_INVALID) THEN (
    CREATE error_definition:GROUPWARE_CONFIGURATION_INVALID CONTENT {
        code: "GROUPWARE_CONFIGURATION_INVALID",
        module: "groupware",
        domain: "configuration",
        category: "internal",
        severity: "error",
        message: "Groupware host configuration is invalid",
        default_language: "fr",
        http_status: 500,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Configuration de l'hôte groupware invalide",
                description: "La configuration chargée (fichiers et variables LYXAL_GROUPWARE__*) est absente, illisible ou incohérente : écoutes, limites, délais ou base.",
                resolution: "Corriger la configuration selon le détail du journal."
            },
            en: {
                label: "Invalid groupware host configuration",
                description: "Groupware host configuration is invalid.",
                resolution: "Fix the configuration according to the log detail."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_DATABASE_UNAVAILABLE) THEN (
    CREATE error_definition:GROUPWARE_DATABASE_UNAVAILABLE CONTENT {
        code: "GROUPWARE_DATABASE_UNAVAILABLE",
        module: "groupware",
        domain: "database",
        category: "dependency",
        severity: "error",
        message: "Database is unavailable",
        default_language: "fr",
        http_status: 503,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Base de données indisponible",
                description: "La connexion à SurrealDB ou sa sonde a échoué.",
                resolution: "Vérifier l'adresse, les identifiants et la disponibilité de SurrealDB."
            },
            en: {
                label: "Database unavailable",
                description: "Database is unavailable.",
                resolution: "Check the SurrealDB address, credentials and availability."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_MODULE_INSTALL_FAILED) THEN (
    CREATE error_definition:GROUPWARE_MODULE_INSTALL_FAILED CONTENT {
        code: "GROUPWARE_MODULE_INSTALL_FAILED",
        module: "groupware",
        domain: "modules",
        category: "internal",
        severity: "error",
        message: "A hosted module could not be installed",
        default_language: "fr",
        http_status: 500,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Installation d'un module impossible",
                description: "Le manifeste d'un module hébergé est invalide ou son installation par le runtime a échoué.",
                resolution: "Corriger le module indiqué dans le journal puis redémarrer."
            },
            en: {
                label: "Module installation failed",
                description: "A hosted module could not be installed.",
                resolution: "Fix the module named in the log, then restart."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_BIND_FAILED) THEN (
    CREATE error_definition:GROUPWARE_BIND_FAILED CONTENT {
        code: "GROUPWARE_BIND_FAILED",
        module: "groupware",
        domain: "network",
        category: "internal",
        severity: "error",
        message: "A listening address could not be bound",
        default_language: "fr",
        http_status: 500,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Adresse d'écoute indisponible",
                description: "L'hôte n'a pas pu ouvrir une adresse d'écoute (port de courrier ou port HTTP de santé).",
                resolution: "Vérifier listeners[].bind et http.bind, qu'aucun autre processus n'utilise le port et, pour un port inférieur à 1024, la capacité CAP_NET_BIND_SERVICE."
            },
            en: {
                label: "Address unavailable",
                description: "A listening address could not be bound.",
                resolution: "Check listeners[].bind and http.bind, that no other process uses the port and, below port 1024, the CAP_NET_BIND_SERVICE capability."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_TLS_CERTIFICATE_INVALID) THEN (
    CREATE error_definition:GROUPWARE_TLS_CERTIFICATE_INVALID CONTENT {
        code: "GROUPWARE_TLS_CERTIFICATE_INVALID",
        module: "groupware",
        domain: "tls",
        category: "internal",
        severity: "error",
        message: "A TLS certificate could not be loaded",
        default_language: "fr",
        http_status: 500,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Certificat TLS invalide",
                description: "Un certificat déclaré dans la section [tls] est illisible, invalide, ne couvre pas le nom pour lequel il est déclaré ou ne correspond pas à sa clé, ou bien le fichier de clé est lisible par le groupe ou les autres comptes. Au démarrage, l'hôte s'arrête ; au rechargement, l'ancien certificat reste en service et la santé passe à « dégradé ».",
                resolution: "Corriger le fichier indiqué dans le journal (chaîne PEM, clé non chiffrée, droits 0600 sur la clé) ; il est relu automatiquement."
            },
            en: {
                label: "Invalid TLS certificate",
                description: "A TLS certificate could not be loaded.",
                resolution: "Fix the file named in the log (PEM chain, unencrypted key, mode 0600 on the key); it is reloaded automatically."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_MASTER_KEY_MISSING) THEN (
    CREATE error_definition:GROUPWARE_MASTER_KEY_MISSING CONTENT {
        code: "GROUPWARE_MASTER_KEY_MISSING",
        module: "groupware",
        domain: "secrets",
        category: "internal",
        severity: "error",
        message: "An encrypted bucket exists: the vault master key is required",
        default_language: "fr",
        http_status: 500,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Clé maîtresse du coffre-fort absente",
                description: "Un bucket chiffré existe dans la base (le courrier en crée un par organisation), mais aucune clé maîtresse du coffre-fort n'est configurée : ses fichiers ne pourraient être ni écrits ni lus. L'hôte s'arrête après l'installation des modules, sans rien démarrer.",
                resolution: "Fournir la clé maîtresse de lyxal-server : variable LYXAL_GROUPWARE__SECRETS__MASTER_KEY (même valeur que LYXAL__SECRETS__MASTER_KEY) et secrets.master_key_id."
            },
            en: {
                label: "Vault master key missing",
                description: "An encrypted bucket exists: the vault master key is required.",
                resolution: "Provide the lyxal-server master key: LYXAL_GROUPWARE__SECRETS__MASTER_KEY (same value as LYXAL__SECRETS__MASTER_KEY) and secrets.master_key_id."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_APPLICATION_KEY_MISSING) THEN (
    CREATE error_definition:GROUPWARE_APPLICATION_KEY_MISSING CONTENT {
        code: "GROUPWARE_APPLICATION_KEY_MISSING",
        module: "groupware",
        domain: "auth",
        category: "internal",
        severity: "error",
        message: "A listener or DAV needs application passwords: the application key is required",
        default_language: "fr",
        http_status: 500,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Clé applicative absente",
                description: "Une écoute submission, imap, pop3 ou managesieve est déclarée, ou [dav] est actif, mais la clé applicative de lyxal-server n'est pas fournie : les mots de passe d'application ne peuvent pas être vérifiés. L'hôte refuse de démarrer.",
                resolution: "Fournir la clé applicative de lyxal-server : variable LYXAL_GROUPWARE__CRYPTO__APPLICATION_KEY (même valeur que LYXAL__CRYPTO__APPLICATION_KEY) et crypto.application_key_id, ou retirer ces écoutes et couper [dav]."
            },
            en: {
                label: "Application key missing",
                description: "A submission, imap, pop3 or managesieve listener is declared, or [dav] is enabled: the application key is required to verify application passwords.",
                resolution: "Provide the lyxal-server application key: LYXAL_GROUPWARE__CRYPTO__APPLICATION_KEY (same value as LYXAL__CRYPTO__APPLICATION_KEY) and crypto.application_key_id, or remove these listeners and disable [dav]."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_DNS_UNAVAILABLE) THEN (
    CREATE error_definition:GROUPWARE_DNS_UNAVAILABLE CONTENT {
        code: "GROUPWARE_DNS_UNAVAILABLE",
        module: "groupware",
        domain: "dns",
        category: "dependency",
        severity: "error",
        message: "The DNS resolver could not be configured",
        default_language: "fr",
        http_status: 500,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Résolveur DNS indisponible",
                description: "Une écoute smtp est déclarée, mais le résolveur DNS du nœud ne peut pas être construit : configuration DNS du système illisible (/etc/resolv.conf) ou aucun serveur DNS. Sans DNS, SPF, DKIM et DMARC ne peuvent pas être contrôlés ; l'hôte s'arrête avant de démarrer ses écoutes.",
                resolution: "Corriger /etc/resolv.conf, ou déclarer les serveurs dans la section [dns] (servers = [\"127.0.0.1:53\"]) ; un résolveur récursif local est recommandé."
            },
            en: {
                label: "DNS resolver unavailable",
                description: "The DNS resolver could not be configured.",
                resolution: "Fix /etc/resolv.conf, or list the servers in the [dns] section; a local recursive resolver is recommended."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_SHUTDOWN_SIGNAL_FAILED) THEN (
    CREATE error_definition:GROUPWARE_SHUTDOWN_SIGNAL_FAILED CONTENT {
        code: "GROUPWARE_SHUTDOWN_SIGNAL_FAILED",
        module: "groupware",
        domain: "shutdown",
        category: "internal",
        severity: "error",
        message: "Shutdown signal handler could not be installed",
        default_language: "fr",
        http_status: 500,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Signal d'arrêt indisponible",
                description: "L'hôte n'a pas pu écouter SIGINT ou SIGTERM.",
                resolution: "Consulter le journal."
            },
            en: {
                label: "Shutdown signal unavailable",
                description: "Shutdown signal handler could not be installed.",
                resolution: "Check the log."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_TELEMETRY_INIT_FAILED) THEN (
    CREATE error_definition:GROUPWARE_TELEMETRY_INIT_FAILED CONTENT {
        code: "GROUPWARE_TELEMETRY_INIT_FAILED",
        module: "groupware",
        domain: "telemetry",
        category: "internal",
        severity: "error",
        message: "Logging could not be initialized",
        default_language: "fr",
        http_status: 500,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Journalisation non initialisée",
                description: "Le filtre ou l'abonné de journalisation n'a pas pu être installé.",
                resolution: "Corriger observability.log_filter."
            },
            en: {
                label: "Logging not initialized",
                description: "Logging could not be initialized.",
                resolution: "Fix observability.log_filter."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_DAV_BAD_REQUEST) THEN (
    CREATE error_definition:GROUPWARE_DAV_BAD_REQUEST CONTENT {
        code: "GROUPWARE_DAV_BAD_REQUEST",
        module: "groupware",
        domain: "dav",
        category: "validation",
        severity: "error",
        message: "The DAV request is malformed",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Requête DAV illisible",
                description: "Le corps ou un en-tête de la requête n'est pas conforme aux normes WebDAV, CalDAV ou CardDAV, ou dépasse une borne.",
                resolution: "Mettre à jour le logiciel d'agenda ou de contacts ; signaler sa version si le refus persiste."
            },
            en: {
                label: "Malformed DAV request",
                description: "The body or a header of the request does not follow WebDAV, CalDAV or CardDAV, or exceeds a limit.",
                resolution: "Update the calendar or contacts software; report its version if the refusal persists."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_DAV_UNAUTHORIZED) THEN (
    CREATE error_definition:GROUPWARE_DAV_UNAUTHORIZED CONTENT {
        code: "GROUPWARE_DAV_UNAUTHORIZED",
        module: "groupware",
        domain: "dav",
        category: "authentication",
        severity: "error",
        message: "DAV sign-in refused",
        default_language: "fr",
        http_status: 401,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Connexion DAV refusée",
                description: "Mot de passe d'application absent, faux, révoqué ou expiré, compte inconnu, protocole ou droit manquant, ou adresse bloquée après trop d'échecs. Le logiciel ne reçoit jamais la raison.",
                resolution: "Vérifier l'adresse et le mot de passe d'application, et que ce mot de passe permet les agendas et les contacts (dav)."
            },
            en: {
                label: "DAV sign-in refused",
                description: "Application password missing, wrong, revoked or expired, unknown account, missing protocol or permission, or address blocked after too many failures. The software never receives the reason.",
                resolution: "Check the address and the application password, and that this password allows calendars and contacts (dav)."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_DAV_RATE_LIMITED) THEN (
    CREATE error_definition:GROUPWARE_DAV_RATE_LIMITED CONTENT {
        code: "GROUPWARE_DAV_RATE_LIMITED",
        module: "groupware",
        domain: "dav",
        category: "rate_limit",
        severity: "error",
        message: "Too many DAV requests for this account",
        default_language: "fr",
        http_status: 429,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Trop de requêtes DAV pour ce compte",
                description: "Le compte a dépassé son nombre de requêtes par minute ou de requêtes en même temps.",
                resolution: "Attendre le délai rendu ; sinon régler dav.requests_per_minute_per_account ou dav.concurrent_requests_per_account."
            },
            en: {
                label: "Too many DAV requests",
                description: "The account exceeded its requests per minute or its concurrent requests.",
                resolution: "Wait for the returned delay; otherwise adjust dav.requests_per_minute_per_account or dav.concurrent_requests_per_account."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_DAV_TOO_LARGE) THEN (
    CREATE error_definition:GROUPWARE_DAV_TOO_LARGE CONTENT {
        code: "GROUPWARE_DAV_TOO_LARGE",
        module: "groupware",
        domain: "dav",
        category: "validation",
        severity: "error",
        message: "The DAV request is too large",
        default_language: "fr",
        http_status: 413,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Requête DAV trop grande",
                description: "Le corps dépasse 1 Mio (20 Mio pour un fichier à importer), ou la requête demande plus d'adresses que permis.",
                resolution: "Demander moins de ressources à la fois."
            },
            en: {
                label: "DAV request too large",
                description: "The body exceeds 1 MiB (20 MiB for a file to import), or the request names more addresses than allowed.",
                resolution: "Request fewer resources at once."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_DAV_UNAVAILABLE) THEN (
    CREATE error_definition:GROUPWARE_DAV_UNAVAILABLE CONTENT {
        code: "GROUPWARE_DAV_UNAVAILABLE",
        module: "groupware",
        domain: "dav",
        category: "dependency",
        severity: "error",
        message: "The DAV service is temporarily unavailable",
        default_language: "fr",
        http_status: 503,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Service DAV indisponible",
                description: "La mémoire réservée aux connexions, la base ou les clés du nœud ne permettent pas de répondre.",
                resolution: "Vérifier la base, la clé applicative et limits.memory_budget_bytes ; le logiciel réessaie seul."
            },
            en: {
                label: "DAV service unavailable",
                description: "The memory reserved for connections, the database or the node keys do not allow an answer.",
                resolution: "Check the database, the application key and limits.memory_budget_bytes; the software retries by itself."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_PERSON_SESSIONS_FULL) THEN (
    CREATE error_definition:GROUPWARE_PERSON_SESSIONS_FULL CONTENT {
        code: "GROUPWARE_PERSON_SESSIONS_FULL",
        module: "groupware",
        domain: "database",
        category: "dependency",
        severity: "error",
        message: "Too many open sessions on this server, try again later",
        default_language: "fr",
        http_status: 503,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Trop de sessions ouvertes sur ce nœud",
                description: "Toutes les places des sessions des personnes sont prises sur les connexions de ce nœud à la base.",
                resolution: "Réessayer plus tard ; ajouter un nœud ou relever database.person_connections."
            },
            en: {
                label: "Too many open sessions on this node",
                description: "Every place for people's sessions is taken on this node's connections to the database.",
                resolution: "Try again later; add a node or raise database.person_connections."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_API_FORBIDDEN) THEN (
    CREATE error_definition:GROUPWARE_API_FORBIDDEN CONTENT {
        code: "GROUPWARE_API_FORBIDDEN",
        module: "groupware",
        domain: "api",
        category: "authorization",
        severity: "error",
        message: "This collection cannot be written",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Écriture non permise",
                description: "La personne lit cet agenda ou ce carnet, sans pouvoir y écrire.",
                resolution: "Demander l'écriture à son propriétaire."
            },
            en: {
                label: "Writing not allowed",
                description: "You may read this calendar or address book, not write to it.",
                resolution: "Ask its owner for write access."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_API_NOT_FOUND) THEN (
    CREATE error_definition:GROUPWARE_API_NOT_FOUND CONTENT {
        code: "GROUPWARE_API_NOT_FOUND",
        module: "groupware",
        domain: "api",
        category: "not_found",
        severity: "error",
        message: "Unknown address",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Adresse inconnue",
                description: "Aucune adresse de ce nom, ou le mot de passe d'application n'y donne pas accès.",
                resolution: "Vérifier l'adresse et les droits du mot de passe."
            },
            en: {
                label: "Unknown address",
                description: "No such address, or the application password does not give access to it.",
                resolution: "Check the address and the rights of the password."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_API_MEDIA_TYPE) THEN (
    CREATE error_definition:GROUPWARE_API_MEDIA_TYPE CONTENT {
        code: "GROUPWARE_API_MEDIA_TYPE",
        module: "groupware",
        domain: "api",
        category: "validation",
        severity: "error",
        message: "The content type is not accepted",
        default_language: "fr",
        http_status: 415,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Type de contenu refusé",
                description: "L'en-tête Content-Type doit nommer le format du fichier.",
                resolution: "Envoyer text/calendar pour un agenda, text/vcard pour des contacts."
            },
            en: {
                label: "Content type refused",
                description: "The Content-Type header must name the format of the file.",
                resolution: "Send text/calendar for a calendar, text/vcard for contacts."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_API_TIMEOUT) THEN (
    CREATE error_definition:GROUPWARE_API_TIMEOUT CONTENT {
        code: "GROUPWARE_API_TIMEOUT",
        module: "groupware",
        domain: "api",
        category: "timeout",
        severity: "error",
        message: "The file was not received in time",
        default_language: "fr",
        http_status: 408,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Fichier non reçu à temps",
                description: "Le fichier n'est pas arrivé en entier en deux minutes.",
                resolution: "Le renvoyer par une connexion plus rapide, ou le couper en deux."
            },
            en: {
                label: "File not received in time",
                description: "The file was not fully received within two minutes.",
                resolution: "Send it again over a faster connection, or split it."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_JMAP_BAD_REQUEST) THEN (
    CREATE error_definition:GROUPWARE_JMAP_BAD_REQUEST CONTENT {
        code: "GROUPWARE_JMAP_BAD_REQUEST",
        module: "groupware",
        domain: "jmap",
        category: "validation",
        severity: "error",
        message: "The JMAP request is malformed",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Requête JMAP illisible",
                description: "Le corps de la requête n'est pas du JSON conforme, cite une capacité inconnue ou dépasse une borne annoncée.",
                resolution: "Mettre à jour le logiciel de courrier ; signaler sa version si le refus persiste."
            },
            en: {
                label: "Malformed JMAP request",
                description: "The body of the request is not valid JSON, names an unknown capability or exceeds an announced limit.",
                resolution: "Update the mail software; report its version if the refusal persists."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_JMAP_UNAUTHORIZED) THEN (
    CREATE error_definition:GROUPWARE_JMAP_UNAUTHORIZED CONTENT {
        code: "GROUPWARE_JMAP_UNAUTHORIZED",
        module: "groupware",
        domain: "jmap",
        category: "authentication",
        severity: "error",
        message: "JMAP sign-in refused",
        default_language: "fr",
        http_status: 401,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Connexion JMAP refusée",
                description: "Mot de passe d'application absent, faux, révoqué ou expiré, compte inconnu, protocole ou droit manquant, ou adresse bloquée après trop d'échecs. Le logiciel ne reçoit jamais la raison.",
                resolution: "Vérifier l'adresse et le mot de passe d'application, et que ce mot de passe permet le courrier (jmap)."
            },
            en: {
                label: "JMAP sign-in refused",
                description: "Application password missing, wrong, revoked or expired, unknown account, missing protocol or permission, or address blocked after too many failures. The software never receives the reason.",
                resolution: "Check the address and the application password, and that this password allows mail (jmap)."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_JMAP_RATE_LIMITED) THEN (
    CREATE error_definition:GROUPWARE_JMAP_RATE_LIMITED CONTENT {
        code: "GROUPWARE_JMAP_RATE_LIMITED",
        module: "groupware",
        domain: "jmap",
        category: "rate_limit",
        severity: "error",
        message: "Too many JMAP requests for this account",
        default_language: "fr",
        http_status: 429,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Trop de requêtes JMAP pour ce compte",
                description: "Le compte a dépassé son nombre de requêtes par minute ou de requêtes en même temps.",
                resolution: "Attendre le délai rendu ; sinon régler jmap.requests_per_minute_per_account ou jmap.concurrent_requests_per_account."
            },
            en: {
                label: "Too many JMAP requests",
                description: "The account exceeded its requests per minute or its concurrent requests.",
                resolution: "Wait for the returned delay; otherwise adjust jmap.requests_per_minute_per_account or jmap.concurrent_requests_per_account."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_JMAP_TOO_LARGE) THEN (
    CREATE error_definition:GROUPWARE_JMAP_TOO_LARGE CONTENT {
        code: "GROUPWARE_JMAP_TOO_LARGE",
        module: "groupware",
        domain: "jmap",
        category: "validation",
        severity: "error",
        message: "The JMAP request or its response is too large",
        default_language: "fr",
        http_status: 413,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Requête JMAP trop grande",
                description: "Le corps de la requête dépasse maxSizeRequest, ou la réponse dépasse jmap.max_response_bytes.",
                resolution: "Demander moins d'objets à la fois ; au besoin, augmenter jmap.max_response_bytes."
            },
            en: {
                label: "JMAP request too large",
                description: "The body of the request exceeds maxSizeRequest, or its response exceeds jmap.max_response_bytes.",
                resolution: "Ask for fewer objects at once; if needed, raise jmap.max_response_bytes."
            }
        }
    }
) END;

IF !record::exists(error_definition:GROUPWARE_JMAP_UNAVAILABLE) THEN (
    CREATE error_definition:GROUPWARE_JMAP_UNAVAILABLE CONTENT {
        code: "GROUPWARE_JMAP_UNAVAILABLE",
        module: "groupware",
        domain: "jmap",
        category: "dependency",
        severity: "error",
        message: "The JMAP service is temporarily unavailable",
        default_language: "fr",
        http_status: 503,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Service JMAP indisponible",
                description: "La mémoire réservée aux connexions, la base ou les clés du nœud ne permettent pas de répondre.",
                resolution: "Vérifier la base, la clé applicative et limits.memory_budget_bytes ; le logiciel réessaie seul."
            },
            en: {
                label: "JMAP service unavailable",
                description: "The memory reserved for connections, the database or the node keys do not allow an answer.",
                resolution: "Check the database, the application key and limits.memory_budget_bytes; the software retries by itself."
            }
        }
    }
) END;
