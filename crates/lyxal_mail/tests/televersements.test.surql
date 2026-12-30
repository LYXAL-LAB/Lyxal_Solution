-- lyxal-test: assertions
-- Téléversements JMAP (sous-lot 12e, RFC 8620 §6.1) : réservation, taille, volume en attente et
-- quota, lien au fichier, lecture par le seul compte, protection, abandon, purge.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "auth.member.read", "auth.organization.settings.manage"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": [] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "auth.member.read", "auth.organization.settings.manage"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["mail.worker"] }
-- identité plateforme: { "id": "auth_session:plateforme", "pv": 1, "permissions": ["mail.installation.manage"] }

-- préparation: organisations alpha et beta, identités et sessions lyxal_auth, domaines vérifiés, table de passage
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $person IN [["admin", "alpha"], ["jean", "alpha"], ["marie", "alpha"], ["membre", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test") } };
        RELATE $identity->auth_member_of->$organization;
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    FOR $name IN ["worker", "plateforme"] {
        CREATE type::record("auth_identity", $name) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($name, "@lyxal.test") } };
        CREATE type::record("auth_session", $name) CONTENT { identity: type::record("auth_identity", $name), idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_organization_domain:alpha CONTENT { organization: auth_organization:alpha, domain: "alpha.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    CREATE auth_organization_domain:alpha2 CONTENT { organization: auth_organization:alpha, domain: "alpha2.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    CREATE auth_organization_domain:attente CONTENT { organization: auth_organization:alpha, domain: "attente.test", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    CREATE auth_organization_domain:beta CONTENT { organization: auth_organization:beta, domain: "beta.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- préparation: aides d'essai (session système) : contenu déposé dans le bucket chiffré, message inscrit, compteurs recalculés
{
    DEFINE FUNCTION OVERWRITE fn::essai_contenu($account: string, $size: int) -> string {
        LET $tenant = (SELECT VALUE tenant FROM ONLY type::record($account));
        LET $existing = (SELECT VALUE id FROM ONLY storage_bucket WHERE tenant = $tenant AND name = "lyxal-mail" LIMIT 1);
        LET $bucket = $existing ?? fn::storage_bucket_create({ tenant: <string> $tenant, name: "lyxal-mail", encrypted: true }).data.id;
        LET $reserved = fn::mail_content_begin({ account: $account, size: $size }).data;
        LET $object = fn::storage_object_begin({ bucket: <string> $bucket, key: $reserved.key, filename: "message.eml", declared_size: $size }).data;
        fn::storage_object_commit({ object: <string> $object.id, size: $size, content_type: "message/rfc822", blake3: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262", content_key: "enc:v2:essai-files-1:QUJD" });
        fn::mail_content_attach({ content: <string> $reserved.content, object: <string> $object.id });
        RETURN <string> $reserved.content;
    };
    DEFINE FUNCTION OVERWRITE fn::essai_message($account: string, $mailbox: string, $extra: object) -> object {
        LET $content = fn::essai_contenu($account, $extra.size ?? 100);
        RETURN fn::mail_message_create(object::extend({
            content: $content, mailbox: $mailbox, received_at: time::now(),
            envelope: { subject: "Essai", from: [{ name: "Expéditeur", address: "exp@ailleurs.test" }] }, structure: { type: "text/plain", size: 100 }
        }, object::remove($extra, "size")));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_coherent($account: string) -> bool {
        LET $id = type::record($account);
        LET $boxes = (SELECT id, total, unseen, size FROM mail_mailbox WHERE account = $id);
        LET $messages = (SELECT mailbox, seen, size FROM mail_message WHERE account = $id);
        LET $owner = (SELECT message_count, used_bytes, mailbox_count FROM ONLY $id);
        RETURN $boxes.all(|$b| {
            LET $mine = $messages.filter(|$m| $m.mailbox = $b.id);
            RETURN $b.total == array::len($mine) AND $b.unseen == array::len($mine.filter(|$m| !$m.seen)) AND $b.size == math::sum($mine.map(|$m| $m.size));
        }) AND $owner.message_count == array::len($messages) AND $owner.used_bytes == math::sum($messages.map(|$m| $m.size)) AND $owner.mailbox_count == array::len($boxes);
    };
};

-- préparation: domaines alpha.test et beta.test, comptes de jean et marie (alpha) et d'autre (beta)
{
    LET $domain = fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" }).data.id;
    LET $domain_beta = fn::mail_domain_create({ auth_domain: "auth_organization_domain:beta" }).data.id;
    LET $jean = fn::mail_account_create({ identity: "auth_identity:jean", domain: <string> $domain, local_part: "jean" }).data.account.id;
    LET $marie = fn::mail_account_create({ identity: "auth_identity:marie", domain: <string> $domain, local_part: "marie" }).data.account.id;
    LET $autre = fn::mail_account_create({ identity: "auth_identity:autre", domain: <string> $domain_beta, local_part: "autre" }).data.account.id;
    LET $box = |$account, $role| <string> (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account AND role = $role LIMIT 1);
    CREATE passe:ids CONTENT {
        domain: <string> $domain, domain_beta: <string> $domain_beta,
        jean: <string> $jean, marie: <string> $marie, autre: <string> $autre,
        jean_inbox: $box($jean, "inbox"), jean_trash: $box($jean, "trash"), jean_archive: $box($jean, "archive"), jean_sent: $box($jean, "sent"),
        marie_inbox: $box($marie, "inbox"), autre_inbox: $box($autre, "inbox")
    };
    DEFINE FUNCTION OVERWRITE fn::essai_id($name: string) -> string { RETURN (SELECT * FROM ONLY passe:ids)[$name]; };
};

-- préparation: fichier écrit à la clé d'une réservation, téléversement entier, limite atteinte
{
    LET $bucket = fn::storage_bucket_create({ tenant: "auth_organization:alpha", name: "lyxal-mail", encrypted: true }).data.id;
    LET $other = fn::storage_bucket_create({ tenant: "auth_organization:alpha", name: "autre-chiffre", encrypted: true }).data.id;
    CREATE passe:storage CONTENT { mail: <string> $bucket, other: <string> $other };
    DEFINE FUNCTION OVERWRITE fn::essai_fichier($bucket: string, $key: string, $size: int) -> string {
        LET $object = fn::storage_object_begin({ bucket: (SELECT * FROM ONLY passe:storage)[$bucket], key: $key, filename: "piece", declared_size: $size }).data;
        fn::storage_object_commit({ object: <string> $object.id, size: $size, content_type: "application/octet-stream", blake3: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262", content_key: "enc:v2:essai-files-1:QUJD" });
        RETURN <string> $object.id;
    };
    DEFINE FUNCTION OVERWRITE fn::essai_televerse($account: string, $size: int) -> string {
        LET $reserved = fn::mail_upload_begin({ account: $account, size: $size, media_type: "text/csv" }).data;
        LET $done = fn::mail_upload_commit({ account: $account, upload: $reserved.upload, object: fn::essai_fichier("mail", $reserved.key, $size) });
        IF !$done.ok { THROW $done.error.code; };
        RETURN $done.data.id;
    };
    DEFINE FUNCTION OVERWRITE fn::essai_fiche($upload: string) -> any { RETURN (SELECT * FROM ONLY type::record("mail_upload", $upload)); };
    -- Fiches sans fichier : le volume en attente se remplit sans rien écrire
    DEFINE FUNCTION OVERWRITE fn::essai_remplir($account: string, $count: int, $size: int, $kept_until: datetime) {
        FOR $i IN 0..$count {
            CREATE mail_upload CONTENT { tenant: auth_organization:alpha, account: type::record($account), key: string::concat("plein/", <string> rand::uuid::v7()), size: $size, media_type: "text/plain", kept_until: $kept_until, expires_at: time::now() + 1h };
        };
    };
};

-- test: réservation : clé sans donnée personnelle, place comptée ; puis lien au fichier et lecture
{
    LET $jean = fn::essai_id("jean");
    LET $reserved = fn::mail_upload_begin({ account: $jean, size: 300, media_type: "text/csv" }).data;
    LET $pending = fn::essai_fiche($reserved.upload);
    LET $early = fn::mail_upload_open({ account: $jean, uploads: [$reserved.upload] }).data;
    LET $object = fn::essai_fichier("mail", $reserved.key, 300);
    LET $done = fn::mail_upload_commit({ account: $jean, upload: $reserved.upload, object: $object }).data;
    LET $open = fn::mail_upload_open({ account: $jean, uploads: [$reserved.upload, "inconnu"] }).data;
    UPDATE passe:ids SET u1 = $reserved.upload;
    LET $stored = fn::essai_fiche($reserved.upload);
    RETURN $reserved.key == string::concat(record::id(type::record($jean)), "/upload/", $reserved.upload) AND $reserved.bucket_name == "lyxal-mail"
        AND $reserved.max_size == 50000000 AND $reserved.tenant == auth_organization:alpha
        AND $pending.{ state, size, media_type } == { state: "pending", size: 300, media_type: "text/csv" }
        AND $early == { uploads: [], missing: [$reserved.upload] }
        AND $done == { id: $reserved.upload, size: 300, media_type: "text/csv" }
        AND $open.missing == ["inconnu"] AND $open.uploads == [{ id: $reserved.upload, size: 300, media_type: "text/csv", file: { object: type::record($object), size: 300, protection: "platform", key_fingerprint: NONE } }]
        AND $stored.expires_at > time::now() + 23h AND $stored.kept_until > time::now() + 59m;
};

-- test: taille inconnue : la plus grande est réservée, la vraie est gardée ; type par défaut
{
    LET $jean = fn::essai_id("jean");
    LET $reserved = fn::mail_upload_begin({ account: $jean }).data;
    LET $pending = fn::essai_fiche($reserved.upload).size;
    LET $done = fn::mail_upload_commit({ account: $jean, upload: $reserved.upload, object: fn::essai_fichier("mail", $reserved.key, 12) }).data;
    RETURN $pending == 50000000 AND $done.size == 12 AND $done.media_type == "application/octet-stream";
};

-- test: un téléversement d'un autre compte est inconnu, pour lire, finir ou abandonner
{
    LET $upload = fn::essai_id("u1");
    RETURN array::all([fn::essai_id("marie"), fn::essai_id("autre")], |$account|
        fn::mail_upload_open({ account: $account, uploads: [$upload] }).data == { uploads: [], missing: [$upload] }
        AND fn::mail_upload_commit({ account: $account, upload: $upload, object: "storage_object:x" }).error.code == "MAIL_UPLOAD_NOT_FOUND"
        AND fn::mail_upload_release({ account: $account, upload: $upload }).error.code == "MAIL_UPLOAD_NOT_FOUND")
        AND fn::essai_fiche($upload).state == "stored";
};

-- test: personne ne lit la table ni n'appelle ces fonctions, titulaire compris
-- en tant que: jean
{
    LET $jean = fn::essai_id("jean");
    LET $upload = fn::essai_id("u1");
    RETURN (SELECT * FROM mail_upload) == []
        AND fn::mail_upload_begin({ account: $jean, size: 1 }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_upload_open({ account: $jean, uploads: [$upload] }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_upload_commit({ account: $jean, upload: $upload, object: "storage_object:x" }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_upload_release({ account: $jean, upload: $upload }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_upload_purge({}).error.code == "MAIL_PERMISSION_DENIED";
};

-- test: fichier refusé : autre bucket, autre clé, plus grand que la place ; puis abandon avec le fichier
{
    LET $jean = fn::essai_id("jean");
    LET $reserved = fn::mail_upload_begin({ account: $jean, size: 10 }).data;
    LET $commit = |$object: string| fn::mail_upload_commit({ account: $jean, upload: $reserved.upload, object: $object }).error.code;
    LET $bucket = $commit(fn::essai_fichier("other", $reserved.key, 10));
    LET $key = $commit(fn::essai_fichier("mail", "ailleurs", 10));
    LET $object = fn::essai_fichier("mail", $reserved.key, 11);
    LET $size = $commit($object);
    LET $absent = $commit("storage_object:absent");
    LET $released = fn::mail_upload_release({ account: $jean, upload: $reserved.upload });
    RETURN $bucket == "MAIL_UPLOAD_STATE_INVALID" AND $key == "MAIL_UPLOAD_STATE_INVALID" AND $size == "MAIL_UPLOAD_STATE_INVALID" AND $absent == "MAIL_CONTENT_UNAVAILABLE"
        AND $released.ok AND fn::essai_fiche($reserved.upload) == NONE
        AND (SELECT VALUE state FROM ONLY type::record($object)) == "deleted"
        AND fn::mail_upload_release({ account: $jean, upload: fn::essai_id("u1") }).error.code == "MAIL_UPLOAD_STATE_INVALID"
        AND fn::mail_upload_commit({ account: $jean, upload: fn::essai_id("u1"), object: $object }).error.code == "MAIL_UPLOAD_STATE_INVALID";
};

-- test: taille au-delà de la borne, type mal écrit, compte inconnu ou désactivé
{
    LET $jean = fn::essai_id("jean");
    LET $marie = fn::essai_id("marie");
    fn::mail_account_update({ account: $marie, state: "disabled" });
    LET $disabled = fn::mail_upload_begin({ account: $marie, size: 1 }).error.code;
    fn::mail_account_update({ account: $marie, state: "active" });
    RETURN fn::mail_upload_begin({ account: $jean, size: 50000001 }).error.code == "MAIL_MESSAGE_TOO_LARGE"
        AND fn::mail_upload_begin({ account: $jean, size: 1, media_type: "rien" }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_upload_begin({ account: "mail_account:absent", size: 1 }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND $disabled == "MAIL_ACCOUNT_DISABLED";
};

-- test: quota de la boîte : ce qui n'y tiendrait pas est refusé, même si la taille n'est connue qu'à la fin
{
    LET $jean = fn::essai_id("jean");
    fn::mail_account_update({ account: $jean, quota_bytes: 500 });
    LET $known = fn::mail_upload_begin({ account: $jean, size: 501 }).error.code;
    LET $reserved = fn::mail_upload_begin({ account: $jean }).data;
    LET $late = fn::mail_upload_commit({ account: $jean, upload: $reserved.upload, object: fn::essai_fichier("mail", $reserved.key, 501) }).error.code;
    fn::mail_upload_release({ account: $jean, upload: $reserved.upload });
    fn::mail_account_update({ account: $jean, clear: ["quota_bytes"] });
    RETURN $known == "MAIL_QUOTA_EXCEEDED" AND $late == "MAIL_QUOTA_EXCEEDED";
};

-- test: volume en attente plein et protégé : refus, rien n'est retiré ; protection passée : le plus ancien part avec son fichier
{
    LET $marie = fn::essai_id("marie");
    LET $first = fn::essai_televerse($marie, 40000000);
    LET $object = fn::essai_fiche($first).object;
    fn::essai_remplir($marie, 21, 49000000, time::now() + 1h);
    LET $refused = fn::mail_upload_begin({ account: $marie, size: 44000000 }).error.code;
    LET $kept = fn::essai_fiche($first).state;
    UPDATE type::record("mail_upload", $first) SET kept_until = time::now() - 1m;
    LET $room = fn::mail_upload_room(type::record($marie), 44000000);
    LET $gone = fn::essai_fiche($first) == NONE AND (SELECT VALUE state FROM ONLY $object) == "deleted";
    LET $made = fn::mail_upload_begin({ account: $marie, size: 44000000 }).ok;
    DELETE mail_upload WHERE account = type::record($marie);
    RETURN $refused == "MAIL_UPLOAD_QUOTA_EXCEEDED" AND $kept == "stored" AND $room AND $gone AND $made;
};

-- test: 1 000 fichiers en attente au plus
{
    LET $marie = fn::essai_id("marie");
    fn::essai_remplir($marie, 1000, 1, time::now() + 1h);
    LET $refused = fn::mail_upload_begin({ account: $marie, size: 1 }).error.code;
    LET $one = (SELECT VALUE id FROM ONLY mail_upload WHERE account = type::record($marie) LIMIT 1);
    UPDATE $one SET kept_until = time::now() - 1m;
    LET $made = fn::mail_upload_begin({ account: $marie, size: 1 });
    LET $count = array::len(SELECT VALUE id FROM mail_upload WHERE account = type::record($marie));
    DELETE mail_upload WHERE account = type::record($marie);
    RETURN $refused == "MAIL_UPLOAD_QUOTA_EXCEEDED" AND $made.ok AND $count == 1000;
};

-- test: un fichier qui sert est protégé de nouveau ; un fichier échu n'est plus servi, puis il est purgé
{
    LET $jean = fn::essai_id("jean");
    LET $upload = fn::essai_id("u1");
    LET $id = type::record("mail_upload", $upload);
    UPDATE $id SET kept_until = time::now() - 1h, expires_at = time::now() + 10m;
    fn::mail_upload_open({ account: $jean, uploads: [$upload] });
    LET $renewed = fn::essai_fiche($upload);
    UPDATE $id SET expires_at = time::now() - 1s;
    LET $late = fn::mail_upload_open({ account: $jean, uploads: [$upload] }).data.missing;
    LET $purged = fn::mail_upload_purge({ limit: 10 }).data.purged;
    RETURN $renewed.kept_until > time::now() + 59m AND $renewed.expires_at > time::now() + 59m
        AND $late == [$upload] AND $purged == 1 AND fn::essai_fiche($upload) == NONE AND (SELECT VALUE state FROM ONLY $renewed.object) == "deleted";
};

-- test: un compte supprimé part avec ses téléversements et leurs fichiers
{
    LET $marie = fn::essai_id("marie");
    LET $object = fn::essai_fiche(fn::essai_televerse($marie, 5)).object;
    fn::mail_account_delete({ account: $marie });
    LET $turn = type::record("mail_upload_account", record::id(type::record($marie)));
    LET $before_purge = record::exists($turn);
    LET $steps = array::map(<array> (0..12), |$i| fn::mail_account_purge_step({}).data.done);
    RETURN array::last($steps) AND $before_purge AND !record::exists($turn) AND (SELECT VALUE state FROM ONLY $object) == "deleted" AND (SELECT VALUE id FROM mail_upload WHERE account = type::record($marie)) == [];
};
