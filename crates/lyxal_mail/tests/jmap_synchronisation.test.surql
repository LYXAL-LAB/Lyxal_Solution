-- lyxal-test: assertions
-- Synchronisation JMAP (sous-lot 12a) : états du compte, changements de messages, de fils et de
-- dossiers, pages et point de départ, compteurs de JMAP et règle de la corbeille, messages de
-- tout le compte par date, fiches des fils, purge, gardes, isolement. Le modèle aléatoire est en Rust
-- (tests/it/jmap_sync.rs).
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


-- préparation: lecture courte d'un appel, états, trois messages d'un même fil et un autre, dossier Projets
{
    DEFINE FUNCTION OVERWRITE fn::essai_etats($name: string) -> object { RETURN fn::mail_jmap_states({ account: fn::essai_id($name) }).data; };
    DEFINE FUNCTION OVERWRITE fn::essai_boite($name: string) -> object {
        RETURN (SELECT visible_total, unread, total_threads, unread_threads FROM ONLY type::record(fn::essai_id($name)));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_noter($values: object) { UPDATE passe:ids MERGE $values; };
    fn::essai_noter({ etats0: fn::essai_etats("jean"), modseq0: (SELECT VALUE modseq FROM ONLY type::record(fn::essai_id("jean"))) });
};

-- test: compte neuf : ses dossiers et son identité automatique seuls ont un état
RETURN (SELECT VALUE etats0 FROM ONLY passe:ids) == { mailbox: (SELECT VALUE modseq0 FROM ONLY passe:ids), email: 0, thread: 0, delivery: 0, identity: 1, submission: 0, vacation: 0, sieve: 0 };

-- préparation: m1 et m2 (réponse) dans INBOX, m3 (réponse, lu) dans Archive, m4 seul
{
    LET $jean = fn::essai_id("jean");
    LET $m1 = fn::essai_message($jean, fn::essai_id("jean_inbox"), { message_id: "m1@x.test", received_at: d"2026-01-01T10:00:00Z" }).data;
    LET $m2 = fn::essai_message($jean, fn::essai_id("jean_inbox"), { message_id: "m2@x.test", in_reply_to: ["m1@x.test"], references: ["m1@x.test"], received_at: d"2026-01-02T10:00:00Z" }).data;
    LET $m3 = fn::essai_message($jean, fn::essai_id("jean_archive"), { message_id: "m3@x.test", in_reply_to: ["m1@x.test"], references: ["m1@x.test"], seen: true, received_at: d"2026-01-03T10:00:00Z" }).data;
    LET $m4 = fn::essai_message($jean, fn::essai_id("jean_inbox"), { message_id: "m4@x.test", draft: true, received_at: d"2026-01-02T10:00:00Z" }).data;
    fn::essai_noter({ m1: <string> $m1.id, m2: <string> $m2.id, m3: <string> $m3.id, m4: <string> $m4.id, e1: $m1.email_id, e2: $m2.email_id, e3: $m3.email_id, e4: $m4.email_id, fil: $m1.thread, fil4: $m4.thread, etats1: fn::essai_etats("jean") });
};

-- test: messages créés : états avancés au dernier numéro ; compteurs sans brouillon ; un fil non lu l'est dans tous ses dossiers
{
    LET $modseq = (SELECT VALUE modseq FROM ONLY type::record(fn::essai_id("jean")));
    LET $p = (SELECT * FROM ONLY passe:ids);
    RETURN $p.etats1 == { mailbox: $modseq, email: $modseq, thread: $modseq, delivery: 0, identity: 1, submission: 0, vacation: 0, sieve: 0 }
        AND fn::essai_boite("jean_inbox") == { visible_total: 3, unread: 2, total_threads: 2, unread_threads: 1 }
        AND fn::essai_boite("jean_archive") == { visible_total: 1, unread: 0, total_threads: 1, unread_threads: 1 }
        AND (SELECT VALUE visible_modseq FROM ONLY type::record(fn::essai_id("m1"))) == $p.modseq0 + 1;
};

-- test: changements depuis zéro : tout est créé, au nom du titulaire comme sous la session système
-- en tant que: jean
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $emails = fn::mail_email_changes({ since: 0 }).data;
    LET $threads = fn::mail_thread_changes({ account: $p.jean, since: 0 }).data;
    LET $boxes = fn::mail_mailbox_changes({ since: 0 }).data;
    RETURN $emails == { created: [$p.e1, $p.e2, $p.e3, $p.e4], updated: [], destroyed: [], state: $p.etats1.email, base: $p.etats1.email, more: false }
        AND $threads == { created: [$p.fil, $p.fil4], updated: [], destroyed: [], state: $p.etats1.thread, base: $p.etats1.thread, more: false }
        AND array::len($boxes.created) == 6 AND $boxes.updated == [] AND !$boxes.counters_only
        AND fn::mail_jmap_states({}).data == $p.etats1
        AND fn::mail_email_changes({ since: $p.etats1.email }).data == { created: [], updated: [], destroyed: [], state: $p.etats1.email, base: $p.etats1.email, more: false };
};

-- test: contrôle du titulaire : compte, organisation, adresse principale et taille d'un message rendus, compte absent : celui de la session
-- en tant que: jean
RETURN fn::mail_account_scope({}).data == { account: type::record(fn::essai_id("jean")), tenant: auth_organization:alpha, name: "jean@alpha.test", max_message_bytes: 52428800, may_send: false, read_only: false, default_quota_bytes: NONE, sieve: { max_scripts: 32, max_script_bytes: 65536, max_redirects: 3 } }
    AND fn::mail_account_scope({ account: fn::essai_id("jean") }).ok
    AND fn::mail_account_scope({ account: "auth_identity:jean" }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_jmap_states({ compte: 1 }).error.code == "MAIL_INVALID_PARAMETERS";

-- test: relecture des notifications : colonnes des requêtes LIVE, mêmes numéros que ceux du titulaire, compte absent ou d'une autre organisation à sa place
{
    LET $jean = type::record(fn::essai_id("jean"));
    LET $states = fn::mail_jmap_states({ account: <string> $jean }).data;
    LET $quota = fn::mail_quota_get({ account: <string> $jean }).data;
    LET $read = fn::mail_change_states({ accounts: [$jean, mail_account:absent] });
    LET $row = $read.data.accounts[0];
    LET $objects = $read.data.objects[0];
    RETURN $read.ok AND array::len($read.data.accounts) == 1 AND object::keys($row) == ["id", "modseq", "quota_bytes", "states", "tenant", "used_bytes"]
        AND $read.data.limits == [{ tenant: $jean.tenant, quota_bytes: fn::mail_account_scope({ account: <string> $jean }).data.default_quota_bytes }]
        AND $row.id == $jean AND $row.used_bytes == $quota.used_bytes AND $row.modseq == $jean.modseq
        AND $row.states.{ mailbox, email, thread, delivery } == $states.{ mailbox, email, thread, delivery }
        AND ($quota.quota_bytes ?? 0) == ($row.quota_bytes ?? fn::mail_account_scope({ account: <string> $jean }).data.default_quota_bytes ?? 0)
        AND ($objects == NONE OR ($objects.id == fn::mail_object_state_key($jean) AND $objects.{ identity, submission, vacation, sieve } == $states.{ identity, submission, vacation, sieve }));
};

-- test: relecture des notifications : limites et formes des paramètres
RETURN fn::mail_change_states({ accounts: [] }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_change_states({}).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_change_states({ accounts: ["mail_account:jean"] }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_change_states({ accounts: [auth_identity:jean] }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_change_states({ accounts: array::range(0..501).map(|$n| type::record("mail_account", $n)) }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_change_states({ accounts: array::range(0..500).map(|$n| type::record("mail_account", $n)) }).data == { accounts: [], limits: [], objects: [] };

-- test: relecture des notifications refusée à une personne, titulaire et administrateur compris
-- en tant que: jean
RETURN fn::mail_change_states({ accounts: [type::record(fn::essai_id("jean"))] }).error.code == "MAIL_PERMISSION_DENIED";

-- test: relecture des notifications refusée à l'administrateur
-- en tant que: admin
RETURN fn::mail_change_states({ accounts: [type::record(fn::essai_id("jean"))] }).error.code == "MAIL_PERMISSION_DENIED";

-- test: dossiers lus : compteurs de JMAP, abonnement, état du compte
-- en tant que: jean
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $read = fn::mail_jmap_mailboxes({}).data;
    LET $inbox = array::find($read.mailboxes, |$b| $b.id = type::record($p.jean_inbox));
    RETURN $read.state == $p.etats1.mailbox AND array::len($read.mailboxes) == 6
        AND $inbox == { id: type::record($p.jean_inbox), name: "INBOX", parent: NONE, role: "inbox", sort_order: 0, visible_total: 3, unread: 2, total_threads: 2, unread_threads: 1, subscribed: true }
        AND fn::mail_jmap_mailboxes({ limit: 5 }).data == { mailboxes: [], total: 6, more: true, state: $read.state } AND [$read.total, $read.more] == [6, false]
        AND fn::mail_jmap_mailboxes({ limit: 0 }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_jmap_mailboxes({ account: "auth_identity:jean" }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: messages lus par email_id : ordre demandé, inconnus nommés, propriétés longues à la demande
-- en tant que: jean
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $short = fn::mail_email_get({ ids: [$p.e4, "inconnu", $p.e1] }).data;
    LET $full = fn::mail_email_get({ account: $p.jean, ids: [$p.e3], parts: ["envelope", "structure", "content"] }).data.emails[0];
    LET $all = fn::mail_email_get({}).data;
    RETURN $short.emails.email_id == [$p.e4, $p.e1] AND $short.missing == ["inconnu"] AND $short.state == $p.etats1.email AND !$short.more
        AND $short.emails[0].draft AND $short.emails[0].mailbox == type::record($p.jean_inbox) AND $short.emails[0].thread == $p.fil4
        AND $short.emails[0].envelope == NONE AND $short.emails[0].structure == NONE AND $short.emails[0].file == NONE
        AND $full.seen AND $full.envelope.subject == "Essai" AND $full.structure.type == "text/plain"
        AND $full.file.size == 100 AND type::is_record($full.file.object, "storage_object")
        AND array::sort::asc($all.emails.email_id) == array::sort::asc([$p.e1, $p.e2, $p.e3, $p.e4])
        AND fn::mail_email_get({ ids: [] }).data.emails == []
        AND fn::mail_email_get({ ids: ["a", "a"] }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_email_get({ ids: [1] }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_email_get({ ids: array::range(0..501).map(|$i| <string> $i) }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_email_get({ parts: ["body"] }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_emails_read(type::record($p.jean), [$p.e2], []).email_id == [$p.e2];
};

-- test: messages lus dans une taille : les premiers qui tiennent, les suivants nommés avec leur taille
-- en tant que: jean
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $asked = { ids: [$p.e3, "inconnu", $p.e1, $p.e4], parts: ["envelope", "structure"] };
    LET $none = fn::mail_email_get(object::extend($asked, { max_bytes: 0 })).data;
    LET $one = fn::mail_email_get(object::extend($asked, { max_bytes: $none.next_bytes })).data;
    LET $all = fn::mail_email_get(object::extend($asked, { max_bytes: $none.unread_bytes })).data;
    RETURN $none.emails == [] AND $none.missing == ["inconnu"] AND $none.unread == [$p.e3, $p.e1, $p.e4]
        AND $none.bytes == 0 AND $one.bytes == $none.next_bytes AND $all.bytes == $none.unread_bytes AND 0 < $none.next_bytes AND $none.next_bytes < $none.unread_bytes
        AND $one.emails.email_id == [$p.e3] AND $one.unread == [$p.e1, $p.e4] AND $one.unread_bytes == $none.unread_bytes - $none.next_bytes
        AND $all.emails.email_id == [$p.e3, $p.e1, $p.e4] AND $all.unread == [] AND $all.unread_bytes == 0 AND $all.next_bytes == 0
        AND fn::mail_email_get({ ids: [$p.e1], max_bytes: -1 }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: fils lus : messages par date de réception, tous dossiers ; inconnus nommés
-- en tant que: jean
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $read = fn::mail_thread_get({ threads: [$p.fil4, "inconnu", $p.fil] }).data;
    RETURN $read == { threads: [{ id: $p.fil4, emails: [$p.e4] }, { id: $p.fil, emails: [$p.e1, $p.e2, $p.e3] }], missing: ["inconnu"], more: false, total: 4, state: $p.etats1.thread }
        AND fn::mail_thread_get({ threads: [$p.fil4, $p.fil], max_emails: 4 }).data.total == 4
        AND array::len(fn::mail_thread_get({ threads: [$p.fil4, $p.fil], max_emails: 4 }).data.threads) == 2
        AND fn::mail_thread_get({ threads: [$p.fil4, "inconnu", $p.fil], max_emails: 3 }).data == { threads: [], missing: [], more: true, total: 4, state: $p.etats1.thread }
        AND fn::mail_thread_get({ max_emails: 0 }).error.code == "MAIL_INVALID_PARAMETERS"
        AND array::sort::asc(fn::mail_thread_get({ account: $p.jean }).data.threads.id) == array::sort::asc([$p.fil, $p.fil4])
        AND fn::mail_thread_get({ threads: "x" }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: messages de tout le compte par date : du plus récent au plus ancien, tous dossiers, pages par curseur ; à date égale, par email_id
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $jean = type::record($p.jean);
    LET $all = fn::mail_query_page($jean, NONE, NONE, 10, false).rows;
    LET $first = fn::mail_query_page($jean, NONE, NONE, 2, false);
    LET $rest = fn::mail_query_page($jean, NONE, $first.next, 10, false).rows;
    RETURN $all.email_id == array::concat([$p.e3], array::sort::asc([$p.e2, $p.e4]), [$p.e1])
        AND $all[0].uid == <string> record::id(type::record($p.m3)) AND $all[0].received_at == d"2026-01-03T10:00:00Z"
        AND array::concat($first.rows, $rest) == $all
        AND fn::mail_query_page(type::record($p.marie), NONE, NONE, 10, false).rows == [];
};

-- test: clés des lectures par date : même longueur et ordre inverse des dates, de l'an 0 à l'an 9999
{
    LET $jean = type::record(fn::essai_id("jean"));
    LET $inbox = type::record(fn::essai_id("jean_inbox"));
    LET $dates = [d"9999-12-31T23:59:59Z", d"2026-01-01T00:00:00Z", d"1969-12-31T00:00:00Z", d"0000-01-01T00:00:00Z"];
    RETURN array::all([
        $dates.map(|$d| fn::mail_account_date_key_text($jean, $d, "e")), $dates.map(|$d| fn::mail_message_date_key_text($inbox, $d, 7)),
        [4294967295, 4294967294, 10, 9, 1].map(|$uid| fn::mail_message_date_key_text($inbox, $dates[1], $uid))
    ], |$keys| array::sort::asc($keys) == $keys AND array::len(array::distinct($keys.map(|$k| string::len($k)))) == 1);
};

-- préparation: m1 déplacé dans Archive, m2 lu, m3 \Deleted, m4 effacé
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $moved = fn::mail_message_move({ messages: [$p.m1], target: $p.jean_archive }).data.moved[0].id;
    fn::essai_noter({ m1: <string> $moved, etats2: fn::essai_etats("jean") });
    fn::mail_message_flags_set({ messages: [$p.m2], add: ["$seen"] });
    fn::mail_message_flags_set({ messages: [$p.m3], add: ["$deleted"] });
    fn::mail_message_expunge({ mailbox: $p.jean_inbox, messages: [$p.m4] });
};

-- test: un déplacement garde le numéro de visibilité et l'état du fil ; ses compteurs suivent
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $thread = (SELECT modseq, create_modseq, boxes FROM ONLY fn::mail_thread_key(type::record($p.jean), $p.fil));
    RETURN (SELECT VALUE visible_modseq FROM ONLY type::record($p.m1)) == $p.modseq0 + 1
        AND fn::mail_email_changes({ account: $p.jean, since: $p.etats1.email }).data.updated == [$p.e1, $p.e2]
        AND $thread.create_modseq == $p.modseq0 + 1
        AND fn::essai_boite("jean_inbox") == { visible_total: 1, unread: 0, total_threads: 1, unread_threads: 1 }
        AND fn::essai_boite("jean_archive") == { visible_total: 1, unread: 1, total_threads: 1, unread_threads: 1 };
};

-- test: changements depuis un état : modifiés, détruits (\Deleted et effacé) ; le fil qui a perdu un message est modifié, celui qui n'en a plus est détruit
-- en tant que: jean
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $emails = fn::mail_email_changes({ since: $p.etats1.email }).data;
    LET $threads = fn::mail_thread_changes({ since: $p.etats1.thread }).data;
    RETURN $emails.{ created, updated, destroyed, more } == { created: [], updated: [$p.e1, $p.e2], destroyed: [$p.e3, $p.e4], more: false }
        AND $threads.{ created, updated, destroyed, more } == { created: [], updated: [$p.fil], destroyed: [$p.fil4], more: false }
        AND fn::mail_email_get({ ids: [$p.e3, $p.e4, $p.e1] }).data.{ missing, found: emails.email_id } == { missing: [$p.e3, $p.e4], found: [$p.e1] }
        AND fn::mail_thread_get({}).data.threads == [{ id: $p.fil, emails: [$p.e1, $p.e2] }]
        AND fn::mail_thread_get({ threads: [$p.fil4] }).data.missing == [$p.fil4]
        AND fn::mail_thread_changes({ since: $p.etats1.thread, limit: 1 }).data.{ updated, destroyed, more, base } == { updated: [$p.fil], destroyed: [], more: true, base: $p.etats1.thread };
};

-- test: dossiers : compteurs seuls, puis un abonnement qui est une propriété
-- en tant que: jean
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $counters = fn::mail_mailbox_changes({ since: $p.etats1.mailbox }).data;
    LET $start = fn::mail_jmap_states({}).data;
    fn::mail_subscription_set({ path: "Archive", subscribed: false });
    LET $end = fn::mail_jmap_states({}).data;
    LET $changes = fn::mail_mailbox_changes({ since: $start.mailbox }).data;
    RETURN $counters.counters_only AND $counters.created == [] AND array::len($counters.updated) == 2
        AND $changes.updated == [<string> record::id(type::record($p.jean_archive))] AND !$changes.counters_only
        AND $end.mailbox > $start.mailbox AND $end.email == $start.email
        AND fn::mail_subscription_set({ path: "Inexistant", subscribed: true }).ok AND fn::mail_jmap_states({}).data == $end;
};

-- préparation: \Deleted retiré de m3
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    fn::essai_noter({ etats3: fn::essai_etats("jean") });
    fn::mail_message_flags_set({ messages: [$p.m3], remove: ["$deleted"] });
};

-- test: \Deleted retiré : le message réapparaît comme créé, dans les lectures par date aussi
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $changes = fn::mail_email_changes({ account: $p.jean, since: $p.etats3.email }).data;
    RETURN $changes.created == [$p.e3] AND $changes.updated == [] AND $changes.destroyed == []
        AND fn::mail_thread_changes({ account: $p.jean, since: $p.etats3.thread }).data.updated == [$p.fil]
        AND fn::mail_query_page(type::record($p.jean), NONE, NONE, 10, false).rows.email_id == [$p.e3, $p.e2, $p.e1];
};

-- test: pages : un message créé avant la coupure puis modifié reste « créé » grâce à base ; sans base, il serait « modifié »
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $start = fn::essai_etats("jean").email;
    LET $a = fn::essai_message($p.jean, $p.jean_sent, {}).data;
    LET $b = fn::essai_message($p.jean, $p.jean_sent, {}).data;
    fn::mail_message_flags_set({ messages: [<string> $a.id], add: ["$flagged"] });
    LET $one = fn::mail_email_changes({ account: $p.jean, since: $start, limit: 1 }).data;
    LET $two = fn::mail_email_changes({ account: $p.jean, since: $one.state, base: $one.base, limit: 1 }).data;
    RETURN $one.created == [$b.email_id] AND $one.more AND $one.base == $start
        AND $two.created == [$a.email_id] AND !$two.more AND $two.base == $two.state
        AND fn::mail_email_changes({ account: $p.jean, since: $one.state, limit: 1 }).data.updated == [$a.email_id];
};

-- test: un seul numéro porte plus de changements que la limite, ou état inconnu : MAIL_CHANGES_UNAVAILABLE, jamais une page fausse
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $since = fn::essai_etats("jean").email;
    fn::mail_message_flags_set({ messages: [$p.m1, $p.m2, $p.m3], add: ["lot"] });
    LET $refused = fn::mail_email_changes({ account: $p.jean, since: $since, limit: 2 });
    LET $unknown = [fn::mail_email_changes({ account: $p.jean, since: 100000 }), fn::mail_thread_changes({ account: $p.jean, since: 100000 }), fn::mail_mailbox_changes({ account: $p.jean, since: 100000 })];
    RETURN $refused.error.{ code, details } == { code: "MAIL_CHANGES_UNAVAILABLE", details: { reason: "limit", limit: 2 } }
        AND $unknown.all(|$r| $r.error.code == "MAIL_CHANGES_UNAVAILABLE" AND $r.error.details.reason == "unknown_state")
        AND array::len(fn::mail_email_changes({ account: $p.jean, since: $since, limit: 3 }).data.updated) == 3;
};

-- test: paramètres refusés : état absent ou négatif, base après since, limite hors bornes, champ inconnu
-- en tant que: jean
RETURN [{}, { since: -1 }, { since: 1, base: 2 }, { since: 1, limit: 0 }, { since: 1, limit: 5001 }, { since: 1, mailbox: "x" }].all(|$q|
    fn::mail_email_changes($q).error.code == "MAIL_INVALID_PARAMETERS" AND fn::mail_thread_changes($q).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_mailbox_changes($q).error.code == "MAIL_INVALID_PARAMETERS");

-- test: page interne : coupée entre deux numéros, avant le dernier d'une lecture incomplète ; vide mais avancée ; rien si le premier dépasse
{
    LET $entries = [{ id: "a", modseq: 3, kind: "created" }, { id: "b", modseq: 4, kind: "updated" }, { id: "c", modseq: 4, kind: "destroyed" }, { id: "d", modseq: 9, kind: "updated" }];
    LET $opened = { since: 2, base: 1, limit: 3, top: 9, bounds: [] };
    RETURN fn::mail_changes_page($entries, $opened) == { created: ["a"], updated: ["b"], destroyed: ["c"], state: 8, base: 1, more: true }
        AND fn::mail_changes_page($entries, object::extend($opened, { limit: 2 })) == { created: ["a"], updated: [], destroyed: [], state: 3, base: 1, more: true }
        AND fn::mail_changes_page($entries, object::extend($opened, { limit: 9 })).{ state, base, more } == { state: 9, base: 9, more: false }
        AND fn::mail_changes_page($entries, object::extend($opened, { limit: 9, bounds: [NONE, 4] })).{ created, updated, state, more } == { created: ["a"], updated: [], state: 3, more: true }
        AND fn::mail_changes_page([], object::extend($opened, { bounds: [6] })).{ state, more } == { state: 5, more: true }
        AND fn::mail_changes_page([], object::extend($opened, { bounds: [3] })) == NONE
        AND fn::mail_changes_page(array::slice($entries, 1, 3), object::extend($opened, { limit: 1 })) == NONE;
};

-- test: corbeille : un message non lu qui n'est que là ne rend le fil non lu nulle part ailleurs ; et l'inverse
{
    LET $a = type::record("mail_mailbox:a");
    LET $b = type::record("mail_mailbox:b");
    LET $t = type::record("mail_mailbox:t");
    LET $box = |$m, $u| { mailbox: $m, total: 1, unread: $u };
    RETURN fn::mail_thread_unread([$box($a, 0), $box($b, 1)], $t) == [$a, $b]
        AND fn::mail_thread_unread([$box($a, 0), $box($t, 1)], $t) == [$t]
        AND fn::mail_thread_unread([$box($a, 1), $box($t, 0)], $t) == [$a]
        AND fn::mail_thread_unread([$box($a, 0), $box($t, 1)], NONE) == [$a, $t]
        AND fn::mail_thread_unread([], NONE) == [];
};

-- test: rôle trash donné ou retiré : les fils partagés y sont recomptés, les dossiers changés le disent
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    -- m1 (non lu) dans la corbeille ; m2 (lu) dans INBOX ; m3 (lu) dans Archive
    fn::mail_message_move({ messages: [$p.m1], target: $p.jean_trash });
    LET $in_trash = [fn::essai_boite("jean_inbox").unread_threads, fn::essai_boite("jean_archive").unread_threads, fn::essai_boite("jean_trash").unread_threads];
    LET $since = fn::essai_etats("jean").mailbox;
    fn::mail_mailbox_update({ mailbox: $p.jean_trash, clear: ["role"] });
    LET $plain = [fn::essai_boite("jean_inbox").unread_threads, fn::essai_boite("jean_archive").unread_threads, fn::essai_boite("jean_trash").unread_threads];
    LET $changed = fn::mail_mailbox_changes({ account: $p.jean, since: $since }).data.updated;
    fn::mail_mailbox_update({ mailbox: $p.jean_trash, role: "trash" });
    LET $back = [fn::essai_boite("jean_inbox").unread_threads, fn::essai_boite("jean_archive").unread_threads, fn::essai_boite("jean_trash").unread_threads];
    RETURN $in_trash == [0, 0, 1] AND $plain == [1, 1, 1] AND $back == $in_trash AND array::len($changed) == 3;
};

-- test: purge des effacements : la fiche d'un fil vide part avec eux ; un état plus ancien n'est plus calculable, pour aucun des trois types
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $rows = (SELECT * FROM mail_tombstone);
    DELETE mail_tombstone;
    FOR $row IN $rows { CREATE mail_tombstone CONTENT object::extend($row, { created_at: time::now() - 400d }); };
    LET $start = record::exists(fn::mail_thread_key(type::record($p.jean), $p.fil4));
    LET $purged = fn::mail_tombstone_purge({}).data.purged;
    LET $states = fn::essai_etats("jean");
    RETURN $start AND $purged == array::len($rows) AND !record::exists(fn::mail_thread_key(type::record($p.jean), $p.fil4))
        AND record::exists(fn::mail_thread_key(type::record($p.jean), $p.fil))
        AND fn::mail_email_changes({ account: $p.jean, since: 1 }).error.code == "MAIL_CHANGES_TOO_OLD"
        AND fn::mail_thread_changes({ account: $p.jean, since: 1 }).error.code == "MAIL_CHANGES_TOO_OLD"
        AND fn::mail_mailbox_changes({ account: $p.jean, since: 1 }).error.code == "MAIL_CHANGES_TOO_OLD"
        AND fn::mail_email_changes({ account: $p.jean, since: $states.email }).ok AND fn::mail_thread_changes({ account: $p.jean, since: $states.thread }).ok;
};

-- test: un dépôt n'avance pas l'état delivery ; mots-clés de 255 caractères acceptés, 256 refusés
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $longest = fn::mail_message_flags_set({ messages: [$p.m2], add: [string::repeat("k", 255)] });
    LET $longer = fn::mail_message_flags_set({ messages: [$p.m2], add: [string::repeat("k", 256)] });
    RETURN fn::essai_etats("jean").delivery == 0
        AND $longest.ok AND $longer.error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: internes : ouverture d'un appel /changes, compte contrôlé
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $states = fn::essai_etats("jean");
    RETURN fn::mail_changes_open({ account: $p.jean, since: $states.email }, "email") == {
            account: type::record($p.jean), since: $states.email, base: $states.email, limit: 500, top: $states.email, bounds: [], language: "fr"
        }
        AND fn::mail_changes_open({ account: "mail_account:absent", since: 0 }, "email").error.error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_changes_account(type::record($p.jean)).account.states == object::remove($states, ["identity", "submission", "vacation", "sieve"])
        AND fn::mail_changes_account(NONE) == { code: "MAIL_ACCOUNT_NOT_FOUND" };
};

-- test: internes : effet d'un message sur son fil, puis effet inverse ; corbeille reprise sans fil partagé
{
    LET $p = (SELECT * FROM ONLY passe:ids);
    LET $message = { tenant: auth_organization:alpha, account: type::record($p.jean), owner: auth_identity:jean, mailbox: type::record($p.jean_sent), thread: "essai", visible_modseq: 100000 };
    LET $in = fn::mail_thread_shift($message, 1, 1, 100000);
    LET $read = fn::mail_thread_shift($message, 0, -1, 100001);
    LET $row = (SELECT modseq, create_modseq, boxes FROM ONLY fn::mail_thread_key($message.account, "essai"));
    LET $out = fn::mail_thread_shift($message, -1, 0, 100002);
    LET $empty = (SELECT modseq, modseq_before, boxes FROM ONLY fn::mail_thread_key($message.account, "essai"));
    DELETE fn::mail_thread_key($message.account, "essai");
    RETURN $in == { threads: 1, unread: 1, others: [] } AND $read == { threads: 0, unread: -1, others: [] }
        AND $row == { modseq: 100000, create_modseq: 100000, boxes: [{ mailbox: $message.mailbox, total: 1, unread: 0 }] }
        AND $out == { threads: -1, unread: 0, others: [] } AND $empty == { modseq: 100002, modseq_before: 100000, boxes: [] }
        AND fn::mail_threads_trash_apply({ id: $message.mailbox, account: $message.account, modseq: 1 }, true) == NONE
        AND fn::mail_message_apply({ account: type::record("mail_account:absent"), mailbox: $message.mailbox, received_at: time::now(), uid: 1, email_id: "x" }, NONE) == NONE;
};

-- test: une autre personne de l'organisation ne voit pas le compte ; ses propres lectures ne rendent rien de lui
-- en tant que: marie
{
    LET $target = { account: fn::essai_id("jean") };
    LET $asked = object::extend($target, { since: 0 });
    LET $reads = [fn::mail_jmap_mailboxes($target), fn::mail_email_get($target), fn::mail_thread_get($target)];
    RETURN array::all($reads, |$r| $r.error.code == "MAIL_ACCOUNT_NOT_FOUND")
        AND fn::mail_account_scope($target).error.code == "MAIL_ACCOUNT_NOT_FOUND" AND fn::mail_jmap_states($target).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_email_changes($asked).error.code == "MAIL_ACCOUNT_NOT_FOUND" AND fn::mail_thread_changes($asked).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_mailbox_changes($asked).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_email_changes({ since: 0 }).data.created == [] AND fn::mail_thread_changes({ since: 0 }).data.created == []
        AND fn::mail_email_get({ ids: [fn::essai_id("e1")] }).data.missing == [fn::essai_id("e1")]
        AND fn::mail_thread_get({ threads: [fn::essai_id("fil")] }).data.missing == [fn::essai_id("fil")]
        AND fn::mail_email_get({ account: fn::essai_id("marie"), ids: [fn::essai_id("e1")] }).data.emails == []
        AND array::len(SELECT * FROM mail_thread) == 0
        AND fn::mail_query_page(type::record(fn::essai_id("jean")), NONE, NONE, 10, false).rows == [];
};

-- test: une autre organisation ne voit pas le compte
-- en tant que: autre
{
    LET $target = { account: fn::essai_id("jean") };
    LET $asked = object::extend($target, { since: 0 });
    LET $reads = [fn::mail_jmap_mailboxes($target), fn::mail_email_get($target), fn::mail_thread_get($target)];
    RETURN array::all($reads, |$r| $r.error.code == "MAIL_ACCOUNT_NOT_FOUND")
        AND fn::mail_account_scope($target).error.code == "MAIL_ACCOUNT_NOT_FOUND" AND fn::mail_jmap_states($target).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_email_changes($asked).error.code == "MAIL_ACCOUNT_NOT_FOUND" AND fn::mail_thread_changes($asked).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_mailbox_changes($asked).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND array::len(SELECT * FROM mail_thread) == 0 AND fn::mail_query_page(type::record(fn::essai_id("jean")), NONE, NONE, 10, false).rows == [];
};

-- test: l'administrateur voit le compte, jamais son contenu (décision M11)
-- en tant que: admin
{
    LET $target = { account: fn::essai_id("jean") };
    LET $asked = object::extend($target, { since: 0 });
    LET $reads = [fn::mail_jmap_mailboxes($target), fn::mail_email_get($target), fn::mail_thread_get($target)];
    RETURN array::all($reads, |$r| $r.error.code == "MAIL_PERMISSION_DENIED")
        AND fn::mail_account_scope($target).error.code == "MAIL_PERMISSION_DENIED" AND fn::mail_jmap_states($target).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_email_changes($asked).error.code == "MAIL_PERMISSION_DENIED" AND fn::mail_thread_changes($asked).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_mailbox_changes($asked).error.code == "MAIL_PERMISSION_DENIED"
        AND array::len(SELECT * FROM mail_thread) == 0 AND fn::mail_query_page(type::record(fn::essai_id("jean")), NONE, NONE, 10, false).rows == [];
};

-- test: un membre sans la permission du courrier n'a rien
-- en tant que: membre
RETURN fn::mail_account_scope({}).error.code == "MAIL_ACCOUNT_NOT_FOUND" AND !fn::mail_jmap_states({ account: fn::essai_id("jean") }).ok
    AND !fn::mail_email_changes({ account: fn::essai_id("jean"), since: 0 }).ok;

-- test: les fiches des fils ne s'écrivent pas, même par le titulaire
-- en tant que: jean
{
    LET $row = (SELECT * FROM mail_thread LIMIT 1)[0];
    RETURN $row IS NOT NONE AND array::len(UPDATE $row.id SET modseq = 1) == 0 AND array::len(DELETE $row.id RETURN BEFORE) == 0
        AND array::len(CREATE mail_thread:faux CONTENT { tenant: $row.tenant, account: $row.account, owner: $row.owner, thread: "x", boxes: [], modseq: 1, create_modseq: 1 }) == 0;
};

-- test: garde : le titulaire ne choisit pas le numéro de visibilité d'un message
-- en tant que: jean
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
UPDATE type::record(fn::essai_id("m2")) SET flagged = true, modseq = 100000, visible_modseq = 99999;

-- test: garde : ni les compteurs d'un dossier créé directement
-- en tant que: jean
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
CREATE mail_mailbox CONTENT { tenant: auth_organization:alpha, account: type::record(fn::essai_id("jean")), owner: auth_identity:jean, name: "Faux", path: "Faux", uid_validity: 100000, modseq: 100000, highest_modseq: 100000, unread: 3 };
