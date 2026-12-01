-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_connect, thème déclencheurs (interrogation)
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================
-- Abonnements d'interrogation (fn::connect_trigger_*), passes de la tâche connect.poll
-- (fn::connect_poll_claim, fn::connect_poll_commit) et curseur refusé par un fournisseur
-- (code de la liste fermée des fonctions de réponse des connecteurs).

IF !record::exists(error_definition:CONNECT_POLL_NOT_FOUND) THEN (
    CREATE error_definition:CONNECT_POLL_NOT_FOUND CONTENT {
        code: "CONNECT_POLL_NOT_FOUND",
        module: "connect",
        domain: "declencheurs",
        category: "not_found",
        severity: "error",
        message: "Polling subscription not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Abonnement d'interrogation introuvable",
                description: "L'abonnement d'interrogation n'existe pas, a été supprimé (désabonnement, suppression de sa connexion), ou n'est pas visible de l'appelant.",
                resolution: "Vérifiez l'identifiant ; abonnez de nouveau la connexion au déclencheur si besoin."
            },
            en: {
                label: "Polling subscription not found",
                description: "The polling subscription does not exist, was deleted (unsubscribed, connection deleted), or is not visible to the caller.",
                resolution: "Check the identifier; subscribe the connection to the trigger again if needed."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_POLL_IN_PROGRESS) THEN (
    CREATE error_definition:CONNECT_POLL_IN_PROGRESS CONTENT {
        code: "CONNECT_POLL_IN_PROGRESS",
        module: "connect",
        domain: "declencheurs",
        category: "conflict",
        severity: "info",
        message: "A polling pass is already in progress",
        default_language: "fr",
        http_status: 409,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Interrogation en cours",
                description: "Une passe d'interrogation de cet abonnement est déjà réservée par un nœud.",
                resolution: "Attendez la fin de la passe en cours ; aucune action n'est nécessaire."
            },
            en: {
                label: "Polling in progress",
                description: "A polling pass of this subscription is already reserved by a node.",
                resolution: "Wait for the current pass to end; no action is needed."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_POLL_FENCED) THEN (
    CREATE error_definition:CONNECT_POLL_FENCED CONTENT {
        code: "CONNECT_POLL_FENCED",
        module: "connect",
        domain: "declencheurs",
        category: "conflict",
        severity: "warning",
        message: "Polling reservation lost",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Réservation d'interrogation perdue",
                description: "La réservation de cette passe a échu ou a été reprise par un autre nœud (génération dépassée) : rien n'a été écrit, la passe suivante reprendra au dernier curseur gardé.",
                resolution: "Aucune action : la passe est reprise par le nœud qui tient la réservation, ou à la prochaine exécution de la tâche connect.poll."
            },
            en: {
                label: "Polling reservation lost",
                description: "The reservation of this pass expired or was taken over by another node (stale generation): nothing was written, the next pass resumes from the last stored cursor.",
                resolution: "No action: the pass is resumed by the node holding the reservation, or at the next run of the connect.poll task."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_POLL_FAILED) THEN (
    CREATE error_definition:CONNECT_POLL_FAILED CONTENT {
        code: "CONNECT_POLL_FAILED",
        module: "connect",
        domain: "declencheurs",
        category: "dependency",
        severity: "warning",
        message: "Polling pass failed",
        default_language: "fr",
        http_status: 502,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Interrogation en échec",
                description: "La passe d'interrogation n'a pas abouti (détail : cause, code de l'appel au service ou de la connexion) ; l'échec est compté et la passe suivante repoussée.",
                resolution: "Consultez le code de la cause ; réautorisez la connexion si elle le demande. La sonde signale les abonnements en échec répété."
            },
            en: {
                label: "Polling failed",
                description: "The polling pass did not complete (detail: cause, code of the service call or of the connection); the failure is counted and the next pass delayed.",
                resolution: "Check the cause code; reauthorize the connection if it asks for it. The health probe reports subscriptions failing repeatedly."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_POLL_CURSOR_INVALID) THEN (
    CREATE error_definition:CONNECT_POLL_CURSOR_INVALID CONTENT {
        code: "CONNECT_POLL_CURSOR_INVALID",
        module: "connect",
        domain: "declencheurs",
        category: "dependency",
        severity: "warning",
        message: "Polling cursor rejected by the provider",
        default_language: "fr",
        http_status: 410,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Curseur refusé par le service",
                description: "Le service extérieur ne reconnaît plus le curseur d'interrogation (trop ancien, invalidé : 410 Gone de Google Agenda, 404 de l'historique Gmail). Un curseur neuf est repris sans signaler l'existant ; les changements survenus entre-temps peuvent manquer.",
                resolution: "Aucune action pour reprendre ; l'événement connect.trigger.cursor_reset prévient l'abonné qu'une resynchronisation peut être utile."
            },
            en: {
                label: "Cursor rejected by the service",
                description: "The external service no longer recognises the polling cursor (too old, invalidated: 410 Gone from Google Calendar, 404 from Gmail history). A fresh cursor is taken without reporting existing items; changes made meanwhile may be missed.",
                resolution: "No action to resume; the connect.trigger.cursor_reset event tells the subscriber that a resynchronisation may be useful."
            }
        }
    }
) END;

IF !record::exists(error_definition:CONNECT_TRIGGER_EXISTS) THEN (
    CREATE error_definition:CONNECT_TRIGGER_EXISTS CONTENT {
        code: "CONNECT_TRIGGER_EXISTS",
        module: "connect",
        domain: "declencheurs",
        category: "conflict",
        severity: "warning",
        message: "Polling subscription already exists",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Abonnement déjà existant",
                description: "Cette connexion est déjà abonnée à ce déclencheur avec la même configuration (détail : poll).",
                resolution: "Utilisez l'abonnement existant, ou désabonnez-le d'abord."
            },
            en: {
                label: "Subscription already exists",
                description: "This connection is already subscribed to this trigger with the same configuration (detail: poll).",
                resolution: "Use the existing subscription, or unsubscribe it first."
            }
        }
    }
) END;
