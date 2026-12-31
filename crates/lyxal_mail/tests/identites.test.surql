-- lyxal-test: assertions
-- Identités d'envoi (RFC 8621 §6, sous-lot 12f) : identités automatiques tenues par les adresses et les
-- alias, ajout, modification et retrait par la personne, états et changements, isolement, purge.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "mail.send", "auth.member.read", "auth.organization.settings.manage"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["mail.mailbox.access", "mail.send"] }
-- identité marie: { "id": "auth_session:marie", "pv": 1, "permissions": ["mail.send"] }
-- identité paul: { "id": "auth_session:paul", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "mail.send", "auth.member.read", "auth.organization.settings.manage"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["mail.worker", "storage.worker"] }
-- identité relais: { "id": "auth_session:relais", "pv": 1, "permissions": ["mail.relay", "storage.worker"] }
-- identité plateforme: { "id": "auth_session:plateforme", "pv": 1, "permissions": ["mail.installation.manage"] }

-- préparation: organisations alpha et beta, identités et sessions lyxal_auth, domaines vérifiés, table de passage
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $person IN [["admin", "alpha"], ["jean", "alpha"], ["marie", "alpha"], ["paul", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test") } };
        RELATE $identity->auth_member_of->$organization;
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    FOR $name IN ["worker", "relais", "plateforme"] {
        CREATE type::record("auth_identity", $name) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($name, "@lyxal.test") } };
        CREATE type::record("auth_session", $name) CONTENT { identity: type::record("auth_identity", $name), idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_organization_domain:alpha CONTENT { organization: auth_organization:alpha, domain: "alpha.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    CREATE auth_organization_domain:beta CONTENT { organization: auth_organization:beta, domain: "beta.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- préparation: domaines, comptes de jean, marie et paul (alpha) et d'autre (beta), alias equipe (jean écrit en son nom) et direction, expéditeur des modules noreply, buckets chiffrés du courrier
{
    LET $domain = fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" }).data.id;
    LET $domain_beta = fn::mail_domain_create({ auth_domain: "auth_organization_domain:beta" }).data.id;
    LET $jean = fn::mail_account_create({ identity: "auth_identity:jean", domain: <string> $domain, local_part: "jean" }).data.account.id;
    LET $marie = fn::mail_account_create({ identity: "auth_identity:marie", domain: <string> $domain, local_part: "marie" }).data.account.id;
    LET $paul = fn::mail_account_create({ identity: "auth_identity:paul", domain: <string> $domain, local_part: "paul" }).data.account.id;
    LET $autre = fn::mail_account_create({ identity: "auth_identity:autre", domain: <string> $domain_beta, local_part: "autre" }).data.account.id;
    LET $equipe = fn::mail_address_create({ domain: <string> $domain, local_part: "equipe", kind: "alias", targets: [<string> $jean, <string> $marie], senders: [<string> $jean] }).data.id;
    LET $direction = fn::mail_address_create({ domain: <string> $domain, local_part: "direction", kind: "alias", targets: [<string> $marie] }).data.id;
    fn::mail_domain_update({ domain: <string> $domain, module_senders: ["noreply"] });
    fn::storage_bucket_create({ tenant: "auth_organization:alpha", name: "lyxal-mail", encrypted: true, emit_events: false });
    fn::storage_bucket_create({ tenant: "auth_organization:beta", name: "lyxal-mail", encrypted: true, emit_events: false });
    CREATE passe:ids CONTENT {
        domain: <string> $domain, domain_beta: <string> $domain_beta, equipe: <string> $equipe, direction: <string> $direction,
        jean: <string> $jean, marie: <string> $marie, paul: <string> $paul, autre: <string> $autre
    };
    DEFINE FUNCTION OVERWRITE fn::essai_id($name: string) -> string { RETURN (SELECT * FROM ONLY passe:ids)[$name]; };
    DEFINE FUNCTION OVERWRITE fn::essai_garder($name: string, $value: any) -> any { UPSERT passe:ids MERGE object::from_entries([[$name, $value]]); RETURN $value; };
};

-- préparation: aides d'essai : fichier écrit à la clé d'un envoi, clôture, envoi d'un module prêt en file, échéancier recalculé, événements d'envoi
{
    -- Fichier chiffré écrit par lyxal_storage à la clé d'un envoi (session de l'essai : système)
    DEFINE FUNCTION OVERWRITE fn::essai_fichier($submission: string) -> string {
        LET $row = (SELECT tenant, content FROM ONLY type::record($submission));
        LET $bucket = (SELECT VALUE id FROM ONLY storage_bucket WHERE tenant = $row.tenant AND name = "lyxal-mail" LIMIT 1);
        LET $object = fn::storage_object_begin({ bucket: <string> $bucket, key: $row.content.key, filename: "message.eml", declared_size: $row.content.size }).data;
        fn::storage_object_commit({ object: <string> $object.id, size: $row.content.size, content_type: "message/rfc822", blake3: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262", content_key: "enc:v2:essai-files-1:QUJD" });
        RETURN <string> $object.id;
    };
    -- Clôture d'un dépôt par la session système de l'hôte (fichier écrit puis destinataires en file)
    DEFINE FUNCTION OVERWRITE fn::essai_clore($submission: string) -> object {
        RETURN fn::mail_submission_commit({ submission: $submission, object: fn::essai_fichier($submission) });
    };
    -- Envoi d'un module (session système), clos : identifiant
    DEFINE FUNCTION OVERWRITE fn::essai_module($recipients: array) -> string {
        LET $begun = fn::mail_submission_begin({ origin: "module", from: "noreply@alpha.test", header_from: ["noreply@alpha.test"], recipients: $recipients, size: 100, client_reference: "job_42" });
        IF !$begun.ok { THROW $begun.error.code; };
        LET $closed = fn::essai_clore(<string> $begun.data.submission);
        IF !$closed.ok { THROW $closed.error.code; };
        RETURN <string> $begun.data.submission;
    };
    -- Échéancier tenu : clé de lecture (due_second) de chaque destinataire programmé, aucune pour les autres
    DEFINE FUNCTION OVERWRITE fn::essai_echeancier() -> bool {
        LET $scheduled = (SELECT next_attempt_at, due_second FROM mail_queue_recipient WHERE state = "scheduled");
        LET $others = (SELECT VALUE due_second FROM mail_queue_recipient WHERE state != "scheduled");
        RETURN $scheduled.all(|$r| $r.due_second == time::unix($r.next_attempt_at))
            AND $others.all(|$s| $s IS NONE);
    };
    DEFINE FUNCTION OVERWRITE fn::essai_evenements($kind: string) -> array {
        RETURN (SELECT VALUE payload FROM event_outbox WHERE event_type = $kind ORDER BY created_at);
    };
};

-- test: chaque adresse d'envoi a son identité automatique : adresse du compte, alias qui nomme le compte dans senders ; pas celui dont il est seulement destinataire
RETURN fn::mail_identity_list({ account: fn::essai_id("jean") }).data.identities.address == ["jean@alpha.test", "equipe@alpha.test"]
    AND fn::mail_identity_list({ account: fn::essai_id("marie") }).data.identities.address == ["marie@alpha.test"]
    AND array::all(SELECT VALUE automatic FROM mail_identity)
    AND fn::mail_jmap_states({ account: fn::essai_id("jean") }).data.identity == 2;

-- test: le titulaire lit ses identités, jamais celles d'un autre compte ; il ne les écrit pas lui-même
-- en tant que: jean
{
    LET $mine = fn::mail_identity_list({}).data;
    LET $other = fn::mail_identity_list({ account: fn::essai_id("marie") }).error.code;
    LET $first = $mine.identities[0].id;
    RETURN array::len($mine.identities) == 2 AND $mine.identities[0] == {
            id: $first, address: "jean@alpha.test", name: "", reply_to: [], bcc: [], text_signature: "", html_signature: "", automatic: true
        } AND $other == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_identity_create({ account: fn::essai_id("jean"), address: "jean@alpha.test" }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_identity_update({ account: fn::essai_id("jean"), identity: $first, name: "Jean" }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_identity_delete({ account: fn::essai_id("jean"), identity: $first }).error.code == "MAIL_PERMISSION_DENIED"
        AND (UPDATE mail_identity SET name = "direct") == [] AND (SELECT VALUE [account, identity] FROM mail_submission_state) == [[type::record(fn::essai_id("jean")), 2]]
        AND fn::mail_jmap_states({}).data.identity == 2 AND array::len(fn::mail_identity_changes({ since: 0 }).data.created) == 2;
};

-- test: l'administrateur de l'organisation ne lit pas les identités d'un compte
-- en tant que: admin
RETURN fn::mail_identity_list({ account: fn::essai_id("jean") }).ok == false AND (SELECT * FROM mail_identity) == [];

-- test: ajout : plusieurs identités pour une adresse, sous-adresse permise ; adresse d'un autre, étoile ou extérieure refusée
{
    LET $account = fn::essai_id("jean");
    LET $made = fn::mail_identity_create({ account: $account, if_state: 2, address: "Jean@Alpha.test", name: "Jean, ventes", reply_to: [{ name: "Ventes", email: "ventes@alpha.test" }], bcc: [{ email: "archive@alpha.test" }], text_signature: "--\nJean", html_signature: "<p>Jean</p>" });
    fn::essai_garder("ventes", $made.data.identity.id);
    LET $sub = fn::mail_identity_create({ account: $account, address: "equipe+devis@alpha.test" });
    fn::essai_garder("devis", $sub.data.identity.id);
    LET $refused = |$address: string| fn::mail_identity_create({ account: $account, address: $address }).error.code;
    RETURN $made.data.old_state == 2 AND $made.data.new_state == 3 AND $made.data.identity.address == "jean@alpha.test" AND !$made.data.identity.automatic
        AND $made.data.identity.reply_to == [{ name: "Ventes", email: "ventes@alpha.test" }] AND $made.data.identity.bcc == [{ email: "archive@alpha.test" }]
        AND $sub.ok AND $refused("marie@alpha.test") == "MAIL_SENDER_FORBIDDEN" AND $refused("x@ailleurs.test") == "MAIL_SENDER_FORBIDDEN"
        AND $refused("*@alpha.test") IN ["MAIL_SENDER_FORBIDDEN", "MAIL_INVALID_PARAMETERS"]
        AND fn::mail_identity_create({ account: $account, if_state: 2, address: "jean@alpha.test" }).error.code == "MAIL_STATE_MISMATCH"
        AND fn::mail_identity_create({ account: $account, address: "jean@alpha.test", reply_to: [{ email: "pas une adresse" }] }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_identity_create({ account: $account, address: "jean@alpha.test", text_signature: string::repeat("a", 65537) }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: modification : champs donnés seulement, liste vidée ; identité d'un autre compte comme un inconnu
{
    LET $account = fn::essai_id("jean");
    LET $done = fn::mail_identity_update({ account: $account, identity: fn::essai_id("ventes"), name: "Jean", bcc: [] }).data;
    LET $other = fn::mail_identity_list({ account: fn::essai_id("marie") }).data.identities[0].id;
    RETURN $done.identity.name == "Jean" AND $done.identity.bcc == [] AND $done.identity.text_signature == "--\nJean" AND $done.new_state == $done.old_state + 1
        AND fn::mail_identity_update({ account: $account, identity: $other, name: "X" }).error.code == "MAIL_IDENTITY_NOT_FOUND"
        AND fn::mail_identity_delete({ account: $account, identity: $other }).error.code == "MAIL_IDENTITY_NOT_FOUND"
        AND fn::mail_identity_list({ account: $account, identities: [$other, fn::essai_id("ventes"), "inconnue"] }).data.missing == [$other, "inconnue"]
        AND fn::mail_identity_find(type::record($account), $other) IS NONE;
};

-- test: alias retiré à la personne : son identité automatique et celles de ses sous-adresses sont détruites, les autres restent
{
    LET $account = fn::essai_id("jean");
    LET $since = fn::mail_jmap_states({ account: $account }).data.identity;
    LET $equipe = fn::mail_identity_list({ account: $account }).data.identities[1].id;
    fn::mail_address_update({ address: fn::essai_id("equipe"), senders: [] });
    LET $changes = fn::mail_identity_changes({ account: $account, since: $since }).data;
    RETURN array::sort($changes.destroyed) == array::sort([$equipe, fn::essai_id("devis")]) AND $changes.created == [] AND $changes.updated == []
        AND $changes.state == $since + 2 AND !$changes.more
        AND fn::mail_identity_list({ account: $account }).data.identities.address == ["jean@alpha.test", "jean@alpha.test"];
};

-- test: alias rendu, puis suspendu : identité neuve, puis détruite ; créée et détruite depuis un état, elle n'est pas rendue
{
    LET $account = fn::essai_id("jean");
    LET $since = fn::mail_jmap_states({ account: $account }).data.identity;
    fn::mail_address_update({ address: fn::essai_id("equipe"), senders: [$account] });
    LET $given = fn::mail_identity_changes({ account: $account, since: $since }).data;
    fn::mail_address_update({ address: fn::essai_id("equipe"), state: "disabled" });
    LET $gone = fn::mail_identity_changes({ account: $account, since: $since }).data;
    LET $later = fn::mail_identity_changes({ account: $account, since: $since + 1 }).data;
    fn::mail_address_update({ address: fn::essai_id("equipe"), state: "active" });
    RETURN array::len($given.created) == 1 AND $gone.created == [] AND $gone.destroyed == [] AND $gone.state == $since + 2
        AND $later.destroyed == $given.created;
};

-- test: une écriture d'adresse sans effet sur les droits ne change aucune identité
{
    LET $before_state = fn::mail_jmap_states({ account: fn::essai_id("jean") }).data.identity;
    fn::mail_address_update({ address: fn::essai_id("equipe"), targets: [fn::essai_id("marie")] });
    fn::mail_identity_sync(NONE, { kind: "trap", state: "active", address: "piege@alpha.test", senders: [] });
    RETURN fn::mail_jmap_states({ account: fn::essai_id("jean") }).data.identity == $before_state;
};

-- test: retrait : identité ajoutée seulement, une identité automatique reste
{
    LET $account = fn::essai_id("jean");
    LET $automatic = fn::mail_identity_list({ account: $account }).data.identities[0].id;
    LET $done = fn::mail_identity_delete({ account: $account, identity: fn::essai_id("ventes") }).data;
    RETURN fn::mail_identity_delete({ account: $account, identity: $automatic }).error.code == "MAIL_IDENTITY_PROTECTED"
        AND $done.destroyed AND fn::mail_identity_changes({ account: $account, since: $done.old_state }).data.destroyed == [fn::essai_id("ventes")]
        AND fn::mail_identity_delete({ account: $account, identity: fn::essai_id("ventes") }).error.code == "MAIL_IDENTITY_NOT_FOUND"
        AND fn::mail_identity_update({ account: $account, identity: fn::essai_id("ventes"), name: "X" }).error.code == "MAIL_IDENTITY_NOT_FOUND";
};

-- test: 50 identités ajoutées au plus par compte ; changements coupés entre deux numéros
{
    LET $account = fn::essai_id("marie");
    LET $since = fn::mail_jmap_states({ account: $account }).data.identity;
    FOR $rank IN 1..51 { fn::mail_identity_create({ account: $account, address: "marie@alpha.test", name: <string> $rank }); };
    LET $page = fn::mail_identity_changes({ account: $account, since: $since, limit: 20 }).data;
    LET $next = fn::mail_identity_changes({ account: $account, since: $page.state, base: $page.base, limit: 40 }).data;
    RETURN fn::mail_identity_create({ account: $account, address: "marie@alpha.test" }).error.code == "MAIL_IDENTITY_LIMIT_REACHED"
        AND array::len($page.created) == 20 AND $page.more AND $page.state == $since + 20 AND array::len($next.created) >= 30 AND !$next.more
        AND fn::mail_identity_changes({ account: $account, since: 9999 }).error.code == "MAIL_CHANGES_UNAVAILABLE";
};

-- test: identités retirées depuis 30 jours supprimées, états plus anciens refusés
{
    LET $account = fn::essai_id("jean");
    LET $since = fn::mail_jmap_states({ account: $account }).data.identity;
    UPDATE mail_identity SET destroyed_at = time::now() - 31d WHERE destroyed_at IS NOT NONE;
    LET $purged = fn::mail_queue_purge({}).data;
    RETURN $purged.identities == 4 AND fn::mail_identity_changes({ account: $account, since: 1 }).error.code == "MAIL_CHANGES_TOO_OLD"
        AND fn::mail_identity_changes({ account: $account, since: $since }).data.destroyed == [];
};

-- test: compte en suppression : ses identités sont détruites avec ses adresses, puis emportées avec lui
{
    LET $account = type::record(fn::essai_id("paul"));
    UPDATE $account SET state = "deleting";
    RETURN (SELECT VALUE destroyed_at IS NOT NONE FROM mail_identity WHERE account = $account) == [true];
};

-- test: règles internes : état d'un compte sans envoi, numéros, champs d'une identité
{
    LET $account = type::record(fn::essai_id("autre"));
    LET $holder = { tenant: auth_organization:beta, identity: auth_identity:autre };
    LET $state = fn::mail_jmap_type_state({ id: $account }, "submission");
    LET $made = fn::mail_identity_write($account, $holder, { address: "autre@beta.test" });
    RETURN $state == { state: 0, floor: 0 } AND fn::mail_jmap_type_state({ id: $account, states: { email: 7 }, changes_floor: 3 }, "email") == { state: 7, floor: 3 }
        AND fn::mail_submission_state_next($account, "submission") == 1 AND fn::mail_submission_state_next($account, "submission") == 2
        AND $made.modseq == 2 AND fn::mail_submission_state_key($account).submission == 2
        AND fn::mail_identity_view($made).address == "autre@beta.test"
        AND fn::mail_identity_address_check({ name: "A", email: "a@b.test" }).valid AND !fn::mail_identity_address_check({ name: "A" }).valid
        AND object::keys(fn::mail_identity_fields()) == ["bcc", "html_signature", "name", "reply_to", "text_signature"]
        AND fn::mail_sending_changes([], { account: $account, since: 0, base: 0, limit: 5, top: 2, bounds: [], language: "fr" }, 6).data.state == 2;
};
