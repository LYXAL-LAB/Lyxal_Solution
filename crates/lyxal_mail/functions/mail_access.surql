-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : droits, réglages effectifs, compte de la session, numéros de modification
-- MODULE    : lyxal_mail
-- ============================================================================
-- Contrôle unique des droits (fn::mail_can), utilisé par les PERMISSIONS des tables et par les
-- fonctions publiques, sur le modèle de fn::storage_can. Fonctions internes : COMMENT « Interne ».

-- ----------------------------------------------------------------------------
-- fn::mail_can (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_can($params: object) -> bool {
    IF fn::auth_session_valid({}).system { RETURN true; };
    IF $params.action = "worker" { RETURN fn::auth_has_permission({ permission: "mail.worker" }); };
    IF $params.action = "manage" {
        RETURN IF $params.tenant IS NONE {
            fn::auth_has_permission({ permission: "mail.installation.manage" })
        } ELSE {
            fn::auth_has_permission({ permission: "mail.domain.manage", tenant: $params.tenant })
        };
    };
    IF $params.action = "settings" {
        RETURN $params.tenant IS NONE
            OR fn::auth_has_permission({ permission: "mail.mailbox.access", tenant: $params.tenant })
            OR fn::auth_has_permission({ permission: "mail.domain.manage", tenant: $params.tenant })
            OR fn::auth_has_permission({ permission: "mail.worker" });
    };
    -- Envoi (lot 6) : déposer sous ses adresses (mail.send), par le contrat des modules
    -- (mail.relay), ou en origine forward / dsn (compte de service)
    IF $params.action = "send" { RETURN $params.tenant IS NOT NONE AND fn::auth_has_permission({ permission: "mail.send", tenant: $params.tenant }); };
    IF $params.action = "relay" { RETURN fn::auth_has_permission({ permission: "mail.relay" }); };
    IF $params.action = "submit" {
        RETURN IF $params.origin = "submission" {
            $params.tenant IS NOT NONE AND fn::auth_has_permission({ permission: "mail.send", tenant: $params.tenant })
        } ELSE IF $params.origin = "module" {
            fn::auth_has_permission({ permission: "mail.relay" })
        } ELSE {
            fn::auth_has_permission({ permission: "mail.worker" })
        };
    };
    IF $params.action = "sender" {
        -- Titulaire qui envoie : l'identité du compte (account, ou identity) est celle de la
        -- session, avec mail.send dans l'organisation (lecture de ses adresses et de son compte)
        LET $holder = IF $params.account IS NONE { $params.identity } ELSE { (SELECT VALUE identity FROM ONLY $params.account) };
        RETURN $params.tenant IS NOT NONE AND $holder IS NOT NONE AND $auth IS NOT NONE AND $holder = $auth.identity
            AND fn::auth_has_permission({ permission: "mail.send", tenant: $params.tenant });
    };
    IF $params.action = "submission" {
        -- Titulaire d'un dépôt authentifié (jamais l'administrateur de l'organisation, M11),
        -- mail.relay pour les envois des modules, sinon compte de service
        IF $params.origin = "submission" AND $params.owner IS NOT NONE AND $auth IS NOT NONE AND $params.owner = $auth.identity
            AND fn::auth_has_permission({ permission: "mail.send", tenant: $params.tenant }) { RETURN true; };
        IF $params.origin = "module" AND fn::auth_has_permission({ permission: "mail.relay" }) { RETURN true; };
        RETURN fn::auth_has_permission({ permission: "mail.worker" });
    };
    IF $params.action = "sieve" {
        -- Scripts Sieve (lot 10, §7) : titulaire du compte seulement, jamais l'administrateur
        -- (décision M11) ni le compte de service (qui lit les scripts actifs pour la remise)
        LET $holder = IF $params.account IS NONE { $params.identity } ELSE { (SELECT VALUE identity FROM ONLY $params.account) };
        RETURN $params.tenant IS NOT NONE AND $holder IS NOT NONE AND $auth IS NOT NONE AND $holder = $auth.identity
            AND fn::auth_has_permission({ permission: "mail.mailbox.access", tenant: $params.tenant });
    };
    -- Rapports reçus (sous-lot 7a, question Q15) : lecture par mail.report.read dans
    -- l'organisation du domaine ; écriture réservée au compte de service (action worker)
    IF $params.action = "report" { RETURN $params.tenant IS NOT NONE AND fn::auth_has_permission({ permission: "mail.report.read", tenant: $params.tenant }); };
    IF $params.action = "mailbox" {
        -- Titulaire :l'identité du compte est celle de la session (lue sur le compte, sauf si
        -- l'appelant la fournit : permissions de mail_account elle-même) ; sinon compte de service
        LET $owner = IF $params.account IS NONE { $params.identity } ELSE { (SELECT VALUE identity FROM ONLY $params.account) };
        IF $params.tenant IS NOT NONE AND $owner IS NOT NONE AND $auth IS NOT NONE AND $owner = $auth.identity {
            RETURN fn::auth_has_permission({ permission: "mail.mailbox.access", tenant: $params.tenant });
        };
        RETURN fn::auth_has_permission({ permission: "mail.worker" });
    };
    RETURN false;
} COMMENT "Interne : vrai si l'appelant peut effectuer l'action ({ action, tenant, account, identity }) : session système → toujours ; worker → mail.worker ; manage → mail.domain.manage dans l'organisation (mail.installation.manage sans tenant), jamais le contenu des boîtes (décision M11) ; settings → lecture des limites (installation : tous ; organisation : ses membres qui ont une boîte, ses administrateurs, le compte de service) ; mailbox → mail.mailbox.access dans l'organisation et identité du compte (account, ou identity) égale à celle de la session, ou mail.worker ; send → mail.send dans l'organisation ; sender → titulaire du compte (account, ou identity) avec mail.send ; relay → mail.relay ; submit (création d'un envoi, { tenant, origin }) → mail.send (submission), mail.relay (module), mail.worker (forward, dsn) ; submission (lecture et écriture d'un envoi, { tenant, owner, origin }) → titulaire d'un dépôt authentifié avec mail.send, mail.relay pour un envoi de module, ou mail.worker ; sieve (scripts Sieve, lot 10) → titulaire du compte (account, ou identity) avec mail.mailbox.access, jamais le compte de service ni l'administrateur ; report (rapports reçus, sous-lot 7a) → mail.report.read dans l'organisation. Jamais d'erreur";

-- ----------------------------------------------------------------------------
-- fn::mail_settings_effective (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_settings_effective($params: object) -> object {
    LET $base = (SELECT * FROM ONLY mail_settings WHERE scope_key = "installation" LIMIT 1) ?? {};
    LET $own = IF $params.tenant IS NONE { {} } ELSE {
        (SELECT * FROM ONLY mail_settings WHERE scope_key = <string> record::id($params.tenant) LIMIT 1) ?? {}
    };
    RETURN {
        max_message_bytes: $own.max_message_bytes ?? $base.max_message_bytes ?? 52428800,
        default_quota_bytes: $own.default_quota_bytes ?? $base.default_quota_bytes,
        tombstone_retention_days: $own.tombstone_retention_days ?? $base.tombstone_retention_days ?? 30,
        max_mailboxes_per_account: $own.max_mailboxes_per_account ?? $base.max_mailboxes_per_account ?? 1000,
        max_addresses_per_account: $own.max_addresses_per_account ?? $base.max_addresses_per_account ?? 100,
        max_keywords_per_message: $own.max_keywords_per_message ?? $base.max_keywords_per_message ?? 50,
        -- Mots-clés d'un dossier (lot 8) : celui de l'organisation, plafonné par celui de l'installation
        max_keywords_per_mailbox: math::min([$own.max_keywords_per_mailbox ?? 10000, $base.max_keywords_per_mailbox ?? 1000]),
        -- Limites d'envoi : celle de l'organisation, plafonnée par celle de l'installation (E16)
        send_recipients_per_message: math::min([$own.send_recipients_per_message ?? 1000, $base.send_recipients_per_message ?? 100]),
        send_messages_per_day: math::min([$own.send_messages_per_day ?? 1000000, $base.send_messages_per_day ?? 1000]),
        send_recipients_per_day: math::min([$own.send_recipients_per_day ?? 10000000, $base.send_recipients_per_day ?? 2000]),
        module_messages_per_hour: math::min([$own.module_messages_per_hour ?? 10000000, $base.module_messages_per_hour ?? 10000]),
        forward_messages_per_day: math::min([$own.forward_messages_per_day ?? 10000000, $base.forward_messages_per_day ?? 10000]),
        -- File d'envoi : installation seulement (E6)
        retry_intervals: $base.retry_intervals ?? [5, 10, 20, 40, 80, 120],
        retry_jitter_percent: $base.retry_jitter_percent ?? 10,
        delay_notice_hours: $base.delay_notice_hours ?? 4,
        expire_hours: $base.expire_hours ?? 120,
        -- Filtres Sieve (lot 10, §6) : limites de l'organisation plafonnées par celles de
        -- l'installation ; la période des réponses d'absence de l'installation est un plancher
        sieve_max_scripts: math::min([$own.sieve_max_scripts ?? 256, $base.sieve_max_scripts ?? 32]),
        sieve_max_script_bytes: math::min([$own.sieve_max_script_bytes ?? 1048576, $base.sieve_max_script_bytes ?? 65536]),
        sieve_max_total_bytes: math::min([$own.sieve_max_total_bytes ?? 16777216, $base.sieve_max_total_bytes ?? 1048576]),
        sieve_max_redirects: math::min([$own.sieve_max_redirects ?? 10, $base.sieve_max_redirects ?? 3]),
        sieve_redirect_external: $own.sieve_redirect_external ?? $base.sieve_redirect_external ?? false,
        sieve_vacation_min_seconds: math::max([$own.sieve_vacation_min_seconds ?? $base.sieve_vacation_min_seconds ?? 86400, $base.sieve_vacation_min_seconds ?? 3600]),
        sieve_duplicate_max_seconds: math::min([$own.sieve_duplicate_max_seconds ?? 2592000, $base.sieve_duplicate_max_seconds ?? 604800]),
        -- Rapports reçus (sous-lot 7a) : conservation de l'installation ; rapports par domaine et
        -- par jour de l'organisation, plafonnés par l'installation
        report_retention_days: $base.report_retention_days ?? 180,
        reports_per_domain_per_day: math::min([$own.reports_per_domain_per_day ?? 100000, $base.reports_per_domain_per_day ?? 500]),
        -- Rapports émis (sous-lot 7c) : messages par jour UTC, de l'installation
        report_messages_per_day: $base.report_messages_per_day ?? 5000,
        -- Envoi JMAP (sous-lot 12f) : délai d'annulation de l'organisation, sinon de l'installation
        send_undo_seconds: $own.send_undo_seconds ?? $base.send_undo_seconds ?? 0,
        -- Dérogation DMARC par ARC (sous-lot 7d, décision Q12) : scelleurs de confiance de
        -- l'installation, aucun par défaut
        arc_trusted_sealers: $base.arc_trusted_sealers ?? [],
        -- Anti-spam (lot 11, §5) : listes DNS, modèle et conservation de l'installation ; seuils,
        -- surcharges et apprentissage de l'organisation, sinon de l'installation
        spam_dnsbl: $base.spam_dnsbl ?? [],
        spam_dnsbl_key: $base.spam_dnsbl_key,
        spam_model_bits: $base.spam_model_bits ?? 20,
        spam_min_samples: $base.spam_min_samples ?? 100,
        spam_sample_retention_days: $base.spam_sample_retention_days ?? 180,
        spam_quarantine_retention_days: $base.spam_quarantine_retention_days ?? 30,
        spam_enabled: $own.spam_enabled ?? $base.spam_enabled ?? true,
        spam_junk_score: $own.spam_junk_score ?? $base.spam_junk_score ?? 5.0,
        spam_quarantine_score: $own.spam_quarantine_score ?? $base.spam_quarantine_score,
        spam_reject_score: $own.spam_reject_score ?? $base.spam_reject_score,
        spam_scores: object::extend($base.spam_scores ?? {}, $own.spam_scores ?? {}),
        spam_learning: $own.spam_learning ?? $base.spam_learning ?? true,
        spam_learn_replies: $own.spam_learn_replies ?? $base.spam_learn_replies ?? true,
        spam_traps: $own.spam_traps ?? $base.spam_traps ?? true
    };
} COMMENT "Interne : réglages effectifs ({ tenant }) : organisation, sinon installation, sinon valeurs par défaut (décision M18 : message de 50 Mio au plus, aucun quota par défaut ; 30 jours de conservation des effacements, M17 ; 1 000 dossiers, 100 adresses par compte, 50 mots-clés par message ; 1 000 mots-clés en usage par dossier, celui de l'organisation plafonné par celui de l'installation). Envoi (lot 6) : limites de l'organisation plafonnées par celles de l'installation (100 destinataires par message, 1 000 messages et 2 000 destinataires par compte et par jour, 10 000 messages des modules par heure, 10 000 transferts par jour) ; file réglée par l'installation (essais après 5, 10, 20, 40, 80 puis 120 min, ± 10 %, avis de retard à 4 h, expiration à 120 h). Filtres Sieve (lot 10) : limites de l'organisation plafonnées par celles de l'installation (32 scripts par compte, 64 Kio par script, 1 Mio par compte, 3 redirections par message, 7 jours pour duplicate), redirection extérieure fermée sauf réglage de l'organisation (sinon de l'installation), période des réponses d'absence d'un jour par défaut (l'organisation descend jusqu'au plancher de l'installation : une heure sans réglage). Rapports reçus (sous-lot 7a) : conservation de 180 jours (installation), 500 rapports par domaine et par jour (organisation plafonnée par l'installation). Rapports émis (sous-lot 7c) : 5 000 messages par jour UTC (installation). Scelleurs ARC de confiance (sous-lot 7d) : ceux de l'installation, aucun par défaut. Anti-spam (lot 11) : zones DNS (aucune), clé DQS, taille du modèle (2^20), seuil d'activité du classifieur (100 échantillons sains et 100 indésirables), conservation des échantillons (180 jours) et de la quarantaine (30 jours) de l'installation ; analyse (vraie), seuil Junk (5,0), quarantaine et refus (absents : désactivés), apprentissage et réponses (vrais) de l'organisation, sinon de l'installation ; surcharges des scores de l'installation étendues par celles de l'organisation";

-- ----------------------------------------------------------------------------
-- fn::mail_session_account (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_session_account($account: any) -> option<record<mail_account>> {
    IF $account IS NOT NONE { RETURN $account; };
    LET $context = fn::auth_context({});
    IF !$context.ok OR $context.data.identity IS NONE OR $context.data.organization IS NONE { RETURN NONE; };
    RETURN (SELECT VALUE id FROM ONLY mail_account WHERE tenant = $context.data.organization AND identity = $context.data.identity LIMIT 1);
} COMMENT "Interne : compte visé ($account), ou, s'il est absent, compte de l'identité de la session dans son organisation active ; NONE sans session d'identité ou sans compte";

-- ----------------------------------------------------------------------------
-- fn::mail_address_normalize (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_address_normalize($local_part: string, $domain: string) -> object {
    LET $local = fn::sanitize_lowercase(fn::sanitize_trim($local_part));
    LET $address = string::concat($local, "@", $domain);
    -- Décision M10 : partie locale ASCII (dot-atom de la RFC 5322, 64 caractères au plus)
    LET $valid = fn::validation_ascii($local, false, false).valid
        AND fn::validation_max_length($local, 64).valid
        AND fn::validation_regex($local, "^[a-z0-9!#$%&'*+/=?^_`{|}~-]+(\\.[a-z0-9!#$%&'*+/=?^_`{|}~-]+)*$").valid
        AND fn::validation_email($address, 254).valid;
    RETURN { valid: $valid, local_part: $local, address: $address };
} COMMENT "Interne : partie locale nettoyée (espaces retirés, minuscules) et adresse complète sur le domaine ($local_part, $domain) ; valid : partie locale ASCII en dot-atom de 64 caractères au plus et adresse e-mail valide de 254 caractères au plus (lyxal_core). { valid, local_part, address }";

-- ----------------------------------------------------------------------------
-- fn::mail_modseq_next (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_modseq_next($account: record<mail_account>) -> int {
    RETURN ((SELECT VALUE modseq FROM ONLY $account) ?? 0) + 1;
} COMMENT "Interne : prochain numéro de modification du compte ($account). Une écriture le pose sur ce qu'elle change (message, dossier) ; la garde de la table l'exige au moins égal au dernier numéro du compte et l'événement de compteurs fait avancer le compte (fn::mail_counters_apply), dans la même transaction : deux écritures concurrentes d'un compte se heurtent sur sa fiche (décision M6)";

-- ----------------------------------------------------------------------------
-- fn::mail_thread_assign (interne)
-- ----------------------------------------------------------------------------
-- Modèle : Mox, store/threads.go (commit b32f0de) ; règle de la décision M7.

DEFINE FUNCTION OVERWRITE fn::mail_thread_assign($params: object) -> object {
    -- Ancêtres du plus proche au plus lointain : In-Reply-To, puis References à rebours, puis le
    -- Message-ID lui-même (autre exemplaire du même message) ; 50 au plus
    LET $ancestors = array::distinct(array::concat($params.in_reply_to ?? [], array::reverse($params.references ?? [])));
    LET $candidates = array::slice(array::distinct(array::concat($ancestors, IF $params.message_id IS NONE { [] } ELSE { [$params.message_id] })), 0, 50);
    LET $found = array::filter(array::map($candidates, |$candidate|
        (SELECT thread, base_subject FROM ONLY mail_message WHERE account = $params.account AND message_id = $candidate LIMIT 1)
    ), |$row| $row IS NOT NONE);
    IF array::len($found) > 0 AND ($params.is_report OR $found[0].base_subject = $params.base_subject) {
        RETURN { thread: $found[0].thread, orphan: false };
    };
    RETURN { thread: <string> rand::uuid::v7(), orphan: array::len($found) = 0 AND array::len($ancestors) > 0 };
} COMMENT "Interne : fil d'un message inscrit ({ account, message_id, in_reply_to, references, base_subject, is_report }) : celui du premier ancêtre trouvé dans le compte (In-Reply-To, puis References du plus proche au plus lointain, puis un message de même Message-ID), si le sujet de base est égal ou si le message est un avis de non-remise ; sinon un nouveau fil (UUID v7). Jamais de fusion après coup (décision M7) ; orphan : réponse dont aucun ancêtre n'est trouvé. { thread, orphan }";

-- ----------------------------------------------------------------------------
-- fn::mail_content_release (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_content_release($content: record<mail_content>) -> none {
    LET $row = (SELECT refs, state FROM ONLY $content);
    IF $row == NONE { RETURN NONE; };
    IF $row.refs <= 1 {
        UPDATE $content SET refs = 0, state = IF $row.state = "stored" { "released" } ELSE { $row.state }, expires_at = time::now();
    } ELSE {
        UPDATE $content SET refs -= 1;
    };
    RETURN NONE;
} COMMENT "Interne : un message cesse de lire ce contenu ($content) ; au dernier lecteur, le contenu passe à released : il est retiré avec son fichier par la maintenance (fn::mail_content_expire), dans une même transaction. Appelée par l'événement des messages";

-- ----------------------------------------------------------------------------
-- Identifiants ordonnés des messages (internes, décision P1)
-- ----------------------------------------------------------------------------
-- SurrealDB 3.3.4 évalue la permission d'une table sur chaque ligne parcourue : une lecture doit ne
-- parcourir que ce qu'elle rend. Une plage d'identifiants bornée le fait. Un index d'un seul champ
-- aussi, dans une fonction, à trois conditions : WITH INDEX (sinon une égalité à côté fait prendre un
-- autre index, donc un autre ordre), LIMIT, et pas d'ORDER BY (avec lui, toute la plage est lue). Les
-- fiches viennent alors dans l'ordre croissant de l'index (essai « dates mêlées », tests/plages).
-- Les clés sont des textes de largeur fixe (entiers décalés, sans remplissage) :
-- <clé du dossier>_<10^10 + UID> pour l'identifiant de mail_message ; pour les lectures par date, du
-- plus récent au plus ancien, <clé du dossier>_<5·10^17 − µs>_<2·10^10 − UID> (mailbox_order) et
-- <clé du compte>_<5·10^17 − µs>_<email_id> (account_order).

DEFINE FUNCTION OVERWRITE fn::mail_message_key_text($mailbox: record<mail_mailbox>, $uid: int) -> string {
    RETURN string::concat(<string> record::id($mailbox), "_", <string> (10000000000 + $uid));
} COMMENT "Interne : clé (texte) de l'identifiant du message d'UID $uid (0 à 4 294 967 296 : bornes de plage comprises) dans le dossier $mailbox ; l'ordre des clés est celui des UID";

DEFINE FUNCTION OVERWRITE fn::mail_message_key($mailbox: record<mail_mailbox>, $uid: int) -> record<mail_message> {
    RETURN type::record("mail_message", fn::mail_message_key_text($mailbox, $uid));
} COMMENT "Interne : identifiant du message d'UID $uid dans le dossier $mailbox (mail_message:⟨<clé du dossier>_<10^10 + UID>⟩), posé à l'inscription et vérifié par la garde";

DEFINE FUNCTION OVERWRITE fn::mail_message_date_key_text($mailbox: record<mail_mailbox>, $received_at: datetime, $uid: int) -> string {
    RETURN string::concat(<string> record::id($mailbox), "_", <string> (500000000000000000 - time::micros($received_at)), "_", <string> (20000000000 - $uid));
} COMMENT "Interne : clé (texte) d'un message (date interne $received_at, UID $uid) dans son dossier $mailbox : l'ordre croissant des clés va de la date la plus récente à la plus ancienne, puis de l'UID le plus grand au plus petit ; largeur fixe de l'an 0 à l'an 9999";

DEFINE FUNCTION OVERWRITE fn::mail_account_date_key_text($account: record<mail_account>, $received_at: datetime, $email_id: string) -> string {
    RETURN string::concat(<string> record::id($account), "_", <string> (500000000000000000 - time::micros($received_at)), "_", $email_id);
} COMMENT "Interne : clé (texte) d'un message dans tout son compte $account : l'ordre croissant des clés va de la date interne la plus récente à la plus ancienne, puis suit email_id ; largeur fixe de l'an 0 à l'an 9999";

