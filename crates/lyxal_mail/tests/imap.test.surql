-- lyxal-test: assertions
-- Lot 8b (IMAP, SurrealQL) : abonnements (nom inexistant, dossier supprimé gardant l'abonnement,
-- renommage déplaçant les abonnements des sous-chemins, limite) ; création et renommage par chemin
-- (parents créés, rôle sur le dernier, chemin existant, 16 niveaux, limite) ; keywords et
-- deleted_count égaux au contenu réel après chaque écriture, limite des mots-clés du dossier ;
-- projections uid et flags, uids épars et absents ; { mailbox, uids } des quatre écritures ;
-- effacement en mode all par lots ; recherche (chaque critère, not, or, pile trop haute, plages,
-- next_uid, MAIL_SEARCH_LIMIT) ; droits (titulaire, autre membre, administrateur, autre
-- organisation, compte de service, session système, niveau d'assurance exigé par la permission :
-- AAL 1 refusé, AAL 2 permis) ; écritures filtrées (MAIL_WRITE_FORBIDDEN).
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "auth.member.read", "auth.organization.settings.manage"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "auth.member.read", "auth.organization.settings.manage"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["mail.worker"] }
-- identité jean_aal2: { "id": "auth_session:jean_aal2", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité jean_gestion: { "id": "auth_session:jean_gestion", "pv": 1, "permissions": ["mail.mailbox.access", "mail.domain.manage"] }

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
    -- Compteurs des dossiers égaux au contenu réel, \Deleted et mots-clés en usage compris (lu par la session système)
    DEFINE FUNCTION OVERWRITE fn::essai_coherent($account: string) -> bool {
        LET $id = type::record($account);
        LET $boxes = (SELECT id, total, unseen, deleted_count, size, keywords FROM mail_mailbox WHERE account = $id);
        LET $messages = (SELECT mailbox, seen, deleted, size, keywords FROM mail_message WHERE account = $id);
        RETURN $boxes.all(|$b| {
            LET $mine = $messages.filter(|$m| $m.mailbox = $b.id);
            LET $used = array::distinct(array::flatten($mine.keywords));
            RETURN $b.total == array::len($mine) AND $b.unseen == array::len($mine.filter(|$m| !$m.seen)) AND $b.size == math::sum($mine.map(|$m| $m.size))
                AND $b.deleted_count == array::len($mine.filter(|$m| $m.deleted))
                AND array::len(array::complement($used, $b.keywords)) == 0 AND $b.keywords == array::sort::asc(array::distinct($b.keywords))
                AND (array::len($mine) > 0 OR $b.keywords == []);
        });
    };
};

-- préparation: domaines, comptes de jean et marie (alpha) et d'autre (beta), dossiers de jean
{
    LET $domain = fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" }).data.id;
    LET $domain_beta = fn::mail_domain_create({ auth_domain: "auth_organization_domain:beta" }).data.id;
    LET $jean = fn::mail_account_create({ identity: "auth_identity:jean", domain: <string> $domain, local_part: "jean" }).data.account.id;
    LET $marie = fn::mail_account_create({ identity: "auth_identity:marie", domain: <string> $domain, local_part: "marie" }).data.account.id;
    LET $autre = fn::mail_account_create({ identity: "auth_identity:autre", domain: <string> $domain_beta, local_part: "autre" }).data.account.id;
    LET $box = |$account, $role| <string> (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account AND role = $role LIMIT 1);
    CREATE passe:ids CONTENT {
        jean: <string> $jean, marie: <string> $marie, autre: <string> $autre,
        jean_inbox: $box($jean, "inbox"), jean_archive: $box($jean, "archive"), jean_trash: $box($jean, "trash"), jean_sent: $box($jean, "sent"),
        marie_inbox: $box($marie, "inbox")
    };
    DEFINE FUNCTION OVERWRITE fn::essai_id($name: string) -> string { RETURN (SELECT * FROM ONLY passe:ids)[$name]; };
};

-- ============================================================================
-- Chemins et abonnements
-- ============================================================================

-- test: mise en forme d'un chemin : espaces Unicode, contrôles retirés, « / » final, espaces de bord, INBOX sans casse ; refus
RETURN fn::mail_mailbox_path_parse(" inbox / Factures\u0007 /") == { valid: true, reason: NONE, path: "INBOX/Factures", segments: ["INBOX", "Factures"] }
    AND fn::mail_mailbox_path_parse("Projets/inbox").path == "Projets/inbox"
    AND fn::mail_mailbox_path_parse("a\u00A0b\u200B").path == "a b"
    AND fn::mail_mailbox_path_parse("a//b").reason == "empty_segment"
    AND fn::mail_mailbox_path_parse("/a").reason == "empty_segment"
    AND fn::mail_mailbox_path_parse("a/b*").reason == "format"
    AND fn::mail_mailbox_path_parse("50%").reason == "format"
    AND fn::mail_mailbox_path_parse(string::repeat("x", 256)).reason == "segment_too_long"
    AND fn::mail_mailbox_path_parse(array::join((<array> (0..17)).map(|$n| "n"), "/")).reason == "too_deep"
    AND fn::mail_mailbox_path_parse(array::join((<array> (0..5)).map(|$n| string::repeat("y", 250)), "/")).reason == "path_too_long"
    AND fn::mail_subscription_key(mail_account:a, "INBOX") == type::record("mail_subscription", string::concat("a_", crypto::blake3("INBOX")))
    AND fn::mail_subscription_key(mail_account:a, "INBOX") != fn::mail_subscription_key(mail_account:b, "INBOX");

-- test: les six dossiers sont abonnés ; abonnement d'un nom inexistant (\NonExistent), idempotent, INBOX sans casse ; désabonnement
-- en tant que: jean
{
    LET $initial = fn::mail_subscription_list({}).data.items;
    LET $added = fn::mail_subscription_set({ path: "Projets / Futur", subscribed: true });
    LET $again = fn::mail_subscription_set({ path: "Projets/Futur", subscribed: true });
    LET $inbox = fn::mail_subscription_set({ path: "inbox", subscribed: false });
    LET $middle = fn::mail_subscription_list({}).data.items;
    LET $back = fn::mail_subscription_set({ path: "INBOX", subscribed: true });
    LET $none = fn::mail_subscription_set({ path: "Rien", subscribed: false });
    RETURN $initial.path == ["Archive", "Drafts", "INBOX", "Junk", "Sent", "Trash"] AND $initial.all(|$s| $s.exists)
        AND $added.data == { path: "Projets/Futur", subscribed: true } AND $again.data == $added.data
        AND $inbox.data == { path: "INBOX", subscribed: false }
        AND $middle == [{ path: "Archive", exists: true }, { path: "Drafts", exists: true }, { path: "Junk", exists: true }, { path: "Projets/Futur", exists: false }, { path: "Sent", exists: true }, { path: "Trash", exists: true }]
        AND $back.data.subscribed AND $none.data == { path: "Rien", subscribed: false }
        AND fn::mail_subscription_list({}).data.items.path == ["Archive", "Drafts", "INBOX", "Junk", "Projets/Futur", "Sent", "Trash"];
};

-- test: abonnements : paramètres refusés (chemin vide, joker, segment vide, clé inconnue, booléen manquant)
-- en tant que: jean
RETURN fn::mail_subscription_set({ path: "", subscribed: true }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_subscription_set({ path: "a*", subscribed: true }).error.{ code, details } == { code: "MAIL_INVALID_PARAMETERS", details: { fields: { path: ["format"] } } }
    AND fn::mail_subscription_set({ path: "a//b", subscribed: true }).error.details == { fields: { path: ["empty_segment"] } }
    AND fn::mail_subscription_set({ path: "a" }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_subscription_set({ path: "a", subscribed: true, autre: 1 }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_subscription_list({ account: "mail_mailbox:x" }).error.code == "MAIL_INVALID_PARAMETERS";

-- test: création par chemin : parents créés et abonnés, rôle sur le dernier seulement, « / » final ignoré
-- en tant que: jean
{
    LET $counters = fn::mail_account_get({}).data.{ mailbox_count, uid_validity_next, modseq };
    LET $refused = fn::mail_mailbox_create({ path: "Projets/2026/Chantier A/", role: "drafts" });
    LET $created = fn::mail_mailbox_create({ path: "Projets/2026/Chantier A/" });
    UPDATE passe:ids SET chantier = <string> $created.data.id;
    RETURN $refused.error.code == "MAIL_MAILBOX_ROLE_TAKEN"
        AND $created.data.{ path, name, role } == { path: "Projets/2026/Chantier A", name: "Chantier A", role: NONE }
        AND fn::mail_mailbox_list({}).data.filter(|$b| string::starts_with($b.path, "Projets")).map(|$b| [$b.path, $b.role, $b.uid_validity]) == [
            ["Projets", NONE, $counters.uid_validity_next], ["Projets/2026", NONE, $counters.uid_validity_next + 1], ["Projets/2026/Chantier A", NONE, $counters.uid_validity_next + 2]
        ]
        AND fn::mail_account_get({}).data.mailbox_count == $counters.mailbox_count + 3
        AND fn::mail_subscription_list({}).data.items.filter(|$s| string::starts_with($s.path, "Projets")) == [
            { path: "Projets", exists: true }, { path: "Projets/2026", exists: true }, { path: "Projets/2026/Chantier A", exists: true }, { path: "Projets/Futur", exists: false }
        ];
};

-- test: création par chemin : parent existant gardé, rôle posé, chemin existant, INBOX et ses sous-dossiers, chemin ou nom exclusifs
-- en tant que: jean
{
    fn::mail_mailbox_update({ mailbox: fn::essai_id("jean_archive"), clear: ["role"] });
    LET $archives = fn::mail_mailbox_create({ path: "Projets/Archives", role: "archive" }).data;
    LET $projets_box = (SELECT VALUE id FROM ONLY mail_mailbox WHERE path = "Projets" LIMIT 1);
    RETURN $archives.{ path, role, parent } == { path: "Projets/Archives", role: "archive", parent: $projets_box }
        AND fn::mail_mailbox_create({ path: "Projets/2026" }).error.code == "MAIL_MAILBOX_EXISTS"
        AND fn::mail_mailbox_create({ path: "iNbOx" }).error.code == "MAIL_MAILBOX_EXISTS"
        AND fn::mail_mailbox_create({ path: "inbox/Factures" }).data.path == "INBOX/Factures"
        AND fn::mail_mailbox_create({ path: "x", name: "x" }).error.details == { fields: { path: ["name_or_path"] } }
        AND fn::mail_mailbox_create({ path: "x", parent: fn::essai_id("jean_inbox") }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_mailbox_create({}).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_mailbox_create({ path: "a/b*" }).error.details == { fields: { path: ["format"] } };
};

-- test: création par chemin : 16 niveaux permis, 17 refusés ; limite de dossiers comptée avec les parents
-- en tant que: jean
{
    LET $deep = fn::mail_mailbox_create({ path: array::join((<array> (0..16)).map(|$n| string::concat("p", <string> $n)), "/") });
    LET $count = fn::mail_account_get({}).data.mailbox_count;
    LET $too_deep = fn::mail_mailbox_create({ path: array::join((<array> (0..17)).map(|$n| string::concat("q", <string> $n)), "/") });
    RETURN $deep.data.path == "p0/p1/p2/p3/p4/p5/p6/p7/p8/p9/p10/p11/p12/p13/p14/p15"
        AND $too_deep.error.details == { fields: { path: ["too_deep"] } }
        AND $count == 27;
};

-- préparation: limite de dossiers de l'organisation à 29
fn::mail_settings_set({ tenant: "auth_organization:alpha", max_mailboxes_per_account: 29 });

-- test: limite : trois dossiers manquants pour 27 + 3 > 29 → MAIL_MAILBOX_LIMIT, rien de créé ; deux tiennent
-- en tant que: jean
{
    LET $refused = fn::mail_mailbox_create({ path: "L1/L2/L3" });
    LET $counted = fn::mail_account_get({}).data.mailbox_count;
    LET $fits = fn::mail_mailbox_create({ path: "L1/L2" });
    RETURN $refused.error.{ code, details } == { code: "MAIL_MAILBOX_LIMIT", details: { max_mailboxes_per_account: 29 } } AND $counted == 27
        AND $fits.data.path == "L1/L2" AND fn::mail_account_get({}).data.mailbox_count == 29
        AND fn::mail_mailbox_create({ name: "L3", parent: <string> $fits.data.id }).error.code == "MAIL_MAILBOX_LIMIT";
};

-- préparation: limite de dossiers rendue à l'installation
fn::mail_settings_set({ tenant: "auth_organization:alpha", clear: ["max_mailboxes_per_account"] });

-- test: dossiers manquants créés par l'aide interne (compte passé), limite et rien à créer
{
    LET $account = (SELECT id, tenant, identity FROM ONLY type::record(fn::essai_id("jean")));
    LET $made = fn::mail_mailbox_ensure($account, ["Aide", "Interne"], 0);
    LET $known = fn::mail_mailbox_ensure($account, ["Aide", "Interne"], 0);
    LET $empty = fn::mail_mailbox_ensure($account, [], 0);
    RETURN $made.code IS NONE AND $made.parent == (SELECT VALUE id FROM ONLY mail_mailbox WHERE path = "Aide/Interne" LIMIT 1)
        AND $known == $made AND $empty == { code: NONE, parent: NONE }
        AND fn::mail_mailbox_ensure($account, ["Aide", "Autre"], 2000).code == "MAIL_MAILBOX_LIMIT";
};

-- test: un dossier supprimé garde son abonnement (\NonExistent) ; recréé, il le retrouve sans doublon
-- en tant que: jean
{
    LET $temp = fn::mail_mailbox_create({ name: "Temporaire" }).data.id;
    LET $deleted = fn::mail_mailbox_delete({ mailbox: <string> $temp }).data;
    LET $listed = fn::mail_subscription_list({}).data.items.filter(|$s| $s.path = "Temporaire");
    LET $again = fn::mail_mailbox_create({ name: "Temporaire" }).data;
    RETURN $deleted.deleted AND $listed == [{ path: "Temporaire", exists: false }]
        AND fn::mail_subscription_list({}).data.items.filter(|$s| $s.path = "Temporaire") == [{ path: "Temporaire", exists: true }]
        AND $again.uid_validity > (SELECT VALUE uid_validity FROM ONLY mail_mailbox WHERE path = "Projets" LIMIT 1);
};

-- test: renommage par chemin : parents créés, sous-dossiers réécrits, UIDVALIDITY gardée, abonnements du chemin et des sous-chemins déplacés
-- en tant que: jean
{
    LET $projets = (SELECT id, uid_validity FROM ONLY mail_mailbox WHERE path = "Projets" LIMIT 1);
    LET $renamed = fn::mail_mailbox_update({ mailbox: <string> $projets.id, path: "Clients/2027/Projets" }).data;
    LET $paths = (SELECT VALUE path FROM mail_mailbox WHERE string::starts_with(path, "Clients") ORDER BY path);
    LET $subscriptions = fn::mail_subscription_list({}).data.items;
    RETURN $renamed.{ path, name, uid_validity } == { path: "Clients/2027/Projets", name: "Projets", uid_validity: $projets.uid_validity }
        AND $renamed.parent == (SELECT VALUE id FROM ONLY mail_mailbox WHERE path = "Clients/2027" LIMIT 1)
        AND $paths == ["Clients", "Clients/2027", "Clients/2027/Projets", "Clients/2027/Projets/2026", "Clients/2027/Projets/2026/Chantier A", "Clients/2027/Projets/Archives"]
        AND $subscriptions.filter(|$s| string::starts_with($s.path, "Projets")) == []
        AND $subscriptions.filter(|$s| string::starts_with($s.path, "Clients")).path == [
            "Clients", "Clients/2027", "Clients/2027/Projets", "Clients/2027/Projets/2026", "Clients/2027/Projets/2026/Chantier A", "Clients/2027/Projets/Archives", "Clients/2027/Projets/Futur"
        ]
        AND $subscriptions.filter(|$s| $s.path = "Clients/2027/Projets/Futur") == [{ path: "Clients/2027/Projets/Futur", exists: false }];
};

-- test: renommage par chemin : boucle, chemin pris, INBOX protégée, chemin et nom exclusifs ; un chemin inchangé n'écrit rien
-- en tant que: jean
{
    LET $projets = (SELECT * FROM ONLY mail_mailbox WHERE path = "Clients/2027/Projets" LIMIT 1);
    RETURN fn::mail_mailbox_update({ mailbox: <string> $projets.id, path: "Clients/2027/Projets/2026/Sous" }).error.details == { fields: { parent: ["cycle"] } }
        AND fn::mail_mailbox_update({ mailbox: <string> $projets.id, path: "Clients" }).error.code == "MAIL_MAILBOX_EXISTS"
        AND fn::mail_mailbox_update({ mailbox: <string> $projets.id, path: "inbox" }).error.code == "MAIL_MAILBOX_EXISTS"
        AND fn::mail_mailbox_update({ mailbox: fn::essai_id("jean_inbox"), path: "Reçus" }).error.code == "MAIL_MAILBOX_PROTECTED"
        AND fn::mail_mailbox_update({ mailbox: <string> $projets.id, path: "X", name: "X" }).error.details == { fields: { path: ["name_or_path"] } }
        AND fn::mail_mailbox_update({ mailbox: <string> $projets.id, path: "X", clear: ["parent"] }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_mailbox_update({ mailbox: <string> $projets.id, path: "Clients/2027/Projets/" }).data.modseq == $projets.modseq;
};

-- test: renommage par nom : les abonnements suivent aussi
-- en tant que: jean
{
    LET $chantier = fn::essai_id("chantier");
    LET $renamed = fn::mail_mailbox_update({ mailbox: $chantier, name: "Chantier B" }).data;
    RETURN $renamed.path == "Clients/2027/Projets/2026/Chantier B"
        AND fn::mail_subscription_list({}).data.items.filter(|$s| string::contains($s.path, "Chantier")) == [{ path: "Clients/2027/Projets/2026/Chantier B", exists: true }];
};

-- préparation: 1 993 abonnements de jean inscrits par la session système (2 000 avec les siens)
{
    LET $account = type::record(fn::essai_id("jean"));
    LET $count = array::len(SELECT VALUE id FROM mail_subscription WHERE account = $account);
    FOR $n IN <array> (0..(2000 - $count)) {
        LET $path = string::concat("Abonnement/", <string> $n);
        CREATE fn::mail_subscription_key($account, $path) CONTENT { tenant: auth_organization:alpha, account: $account, owner: auth_identity:jean, path: $path };
    };
};

-- test: limite de 2 000 abonnements : refus d'un nouvel abonnement ; un abonnement existant reste idempotent ; un désabonnement libère une place
-- en tant que: jean
{
    LET $refused = fn::mail_subscription_set({ path: "Encore", subscribed: true });
    LET $existing = fn::mail_subscription_set({ path: "Abonnement/1", subscribed: true });
    LET $freed = fn::mail_subscription_set({ path: "Abonnement/1", subscribed: false });
    LET $added = fn::mail_subscription_set({ path: "Encore", subscribed: true });
    RETURN $refused.error.{ code, details } == { code: "MAIL_SUBSCRIPTION_LIMIT", details: { max_subscriptions: 2000 } }
        AND $existing.ok AND $freed.ok AND $added.data.subscribed
        AND array::len(fn::mail_subscription_list({ limit: 2000 }).data.items) == 2000
        AND fn::mail_subscription_list({ limit: 2000 }).data.next IS NONE;
};

-- test: au-delà de 2 000, un dossier créé est abonné quand même, et la liste le rend page par page (curseur, rien de tronqué)
-- en tant que: jean
{
    LET $initial_count = count(SELECT id FROM mail_subscription);
    LET $created = fn::mail_mailbox_create({ path: "Zèbre/Après la limite" });
    LET $first = fn::mail_subscription_list({ limit: 2000 }).data;
    LET $second = fn::mail_subscription_list({ limit: 2000, after: $first.next }).data;
    LET $all = array::concat($first.items, $second.items).path;
    LET $default = fn::mail_subscription_list({}).data;
    LET $small = fn::mail_subscription_list({ limit: 1, after: "Zèbre" }).data;
    RETURN $created.ok AND $initial_count >= 2000
        AND array::len($first.items) == 2000 AND $first.next == $first.items[1999].path
        AND $second.next IS NONE AND array::len($all) == $initial_count + 2
        AND $all == array::sort::asc(array::distinct($all))
        AND $all.filter(|$path| string::starts_with($path, "Zèbre")) == ["Zèbre", "Zèbre/Après la limite"]
        AND count(SELECT id FROM mail_subscription) == $initial_count + 2
        AND array::len($default.items) == 1000 AND $default.next == $default.items[999].path
        AND $small.items == [{ path: "Zèbre/Après la limite", exists: true }]
        AND fn::mail_subscription_list({ limit: 2001 }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_subscription_list({ limit: 0 }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_subscription_list({ after: "" }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: un dossier supprimé au-delà de la limite garde son abonnement, toujours lisible par la liste (\NonExistent)
-- en tant que: jean
{
    LET $box = (SELECT VALUE id FROM ONLY mail_mailbox WHERE path = "Zèbre/Après la limite" LIMIT 1);
    LET $deleted = fn::mail_mailbox_delete({ mailbox: <string> $box });
    RETURN $deleted.ok AND fn::mail_subscription_list({ limit: 1, after: "Zèbre" }).data.items == [{ path: "Zèbre/Après la limite", exists: false }];
};

-- préparation: abonnements de masse et dossiers du test retirés (session système)
{
    DELETE mail_mailbox WHERE string::starts_with(path, "Zèbre");
    DELETE mail_subscription WHERE string::starts_with(path, "Abonnement/") OR path = "Encore" OR string::starts_with(path, "Zèbre");
};

-- test: garde : un abonnement écrit directement exige le titulaire recopié et la clé tirée du chemin
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
CREATE fn::mail_subscription_key(type::record(fn::essai_id("jean")), "Forgé") CONTENT { tenant: auth_organization:alpha, account: type::record(fn::essai_id("jean")), owner: auth_identity:marie, path: "Forgé" };

-- test: garde : clé qui ne correspond pas au chemin
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
CREATE mail_subscription:forge CONTENT { tenant: auth_organization:alpha, account: type::record(fn::essai_id("jean")), owner: auth_identity:jean, path: "Forgé" };

-- test: un abonnement ne se modifie pas (la permission refuse toute mise à jour)
-- en tant que: jean
{
    LET $key = fn::mail_subscription_key(type::record(fn::essai_id("jean")), "INBOX");
    UPDATE $key SET path = "Autre";
    RETURN (SELECT VALUE path FROM ONLY $key) == "INBOX";
};

-- test: dossier : titulaire recopié du compte (clé de la règle de lecture allégée) sur chaque dossier, y compris les parents créés
RETURN (SELECT VALUE owner FROM mail_mailbox WHERE account = type::record(fn::essai_id("jean"))).all(|$o| $o == auth_identity:jean)
    AND (SELECT VALUE owner FROM mail_mailbox WHERE account = type::record(fn::essai_id("marie"))).all(|$o| $o == auth_identity:marie);

-- test: garde : un dossier écrit directement avec un autre titulaire est refusé
-- en tant que: jean
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
CREATE mail_mailbox CONTENT { tenant: auth_organization:alpha, account: type::record(fn::essai_id("jean")), owner: auth_identity:marie, name: "Forgé", path: "Forgé",
    uid_validity: (SELECT VALUE uid_validity_next FROM ONLY type::record(fn::essai_id("jean"))), modseq: fn::mail_modseq_next(type::record(fn::essai_id("jean"))), highest_modseq: fn::mail_modseq_next(type::record(fn::essai_id("jean"))) };

-- test: garde : un dossier écrit directement sans titulaire est refusé
-- en tant que: jean
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
CREATE mail_mailbox CONTENT { tenant: auth_organization:alpha, account: type::record(fn::essai_id("jean")), name: "Forgé", path: "Forgé",
    uid_validity: (SELECT VALUE uid_validity_next FROM ONLY type::record(fn::essai_id("jean"))), modseq: fn::mail_modseq_next(type::record(fn::essai_id("jean"))), highest_modseq: fn::mail_modseq_next(type::record(fn::essai_id("jean"))) };

-- ============================================================================
-- Mots-clés et \Deleted des dossiers
-- ============================================================================

-- préparation: trois messages dans INBOX (mots-clés, \Deleted)
{
    LET $account = fn::essai_id("jean");
    LET $inbox = fn::essai_id("jean_inbox");
    UPDATE passe:ids SET
        k1 = <string> fn::essai_message($account, $inbox, { keywords: ["Projet", "$Label1"] }).data.id,
        k2 = <string> fn::essai_message($account, $inbox, { deleted: true, keywords: ["urgent"] }).data.id,
        k3 = <string> fn::essai_message($account, $inbox, { seen: true }).data.id;
};

-- test: inscription : mots-clés en usage triés, en minuscules ; \Deleted compté ; compteurs égaux au contenu réel
-- en tant que: jean
{
    LET $inbox = fn::mail_mailbox_get({ mailbox: fn::essai_id("jean_inbox") }).data;
    RETURN $inbox.{ total, unseen, deleted_count, keywords, keywords_full } == { total: 3, unseen: 2, deleted_count: 1, keywords: ["$label1", "projet", "urgent"], keywords_full: false }
        AND fn::mail_mailbox_list({}).data.find(|$b| $b.role = "inbox").{ deleted_count, keywords } == { deleted_count: 1, keywords: ["$label1", "projet", "urgent"] };
};

-- test: drapeaux : \Deleted posé et retiré, mots-clés ajoutés (jamais retirés du dossier tant qu'il a des messages)
-- en tant que: jean
{
    LET $set = fn::mail_message_flags_set({ messages: [fn::essai_id("k1"), fn::essai_id("k3")], add: ["$deleted", "Zeta"] }).data;
    LET $after_add = fn::mail_mailbox_get({ mailbox: fn::essai_id("jean_inbox") }).data.{ deleted_count, keywords };
    LET $cleared = fn::mail_message_flags_set({ messages: [fn::essai_id("k1"), fn::essai_id("k2")], remove: ["$deleted", "projet", "urgent", "zeta"] }).data;
    LET $after_remove = fn::mail_mailbox_get({ mailbox: fn::essai_id("jean_inbox") }).data.{ deleted_count, keywords };
    RETURN $set.updated.map(|$m| [$m.deleted, $m.keywords]) == [[true, ["$label1", "projet", "zeta"]], [true, ["zeta"]]]
        AND $after_add == { deleted_count: 3, keywords: ["$label1", "projet", "urgent", "zeta"] }
        AND $after_remove == { deleted_count: 1, keywords: ["$label1", "projet", "urgent", "zeta"] }
        AND $cleared.updated.map(|$m| $m.keywords) == [["$label1"], []]
        AND fn::essai_coherent(fn::essai_id("jean"));
};

-- test: copie et déplacement : mots-clés et \Deleted du dossier cible tenus, ceux de la source aussi
-- en tant que: jean
{
    LET $copied = fn::mail_message_copy({ messages: [fn::essai_id("k1")], target: fn::essai_id("jean_trash") }).data;
    LET $moved = fn::mail_message_move({ messages: [fn::essai_id("k3")], target: fn::essai_id("jean_trash") }).data;
    UPDATE passe:ids SET k3 = <string> $moved.moved[0].id;
    LET $trash = fn::mail_mailbox_get({ mailbox: fn::essai_id("jean_trash") }).data;
    RETURN $trash.{ total, deleted_count, keywords } == { total: 2, deleted_count: 1, keywords: ["$label1", "zeta"] }
        AND $copied.uid_validity == $trash.uid_validity AND $moved.uid_validity == $trash.uid_validity
        AND $copied.copied[0].source_uid == 1
        AND fn::mail_mailbox_get({ mailbox: fn::essai_id("jean_inbox") }).data.deleted_count == 0
        AND fn::essai_coherent(fn::essai_id("jean"));
};

-- test: dossier vidé : mots-clés oubliés, compteurs à zéro
-- en tant que: jean
{
    LET $gone = fn::mail_message_expunge({ mailbox: fn::essai_id("jean_trash"), all: true }).data;
    RETURN array::len($gone.expunged) == 2 AND $gone.more == false
        AND fn::mail_mailbox_get({ mailbox: fn::essai_id("jean_trash") }).data.{ total, deleted_count, keywords } == { total: 0, deleted_count: 0, keywords: [] }
        AND fn::essai_coherent(fn::essai_id("jean"));
};

-- test: fusion des mots-clés en usage (interne) : rien de nouveau, rien à trier ; sinon trié sans doublon
RETURN fn::mail_keywords_merge(["a", "c"], ["c"]) == ["a", "c"]
    AND fn::mail_keywords_merge(["a", "c"], []) == ["a", "c"]
    AND fn::mail_keywords_merge(["c"], ["b", "a", "b"]) == ["a", "b", "c"];

-- préparation: limite des mots-clés en usage par dossier à 50 ; Archive remplie (50 mots-clés sur un message)
{
    fn::mail_settings_set({ tenant: "auth_organization:alpha", max_keywords_per_mailbox: 50 });
    UPDATE passe:ids SET full = <string> fn::essai_message(fn::essai_id("jean"), fn::essai_id("jean_archive"), { keywords: (<array> (0..50)).map(|$n| string::concat("k", <string> (100 + $n))) }).data.id;
    UPDATE passe:ids SET other = <string> fn::essai_message(fn::essai_id("jean"), fn::essai_id("jean_archive"), { keywords: ["k100"] }).data.id;
};

-- test: inscription d'un message qui apporte un mot-clé nouveau dans un dossier plein : MAIL_KEYWORD_LIMIT ; un mot-clé connu passe
RETURN fn::essai_message(fn::essai_id("jean"), fn::essai_id("jean_archive"), { keywords: ["nouveau"] }).error.{ code, details } == { code: "MAIL_KEYWORD_LIMIT", details: { max_keywords_per_mailbox: 50 } }
    AND fn::essai_message(fn::essai_id("jean"), fn::essai_id("jean_archive"), { keywords: ["K149"] }).data.keywords == ["k149"];

-- test: limite des mots-clés du dossier : keywords_full, refus d'un mot-clé nouveau (drapeaux, copie, déplacement), un mot-clé connu passe
-- en tant que: jean
{
    LET $archive = fn::essai_id("jean_archive");
    LET $other = fn::essai_id("other");
    LET $limit = { code: "MAIL_KEYWORD_LIMIT", details: { max_keywords_per_mailbox: 50 } };
    RETURN fn::mail_mailbox_get({ mailbox: $archive }).data.{ keywords_full, keywords } == { keywords_full: true, keywords: (<array> (0..50)).map(|$n| string::concat("k", <string> (100 + $n))) }
        AND fn::mail_message_flags_set({ messages: [$other], add: ["nouveau"] }).error.{ code, details } == $limit
        AND fn::mail_message_flags_set({ messages: [$other], add: ["k101", "$seen"] }).ok
        AND fn::mail_message_copy({ messages: [fn::essai_id("k1")], target: $archive }).error.{ code, details } == $limit
        AND fn::mail_message_move({ messages: [fn::essai_id("k1")], target: $archive }).error.{ code, details } == $limit
        AND fn::mail_message_copy({ messages: [fn::essai_id("k2")], target: $archive }).ok
        AND fn::mail_keywords_room([{ mailbox: type::record($archive), keywords: ["k100"] }], 50)
        AND !fn::mail_keywords_room([{ mailbox: type::record($archive), keywords: ["autre"] }], 50)
        AND fn::mail_keywords_room([{ mailbox: type::record($archive), keywords: [] }], 1)
        AND fn::essai_coherent(fn::essai_id("jean"));
};

-- test: garde : une écriture directe qui dépasse la limite du dossier est refusée
-- en tant que: jean
-- attendu-erreur: MAIL_KEYWORD_LIMIT
UPDATE type::record(fn::essai_id("full")) SET keywords = ["autre"], modseq = (SELECT VALUE modseq FROM ONLY type::record(fn::essai_id("jean"))) + 1;

-- préparation: limite des mots-clés rendue à l'installation ; Archive vidée
{
    fn::mail_settings_set({ tenant: "auth_organization:alpha", clear: ["max_keywords_per_mailbox"] });
    fn::mail_message_expunge({ mailbox: fn::essai_id("jean_archive"), all: true });
};

-- ============================================================================
-- Projections et désignation par UID
-- ============================================================================

-- préparation: dossier Liste de jean, 6 messages (UID 1 à 6), l'UID 3 effacé
{
    LET $account = fn::essai_id("jean");
    LET $box = <string> fn::mail_mailbox_create({ account: $account, name: "Liste" }).data.id;
    FOR $n IN [1, 2, 3, 4, 5, 6] { fn::essai_message($account, $box, { seen: $n > 4, keywords: IF $n = 2 { ["Rouge"] } ELSE { [] } }); };
    fn::mail_message_expunge({ mailbox: $box, messages: [<string> fn::mail_message_key(type::record($box), 3)] });
    UPDATE passe:ids SET liste = $box;
};

-- test: projection uid : UID seuls, pages jusqu'à 50 000 ; projection flags : drapeaux et mots-clés ; next par UID
-- en tant que: jean
{
    LET $box = fn::essai_id("liste");
    LET $uids = fn::mail_message_list({ mailbox: $box, fields: "uid", limit: 50000 }).data;
    LET $first = fn::mail_message_list({ mailbox: $box, fields: "uid", limit: 2 }).data;
    LET $flags = fn::mail_message_list({ mailbox: $box, fields: "flags", uid_min: 2, uid_max: 4 }).data;
    RETURN $uids == { items: [1, 2, 4, 5, 6], next: NONE } AND $first == { items: [1, 2], next: { uid_min: 3 } }
        AND $flags.next IS NONE AND $flags.items.map(|$m| $m.keys()) == [["answered", "deleted", "draft", "flagged", "id", "keywords", "modseq", "seen", "uid"], ["answered", "deleted", "draft", "flagged", "id", "keywords", "modseq", "seen", "uid"]]
        AND $flags.items.map(|$m| [$m.uid, $m.seen, $m.keywords]) == [[2, false, ["rouge"]], [4, false, []]]
        AND fn::mail_message_list({ mailbox: $box, fields: "flags", limit: 5000 }).data.items.uid == [1, 2, 4, 5, 6];
};

-- test: liste d'UID épars : ceux qui existent, par UID croissant, absents ignorés ; projections summary et full
-- en tant que: jean
{
    LET $box = fn::essai_id("liste");
    LET $sparse = fn::mail_message_list({ mailbox: $box, uids: [6, 3, 1, 999], fields: "flags" }).data;
    LET $summary = fn::mail_message_list({ mailbox: $box, uids: [2] }).data.items[0];
    LET $full = fn::mail_message_list({ mailbox: $box, uids: [2], fields: "full" }).data.items[0];
    RETURN $sparse == { items: [$sparse.items[0], $sparse.items[1]], next: NONE } AND $sparse.items.uid == [1, 6]
        AND $summary.envelope IS NONE AND $summary.structure IS NONE AND $summary.protection == "platform"
        AND $full.envelope.subject == "Essai" AND $full.uid == 2
        AND fn::mail_message_list({ mailbox: $box, uids: [999] }).data == { items: [], next: NONE }
        AND fn::mail_message_rows([fn::mail_message_key(type::record($box), 2), fn::mail_message_key(type::record($box), 3)], type::record($box), "uid") == [2]
        AND fn::mail_message_rows(type::record("mail_message", fn::mail_message_key_text(type::record($box), 1)..fn::mail_message_key_text(type::record($box), 7)), type::record($box), "search").uid == [1, 2, 4, 5, 6]
        AND fn::mail_message_uid_page(type::record($box), 2, 5, 2, "uid") == [2, 4]
        AND fn::mail_message_uid_page(type::record($box), 1, 6, 4, "uid") == [1, 2, 4, 5]
        AND fn::mail_message_uid_page(type::record($box), 3, 3, 1, "uid") == []
        AND fn::mail_page_span(10, 5, 0) == 40 AND fn::mail_page_span(10, 100, 50) == 40 AND fn::mail_page_span(0, 100, 50) == 1;
};

-- test: projections : sélections exclusives, bornes de limit par projection, curseur de date réservé à summary et full
-- en tant que: jean
{
    LET $box = fn::essai_id("liste");
    LET $code = |$params| fn::mail_message_list(object::extend({ mailbox: $box }, $params)).error.details.fields;
    RETURN $code({ uids: [1], uid_min: 1 }) == { before: ["before_or_uid_range"] }
        AND $code({ fields: "uid", before: { received_at: time::now(), id: "mail_message:x" } }) == { before: ["uid_order_only"] }
        AND $code({ fields: "flags", limit: 5001 }) == { limit: ["too_large_for_fields"] }
        AND $code({ limit: 1001 }) == { limit: ["too_large_for_fields"] }
        AND ($code({ fields: "uid", limit: 50001 })).limit IS NOT NONE
        AND ($code({ uids: [] })).uids IS NOT NONE
        AND ($code({ uids: [1, 1] })).uids IS NOT NONE
        AND ($code({ uids: [0] })).uids IS NOT NONE
        AND ($code({ uids: (<array> (1..1002)) })).uids IS NOT NONE
        AND ($code({ fields: "tout" })).fields IS NOT NONE;
};

-- test: { mailbox, uids } des quatre écritures : UID absents ignorés, l'état après l'appel rendu, compteurs tenus
-- en tant que: jean
{
    LET $box = fn::essai_id("liste");
    LET $flagged = fn::mail_message_flags_set({ mailbox: $box, uids: [1, 3, 4], add: ["$flagged", "$deleted"] }).data;
    LET $copied = fn::mail_message_copy({ mailbox: $box, uids: [4, 3, 1], target: fn::essai_id("jean_archive") }).data;
    LET $moved = fn::mail_message_move({ mailbox: $box, uids: [5, 77], target: fn::essai_id("jean_archive") }).data;
    LET $expunged = fn::mail_message_expunge({ mailbox: $box, uids: [1, 2, 3, 6] }).data;
    LET $archive = fn::essai_id("jean_archive");
    RETURN $flagged.updated.map(|$m| [$m.uid, $m.flagged, $m.deleted]) == [[1, true, true], [4, true, true]] AND $flagged.unchanged == [] AND $flagged.conflicts == []
        AND $copied.copied.map(|$c| [$c.source_uid, $c.uid]) == [[1, 5], [4, 6]]
        AND $moved.moved.map(|$m| [$m.from_uid, $m.uid]) == [[5, 7]]
        AND $expunged.expunged.uid == [1] AND $expunged.more == false
        AND fn::mail_message_list({ mailbox: $box, fields: "uid" }).data.items == [2, 4, 6]
        AND fn::mail_mailbox_get({ mailbox: $archive }).data.{ total, deleted_count } == { total: 3, deleted_count: 2 }
        AND fn::essai_coherent(fn::essai_id("jean"));
};

-- test: { mailbox, uids } : tous absents (rien d'écrit, résultats vides), formes exclusives, dossier d'un autre compte
-- en tant que: jean
{
    LET $box = fn::essai_id("liste");
    LET $modseq = fn::mail_account_get({}).data.modseq;
    RETURN fn::mail_message_flags_set({ mailbox: $box, uids: [900], add: ["$seen"] }).data == { updated: [], unchanged: [], conflicts: [] }
        AND fn::mail_message_copy({ mailbox: $box, uids: [900], target: fn::essai_id("jean_trash") }).data.copied == []
        AND fn::mail_message_move({ mailbox: $box, uids: [900], target: fn::essai_id("jean_trash") }).data.moved == []
        AND fn::mail_message_expunge({ mailbox: $box, uids: [900] }).data == { expunged: [], more: false }
        AND fn::mail_account_get({}).data.modseq == $modseq
        AND fn::mail_message_flags_set({ mailbox: $box, add: ["$seen"] }).error.details == { fields: { messages: ["messages_or_mailbox_uids"] } }
        AND fn::mail_message_flags_set({ messages: [<string> fn::mail_message_key(type::record($box), 2)], uids: [2], add: ["$seen"] }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_message_move({ uids: [2], target: fn::essai_id("jean_trash") }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_message_flags_set({ mailbox: fn::essai_id("marie_inbox"), uids: [1], add: ["$seen"] }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::mail_message_copy({ mailbox: $box, uids: [2], target: fn::essai_id("marie_inbox") }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::mail_message_expunge({ mailbox: $box, uids: [2], all: true }).error.details == { fields: { all: ["messages_uids_or_all"] } }
        AND fn::mail_message_expunge({ mailbox: $box, messages: [<string> fn::mail_message_key(type::record($box), 2)], uids: [2] }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- ============================================================================
-- Effacement en mode all, par lots
-- ============================================================================

-- préparation: dossier Masse de jean, 1 536 messages (3 messages puis copies doublées), UID 1 à 1 536
{
    LET $account = fn::essai_id("jean");
    LET $box = <string> fn::mail_mailbox_create({ account: $account, name: "Masse" }).data.id;
    FOR $n IN [1, 2, 3] { fn::essai_message($account, $box, { size: 10 }); };
    FOR $round IN <array> (0..9) {
        LET $total = (SELECT VALUE total FROM ONLY type::record($box));
        FOR $start IN (<array> (0..(<int> math::ceil(<float> $total / 500.0)))).map(|$k| $k * 500 + 1) {
            fn::mail_message_copy({ mailbox: $box, uids: (<array> ($start..math::min([$start + 500, $total + 1]))), target: $box });
        };
    };
    UPDATE passe:ids SET masse = $box;
};

-- test: dossier de 1 536 messages : recherche par fenêtres (next_uid), puis vidage par lots de 500 (more), puis suppression
-- en tant que: jean
{
    LET $box = fn::essai_id("masse");
    LET $total = fn::mail_mailbox_get({ mailbox: $box }).data.total;
    LET $window = fn::mail_message_search({ mailbox: $box, criteria: [{ op: "all" }], limit: 1000 }).data;
    LET $rest = fn::mail_message_search({ mailbox: $box, criteria: [{ op: "all" }], limit: 1000, uid_min: $window.next_uid }).data;
    LET $ranged = fn::mail_message_search({ mailbox: $box, criteria: [{ op: "uid", ranges: [{ min: 10, max: 12 }, { min: 1500, max: 1600 }] }], uid_min: 5, uid_max: 1510 }).data;
    LET $batches = (<array> (0..5)).map(|$i| fn::mail_message_expunge({ mailbox: $box, all: true }).data);
    LET $deleted = fn::mail_mailbox_delete({ mailbox: $box }).data;
    RETURN $total == 1536
        AND $window.scanned == 1000 AND array::len($window.uids) == 1000 AND $window.next_uid == 1001
        AND $rest.scanned == 536 AND $rest.next_uid IS NONE AND array::last($rest.uids) == 1536
        AND $ranged == { uids: [10, 11, 12, 1500, 1501, 1502, 1503, 1504, 1505, 1506, 1507, 1508, 1509, 1510], scanned: 1506, next_uid: NONE, unindexed: [] }
        AND $batches.map(|$b| [array::len($b.expunged), $b.more]) == [[500, true], [500, true], [500, true], [36, false], [0, false]]
        AND $batches[0].expunged[0].uid == 1 AND $deleted == { deleted: true, expunged: 0 };
};

-- ============================================================================
-- Recherche sur les métadonnées
-- ============================================================================

-- préparation: dossier Recherche de jean, cinq messages de métadonnées choisies (UID 1 à 5)
{
    LET $account = fn::essai_id("jean");
    LET $box = <string> fn::mail_mailbox_create({ account: $account, name: "Recherche" }).data.id;
    fn::essai_message($account, $box, { size: 100, received_at: d"2026-01-10T10:00:00Z", sent_at: d"2026-01-09T08:00:00Z", seen: true, keywords: ["Facture"], message_id: "a1@ailleurs.test",
        envelope: { subject: "Facture de janvier", from: [{ name: "Comptabilité Dupont", address: "compta@dupont.test" }], to: [{ address: "jean@alpha.test" }], cc: [{ name: "Marie", address: "marie@alpha.test" }] } });
    fn::essai_message($account, $box, { size: 5000, received_at: d"2026-02-10T10:00:00Z", sent_at: d"2026-02-10T09:00:00Z", flagged: true, answered: true,
        envelope: { subject: "Re: Chantier", from: [{ name: "Paul", address: "paul@chantier.test" }], to: [{ address: "jean@alpha.test" }], bcc: [{ address: "secret@alpha.test" }], in_reply_to: ["a1@ailleurs.test"], references: ["a0@ailleurs.test", "a1@ailleurs.test"] } });
    fn::essai_message($account, $box, { size: 300, received_at: d"2026-03-10T10:00:00Z", draft: true, deleted: true,
        envelope: { subject: "Brouillon", to: [{ group: "Équipe" }] } });
    fn::essai_message($account, $box, { size: 20000, received_at: d"2026-04-10T10:00:00Z", sent_at: d"2026-04-01T00:00:00Z", seen: true, keywords: ["facture", "urgent"],
        envelope: { subject: "FACTURE avril", from: [{ address: "COMPTA@dupont.test" }] } });
    fn::essai_message($account, $box, { size: 50, received_at: d"2026-05-10T10:00:00Z", envelope: {} });
    UPDATE passe:ids SET recherche = $box;
};

-- test: recherche : drapeaux, mots-clés, tailles, dates internes et d'en-tête, numéros de modification, identifiants
-- en tant que: jean
{
    LET $box = fn::essai_id("recherche");
    LET $find = |$criteria| fn::mail_message_search({ mailbox: $box, criteria: $criteria }).data.uids;
    LET $rows = fn::mail_message_list({ mailbox: $box, uid_min: 1, fields: "summary" }).data.items;
    RETURN $find([{ op: "all" }]) == [1, 2, 3, 4, 5]
        AND $find([{ op: "flag", name: "seen" }]) == [1, 4]
        AND $find([{ op: "flag", name: "seen" }, { op: "not" }]) == [2, 3, 5]
        AND $find([{ op: "flag", name: "answered" }]) == [2] AND $find([{ op: "flag", name: "flagged" }]) == [2]
        AND $find([{ op: "flag", name: "draft" }]) == [3] AND $find([{ op: "flag", name: "deleted" }]) == [3]
        AND $find([{ op: "keyword", value: "FACTURE" }]) == [1, 4] AND $find([{ op: "keyword", value: "urgent" }, { op: "not" }]) == [1, 2, 3, 5]
        AND $find([{ op: "larger", value: 300 }]) == [2, 4] AND $find([{ op: "smaller", value: 300 }]) == [1, 5]
        AND $find([{ op: "received_before", value: d"2026-03-10T10:00:00Z" }]) == [1, 2]
        AND $find([{ op: "received_since", value: d"2026-03-10T00:00:00Z" }, { op: "received_before", value: d"2026-03-11T00:00:00Z" }, { op: "and", count: 2 }]) == [3]
        AND $find([{ op: "sent_before", value: d"2026-02-10T09:00:00Z" }]) == [1]
        AND $find([{ op: "sent_since", value: d"2026-02-10T09:00:00Z" }]) == [2, 4]
        AND $find([{ op: "modseq", value: $rows[3].modseq }]) == [4, 5]
        AND $find([{ op: "email_id", value: $rows[1].email_id }]) == [2]
        AND $find([{ op: "thread_id", value: $rows[2].thread }]) == [3]
        AND $find([{ op: "uid", ranges: [{ min: 2, max: 3 }, { min: 5, max: 9 }] }]) == [2, 3, 5];
};

-- test: recherche : critères simples (\Seen, \Deleted, niés ou non, seuls ou à deux) lus par les index, en un appel ; tout autre programme parcouru par fenêtres
-- en tant que: jean
{
    LET $box = fn::essai_id("recherche");
    LET $id = type::record($box);
    LET $find = |$criteria| fn::mail_message_search({ mailbox: $box, criteria: $criteria }).data;
    RETURN fn::mail_search_indexed($id, [{ op: "flag", name: "seen" }], 1, 5) == [1, 4]
        AND fn::mail_search_indexed($id, [{ op: "flag", name: "seen" }, { op: "not" }], 1, 5) == [2, 3, 5]
        AND fn::mail_search_indexed($id, [{ op: "flag", name: "seen" }, { op: "not" }, { op: "flag", name: "deleted" }, { op: "not" }, { op: "and", count: 2 }], 1, 5) == [2, 5]
        AND fn::mail_search_indexed($id, [{ op: "flag", name: "deleted" }], 2, 3) == [3]
        AND fn::mail_search_indexed($id, [{ op: "flag", name: "deleted" }], 4, 5) == []
        AND fn::mail_search_indexed($id, [{ op: "flag", name: "seen" }], 5, 4) == []
        AND fn::mail_search_indexed($id, [{ op: "flag", name: "flagged" }], 1, 5) IS NONE
        AND fn::mail_search_indexed($id, [{ op: "flag", name: "seen" }, { op: "not" }, { op: "not" }], 1, 5) IS NONE
        AND fn::mail_search_indexed($id, [{ op: "flag", name: "seen" }, { op: "flag", name: "seen" }, { op: "and", count: 2 }], 1, 5) IS NONE
        AND fn::mail_search_indexed($id, [{ op: "flag", name: "seen" }, { op: "flag", name: "deleted" }, { op: "or", count: 2 }], 1, 5) IS NONE
        AND fn::mail_search_indexed($id, [{ op: "all" }], 1, 5) IS NONE
        AND $find([{ op: "flag", name: "seen" }, { op: "not" }]) == { uids: [2, 3, 5], scanned: 3, next_uid: NONE, unindexed: [] }
        AND $find([{ op: "flag", name: "deleted" }, { op: "not" }, { op: "flag", name: "draft" }, { op: "and", count: 2 }]) == { uids: [], scanned: 5, next_uid: NONE, unindexed: [] };
};

-- test: recherche : en-têtes de l'enveloppe (sous-chaîne sans casse, noms, adresses et groupes), not, or, and
-- en tant que: jean
{
    LET $box = fn::essai_id("recherche");
    LET $find = |$criteria| fn::mail_message_search({ mailbox: $box, criteria: $criteria }).data.uids;
    RETURN $find([{ op: "header", field: "from", value: "COMPTA" }]) == [1, 4]
        AND $find([{ op: "header", field: "from", value: "dupont" }]) == [1, 4]
        AND $find([{ op: "header", field: "to", value: "jean@" }]) == [1, 2]
        AND $find([{ op: "header", field: "to", value: "équipe" }]) == [3]
        AND $find([{ op: "header", field: "cc", value: "marie" }]) == [1]
        AND $find([{ op: "header", field: "bcc", value: "secret" }]) == [2]
        AND $find([{ op: "header", field: "subject", value: "facture" }]) == [1, 4]
        AND $find([{ op: "header", field: "subject", value: "" }]) == [1, 2, 3, 4]
        AND $find([{ op: "header", field: "to", value: "" }]) == [1, 2, 3]
        AND $find([{ op: "header", field: "cc", value: "" }]) == [1]
        AND $find([{ op: "header", field: "message-id", value: "a1@" }]) == [1]
        AND $find([{ op: "header", field: "in-reply-to", value: "a1@ailleurs" }]) == [2]
        AND $find([{ op: "header", field: "references", value: "a0@" }]) == [2]
        AND $find([{ op: "keyword", value: "facture" }, { op: "flag", name: "flagged" }, { op: "or", count: 2 }]) == [1, 2, 4]
        AND $find([{ op: "keyword", value: "facture" }, { op: "larger", value: 1000 }, { op: "flag", name: "seen" }, { op: "and", count: 3 }]) == [4]
        AND $find([{ op: "keyword", value: "facture" }, { op: "larger", value: 1000 }, { op: "and", count: 2 }, { op: "not" }, { op: "flag", name: "draft" }, { op: "not" }, { op: "and", count: 2 }]) == [1, 2, 5];
};

-- test: recherche : critères refusés (nœud inconnu, valeur, opérandes, pile de plus de 64, résultats multiples, taille), budget, dossier absent
-- en tant que: jean
{
    LET $box = fn::essai_id("recherche");
    LET $reason = |$criteria| fn::mail_message_search({ mailbox: $box, criteria: $criteria }).error.details.fields.criteria;
    LET $tall = array::concat((<array> (0..65)).map(|$n| { op: "all" }), [{ op: "and", count: 65 }]);
    LET $wide = array::concat([{ op: "all" }], array::flatten((<array> (0..50)).map(|$n| [{ op: "all" }, { op: "and", count: 2 }])));
    RETURN $reason([{ op: "fuzzy", value: "x" }]) == ["format"]
        AND fn::mail_search_check([{ op: "fuzzy", value: "x" }], "mailbox").details == { reason: "op", position: 0 }
        AND fn::mail_search_check([{ op: "text", value: "x" }], "mailbox").details == { reason: "value", position: 0 }
        AND fn::mail_search_check([{ op: "all" }, { op: "flag", name: "recent" }], "mailbox").details == { reason: "value", position: 1 }
        AND fn::mail_search_check([{ op: "all" }, { op: "and", count: 2 }], "mailbox").details.reason == "operands"
        AND fn::mail_search_check([{ op: "all" }, { op: "all" }, { op: "or", count: 1 }], "mailbox").details.reason == "count"
        AND fn::mail_search_check([{ op: "all" }, { op: "all" }], "mailbox").details.reason == "operands"
        AND fn::mail_search_check($tall, "mailbox").details.reason == "too_deep"
        AND fn::mail_search_check([{ op: "all" }, { op: "not" }], "mailbox") == { valid: true, value: [{ op: "all" }, { op: "not" }], code: NONE, details: {} }
        AND fn::mail_search_leaf_valid({ op: "uid", ranges: [{ min: 3, max: 2 }] }) == false
        AND fn::mail_search_leaf_valid({ op: "uid", ranges: [[1, 2]] }) == false
        AND fn::mail_search_leaf_valid({ op: "uid", ranges: [{ min: 1, max: 2 }] })
        AND fn::mail_search_leaf_valid({ op: "keyword", value: "a b" }) == false
        AND fn::mail_search_leaf_valid({ op: "header", field: "date", value: "x" }) == false
        AND fn::mail_search_leaf_valid({ op: "header", field: "from", value: "" })
        AND fn::mail_search_leaf_valid({ op: "larger", value: -1 }) == false
        AND fn::mail_search_leaf_valid({ op: "received_since", value: "2026-01-01" }) == false
        AND fn::mail_search_leaf_valid({ op: "all", extra: 1 }) == false
        AND $reason([]) IS NOT NONE
        AND $reason([{ op: "header", field: "subject", value: string::repeat("x", 1000) }].concat((<array> (0..20)).map(|$n| { op: "header", field: "subject", value: string::repeat("y", 1000) })).concat((<array> (0..21)).map(|$n| { op: "or", count: 2 }))) IS NOT NONE
        AND fn::mail_message_search({ mailbox: $box, criteria: $wide, limit: 50000 }).error.{ code, details } == { code: "MAIL_SEARCH_LIMIT", details: { max_evaluations: 5000000, nodes: 101, limit: 50000 } }
        AND fn::mail_message_search({ mailbox: $box, criteria: $wide, limit: 1000 }).data.uids == [1, 2, 3, 4, 5]
        AND fn::mail_message_search({ mailbox: $box, criteria: [{ op: "all" }], limit: 999 }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_message_search({ mailbox: "mail_mailbox:absent", criteria: [{ op: "all" }] }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::mail_message_search({ mailbox: $box, criteria: [{ op: "all" }], uid_min: 6 }).data == { uids: [], scanned: 0, next_uid: NONE, unindexed: [] };
};

-- test: recherche : opérateur au nombre d'opérandes absent, non entier, négatif ou plus grand que la pile : MAIL_INVALID_PARAMETERS, jamais une erreur d'évaluation
-- en tant que: jean
{
    LET $box = fn::essai_id("recherche");
    LET $refused = |$criteria| fn::mail_message_search({ mailbox: $box, criteria: $criteria }).error.{ code, details };
    LET $expected = { code: "MAIL_INVALID_PARAMETERS", details: { fields: { criteria: ["format"] } } };
    RETURN $refused([{ op: "all" }, { op: "all" }, { op: "and" }]) == $expected
        AND $refused([{ op: "all" }, { op: "all" }, { op: "and", count: "x" }]) == $expected
        AND $refused([{ op: "all" }, { op: "all" }, { op: "or", count: 2.5 }]) == $expected
        AND $refused([{ op: "all" }, { op: "all" }, { op: "or", count: -2 }]) == $expected
        AND $refused([{ op: "all" }, { op: "all" }, { op: "and", count: 3 }]) == $expected
        AND fn::mail_search_check([{ op: "all" }, { op: "all" }, { op: "and" }], "mailbox").details == { reason: "count", position: 2 }
        AND fn::mail_search_check([{ op: "all" }, { op: "all" }, { op: "and", count: "x" }], "mailbox").details == { reason: "count", position: 2 }
        AND fn::mail_search_check([{ op: "all" }, { op: "all" }, { op: "or", count: -2 }], "mailbox").details == { reason: "count", position: 2 }
        AND fn::mail_search_check([{ op: "all" }, { op: "all" }, { op: "and", count: 3 }, { op: "all" }], "mailbox").details == { reason: "operands", position: 2 }
        AND fn::mail_search_check([{ op: "and", count: "x" }, { op: "all" }], "mailbox").details == { reason: "count", position: 0 };
};

-- test: évaluation d'un programme sur une fenêtre (interne) : ensembles d'UID, champs absents, UID croissants
{
    LET $rows = [
        { uid: 3, seen: false, keywords: [], envelope: NONE, sent_at: NONE },
        { uid: 1, seen: true, keywords: ["a"], envelope: { subject: "Xyz", to: [{ group: "Equipe" }, { address: "none@x.test" }] }, sent_at: d"2021-01-01T00:00:00Z" },
        { uid: 2, seen: false, keywords: ["a"], envelope: { subject: "autre" }, sent_at: NONE }
    ];
    RETURN fn::mail_search_match([{ op: "flag", name: "seen" }, { op: "not" }], $rows, NONE) == { uids: [2, 3], unindexed: [] }
        AND fn::mail_search_match([{ op: "header", field: "subject", value: "x" }], $rows, NONE) == { uids: [1], unindexed: [] }
        AND fn::mail_search_match([{ op: "header", field: "to", value: "none" }], $rows, NONE) == { uids: [1], unindexed: [] }
        AND fn::mail_search_match([{ op: "header", field: "cc", value: "" }], $rows, NONE) == { uids: [], unindexed: [] }
        AND fn::mail_search_match([{ op: "sent_since", value: d"2020-01-01T00:00:00Z" }], $rows, NONE) == { uids: [1], unindexed: [] }
        AND fn::mail_search_match([{ op: "keyword", value: "a" }, { op: "flag", name: "seen" }, { op: "not" }, { op: "and", count: 2 }], $rows, NONE) == { uids: [2], unindexed: [] }
        AND fn::mail_search_match([{ op: "uid", ranges: [{ min: 3, max: 9 }, { min: 1, max: 1 }] }], $rows, NONE) == { uids: [1, 3], unindexed: [] }
        AND fn::mail_search_match([{ op: "all" }, { op: "flag", name: "seen" }, { op: "all" }, { op: "or", count: 3 }], $rows, NONE) == { uids: [1, 2, 3], unindexed: [] }
        AND fn::mail_search_match([{ op: "all" }], [], NONE) == { uids: [], unindexed: [] };
};

-- ============================================================================
-- Droits
-- ============================================================================

-- test: un autre membre ne lit ni n'écrit rien de la boîte de jean ; il voit ses propres abonnements
-- en tant que: marie
{
    LET $jean = fn::essai_id("jean");
    LET $box = fn::essai_id("recherche");
    RETURN fn::mail_subscription_list({ account: $jean }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_subscription_set({ account: $jean, path: "x", subscribed: true }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_subscription_list({}).data.items.path == ["Archive", "Drafts", "INBOX", "Junk", "Sent", "Trash"]
        AND array::len(SELECT * FROM mail_subscription WHERE account = type::record($jean)) == 0
        AND fn::mail_message_search({ mailbox: $box, criteria: [{ op: "all" }] }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::mail_message_list({ mailbox: $box, fields: "uid" }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::mail_message_list({ mailbox: $box, uids: [1] }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::mail_message_flags_set({ mailbox: $box, uids: [1], add: ["$seen"] }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::mail_message_expunge({ mailbox: $box, all: true }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::mail_mailbox_create({ account: $jean, path: "Intrus/X" }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_message_rows([fn::mail_message_key(type::record($box), 1)], type::record($box), "full") == []
        AND fn::mail_message_uid_page(type::record($box), 1, 5, 5, "uid") == [];
};

-- test: l'administrateur de l'organisation ne lit aucune boîte (permission refusée), et n'en a pas lui-même
-- en tant que: admin
{
    LET $jean = fn::essai_id("jean");
    RETURN fn::mail_subscription_list({ account: $jean }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_subscription_list({}).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_message_search({ mailbox: fn::essai_id("recherche"), criteria: [{ op: "all" }] }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND array::len(SELECT * FROM mail_subscription) == 0;
};

-- test: une autre organisation ne voit rien
-- en tant que: autre
RETURN fn::mail_subscription_list({ account: fn::essai_id("jean") }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
    AND fn::mail_message_search({ mailbox: fn::essai_id("recherche"), criteria: [{ op: "all" }] }).error.code == "MAIL_MAILBOX_NOT_FOUND"
    AND array::len(SELECT * FROM mail_subscription) == 6;

-- test: le compte de service lit les abonnements et cherche dans la boîte de jean (exploitation)
-- en tant que: worker
RETURN array::len(fn::mail_subscription_list({ account: fn::essai_id("jean") }).data.items) > 6
    AND fn::mail_message_search({ mailbox: fn::essai_id("recherche"), criteria: [{ op: "flag", name: "seen" }] }).data.uids == [1, 4]
    AND fn::mail_subscription_list({}).error.code == "MAIL_ACCOUNT_NOT_FOUND";

-- préparation: mail.mailbox.access exige l'AAL 2 (plus de mot de passe d'application) ; sessions de jean à l'AAL 2 et à l'AAL 1 avec la gestion du domaine ; contenu, fil et dossier à supprimer
{
    UPDATE type::record("auth_permission", "mail.mailbox.access") SET app_password = false, min_aal = 2;
    CREATE auth_session:jean_aal2 CONTENT { identity: auth_identity:jean, organization: auth_organization:alpha, aal: 2, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_session:jean_gestion CONTENT { identity: auth_identity:jean, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    LET $account = fn::essai_id("jean");
    UPDATE passe:ids SET aal_content = fn::essai_contenu($account, 100), aal_content_low = fn::essai_contenu($account, 100),
        aal_box = <string> fn::mail_mailbox_create({ account: $account, name: "Assurance" }).data.id,
        aal_thread = (SELECT VALUE thread FROM ONLY mail_message WHERE mailbox = type::record(fn::essai_id("recherche")) LIMIT 1);
};

-- test: niveau d'assurance : à l'AAL 1, chaque fonction qui lit un dossier, ses messages ou ses abonnements refuse (règle de lecture allégée, contrôle complet par appel) ; rien n'est écrit
-- en tant que: jean
{
    LET $box = fn::essai_id("recherche");
    LET $results = [
        fn::mail_mailbox_get({ mailbox: $box }),
        fn::mail_mailbox_update({ mailbox: $box, sort_order: 0 }),
        fn::mail_mailbox_update({ mailbox: $box, name: "Recherche 2" }),
        fn::mail_mailbox_delete({ mailbox: fn::essai_id("aal_box") }),
        fn::mail_message_list({ mailbox: $box, fields: "uid" }),
        fn::mail_message_list({ mailbox: $box }),
        fn::mail_message_create({ content: fn::essai_id("aal_content_low"), mailbox: $box, received_at: time::now(), envelope: {}, structure: { type: "text/plain" } }),
        fn::mail_message_expunge({ mailbox: $box, uids: [99] }),
        fn::mail_message_search({ mailbox: $box, criteria: [{ op: "all" }] })
    ];
    RETURN $results.map(|$r| $r.error.code) == array::repeat("MAIL_PERMISSION_DENIED", 9)
        AND fn::mail_message_flags_set({ mailbox: $box, uids: [1], add: ["$flagged"] }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::mail_message_copy({ mailbox: $box, uids: [1], target: fn::essai_id("jean_trash") }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::mail_message_move({ mailbox: $box, uids: [1], target: fn::essai_id("jean_trash") }).error.code == "MAIL_MAILBOX_NOT_FOUND"
        AND fn::mail_subscription_list({}).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_subscription_set({ path: "Assurance", subscribed: false }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_mailbox_list({}).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_thread_get({ threads: [fn::essai_id("aal_thread")] }).error.code == "MAIL_ACCOUNT_NOT_FOUND";
};

-- test: niveau d'assurance : à l'AAL 1, le compte lisible par la gestion du domaine ne suffit pas (dossiers, abonnements, fil, changements refusés)
-- en tant que: jean_gestion
{
    LET $jean = fn::essai_id("jean");
    RETURN fn::mail_mailbox_list({ account: $jean }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_subscription_list({ account: $jean }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_subscription_set({ account: $jean, path: "Assurance", subscribed: false }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_thread_get({ threads: [fn::essai_id("aal_thread")], account: $jean }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_message_changes({ account: $jean, since: 0 }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_mailbox_get({ mailbox: fn::essai_id("recherche") }).error.code == "MAIL_PERMISSION_DENIED";
};

-- test: niveau d'assurance : rien n'a changé après les refus à l'AAL 1 (session système)
RETURN (SELECT VALUE path FROM ONLY type::record(fn::essai_id("recherche"))) == "Recherche"
    AND record::exists(type::record(fn::essai_id("aal_box")))
    AND (SELECT VALUE state FROM ONLY type::record(fn::essai_id("aal_content_low"))) == "stored"
    AND fn::mail_message_search({ mailbox: fn::essai_id("recherche"), criteria: [{ op: "flag", name: "flagged" }] }).data.uids == [2];

-- test: niveau d'assurance : à l'AAL 2, les mêmes fonctions répondent
-- en tant que: jean_aal2
{
    LET $box = fn::essai_id("recherche");
    LET $jean = fn::essai_id("jean");
    RETURN fn::mail_mailbox_get({ mailbox: $box }).data.path == "Recherche"
        AND fn::mail_mailbox_update({ mailbox: $box, sort_order: 0 }).data.path == "Recherche"
        AND fn::mail_mailbox_delete({ mailbox: fn::essai_id("aal_box") }).data == { deleted: true, expunged: 0 }
        AND fn::mail_message_list({ mailbox: $box, fields: "uid" }).data.items == [1, 2, 3, 4, 5]
        AND array::len(fn::mail_message_list({ mailbox: $box }).data.items) == 5
        AND fn::mail_message_search({ mailbox: $box, criteria: [{ op: "all" }] }).data.uids == [1, 2, 3, 4, 5]
        AND fn::mail_message_expunge({ mailbox: $box, uids: [99] }).data == { expunged: [], more: false }
        AND fn::mail_mailbox_list({}).ok AND fn::mail_mailbox_list({ account: $jean }).ok
        AND fn::mail_subscription_list({}).ok
        AND fn::mail_subscription_set({ path: "Assurance", subscribed: false }).ok
        AND array::len(fn::mail_thread_get({ threads: [fn::essai_id("aal_thread")] }).data.threads) == 1
        AND fn::mail_message_changes({ account: $jean, since: 0 }).ok
        AND fn::mail_message_flags_set({ mailbox: $box, uids: [5], add: ["$flagged"] }).ok
        AND fn::mail_message_flags_set({ mailbox: $box, uids: [5], remove: ["$flagged"] }).ok
        AND fn::mail_message_create({ content: fn::essai_id("aal_content"), mailbox: fn::essai_id("jean_trash"), received_at: time::now(), envelope: {}, structure: { type: "text/plain" } }).data.uid >= 1;
};

-- préparation: mail.mailbox.access rendue à l'AAL 1 (mot de passe d'application permis)
UPDATE type::record("auth_permission", "mail.mailbox.access") SET min_aal = 1, app_password = true;

-- test: la session système lit et écrit tout
RETURN fn::mail_subscription_set({ account: fn::essai_id("jean"), path: "Système", subscribed: true }).ok
    AND fn::mail_subscription_set({ account: fn::essai_id("jean"), path: "Système", subscribed: false }).ok
    AND fn::mail_message_search({ mailbox: fn::essai_id("recherche"), criteria: [{ op: "all" }] }).data.uids == [1, 2, 3, 4, 5]
    AND fn::mail_message_list({ mailbox: fn::essai_id("recherche"), fields: "flags" }).data.items.uid == [1, 2, 3, 4, 5];

-- préparation: écritures des abonnements, des dossiers et des messages filtrées par les permissions (lectures gardées)
{
    DEFINE TABLE OVERWRITE mail_subscription TYPE NORMAL SCHEMAFULL PERMISSIONS FOR select WHERE fn::mail_can({ action: "mailbox", tenant: tenant, account: account }) FOR create, update, delete NONE;
    DEFINE TABLE OVERWRITE mail_mailbox TYPE NORMAL SCHEMAFULL PERMISSIONS FOR select WHERE fn::mail_can({ action: "mailbox", tenant: tenant, account: account }) FOR create, update, delete NONE;
    DEFINE TABLE OVERWRITE mail_message TYPE NORMAL SCHEMAFULL PERMISSIONS FOR select WHERE fn::mail_can({ action: "mailbox", tenant: tenant, account: account }) FOR create, update, delete NONE;
};

-- test: écritures filtrées : erreur explicite, rien d'écrit
-- en tant que: jean
{
    LET $box = fn::essai_id("recherche");
    LET $results = [
        fn::mail_subscription_set({ path: "Nouveau", subscribed: true }),
        fn::mail_subscription_set({ path: "INBOX", subscribed: false }),
        fn::mail_mailbox_create({ path: "Filtré/Enfant" }),
        fn::mail_message_flags_set({ mailbox: $box, uids: [5], add: ["$seen"] }),
        fn::mail_message_copy({ mailbox: $box, uids: [5], target: fn::essai_id("jean_trash") }),
        fn::mail_message_move({ mailbox: $box, uids: [5], target: fn::essai_id("jean_trash") }),
        fn::mail_message_expunge({ mailbox: $box, all: true })
    ];
    RETURN $results.map(|$r| $r.error.{ code, details }) == [
            { code: "MAIL_WRITE_FORBIDDEN", details: { table: "mail_subscription" } }, { code: "MAIL_WRITE_FORBIDDEN", details: { table: "mail_subscription" } },
            { code: "MAIL_WRITE_FORBIDDEN", details: { table: "mail_mailbox" } },
            { code: "MAIL_WRITE_FORBIDDEN", details: { table: "mail_message" } }, { code: "MAIL_WRITE_FORBIDDEN", details: { table: "mail_message" } },
            { code: "MAIL_WRITE_FORBIDDEN", details: { table: "mail_message" } }, { code: "MAIL_WRITE_FORBIDDEN", details: { table: "mail_message" } }
        ]
        AND fn::mail_subscription_list({}).data.items.filter(|$s| $s.path IN ["Nouveau", "INBOX"]).path == ["INBOX"]
        AND fn::mail_message_search({ mailbox: $box, criteria: [{ op: "flag", name: "seen" }] }).data.uids == [1, 4]
        AND fn::mail_message_list({ mailbox: $box, fields: "uid" }).data.items == [1, 2, 3, 4, 5];
};
