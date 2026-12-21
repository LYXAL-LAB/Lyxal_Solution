-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_mail, thème anti-spam (lot 11)
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:MAIL_MESSAGE_SPAM) THEN (
    CREATE error_definition:MAIL_MESSAGE_SPAM CONTENT {
        code: "MAIL_MESSAGE_SPAM",
        module: "mail",
        domain: "spam",
        category: "business",
        severity: "error",
        message: "Message refused as spam",
        default_language: "fr",
        http_status: 422,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Message refusé comme indésirable",
                description: "Le message dépasse le seuil de refus de l'organisation destinataire (réponse SMTP 550 5.7.1).",
                resolution: "Si le message est légitime, contactez le destinataire par un autre moyen."
            },
            en: {
                label: "Message refused as spam",
                description: "The message exceeds the recipient organization's rejection threshold (SMTP reply 550 5.7.1).",
                resolution: "If the message is legitimate, reach the recipient by another means."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SPAM_LEARNING_DISABLED) THEN (
    CREATE error_definition:MAIL_SPAM_LEARNING_DISABLED CONTENT {
        code: "MAIL_SPAM_LEARNING_DISABLED",
        module: "mail",
        domain: "spam",
        category: "business",
        severity: "error",
        message: "Spam learning disabled",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Apprentissage anti-spam coupé",
                description: "L'organisation a coupé l'apprentissage du filtre anti-spam : aucun échantillon n'est écrit.",
                resolution: "Demandez à l'administrateur de l'organisation de réactiver l'apprentissage."
            },
            en: {
                label: "Spam learning disabled",
                description: "The organization has turned off spam filter learning: no sample is written.",
                resolution: "Ask the organization administrator to turn learning back on."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SPAM_SENDER_INVALID) THEN (
    CREATE error_definition:MAIL_SPAM_SENDER_INVALID CONTENT {
        code: "MAIL_SPAM_SENDER_INVALID",
        module: "mail",
        domain: "spam",
        category: "validation",
        severity: "error",
        message: "Invalid sender address or domain",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Expéditeur invalide",
                description: "L'entrée n'est ni une adresse électronique ni un domaine écrit @domaine.",
                resolution: "Saisissez une adresse (nom@exemple.fr) ou un domaine (@exemple.fr)."
            },
            en: {
                label: "Invalid sender",
                description: "The entry is neither an e-mail address nor a domain written @domain.",
                resolution: "Enter an address (name@example.com) or a domain (@example.com)."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SPAM_SENDER_EXISTS) THEN (
    CREATE error_definition:MAIL_SPAM_SENDER_EXISTS CONTENT {
        code: "MAIL_SPAM_SENDER_EXISTS",
        module: "mail",
        domain: "spam",
        category: "conflict",
        severity: "error",
        message: "Sender already listed",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Expéditeur déjà présent",
                description: "Cette adresse ou ce domaine figure déjà dans la liste (approuvés ou bloqués).",
                resolution: "Retirez l'entrée existante avant d'en ajouter une autre."
            },
            en: {
                label: "Sender already listed",
                description: "This address or domain is already in the list (allowed or blocked).",
                resolution: "Remove the existing entry before adding another one."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SPAM_SENDER_LIMIT) THEN (
    CREATE error_definition:MAIL_SPAM_SENDER_LIMIT CONTENT {
        code: "MAIL_SPAM_SENDER_LIMIT",
        module: "mail",
        domain: "spam",
        category: "business",
        severity: "error",
        message: "Sender list limit reached",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Liste d'expéditeurs pleine",
                description: "La liste compte déjà le nombre d'entrées permis (500 pour un compte, 5 000 pour l'organisation).",
                resolution: "Retirez des entrées, ou préférez un domaine à plusieurs adresses."
            },
            en: {
                label: "Sender list full",
                description: "The list already holds the allowed number of entries (500 for an account, 5,000 for the organization).",
                resolution: "Remove entries, or prefer a domain over several addresses."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SPAM_SENDER_NOT_FOUND) THEN (
    CREATE error_definition:MAIL_SPAM_SENDER_NOT_FOUND CONTENT {
        code: "MAIL_SPAM_SENDER_NOT_FOUND",
        module: "mail",
        domain: "spam",
        category: "not_found",
        severity: "error",
        message: "Sender entry not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Entrée introuvable",
                description: "Cette entrée de la liste d'expéditeurs n'existe pas ou n'est pas visible.",
                resolution: "Vérifiez l'identifiant de l'entrée."
            },
            en: {
                label: "Entry not found",
                description: "This sender list entry does not exist or is not visible.",
                resolution: "Check the entry identifier."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SPAM_LEASE_LOST) THEN (
    CREATE error_definition:MAIL_SPAM_LEASE_LOST CONTENT {
        code: "MAIL_SPAM_LEASE_LOST",
        module: "mail",
        domain: "spam",
        category: "conflict",
        severity: "error",
        message: "Spam training lease lost",
        default_language: "fr",
        http_status: 409,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Bail d'entraînement perdu",
                description: "Le bail du modèle ou des échantillons a expiré ou a été repris par un autre nœud.",
                resolution: "Le worker reprend le bail et recommence son lot."
            },
            en: {
                label: "Training lease lost",
                description: "The model or sample lease expired or was taken over by another node.",
                resolution: "The worker takes the lease again and restarts its batch."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SPAM_MODEL_NOT_FOUND) THEN (
    CREATE error_definition:MAIL_SPAM_MODEL_NOT_FOUND CONTENT {
        code: "MAIL_SPAM_MODEL_NOT_FOUND",
        module: "mail",
        domain: "spam",
        category: "not_found",
        severity: "error",
        message: "Spam model not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Modèle anti-spam introuvable",
                description: "L'organisation n'a pas encore de modèle : aucun échantillon ni clé n'a été écrit.",
                resolution: "Le modèle naît au premier échantillon appris ; rien à faire."
            },
            en: {
                label: "Spam model not found",
                description: "The organization has no model yet: no sample or key has been written.",
                resolution: "The model is created with the first learned sample; nothing to do."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_QUARANTINE_NOT_FOUND) THEN (
    CREATE error_definition:MAIL_QUARANTINE_NOT_FOUND CONTENT {
        code: "MAIL_QUARANTINE_NOT_FOUND",
        module: "mail",
        domain: "quarantine",
        category: "not_found",
        severity: "error",
        message: "Quarantined message not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Message en quarantaine introuvable",
                description: "Ce message retenu n'existe pas, est échu ou n'est pas visible.",
                resolution: "Rafraîchissez la liste de la quarantaine."
            },
            en: {
                label: "Quarantined message not found",
                description: "This held message does not exist, has expired or is not visible.",
                resolution: "Refresh the quarantine list."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_QUARANTINE_RELEASED) THEN (
    CREATE error_definition:MAIL_QUARANTINE_RELEASED CONTENT {
        code: "MAIL_QUARANTINE_RELEASED",
        module: "mail",
        domain: "quarantine",
        category: "conflict",
        severity: "error",
        message: "Quarantined message already released",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Message déjà libéré",
                description: "Ce message retenu a déjà été libéré dans la boîte de réception.",
                resolution: "Cherchez le message dans la boîte de réception."
            },
            en: {
                label: "Message already released",
                description: "This held message has already been released to the inbox.",
                resolution: "Look for the message in the inbox."
            }
        }
    }
) END;
