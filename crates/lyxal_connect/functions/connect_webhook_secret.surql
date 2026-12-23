-- ============================================================================
-- FONCTIONS : adresse réaffichée, rotation du secret de signature, secret de la poignée de main
-- MODULE    : lyxal_connect
-- ============================================================================
-- Plan §5.4 (PR A4). La clé de l'adresse et les secrets de signature restent dans lyxal_secrets
-- ({ secret, key } au chemin du point) : ces fonctions ne les lisent jamais, elles tiennent les
-- chemins et les dates ; l'hôte lit, tire (OsRng) et range les valeurs. Chaque réaffichage et
-- chaque étape d'une rotation est journalisé (événement connect_webhook_secret_event).
--
-- Rotation sans coupure : fn::connect_webhook_rotate_begin (au nom de l'appelant) réserve le chemin
-- du nouveau secret (rotation en attente, acceptée à la réception dès son rangement) ; l'hôte range
-- le nouveau secret (et recrée l'abonnement chez le fournisseur avec lui), puis
-- fn::connect_webhook_rotate_commit (session système) bascule : le nouveau secret est en service,
-- l'ancien reste accepté pendant le chevauchement (24 h par défaut, 1 h à 7 jours), puis la tâche
-- connect.purge le détruit (fn::connect_webhook_rotation_cleanup). Un abonnement recréé chez le
-- fournisseur (canal Google, abonnement Microsoft, point Stripe, Qonto, Pennylane) garde l'ancien
-- pendant le chevauchement (previous_subscription : ses renvois ne sont pas perdus) ; à la fin du
-- chevauchement, la tâche connect.purge le supprime au mieux chez le fournisseur
-- (fn::connect_webhook_previous_due, fn::connect_webhook_previous_removed : échec compté et
-- repris à la purge suivante, abandon après trois essais) avant de détruire l'ancien secret
-- (décision du CTO du 2026-12-02). Un échec de l'hôte abandonne la
-- rotation (fn::connect_webhook_rotate_abort : nouveau secret détruit) ; une rotation restée en
-- attente plus de 15 minutes (arrêt du nœud) est abandonnée par la purge.
--
-- Abonnement modifié en place (crochet GitHub, webhook Brevo) : le nouveau secret est envoyé au
-- fournisseur, qui peut l'appliquer sans que la réponse arrive (issue inconnue). L'hôte marque
-- l'envoi avant de le faire (fn::connect_webhook_rotate_remote_mark) ; dès lors le nouveau secret
-- n'est détruit que si le fournisseur a confirmé garder l'ancien (abandon avec
-- provider_unchanged). Sans confirmation, la rotation bascule « à issue inconnue »
-- (rotation_unsettled_at : ancien et nouveau secrets acceptés, ancien jamais détruit) ; la tâche
-- connect.webhook_renew réécrit le nouveau secret chez le fournisseur, puis
-- fn::connect_webhook_rotate_settled rend à l'ancien secret une fin de chevauchement ordinaire.

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_url_reveal
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_url_reveal($params: object) {
    LET $loaded = fn::connect_webhook_load($params);
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    LET $row = $loaded.row;
    IF $row.state != "active" { RETURN fn::error_result("CONNECT_WEBHOOK_STATE_INVALID", $loaded.language, { state: $row.state }); };
    LET $trigger = fn::connect_webhook_trigger($row);
    IF $trigger IS NONE { RETURN fn::error_result("CONNECT_TRIGGER_NOT_FOUND", $loaded.language, { trigger: $row.trigger }); };
    -- Écriture principale : réaffichage compté et daté, journalisé (webhook.url_reveal)
    LET $updated = (UPDATE ONLY $row.id SET url_reveals = ($row.url_reveals ?? 0) + 1, url_revealed_at = time::now() RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $loaded.language, { table: "connect_webhook" }); };
    RETURN fn::result_ok(object::extend(fn::connect_webhook_view($updated), { handshake: $trigger.handshake, secret: $trigger.secret ?? "generated" }));
} COMMENT "Réaffiche l'adresse d'un point d'arrivée actif ({ webhook }) au nom de l'appelant : réaffichage compté, daté et journalisé (webhook.url_reveal). Rend le point d'arrivée (chemin du secret en service, où l'hôte lit la clé de l'adresse : lyxal_secrets), la poignée de main et l'origine du secret ; jamais la clé elle-même. Point retiré ou expiré : CONNECT_WEBHOOK_STATE_INVALID. Droit connect.webhook.manage ; installation : connect.installation.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_rotate_begin
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_rotate_begin($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            webhook: { pipeline: [{ rule: "record", options: { expected_table: "connect_webhook" } }], required: true },
            overlap_seconds: { pipeline: [{ rule: "integer", options: { min_value: 3600, max_value: 604800 } }], default: 86400 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $row = (SELECT * FROM ONLY $p.webhook);
    IF $row == NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    IF !fn::connect_can({ action: "webhook_manage", tenant: $row.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    IF $row.state != "active" { RETURN fn::error_result("CONNECT_WEBHOOK_STATE_INVALID", $p.language, { state: $row.state }); };
    -- Une rotation à la fois : en attente, ou ancien secret encore accepté (chevauchement)
    IF $row.rotation IS NOT NONE OR $row.previous_secret_path IS NOT NONE OR $row.previous_subscription IS NOT NONE {
        RETURN fn::error_result("CONNECT_WEBHOOK_ROTATION_IN_PROGRESS", $p.language, { previous_valid_until: $row.previous_valid_until });
    };
    LET $trigger = fn::connect_webhook_trigger($row);
    IF $trigger IS NONE { RETURN fn::error_result("CONNECT_TRIGGER_NOT_FOUND", $p.language, { trigger: $row.trigger }); };
    -- Secret reçu à la poignée de main (Asana, Notion) : choisi par le fournisseur, jamais changé ici
    IF ($trigger.secret ?? "generated") = "handshake" { RETURN fn::error_result("CONNECT_WEBHOOK_STATE_INVALID", $p.language, { state: $row.state, secret: "handshake" }); };
    LET $rank = ($row.rotations ?? 0) + 1;
    LET $updated = (UPDATE ONLY $row.id SET rotations = $rank, rotation = {
        secret_path: fn::connect_webhook_secret_base($row.id) + "_r" + <string> $rank,
        overlap: duration::from_secs($p.overlap_seconds),
        requested_by: fn::connect_caller().actor,
        requested_at: time::now()
    } RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_webhook" }); };
    RETURN fn::result_ok(object::extend(fn::connect_webhook_view($updated), {
        pending_secret_path: $updated.rotation.secret_path,
        overlap_seconds: $p.overlap_seconds,
        secret: $trigger.secret ?? "generated",
        secret_encoding: $trigger.signature.secret_encoding,
        secret_prefix: $trigger.signature.secret_prefix,
        subscription: $trigger.subscription,
        handshake: $trigger.handshake
    }));
} COMMENT "Commence la rotation sans coupure du secret de signature d'un point d'arrivée actif ({ webhook, overlap_seconds : chevauchement, 1 h à 7 jours, 24 h par défaut }) au nom de l'appelant : chemin du nouveau secret réservé (rotation en attente, journalisée : webhook.rotate_begin). L'hôte range ensuite le nouveau secret (tiré par OsRng, saisi, ou rendu par le fournisseur), recrée l'abonnement chez le fournisseur avec lui, puis bascule (fn::connect_webhook_rotate_commit) ou abandonne (fn::connect_webhook_rotate_abort). Rotation en attente ou chevauchement en cours : CONNECT_WEBHOOK_ROTATION_IN_PROGRESS ; point retiré ou expiré, ou secret reçu à la poignée de main : CONNECT_WEBHOOK_STATE_INVALID. Rend le point d'arrivée, pending_secret_path, overlap_seconds, l'origine du secret, l'abonnement et la poignée de main. Droit connect.webhook.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_rotate_commit
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_rotate_commit($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        expires_at: { checks: [|$v: any| fn::validation_datetime($v, time::now(), NONE)] },
        subscription_id: { checks: [|$v: any| fn::validation_optional_string($v, 1, 256)] },
        subscription_resource: { checks: [|$v: any| fn::validation_optional_string($v, 1, 256)] },
        settled: { checks: [|$v: any| fn::validation_boolean($v)], default: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY $p.webhook);
    IF $row == NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    IF $row.state != "active" OR $row.rotation IS NONE { RETURN fn::error_result("CONNECT_WEBHOOK_STATE_INVALID", $p.language, { state: $row.state }); };
    -- Issue inconnue : seulement pour un nouveau secret envoyé à un abonnement modifié en place
    IF !$p.settled AND $row.rotation.remote_at IS NONE { RETURN fn::error_result("CONNECT_WEBHOOK_STATE_INVALID", $p.language, { state: $row.state, remote: "not_sent" }); };
    LET $now = time::now();
    LET $resubscribed = $p.subscription_id IS NOT NONE;
    -- Abonnement recréé : l'ancien est gardé jusqu'à la fin du chevauchement (ses renvois restent
    -- reçus avec l'ancien secret), jamais renouvelé, puis supprimé par la tâche connect.purge
    LET $previous = IF $resubscribed AND $row.subscription_id IS NOT NONE AND $row.subscription_id != $p.subscription_id {
        { subscription_id: $row.subscription_id, resource: $row.subscription_resource, expires_at: $row.expires_at, attempts: 0 }
    } ELSE { $row.previous_subscription };
    LET $updated = (UPDATE ONLY $row.id SET
        previous_subscription = $previous,
        previous_secret_path = $row.secret_path,
        previous_valid_until = $now + $row.rotation.overlap,
        secret_path = $row.rotation.secret_path,
        rotation = NONE,
        rotation_unsettled_at = IF $p.settled { NONE } ELSE { $now },
        rotations_unsettled = ($row.rotations_unsettled ?? 0) + (IF $p.settled { 0 } ELSE { 1 }),
        subscription_id = IF $resubscribed { $p.subscription_id } ELSE { $row.subscription_id },
        subscription_resource = IF $resubscribed { $p.subscription_resource } ELSE { $row.subscription_resource },
        expires_at = IF $resubscribed { $p.expires_at } ELSE { $row.expires_at },
        renewed_at = IF $resubscribed { $now } ELSE { $row.renewed_at },
        renew_requested_at = IF $resubscribed { NONE } ELSE { $row.renew_requested_at }
        RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_webhook" }); };
    RETURN fn::result_ok(fn::connect_webhook_view($updated));
} COMMENT "Session système : bascule la rotation en attente d'un point d'arrivée actif ({ webhook, subscription_id, subscription_resource, expires_at : abonnement recréé chez le fournisseur avec le nouveau secret, s'il y en a un ; settled : faux si l'écriture du nouveau secret chez le fournisseur (abonnement modifié en place, envoi marqué) n'est pas confirmée }) : le nouveau secret passe en service, l'ancien reste accepté jusqu'à la fin du chevauchement (previous_valid_until) puis la tâche connect.purge le détruit ; un abonnement recréé garde l'ancien (previous_subscription : identifiant, ressource, échéance) jusqu'à la fin du chevauchement, où la même tâche le supprime au mieux chez le fournisseur avant de détruire l'ancien secret (décision du CTO du 2026-12-02) ; journalisé (webhook.rotate). Issue inconnue (settled faux) : bascule notée rotation_unsettled_at et comptée (rotations_unsettled, journal webhook.rotate_unsettled), ancien secret accepté et jamais détruit jusqu'à fn::connect_webhook_rotate_settled. Sans rotation en attente, point retiré, ou settled faux sans envoi marqué : CONNECT_WEBHOOK_STATE_INVALID";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_rotate_remote_mark
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_rotate_remote_mark($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY $p.webhook);
    IF $row == NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    IF $row.state != "active" OR $row.rotation IS NONE { RETURN fn::error_result("CONNECT_WEBHOOK_STATE_INVALID", $p.language, { state: $row.state }); };
    IF $row.rotation.remote_at IS NOT NONE { RETURN fn::result_ok(fn::connect_webhook_view($row)); };
    LET $updated = (UPDATE ONLY $row.id SET rotation.remote_at = time::now() RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_webhook" }); };
    RETURN fn::result_ok(fn::connect_webhook_view($updated));
} COMMENT "Session système, juste avant d'envoyer le nouveau secret d'une rotation en attente à un abonnement modifié en place chez le fournisseur (crochet GitHub, webhook Brevo) ({ webhook }) : envoi marqué (rotation.remote_at, rejouable). Dès lors la rotation n'est abandonnée (nouveau secret détruit) que si le fournisseur a confirmé garder l'ancien (fn::connect_webhook_rotate_abort avec provider_unchanged) ; restée en attente, la purge la bascule à issue inconnue au lieu de l'abandonner. Sans rotation en attente, ou point retiré : CONNECT_WEBHOOK_STATE_INVALID";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_rotate_abort
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_rotate_abort($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        provider_unchanged: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY $p.webhook);
    IF $row == NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    IF $row.rotation IS NONE { RETURN fn::result_ok(fn::connect_webhook_view($row)); };
    -- Nouveau secret envoyé au fournisseur : détruit seulement si l'ancien y est confirmé
    IF $row.rotation.remote_at IS NOT NONE AND !$p.provider_unchanged { RETURN fn::error_result("CONNECT_WEBHOOK_STATE_INVALID", $p.language, { state: $row.state, remote: "unsettled" }); };
    LET $code = fn::connect_webhook_fiche_destroy($row, $row.rotation.secret_path);
    IF $code IS NOT NONE { RETURN fn::error_result("CONNECT_SECRET_UNAVAILABLE", $p.language, { cause: $code }); };
    LET $updated = (UPDATE ONLY $row.id SET rotation = NONE RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_webhook" }); };
    RETURN fn::result_ok(fn::connect_webhook_view($updated));
} COMMENT "Session système : abandonne la rotation en attente d'un point d'arrivée ({ webhook, provider_unchanged }) après un échec de l'hôte (rangement, abonnement) : nouveau secret détruit aussitôt (fiche absente : rien), rotation effacée, journalisé (webhook.rotate_abort) ; le secret en service est inchangé. Nouveau secret déjà envoyé à un abonnement modifié en place (envoi marqué) : abandon permis seulement si le fournisseur a confirmé garder l'ancien (provider_unchanged), sinon CONNECT_WEBHOOK_STATE_INVALID (la purge bascule la rotation à issue inconnue). Sans rotation en attente : rien (point rendu). Refus du coffre-fort : CONNECT_SECRET_UNAVAILABLE (la purge reprend après 15 minutes)";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_rotation_cleanup (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_rotation_cleanup($row: object) -> object {
    IF !fn::connect_caller().system { RETURN { done: false, acted: false, code: "CONNECT_PERMISSION_DENIED", row: $row }; };
    LET $now = time::now();
    -- Bascule à issue inconnue : ancien secret peut-être encore utilisé par le fournisseur, gardé
    -- Ancien abonnement recréé encore chez le fournisseur : supprimé d'abord (tâche connect.purge,
    -- fn::connect_webhook_previous_removed), l'ancien secret est gardé jusque-là
    LET $finish = $row.previous_secret_path IS NOT NONE AND $row.rotation_unsettled_at IS NONE AND $row.previous_subscription IS NONE
        AND ($row.previous_valid_until IS NONE OR $row.previous_valid_until <= $now);
    LET $stale = $row.rotation IS NOT NONE AND $row.rotation.requested_at < $now - 15m;
    -- Nouveau secret peut-être déjà appliqué chez le fournisseur (envoi marqué) : jamais détruit,
    -- la rotation bascule à issue inconnue (ancien et nouveau secrets acceptés)
    IF $stale AND $row.rotation.remote_at IS NOT NONE {
        LET $unsettled = (UPDATE ONLY $row.id SET
            previous_secret_path = $row.secret_path,
            previous_valid_until = $now + $row.rotation.overlap,
            secret_path = $row.rotation.secret_path,
            rotation = NONE,
            rotation_unsettled_at = $now,
            rotations_unsettled = ($row.rotations_unsettled ?? 0) + 1
            RETURN AFTER);
        IF $unsettled == NONE { RETURN { done: false, acted: true, code: "CONNECT_WRITE_FORBIDDEN", row: $row }; };
        RETURN { done: true, acted: true, code: NONE, row: $unsettled };
    };
    LET $abandon = $stale;
    IF !$finish AND !$abandon { RETURN { done: true, acted: false, code: NONE, row: $row }; };
    LET $codes = array::filter([
        IF $finish { fn::connect_webhook_fiche_destroy($row, $row.previous_secret_path) } ELSE { NONE },
        IF $abandon { fn::connect_webhook_fiche_destroy($row, $row.rotation.secret_path) } ELSE { NONE }
    ], |$c| $c IS NOT NONE);
    IF array::len($codes) > 0 { RETURN { done: false, acted: true, code: $codes[0], row: $row }; };
    LET $updated = (UPDATE ONLY $row.id SET
        previous_secret_path = IF $finish { NONE } ELSE { $row.previous_secret_path },
        previous_valid_until = IF $finish { NONE } ELSE { $row.previous_valid_until },
        rotation = IF $abandon { NONE } ELSE { $row.rotation }
        RETURN AFTER);
    IF $updated == NONE { RETURN { done: false, acted: true, code: "CONNECT_WRITE_FORBIDDEN", row: $row }; };
    RETURN { done: true, acted: true, code: NONE, row: $updated };
} COMMENT "Interne (tâche connect.purge, fn::connect_webhook_rotate_finish ; session système seulement) : fin d'une rotation ($row) : ancien secret détruit aussitôt une fois le chevauchement passé (journalisé : webhook.rotate_finish), sauf bascule à issue inconnue (rotation_unsettled_at : gardé) ou ancien abonnement recréé pas encore supprimé chez le fournisseur (previous_subscription : gardé jusqu'à sa suppression ou son abandon) ; rotation restée en attente plus de 15 minutes abandonnée (nouveau secret détruit : webhook.rotate_abort), sauf si son nouveau secret a été envoyé à un abonnement modifié en place (rotation.remote_at) : basculée à issue inconnue (webhook.rotate, webhook.rotate_unsettled), aucun secret détruit. { done, acted (quelque chose était dû), code (refus de lyxal_secrets ou CONNECT_*), row }";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_rotate_finish
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_rotate_finish($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY $p.webhook);
    IF $row == NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    LET $cleanup = fn::connect_webhook_rotation_cleanup($row);
    IF $cleanup.code = "CONNECT_WRITE_FORBIDDEN" { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_webhook" }); };
    IF !$cleanup.done { RETURN fn::error_result("CONNECT_SECRET_UNAVAILABLE", $p.language, { cause: $cleanup.code }); };
    RETURN fn::result_ok(object::extend(fn::connect_webhook_view($cleanup.row), { finished: $cleanup.acted }));
} COMMENT "Session système (aussi appelée par la tâche connect.purge pour chaque point dû) : termine la rotation d'un point d'arrivée ({ webhook }) : chevauchement passé et ancien abonnement recréé déjà supprimé chez le fournisseur (ou abandonné : fn::connect_webhook_previous_removed), ancien secret détruit aussitôt (fn::secrets_consumer_secret_destroy) ; rotation restée en attente plus de 15 minutes, abandonnée (ou basculée à issue inconnue si son nouveau secret a été envoyé à un abonnement modifié en place) ; ancien secret d'une bascule à issue inconnue gardé. Rien de dû : point rendu avec finished = false. Refus du coffre-fort : CONNECT_SECRET_UNAVAILABLE (details.cause)";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_rotate_settled
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_rotate_settled($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY $p.webhook);
    IF $row == NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    IF $row.rotation_unsettled_at IS NONE { RETURN fn::result_ok(fn::connect_webhook_view($row)); };
    -- Messages déjà partis avec l'ancien secret : encore une heure au moins
    LET $grace = time::now() + 1h;
    LET $updated = (UPDATE ONLY $row.id SET
        rotation_unsettled_at = NONE,
        previous_valid_until = IF $row.previous_valid_until IS NONE OR $row.previous_valid_until < $grace { $grace } ELSE { $row.previous_valid_until }
        RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_webhook" }); };
    RETURN fn::result_ok(fn::connect_webhook_view($updated));
} COMMENT "Session système ou connect.worker (tâche connect.webhook_renew), après la réécriture confirmée du nouveau secret chez le fournisseur d'une bascule à issue inconnue ({ webhook }) : issue levée (journal : webhook.rotate_settled), l'ancien secret reste accepté jusqu'à la fin du chevauchement, une heure au moins, puis la tâche connect.purge le détruit. Rien d'inconnu : point rendu";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_previous_due
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_previous_due($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 5000)], default: 1000 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    -- Fin du chevauchement (jamais pendant une bascule à issue inconnue), ou point retiré ou
    -- expiré dont l'ancien abonnement n'a pas pu être supprimé au retrait
    LET $rows = (SELECT id, tenant, connector, trigger, previous_subscription, previous_valid_until FROM connect_webhook
        WHERE previous_subscription IS NOT NONE
            AND (state != "active" OR (rotation_unsettled_at IS NONE AND previous_valid_until IS NOT NONE AND previous_valid_until <= $now))
        ORDER BY previous_valid_until ASC, id ASC LIMIT $p.limit);
    RETURN fn::result_ok({ items: array::map($rows, |$r| {
        webhook: $r.id,
        tenant: $r.tenant,
        connector: $r.connector,
        trigger: $r.trigger,
        subscription_id: $r.previous_subscription.subscription_id,
        subscription_resource: $r.previous_subscription.resource,
        expired: $r.previous_subscription.expires_at IS NOT NONE AND $r.previous_subscription.expires_at <= $now,
        attempts: $r.previous_subscription.attempts
    }) });
} COMMENT "Session système (tâche connect.purge) : anciens abonnements recréés par une rotation, à supprimer chez le fournisseur ({ limit, 5 000 au plus }) — chevauchement passé (jamais pendant une bascule à issue inconnue), ou point d'arrivée retiré ou expiré dont la suppression au retrait a échoué. { items ({ webhook, tenant, connector, trigger, subscription_id, subscription_resource, expired (échéance passée : rien à supprimer), attempts (essais en échec) }) }. L'hôte supprime chacun au mieux puis note l'issue (fn::connect_webhook_previous_removed)";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_previous_removed
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_previous_removed($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        outcome: { checks: [|$v: any| fn::validation_enum($v, ["removed", "failed", "expired"], true)], required: true },
        code: { checks: [|$v: any| fn::validation_optional_string($v, 1, 128)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    -- Journal écrit par la fonction elle-même : session système seulement
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY $p.webhook);
    IF $row == NONE { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    IF $row.previous_subscription IS NONE { RETURN fn::result_ok(object::extend(fn::connect_webhook_view($row), { outcome: NONE })); };
    LET $attempts = $row.previous_subscription.attempts + (IF $p.outcome = "failed" { 1 } ELSE { 0 });
    -- Point retiré, expiré, ou connexion supprimée : l'échec est confié aux reprises de
    -- connect_remote_cleanup (recul exponentiel, 7 jours), ouvertes avant la destruction des secrets
    LET $cleanup = IF $p.outcome = "failed" AND $row.state != "active" {
        fn::connect_remote_cleanup_open($row, $row.previous_subscription.subscription_id, $row.previous_subscription.resource, true, $p.code)
    } ELSE { NONE };
    -- Point actif (fin du chevauchement) : trois essais en échec (trois purges), puis abandon ;
    -- point inactif sans reprise possible (ni connexion ni schéma d'abonnement) : abandon
    LET $deferred = $cleanup IS NOT NONE;
    LET $abandon = $p.outcome = "failed" AND !$deferred AND ($row.state != "active" OR $attempts >= 3);
    LET $kept = $p.outcome = "failed" AND !$abandon AND !$deferred;
    LET $updated = (UPDATE ONLY $row.id SET
        previous_subscription = IF $kept { object::extend($row.previous_subscription, { attempts: $attempts, failed_at: time::now() }) } ELSE { NONE },
        previous_subscriptions_abandoned = ($row.previous_subscriptions_abandoned ?? 0) + (IF $abandon { 1 } ELSE { 0 })
        RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_webhook" }); };
    LET $outcome = IF $abandon { "abandoned" } ELSE IF $deferred { "deferred" } ELSE { $p.outcome };
    fn::connect_audit_write({
        tenant: $row.tenant,
        action: "webhook.remote_delete",
        outcome: IF $p.outcome = "failed" { "failure" } ELSE { "success" },
        target: <string> $row.id,
        details: {
            connector: $row.connector,
            trigger: $row.trigger,
            connection: IF $row.connection IS NONE { NONE } ELSE { <string> $row.connection },
            previous: true,
            outcome: $outcome,
            attempts: $attempts,
            code: $p.code,
            cleanup: IF $cleanup IS NONE { NONE } ELSE { <string> $cleanup }
        }
    });
    RETURN fn::result_ok(object::extend(fn::connect_webhook_view($updated), { outcome: $outcome, cleanup: $cleanup }));
} COMMENT "Session système : note l'issue de la suppression au mieux, chez le fournisseur, de l'ancien abonnement recréé par une rotation ({ webhook, outcome : removed (supprimé ou déjà absent), failed ou expired (échéance passée, rien à supprimer) ; code (code d'erreur sans détail sensible) }) : supprimé ou échu, l'ancien abonnement est oublié (l'ancien secret peut alors être détruit) ; en échec sur un point actif (fin du chevauchement), l'essai est compté (attempts, failed_at) et repris à la purge suivante, abandonné au troisième échec (compté : previous_subscriptions_abandoned) ; en échec sur un point retiré ou expiré (retrait, suppression de la connexion), l'ancien abonnement est confié aux reprises de connect_remote_cleanup (deferred : recul exponentiel, 7 jours, jeton gardé), abandonné s'il ne peut pas l'être. Journal : webhook.remote_delete (previous, outcome removed, failed, expired, deferred ou abandoned, attempts, code, reprise ; jamais d'adresse ni de secret). Rend le point d'arrivée, outcome (NONE : aucun ancien abonnement gardé) et cleanup (reprise ouverte)";

-- ----------------------------------------------------------------------------
-- fn::connect_webhook_secret_learn
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_webhook_secret_learn($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        webhook: { checks: [|$v: any| fn::validation_record($v, "connect_webhook")], required: true },
        step: { checks: [|$v: any| fn::validation_enum($v, ["reserve", "confirm", "release"], true)], required: true },
        token: { checks: [|$v: any| fn::validation_optional_string($v, 1, 64)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY $p.webhook);
    IF $row == NONE OR $row.state != "active" { RETURN fn::error_result("CONNECT_WEBHOOK_NOT_FOUND", $p.language, {}); };
    LET $trigger = fn::connect_webhook_trigger($row);
    IF ($trigger.secret ?? "generated") != "handshake" { RETURN fn::error_result("CONNECT_HANDSHAKE_INVALID", $p.language, {}); };
    LET $now = time::now();
    -- Secret déjà rangé et confirmé : plus rien ne le change
    IF $row.secret_learned_at IS NOT NONE { RETURN fn::error_result("CONNECT_HANDSHAKE_INVALID", $p.language, {}); };
    IF $p.step = "reserve" {
        -- Une réservation vivante bloque ; une réservation échue (arrêt du nœud) est reprise
        IF $row.secret_learning IS NOT NONE AND $row.secret_learning.until > $now { RETURN fn::error_result("CONNECT_HANDSHAKE_INVALID", $p.language, {}); };
        LET $reservation = <string> rand::uuid::v4();
        LET $reserved = (UPDATE ONLY $row.id SET secret_learning = { token: $reservation, until: $now + 5m } RETURN AFTER);
        IF $reserved == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_webhook" }); };
        RETURN fn::result_ok(object::extend(fn::connect_webhook_view($reserved), { token: $reservation }));
    };
    -- Confirmation et levée : réservation de l'appelant seulement (jeton)
    IF $p.token IS NONE OR $row.secret_learning IS NONE OR $row.secret_learning.token != $p.token { RETURN fn::error_result("CONNECT_HANDSHAKE_INVALID", $p.language, {}); };
    LET $updated = (UPDATE ONLY $row.id SET
        secret_learning = NONE,
        secret_learned_at = IF $p.step = "confirm" { $now } ELSE { NONE }
        RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_webhook" }); };
    RETURN fn::result_ok(fn::connect_webhook_view($updated));
} COMMENT "Session système, à la réception d'une poignée de main qui porte le secret de signature (origine handshake : X-Hook-Secret d'Asana, verification_token de Notion), en trois temps ({ webhook, step, token }) : reserve — rangement réservé pour 5 minutes (jeton rendu : token ; une réservation vivante refuse les autres, une réservation échue après un arrêt du nœud est reprise) ; l'hôte écrit alors le secret dans lyxal_secrets ; confirm — secret marqué reçu après son rangement réussi (secret_learned_at, journalisé : webhook.secret_learned), si le jeton est celui de la réservation en cours ; release — réservation levée (rangement en échec avant l'envoi au coffre-fort, journalisé : webhook.secret_learn_undo). Secret déjà reçu et confirmé (plus rien ne le change), réservation vivante d'un autre, jeton faux ou réservation perdue, ou déclencheur d'une autre origine : CONNECT_HANDSHAKE_INVALID ; point retiré ou expiré : CONNECT_WEBHOOK_NOT_FOUND";
