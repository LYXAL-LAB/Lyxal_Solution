-- lyxal-test: assertions
-- Recherche JMAP (sous-lot 12d) : fenêtres de la vue par date, critères du compte entier et des
-- fils, clés de tri, messages nommés, textes, changements d'une requête et rangs, isolement.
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


-- préparation: douze messages de jean (deux dossiers, trois fils), un chez marie et un chez autre
{
    LET $jean = fn::essai_id("jean");
    LET $inbox = fn::essai_id("jean_inbox");
    LET $archive = fn::essai_id("jean_archive");
    DEFINE FUNCTION OVERWRITE fn::essai_noter($values: object) { UPDATE passe:ids MERGE $values; };
    DEFINE FUNCTION OVERWRITE fn::essai_cle($name: string) -> string { RETURN <string> record::id(type::record(fn::essai_id($name))); };
    -- a1 … a3 : un fil (a1 lu, a2 lu et important, a3 non lu en archive) ; b1, b2 : un fil lu ; c1 : seul, brouillon
    LET $a1 = fn::essai_message($jean, $inbox, { message_id: "a1@x.test", seen: true, received_at: d"2026-01-01T10:00:00Z", size: 100, sort_display_from: "zoé", base_subject: "Beta" }).data;
    LET $a2 = fn::essai_message($jean, $inbox, { message_id: "a2@x.test", base_subject: "Beta", in_reply_to: ["a1@x.test"], references: ["a1@x.test"], seen: true, flagged: true, received_at: d"2026-01-02T10:00:00Z", size: 200, has_attachment: true }).data;
    LET $a3 = fn::essai_message($jean, $archive, { message_id: "a3@x.test", base_subject: "Beta", in_reply_to: ["a1@x.test"], references: ["a1@x.test"], received_at: d"2026-01-03T10:00:00Z", size: 300 }).data;
    LET $b1 = fn::essai_message($jean, $inbox, { message_id: "b1@x.test", seen: true, received_at: d"2026-01-04T10:00:00Z", size: 400, keywords: ["projet"] }).data;
    LET $b2 = fn::essai_message($jean, $archive, { message_id: "b2@x.test", in_reply_to: ["b1@x.test"], references: ["b1@x.test"], seen: true, received_at: d"2026-01-05T10:00:00Z", size: 500 }).data;
    LET $c1 = fn::essai_message($jean, $inbox, { message_id: "c1@x.test", draft: true, received_at: d"2026-01-05T10:00:00Z", size: 600 }).data;
    -- d1 : \Deleted, n'existe pas pour JMAP
    LET $d1 = fn::essai_message($jean, $inbox, { message_id: "d1@x.test", deleted: true, received_at: d"2026-01-06T10:00:00Z", size: 700 }).data;
    LET $m1 = fn::essai_message(fn::essai_id("marie"), fn::essai_id("marie_inbox"), { message_id: "m1@x.test", received_at: d"2026-01-07T10:00:00Z" }).data;
    LET $o1 = fn::essai_message(fn::essai_id("autre"), fn::essai_id("autre_inbox"), { message_id: "o1@x.test", received_at: d"2026-01-07T10:00:00Z" }).data;
    fn::essai_noter({ a1: <string> $a1.id, a2: <string> $a2.id, a3: <string> $a3.id, b1: <string> $b1.id, b2: <string> $b2.id, c1: <string> $c1.id, d1: <string> $d1.id, m1: <string> $m1.id, o1: <string> $o1.id });
    fn::essai_noter({ noms: object::from_entries([["a1", $a1.email_id], ["a2", $a2.email_id], ["a3", $a3.email_id], ["b1", $b1.email_id], ["b2", $b2.email_id], ["c1", $c1.email_id], ["d1", $d1.email_id], ["m1", $m1.email_id], ["o1", $o1.email_id]].map(|$x| [$x[1], $x[0]])) });
    -- Noms courts des messages rendus, dans l'ordre ; matched appliqué comme le fait la session
    DEFINE FUNCTION OVERWRITE fn::essai_noms($data: object) -> array {
        LET $noms = (SELECT VALUE noms FROM ONLY passe:ids);
        RETURN array::map(array::filter($data.rows, |$r| $data.matched IS NONE OR $r.uid IN $data.matched), |$r| $noms[$r.id]);
    };
    DEFINE FUNCTION OVERWRITE fn::essai_trouve($criteria: array) -> array { RETURN array::sort::asc(fn::essai_noms(fn::mail_email_query({ account: fn::essai_id("jean"), criteria: $criteria }).data)); };
};

-- test: compte entier : messages visibles, du plus récent au plus ancien, état lu avec eux
-- en tant que: jean
{
    LET $all = fn::mail_email_query({});
    LET $names = fn::essai_noms($all.data);
    RETURN $all.ok AND $all.data.next IS NONE AND $all.data.matched IS NONE AND $all.data.unindexed == []
        AND $all.data.state == fn::mail_jmap_states({}).data.email
        AND array::sort::asc(array::slice($names, 0, 2)) == ["b2", "c1"] AND array::slice($names, 2) == ["b1", "a3", "a2", "a1"]
        AND array::sort::asc(object::keys($all.data.rows[0])) == ["id", "received_at", "thread", "uid"];
};

-- test: fenêtres du compte et d'un dossier : la suite reprend sans trou ni doublon, à toute taille
{
    LET $jean = fn::essai_id("jean");
    LET $walk = |$box: option<string>, $size: int| array::fold(<array> (0..12), { names: [], next: NONE, done: false }, |$acc, $i| {
        IF $acc.done { RETURN $acc; };
        LET $page = fn::mail_email_query({ account: $jean, mailbox: $box, limit: $size, after: $acc.next }).data;
        RETURN { names: $acc.names + fn::essai_noms($page), next: $page.next, done: $page.next IS NONE };
    });
    LET $whole = fn::essai_noms(fn::mail_email_query({ account: $jean }).data);
    LET $inbox = fn::essai_id("jean_inbox");
    RETURN array::all([1, 2, 3, 4, 50], |$size| {
        LET $a = $walk(NONE, $size);
        LET $b = $walk($inbox, $size);
        RETURN $a.done AND $a.names == $whole AND $b.done AND $b.names == ["c1", "b1", "a2", "a1"];
    });
};

-- test: dossier au contenu très espacé : fenêtres élargies jusqu'au plus ancien
{
    LET $marie = fn::essai_id("marie");
    LET $inbox = fn::essai_id("marie_inbox");
    fn::essai_message($marie, $inbox, { message_id: "vieux@x.test", received_at: d"1990-01-01T00:00:00Z" });
    FOR $i IN 0..5 { fn::essai_message($marie, $inbox, { message_id: string::concat("r", <string> $i, "@x.test"), received_at: d"2026-01-08T10:00:00Z" + duration::from_secs($i) }); };
    LET $first = fn::mail_email_query({ account: $marie, mailbox: $inbox, limit: 6 }).data;
    LET $last = fn::mail_email_query({ account: $marie, mailbox: $inbox, limit: 6, after: $first.next }).data;
    LET $page = fn::mail_query_page(type::record($marie), (SELECT id, total, received_min, received_max FROM ONLY type::record($inbox)), NONE, 7, false);
    RETURN array::len($first.rows) == 6 AND array::len($last.rows) == 1 AND $last.rows[0].received_at == d"1990-01-01T00:00:00Z" AND $last.next IS NONE
        AND array::len($page.rows) == 7 AND $page.next IS NONE;
};

-- test: critères du compte entier : dossier, autres dossiers, pièce jointe, taille, date, drapeau, en-tête présent
{
    LET $inbox = fn::essai_cle("jean_inbox");
    LET $archive = fn::essai_cle("jean_archive");
    RETURN fn::essai_trouve([{ op: "mailbox", value: $archive }]) == ["a3", "b2"]
        AND fn::essai_trouve([{ op: "mailbox_other", values: [$archive] }]) == ["a1", "a2", "b1", "c1"]
        AND fn::essai_trouve([{ op: "mailbox_other", values: [$archive, $inbox] }]) == []
        AND fn::essai_trouve([{ op: "attachment" }]) == ["a2"]
        AND fn::essai_trouve([{ op: "attachment" }, { op: "not" }]) == ["a1", "a3", "b1", "b2", "c1"]
        AND fn::essai_trouve([{ op: "larger", value: 399 }, { op: "flag", name: "seen" }, { op: "and", count: 2 }]) == ["b1", "b2"]
        AND fn::essai_trouve([{ op: "received_before", value: d"2026-01-02T10:00:00Z" }]) == ["a1"]
        AND fn::essai_trouve([{ op: "keyword", value: "Projet" }]) == ["b1"]
        AND fn::essai_trouve([{ op: "header", field: "subject", value: "" }]) == ["a1", "a2", "a3", "b1", "b2", "c1"]
        AND fn::essai_trouve([{ op: "header", field: "cc", value: "" }]) == [];
};

-- test: mots-clés de fil : un message du fil, tous, aucun ; \Deleted ne compte pas
{
    LET $some = |$leaf: object| fn::essai_trouve([object::extend({ op: "thread_some" }, $leaf)]);
    LET $all = |$leaf: object| fn::essai_trouve([object::extend({ op: "thread_all" }, $leaf)]);
    RETURN $some({ value: "$seen" }) == ["a1", "a2", "a3", "b1", "b2"] AND $all({ value: "$seen" }) == ["b1", "b2"]
        AND $some({ value: "$flagged" }) == ["a1", "a2", "a3"] AND $all({ value: "$flagged" }) == []
        AND $all({ value: "$draft" }) == ["c1"] AND $some({ value: "$answered" }) == [] AND $all({ value: "$answered" }) == []
        AND $some({ value: "PROJET" }) == ["b1", "b2"] AND $all({ value: "projet" }) == []
        AND fn::essai_trouve([{ op: "thread_some", value: "$seen" }, { op: "not" }]) == ["c1"];
};

-- test: fils et programme, appelés seuls
{
    LET $mails = [{ thread: "x", seen: true, answered: false, flagged: false, draft: false, keywords: ["a"] }, { thread: "x", seen: false, answered: false, flagged: false, draft: false, keywords: ["a"] }];
    LET $jean = type::record(fn::essai_id("jean"));
    RETURN fn::mail_query_threads($mails, { op: "thread_some", value: "$seen" }) == ["x"] AND fn::mail_query_threads($mails, { op: "thread_all", value: "$seen" }) == []
        AND fn::mail_query_threads($mails, { op: "thread_all", value: "A" }) == ["x"]
        AND fn::mail_query_program($jean, [{ op: "keyword", value: "AB" }, { op: "mailbox", value: "k" }, { op: "all" }], []) == [{ op: "keyword", value: "ab" }, { op: "mailbox", value: mail_mailbox:k }, { op: "all" }]
        AND array::len(fn::mail_query_rows(type::record("mail_message_date", string::concat(<string> record::id($jean), "_")..string::concat(<string> record::id($jean), "_~")), 3, false, false)) == 3;
};

-- test: messages nommés : ceux du compte seulement, clés de tri à la demande
{
    LET $jean = fn::essai_id("jean");
    LET $keys = [fn::essai_cle("a1"), fn::essai_cle("d1"), fn::essai_cle("m1"), fn::essai_cle("o1"), "absent"];
    LET $data = fn::mail_email_query({ account: $jean, messages: $keys, keys: true }).data;
    LET $row = $data.rows[0].keys;
    RETURN fn::essai_noms($data) == ["a1"] AND $data.next IS NONE
        AND $row.from == "zoé" AND $row.to == "" AND $row.subject == "Beta" AND $row.size == 100 AND $row.seen AND $row.sent_at == d"2026-01-01T10:00:00Z"
        AND array::len(fn::mail_query_named(type::record($jean), $keys)) == 2;
};

-- test: textes : trouvés par l'index, pas encore indexés à vérifier, ensemble manquant refusé
{
    LET $jean = fn::essai_id("jean");
    LET $texts = { found: [[fn::essai_cle("a1"), fn::essai_cle("o1")]], unindexed: [fn::essai_cle("b1")] };
    LET $ask = |$criteria: array| fn::mail_email_query({ account: $jean, criteria: $criteria, texts: $texts, messages: [fn::essai_cle("a1"), fn::essai_cle("a2"), fn::essai_cle("b1")] }).data;
    LET $yes = $ask([{ op: "text", set: 0 }]);
    LET $no = $ask([{ op: "text", set: 0 }, { op: "not" }]);
    RETURN array::sort::asc(fn::essai_noms($yes)) == ["a1", "b1"] AND $yes.unindexed == [fn::essai_cle("b1")]
        AND array::sort::asc(fn::essai_noms($no)) == ["a2", "b1"] AND $no.unindexed == [fn::essai_cle("b1")]
        AND fn::mail_email_query({ account: $jean, criteria: [{ op: "text", set: 1 }], texts: $texts }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_email_query({ account: $jean, criteria: [{ op: "text", set: 0 }] }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_query_texts_check($texts).valid AND !fn::mail_query_texts_check({ found: [[1]], unindexed: [] }).valid AND !fn::mail_query_texts_check({ found: [] }).valid;
};

-- test: index plein texte du compte : contenus trouvés et pas encore indexés ; session système seulement
{
    LET $jean = fn::essai_id("jean");
    LET $content = (SELECT VALUE content FROM ONLY type::record(fn::essai_id("a1")));
    LET $written = fn::mail_search_index_write({ items: [{ content: <string> $content, version: 2, terms: "aaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbb", truncated: false, extracted: { read: 0, unread: 0, unreadable: 0 } }] });
    LET $ask = |$leaves: array| fn::mail_search_account_resolve({ account: $jean, leaves: $leaves, text_version: 2 }).data;
    LET $one = $ask([{ terms: [["aaaaaaaaaaaaaaaa"], ["bbbbbbbbbbbbbbbb"]] }]);
    LET $two = $ask([{ terms: [["cccccccccccccccc"]] }, { terms: [["cccccccccccccccc", "bbbbbbbbbbbbbbbb"]] }]);
    RETURN $written.ok AND $one.found == [[fn::essai_cle("a1")]] AND fn::essai_cle("a1") NOT IN $one.unindexed AND fn::essai_cle("b1") IN $one.unindexed AND fn::essai_cle("m1") NOT IN $one.unindexed
        AND $two.found == [[], [fn::essai_cle("a1")]]
        AND fn::mail_search_account_resolve({ account: fn::essai_id("marie"), leaves: [{ terms: [["aaaaaaaaaaaaaaaa"]] }], text_version: 2 }).data.found == [[]]
        AND fn::mail_search_account_resolve({ account: $jean, leaves: [], text_version: 2 }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: clés de l'index comptées avant d'être rendues
{
    LET $jean = fn::essai_id("jean");
    LET $ask = |$max: int| fn::mail_search_account_resolve({ account: $jean, leaves: [{ terms: [["cccccccccccccccc"]] }], text_version: 2, max_keys: $max }).data;
    LET $all = $ask(10000);
    LET $few = $ask($all.total - 1);
    RETURN $all.total > 1 AND !$all.more AND $all.total == array::len($all.unindexed) + array::len($all.found[0])
        AND $few == { found: [], more: true, total: $all.total, unindexed: [] } AND $ask($all.total) == $all;
};

-- test: index refusé au titulaire même : il passe par l'hôte
-- en tant que: jean
RETURN fn::mail_search_account_resolve({ account: fn::essai_id("jean"), leaves: [{ terms: [["aaaaaaaaaaaaaaaa"]] }], text_version: 2 }).error.code == "MAIL_PERMISSION_DENIED";

-- test: paramètres refusés : critère d'IMAP, feuille mal formée, curseur d'une autre vue, bornes
{
    LET $jean = fn::essai_id("jean");
    LET $code = |$extra: object| fn::mail_email_query(object::extend({ account: $jean }, $extra)).error.code;
    RETURN array::all([
        { criteria: [{ op: "uid", ranges: [{ min: 1, max: 2 }] }] }, { criteria: [{ op: "modseq", value: 1 }] }, { criteria: [] }, { criteria: [{ op: "mailbox", value: 1 }] },
        { criteria: [{ op: "mailbox_other", values: [] }] }, { criteria: [{ op: "thread_some" }] }, { criteria: [{ op: "thread_all", value: "a b" }] },
        { criteria: [{ op: "thread_all", value: "a", flag: "seen" }] }, { criteria: [{ op: "attachment", value: true }] }, { limit: 5001 }, { limit: 0 }, { messages: [] }, { inconnu: 1 }
    ], |$bad| $code($bad) == "MAIL_INVALID_PARAMETERS")
        AND $code({ after: string::concat(fn::essai_cle("marie"), "_1_x") }) == "MAIL_QUERY_CURSOR_INVALID"
        AND $code({ after: string::concat(fn::essai_cle("jean"), "_1_x"), mailbox: fn::essai_id("jean_inbox") }) == "MAIL_QUERY_CURSOR_INVALID"
        AND fn::mail_search_check([{ op: "mailbox", value: "x" }], "mailbox").details == { reason: "op", position: 0 };
};

-- test: isolement : dossier d'autrui vide, compte d'autrui refusé
-- en tant que: jean
RETURN fn::mail_email_query({ mailbox: fn::essai_id("marie_inbox") }).data.rows == [] AND fn::mail_email_query({ mailbox: "mail_mailbox:absent" }).data.rows == []
    AND fn::mail_email_query({ account: fn::essai_id("marie") }).error.code IN ["MAIL_ACCOUNT_NOT_FOUND", "MAIL_PERMISSION_DENIED"]
    AND fn::mail_email_query_changes({ account: fn::essai_id("autre"), since: 0 }).error.code IN ["MAIL_ACCOUNT_NOT_FOUND", "MAIL_PERMISSION_DENIED"]
    AND fn::mail_email_query_changes({ since: 0, mailbox: fn::essai_id("marie_inbox") }).error.code == "MAIL_QUERY_CHANGES_UNSUPPORTED";

-- test: administrateur et autre organisation : jamais les messages de jean
-- en tant que: admin
RETURN !fn::mail_email_query({ account: fn::essai_id("jean") }).ok AND !fn::mail_email_query_changes({ account: fn::essai_id("jean"), since: 0 }).ok;

-- test: une autre organisation ne voit que ses messages
-- en tant que: autre
RETURN !fn::mail_email_query({ account: fn::essai_id("jean") }).ok AND fn::essai_noms(fn::mail_email_query({}).data) == ["o1"]
    AND fn::mail_email_query({ mailbox: fn::essai_id("jean_inbox") }).data.rows == [];

-- test: changements depuis zéro : tout est ajouté, à son rang ; \Deleted ne compte pas dans les rangs
{
    LET $jean = fn::essai_id("jean");
    LET $noms = (SELECT VALUE noms FROM ONLY passe:ids);
    LET $rank = |$rows: array| $rows.map(|$a| [$noms[$a.id], $a.rank]);
    LET $all = fn::mail_email_query_changes({ account: $jean, since: 0 }).data;
    LET $box = fn::mail_email_query_changes({ account: $jean, since: 0, mailbox: fn::essai_id("jean_inbox") }).data;
    LET $order = fn::essai_noms(fn::mail_email_query({ account: $jean }).data);
    fn::essai_noter({ etat: $all.state });
    RETURN $rank($all.added) == array::map($order, |$n, $i| [$n, $i]) AND $all.total == 6
        AND $rank($box.added) == [["c1", 0], ["b1", 1], ["a2", 2], ["a1", 3]] AND $box.total == 4
        AND fn::mail_email_query_changes({ account: $jean, since: $all.state }).data == { removed: [], added: [], total: 6, state: $all.state };
};

-- test: drapeau sans effet, déplacement, \Deleted posé et retiré, effacement
{
    LET $jean = fn::essai_id("jean");
    LET $since = (SELECT VALUE etat FROM ONLY passe:ids);
    LET $noms = (SELECT VALUE noms FROM ONLY passe:ids);
    LET $names = |$ids: array| array::sort::asc($ids.map(|$id| $noms[$id]));
    LET $inbox = fn::essai_id("jean_inbox");
    fn::mail_message_flags_set({ messages: [fn::essai_id("a1")], add: ["$flagged"] });
    LET $flag = fn::mail_email_query_changes({ account: $jean, since: $since }).data;
    -- b1 part en archive : rien pour le compte, un départ pour INBOX, une arrivée en archive
    fn::mail_message_move({ messages: [fn::essai_id("b1")], target: fn::essai_id("jean_archive") });
    LET $moved = fn::mail_email_query_changes({ account: $jean, since: $since }).data;
    LET $from = fn::mail_email_query_changes({ account: $jean, since: $since, mailbox: $inbox }).data;
    LET $to = fn::mail_email_query_changes({ account: $jean, since: $since, mailbox: fn::essai_id("jean_archive") }).data;
    -- a2 : \Deleted posé puis retiré, il a pu être vu parti ; c1 effacé
    fn::mail_message_flags_set({ messages: [fn::essai_id("a2")], add: ["$deleted"] });
    LET $hidden = fn::mail_email_query_changes({ account: $jean, since: $since }).data;
    fn::mail_message_flags_set({ messages: [fn::essai_id("a2")], remove: ["$deleted"] });
    fn::mail_message_flags_set({ messages: [fn::essai_id("c1")], add: ["$deleted"] });
    LET $back = fn::mail_email_query_changes({ account: $jean, since: $since, mailbox: $inbox }).data;
    RETURN $flag.removed == [] AND $flag.added == [] AND $flag.state > $since
        AND $moved.removed == [] AND $moved.added == [] AND $moved.total == 6
        AND $names($from.removed) == ["b1"] AND $from.added == [] AND $from.total == 3
        AND $names($to.added.id) == ["b1"] AND $to.added.rank == [1]
        AND $names($hidden.removed) == ["a2"] AND $hidden.added == []
        AND $names($back.removed) == ["a2", "b1", "c1"] AND $names($back.added.id) == ["a2"] AND $back.added.rank == [0] AND $back.total == 2
        AND fn::mail_email_query_changes({ account: $jean, since: $since, mailbox: $inbox, max_changes: 3 }).error.code == "MAIL_QUERY_CHANGES_TOO_MANY"
        AND fn::mail_email_query_changes({ account: $jean, since: $since, mailbox: $inbox, max_changes: 4 }).ok
        AND fn::mail_email_query_changes({ account: $jean, since: 999999 }).error.code == "MAIL_CHANGES_UNAVAILABLE"
        AND fn::mail_email_query_changes({ account: $jean }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_query_ranks(type::record($jean), NONE, []) == [];
};
