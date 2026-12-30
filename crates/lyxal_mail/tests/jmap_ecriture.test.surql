-- lyxal-test: assertions
-- Écriture JMAP (sous-lot 12e) : ifInState, états d'avant et d'après, création, modification et
-- effacement de messages, dossiers, tout ou rien, échange de noms, isolement.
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

-- préparation: messages de jean et marie, dossiers de jean
{
    LET $jean = fn::essai_id("jean");
    LET $inbox = fn::essai_id("jean_inbox");
    DEFINE FUNCTION OVERWRITE fn::essai_etat($name: string, $type: string) -> int { RETURN fn::mail_jmap_states({ account: fn::essai_id($name) }).data[$type]; };
    DEFINE FUNCTION OVERWRITE fn::essai_fiche($email: string) -> any { RETURN (SELECT * FROM ONLY mail_message WHERE email_id = $email LIMIT 1); };
    DEFINE FUNCTION OVERWRITE fn::essai_dossier($name: string) -> any { RETURN (SELECT * FROM ONLY mail_mailbox WHERE account = type::record(fn::essai_id("jean")) AND name = $name LIMIT 1); };
    DEFINE FUNCTION OVERWRITE fn::essai_creer($params: object) -> object { RETURN fn::mail_jmap_mailbox_create(object::extend({ account: fn::essai_id("jean") }, $params)); };
    DEFINE FUNCTION OVERWRITE fn::essai_modifier($updates: array) -> object { RETURN fn::mail_jmap_mailbox_update({ account: fn::essai_id("jean"), updates: $updates }); };
    FOR $i IN 1..=5 { fn::essai_message($jean, $inbox, { message_id: string::concat("j", <string> $i, "@x.test"), size: 100 }); };
    fn::essai_message($jean, $inbox, { message_id: "d1@x.test", deleted: true });
    fn::essai_message(fn::essai_id("marie"), fn::essai_id("marie_inbox"), { message_id: "m1@x.test" });
    fn::essai_message(fn::essai_id("autre"), fn::essai_id("autre_inbox"), { message_id: "o1@x.test" });
    DEFINE FUNCTION OVERWRITE fn::essai_email($name: string) -> string { RETURN (SELECT VALUE email_id FROM ONLY mail_message WHERE message_id = string::concat($name, "@x.test") LIMIT 1); };
};

-- test: création : état d'avant comparé, message inscrit, états rendus ; état dépassé : rien
{
    LET $jean = fn::essai_id("jean");
    LET $state = fn::essai_etat("jean", "email");
    LET $message = |$content: string, $box: string| { content: $content, mailbox: $box, received_at: time::now(), draft: true, envelope: { subject: "Brouillon" }, structure: { type: "text/plain", size: 50 } };
    LET $content = fn::essai_contenu($jean, 50);
    LET $late = fn::mail_email_create({ account: $jean, if_state: $state - 1, message: $message($content, fn::essai_id("jean_archive")) }).error.code;
    LET $foreign = array::map(["marie_inbox", "autre_inbox"], |$box| fn::mail_email_create({ account: $jean, message: $message($content, fn::essai_id($box)) }).error.code);
    LET $unknown = fn::mail_email_create({ account: $jean, message: $message($content, "mail_mailbox:absent") }).error.code;
    LET $same = fn::essai_etat("jean", "email");
    LET $made = fn::mail_email_create({ account: $jean, if_state: $state, message: $message($content, fn::essai_id("jean_archive")) }).data;
    LET $row = fn::essai_fiche($made.email_id);
    RETURN $late == "MAIL_STATE_MISMATCH" AND $foreign == ["MAIL_MAILBOX_NOT_FOUND", "MAIL_MAILBOX_NOT_FOUND"] AND $unknown == "MAIL_MAILBOX_NOT_FOUND" AND $same == $state
        AND $made.old_state == $state AND $made.new_state > $state AND $made.new_state == fn::essai_etat("jean", "email")
        AND $made.size == 50 AND $made.thread == $row.thread AND $row.draft AND $row.mailbox == type::record(fn::essai_id("jean_archive"))
        AND fn::essai_coherent($jean);
};

-- test: modification : dossier et mots-clés ensemble, identifiant JMAP gardé ; inconnus et \Deleted à part
{
    LET $jean = fn::essai_id("jean");
    LET $state = fn::essai_etat("jean", "email");
    LET $emails = ["j1", "j2"].map(|$n| fn::essai_email($n));
    LET $others = ["d1", "m1", "o1"].map(|$n| fn::essai_email($n)) + ["absent"];
    LET $done = fn::mail_email_update({ account: $jean, if_state: $state, emails: $emails + $others, mailbox: fn::essai_id("jean_archive"), add: ["$seen", "Projet"], remove: ["$flagged"] }).data;
    LET $rows = $emails.map(|$e| fn::essai_fiche($e));
    RETURN $done.updated == $emails AND array::sort::asc($done.missing) == array::sort::asc($others)
        AND $done.old_state == $state AND $done.new_state == fn::essai_etat("jean", "email") AND $done.new_state > $state
        AND $rows.all(|$m| $m.mailbox == type::record(fn::essai_id("jean_archive")) AND $m.seen AND $m.keywords == ["projet"])
        AND !fn::essai_fiche(fn::essai_email("m1")).seen AND fn::essai_coherent($jean) AND fn::essai_coherent(fn::essai_id("marie"));
};

-- test: remplacement des mots-clés ; rien à changer : l'état ne bouge pas
{
    LET $jean = fn::essai_id("jean");
    LET $email = fn::essai_email("j1");
    fn::mail_email_update({ account: $jean, emails: [$email], replace: ["$flagged"] });
    LET $row = fn::essai_fiche($email);
    LET $state = fn::essai_etat("jean", "email");
    LET $again = fn::mail_email_update({ account: $jean, emails: [$email], mailbox: fn::essai_id("jean_archive"), replace: ["$flagged"] }).data;
    LET $none = fn::mail_email_update({ account: $jean, emails: ["absent"], add: ["$seen"] }).data;
    RETURN $row.flagged AND !$row.seen AND $row.keywords == [] AND $again.updated == [$email] AND $again.old_state == $state AND $again.new_state == $state
        AND $none == { updated: [], missing: ["absent"], old_state: $state, new_state: $state };
};

-- test: messages visibles du compte seulement
{
    LET $jean = type::record(fn::essai_id("jean"));
    LET $email = fn::essai_email("j1");
    RETURN fn::mail_jmap_messages($jean, [fn::essai_email("m1"), "absent", $email, fn::essai_email("d1")]).email_id == [$email];
};

-- test: données d'une réponse ; ouverture d'une écriture
{
    LET $jean = type::record(fn::essai_id("jean"));
    LET $state = fn::essai_etat("jean", "mailbox");
    RETURN fn::mail_jmap_result(fn::result_ok(3)) == 3
        AND fn::mail_jmap_write_open($jean, $state, "mailbox") == { code: NONE, state: $state }
        AND fn::mail_jmap_write_open($jean, $state + 1, "mailbox").code == "MAIL_STATE_MISMATCH"
        AND fn::mail_jmap_write_open(mail_account:absent, NONE, "email").code == "MAIL_ACCOUNT_NOT_FOUND";
};

-- test: refus après le déplacement : tout est annulé
-- attendu-erreur: MAIL_KEYWORD_LIMIT
fn::mail_email_update({ account: fn::essai_id("jean"), emails: [fn::essai_email("j3")], mailbox: fn::essai_id("jean_archive"), add: array::map(<array> (0..150), |$i| string::concat("mot", <string> $i)) });

-- test: … le message est resté à sa place
RETURN fn::essai_fiche(fn::essai_email("j3")).mailbox == type::record(fn::essai_id("jean_inbox"));

-- test: dossier d'un autre compte : refus, rien ne bouge
-- attendu-erreur: MAIL_MAILBOX_NOT_FOUND
fn::mail_email_update({ account: fn::essai_id("jean"), emails: [fn::essai_email("j3")], mailbox: fn::essai_id("marie_inbox") });

-- test: effacement dans plusieurs dossiers ; ceux des autres sont inconnus et restent
{
    LET $jean = fn::essai_id("jean");
    LET $state = fn::essai_etat("jean", "email");
    LET $mine = [fn::essai_email("j1"), fn::essai_email("j4")];
    LET $others = [fn::essai_email("m1"), fn::essai_email("o1")];
    LET $late = fn::mail_email_destroy({ account: $jean, if_state: $state + 1, emails: $mine }).error.code;
    LET $done = fn::mail_email_destroy({ account: $jean, if_state: $state, emails: $mine + $others }).data;
    RETURN $late == "MAIL_STATE_MISMATCH" AND $done.destroyed == $mine AND array::sort::asc($done.missing) == array::sort::asc($others)
        AND $done.old_state == $state AND $done.new_state == fn::essai_etat("jean", "email") AND $done.new_state > $state
        AND $mine.all(|$e| fn::essai_fiche($e) == NONE) AND $others.all(|$e| fn::essai_fiche($e) != NONE) AND fn::essai_coherent($jean);
};

-- test: dossier créé avec son rang et sans abonnement ; parent d'un autre compte ; état dépassé
{
    LET $state = fn::essai_etat("jean", "mailbox");
    LET $made = fn::essai_creer({ if_state: $state, name: "Chantiers", sort_order: 7, subscribed: false }).data;
    LET $box = fn::essai_dossier("Chantiers");
    LET $child = fn::essai_creer({ name: "Nord", parent: <string> $box.id });
    LET $north = fn::essai_dossier("Nord");
    LET $listed = fn::mail_jmap_mailboxes({ account: fn::essai_id("jean") }).data.mailboxes;
    LET $subscribed = |$id| array::find($listed, |$b| $b.id = $id).subscribed;
    RETURN $made.mailbox == $box.id AND $made.old_state == $state AND $made.new_state > $state AND $box.sort_order == 7 AND $box.parent == NONE
        AND !$subscribed($box.id) AND $child.ok AND $north.parent == $box.id AND $subscribed($north.id) AND $child.data.new_state == fn::essai_etat("jean", "mailbox")
        AND fn::essai_creer({ if_state: $state, name: "Tard" }).error.code == "MAIL_STATE_MISMATCH"
        AND fn::essai_creer({ name: "Ailleurs", parent: fn::essai_id("marie_inbox") }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::essai_creer({ name: "Chantiers" }).error.code == "MAIL_MAILBOX_EXISTS"
        AND fn::essai_creer({ name: "a/b" }).error.details.fields.name != NONE
        AND fn::essai_creer({ name: "Autre", role: "trash" }).error.code == "MAIL_MAILBOX_ROLE_TAKEN";
};

-- test: dossier modifié en une fois : nom, place, rang, abonnement ; un refus seul garde ses détails
{
    LET $north = <string> fn::essai_dossier("Nord").id;
    LET $top = <string> fn::essai_dossier("Chantiers").id;
    LET $cycle = fn::essai_modifier([{ mailbox: $top, parent: $north }]).error;
    LET $done = fn::essai_modifier([{ mailbox: $north, name: "Sud", clear: ["parent"], sort_order: 3, subscribed: false }]).data;
    LET $south = fn::essai_dossier("Sud");
    LET $subscribed = array::find(fn::mail_jmap_mailboxes({ account: fn::essai_id("jean") }).data.mailboxes, |$b| $b.id = $south.id).subscribed;
    RETURN $cycle.code == "MAIL_INVALID_PARAMETERS" AND $cycle.details.fields.parent == ["cycle"]
        AND $done.mailboxes == [$south.id] AND $south.{ parent, path, sort_order } == { parent: NONE, path: "Sud", sort_order: 3 } AND !$subscribed
        AND $done.new_state == fn::essai_etat("jean", "mailbox");
};

-- test: dossiers à rôle et dossiers d'autrui
{
    LET $archive = fn::essai_id("jean_archive");
    LET $protected = |$change: object| fn::essai_modifier([object::extend({ mailbox: $archive }, $change)]).error.code;
    LET $order = fn::essai_modifier([{ mailbox: $archive, sort_order: 4, name: (SELECT VALUE name FROM ONLY type::record($archive)) }]);
    RETURN $protected({ name: "Autre" }) == "MAIL_MAILBOX_PROTECTED" AND $protected({ parent: <string> fn::essai_dossier("Sud").id }) == "MAIL_MAILBOX_PROTECTED"
        AND $order.ok AND (SELECT VALUE sort_order FROM ONLY type::record($archive)) == 4
        AND fn::essai_modifier([{ mailbox: fn::essai_id("marie_inbox"), sort_order: 1 }]).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::essai_modifier([{ mailbox: "mail_mailbox:absent", sort_order: 1 }]).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::essai_modifier([{ mailbox: $archive, inconnu: 1 }]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_modifier([{ mailbox: $archive, role: "inbox" }]).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: deux dossiers échangent leurs noms, et un rôle passe de l'un à l'autre ; messages, sous-dossiers et abonnements suivent
{
    LET $a = fn::essai_dossier("Chantiers");
    LET $b = fn::essai_dossier("Sud");
    fn::essai_creer({ name: "Fils", parent: <string> $a.id });
    fn::essai_modifier([{ mailbox: <string> $a.id, subscribed: true }]);
    LET $done = fn::essai_modifier([{ mailbox: <string> $a.id, name: "Sud" }, { mailbox: <string> $b.id, name: "Chantiers" }]);
    LET $child = fn::essai_dossier("Fils");
    LET $archive = type::record(fn::essai_id("jean_archive"));
    LET $total = (SELECT VALUE total FROM ONLY $archive);
    LET $role = fn::essai_modifier([{ mailbox: <string> $archive, clear: ["role"] }, { mailbox: <string> $a.id, role: "archive" }]);
    LET $paths = (SELECT VALUE path FROM mail_subscription WHERE account = $a.account);
    RETURN $done.ok AND fn::essai_dossier("Sud").id == $a.id AND fn::essai_dossier("Chantiers").id == $b.id AND $child.path == "Sud/Fils" AND $child.parent == $a.id
        AND $role.ok AND (SELECT VALUE role FROM ONLY $a.id) == "archive" AND (SELECT VALUE role FROM ONLY $archive) == NONE AND (SELECT VALUE total FROM ONLY $archive) == $total
        AND "Sud" IN $paths AND "Sud/Fils" IN $paths AND !("Chantiers" IN $paths) AND !$paths.any(|$p| string::len($p) = 36);
};

-- test: à plusieurs, un refus annule tout
-- attendu-erreur: MAIL_MAILBOX_EXISTS
fn::essai_modifier([{ mailbox: <string> fn::essai_dossier("Chantiers").id, name: "Trash" }, { mailbox: <string> fn::essai_dossier("Fils").id, name: "Fille" }]);

-- test: … les deux dossiers ont gardé leur nom
RETURN fn::essai_dossier("Fils") != NONE AND fn::essai_dossier("Chantiers") != NONE;

-- test: suppression : rôle, sous-dossier, messages, puis dossier vidé et supprimé
{
    LET $jean = fn::essai_id("jean");
    LET $refusal = |$box, $remove| fn::mail_jmap_mailbox_destroy({ account: $jean, mailbox: <string> $box, remove_messages: $remove }).error.code;
    LET $south = fn::essai_dossier("Sud").id;
    LET $child = fn::essai_dossier("Fils").id;
    LET $role = $refusal($south, true);
    fn::essai_modifier([{ mailbox: <string> $south, clear: ["role"] }]);
    LET $above = $refusal($south, true);
    fn::essai_message($jean, <string> $child, { message_id: "f1@x.test" });
    LET $full = $refusal($child, false);
    LET $state = fn::essai_etat("jean", "mailbox");
    LET $late = fn::mail_jmap_mailbox_destroy({ account: $jean, if_state: $state - 1, mailbox: <string> $child, remove_messages: true }).error.code;
    LET $done = fn::mail_jmap_mailbox_destroy({ account: $jean, mailbox: <string> $child, remove_messages: true }).data;
    RETURN $role == "MAIL_MAILBOX_PROTECTED" AND $above == "MAIL_MAILBOX_HAS_CHILDREN" AND $full == "MAIL_MAILBOX_NOT_EMPTY" AND $late == "MAIL_STATE_MISMATCH"
        AND $done == { destroyed: true, old_state: $state, new_state: fn::essai_etat("jean", "mailbox") } AND $done.new_state > $state
        AND fn::essai_dossier("Fils") == NONE AND fn::essai_coherent($jean)
        AND fn::mail_jmap_mailbox_destroy({ account: $jean, mailbox: fn::essai_id("marie_inbox"), remove_messages: true }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND $refusal("mail_mailbox:absent", true) == "MAIL_MAILBOX_NOT_FOUND";
};

-- test: un dossier qui n'a que des messages \Deleted est vide pour JMAP
{
    LET $jean = fn::essai_id("jean");
    LET $box = fn::essai_creer({ name: "Presque vide" }).data.mailbox;
    fn::essai_message($jean, <string> $box, { message_id: "vide@x.test", deleted: true });
    RETURN fn::mail_jmap_mailbox_destroy({ account: $jean, mailbox: <string> $box }).data.destroyed AND fn::essai_coherent($jean);
};

-- test: plus de 500 messages : vidé par étapes, puis supprimé
{
    LET $jean = fn::essai_id("jean");
    LET $box = <string> fn::essai_creer({ name: "Gros" }).data.mailbox;
    LET $first = fn::essai_message($jean, $box, { message_id: "gros@x.test", size: 1 }).data.id;
    FOR $i IN 0..9 { fn::mail_message_copy({ messages: (SELECT VALUE <string> id FROM mail_message WHERE mailbox = type::record($box)), target: $box }); };
    LET $steps = array::map([1, 2], |$i| fn::mail_jmap_mailbox_destroy({ account: $jean, mailbox: $box, remove_messages: true }).data.destroyed);
    RETURN $steps == [false, true] AND fn::essai_dossier("Gros") == NONE AND fn::essai_coherent($jean);
};

-- test: le titulaire écrit dans son compte, jamais dans un autre
-- en tant que: jean
RETURN fn::mail_email_update({ account: fn::essai_id("jean"), emails: ["absent"], add: ["$seen"] }).ok
    AND fn::mail_email_destroy({ account: fn::essai_id("marie"), emails: ["absent"] }).error.code == "MAIL_ACCOUNT_NOT_FOUND";

-- test: l'administrateur n'écrit pas dans la boîte d'un membre
-- en tant que: admin
{
    LET $jean = fn::essai_id("jean");
    LET $inbox = fn::essai_id("jean_inbox");
    RETURN array::all([
        fn::mail_email_create({ account: $jean, message: { mailbox: $inbox } }), fn::mail_email_update({ account: $jean, emails: ["x"], add: ["$seen"] }), fn::mail_email_destroy({ account: $jean, emails: ["x"] }),
        fn::mail_jmap_mailbox_create({ account: $jean, name: "X" }), fn::mail_jmap_mailbox_update({ account: $jean, updates: [{ mailbox: $inbox, sort_order: 1 }] }), fn::mail_jmap_mailbox_destroy({ account: $jean, mailbox: $inbox })
    ], |$r| $r.error.code == "MAIL_PERMISSION_DENIED");
};
