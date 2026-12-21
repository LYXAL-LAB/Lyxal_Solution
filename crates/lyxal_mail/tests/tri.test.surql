-- lyxal-test: assertions
-- Sous-lot 9d (SORT, THREAD, ESORT ; plan du lot 9, §5, décision R6, question Q6) : clés de tri et
-- décalage horaire de Date rangés à l'inscription (dépôt du titulaire et remise du service),
-- contrôlés par lyxal_core (64 caractères, décalage de −1 439 à 1 439), gardés avec la date seulement,
-- recopiés par la copie et le déplacement, immuables (READONLY) ; projections sort et thread de
-- fn::mail_message_keys (sous-lot 9f : sujet coupé à 256 caractères, 50 dernières références,
-- premier In-Reply-To, 5 000 au plus, plage d'UID ou liste d'UID) ; SENTBEFORE, SENTON et SENTSINCE au jour du fuseau de
-- l'en-tête (fn::mail_message_search) ; droits : titulaire, autre membre, administrateur, autre
-- organisation, compte de service, niveau d'assurance ; clés lues par la seule session système de
-- l'hôte après le contrôle du titulaire (fn::mail_mailbox_scope, décision du CTO du 2026-12-03).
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

-- préparation: domaines, comptes de jean et marie (alpha) et d'autre (beta), buckets chiffrés du courrier, dossier Tri de jean
{
    LET $domain = fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" }).data.id;
    LET $domain_beta = fn::mail_domain_create({ auth_domain: "auth_organization_domain:beta" }).data.id;
    LET $jean = fn::mail_account_create({ identity: "auth_identity:jean", domain: <string> $domain, local_part: "jean" }).data.account.id;
    LET $marie = fn::mail_account_create({ identity: "auth_identity:marie", domain: <string> $domain, local_part: "marie" }).data.account.id;
    LET $autre = fn::mail_account_create({ identity: "auth_identity:autre", domain: <string> $domain_beta, local_part: "autre" }).data.account.id;
    fn::storage_bucket_create({ tenant: "auth_organization:alpha", name: "lyxal-mail", encrypted: true });
    fn::storage_bucket_create({ tenant: "auth_organization:beta", name: "lyxal-mail", encrypted: true });
    LET $box = |$account, $role| <string> (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account AND role = $role LIMIT 1);
    LET $tri = fn::mail_mailbox_create({ account: <string> $jean, path: "Tri" }).data.id;
    CREATE passe:ids CONTENT {
        jean: <string> $jean, marie: <string> $marie, autre: <string> $autre,
        jean_inbox: $box($jean, "inbox"), jean_archive: $box($jean, "archive"), jean_trash: $box($jean, "trash"), tri: <string> $tri
    };
    DEFINE FUNCTION OVERWRITE fn::essai_id($name: string) -> string { RETURN (SELECT * FROM ONLY passe:ids)[$name]; };
};

-- préparation: aides d'essai : contenu déposé, message inscrit, élément de remise prêt à inscrire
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
    DEFINE FUNCTION OVERWRITE fn::essai_message($content: string, $mailbox: string, $extra: object) -> object {
        RETURN fn::mail_message_create(object::extend({
            content: $content, mailbox: $mailbox, received_at: time::now(),
            envelope: { subject: "Essai", from: [{ name: "Expéditeur", address: "exp@ailleurs.test" }] }, structure: { type: "text/plain", size: 100 }
        }, $extra));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_cle($n: int) -> string { RETURN string::concat(string::repeat("0", 60), <string> (1000 + $n)); };
    DEFINE FUNCTION OVERWRITE fn::essai_element($account: string, $n: int, $extra: object) -> object {
        LET $reserved = fn::mail_delivery_begin({ account: $account, size: 100, delivery_key: fn::essai_cle($n) }).data;
        RETURN object::extend({
            content: <string> $reserved.content, object: fn::essai_fichier($account, $reserved.storage_key, 100), received_at: time::now(), delivery_key: fn::essai_cle($n),
            envelope: { subject: "Re: Devis", date: d"2026-11-03T09:00:00Z", from: [{ name: "Anne", address: "Anne@ailleurs.test" }] }, structure: { type: "text/plain", size: 100 },
            message_id: string::concat("m", <string> $n, "@ailleurs.test"),
            reception: { spf: "pass", dkim: "pass", dmarc: "pass", iprev: "pass", antivirus: "not_scanned", spam: { verdict: "not_scanned" }, tls: true }
        }, $extra);
    };
};

-- préparation: contenus déposés dans le compte de jean (session système)
{
    LET $jean = fn::essai_id("jean");
    UPDATE passe:ids SET c1 = fn::essai_contenu($jean, 100), c2 = fn::essai_contenu($jean, 100), c3 = fn::essai_contenu($jean, 300),
        c4 = fn::essai_contenu($jean, 100), c5 = fn::essai_contenu($jean, 100);
};

-- ============================================================================
-- Clés rangées à l'inscription
-- ============================================================================

-- test: dépôt du titulaire : clés de tri, marque de réponse et décalage horaire rangés tels quels
-- en tant que: jean
{
    LET $created = fn::essai_message(fn::essai_id("c1"), fn::essai_id("tri"), {
        sent_at: d"2026-11-02T23:30:00Z", sent_offset: 60, base_subject: "Devis", subject_reply: true,
        sort_from: "anne", sort_to: "jean", sort_cc: "paul", sort_display_from: "anne martin", sort_display_to: "jean dupont",
        message_id: "racine@ailleurs.test"
    });
    UPDATE passe:ids SET m1 = <string> $created.data.id;
    RETURN $created.ok
        AND fn::mail_message_get({ message: <string> $created.data.id }).data.{ uid, sent_offset, subject_reply, sort_from, sort_to, sort_cc, sort_display_from, sort_display_to }
            == { uid: 1, sent_offset: 60, subject_reply: true, sort_from: "anne", sort_to: "jean", sort_cc: "paul", sort_display_from: "anne martin", sort_display_to: "jean dupont" };
};

-- test: sans clés : champs absents, marque de réponse fausse ; décalage sans date non gardé
-- en tant que: jean
{
    LET $created = fn::essai_message(fn::essai_id("c2"), fn::essai_id("tri"), { sent_offset: -300, base_subject: "Abricot", message_id: "enfant@ailleurs.test" });
    UPDATE passe:ids SET m2 = <string> $created.data.id;
    RETURN $created.data.{ uid, sent_at, sent_offset, subject_reply, sort_from, sort_display_to } == { uid: 2, sent_at: NONE, sent_offset: NONE, subject_reply: false, sort_from: NONE, sort_display_to: NONE };
};

-- test: clés refusées par lyxal_core : trop longues, décalage hors bornes, types ; rien d'inscrit
-- en tant que: jean
{
    LET $content = fn::essai_id("c5");
    LET $box = fn::essai_id("tri");
    LET $fields = |$extra| fn::essai_message($content, $box, $extra).error.details.fields;
    LET $total_avant = (SELECT VALUE total FROM ONLY type::record($box));
    LET $long = $fields({ sort_from: string::repeat("a", 65) });
    LET $display = $fields({ sort_display_to: string::repeat("é", 65) });
    LET $high = $fields({ sent_at: time::now(), sent_offset: 1440 });
    LET $low = $fields({ sent_at: time::now(), sent_offset: -1440 });
    LET $text = $fields({ sent_offset: "60" });
    LET $reply = $fields({ subject_reply: "oui" });
    LET $number = $fields({ sort_cc: 7 });
    RETURN $long.sort_from == ["CORE_VALIDATION_TOO_LONG"] AND $display.sort_display_to == ["CORE_VALIDATION_TOO_LONG"]
        AND $high.sent_offset != NONE AND $low.sent_offset != NONE AND $text.sent_offset != NONE
        AND $reply.subject_reply != NONE AND $number.sort_cc != NONE
        AND (SELECT VALUE total FROM ONLY type::record($box)) == $total_avant;
};

-- préparation: éléments de remise prêts à inscrire (session système : fichiers écrits dans le bucket chiffré)
{
    LET $account = fn::essai_id("jean");
    CREATE passe:remise CONTENT {
        with: fn::essai_element($account, 1, { sent_offset: -330, subject_reply: true, sort_from: "anne", sort_display_from: "anne", base_subject: "Devis", references: ["racine@ailleurs.test"] }),
        without: fn::essai_element($account, 2, { sent_offset: 120, envelope: { subject: "Sans date" } }),
        long: fn::essai_element($account, 3, { sort_to: string::repeat("x", 65) }),
        offset: fn::essai_element($account, 4, { sent_offset: 2000 }),
        reply: fn::essai_element($account, 5, { subject_reply: "oui" })
    };
};

-- test: remise par le service : clés et décalage rangés ; décalage gardé avec la date de l'enveloppe seulement
-- en tant que: worker
{
    LET $items = (SELECT * FROM ONLY passe:remise);
    LET $done = fn::mail_delivery_commit({ account: fn::essai_id("jean"), items: [$items.with, $items.without] }).data.items;
    LET $rows = (SELECT uid, sent_at, sent_offset, subject_reply, sort_from, sort_display_from FROM array::flatten($done.messages).message ORDER BY uid);
    RETURN $rows == [
        { uid: 1, sent_at: d"2026-11-03T09:00:00Z", sent_offset: -330, subject_reply: true, sort_from: "anne", sort_display_from: "anne" },
        { uid: 2, sent_at: NONE, sent_offset: NONE, subject_reply: false, sort_from: NONE, sort_display_from: NONE }
    ];
};

-- test: remise par le service : clés refusées par lyxal_core (rapport des primitives appelées directement)
-- en tant que: worker
{
    LET $items = (SELECT * FROM ONLY passe:remise);
    LET $refused = [$items.long, $items.offset, $items.reply].map(|$item| fn::mail_delivery_commit({ account: fn::essai_id("jean"), items: [$item] }).error);
    RETURN $refused.code == ["MAIL_INVALID_PARAMETERS", "MAIL_INVALID_PARAMETERS", "MAIL_INVALID_PARAMETERS"]
        AND $refused[0].details.fields["items[0].sort_to"] == ["CORE_VALIDATION_TOO_LONG"]
        AND $refused[1].details.fields["items[0].sent_offset"] != NONE
        AND $refused[2].details.fields["items[0].subject_reply"] != NONE;
};

-- test: copie et déplacement : clés, marque et décalage recopiés
-- en tant que: jean
{
    LET $box = fn::essai_id("tri");
    LET $keys = |$id| (SELECT sent_at, sent_offset, subject_reply, sort_from, sort_to, sort_cc, sort_display_from, sort_display_to FROM ONLY $id);
    LET $source = $keys(type::record(fn::essai_id("m1")));
    LET $copied = fn::mail_message_copy({ mailbox: $box, uids: [1], target: fn::essai_id("jean_archive") }).data.copied[0];
    LET $copy = $keys($copied.id);
    LET $moved = fn::mail_message_move({ mailbox: fn::essai_id("jean_archive"), uids: [$copied.uid], target: fn::essai_id("jean_trash") }).data.moved[0];
    LET $deplace = $keys($moved.id);
    RETURN $source == $copy AND $source.sort_from == "anne" AND $deplace == $source AND $deplace.sort_display_to == "jean dupont";
};

-- test: clés de tri, marque et décalage immuables (READONLY) et bornés par le schéma
{
    LET $fields = (INFO FOR TABLE mail_message).fields;
    RETURN ["sort_from", "sort_to", "sort_cc", "sort_display_from", "sort_display_to", "subject_reply", "sent_offset"]
        .all(|$name| string::contains($fields[$name], "READONLY"))
        AND string::contains($fields.sent_offset, "1439");
};

-- ============================================================================
-- Projections sort et thread
-- ============================================================================

-- préparation: message aux 60 références et au sujet de 300 caractères dans Tri (UID 3), réponse à racine (UID 4)
{
    LET $box = fn::essai_id("tri");
    LET $refs = (<array> (1..61)).map(|$n| string::concat("r", <string> $n, "@x"));
    fn::essai_message(fn::essai_id("c3"), $box, { references: $refs, base_subject: string::repeat("s", 300), message_id: "long@x",
        envelope: { subject: "Long", references: $refs, in_reply_to: ["r60@x", "autre@x"] }, sent_at: d"2026-11-01T10:00:00Z", sent_offset: 0 });
    fn::essai_message(fn::essai_id("c4"), $box, { message_id: "reponse@x", in_reply_to: ["racine@ailleurs.test"], base_subject: "Devis", subject_reply: true,
        envelope: { subject: "Re: Devis", in_reply_to: ["racine@ailleurs.test"] }, sort_from: "zoe", received_at: d"2026-10-01T00:00:00Z" });
};

-- test: projection sort (session système) : clés de SORT par UID croissant, sujet coupé à 256 caractères
{
    LET $rows = fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uids: [4, 1, 3, 2, 99], fields: "sort" }).data;
    RETURN $rows.next == NONE AND $rows.items.uid == [1, 2, 3, 4]
        AND $rows.items[0] == { uid: 1, received_at: $rows.items[0].received_at, sent_at: d"2026-11-02T23:30:00Z", size: 100, base_subject: "Devis",
            sort_from: "anne", sort_to: "jean", sort_cc: "paul", sort_display_from: "anne martin", sort_display_to: "jean dupont" }
        AND string::len($rows.items[2].base_subject) == 256 AND $rows.items[2].size == 300
        AND $rows.items[3].sort_from == "zoe" AND $rows.items[3].received_at == d"2026-10-01T00:00:00Z"
        AND fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uid_min: 2, limit: 2, fields: "sort" }).data.{ uids: items.uid, next } == { uids: [2, 3], next: { uid_min: 4 } }
        AND fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uid_min: 2, uid_max: 3, fields: "sort" }).data == { items: [$rows.items[1], $rows.items[2]], next: NONE };
};

-- test: projection thread (session système) : Message-ID, premier In-Reply-To, 50 dernières références, sujet coupé, marque de réponse
{
    LET $rows = fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uids: [1, 2, 3, 4], fields: "thread" }).data.items;
    RETURN $rows.uid == [1, 2, 3, 4]
        AND $rows[0].{ message_id, in_reply_to, references, base_subject, subject_reply } == { message_id: "racine@ailleurs.test", in_reply_to: NONE, references: [], base_subject: "Devis", subject_reply: true }
        AND array::len($rows[2].references) == 50 AND $rows[2].references[0] == "r11@x" AND array::last($rows[2].references) == "r60@x"
        AND $rows[2].in_reply_to == "r60@x" AND string::len($rows[2].base_subject) == 256
        AND $rows[3].{ message_id, in_reply_to, subject_reply } == { message_id: "reponse@x", in_reply_to: "racine@ailleurs.test", subject_reply: true }
        AND object::keys($rows[3]) == ["base_subject", "in_reply_to", "message_id", "received_at", "references", "sent_at", "subject_reply", "uid"]
        AND fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uid_min: 1, fields: "thread" }).data.items == $rows;
};

-- test: projections sort et thread (session système) : 5 000 au plus, une sélection, compte exigé ; fn::mail_message_list ne les offre plus
{
    LET $box = fn::essai_id("tri");
    LET $fields = |$params| fn::mail_message_keys(object::extend({ mailbox: $box, account: fn::essai_id("jean") }, $params)).error.details.fields;
    LET $many = (<array> (1..5002));
    LET $refused = [
        $fields({ fields: "sort", limit: 5001 }), $fields({ fields: "thread", limit: 5001 }),
        $fields({ fields: "sort", uids: $many }), $fields({ fields: "thread", uids: [1], uid_max: 4 }), $fields({ fields: "tri" }),
        fn::mail_message_list({ mailbox: $box, fields: "sort" }).error.details.fields, fn::mail_message_list({ mailbox: $box, fields: "thread" }).error.details.fields
    ];
    RETURN $refused[0].limit == ["too_large_for_fields"] AND $refused[1].limit == ["too_large_for_fields"]
        AND $refused[2].uids != NONE AND $refused[3].uids == ["uids_or_uid_range"] AND $refused[4].fields != NONE
        AND $refused[5].fields != NONE AND $refused[6].fields != NONE
        AND fn::mail_message_keys({ mailbox: $box, fields: "sort" }).error.details.fields.account == ["CORE_VALIDATION_REQUIRED"]
        AND fn::mail_message_keys({ mailbox: $box, account: fn::essai_id("jean"), fields: "thread", limit: 5000 }).data.items.uid == [1, 2, 3, 4];
};

-- test: session système : un dossier d'un autre compte que celui contrôlé est refusé (dossier invisible)
RETURN fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("marie"), uids: [1], fields: "sort" }).error.code == "MAIL_MAILBOX_NOT_FOUND"
    AND fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("marie"), uid_min: 1, fields: "thread" }).error.code == "MAIL_MAILBOX_NOT_FOUND"
    AND fn::mail_message_keys({ mailbox: "mail_mailbox:absent", account: fn::essai_id("jean"), uid_min: 1, fields: "sort" }).error.code == "MAIL_MAILBOX_NOT_FOUND";

-- test: le titulaire passe le contrôle (compte du dossier rendu) mais ne lit pas les clés lui-même
-- en tant que: jean
RETURN fn::mail_mailbox_scope({ mailbox: fn::essai_id("tri") }).data.account == type::record(fn::essai_id("jean"))
    AND fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uids: [1], fields: "sort" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uid_min: 1, fields: "thread" }).error.code == "MAIL_PERMISSION_DENIED";

-- test: le compte de service (mail.worker) ne lit pas les clés par ici
-- en tant que: worker
RETURN fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uids: [1], fields: "sort" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uids: [1], fields: "thread" }).error.code == "MAIL_PERMISSION_DENIED";

-- test: un autre membre ne passe pas le contrôle et ne lit pas les clés de la boîte de jean
-- en tant que: marie
RETURN fn::mail_mailbox_scope({ mailbox: fn::essai_id("tri") }).error.code == "MAIL_MAILBOX_NOT_FOUND"
    AND fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uids: [1], fields: "sort" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uid_min: 1, fields: "thread" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_message_key_rows(type::record(fn::essai_id("tri")), 1, 4, NONE, "sort", 10) == []
    AND fn::mail_message_key_rows(type::record(fn::essai_id("tri")), 0, 0, [1], "thread", 10) == [];

-- test: l'administrateur de l'organisation ne lit pas les clés de la boîte de jean
-- en tant que: admin
RETURN fn::mail_mailbox_scope({ mailbox: fn::essai_id("tri") }).error.code IN ["MAIL_MAILBOX_NOT_FOUND", "MAIL_PERMISSION_DENIED"]
    AND fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uids: [1], fields: "sort" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uid_min: 1, fields: "thread" }).error.code == "MAIL_PERMISSION_DENIED";

-- test: une autre organisation ne lit pas les clés de la boîte de jean
-- en tant que: autre
RETURN fn::mail_mailbox_scope({ mailbox: fn::essai_id("tri") }).error.code IN ["MAIL_MAILBOX_NOT_FOUND", "MAIL_PERMISSION_DENIED"]
    AND fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uids: [1], fields: "sort" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_message_keys({ mailbox: fn::essai_id("tri"), account: fn::essai_id("jean"), uid_min: 1, fields: "thread" }).error.code == "MAIL_PERMISSION_DENIED";

-- ============================================================================
-- SENTBEFORE, SENTON, SENTSINCE au jour du fuseau de l'en-tête (question Q6)
-- ============================================================================

-- test: jour de Date dans son fuseau : 23 h 30 UTC à +01:00 est le 3 novembre ; −05:30 le 3 novembre à 03 h 30 ; sans décalage, jour UTC
-- en tant que: jean
{
    LET $box = fn::essai_id("tri");
    LET $search = |$criteria| fn::mail_message_search({ mailbox: $box, criteria: $criteria }).data.uids;
    LET $on = |$day, $next| [{ op: "sent_since", value: $day }, { op: "sent_before", value: $next }, { op: "and", count: 2 }];
    -- UID 1 : 2026-11-02T23:30Z, +60 → 3 novembre ; UID 3 : 2026-11-01T10:00Z, +0 → 1er novembre
    RETURN $search($on(d"2026-11-03T00:00:00Z", d"2026-11-04T00:00:00Z")) == [1]
        AND $search($on(d"2026-11-02T00:00:00Z", d"2026-11-03T00:00:00Z")) == []
        AND $search($on(d"2026-11-01T00:00:00Z", d"2026-11-02T00:00:00Z")) == [3]
        AND $search([{ op: "sent_before", value: d"2026-11-03T00:00:00Z" }]) == [3]
        AND $search([{ op: "sent_since", value: d"2026-11-03T00:00:00Z" }]) == [1];
};

-- test: remise à −05:30 : 09 h UTC est 03 h 30 le même jour (3 novembre), jamais le 2
-- en tant que: jean
{
    LET $inbox = fn::essai_id("jean_inbox");
    LET $search = |$criteria| fn::mail_message_search({ mailbox: $inbox, criteria: $criteria }).data.uids;
    RETURN $search([{ op: "sent_since", value: d"2026-11-03T00:00:00Z" }, { op: "sent_before", value: d"2026-11-04T00:00:00Z" }, { op: "and", count: 2 }]) == [1];
};

-- test: un autre membre ne cherche pas par date dans la boîte de jean
-- en tant que: marie
RETURN fn::mail_message_search({ mailbox: fn::essai_id("tri"), criteria: [{ op: "sent_since", value: d"2026-01-01T00:00:00Z" }] }).error.code == "MAIL_MAILBOX_NOT_FOUND";
