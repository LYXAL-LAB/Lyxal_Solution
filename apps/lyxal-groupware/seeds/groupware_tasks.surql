-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- SEED   : tâches de fond déclarées par l'hôte
-- HÔTE   : lyxal_groupware
-- RÔLE   : Maintenance, clés DKIM, politiques MTA-STS et rapports émis de lyxal_mail,
--          maintenance de lyxal_calendar et de lyxal_contacts, exécutés par lyxal_scheduler
-- ============================================================================
-- lyxal_scheduler dépend de lyxal_auth et lyxal_mail ne dépend pas du planificateur : l'hôte,
-- qui les héberge tous les deux, déclare la tâche à sa place, en session système, après
-- l'installation des modules (les tables auth_permission et scheduler_task existent, la release
-- de lyxal_mail est installée : garde de scheduler_task). Rejouable : rien n'est recréé ni
-- écrasé.
--
-- Exécuteur `handler` : le code Rust est inscrit par l'hôte sous le nom de la tâche
-- (apps/lyxal-groupware/src/services.rs) et appelle l'opération publique du module
-- (MailMaintenance). Seul un nœud de lyxal-groupware a ce code : la tâche n'est réservée que
-- par lui. Portée `installation`. Tous les champs sont donnés (une installation en mode import
-- n'applique pas les valeurs par défaut du schéma).
--
-- Permission propre de la tâche : attribuée à aucun rôle, elle réserve tout ce qui fait exécuter
-- la tâche (planification, déclenchement, rejeu, relance) à la session système de l'hôte.

IF !record::exists(auth_permission:⟨mail.maintenance.run⟩) THEN (
    CREATE auth_permission:⟨mail.maintenance.run⟩ CONTENT { code: "mail.maintenance.run", module: "lyxal_groupware", scope: "installation", description: { fr: "Faire exécuter la maintenance du courrier (réservée à l'hôte)", en: "Run the mail maintenance (host only)" } }
) END;

IF !record::exists(scheduler_task:⟨mail.maintenance⟩) THEN (
    CREATE scheduler_task:⟨mail.maintenance⟩ CONTENT {
        module: "lyxal_mail",
        executor: "handler",
        target: "mail.maintenance",
        permission: "mail.maintenance.run",
        args_schema: NONE,
        queue: scheduler_queue:default,
        priority: 7,
        retry: { max_attempts: 3, strategy: "exponential", initial_delay: 30s, max_delay: 5m },
        timeout: 30m,
        unique_for: NONE,
        scope: "installation",
        state: "active",
        description: { fr: "Maintenance du courrier : contenus abandonnés et libérés retirés avec leurs fichiers, effacements échus, comptes supprimés purgés, file d'envoi purgée", en: "Mail maintenance: abandoned and released contents removed with their files, expired deletions, deleted accounts purged, outbound queue purged" },
        created_at: time::now(),
        updated_at: time::now()
    }
) END;

-- Clés DKIM des domaines de courrier (lot 6, plan §9.3) : création (RSA 2 048 bits et Ed25519,
-- secret rangé dans lyxal_secrets, fiche publique pending), puis activation quand le DNS montre
-- l'enregistrement publié. Toutes les 10 minutes ; handler de l'hôte (DkimProvisioner).
IF !record::exists(auth_permission:⟨mail.dkim_provision.run⟩) THEN (
    CREATE auth_permission:⟨mail.dkim_provision.run⟩ CONTENT { code: "mail.dkim_provision.run", module: "lyxal_groupware", scope: "installation", description: { fr: "Faire exécuter la création et l'activation des clés DKIM (réservée à l'hôte)", en: "Run the DKIM key provisioning (host only)" } }
) END;

IF !record::exists(scheduler_task:⟨mail.dkim_provision⟩) THEN (
    CREATE scheduler_task:⟨mail.dkim_provision⟩ CONTENT {
        module: "lyxal_mail",
        executor: "handler",
        target: "mail.dkim_provision",
        permission: "mail.dkim_provision.run",
        args_schema: NONE,
        queue: scheduler_queue:default,
        priority: 6,
        retry: { max_attempts: 3, strategy: "exponential", initial_delay: 30s, max_delay: 5m },
        timeout: 10m,
        unique_for: NONE,
        scope: "installation",
        state: "active",
        description: { fr: "Clés DKIM des domaines de courrier : création, rangement dans le coffre-fort, activation quand l'enregistrement DNS est publié", en: "DKIM keys of mail domains: creation, storage in the vault, activation once the DNS record is published" },
        created_at: time::now(),
        updated_at: time::now()
    }
) END;

-- Politiques MTA-STS des domaines destinataires (lot 7, sous-lot 7b, plan §5.1) : politiques qui
-- expirent dans moins de 24 heures relues (TXT puis HTTPS par lyxal_outbound), politiques
-- expirées depuis plus de 7 jours retirées. Toutes les heures ; handler de l'hôte (StsRefresher),
-- inscrit seulement sur un nœud qui envoie avec MTA-STS.
IF !record::exists(auth_permission:⟨mail.sts_refresh.run⟩) THEN (
    CREATE auth_permission:⟨mail.sts_refresh.run⟩ CONTENT { code: "mail.sts_refresh.run", module: "lyxal_groupware", scope: "installation", description: { fr: "Faire exécuter la relecture des politiques MTA-STS (réservée à l'hôte)", en: "Run the MTA-STS policy refresh (host only)" } }
) END;

IF !record::exists(scheduler_task:⟨mail.sts_refresh⟩) THEN (
    CREATE scheduler_task:⟨mail.sts_refresh⟩ CONTENT {
        module: "lyxal_mail",
        executor: "handler",
        target: "mail.sts_refresh",
        permission: "mail.sts_refresh.run",
        args_schema: NONE,
        queue: scheduler_queue:default,
        priority: 6,
        retry: { max_attempts: 3, strategy: "exponential", initial_delay: 30s, max_delay: 5m },
        timeout: 30m,
        unique_for: NONE,
        scope: "installation",
        state: "active",
        description: { fr: "Politiques MTA-STS des domaines destinataires : relecture avant expiration, retrait des politiques expirées", en: "MTA-STS policies of recipient domains: refresh before expiry, removal of expired policies" },
        created_at: time::now(),
        updated_at: time::now()
    }
) END;

-- Rapports DMARC et TLS émis (lot 7, sous-lot 7c, plan §7.4) : travaux des jours clos lus,
-- rapports écrits puis remis par la file d'envoi (origine report) ou en HTTPS (TLS-RPT), issue
-- notée. Toutes les heures ; handler de l'hôte (ReportSender), inscrit seulement quand
-- [reports] enabled et sur un nœud qui a le DNS.
IF !record::exists(auth_permission:⟨mail.report_send.run⟩) THEN (
    CREATE auth_permission:⟨mail.report_send.run⟩ CONTENT { code: "mail.report_send.run", module: "lyxal_groupware", scope: "installation", description: { fr: "Faire exécuter l'envoi des rapports DMARC et TLS émis (réservée à l'hôte)", en: "Run the sending of outgoing DMARC and TLS reports (host only)" } }
) END;

IF !record::exists(scheduler_task:⟨mail.report_send⟩) THEN (
    CREATE scheduler_task:⟨mail.report_send⟩ CONTENT {
        module: "lyxal_mail",
        executor: "handler",
        target: "mail.report_send",
        permission: "mail.report_send.run",
        args_schema: NONE,
        queue: scheduler_queue:default,
        priority: 6,
        retry: { max_attempts: 3, strategy: "exponential", initial_delay: 30s, max_delay: 5m },
        timeout: 30m,
        unique_for: NONE,
        scope: "installation",
        state: "active",
        description: { fr: "Rapports DMARC et TLS émis : écriture des rapports des jours clos et remise aux adresses publiées par les domaines", en: "Outgoing DMARC and TLS reports: writing the reports of closed days and delivering them to the addresses published by the domains" },
        created_at: time::now(),
        updated_at: time::now()
    }
) END;

-- Réentraînement anti-spam (lot 11, sous-lot 11d, plan §4.4) : modèle neuf des organisations dont
-- une étiquette a changé, fichiers des versions remplacées supprimés. Toutes les 12 heures ;
-- handler de l'hôte (SpamTrainer), sans effet sur un nœud sans anti-spam ou sans clé maîtresse.
IF !record::exists(auth_permission:⟨mail.spam_retrain.run⟩) THEN (
    CREATE auth_permission:⟨mail.spam_retrain.run⟩ CONTENT { code: "mail.spam_retrain.run", module: "lyxal_groupware", scope: "installation", description: { fr: "Faire exécuter le réentraînement anti-spam (réservée à l'hôte)", en: "Run the anti-spam retraining (host only)" } }
) END;

IF !record::exists(scheduler_task:⟨mail.spam_retrain⟩) THEN (
    CREATE scheduler_task:⟨mail.spam_retrain⟩ CONTENT {
        module: "lyxal_mail",
        executor: "handler",
        target: "mail.spam_retrain",
        permission: "mail.spam_retrain.run",
        args_schema: NONE,
        queue: scheduler_queue:default,
        priority: 6,
        retry: { max_attempts: 3, strategy: "exponential", initial_delay: 30s, max_delay: 5m },
        timeout: 1h,
        unique_for: NONE,
        scope: "installation",
        state: "active",
        description: { fr: "Anti-spam : réentraînement complet des modèles dont une étiquette a changé, suppression des fichiers des versions remplacées", en: "Anti-spam: full retraining of the models whose labels changed, removal of the files of replaced versions" },
        created_at: time::now(),
        updated_at: time::now()
    }
) END;

-- Agendas : purge et clés après une rotation (lot 16, CalendarMaintenance)
IF !record::exists(auth_permission:⟨calendar.maintenance.run⟩) THEN (
    CREATE auth_permission:⟨calendar.maintenance.run⟩ CONTENT { code: "calendar.maintenance.run", module: "lyxal_groupware", scope: "installation", description: { fr: "Faire exécuter la maintenance des agendas (réservée à l'hôte)", en: "Run the calendar maintenance (host only)" } }
) END;

IF !record::exists(scheduler_task:⟨calendar.maintenance⟩) THEN (
    CREATE scheduler_task:⟨calendar.maintenance⟩ CONTENT {
        module: "lyxal_calendar",
        executor: "handler",
        target: "calendar.maintenance",
        permission: "calendar.maintenance.run",
        args_schema: NONE,
        queue: scheduler_queue:default,
        priority: 7,
        retry: { max_attempts: 3, strategy: "exponential", initial_delay: 30s, max_delay: 5m },
        timeout: 30m,
        unique_for: NONE,
        scope: "installation",
        state: "active",
        description: { fr: "Maintenance des agendas : agendas supprimés et suppressions anciennes effacés, agendas des personnes parties, textes rescellés après une rotation de clé", en: "Calendar maintenance: deleted calendars and old deletions erased, calendars of departed people, texts resealed after a key rotation" },
        created_at: time::now(),
        updated_at: time::now()
    }
) END;

-- Contacts : purge et clés après une rotation (lot 19, ContactsMaintenance)
IF !record::exists(auth_permission:⟨contacts.maintenance.run⟩) THEN (
    CREATE auth_permission:⟨contacts.maintenance.run⟩ CONTENT { code: "contacts.maintenance.run", module: "lyxal_groupware", scope: "installation", description: { fr: "Faire exécuter la maintenance des contacts (réservée à l'hôte)", en: "Run the contacts maintenance (host only)" } }
) END;

IF !record::exists(scheduler_task:⟨contacts.maintenance⟩) THEN (
    CREATE scheduler_task:⟨contacts.maintenance⟩ CONTENT {
        module: "lyxal_contacts",
        executor: "handler",
        target: "contacts.maintenance",
        permission: "contacts.maintenance.run",
        args_schema: NONE,
        queue: scheduler_queue:default,
        priority: 7,
        retry: { max_attempts: 3, strategy: "exponential", initial_delay: 30s, max_delay: 5m },
        timeout: 30m,
        unique_for: NONE,
        scope: "installation",
        state: "active",
        description: { fr: "Maintenance des contacts : carnets supprimés et suppressions anciennes effacés, carnets des personnes parties, textes rescellés après une rotation de clé", en: "Contacts maintenance: deleted address books and old deletions erased, address books of departed people, texts resealed after a key rotation" },
        created_at: time::now(),
        updated_at: time::now()
    }
) END;
