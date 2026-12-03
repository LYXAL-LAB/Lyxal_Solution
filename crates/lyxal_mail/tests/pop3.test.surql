-- lyxal-test: assertions
-- POP3 (sous-lots 9e et 9f) : projection size de fn::mail_message_keys (UID et taille rangée,
-- photographie de la boîte de POP3 ; plage d'UID avec limit, 50 000 au plus, pages par uid_min,
-- LIMIT qui arrête le parcours, ou liste d'UID), effacements de QUIT (\Deleted posé par UID
-- puis fn::mail_message_expunge par UID : message effacé ailleurs ignoré, message non marqué
-- jamais effacé), \Seen posé par RETR ; droits : titulaire, compte de service, autre membre,
-- administrateur, autre organisation ; photographie lue par la seule session système de l'hôte
-- après le contrôle du titulaire (fn::mail_mailbox_scope, décision du CTO du 2026-12-03).
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "auth.member.read", "auth.organization.settings.manage"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "auth.member.read", "auth.organization.settings.manage"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["mail.worker", "storage.worker"] }

-- préparation: organisations alpha et beta, identités et sessions lyxal_auth, domaines vérifiés, table de passage
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $person IN [["admin", "alpha"], ["jean", "alpha"], ["marie", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test") } };
        RELATE $identity->auth_member_of->$organization;
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_identity:worker CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "worker@lyxal.test" } };
    CREATE auth_session:worker CONTENT { identity: auth_identity:worker, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_organization_domain:alpha CONTENT { organization: auth_organization:alpha, domain: "alpha.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    CREATE auth_organization_domain:beta CONTENT { organization: auth_organization:beta, domain: "beta.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- préparation: domaines, comptes de jean et marie (alpha) et d'autre (beta), buckets chiffrés du courrier
{
    LET $domain = fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" }).data.id;
    LET $domain_beta = fn::mail_domain_create({ auth_domain: "auth_organization_domain:beta" }).data.id;
    LET $jean = fn::mail_account_create({ identity: "auth_identity:jean", domain: <string> $domain, local_part: "jean" }).data.account.id;
    LET $marie = fn::mail_account_create({ identity: "auth_identity:marie", domain: <string> $domain, local_part: "marie" }).data.account.id;
    LET $autre = fn::mail_account_create({ identity: "auth_identity:autre", domain: <string> $domain_beta, local_part: "autre" }).data.account.id;
    fn::storage_bucket_create({ tenant: "auth_organization:alpha", name: "lyxal-mail", encrypted: true });
    fn::storage_bucket_create({ tenant: "auth_organization:beta", name: "lyxal-mail", encrypted: true });
    LET $box = |$account, $role| <string> (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account AND role = $role LIMIT 1);
    CREATE passe:ids CONTENT {
        jean: <string> $jean, marie: <string> $marie, autre: <string> $autre,
        jean_inbox: $box($jean, "inbox"), jean_archive: $box($jean, "archive")
    };
    DEFINE FUNCTION OVERWRITE fn::essai_id($name: string) -> string { RETURN (SELECT * FROM ONLY passe:ids)[$name]; };
};

-- préparation: aides d'essai : contenu déposé, message inscrit
{
    DEFINE FUNCTION OVERWRITE fn::essai_fichier($account: string, $key: string, $size: int) -> string {
        LET $tenant = (SELECT VALUE tenant FROM ONLY type::record($account));
        LET $bucket = (SELECT VALUE id FROM ONLY storage_bucket WHERE tenant = $tenant AND name = "lyxal-mail" LIMIT 1);
        LET $object = fn::storage_object_begin({ bucket: <string> $bucket, key: $key, filename: "message.eml", declared_size: $size }).data;
        fn::storage_object_commit({ object: <string> $object.id, size: $size, content_type: "message/rfc822", blake3: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262", content_key: "enc:v2:essai-files-1:QUJD" });
        RETURN <string> $object.id;
    };
    DEFINE FUNCTION OVERWRITE fn::essai_contenu($account: string, $size: int) -> string {
        LET $reserved = fn::mail_content_begin({ account: $account, size: $size }).data;
        fn::mail_content_attach({ content: <string> $reserved.content, object: fn::essai_fichier($account, $reserved.key, $size) });
        RETURN <string> $reserved.content;
    };
    DEFINE FUNCTION OVERWRITE fn::essai_message($content: string, $mailbox: string) -> object {
        RETURN fn::mail_message_create({
            content: $content, mailbox: $mailbox, received_at: time::now(),
            envelope: { subject: "Essai", from: [{ name: "Expéditeur", address: "exp@ailleurs.test" }] }, structure: { type: "text/plain", size: 100 }
        });
    };
};

-- préparation: contenus déposés dans le compte de jean (session système)
{
    LET $jean = fn::essai_id("jean");
    UPDATE passe:ids SET c1 = fn::essai_contenu($jean, 100), c2 = fn::essai_contenu($jean, 300), c3 = fn::essai_contenu($jean, 200),
        c4 = fn::essai_contenu($jean, 150);
};

-- test: messages inscrits dans INBOX par le titulaire (UID 1 à 3), un dans Archive
-- en tant que: jean
{
    LET $inbox = fn::essai_id("jean_inbox");
    LET $created = [
        fn::essai_message(fn::essai_id("c1"), $inbox), fn::essai_message(fn::essai_id("c2"), $inbox),
        fn::essai_message(fn::essai_id("c3"), $inbox), fn::essai_message(fn::essai_id("c4"), fn::essai_id("jean_archive"))
    ];
    RETURN $created.map(|$r| $r.ok) == [true, true, true, true] AND $created.map(|$r| $r.data.uid) == [1, 2, 3, 1];
};

-- ============================================================================
-- Projection size de fn::mail_message_keys (photographie de POP3)
-- ============================================================================

-- test: projection size (session système) : UID et taille rangée par UID croissant, pages par uid_min, liste d'UID, rien d'autre
{
    LET $inbox = fn::essai_id("jean_inbox");
    LET $jean = fn::essai_id("jean");
    LET $all = fn::mail_message_keys({ mailbox: $inbox, account: $jean, fields: "size" }).data;
    LET $first = fn::mail_message_keys({ mailbox: $inbox, account: $jean, fields: "size", limit: 2 }).data;
    LET $second = fn::mail_message_keys({ mailbox: $inbox, account: $jean, fields: "size", uid_min: 3, limit: 2 }).data;
    LET $listed = fn::mail_message_keys({ mailbox: $inbox, account: $jean, fields: "size", uids: [3, 1, 99] }).data;
    RETURN $all == { items: [{ uid: 1, size: 100 }, { uid: 2, size: 300 }, { uid: 3, size: 200 }], next: NONE }
        AND $first == { items: [{ uid: 1, size: 100 }, { uid: 2, size: 300 }], next: { uid_min: 3 } }
        AND $second == { items: [{ uid: 3, size: 200 }], next: NONE }
        AND $listed == { items: [{ uid: 1, size: 100 }, { uid: 3, size: 200 }], next: NONE }
        AND fn::mail_message_keys({ mailbox: fn::essai_id("jean_archive"), account: $jean, fields: "size" }).data.items == [{ uid: 1, size: 150 }]
        AND fn::mail_message_keys({ mailbox: $inbox, account: fn::essai_id("marie"), fields: "size" }).error.code == "MAIL_MAILBOX_NOT_FOUND";
};

-- test: projection size (session système) : bornes (50 000 au plus, une sélection, projection et compte exigés), plage vide, plage d'un UID
{
    LET $inbox = fn::essai_id("jean_inbox");
    LET $jean = fn::essai_id("jean");
    LET $fields = |$params| fn::mail_message_keys(object::extend({ mailbox: $inbox, account: $jean }, $params)).error.details.fields;
    RETURN ($fields({ fields: "size", limit: 50001 })).limit == ["CORE_VALIDATION_TOO_LARGE"]
        AND ($fields({ fields: "size", uids: [1], limit: 1 })).uids == ["uids_or_uid_range"]
        AND ($fields({ fields: "size", uids: [1], uid_min: 1 })).uids == ["uids_or_uid_range"]
        AND ($fields({ fields: "uid" })).fields != NONE AND ($fields({})).fields != NONE
        AND ($fields({ fields: "size", uids: [] })).uids != NONE
        AND fn::mail_message_keys({ mailbox: $inbox, fields: "size" }).error.details.fields.account == ["CORE_VALIDATION_REQUIRED"]
        AND fn::mail_message_keys({ mailbox: $inbox, account: $jean, fields: "size", limit: 50000 }).data.items.uid == [1, 2, 3]
        AND fn::mail_message_keys({ mailbox: $inbox, account: $jean, fields: "size", uid_min: 2, uid_max: 2 }).data.items == [{ uid: 2, size: 300 }]
        AND fn::mail_message_keys({ mailbox: $inbox, account: $jean, fields: "size", uid_min: 4 }).data == { items: [], next: NONE }
        AND fn::mail_message_keys({ mailbox: $inbox, account: $jean, fields: "size", uid_min: 3, uid_max: 2 }).data == { items: [], next: NONE }
        AND fn::mail_message_keys({ mailbox: "mail_mailbox:absent", account: $jean, fields: "size" }).error.code == "MAIL_MAILBOX_NOT_FOUND";
};

-- test: le titulaire passe le contrôle mais ne photographie pas la boîte lui-même
-- en tant que: jean
RETURN fn::mail_mailbox_scope({ mailbox: fn::essai_id("jean_inbox") }).data.account == type::record(fn::essai_id("jean"))
    AND fn::mail_message_keys({ mailbox: fn::essai_id("jean_inbox"), account: fn::essai_id("jean"), fields: "size" }).error.code == "MAIL_PERMISSION_DENIED";

-- test: le compte de service (mail.worker) ne photographie pas la boîte par ici
-- en tant que: worker
RETURN fn::mail_message_keys({ mailbox: fn::essai_id("jean_inbox"), account: fn::essai_id("jean"), fields: "size" }).error.code == "MAIL_PERMISSION_DENIED";

-- test: un autre membre ne passe pas le contrôle et ne photographie pas la boîte de jean
-- en tant que: marie
RETURN fn::mail_mailbox_scope({ mailbox: fn::essai_id("jean_inbox") }).error.code == "MAIL_MAILBOX_NOT_FOUND"
    AND fn::mail_message_keys({ mailbox: fn::essai_id("jean_inbox"), account: fn::essai_id("jean"), fields: "size" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_message_keys({ mailbox: fn::essai_id("jean_inbox"), account: fn::essai_id("jean"), fields: "size", uids: [1] }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_message_key_rows(type::record(fn::essai_id("jean_inbox")), 1, 3, NONE, "size", 10) == []
    AND fn::mail_message_key_rows(type::record(fn::essai_id("jean_inbox")), 0, 0, [1, 2], "size", 10) == [];

-- test: l'administrateur de l'organisation ne photographie pas la boîte de jean
-- en tant que: admin
RETURN fn::mail_message_keys({ mailbox: fn::essai_id("jean_inbox"), account: fn::essai_id("jean"), fields: "size" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_message_key_rows(type::record(fn::essai_id("jean_inbox")), 1, 3, NONE, "size", 10) == [];

-- test: une autre organisation ne photographie pas la boîte de jean
-- en tant que: autre
RETURN fn::mail_mailbox_scope({ mailbox: fn::essai_id("jean_inbox") }).error.code IN ["MAIL_MAILBOX_NOT_FOUND", "MAIL_PERMISSION_DENIED"]
    AND fn::mail_message_keys({ mailbox: fn::essai_id("jean_inbox"), account: fn::essai_id("jean"), fields: "size" }).error.code == "MAIL_PERMISSION_DENIED";

-- ============================================================================
-- RETR et QUIT : écritures de la session, au nom du titulaire
-- ============================================================================

-- test: RETR pose \Seen par UID ; un autre membre ne le peut pas
-- en tant que: jean
{
    LET $inbox = fn::essai_id("jean_inbox");
    LET $seen = fn::mail_message_flags_set({ mailbox: $inbox, uids: [2], add: ["$seen"] }).data;
    RETURN $seen.updated.map(|$m| [$m.uid, $m.seen]) == [[2, true]]
        AND fn::mail_message_list({ mailbox: $inbox, fields: "flags" }).data.items.map(|$m| $m.seen) == [false, true, false];
};

-- test: un autre membre ne marque ni n'efface rien dans la boîte de jean
-- en tant que: marie
{
    LET $inbox = fn::essai_id("jean_inbox");
    RETURN fn::mail_message_flags_set({ mailbox: $inbox, uids: [1], add: ["$deleted"] }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::mail_message_expunge({ mailbox: $inbox, uids: [1] }).error.code == "MAIL_MAILBOX_NOT_FOUND";
};

-- test: QUIT : \Deleted posé puis effacement par UID ; UID absent (effacé ailleurs) ignoré ; message non marqué jamais effacé
-- en tant que: jean
{
    LET $inbox = fn::essai_id("jean_inbox");
    -- Effacement par une autre session (IMAP) avant le QUIT
    fn::mail_message_flags_set({ mailbox: $inbox, uids: [3], add: ["$deleted"] });
    fn::mail_message_expunge({ mailbox: $inbox, uids: [3] });
    -- Effacement par UID sans \Deleted : rien
    LET $unmarked = fn::mail_message_expunge({ mailbox: $inbox, uids: [2] }).data.expunged;
    -- QUIT de POP3 : messages 1 et 3 marqués par DELE
    LET $flagged = fn::mail_message_flags_set({ mailbox: $inbox, uids: [1, 3], add: ["$deleted"] }).data;
    LET $expunged = fn::mail_message_expunge({ mailbox: $inbox, uids: [1, 3] }).data;
    RETURN $unmarked == [] AND $flagged.updated.uid == [1]
        AND $expunged.expunged.uid == [1] AND $expunged.more == false
        AND fn::mail_mailbox_get({ mailbox: $inbox }).data.{ total, deleted_count } == { total: 1, deleted_count: 0 };
};

-- test: après QUIT, la photographie suivante (session système) ne voit que le message gardé ; l'autre dossier n'est pas touché
RETURN fn::mail_message_keys({ mailbox: fn::essai_id("jean_inbox"), account: fn::essai_id("jean"), fields: "size" }).data.items == [{ uid: 2, size: 300 }]
    AND fn::mail_message_keys({ mailbox: fn::essai_id("jean_archive"), account: fn::essai_id("jean"), fields: "size" }).data.items.uid == [1];
