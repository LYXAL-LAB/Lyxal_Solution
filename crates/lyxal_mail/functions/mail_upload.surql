-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : fichiers téléversés par un logiciel JMAP (RFC 8620 §6.1)
-- MODULE    : lyxal_mail
-- ============================================================================
-- fn::mail_upload_begin → écriture chiffrée par lyxal_storage → fn::mail_upload_commit. Appelées
-- par la session système de l'hôte après un contrôle du titulaire (preuve AccountGrant) : chaque
-- fonction filtre elle-même par compte. Un fichier d'un autre compte répond comme un inconnu.

-- ----------------------------------------------------------------------------
-- fn::mail_upload_begin
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_upload_begin($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        size: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        media_type: { checks: [|$v: any| fn::validation_mime_type($v, NONE)], default: "application/octet-stream" },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $account = (SELECT id, tenant, state, used_bytes, quota_bytes FROM ONLY $p.account);
    IF $account == NONE { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, {}); };
    IF $account.state != "active" { RETURN fn::error_result(IF $account.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, $p.language, {}); };
    LET $settings = fn::mail_settings_effective({ tenant: $account.tenant });
    -- maxSizeUpload : 50 Mo ; un fichier plus grand qu'un message ne servirait à rien
    LET $max_size = math::min([50000000, $settings.max_message_bytes]);
    IF $p.size > $max_size { RETURN fn::error_result("MAIL_MESSAGE_TOO_LARGE", $p.language, { size: $p.size, max_message_bytes: $max_size }); };
    LET $quota = $account.quota_bytes ?? $settings.default_quota_bytes;
    IF $quota IS NOT NONE AND $account.used_bytes + ($p.size ?? 0) > $quota { RETURN fn::error_result("MAIL_QUOTA_EXCEEDED", $p.language, { quota_bytes: $quota, used_bytes: $account.used_bytes }); };
    -- Taille inconnue : la plus grande est réservée jusqu'à la fin de l'écriture
    LET $reserved = $p.size ?? $max_size;
    LET $key = <string> rand::uuid::v7();
    -- Une réservation à la fois par compte : la place comptée ne peut pas être prise entre-temps
    LET $turn = (UPSERT ONLY type::record("mail_upload_account", record::id($account.id)) SET account = $account.id, last_upload = $key);
    IF $turn == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_upload_account" }); };
    IF !fn::mail_upload_room($account.id, $reserved) { RETURN fn::error_result("MAIL_UPLOAD_QUOTA_EXCEEDED", $p.language, {}); };
    LET $created = (CREATE ONLY type::record("mail_upload", $key) CONTENT {
        tenant: $account.tenant, account: $account.id, key: string::concat(<string> record::id($account.id), "/upload/", $key),
        size: $reserved, media_type: $p.media_type, kept_until: time::now() + 1h, expires_at: time::now() + 1h
    });
    IF $created == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_upload" }); };
    RETURN fn::result_ok({ upload: $key, key: $created.key, bucket_name: "lyxal-mail", max_size: $max_size, tenant: $account.tenant });
} COMMENT "Réserve la place d'un fichier téléversé ({ account, size (octets ; absente : inconnue, la plus grande est réservée), media_type }) : compte actif ; 50 Mo par fichier, jamais plus que max_message_bytes (MAIL_MESSAGE_TOO_LARGE) ; refusé s'il ne tient pas dans le quota de la boîte (MAIL_QUOTA_EXCEEDED) ; 1 Gio et 1 000 fichiers en attente par compte, les plus anciens non protégés étant retirés d'abord (MAIL_UPLOAD_QUOTA_EXCEEDED) ; fiche pending, abandonnée après 1 h ; { upload (clé de la fiche), key (clé du fichier), bucket_name, max_size, tenant }. Droit : session système après contrôle du titulaire, compte de service";

DEFINE FUNCTION OVERWRITE fn::mail_upload_room($account: record<mail_account>, $size: int) -> bool {
    LET $now = time::now();
    LET $rows = (SELECT id, tenant, key, object, size, kept_until, created_at FROM mail_upload WHERE account = $account ORDER BY created_at, id);
    -- À libérer : octets au-delà de 1 Gio, fiches au-delà de 1 000
    LET $bytes = math::sum($rows.size) + $size - 1073741824;
    LET $places = array::len($rows) + 1 - 1000;
    IF $bytes <= 0 AND $places <= 0 { RETURN true; };
    LET $chosen = array::fold(array::filter($rows, |$u| $u.kept_until < $now), { freed: 0, rows: [] }, |$acc, $u| {
        RETURN IF $acc.freed >= $bytes AND array::len($acc.rows) >= $places { $acc } ELSE { { freed: $acc.freed + $u.size, rows: array::append($acc.rows, $u) } };
    });
    IF $chosen.freed < $bytes OR array::len($chosen.rows) < $places { RETURN false; };
    -- 100 fichiers retirés au plus par appel : au-delà, l'appel suivant finit
    FOR $upload IN array::slice($chosen.rows, 0, 100) { fn::mail_content_remove($upload); };
    RETURN array::len($chosen.rows) <= 100;
} COMMENT "Interne : fait place à un fichier de $size octets parmi les téléversements du compte (1 Gio, 1 000 fichiers) : les plus anciens dont la protection est passée sont retirés avec leur fichier ; faux si la place manque encore (rien n'est retiré si retirer ne suffit pas)";

-- ----------------------------------------------------------------------------
-- fn::mail_upload_commit
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_upload_commit($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        upload: { checks: [|$v: any| fn::validation_required_string($v, 1, 255)], required: true },
        object: { checks: [|$v: any| fn::validation_record($v, "storage_object")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $upload = (SELECT * FROM ONLY type::record("mail_upload", $p.upload));
    IF $upload == NONE OR $upload.account != $p.account { RETURN fn::error_result("MAIL_UPLOAD_NOT_FOUND", $p.language, {}); };
    IF $upload.state != "pending" OR $upload.expires_at <= time::now() { RETURN fn::error_result("MAIL_UPLOAD_STATE_INVALID", $p.language, { state: $upload.state }); };
    LET $object = fn::storage_object_get({ object: <string> $p.object });
    IF !$object.ok { RETURN fn::error_result("MAIL_CONTENT_UNAVAILABLE", $p.language, { storage: $object.error.code }); };
    LET $bucket = fn::storage_bucket_get({ bucket: <string> $object.data.bucket });
    IF !$bucket.ok { RETURN fn::error_result("MAIL_CONTENT_UNAVAILABLE", $p.language, { storage: $bucket.error.code }); };
    -- Même contrôle que fn::mail_content_attach ; la taille réelle tient dans la place réservée
    IF $object.data.state != "available" OR $object.data.key != $upload.key OR $object.data.size > $upload.size
        OR $bucket.data.name != "lyxal-mail" OR $bucket.data.tenant != $upload.tenant OR !$bucket.data.encrypted {
        RETURN fn::error_result("MAIL_UPLOAD_STATE_INVALID", $p.language, { object: <string> $p.object });
    };
    -- Taille inconnue au début : le quota de la boîte est comparé à la taille réelle
    LET $account = (SELECT used_bytes, quota_bytes FROM ONLY $upload.account);
    LET $quota = $account.quota_bytes ?? fn::mail_settings_effective({ tenant: $upload.tenant }).default_quota_bytes;
    IF $quota IS NOT NONE AND $account.used_bytes + $object.data.size > $quota { RETURN fn::error_result("MAIL_QUOTA_EXCEEDED", $p.language, { quota_bytes: $quota, used_bytes: $account.used_bytes }); };
    LET $updated = (UPDATE ONLY $upload.id SET state = "stored", object = $object.data.id, size = $object.data.size, kept_until = time::now() + 1h, expires_at = time::now() + 1d);
    IF $updated == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_upload" }); };
    RETURN fn::result_ok({ id: $p.upload, size: $updated.size, media_type: $updated.media_type });
} COMMENT "Lie un téléversement à son fichier écrit par lyxal_storage ({ account, upload, object }) : fichier available, à sa clé, dans le bucket chiffré lyxal-mail de l'organisation, dans la place réservée (sinon MAIL_UPLOAD_STATE_INVALID) ; quota de la boîte revu avec la taille réelle ; gardé 24 h, protégé 1 h ; { id, size, media_type }. Droit : session système après contrôle du titulaire, compte de service qui lit les fichiers";

-- ----------------------------------------------------------------------------
-- fn::mail_upload_release
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_upload_release($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        upload: { checks: [|$v: any| fn::validation_required_string($v, 1, 255)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $upload = (SELECT id, account, tenant, key, object, state FROM ONLY type::record("mail_upload", $p.upload));
    IF $upload == NONE OR $upload.account != $p.account { RETURN fn::error_result("MAIL_UPLOAD_NOT_FOUND", $p.language, {}); };
    IF $upload.state != "pending" { RETURN fn::error_result("MAIL_UPLOAD_STATE_INVALID", $p.language, { state: $upload.state }); };
    fn::mail_content_remove($upload);
    RETURN fn::result_ok({ released: true });
} COMMENT "Abandonne un téléversement qui n'a pas abouti ({ account, upload }) : fiche pending retirée, avec son fichier s'il est écrit, dans la même transaction ; sa place est rendue aussitôt ; { released }. Droit : session système après contrôle du titulaire, compte de service qui gère les fichiers";

-- ----------------------------------------------------------------------------
-- fn::mail_upload_open
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_upload_open($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        uploads: { checks: [|$v: any| fn::validation_array_of_strings($v, false, 1, 255), |$v: any| fn::validation_array_length($v, 1, 500), |$v: any| fn::validation_array_unique($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    LET $ids = array::map($p.uploads, |$u| type::record("mail_upload", $u));
    LET $rows = (SELECT id, size, media_type, object, kept_until, expires_at FROM $ids WHERE account = $p.account AND state = "stored" AND expires_at > $now);
    -- Jamais retiré pendant l'appel qui s'en sert : une heure de protection de plus, écrite seulement quand elle baisse
    LET $aging = array::filter($rows, |$u| $u.kept_until < $now + 30m);
    IF array::len($aging) > 0 AND array::len(UPDATE $aging.id SET kept_until = $now + 1h, expires_at = time::max([expires_at, $now + 1h])) != array::len($aging) {
        RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_upload" });
    };
    LET $uploads = array::map($rows, |$u| { id: <string> record::id($u.id), size: $u.size, media_type: $u.media_type, file: { object: $u.object, size: $u.size, protection: "platform", key_fingerprint: NONE } });
    RETURN fn::result_ok({ uploads: $uploads, missing: array::complement($p.uploads, $uploads.id) });
} COMMENT "Fichiers téléversés à lire ({ account, uploads (500 clés au plus, sans doublon) }) : { uploads : [{ id, size, media_type, file (à lire comme fn::mail_content_open) }], missing (inconnus, échus, pas finis ou d'un autre compte, sans distinction) } ; chacun reste protégé 30 minutes au moins. Droit : session système après contrôle du titulaire, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_upload_purge
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_upload_purge($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 100 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    LET $limit = $p.limit;
    LET $expired = (SELECT id, tenant, key, object, expires_at FROM mail_upload WHERE expires_at < $now ORDER BY expires_at LIMIT $limit);
    FOR $upload IN $expired { fn::mail_content_remove($upload); };
    RETURN fn::result_ok({ purged: array::len($expired) });
} COMMENT "Maintenance ({ limit : 100 }) : fichiers téléversés échus (24 h, ou écriture jamais finie après 1 h) retirés avec leur fichier dans la même transaction ; { purged }. Droit : session système, ou compte de service qui gère aussi les fichiers (storage.worker)";
