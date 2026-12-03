-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_connect, thème webhooks
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================
-- Les refus de la réception (signature, horodatage, taille, corps, débit) sont rendus par la
-- route de l'hôte avec un statut HTTP et sans corps : leurs codes servent au journal de l'hôte,
-- aux compteurs de la sonde et aux erreurs Rust (ConnectError), jamais à l'expéditeur.

IF !record::exists(error_definition:CONNECT_WEBHOOK_NOT_FOUND) THEN (
    CREATE error_definition:CONNECT_WEBHOOK_NOT_FOUND CONTENT {
        code: "CONNECT_WEBHOOK_NOT_FOUND",
        module: "connect",
        domain: "webhooks",
        category: "not_found",
        severity: "error",
        message: "Webhook endpoint not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Point d'arrivée introuvable",
                description: "Le point d'arrivée ou le message n'existe pas, a été retiré, a expiré, ou n'est pas visible de l'appelant.",
                resolution: "Vérifiez l'identifiant ; recréez le point d'arrivée si besoin."
            },
            en: {
                label: "Webhook endpoint not found",
                description: "The endpoint or message does not exist, was removed, expired, or is not visible to the caller.",
                resolution: "Check the identifier; recreate the endpoint if needed."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_WEBHOOK_STATE_INVALID) THEN (
    CREATE error_definition:CONNECT_WEBHOOK_STATE_INVALID CONTENT {
        code: "CONNECT_WEBHOOK_STATE_INVALID",
        module: "connect",
        domain: "webhooks",
        category: "conflict",
        severity: "warning",
        message: "Webhook endpoint state does not allow this operation",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "État du point d'arrivée incompatible",
                description: "L'opération demande un autre état du point d'arrivée : secret détruit une fois le point retiré ou expiré, adresse réaffichée et secret changé pour un point actif seulement, secret reçu à la poignée de main jamais changé par Lyxal, bascule d'une rotation en attente seulement.",
                resolution: "Vérifiez l'état du point d'arrivée ; pour un secret reçu à la poignée de main, recréez le point d'arrivée."
            },
            en: {
                label: "Webhook endpoint state invalid",
                description: "The operation needs another endpoint state: the secret is destroyed once the endpoint is removed or expired, the address is revealed and the secret rotated for an active endpoint only, a secret received at the handshake is never changed by Lyxal, only a pending rotation is committed.",
                resolution: "Check the endpoint state; for a secret received at the handshake, recreate the endpoint."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_WEBHOOK_SIGNATURE_INVALID) THEN (
    CREATE error_definition:CONNECT_WEBHOOK_SIGNATURE_INVALID CONTENT {
        code: "CONNECT_WEBHOOK_SIGNATURE_INVALID",
        module: "connect",
        domain: "webhooks",
        category: "authentication",
        severity: "warning",
        message: "Webhook signature missing or invalid",
        default_language: "fr",
        http_status: 401,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Signature du webhook absente ou fausse",
                description: "Le message reçu ne porte pas la signature (ou le jeton) attendue pour ce point d'arrivée : il est refusé sans être rangé.",
                resolution: "Vérifiez que l'expéditeur utilise le secret de signature de ce point d'arrivée ; un refus répété peut signaler une tentative de falsification."
            },
            en: {
                label: "Webhook signature missing or invalid",
                description: "The received message does not carry the signature (or token) expected for this endpoint: it is refused without being stored.",
                resolution: "Check that the sender uses this endpoint's signing secret; repeated refusals may indicate a forgery attempt."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_WEBHOOK_TIMESTAMP_INVALID) THEN (
    CREATE error_definition:CONNECT_WEBHOOK_TIMESTAMP_INVALID CONTENT {
        code: "CONNECT_WEBHOOK_TIMESTAMP_INVALID",
        module: "connect",
        domain: "webhooks",
        category: "authentication",
        severity: "warning",
        message: "Webhook signed timestamp missing or outside the 5 minute window",
        default_language: "fr",
        http_status: 401,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Horodatage signé hors délai",
                description: "L'horodatage signé du message est absent ou s'écarte de plus de 5 minutes de l'heure du serveur : le message peut être rejoué.",
                resolution: "Vérifiez l'horloge de l'expéditeur et celle du serveur (NTP)."
            },
            en: {
                label: "Signed timestamp out of window",
                description: "The message's signed timestamp is missing or more than 5 minutes away from the server time: the message may be replayed.",
                resolution: "Check the sender's and the server's clocks (NTP)."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_WEBHOOK_TOO_LARGE) THEN (
    CREATE error_definition:CONNECT_WEBHOOK_TOO_LARGE CONTENT {
        code: "CONNECT_WEBHOOK_TOO_LARGE",
        module: "connect",
        domain: "webhooks",
        category: "validation",
        severity: "warning",
        message: "Webhook body larger than the configured limit",
        default_language: "fr",
        http_status: 413,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Message reçu trop gros",
                description: "Le corps du message dépasse la taille permise pour ce point d'arrivée (réglage webhook_max_bytes, 256 Kio par défaut, 1 Mio au plus) ; il n'est pas lu en entier.",
                resolution: "Augmentez webhook_max_bytes de l'organisation si le service envoie légitimement des messages plus gros."
            },
            en: {
                label: "Received message too large",
                description: "The message body exceeds the size allowed for this endpoint (webhook_max_bytes setting, 256 KiB by default, 1 MiB at most); it is not read in full.",
                resolution: "Raise the organization's webhook_max_bytes if the service legitimately sends larger messages."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_WEBHOOK_BODY_INVALID) THEN (
    CREATE error_definition:CONNECT_WEBHOOK_BODY_INVALID CONTENT {
        code: "CONNECT_WEBHOOK_BODY_INVALID",
        module: "connect",
        domain: "webhooks",
        category: "validation",
        severity: "warning",
        message: "Webhook body is not a JSON object of the expected shape",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Corps du message illisible",
                description: "Le message reçu, bien signé, n'est pas un objet JSON de la forme déclarée par le déclencheur (lot, identifiant, routage).",
                resolution: "Vérifiez le format envoyé par le service et le déclencheur choisi."
            },
            en: {
                label: "Unreadable message body",
                description: "The received, correctly signed message is not a JSON object of the shape declared by the trigger (batch, identifier, routing).",
                resolution: "Check the format sent by the service and the chosen trigger."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_WEBHOOK_RATE_LIMITED) THEN (
    CREATE error_definition:CONNECT_WEBHOOK_RATE_LIMITED CONTENT {
        code: "CONNECT_WEBHOOK_RATE_LIMITED",
        module: "connect",
        domain: "webhooks",
        category: "rate_limit",
        severity: "warning",
        message: "Too many webhook requests for this address or network",
        default_language: "fr",
        http_status: 429,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Trop de messages reçus",
                description: "Le débit permis par adresse de point d'arrivée ou par réseau d'origine est dépassé ; le service réessaiera.",
                resolution: "Attendez ; augmentez les débits de la section [connect] de l'hôte si le volume est légitime."
            },
            en: {
                label: "Too many received messages",
                description: "The rate allowed per endpoint address or per source network is exceeded; the service will retry.",
                resolution: "Wait; raise the [connect] rates of the host if the volume is legitimate."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_WEBHOOK_SUBSCRIPTION_FAILED) THEN (
    CREATE error_definition:CONNECT_WEBHOOK_SUBSCRIPTION_FAILED CONTENT {
        code: "CONNECT_WEBHOOK_SUBSCRIPTION_FAILED",
        module: "connect",
        domain: "webhooks",
        category: "dependency",
        severity: "error",
        message: "Subscription at the provider could not be created or renewed",
        default_language: "fr",
        http_status: 502,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Abonnement refusé par le service",
                description: "Le service n'a pas créé ou renouvelé l'abonnement (canal Google, abonnement Microsoft, point d'arrivée Stripe) ; aucun point d'arrivée n'a été gardé pour une création.",
                resolution: "Vérifiez les droits de la connexion chez le service et réessayez ; pour Stripe, collez le secret d'un point d'arrivée créé à la main."
            },
            en: {
                label: "Subscription refused by the service",
                description: "The service did not create or renew the subscription (Google channel, Microsoft subscription, Stripe endpoint); no endpoint was kept for a creation.",
                resolution: "Check the connection's rights at the service and retry; for Stripe, paste the secret of a manually created endpoint."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_WEBHOOK_ROTATION_IN_PROGRESS) THEN (
    CREATE error_definition:CONNECT_WEBHOOK_ROTATION_IN_PROGRESS CONTENT {
        code: "CONNECT_WEBHOOK_ROTATION_IN_PROGRESS",
        module: "connect",
        domain: "webhooks",
        category: "conflict",
        severity: "warning",
        message: "A signing secret rotation is already in progress on this endpoint",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Rotation déjà en cours",
                description: "Une rotation du secret de signature est en attente, ou l'ancien secret est encore accepté jusqu'à la fin du chevauchement.",
                resolution: "Attendez la fin du chevauchement (previous_valid_until) avant une nouvelle rotation."
            },
            en: {
                label: "Rotation already in progress",
                description: "A signing secret rotation is pending, or the previous secret is still accepted until the end of the overlap.",
                resolution: "Wait for the end of the overlap (previous_valid_until) before a new rotation."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_WEBHOOK_URL_UNAVAILABLE) THEN (
    CREATE error_definition:CONNECT_WEBHOOK_URL_UNAVAILABLE CONTENT {
        code: "CONNECT_WEBHOOK_URL_UNAVAILABLE",
        module: "connect",
        domain: "webhooks",
        category: "dependency",
        severity: "error",
        message: "Webhook endpoint address cannot be read from the vault",
        default_language: "fr",
        http_status: 503,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Adresse illisible",
                description: "La clé de l'adresse du point d'arrivée n'a pas pu être lue dans le coffre-fort.",
                resolution: "Réessayez ; si l'erreur persiste, recréez le point d'arrivée."
            },
            en: {
                label: "Address unavailable",
                description: "The endpoint address key could not be read from the vault.",
                resolution: "Retry; if the error persists, recreate the endpoint."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_HANDSHAKE_INVALID) THEN (
    CREATE error_definition:CONNECT_HANDSHAKE_INVALID CONTENT {
        code: "CONNECT_HANDSHAKE_INVALID",
        module: "connect",
        domain: "webhooks",
        category: "authentication",
        severity: "warning",
        message: "Webhook handshake refused",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Poignée de main refusée",
                description: "La poignée de main du fournisseur est refusée : jeton de vérification faux, secret déjà reçu, ou défi mal formé.",
                resolution: "Vérifiez le jeton de vérification saisi chez le fournisseur ; recréez le point d'arrivée pour recevoir un nouveau secret."
            },
            en: {
                label: "Handshake refused",
                description: "The provider handshake is refused: wrong verification token, secret already received, or malformed challenge.",
                resolution: "Check the verification token entered at the provider; recreate the endpoint to receive a new secret."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_CLEANUP_EXHAUSTED) THEN (
    CREATE error_definition:CONNECT_CLEANUP_EXHAUSTED CONTENT {
        code: "CONNECT_CLEANUP_EXHAUSTED",
        module: "connect",
        domain: "webhooks",
        category: "dependency",
        severity: "error",
        message: "Provider-side deletion abandoned",
        default_language: "fr",
        http_status: 502,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Suppression chez le fournisseur abandonnée",
                description: "L'abonnement d'un point d'arrivée retiré n'a pas pu être supprimé chez le fournisseur après les reprises (7 jours au plus) : il peut encore y exister jusqu'à son échéance ; ses messages sont refusés par Lyxal.",
                resolution: "Supprimez l'abonnement à la main dans la console du fournisseur (point d'arrivée et connecteur au journal du module, action webhook.remote_cleanup_abandon)."
            },
            en: {
                label: "Provider-side deletion abandoned",
                description: "The subscription of a removed endpoint could not be deleted at the provider after the retries (7 days at most): it may still exist there until it expires; its messages are refused by Lyxal.",
                resolution: "Delete the subscription by hand in the provider console (endpoint and connector in the module journal, action webhook.remote_cleanup_abandon)."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_CLEANUP_FENCED) THEN (
    CREATE error_definition:CONNECT_CLEANUP_FENCED CONTENT {
        code: "CONNECT_CLEANUP_FENCED",
        module: "connect",
        domain: "webhooks",
        category: "conflict",
        severity: "warning",
        message: "Deletion retry reservation lost",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Réservation de la reprise perdue",
                description: "La reprise d'une suppression chez le fournisseur est finie, abandonnée, ou sa réservation a échu ou a été reprise par un autre nœud (génération dépassée) : rien n'a été écrit.",
                resolution: "Aucune action : la reprise est notée par le nœud qui tient la réservation, ou reprise à la prochaine exécution de la tâche connect.purge."
            },
            en: {
                label: "Deletion retry reservation lost",
                description: "The retry of a provider-side deletion is finished, abandoned, or its reservation expired or was taken over by another node (stale generation): nothing was written.",
                resolution: "No action: the retry is recorded by the node holding the reservation, or resumed at the next run of the connect.purge task."
            }
        }
    }
) END;
