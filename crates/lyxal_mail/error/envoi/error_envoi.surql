-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- MASTER DATA : définitions d'erreurs de lyxal_mail, thème envoi
-- Rejouable : chaque définition est créée seulement si elle n'existe pas.
-- ============================================================================

IF !record::exists(error_definition:MAIL_SENDER_FORBIDDEN) THEN (
    CREATE error_definition:MAIL_SENDER_FORBIDDEN CONTENT {
        code: "MAIL_SENDER_FORBIDDEN",
        module: "mail",
        domain: "envoi",
        category: "authorization",
        severity: "error",
        message: "Sender address not allowed",
        default_language: "fr",
        http_status: 403,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Adresse d'expéditeur interdite",
                description: "Le compte ou le module ne peut pas envoyer sous cette adresse.",
                resolution: "Utilisez une adresse de votre compte, ou un alias qui vous autorise à écrire en son nom."
            },
            en: {
                label: "Sender address not allowed",
                description: "The account or module cannot send under this address.",
                resolution: "Use an address of your account, or an alias that allows you to write on its behalf."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SEND_LIMIT_EXCEEDED) THEN (
    CREATE error_definition:MAIL_SEND_LIMIT_EXCEEDED CONTENT {
        code: "MAIL_SEND_LIMIT_EXCEEDED",
        module: "mail",
        domain: "envoi",
        category: "rate_limit",
        severity: "error",
        message: "Sending limit reached",
        default_language: "fr",
        http_status: 429,
        retryable: true,
        enabled: true,
        translations: {
            fr: {
                label: "Limite d'envoi atteinte",
                description: "La limite d'envoi du compte, des modules ou des transferts de l'organisation est atteinte.",
                resolution: "Réessayez plus tard, ou demandez à l'administrateur de relever la limite."
            },
            en: {
                label: "Sending limit reached",
                description: "The sending limit of the account, of the modules or of the organization forwards is reached.",
                resolution: "Try again later, or ask the administrator to raise the limit."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SUBMISSION_TOO_MANY_RECIPIENTS) THEN (
    CREATE error_definition:MAIL_SUBMISSION_TOO_MANY_RECIPIENTS CONTENT {
        code: "MAIL_SUBMISSION_TOO_MANY_RECIPIENTS",
        module: "mail",
        domain: "envoi",
        category: "validation",
        severity: "error",
        message: "Too many recipients",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Trop de destinataires",
                description: "Le message a plus de destinataires que la limite de l'organisation.",
                resolution: "Envoyez le message en plusieurs fois."
            },
            en: {
                label: "Too many recipients",
                description: "The message has more recipients than the organization limit.",
                resolution: "Send the message in several parts."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SUBMISSION_NOT_FOUND) THEN (
    CREATE error_definition:MAIL_SUBMISSION_NOT_FOUND CONTENT {
        code: "MAIL_SUBMISSION_NOT_FOUND",
        module: "mail",
        domain: "envoi",
        category: "not_found",
        severity: "error",
        message: "Submission not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Envoi introuvable",
                description: "Cet envoi n'existe pas ou n'est pas visible.",
                resolution: "Vérifiez l'identifiant de l'envoi."
            },
            en: {
                label: "Submission not found",
                description: "This submission does not exist or is not visible.",
                resolution: "Check the submission identifier."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SUBMISSION_STATE_INVALID) THEN (
    CREATE error_definition:MAIL_SUBMISSION_STATE_INVALID CONTENT {
        code: "MAIL_SUBMISSION_STATE_INVALID",
        module: "mail",
        domain: "envoi",
        category: "conflict",
        severity: "error",
        message: "Submission state does not allow this operation",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "État de l'envoi incompatible",
                description: "L'opération ne peut pas être faite dans l'état actuel de l'envoi.",
                resolution: "Relisez l'envoi avant de recommencer."
            },
            en: {
                label: "Submission state does not allow this operation",
                description: "The operation cannot be done in the current state of the submission.",
                resolution: "Read the submission again before retrying."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_IDENTITY_NOT_FOUND) THEN (
    CREATE error_definition:MAIL_IDENTITY_NOT_FOUND CONTENT {
        code: "MAIL_IDENTITY_NOT_FOUND",
        module: "mail",
        domain: "envoi",
        category: "not_found",
        severity: "error",
        message: "Sending identity not found",
        default_language: "fr",
        http_status: 404,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Identité d'envoi introuvable",
                description: "Cette identité n'existe pas ou a été retirée.",
                resolution: "Choisissez une identité dans la liste du compte."
            },
            en: {
                label: "Sending identity not found",
                description: "This identity does not exist or was removed.",
                resolution: "Pick an identity from the account list."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_IDENTITY_LIMIT_REACHED) THEN (
    CREATE error_definition:MAIL_IDENTITY_LIMIT_REACHED CONTENT {
        code: "MAIL_IDENTITY_LIMIT_REACHED",
        module: "mail",
        domain: "envoi",
        category: "business",
        severity: "error",
        message: "Too many sending identities",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Trop d'identités d'envoi",
                description: "Le compte a déjà le nombre d'identités permis.",
                resolution: "Retirez une identité avant d'en ajouter une."
            },
            en: {
                label: "Too many sending identities",
                description: "The account already has the allowed number of identities.",
                resolution: "Remove an identity before adding one."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_IDENTITY_PROTECTED) THEN (
    CREATE error_definition:MAIL_IDENTITY_PROTECTED CONTENT {
        code: "MAIL_IDENTITY_PROTECTED",
        module: "mail",
        domain: "envoi",
        category: "conflict",
        severity: "error",
        message: "Sending identity cannot be removed",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Identité d'envoi protégée",
                description: "Cette identité suit une adresse du compte et ne se retire pas seule.",
                resolution: "Demandez à votre administrateur de retirer l'adresse."
            },
            en: {
                label: "Sending identity cannot be removed",
                description: "This identity follows an address of the account and cannot be removed on its own.",
                resolution: "Ask your administrator to remove the address."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SEND_AT_INVALID) THEN (
    CREATE error_definition:MAIL_SEND_AT_INVALID CONTENT {
        code: "MAIL_SEND_AT_INVALID",
        module: "mail",
        domain: "envoi",
        category: "validation",
        severity: "error",
        message: "Invalid delayed send date",
        default_language: "fr",
        http_status: 400,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Date d'envoi différé refusée",
                description: "L'envoi est demandé trop loin dans le temps.",
                resolution: "Choisissez une date dans les 30 jours."
            },
            en: {
                label: "Invalid delayed send date",
                description: "The send date is too far in the future.",
                resolution: "Pick a date within 30 days."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SEND_DELAYED_LIMIT_EXCEEDED) THEN (
    CREATE error_definition:MAIL_SEND_DELAYED_LIMIT_EXCEEDED CONTENT {
        code: "MAIL_SEND_DELAYED_LIMIT_EXCEEDED",
        module: "mail",
        domain: "envoi",
        category: "business",
        severity: "error",
        message: "Too many delayed messages",
        default_language: "fr",
        http_status: 429,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Trop d'envois différés",
                description: "Le compte a déjà le nombre d'envois différés permis.",
                resolution: "Annulez un envoi différé ou attendez son départ."
            },
            en: {
                label: "Too many delayed messages",
                description: "The account already has the allowed number of delayed messages.",
                resolution: "Cancel a delayed message or wait until it is sent."
            }
        }
    }
) END;

IF !record::exists(error_definition:MAIL_SUBMISSION_NOT_CANCELABLE) THEN (
    CREATE error_definition:MAIL_SUBMISSION_NOT_CANCELABLE CONTENT {
        code: "MAIL_SUBMISSION_NOT_CANCELABLE",
        module: "mail",
        domain: "envoi",
        category: "conflict",
        severity: "error",
        message: "Message can no longer be canceled",
        default_language: "fr",
        http_status: 409,
        retryable: false,
        enabled: true,
        translations: {
            fr: {
                label: "Envoi impossible à annuler",
                description: "Le message est déjà parti ou en cours d'envoi.",
                resolution: "Écrivez aux destinataires si nécessaire."
            },
            en: {
                label: "Message can no longer be canceled",
                description: "The message was already sent or is being sent.",
                resolution: "Write to the recipients if needed."
            }
        }
    }
) END;
