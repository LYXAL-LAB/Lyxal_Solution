-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- EVENTS : lyxal_mail — publications
-- MODULE : lyxal_mail
-- RÔLE   : mail.domain.*, mail.account.*, mail.address.*, mail.message.received, mail.quota.exceeded, mail.submission.*, mail.sieve.*, mail.report.received, mail.spam.*
-- ============================================================================
-- Publiés par fn::event_publish dans la transaction de la mutation (.agents/AGENTS.md §5.6.1) ;
-- une publication refusée annule la mutation. Charges utiles sans donnée personnelle :
-- identifiants d'enregistrement et compteurs seulement, ni adresse, ni nom de domaine, ni sujet.
-- Un seul événement par message : mail.message.received, à la remise SMTP (décisions M16, S15). Un retrait emporté par la suppression de
-- l'organisation ne publie rien (l'organisation n'existe plus).

DEFINE EVENT OVERWRITE mail_domain_created_event ON TABLE mail_domain
WHEN $event = "CREATE"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.domain.created",
        producer: "lyxal_mail",
        source: $after.id,
        payload: { domain_id: <string> $after.id, tenant: <string> $after.tenant },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE mail_domain_deleted_event ON TABLE mail_domain
WHEN $event = "DELETE" AND record::exists($before.tenant)
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.domain.deleted",
        producer: "lyxal_mail",
        source: $before.id,
        payload: { domain_id: <string> $before.id, tenant: <string> $before.tenant },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE mail_account_created_event ON TABLE mail_account
WHEN $event = "CREATE"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.account.created",
        producer: "lyxal_mail",
        source: $after.id,
        payload: { account_id: <string> $after.id, tenant: <string> $after.tenant },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

-- Compte purgé : fin de l'état deleting (fn::mail_account_purge_step)
DEFINE EVENT OVERWRITE mail_account_deleted_event ON TABLE mail_account
WHEN $event = "DELETE" AND $before.state = "deleting" AND record::exists($before.tenant)
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.account.deleted",
        producer: "lyxal_mail",
        source: $before.id,
        payload: { account_id: <string> $before.id, tenant: <string> $before.tenant },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE mail_address_created_event ON TABLE mail_address
WHEN $event = "CREATE"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.address.created",
        producer: "lyxal_mail",
        source: $after.id,
        payload: {
            address_id: <string> $after.id,
            account_id: IF $after.account IS NONE { NONE } ELSE { <string> $after.account },
            kind: $after.kind,
            tenant: <string> $after.tenant
        },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE mail_address_deleted_event ON TABLE mail_address
WHEN $event = "DELETE" AND record::exists($before.tenant)
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.address.deleted",
        producer: "lyxal_mail",
        source: $before.id,
        payload: { address_id: <string> $before.id, kind: $before.kind, tenant: <string> $before.tenant },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

-- Message reçu par SMTP (décision S15) : un événement par compte destinataire, publié dans la
-- transaction de l'inscription (origine delivery seulement : ni copie, ni déplacement, ni dépôt
-- par le titulaire). Ni adresse, ni domaine, ni sujet, ni Message-ID : un consommateur lit le
-- message par les fonctions publiques, sous ses propres droits.
DEFINE EVENT OVERWRITE mail_message_received_event ON TABLE mail_message
WHEN $event = "CREATE" AND $after.origin = "delivery"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.message.received",
        producer: "lyxal_mail",
        source: $after.id,
        payload: {
            tenant: <string> $after.tenant,
            account: <string> $after.account,
            mailbox: <string> $after.mailbox,
            message: <string> $after.id,
            email_id: $after.email_id,
            size: $after.size,
            received_at: <string> $after.received_at,
            has_attachment: $after.has_attachment,
            protection: $after.protection,
            reception: $after.reception,
            spam: $after.reception.spam.verdict
        },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

-- Premier dépôt refusé pour quota depuis le dernier passage sous le quota
DEFINE EVENT OVERWRITE mail_quota_exceeded_event ON TABLE mail_account
WHEN $event = "UPDATE" AND $before.quota_exceeded_at IS NONE AND $after.quota_exceeded_at IS NOT NONE
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.quota.exceeded",
        producer: "lyxal_mail",
        source: $after.id,
        payload: {
            account_id: <string> $after.id,
            tenant: <string> $after.tenant,
            quota_bytes: $after.quota_bytes ?? fn::mail_settings_effective({ tenant: $after.tenant }).default_quota_bytes,
            used_bytes: $after.used_bytes
        },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

-- Envoi (lot 6, décision E27) : un événement par destinataire, à l'entrée dans un état final ou au
-- premier retard, jamais pour un avis (origine dsn), une redirection ou une réponse d'absence d'un
-- script Sieve (redirect, vacation : exécuter un script ne publie rien, I29), un rapport émis
-- (report, sous-lot 7c : envoi de l'installation, sans module à prévenir) ni à la mise en file. Charge sans adresse,
-- domaine, sujet ni texte distant (fn::mail_submission_event_payload) ; client_reference relie
-- l'issue au travail du module appelant. Une publication refusée annule l'écriture du résultat :
-- le worker la refait.
DEFINE EVENT OVERWRITE mail_submission_delivered_event ON TABLE mail_queue_recipient
WHEN $event = "UPDATE" AND $after.origin NOTINSIDE ["dsn", "redirect", "vacation", "report"] AND $before.state NOTINSIDE ["delivered", "relayed"] AND $after.state IN ["delivered", "relayed"]
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.submission.delivered",
        producer: "lyxal_mail",
        source: $after.id,
        payload: object::extend(fn::mail_submission_event_payload($after), { outcome: $after.state }),
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE mail_submission_delayed_event ON TABLE mail_queue_recipient
WHEN $event = "UPDATE" AND $after.origin NOTINSIDE ["dsn", "redirect", "vacation", "report"] AND $before.delayed_at IS NONE AND $after.delayed_at IS NOT NONE
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.submission.delayed",
        producer: "lyxal_mail",
        source: $after.id,
        payload: fn::mail_submission_event_payload($after),
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE mail_submission_failed_event ON TABLE mail_queue_recipient
WHEN $event = "UPDATE" AND $after.origin NOTINSIDE ["dsn", "redirect", "vacation", "report"] AND $before.state NOTINSIDE ["failed", "expired"] AND $after.state IN ["failed", "expired"]
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.submission.failed",
        producer: "lyxal_mail",
        source: $after.id,
        payload: object::extend(fn::mail_submission_event_payload($after), { outcome: $after.state }),
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE mail_submission_bounced_event ON TABLE mail_queue_recipient
WHEN $event = "UPDATE" AND $after.origin NOTINSIDE ["dsn", "redirect", "vacation", "report"] AND $before.state != "bounced" AND $after.state = "bounced"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.submission.bounced",
        producer: "lyxal_mail",
        source: $after.id,
        payload: fn::mail_submission_event_payload($after),
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

-- Filtres Sieve (lot 10, décision V12) : script activé, ou texte du script actif changé ; script
-- désactivé. Sans nom de script, sans texte, sans adresse : usage attendu, avertir le titulaire
-- qu'une règle de redirection vient d'être posée (signe classique d'un compte volé), par le module
-- qui s'y abonne (§5.6.1). Exécuter un script ne publie rien (I29) ; le script actif retiré avec
-- son compte ne publie pas (mail.account.deleted le dit).
DEFINE EVENT OVERWRITE mail_sieve_activated_event ON TABLE mail_sieve_script
WHEN $event = "UPDATE" AND $after.active AND (!$before.active OR $before.version != $after.version)
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.sieve.activated",
        producer: "lyxal_mail",
        source: $after.id,
        payload: {
            tenant: <string> $after.tenant,
            account: <string> $after.account,
            script: <string> $after.id,
            redirect: $after.summary.redirect,
            redirect_dynamic: $after.summary.redirect_dynamic,
            vacation: $after.summary.vacation,
            reject: $after.summary.reject,
            at: <string> $after.updated_at
        },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE mail_sieve_deactivated_event ON TABLE mail_sieve_script
WHEN $event = "UPDATE" AND $before.active AND !$after.active
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.sieve.deactivated",
        producer: "lyxal_mail",
        source: $after.id,
        payload: { tenant: <string> $after.tenant, account: <string> $after.account, script: <string> $after.id, at: <string> $after.updated_at },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

-- Rapport reçu clos (sous-lot 7a, §12.3) : identifiants et compteurs seulement, ni adresse IP,
-- ni émetteur, ni nom de domaine
DEFINE EVENT OVERWRITE mail_report_received_event ON TABLE mail_report
WHEN $event = "UPDATE" AND $before.state = "open" AND $after.state = "closed"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.report.received",
        producer: "lyxal_mail",
        source: $after.id,
        payload: {
            tenant: <string> $after.tenant, domain: <string> $after.domain, report: <string> $after.id, kind: $after.kind,
            messages: $after.messages, failures: $after.failures, authenticated: $after.authenticated, at: <string> $after.closed_at
        },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

-- Anti-spam (lot 11) : nouvelle version du modèle d'une organisation, remise à zéro ; ni
-- adresse, ni mot, ni compte (plan du lot 11, §7.2)
DEFINE EVENT OVERWRITE mail_spam_model_trained_event ON TABLE mail_spam_model
WHEN $event = "UPDATE" AND $after.version > $before.version
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.spam.model_trained",
        producer: "lyxal_mail",
        source: $after.id,
        payload: {
            tenant: <string> $after.tenant,
            version: $after.version,
            ham_samples: $after.ham_samples,
            spam_samples: $after.spam_samples,
            kind: $after.trained_kind,
            at: <string> $after.trained_at
        },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

-- Message retenu en quarantaine (plan du lot 11, §4.8) : ni expéditeur, ni sujet, ni score
DEFINE EVENT OVERWRITE mail_spam_quarantined_event ON TABLE mail_quarantine
WHEN $event = "CREATE"
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.spam.quarantined",
        producer: "lyxal_mail",
        source: $after.id,
        payload: { tenant: <string> $after.tenant, account: <string> $after.account, quarantine: <string> $after.id, reason: $after.reason, at: <string> $after.received_at },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};

DEFINE EVENT OVERWRITE mail_spam_model_reset_event ON TABLE mail_spam_model
WHEN $event = "UPDATE" AND $after.reset_at IS NOT NONE AND $after.reset_at != $before.reset_at
THEN {
    LET $published = fn::event_publish({
        event_id: rand::uuid::v7(),
        event_type: "mail.spam.model_reset",
        producer: "lyxal_mail",
        source: $after.id,
        payload: { tenant: <string> $after.tenant, at: <string> $after.reset_at },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
};
