-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : gardes et compteurs des tables anti-spam (lot 11, sous-lot 11b)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Appelées par les événements de events/mail_guards.surql, dans la transaction de chaque
-- écriture de mail_spam_model, mail_spam_sample, mail_spam_reputation, mail_spam_sender et
-- mail_quarantine, quelle qu'en soit l'origine (fonctions publiques, écriture directe,
-- suppression en cascade) : refus d'une écriture qui casse un invariant (THROW du code rendu),
-- puis compteurs d'échantillons du modèle de l'organisation et lecteurs des contenus tenus à
-- jour (plan du lot 11, §8.3).

-- ----------------------------------------------------------------------------
-- Identifiants (internes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_model_key($tenant: record<auth_organization>) -> record<mail_spam_model> {
    RETURN type::record("mail_spam_model", <string> record::id($tenant));
} COMMENT "Interne : identifiant de la fiche du modèle anti-spam d'une organisation (mail_spam_model:⟨<clé de l'organisation>⟩), un seul par organisation";

DEFINE FUNCTION OVERWRITE fn::mail_spam_sample_key($account: record<mail_account>, $content: record<mail_content>) -> record<mail_spam_sample> {
    RETURN type::record("mail_spam_sample", string::concat(<string> record::id($account), "_", <string> record::id($content)));
} COMMENT "Interne : identifiant de l'échantillon d'apprentissage d'un compte pour un contenu (mail_spam_sample:⟨<clé du compte>_<clé du contenu>⟩) : un seul par compte et par contenu, la dernière étiquette l'emporte";

DEFINE FUNCTION OVERWRITE fn::mail_spam_trap_key($tenant: record<auth_organization>, $digest: string) -> record<mail_spam_sample> {
    RETURN type::record("mail_spam_sample", string::concat("trap_", <string> record::id($tenant), "_", $digest));
} COMMENT "Interne : identifiant de l'échantillon d'un message reçu sur les adresses pièges d'une organisation (mail_spam_sample:⟨trap_<clé de l'organisation>_<empreinte>⟩) : un seul par message, quel que soit le nombre de pièges touchés et de nouvelles remises";

DEFINE FUNCTION OVERWRITE fn::mail_spam_reputation_key($account: record<mail_account>, $hash: string) -> record<mail_spam_reputation> {
    RETURN type::record("mail_spam_reputation", string::concat(<string> record::id($account), "_", $hash));
} COMMENT "Interne : identifiant de la fiche de réputation d'une identité hachée pour un compte (mail_spam_reputation:⟨<clé du compte>_<empreinte>⟩), lue sans index";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_refusal (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_refusal($table: string, $previous: any, $next: any) -> option<string> {
    -- Suppression emportée par celle de l'organisation (cascade) : toujours permise
    IF $next IS NONE AND !record::exists($previous.tenant) { RETURN NONE; };
    IF $next IS NONE AND $table != "mail_quarantine" { RETURN NONE; };
    LET $worker = fn::mail_can({ action: "worker" });
    IF $previous IS NOT NONE AND $next IS NOT NONE AND ($next.tenant != $previous.tenant OR $next.account != $previous.account) { RETURN "MAIL_WRITE_FORBIDDEN"; };
    IF $table = "mail_spam_model" {
        IF $previous IS NONE {
            -- Créée par le compte de service (clé) ou par la garde des échantillons (compteurs)
            RETURN IF $next.id != fn::mail_spam_model_key($next.tenant) OR $next.version != 0 OR $next.object IS NOT NONE OR array::len($next.retired) > 0 OR array::len($next.writing) > 0
                OR $next.lease IS NOT NONE OR $next.lease_generation != 0 OR $next.reset_at IS NOT NONE OR $next.trained_at IS NOT NONE
                OR ($next.key IS NOT NONE AND !$worker) { "MAIL_WRITE_FORBIDDEN" } ELSE { NONE };
        };
        -- Version et génération de bail jamais en recul
        IF $next.version < $previous.version OR $next.lease_generation < $previous.lease_generation { RETURN "MAIL_WRITE_FORBIDDEN"; };
        -- Clé posée une fois : seul un rescellement (même création) la change ; retirée par une remise à zéro seulement
        LET $reset = $next.reset_at IS NOT NONE AND ($previous.reset_at IS NONE OR $next.reset_at > $previous.reset_at);
        IF $previous.key IS NOT NONE AND $next.key IS NONE AND !$reset { RETURN "MAIL_WRITE_FORBIDDEN"; };
        IF $previous.key IS NOT NONE AND $next.key IS NOT NONE AND $next.key.created_at != $previous.key.created_at { RETURN "MAIL_WRITE_FORBIDDEN"; };
        IF $worker { RETURN NONE; };
        -- Hors compte de service : les compteurs et relabeled_at (tenus par la garde des échantillons, champs fermés
        -- aux écritures directes), ou une remise à zéro par l'administrateur, rien d'autre
        LET $moved = array::filter(["key", "bits", "version", "object", "retired", "writing", "trained_at", "retrained_at", "trained_kind", "lease", "lease_generation", "reset_at"], |$f| $previous[$f] != $next[$f]);
        IF array::len($moved) = 0 { RETURN NONE; };
        RETURN IF !$reset OR $next.key IS NOT NONE OR $next.object IS NOT NONE OR $next.lease IS NOT NONE OR $next.version != $previous.version OR $next.writing != $previous.writing
            OR $next.trained_at IS NOT NONE OR $next.retrained_at IS NOT NONE OR $next.trained_kind IS NOT NONE
            OR $next.retired != array::concat($previous.retired, IF $previous.object IS NONE { [] } ELSE { [$previous.object] }) { "MAIL_WRITE_FORBIDDEN" } ELSE { NONE };
    };
    IF $table = "mail_spam_sample" AND $next.source = "trap" {
        -- Adresse piège : compte de service seulement, sans compte ni contenu, toujours indésirable,
        -- traits présents dès la création et jamais changés, aucune réputation
        RETURN IF !$worker OR $next.account IS NOT NONE OR $next.content IS NOT NONE OR $next.label != "spam" OR array::len($next.reputation) > 0 OR $next.features IS NONE
            OR !string::starts_with(<string> record::id($next.id), string::concat("trap_", <string> record::id($next.tenant), "_"))
            OR ($previous IS NOT NONE AND ($previous.source != "trap" OR $previous.features != $next.features)) { "MAIL_WRITE_FORBIDDEN" } ELSE { NONE };
    };
    IF $table = "mail_spam_sample" {
        IF $next.account IS NONE OR $next.content IS NONE { RETURN "MAIL_WRITE_FORBIDDEN"; };
        IF $previous IS NONE {
            -- Identifiant tiré du compte et du contenu ; contenu du même compte, compte de l'organisation
            LET $content = (SELECT VALUE account FROM ONLY $next.content);
            LET $owner = (SELECT VALUE tenant FROM ONLY $next.account);
            IF $next.id != fn::mail_spam_sample_key($next.account, $next.content) OR $content != $next.account OR $owner != $next.tenant { RETURN "MAIL_WRITE_FORBIDDEN"; };
        } ELSE IF $next.content != $previous.content { RETURN "MAIL_WRITE_FORBIDDEN"; };
        IF $worker { RETURN NONE; };
        -- Titulaire (geste) : étiquette, source et dates seulement ; échantillon remis à apprendre,
        -- bail levé ; traits et identités de réputation réservés au worker
        RETURN IF $next.state != "pending" OR $next.lease IS NOT NONE
            OR ($previous IS NONE AND ($next.features IS NOT NONE OR array::len($next.reputation) > 0 OR $next.applied IS NOT NONE))
            OR ($previous IS NOT NONE AND ($next.features != $previous.features OR $next.reputation != $previous.reputation OR $next.applied != $previous.applied)) { "MAIL_WRITE_FORBIDDEN" } ELSE { NONE };
    };
    IF $table = "mail_spam_reputation" {
        IF $previous IS NONE {
            LET $owner = (SELECT VALUE tenant FROM ONLY $next.account);
            RETURN IF $owner != $next.tenant OR !string::starts_with(<string> record::id($next.id), string::concat(<string> record::id($next.account), "_")) { "MAIL_WRITE_FORBIDDEN" } ELSE { NONE };
        };
        RETURN IF $next.kind != $previous.kind { "MAIL_WRITE_FORBIDDEN" } ELSE { NONE };
    };
    IF $table = "mail_spam_sender" {
        -- Compte de l'organisation ; 500 entrées par compte, 5 000 pour l'organisation (décision J13)
        IF $next.account IS NOT NONE AND (SELECT VALUE tenant FROM ONLY $next.account) != $next.tenant { RETURN "MAIL_WRITE_FORBIDDEN"; };
        LET $limit = IF $next.account IS NONE { 5000 } ELSE { 500 };
        RETURN IF count(SELECT VALUE id FROM mail_spam_sender WHERE tenant = $next.tenant AND scope_key = $next.scope_key) > $limit { "MAIL_SPAM_SENDER_LIMIT" } ELSE { NONE };
    };
    IF $table = "mail_quarantine" {
        IF $previous IS NONE {
            -- Inscrite par le compte de service, sur un contenu stocké du même compte, jamais libérée
            LET $content = (SELECT account, state, size FROM ONLY $next.content);
            LET $owner = (SELECT VALUE tenant FROM ONLY $next.account);
            RETURN IF !$worker OR $content == NONE OR $content.account != $next.account OR $content.state != "stored" OR $content.size != $next.size OR $owner != $next.tenant
                OR !string::starts_with(<string> record::id($next.id), fn::mail_quarantine_key_text($next.account, $next.received_at))
                OR $next.entry.reception.spam.verdict != "quarantine" OR $next.released_at IS NOT NONE OR $next.expires_at <= $next.received_at { "MAIL_WRITE_FORBIDDEN" } ELSE { NONE };
        };
        -- Compte désactivé : rien ne s'efface ni ne se libère, sauf par l'exploitation
        IF !$worker AND (SELECT VALUE state FROM ONLY $previous.account) = "disabled" { RETURN "MAIL_ACCOUNT_DISABLED"; };
        IF $next IS NONE { RETURN NONE; };
        -- Libérée une fois, jamais rouverte, avec le message inscrit sur son contenu ; rien d'autre ne change
        IF $previous.released_at IS NOT NONE AND $next.released_at != $previous.released_at { RETURN "MAIL_QUARANTINE_RELEASED"; };
        LET $releasing = $previous.released_at IS NONE AND $next.released_at IS NOT NONE;
        RETURN IF $next.content != $previous.content OR (IF $releasing {
            $next.entry IS NOT NONE OR array::len((SELECT VALUE messages FROM ONLY type::record("mail_search_doc", record::id($next.content))) ?? []) = 0
        } ELSE { $next.entry != $previous.entry }) { "MAIL_WRITE_FORBIDDEN" } ELSE { NONE };
    };
    RETURN NONE;
} COMMENT "Interne : garde d'une écriture dans une table anti-spam ($table ; $previous, $next : NONE à la création, à la suppression), appelée par les événements de garde ; NONE, ou le code MAIL_* du refus. Organisation et compte immuables ; suppression emportée par l'organisation toujours permise. Modèle : identifiant tiré de l'organisation, créé vierge (clé posée par le compte de service seulement), version et génération de bail jamais en recul, clé posée une fois (rescellement de même création permis), retirée par une remise à zéro seulement ; hors compte de service, compteurs ou remise à zéro (date avancée, clé, fichier, bail et dates d'entraînement retirés, fichier courant ajouté aux fichiers à supprimer, version inchangée) seulement. Échantillon : identifiant tiré du compte et du contenu, contenu du même compte, compte de l'organisation, contenu immuable ; hors compte de service (geste du titulaire), état pending, bail levé, traits, identités et étiquette comptée inchangés. Réputation : compte de l'organisation, identifiant préfixé par la clé du compte, sorte immuable. Liste d'expéditeurs : compte de l'organisation, 500 entrées par compte et 5 000 pour l'organisation (MAIL_SPAM_SENDER_LIMIT). Quarantaine : inscrite par le compte de service sur un contenu stocké du même compte et de même taille, identifiant tiré du compte et de la date de réception, verdict quarantine, échéance après la réception ; libérée une fois (MAIL_QUARANTINE_RELEASED), seulement avec un message inscrit sur son contenu et les champs de l'inscription retirés ; contenu immuable ; compte désactivé : ni libération ni retrait hors exploitation (MAIL_ACCOUNT_DISABLED)";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_counters_apply (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_counters_apply($table: string, $previous: any, $next: any) -> none {
    -- Suppression emportée par celle de l'organisation : tout part avec elle
    IF $next IS NONE AND !record::exists($previous.tenant) { RETURN NONE; };
    IF $table = "mail_spam_sample" {
        LET $ham = (IF $next IS NOT NONE AND $next.label = "ham" { 1 } ELSE { 0 }) - (IF $previous IS NOT NONE AND $previous.label = "ham" { 1 } ELSE { 0 });
        LET $spam = (IF $next IS NOT NONE AND $next.label = "spam" { 1 } ELSE { 0 }) - (IF $previous IS NOT NONE AND $previous.label = "spam" { 1 } ELSE { 0 });
        IF $ham = 0 AND $spam = 0 { RETURN NONE; };
        -- Étiquette changée : ce que le modèle a appris sous l'ancienne ne s'oublie qu'au réentraînement complet
        LET $relabeled = $previous IS NOT NONE AND $next IS NOT NONE;
        LET $tenant = ($next ?? $previous).tenant;
        LET $model = fn::mail_spam_model_key($tenant);
        LET $counts = (SELECT ham_samples, spam_samples FROM ONLY $model);
        IF $counts == NONE {
            CREATE $model CONTENT { tenant: $tenant, bits: fn::mail_settings_effective({ tenant: $tenant }).spam_model_bits, ham_samples: math::max([0, $ham]), spam_samples: math::max([0, $spam]) } RETURN NONE;
        } ELSE {
            UPDATE $model SET ham_samples = math::max([0, $counts.ham_samples + $ham]), spam_samples = math::max([0, $counts.spam_samples + $spam]),
                relabeled_at = IF $relabeled { time::now() } ELSE { relabeled_at } RETURN NONE;
        };
    };
    IF $table = "mail_quarantine" {
        -- Lectrice du contenu, comme un message : le contenu reste stocké et sa place reste comptée
        -- tant qu'elle le lit, jusqu'à sa libération ou son retrait
        LET $before_held = $previous IS NOT NONE AND $previous.released_at IS NONE;
        LET $after_held = $next IS NOT NONE AND $next.released_at IS NONE;
        IF $after_held AND !$before_held {
            UPDATE $next.content SET refs += 1, expires_at = NONE RETURN NONE;
            UPDATE $next.account SET used_bytes += $next.size, quarantine_count += 1,
                quarantine_oldest = IF quarantine_oldest IS NONE OR $next.received_at < quarantine_oldest { $next.received_at } ELSE { quarantine_oldest } RETURN NONE;
        };
        IF $before_held AND !$after_held {
            IF record::exists($previous.content) { fn::mail_content_release($previous.content); };
            LET $owner = (SELECT state, quarantine_oldest FROM ONLY $previous.account);
            IF $owner == NONE { RETURN NONE; };
            -- Le plus ancien ne se relit que s'il s'en va (jamais pour un compte en purge)
            LET $oldest = IF $owner.state = "deleting" OR $owner.quarantine_oldest != $previous.received_at { $owner.quarantine_oldest } ELSE {
                array::first(SELECT VALUE received_at FROM mail_quarantine WHERE account = $previous.account AND released_at IS NONE AND id != $previous.id ORDER BY received_at LIMIT 1)
            };
            -- Retiré : de la place se libère ; libéré : elle passe au message inscrit
            UPDATE $previous.account SET used_bytes -= $previous.size, quarantine_count -= 1, quarantine_oldest = $oldest,
                quota_exceeded_at = IF $next IS NONE AND $previous.size > 0 { NONE } ELSE { quota_exceeded_at } RETURN NONE;
        };
    };
    RETURN NONE;
} COMMENT "Interne : compteurs tenus après une écriture anti-spam ($table ; $previous, $next) : échantillons sains et indésirables de l'organisation sur la fiche de son modèle (créée vierge au premier échantillon, taille de l'installation), selon l'étiquette ajoutée, changée (relabeled_at : réentraînement complet dû) ou retirée ; quarantaine : lecteur du contenu, volume du compte, nombre et plus ancien message retenus (ajout ; retrait ou libération : fn::mail_content_release, date du dépassement de quota effacée par un retrait). Rien quand l'organisation est supprimée";
