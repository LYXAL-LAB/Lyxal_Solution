-- lyxal-test: assertions
-- Lot 9a (index plein texte, SurrealQL) : document mail_search_doc créé avec chaque contenu, tenu
-- par les gardes (messages, compteurs du compte par état), retiré avec le contenu ; clé de
-- recherche posée une fois (deux appels), jamais remplacée ni retirée ; écriture des jetons
-- (valides, invalides, trop longs, 33 éléments, version plus basse, contenu absent, réservation
-- d'un autre), réservation sous bail, échecs, réindexation par version, état du compte ; feuille
-- text de fn::mail_message_search (jeton présent, absent, porté par un autre compte, conjonction,
-- disjonction, avec drapeaux et plages d'UID, not, contenus pas encore indexés rendus dans
-- unindexed, autre version) ; copie et déplacement sans document nouveau ; document illisible par
-- un autre membre et par l'administrateur ; écritures directes refusées par les gardes ; droits
-- de chaque fonction (titulaire, autre membre, administrateur, autre organisation, compte de
-- service, exploitation, session système) ; écritures filtrées (MAIL_WRITE_FORBIDDEN).
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "auth.member.read", "auth.organization.settings.manage"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "auth.member.read", "auth.organization.settings.manage"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["mail.worker"] }
-- identité plateforme: { "id": "auth_session:plateforme", "pv": 1, "permissions": ["mail.installation.manage"] }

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
    FOR $name IN ["worker", "plateforme"] {
        CREATE type::record("auth_identity", $name) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($name, "@lyxal.test") } };
        CREATE type::record("auth_session", $name) CONTENT { identity: type::record("auth_identity", $name), idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_organization_domain:alpha CONTENT { organization: auth_organization:alpha, domain: "alpha.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    CREATE auth_organization_domain:beta CONTENT { organization: auth_organization:beta, domain: "beta.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- préparation: aides d'essai (session système) : contenu déposé, message inscrit, jetons d'un mot, indexation, compteurs recalculés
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
    DEFINE FUNCTION OVERWRITE fn::essai_message($account: string, $mailbox: string, $extra: object) -> string {
        LET $content = fn::essai_contenu($account, 100);
        LET $created = fn::mail_message_create(object::extend({
            content: $content, mailbox: $mailbox, received_at: time::now(),
            envelope: { subject: "Essai", from: [{ name: "Expéditeur", address: "exp@ailleurs.test" }] }, structure: { type: "text/plain", size: 100 }
        }, $extra));
        RETURN $content;
    };
    -- Jeton opaque d'essai d'un mot pour un compte (le vrai est un HMAC calculé en Rust, sous-lot 9b)
    DEFINE FUNCTION OVERWRITE fn::essai_jeton($account: string, $word: string) -> string {
        LET $hex = string::slice(crypto::sha256(string::concat($account, "|", $word)), 0, 16);
        RETURN string::replace(string::replace(string::replace(string::replace($hex, "0", "w"), "1", "x"), "8", "y"), "9", "z");
    };
    DEFINE FUNCTION OVERWRITE fn::essai_indexer($content: string, $words: array) -> object {
        LET $account = <string> (SELECT VALUE account FROM ONLY type::record($content));
        RETURN fn::mail_search_index_write({ items: [{ content: $content, version: 1, terms: array::join($words.map(|$w| fn::essai_jeton($account, $w)), " ") }] });
    };
    -- Compteurs de l'index du compte égaux au nombre réel de documents dans chaque état, un document par contenu
    DEFINE FUNCTION OVERWRITE fn::essai_index_coherent($account: string) -> bool {
        LET $id = type::record($account);
        LET $owner = (SELECT search_pending, search_indexed, search_failed, search_skipped FROM ONLY $id);
        LET $count = |$state: string| count(SELECT id FROM mail_search_doc WHERE account = $id AND state = $state);
        RETURN $owner.search_pending == $count("pending") AND $owner.search_indexed == $count("indexed")
            AND $owner.search_failed == $count("failed") AND $owner.search_skipped == $count("skipped")
            AND count(SELECT id FROM mail_search_doc WHERE account = $id) == count(SELECT id FROM mail_content WHERE account = $id)
            AND (SELECT VALUE messages FROM mail_search_doc WHERE account = $id).all(|$m| array::len($m) == array::len(array::distinct($m)))
            AND array::sort::asc(array::flatten(SELECT VALUE messages FROM mail_search_doc WHERE account = $id)) == array::sort::asc(SELECT VALUE id FROM mail_message WHERE account = $id);
    };
};

-- préparation: domaines, comptes de jean et marie (alpha) et d'autre (beta), dossier Recherche de jean
{
    LET $domain = fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" }).data.id;
    LET $domain_beta = fn::mail_domain_create({ auth_domain: "auth_organization_domain:beta" }).data.id;
    LET $jean = fn::mail_account_create({ identity: "auth_identity:jean", domain: <string> $domain, local_part: "jean" }).data.account.id;
    LET $marie = fn::mail_account_create({ identity: "auth_identity:marie", domain: <string> $domain, local_part: "marie" }).data.account.id;
    LET $autre = fn::mail_account_create({ identity: "auth_identity:autre", domain: <string> $domain_beta, local_part: "autre" }).data.account.id;
    LET $box = |$account, $role| <string> (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account AND role = $role LIMIT 1);
    LET $search = fn::mail_mailbox_create({ account: <string> $jean, path: "Recherche" }).data.id;
    CREATE passe:ids CONTENT {
        jean: <string> $jean, marie: <string> $marie, autre: <string> $autre,
        jean_inbox: $box($jean, "inbox"), jean_archive: $box($jean, "archive"), jean_trash: $box($jean, "trash"),
        marie_inbox: $box($marie, "inbox"), recherche: <string> $search
    };
    DEFINE FUNCTION OVERWRITE fn::essai_id($name: string) -> string { RETURN (SELECT * FROM ONLY passe:ids)[$name]; };
};

-- ============================================================================
-- Documents créés avec les contenus, tenus par les gardes
-- ============================================================================

-- test: un contenu réservé crée son document (pending, platform, titulaire recopié, vide), compté dans le compte
{
    LET $content = fn::mail_content_begin({ account: fn::essai_id("jean"), size: 10 }).data.content;
    UPDATE passe:ids SET seul = <string> $content;
    LET $doc = (SELECT * FROM ONLY type::record("mail_search_doc", record::id($content)));
    RETURN $doc.{ tenant, account, owner, content, protection, state, version, terms, messages, attempts, truncated }
            == { tenant: auth_organization:alpha, account: type::record(fn::essai_id("jean")), owner: auth_identity:jean, content: $content,
                 protection: "platform", state: "pending", version: 0, terms: "", messages: [], attempts: 0, truncated: false }
        AND $doc.extracted == { read: 0, unread: 0, unreadable: 0 } AND $doc.size == 10 AND $doc.file IS NONE
        AND fn::mail_search_status({ account: fn::essai_id("jean") }).data == { indexed: 0, pending: 1, failed: 0, skipped: 0 }
        AND fn::essai_index_coherent(fn::essai_id("jean"));
};

-- test: un contenu protégé pour l'utilisateur (niveau B, réservé) n'est jamais indexé : skipped
{
    LET $content = (CREATE ONLY mail_content CONTENT { tenant: auth_organization:alpha, account: type::record(fn::essai_id("marie")),
        key: string::concat(record::id(type::record(fn::essai_id("marie"))), "/protege.eml"), size: 10, protection: "openpgp", expires_at: time::now() + 1h }).id;
    UPDATE passe:ids SET protege = <string> $content;
    RETURN (SELECT VALUE state FROM ONLY type::record("mail_search_doc", record::id($content))) == "skipped"
        AND fn::mail_search_status({ account: fn::essai_id("marie") }).data == { indexed: 0, pending: 0, failed: 0, skipped: 1 }
        AND fn::mail_search_index_write({ items: [{ content: <string> $content, version: 1, terms: "abcdefghijklmnop" }] }).data == { written: 0, skipped: [{ content: $content, code: "MAIL_CONTENT_STATE_INVALID" }] }
        AND fn::essai_index_coherent(fn::essai_id("marie"));
};

-- test: règle de lecture par fiche : même texte que celle des messages
{
    LET $rule = |$table| string::split(string::split((INFO FOR DB).tables[$table], "FOR select WHERE ")[1], ", FOR ")[0];
    RETURN $rule("mail_search_doc") == $rule("mail_message") AND string::contains($rule("mail_search_doc"), "owner");
};

-- préparation: dossier Recherche de jean : cinq messages (UID 1 à 5), quatre indexés ; un message de marie ; contenus pas encore indexés ailleurs
{
    LET $jean = fn::essai_id("jean");
    LET $box = fn::essai_id("recherche");
    LET $c1 = fn::essai_message($jean, $box, { seen: true });
    LET $c2 = fn::essai_message($jean, $box, {});
    LET $c3 = fn::essai_message($jean, $box, { flagged: true });
    LET $c4 = fn::essai_message($jean, $box, {});
    LET $c5 = fn::essai_message($jean, $box, {});
    LET $cm = fn::essai_message(fn::essai_id("marie"), fn::essai_id("marie_inbox"), {});
    fn::essai_indexer($c1, ["facture", "avril", "dupont"]);
    fn::essai_indexer($c2, ["devis", "chantier"]);
    fn::essai_indexer($c3, ["facture", "chantier"]);
    fn::essai_indexer($c5, ["rapport"]);
    -- Le compte de marie porte (par impossible) le même jeton que jean : jamais rendu à jean
    fn::mail_search_index_write({ items: [{ content: $cm, version: 1, terms: string::concat(fn::essai_jeton($jean, "facture"), " ", fn::essai_jeton(fn::essai_id("marie"), "facture")) }] });
    UPDATE passe:ids SET c1 = $c1, c2 = $c2, c3 = $c3, c4 = $c4, c5 = $c5, cm = $cm;
};

-- test: messages et fichier des documents tenus par les gardes ; compteurs égaux au contenu réel
{
    LET $doc = |$content| (SELECT * FROM ONLY type::record("mail_search_doc", record::id(type::record($content))));
    RETURN ($doc(fn::essai_id("c1"))).messages == [fn::mail_message_key(type::record(fn::essai_id("recherche")), 1)]
        AND ($doc(fn::essai_id("c1"))).{ state, version } == { state: "indexed", version: 1 }
        AND ($doc(fn::essai_id("c1"))).file == (SELECT VALUE object FROM ONLY type::record(fn::essai_id("c1")))
        AND ($doc(fn::essai_id("c4"))).state == "pending"
        AND fn::mail_search_status({ account: fn::essai_id("jean") }).data == { indexed: 4, pending: 2, failed: 0, skipped: 0 }
        AND fn::essai_index_coherent(fn::essai_id("jean")) AND fn::essai_index_coherent(fn::essai_id("marie"));
};

-- ============================================================================
-- Clé de recherche
-- ============================================================================

-- test: clé de recherche : absente, puis posée une fois par le compte de service (deux appels : la première gagne), jamais remplacée
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    LET $missing = fn::mail_search_key_get({ account: $jean });
    LET $first = fn::mail_search_key_set({ account: $jean, sealed: "enc:v2:files-1:QUJDREVG", key_id: "files-1" });
    LET $second = fn::mail_search_key_set({ account: $jean, sealed: "enc:v2:files-1:R0hJSktM", key_id: "files-1" });
    LET $read = fn::mail_search_key_get({ account: $jean });
    RETURN $missing.error.code == "MAIL_SEARCH_KEY_NOT_FOUND"
        AND $first.data.{ sealed, key_id, created } == { sealed: "enc:v2:files-1:QUJDREVG", key_id: "files-1", created: true }
        AND $second.data.{ sealed, created } == { sealed: "enc:v2:files-1:QUJDREVG", created: false }
        AND $second.data.created_at == $first.data.created_at
        AND $read.data == { sealed: "enc:v2:files-1:QUJDREVG", key_id: "files-1", created_at: $first.data.created_at };
};

-- test: clé de recherche : paramètres refusés (enveloppe, clé qui ne la scelle pas, clé inconnue), compte absent, compte en suppression
-- en tant que: worker
RETURN fn::mail_search_key_set({ account: fn::essai_id("marie"), sealed: "clair", key_id: "files-1" }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_search_key_set({ account: fn::essai_id("marie"), sealed: "enc:v2:files-2:QUJD", key_id: "files-1" }).error.details == { fields: { key_id: ["mismatch"] } }
    AND fn::mail_search_key_set({ account: fn::essai_id("marie"), sealed: "enc:v2:files-1:QUJD", key_id: "files 1" }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_search_key_set({ account: fn::essai_id("marie"), sealed: "enc:v2:files-1:QUJD", key_id: "files-1", autre: 1 }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_search_key_set({ account: "mail_account:absent", sealed: "enc:v2:files-1:QUJD", key_id: "files-1" }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
    AND fn::mail_search_key_get({ account: "mail_mailbox:x" }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_search_key_get({ account: "mail_account:absent" }).error.code == "MAIL_ACCOUNT_NOT_FOUND";

-- test: clé de recherche lue par le titulaire ; posée par lui : refusée
-- en tant que: jean
RETURN fn::mail_search_key_get({ account: fn::essai_id("jean") }).data.sealed == "enc:v2:files-1:QUJDREVG"
    AND fn::mail_search_key_set({ account: fn::essai_id("jean"), sealed: "enc:v2:files-1:QUJD", key_id: "files-1" }).error.code == "MAIL_PERMISSION_DENIED";

-- test: clé de recherche : un autre membre ne voit pas le compte de jean
-- en tant que: marie
RETURN fn::mail_search_key_get({ account: fn::essai_id("jean") }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
    AND fn::mail_search_status({ account: fn::essai_id("jean") }).error.code == "MAIL_ACCOUNT_NOT_FOUND";

-- test: clé de recherche : l'administrateur voit le compte, jamais sa clé ; il lit l'état de l'index (compteurs seulement)
-- en tant que: admin
RETURN fn::mail_search_key_get({ account: fn::essai_id("jean") }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_search_status({ account: fn::essai_id("jean") }).data == { indexed: 4, pending: 2, failed: 0, skipped: 0 };

-- test: autre organisation : ni clé ni état
-- en tant que: autre
RETURN fn::mail_search_key_get({ account: fn::essai_id("jean") }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
    AND fn::mail_search_status({ account: fn::essai_id("jean") }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
    AND fn::mail_search_status({ account: fn::essai_id("autre") }).data == { indexed: 0, pending: 0, failed: 0, skipped: 0 };

-- test: garde : une autre clé ne remplace pas la première, même écrite directement
-- attendu-erreur: MAIL_SEARCH_KEY_EXISTS
UPDATE type::record(fn::essai_id("jean")) SET search_key = { sealed: "enc:v2:files-1:WFla", key_id: "files-1", created_at: time::now() + 1s };

-- test: garde : la clé de recherche ne se retire pas
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
UPDATE type::record(fn::essai_id("jean")) SET search_key = NONE;

-- test: garde : rescellement (même création, autre enveloppe) permis
{
    LET $key = (SELECT VALUE search_key FROM ONLY type::record(fn::essai_id("jean")));
    UPDATE type::record(fn::essai_id("jean")) SET search_key = { sealed: "enc:v2:files-2:QUJDREVG", key_id: "files-2", created_at: $key.created_at };
    LET $resealed = fn::mail_search_key_get({ account: fn::essai_id("jean") }).data;
    UPDATE type::record(fn::essai_id("jean")) SET search_key = $key;
    RETURN $resealed.key_id == "files-2" AND $resealed.created_at == $key.created_at;
};

-- ============================================================================
-- Écriture des jetons, réservation, échecs, réindexation
-- ============================================================================

-- test: écriture des jetons : paramètres refusés (jeton mal formé, trop long, 33 éléments, version, clé inconnue), sans rien écrire
-- en tant que: worker
{
    LET $c = fn::essai_id("c4");
    LET $write = |$items: any| fn::mail_search_index_write({ items: $items });
    LET $refused = [
        $write([{ content: $c, version: 1, terms: "ABCDEFGHIJKLMNOP" }]),
        $write([{ content: $c, version: 1, terms: "abcdefghijklmno" }]),
        $write([{ content: $c, version: 1, terms: "abcdefghijklmnop  abcdefghijklmnop" }]),
        $write([{ content: $c, version: 1, terms: "abcdefghijklmnop1" }]),
        $write([{ content: $c, version: 1, terms: array::join((<array> (0..5)).map(|$n| string::repeat("abcdefghijklmnop ", 49345)), "") }]),
        $write((<array> (0..33)).map(|$n| { content: $c, version: 1, terms: "abcdefghijklmnop" })),
        $write([]),
        $write([{ content: $c, version: 0, terms: "abcdefghijklmnop" }]),
        $write([{ content: $c, version: 1, terms: "abcdefghijklmnop", autre: 1 }]),
        $write([{ content: "mail_message:x", version: 1, terms: "abcdefghijklmnop" }]),
        $write([{ content: $c, version: 1, terms: "abcdefghijklmnop", extracted: { read: -1, unread: 0, unreadable: 0 } }]),
        fn::mail_search_index_write({ items: [{ content: $c, version: 1, terms: "abcdefghijklmnop" }], claim: "x" })
    ];
    RETURN $refused.all(|$r| $r.error.code == "MAIL_INVALID_PARAMETERS")
        AND (SELECT VALUE state FROM ONLY type::record("mail_search_doc", record::id(type::record($c)))) == "pending";
};

-- test: écriture des jetons : contenu absent, version plus basse que celle rangée : écartés et nommés ; même version : réécrite
-- en tant que: worker
{
    LET $c1 = fn::essai_id("c1");
    LET $result = fn::mail_search_index_write({ items: [
        { content: "mail_content:absent", version: 1, terms: "abcdefghijklmnop" },
        { content: $c1, version: 1, terms: fn::essai_jeton(fn::essai_id("jean"), "facture"), truncated: true, extracted: { read: 2, unread: 1, unreadable: 1 } }
    ] });
    UPDATE type::record("mail_search_doc", record::id(type::record($c1))) SET version = 3;
    LET $stale = fn::mail_search_index_write({ items: [{ content: $c1, version: 2, terms: "abcdefghijklmnop" }] });
    LET $doc = (SELECT * FROM ONLY type::record("mail_search_doc", record::id(type::record($c1))));
    RETURN $result.data == { written: 1, skipped: [{ content: mail_content:absent, code: "MAIL_CONTENT_NOT_FOUND" }] }
        AND $stale.data == { written: 0, skipped: [{ content: type::record($c1), code: "MAIL_SEARCH_VERSION_STALE" }] }
        AND $doc.{ truncated, extracted, version } == { truncated: true, extracted: { read: 2, unread: 1, unreadable: 1 }, version: 3 };
};

-- test: garde : la version des jetons ne recule jamais, même écrite directement par la session système
-- attendu-erreur: MAIL_SEARCH_VERSION_STALE
UPDATE type::record("mail_search_doc", record::id(type::record(fn::essai_id("c1")))) SET version = 1;

-- préparation: documents de jean remis à pending (réindexation sous la version 4), sauf c1 (indexé, version 3)
{
    fn::mail_search_reindex({ below_version: 4, account: fn::essai_id("jean") });
    UPDATE type::record("mail_search_doc", record::id(type::record(fn::essai_id("c1")))) SET state = "indexed";
};

-- test: réservation, bail et jeton : écriture sans jeton refusée pendant le bail (MAIL_SEARCH_INDEX_BUSY), avec le jeton permise
-- en tant que: worker
{
    -- Contenus de jean en attente : tous ceux de Recherche (réindexation) sauf c1, et le contenu seul
    LET $first = fn::mail_search_pending({ version: 3, limit: 500 }).data;
    LET $again = fn::mail_search_pending({ version: 3, limit: 500 }).data;
    LET $c2 = type::record(fn::essai_id("c2"));
    LET $busy = fn::mail_search_index_write({ items: [{ content: <string> $c2, version: 1, terms: "abcdefghijklmnop" }] });
    LET $other = fn::mail_search_index_write({ items: [{ content: <string> $c2, version: 1, terms: "abcdefghijklmnop" }], claim: <string> rand::uuid::v7() });
    LET $held = fn::mail_search_index_write({ items: [{ content: <string> $c2, version: 1, terms: array::join(["devis", "chantier"].map(|$w| fn::essai_jeton(fn::essai_id("jean"), $w)), " ") }], claim: $first.claim });
    LET $item = $first.items.find(|$i| $i.content = $c2);
    RETURN $first.claim IS NOT NONE AND $again.items == [] AND $again.claim IS NONE
        AND array::all($first.items.content, |$c| $c != type::record(fn::essai_id("c1")))
        AND $first.items.all(|$i| $i.attempts == 1 AND $i.protection == "platform" AND $i.tenant == auth_organization:alpha AND $i.file IS NOT NONE AND $i.size == 100)
        AND $item.account == type::record(fn::essai_id("jean"))
        AND $busy.data.skipped == [{ content: $c2, code: "MAIL_SEARCH_INDEX_BUSY" }]
        AND $other.data.skipped == [{ content: $c2, code: "MAIL_SEARCH_INDEX_BUSY" }]
        AND $held.data == { written: 1, skipped: [] }
        AND (SELECT * FROM ONLY type::record("mail_search_doc", record::id($c2))).{ state, claim, lease_until, attempts } == { state: "indexed", claim: NONE, lease_until: NONE, attempts: 0 };
};

-- test: un contenu pas encore stocké n'est pas réservé (dépôt en cours d'écriture)
-- en tant que: worker
RETURN (SELECT VALUE state FROM ONLY type::record("mail_search_doc", record::id(type::record(fn::essai_id("seul"))))) == "pending"
    AND fn::mail_search_pending({ version: 3 }).data.items == [];

-- test: échecs : repris après un délai, failed au troisième essai ; jeton d'une autre réservation : écarté
-- en tant que: worker
{
    LET $c3 = fn::essai_id("c3");
    LET $id = type::record("mail_search_doc", record::id(type::record($c3)));
    -- Bail levé pour la réserver à nouveau
    UPDATE $id SET lease_until = time::now() - 1s, claim = NONE;
    LET $claim = fn::mail_search_pending({ version: 3, limit: 500 }).data.claim;
    LET $wrong = fn::mail_search_failed({ items: [{ content: $c3, reason: "timeout" }], claim: <string> rand::uuid::v7() });
    LET $once = fn::mail_search_failed({ items: [{ content: $c3, reason: "timeout" }], claim: $claim });
    LET $delayed = (SELECT state, attempts, failure, lease_until, claim FROM ONLY $id);
    UPDATE $id SET attempts = 3, lease_until = time::now() - 1s;
    LET $final = fn::mail_search_failed({ items: [{ content: $c3, reason: "unreadable" }] });
    LET $failed = (SELECT state, failure, lease_until FROM ONLY $id);
    LET $again = fn::mail_search_failed({ items: [{ content: $c3, reason: "unreadable" }] });
    RETURN $wrong.data == { marked: 0, skipped: [{ content: type::record($c3), code: "MAIL_SEARCH_INDEX_BUSY" }] }
        AND $once.data == { marked: 1, skipped: [] }
        AND $delayed.state == "pending" AND $delayed.attempts == 2 AND $delayed.failure == "timeout" AND $delayed.claim IS NONE AND $delayed.lease_until > time::now() + 9m
        AND $final.data.marked == 1 AND $failed == { state: "failed", failure: "unreadable", lease_until: NONE }
        AND $again.data.skipped == [{ content: type::record($c3), code: "MAIL_CONTENT_STATE_INVALID" }]
        AND fn::mail_search_failed({ items: [{ content: $c3, reason: "Pas un mot" }] }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_index_coherent(fn::essai_id("jean"));
};

-- test: réservé trois fois sans écriture ni échec noté (nœud arrêté) : failed à la réservation suivante
-- en tant que: worker
{
    LET $c5 = fn::essai_id("c5");
    LET $id = type::record("mail_search_doc", record::id(type::record($c5)));
    UPDATE $id SET attempts = 3, lease_until = time::now() - 1s, claim = "ancien";
    LET $items = fn::mail_search_pending({ version: 3, limit: 500 }).data.items;
    RETURN array::all($items.content, |$c| $c != type::record($c5)) AND (SELECT * FROM ONLY $id).{ state, failure, claim } == { state: "failed", failure: "attempts", claim: NONE };
};

-- test: l'exploitation de l'installation ne lit ni l'état d'un compte ni les documents de l'index, et ne réindexe pas (compte de service, session système)
-- en tant que: plateforme
RETURN fn::mail_search_status({ account: fn::essai_id("jean") }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
    AND count(SELECT id FROM mail_search_doc) == 0
    AND fn::mail_search_reindex({ below_version: 2 }).error.code == "MAIL_PERMISSION_DENIED";

-- test: réindexation : documents indexés ou en échec d'une version plus basse remis à pending, par lots ; compte absent
-- en tant que: worker
{
    LET $one = fn::mail_search_reindex({ below_version: 2, account: fn::essai_id("jean"), limit: 1 });
    LET $rest = fn::mail_search_reindex({ below_version: 2, account: fn::essai_id("jean") });
    LET $none = fn::mail_search_reindex({ below_version: 2 });
    RETURN $one.data == { marked: 1, next: true } AND $rest.data == { marked: 2, next: false }
        AND $none.data == { marked: 1, next: false }
        AND fn::mail_search_reindex({ below_version: 2, account: "mail_account:absent" }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_search_reindex({ below_version: 0 }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: après la réindexation, compteurs égaux au contenu réel ; plus aucun document indexé ni en échec sous la version 2
{
    RETURN fn::essai_index_coherent(fn::essai_id("jean")) AND fn::essai_index_coherent(fn::essai_id("marie"))
        AND count(SELECT id FROM mail_search_doc WHERE state IN ["indexed", "failed"] AND version < 2) == 0;
};

-- préparation: messages de Recherche et de marie effacés, contenus libérés retirés (documents avec eux), puis cinq messages réinscrits (UID 6 à 10), quatre indexés à la version 1
{
    LET $jean = fn::essai_id("jean");
    LET $box = fn::essai_id("recherche");
    fn::mail_message_expunge({ mailbox: $box, all: true });
    fn::mail_message_expunge({ mailbox: fn::essai_id("marie_inbox"), all: true });
    fn::mail_content_expire({ limit: 1000 });
    LET $c1 = fn::essai_message($jean, $box, { seen: true });
    LET $c2 = fn::essai_message($jean, $box, {});
    LET $c3 = fn::essai_message($jean, $box, { flagged: true });
    LET $c4 = fn::essai_message($jean, $box, {});
    LET $c5 = fn::essai_message($jean, $box, {});
    LET $cm = fn::essai_message(fn::essai_id("marie"), fn::essai_id("marie_inbox"), {});
    fn::essai_indexer($c1, ["facture", "avril", "dupont"]);
    fn::essai_indexer($c2, ["devis", "chantier"]);
    fn::essai_indexer($c3, ["facture", "chantier"]);
    fn::essai_indexer($c5, ["rapport"]);
    fn::mail_search_index_write({ items: [{ content: $cm, version: 1, terms: string::concat(fn::essai_jeton($jean, "facture"), " ", fn::essai_jeton(fn::essai_id("marie"), "facture")) }] });
    UPDATE passe:ids SET c1 = $c1, c2 = $c2, c3 = $c3, c4 = $c4, c5 = $c5, cm = $cm;
};

-- ============================================================================
-- Recherche par l'index
-- ============================================================================

-- test: contenus retirés : leurs documents partent avec eux ; compteurs égaux au contenu réel
RETURN count(SELECT id FROM mail_search_doc WHERE content IS NONE) == 0
    AND count(SELECT id FROM mail_search_doc WHERE !record::exists(content)) == 0
    AND fn::essai_index_coherent(fn::essai_id("jean")) AND fn::essai_index_coherent(fn::essai_id("marie"));

-- test: feuille text : jeton présent, absent, conjonction, disjonction ; contenu pas encore indexé (UID 9) rendu dans unindexed ; jamais un message d'un autre compte
-- en tant que: jean
{
    LET $jean = fn::essai_id("jean");
    LET $box = fn::essai_id("recherche");
    LET $t = |$word: string| fn::essai_jeton($jean, $word);
    LET $find = |$criteria: any| fn::mail_message_search({ mailbox: $box, criteria: $criteria, text_version: 1 }).data;
    RETURN $find([{ op: "text", terms: [[$t("facture")]] }]) == { uids: [6, 8, 9], scanned: 3, next_uid: NONE, unindexed: [9] }
        AND ($find([{ op: "text", terms: [[$t("facture")], [$t("chantier")]] }])).{ uids, unindexed } == { uids: [8, 9], unindexed: [9] }
        AND ($find([{ op: "text", terms: [[$t("facture"), $t("devis")]] }])).uids == [6, 7, 8, 9]
        AND ($find([{ op: "text", terms: [[$t("absent")]] }])).{ uids, unindexed } == { uids: [9], unindexed: [9] }
        AND ($find([{ op: "text", terms: [[fn::essai_jeton(fn::essai_id("marie"), "facture")]] }])).uids == [9];
};

-- test: feuille text avec d'autres critères : drapeaux (conjonction de tête : candidats lus par identifiants s'ils sont épars, sinon fenêtres), not, or, plages d'UID ; feuilles text seules : rendues sans lire les messages
-- en tant que: jean
{
    LET $jean = fn::essai_id("jean");
    LET $box = fn::essai_id("recherche");
    LET $facture = { op: "text", terms: [[fn::essai_jeton($jean, "facture")]] };
    LET $find = |$criteria: any, $extra: object| fn::mail_message_search(object::extend({ mailbox: $box, criteria: $criteria, text_version: 1 }, $extra)).data;
    RETURN $find([$facture, { op: "flag", name: "seen" }, { op: "and", count: 2 }], {}) == { uids: [6], scanned: 5, next_uid: NONE, unindexed: [] }
        AND $find([{ op: "text", terms: [[fn::essai_jeton($jean, "avril")]] }, { op: "flag", name: "seen" }, { op: "and", count: 2 }], {}) == { uids: [6], scanned: 2, next_uid: NONE, unindexed: [] }
        AND ($find([{ op: "flag", name: "seen" }, { op: "not" }, $facture, { op: "and", count: 2 }], {})).{ uids, unindexed } == { uids: [8, 9], unindexed: [9] }
        AND $find([$facture, { op: "not" }], {}) == { uids: [7, 9, 10], scanned: 5, next_uid: NONE, unindexed: [9] }
        AND ($find([$facture, { op: "flag", name: "flagged" }, { op: "or", count: 2 }], {})).{ uids, unindexed } == { uids: [6, 8, 9], unindexed: [9] }
        AND ($find([$facture, { op: "not" }, { op: "flag", name: "flagged" }, { op: "or", count: 2 }], {})).{ uids, unindexed } == { uids: [7, 8, 9, 10], unindexed: [9] }
        AND ($find([$facture], { uid_min: 7 })).uids == [8, 9]
        AND $find([$facture], { uid_min: 6, uid_max: 8 }) == { uids: [6, 8], scanned: 2, next_uid: NONE, unindexed: [] }
        AND ($find([$facture, { op: "uid", ranges: [{ min: 8, max: 10 }] }, { op: "and", count: 2 }], {})).uids == [8, 9];
};

-- test: feuille text à une autre version : aucun contenu indexé à cette version, tous rendus dans unindexed ; version exigée ; feuille refusée
-- en tant que: jean
{
    LET $box = fn::essai_id("recherche");
    LET $facture = { op: "text", terms: [[fn::essai_jeton(fn::essai_id("jean"), "facture")]] };
    LET $leaf = |$node: object| fn::mail_message_search({ mailbox: $box, criteria: [$node], text_version: 1 }).error.code;
    RETURN fn::mail_message_search({ mailbox: $box, criteria: [$facture], text_version: 2 }).data.{ uids, unindexed } == { uids: [6, 7, 8, 9, 10], unindexed: [6, 7, 8, 9, 10] }
        AND fn::mail_message_search({ mailbox: $box, criteria: [$facture] }).error.{ code, details } == { code: "MAIL_INVALID_PARAMETERS", details: { fields: { text_version: ["CORE_VALIDATION_REQUIRED"] } } }
        AND $leaf({ op: "text", terms: [] }) == "MAIL_INVALID_PARAMETERS"
        AND $leaf({ op: "text", terms: [[]] }) == "MAIL_INVALID_PARAMETERS"
        AND $leaf({ op: "text", terms: [["ABCDEFGHIJKLMNOP"]] }) == "MAIL_INVALID_PARAMETERS"
        AND $leaf({ op: "text", terms: [(<array> (0..17)).map(|$n| "abcdefghijklmnop")] }) == "MAIL_INVALID_PARAMETERS"
        AND $leaf({ op: "text", terms: (<array> (0..33)).map(|$n| ["abcdefghijklmnop"]) }) == "MAIL_INVALID_PARAMETERS"
        AND $leaf({ op: "text", terms: [["abcdefghijklmnop"]], value: "x" }) == "MAIL_INVALID_PARAMETERS";
};

-- test: copie et déplacement : aucun document nouveau ; messages du document tenus ; recherche dans le dossier cible
-- en tant que: jean
{
    LET $jean = fn::essai_id("jean");
    LET $box = fn::essai_id("recherche");
    LET $docs = count(SELECT id FROM mail_search_doc);
    LET $copied = fn::mail_message_copy({ mailbox: $box, uids: [6], target: fn::essai_id("jean_archive") });
    LET $moved = fn::mail_message_move({ mailbox: $box, uids: [7], target: fn::essai_id("jean_trash") });
    LET $find = |$mailbox: string, $word: string| fn::mail_message_search({ mailbox: $mailbox, criteria: [{ op: "text", terms: [[fn::essai_jeton($jean, $word)]] }], text_version: 1 }).data.uids;
    LET $doc = (SELECT VALUE messages FROM ONLY type::record("mail_search_doc", record::id(type::record(fn::essai_id("c1")))));
    RETURN $copied.ok AND $moved.ok AND count(SELECT id FROM mail_search_doc) == $docs AND array::len($doc) == 2
        AND $find(fn::essai_id("jean_archive"), "avril") == [1]
        AND $find(fn::essai_id("jean_trash"), "devis") == [1]
        AND $find($box, "devis") == [9]
        AND $find($box, "avril") == [6, 9];
};

-- test: compteurs et messages des documents égaux au contenu réel après copie et déplacement
RETURN fn::essai_index_coherent(fn::essai_id("jean")) AND fn::essai_index_coherent(fn::essai_id("marie"));

-- test: documents de l'index : le titulaire lit les siens ; un autre membre et l'administrateur n'en lisent aucun
-- en tant que: marie
RETURN count(SELECT id FROM mail_search_doc) == count(SELECT id FROM mail_search_doc WHERE owner = auth_identity:marie)
    AND count(SELECT id FROM mail_search_doc WHERE account = type::record(fn::essai_id("jean"))) == 0
    AND fn::mail_message_search({ mailbox: fn::essai_id("recherche"), criteria: [{ op: "all" }] }).error.code == "MAIL_MAILBOX_NOT_FOUND";

-- test: documents de l'index : l'administrateur n'en lit aucun, ne réserve ni n'écrit rien
-- en tant que: admin
RETURN count(SELECT id FROM mail_search_doc) == 0
    AND fn::mail_search_pending({ version: 1 }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_search_index_write({ items: [{ content: fn::essai_id("c4"), version: 1, terms: "abcdefghijklmnop" }] }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_search_failed({ items: [{ content: fn::essai_id("c4"), reason: "timeout" }] }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_search_reindex({ below_version: 2 }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_search_key_set({ account: fn::essai_id("marie"), sealed: "enc:v2:files-1:QUJD", key_id: "files-1" }).error.code == "MAIL_PERMISSION_DENIED";

-- test: autre organisation : aucun document, aucune écriture
-- en tant que: autre
RETURN count(SELECT id FROM mail_search_doc) == 0
    AND fn::mail_search_reindex({ below_version: 2 }).error.code == "MAIL_PERMISSION_DENIED";

-- test: titulaire : il lit ses documents, n'en écrit aucun (ni par les fonctions du worker, ni directement)
-- en tant que: jean
{
    LET $id = type::record("mail_search_doc", record::id(type::record(fn::essai_id("c4"))));
    UPDATE $id SET terms = "abcdefghijklmnop", state = "indexed", version = 1;
    RETURN count(SELECT id FROM mail_search_doc) == count(SELECT id FROM mail_search_doc WHERE owner = auth_identity:jean) AND count(SELECT id FROM mail_search_doc) > 0
        AND (SELECT * FROM ONLY $id).{ state, terms } == { state: "pending", terms: "" }
        AND fn::mail_search_index_write({ items: [{ content: fn::essai_id("c4"), version: 1, terms: "abcdefghijklmnop" }] }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_search_pending({ version: 1 }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_search_failed({ items: [{ content: fn::essai_id("c4"), reason: "timeout" }] }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_search_reindex({ below_version: 2 }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_search_status({ account: fn::essai_id("jean") }).ok;
};

-- test: compte de service : il lit tous les documents et l'état de tout compte
-- en tant que: worker
RETURN count(SELECT id FROM mail_search_doc) == count(SELECT id FROM mail_content)
    AND fn::mail_search_status({ account: fn::essai_id("marie") }).ok;

-- ============================================================================
-- Gardes et fonctions internes
-- ============================================================================

-- test: garde : un document ne se crée pas directement (contenu sans document, ou second document)
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
CREATE type::record("mail_search_doc", "forge") CONTENT { tenant: auth_organization:alpha, account: type::record(fn::essai_id("jean")), owner: auth_identity:jean,
    content: type::record(fn::essai_id("c4")), protection: "platform", size: 100 };

-- test: garde : un document ne se retire pas tant que son contenu existe
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
DELETE type::record("mail_search_doc", record::id(type::record(fn::essai_id("c4"))));

-- test: garde : un document d'un contenu platform n'est jamais skipped
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
UPDATE type::record("mail_search_doc", record::id(type::record(fn::essai_id("c4")))) SET state = "skipped";

-- test: garde : un document indexed porte une version
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
UPDATE type::record("mail_search_doc", record::id(type::record(fn::essai_id("c4")))) SET state = "indexed";

-- test: garde : un document de contenu non platform ne devient jamais indexé
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
UPDATE type::record("mail_search_doc", record::id(type::record(fn::essai_id("protege")))) SET state = "indexed", version = 1;

-- test: fonctions internes : contrôle des éléments et des lots, refus d'une écriture, contenus et UID, ensembles, candidats
{
    LET $jean = type::record(fn::essai_id("jean"));
    LET $box = type::record(fn::essai_id("recherche"));
    LET $now = time::now();
    LET $facture = fn::essai_jeton(<string> $jean, "facture");
    LET $chantier = fn::essai_jeton(<string> $jean, "chantier");
    LET $sets = { found: [[6, 8], [8]], unindexed: [9] };
    RETURN fn::mail_search_item_check("write", { content: "mail_content:x", version: 1, terms: "abcdefghijklmnop" }).valid
        AND !fn::mail_search_item_check("write", { content: "mail_content:x", version: 1, terms: "x" }).valid
        AND fn::mail_search_item_check("failed", { content: "mail_content:x", reason: "timeout" }).valid
        AND !fn::mail_search_batch_report({ items: [] }, "write").valid
        AND fn::mail_search_batch_report({ items: [{ content: "mail_content:x", reason: "timeout" }], claim: <string> rand::uuid::v7() }, "failed").valid
        AND fn::mail_search_doc_refusal(NONE, 1, NONE, $now) == "MAIL_CONTENT_NOT_FOUND"
        AND fn::mail_search_doc_refusal({ protection: "platform", version: 2, claim: NONE, lease_until: NONE }, 1, NONE, $now) == "MAIL_SEARCH_VERSION_STALE"
        AND fn::mail_search_doc_refusal({ protection: "platform", version: 1, claim: "a", lease_until: $now + 1m }, 1, "b", $now) == "MAIL_SEARCH_INDEX_BUSY"
        AND fn::mail_search_doc_refusal({ protection: "platform", version: 1, claim: "a", lease_until: $now - 1m }, 1, NONE, $now) IS NONE
        AND array::sort::asc(fn::mail_search_uids(fn::mail_search_contents($jean, [[$facture]], 1), $box, 1, 100)) == [6, 8]
        AND fn::mail_search_uids(fn::mail_search_contents($jean, [[$facture], [$chantier]], 1), $box, 1, 100) == [8]
        AND fn::mail_search_uids(fn::mail_search_contents($jean, [[$facture]], 1), $box, 7, 100) == [8]
        AND fn::mail_search_uids(fn::mail_search_unindexed($jean, 1), $box, 1, 100) == [9]
        AND array::sort::asc(fn::mail_search_text_sets({ id: $box, account: $jean }, [{ op: "text", terms: [[$facture]] }], 1, 1, 100).found[0]) == [6, 8]
        AND fn::mail_search_text_sets({ id: $box, account: $jean }, [{ op: "text", terms: [[$facture]] }], 1, 1, 100).unindexed == [9]
        AND fn::mail_search_text_candidates([{ op: "text", terms: [] }], $sets) == { candidates: [6, 8, 9], unindexed: [9], pure: true }
        AND fn::mail_search_text_candidates([{ op: "text", terms: [] }, { op: "text", terms: [] }, { op: "and", count: 2 }], $sets) == { candidates: [8, 9], unindexed: [9], pure: true }
        AND fn::mail_search_text_candidates([{ op: "text", terms: [] }, { op: "flag", name: "seen" }, { op: "and", count: 2 }], $sets) == { candidates: [6, 8, 9], unindexed: [9], pure: false }
        AND fn::mail_search_text_candidates([{ op: "flag", name: "seen" }, { op: "text", terms: [] }, { op: "not" }, { op: "and", count: 2 }], $sets) IS NONE
        AND fn::mail_search_text_candidates([{ op: "text", terms: [] }, { op: "flag", name: "seen" }, { op: "or", count: 2 }], $sets) IS NONE
        AND fn::mail_search_match([{ op: "text", terms: [] }, { op: "not" }], [{ uid: 6 }, { uid: 7 }, { uid: 8 }, { uid: 9 }], { found: [[6, 8]], unindexed: [9] }) == { uids: [7, 9], unindexed: [9] };
};

-- ============================================================================
-- Écritures filtrées par les permissions (en dernier : permissions redéfinies)
-- ============================================================================

-- préparation: écritures des documents et de la clé de recherche filtrées par les permissions (lectures gardées)
{
    DEFINE TABLE OVERWRITE mail_search_doc TYPE NORMAL SCHEMAFULL PERMISSIONS FOR select FULL FOR create, update, delete NONE;
    DEFINE FIELD OVERWRITE search_key ON TABLE mail_account TYPE option<{ sealed: string, key_id: string, created_at: datetime }> PERMISSIONS FOR update NONE;
};

-- test: écritures filtrées : erreur explicite, rien d'écrit
-- en tant que: worker
{
    LET $c4 = fn::essai_id("c4");
    LET $claim = fn::mail_search_pending({ version: 1 }).data;
    LET $results = [
        fn::mail_search_index_write({ items: [{ content: $c4, version: 1, terms: "abcdefghijklmnop" }] }),
        fn::mail_search_failed({ items: [{ content: $c4, reason: "timeout" }] }),
        fn::mail_search_key_set({ account: fn::essai_id("marie"), sealed: "enc:v2:files-1:QUJD", key_id: "files-1" })
    ];
    RETURN $claim.items == [] AND $results.map(|$r| $r.error.{ code, details }) == [
            { code: "MAIL_WRITE_FORBIDDEN", details: { table: "mail_search_doc" } }, { code: "MAIL_WRITE_FORBIDDEN", details: { table: "mail_search_doc" } },
            { code: "MAIL_WRITE_FORBIDDEN", details: { table: "mail_account" } }
        ]
        AND (SELECT VALUE state FROM ONLY type::record("mail_search_doc", record::id(type::record($c4)))) == "pending";
};

-- test: réindexation filtrée : erreur explicite
-- en tant que: worker
RETURN fn::mail_search_reindex({ below_version: 1000 }).error.{ code, details } == { code: "MAIL_WRITE_FORBIDDEN", details: { table: "mail_search_doc" } };
