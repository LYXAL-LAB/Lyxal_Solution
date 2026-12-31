-- lyxal-test: assertions
-- Envoi JMAP (EmailSubmission, RFC 8621 §7, sous-lot 12f) : dépôt, état, annulation (même règle que
-- undoStatus), départ différé et droit relu à son départ, résultats, changements, historique, purge.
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
-- préparation: message inscrit dans la boîte de réception d'un compte
{
    DEFINE FUNCTION OVERWRITE fn::essai_contenu($account: string, $size: int) -> string {
        LET $tenant = (SELECT VALUE tenant FROM ONLY type::record($account));
        LET $existing = (SELECT VALUE id FROM ONLY storage_bucket WHERE tenant = $tenant AND name = "lyxal-mail" LIMIT 1);
        LET $bucket = $existing ?? NONE;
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
};

-- préparation: jean a mail.send par un rôle (relu au départ d'un différé), un brouillon, un message de marie, aides d'envoi
{
    CREATE auth_role:courrier CONTENT { tenant: auth_organization:alpha, scope: "organization", key: "courrier", name: "Courrier" };
    RELATE auth_role:courrier->auth_role_grants->auth_permission:⟨mail.send⟩;
    LET $member = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:jean LIMIT 1);
    RELATE $member->auth_has_role->auth_role:courrier;
    FOR $name IN ["jean", "marie"] {
        LET $box = (SELECT VALUE <string> id FROM ONLY mail_mailbox WHERE account = type::record(fn::essai_id($name)) AND role = "drafts" LIMIT 1);
        LET $made = fn::essai_message(fn::essai_id($name), $box, {});
        IF !$made.ok { THROW $made.error.code; };
        fn::essai_garder(string::concat("email_", $name), $made.data.email_id);
        fn::essai_garder(string::concat("fil_", $name), <string> $made.data.thread);
        fn::essai_garder(string::concat("identite_", $name), fn::mail_identity_list({ account: fn::essai_id($name) }).data.identities[0].id);
    };
    -- Dépôt JMAP de jean : paramètres de fn::mail_submission_begin
    DEFINE FUNCTION OVERWRITE fn::essai_demande($jmap: object, $extra: object) -> object {
        RETURN object::extend({
            from: "jean@alpha.test", header_from: ["jean@alpha.test"], size: 100, recipients: [{ address: "a@ailleurs.test", notify: ["failure"], orcpt: "rfc822;a@ailleurs.test" }, { address: "marie@alpha.test" }],
            jmap: object::extend({ email_id: fn::essai_id("email_jean"), sender_identity: fn::essai_id("identite_jean"), from: $extra.header_from ?? ["jean@alpha.test"] }, $jmap)
        }, $extra);
    };
    -- Dépôt JMAP clos par la session système : identifiant
    DEFINE FUNCTION OVERWRITE fn::essai_depot($name: string, $jmap: object) -> string {
        LET $begun = fn::mail_submission_begin(fn::essai_demande($jmap, {}));
        IF !$begun.ok { THROW $begun.error.code; };
        fn::essai_garder($name, <string> $begun.data.submission);
        RETURN <string> $begun.data.submission;
    };
    DEFINE FUNCTION OVERWRITE fn::essai_refus($jmap: object, $extra: object) -> object { RETURN fn::mail_submission_begin(fn::essai_demande($jmap, $extra)).error; };
    DEFINE FUNCTION OVERWRITE fn::essai_vu($name: string) -> any {
        RETURN fn::mail_jmap_submission_list({ account: fn::essai_id("jean"), submissions: [fn::essai_id($name)] }).data.submissions[0];
    };
    DEFINE FUNCTION OVERWRITE fn::essai_etat() -> int { RETURN fn::mail_jmap_states({ account: fn::essai_id("jean") }).data.submission; };
    -- Fait partir maintenant un envoi différé, le réserve et le prépare
    DEFINE FUNCTION OVERWRITE fn::essai_partir($name: string) -> object {
        UPDATE mail_queue_recipient SET next_attempt_at = time::now() - 1s WHERE submission = type::record(fn::essai_id($name)) AND state = "scheduled";
        LET $claim = fn::mail_queue_claim({ node: "essai", limit: 500 }).data.claim;
        RETURN fn::mail_queue_prepare({ claim: $claim, submission: fn::essai_id($name), return_token: string::concat("abcdefghjkmnpqrstvwxyz", string::slice(string::replace(<string> rand::uuid::v4(), "-", ""), 0, 4)) });
    };
};

-- test: dépôt au nom de la personne : Email et identité du compte ; invisible avant la clôture
-- en tant que: jean
RETURN fn::essai_depot("un", { parameters: { RET: "HDRS", ENVID: "abc", SMTPUTF8: null } }) != NONE AND fn::mail_jmap_submission_list({}).data == { submissions: [], missing: [], state: 0 };

-- test: clôture : ifInState comparé, envoi visible, en attente, deux états rendus
{
    LET $object = fn::essai_fichier(fn::essai_id("un"));
    LET $stale = fn::mail_submission_commit({ submission: fn::essai_id("un"), object: $object, if_state: 7 }).error.code;
    LET $done = fn::mail_submission_commit({ submission: fn::essai_id("un"), object: $object, if_state: 0 }).data;
    LET $seen = fn::essai_vu("un");
    RETURN $stale == "MAIL_STATE_MISMATCH" AND $done.recipients == 2 AND $done.old_state == 0 AND $done.new_state == 1
        AND $seen.email_id == fn::essai_id("email_jean") AND $seen.thread == fn::essai_id("fil_jean") AND $seen.sender_identity == fn::essai_id("identite_jean")
        AND $seen.sender == "jean@alpha.test" AND $seen.parameters.ENVID == "abc" AND $seen.undo == "pending" AND $seen.recipient_count == 2
        AND $seen.send_at <= time::now() AND fn::mail_jmap_submission_changes({ account: fn::essai_id("jean"), since: 0 }).data.created == [string::split(fn::essai_id("un"), ":")[1]];
};

-- test: destinataires : adresse, NOTIFY et ORCPT rendus dans l'ordre du dépôt
RETURN fn::mail_jmap_submission_recipients({ account: fn::essai_id("jean"), submissions: [fn::essai_id("un")] }).data.submissions[0].recipients.map(|$r| [$r.address, $r.notify, $r.orcpt, $r.state])
    == [["a@ailleurs.test", ["failure"], "rfc822;a@ailleurs.test", "scheduled"], ["marie@alpha.test", NONE, NONE, "scheduled"]];

-- test: refus du dépôt : Email ou identité d'autrui ou inconnus, adresse de l'identité absente de From, départ mal demandé, autre origine
-- en tant que: jean
{
    RETURN fn::essai_refus({ email_id: fn::essai_id("email_marie") }, {}).code == "MAIL_MESSAGE_NOT_FOUND" AND fn::essai_refus({ email_id: "inconnu" }, {}).code == "MAIL_MESSAGE_NOT_FOUND"
        AND fn::essai_refus({ sender_identity: fn::essai_id("identite_marie") }, {}).code == "MAIL_IDENTITY_NOT_FOUND"
        AND fn::essai_refus({}, { from: "equipe@alpha.test", header_from: ["equipe@alpha.test"] }).details.refused == [1]
        AND fn::essai_refus({ from: ["equipe@alpha.test"] }, { header_from: ["equipe@alpha.test", "jean@alpha.test"] }).details.refused == [1]
        AND fn::essai_refus({ from: [] }, {}).code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_refus({ hold: { request: "for;2592001", seconds: 2592001 } }, {}).code == "MAIL_SEND_AT_INVALID"
        AND fn::essai_refus({ hold: { request: "until;x", until: time::now() + 31d } }, {}).code == "MAIL_SEND_AT_INVALID"
        AND fn::essai_refus({ hold: { request: "x" } }, {}).code == "MAIL_INVALID_PARAMETERS" AND fn::essai_refus({ hold: { request: "x", seconds: 1, until: time::now() } }, {}).code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_submission_begin(fn::essai_demande({}, { origin: "module" })).error.details.fields == { jmap: ["submission_only"] };
};

-- test: annulation par la personne, puis seconde annulation sans effet ; undoStatus dit canceled, rien ne part
{
    LET $opened = fn::essai_etat();
    LET $done = fn::mail_submission_cancel({ submission: fn::essai_id("un"), account: fn::essai_id("jean"), if_state: $opened });
    LET $again = fn::mail_submission_cancel({ submission: fn::essai_id("un"), account: fn::essai_id("jean") });
    RETURN $done.data == { canceled: 2, old_state: $opened, new_state: $opened + 1 } AND $again.data.canceled == 0 AND $again.data.new_state == $opened + 1
        AND fn::essai_vu("un").undo == "canceled" AND fn::mail_queue_claim({ node: "essai" }).data.items == []
        AND fn::mail_jmap_submission_changes({ account: fn::essai_id("jean"), since: $opened }).data.updated == [string::split(fn::essai_id("un"), ":")[1]];
};

-- test: dépôt « deux » au nom de jean
-- en tant que: jean
RETURN fn::essai_depot("deux", {}) != NONE;

-- préparation: envoi deux, clos
{ fn::essai_clore(fn::essai_id("deux")); };

-- test: réservé par le worker mais pas préparé : undoStatus dit pending et l'annulation réussit ; la préparation échoue ensuite, aucun résultat ne s'écrit
{
    LET $claimed = fn::mail_queue_claim({ node: "essai" }).data;
    LET $undo = fn::essai_vu("deux").undo;
    LET $done = fn::mail_submission_cancel({ submission: fn::essai_id("deux"), account: fn::essai_id("jean") });
    LET $prepared = fn::mail_queue_prepare({ claim: $claimed.claim, submission: fn::essai_id("deux"), return_token: "0123456789abcdefghjkmnpqrs" });
    LET $written = fn::mail_queue_complete({ claim: $claimed.claim, items: [{ recipient: <string> $claimed.items[0].recipient, outcome: "delivered", host: "mx.test", code: 250, enhanced: "2.0.0" }] });
    RETURN array::len($claimed.items) == 2 AND $undo == "pending" AND $done.data.canceled == 2 AND $prepared.error.code == "MAIL_SUBMISSION_STATE_INVALID"
        AND $written.error.code == "MAIL_QUEUE_CLAIM_LOST" AND (SELECT VALUE state FROM mail_queue_recipient WHERE submission = type::record(fn::essai_id("deux"))) == ["canceled", "canceled"];
};

-- test: dépôt « trois » au nom de jean
-- en tant que: jean
RETURN fn::essai_depot("trois", {}) != NONE;

-- préparation: envoi trois, clos
{ fn::essai_clore(fn::essai_id("trois")); };

-- test: préparé : undoStatus dit final et l'annulation est refusée, sans rien écrire ; les résultats avancent l'état un à un
{
    LET $claimed = fn::mail_queue_claim({ node: "essai" }).data;
    LET $first = fn::essai_etat();
    LET $prepared = fn::mail_queue_prepare({ claim: $claimed.claim, submission: fn::essai_id("trois"), return_token: "1123456789abcdefghjkmnpqrs" });
    LET $undo = fn::essai_vu("trois").undo;
    LET $refused = fn::mail_submission_cancel({ submission: fn::essai_id("trois"), account: fn::essai_id("jean") });
    LET $second = fn::essai_etat();
    fn::mail_queue_complete({ claim: $claimed.claim, items: [{ recipient: <string> $claimed.items[1].recipient, outcome: "delivered", host: "local", code: 250, enhanced: "2.1.5" }] });
    fn::mail_queue_fail({ claim: $claimed.claim, items: [{ recipient: <string> $claimed.items[0].recipient, permanent: false, stage: "rcpt", code: 450, enhanced: "4.2.0", text: "plus tard", host: "mx.test" }] });
    LET $rows = fn::mail_jmap_submission_recipients({ account: fn::essai_id("jean"), submissions: [fn::essai_id("trois")] }).data.submissions[0].recipients;
    RETURN $prepared.data.stopped == false AND $undo == "final" AND $refused.error.code == "MAIL_SUBMISSION_NOT_CANCELABLE" AND $second == $first + 1
        AND fn::essai_etat() == $second + 2 AND $rows.state == ["scheduled", "delivered"] AND $rows[0].code == 450 AND $rows[0].text == "plus tard"
        AND fn::mail_jmap_submission_changes({ account: fn::essai_id("jean"), since: $second }).data.updated == [string::split(fn::essai_id("trois"), ":")[1]];
};

-- test: fn::mail_submission_undo : une règle pour chaque état
RETURN fn::mail_submission_undo({ state: "queued" }) == "pending" AND fn::mail_submission_undo({ state: "queued", prepared_at: time::now() }) == "final"
    AND fn::mail_submission_undo({ state: "pending" }) == "final" AND fn::mail_submission_undo({ state: "done" }) == "final" AND fn::mail_submission_undo({ state: "done", canceled_at: time::now() }) == "canceled";

-- test: écriture directe de canceled_at sur un envoi préparé refusée par la garde
-- en tant que: jean
-- attendu-erreur: MAIL_SUBMISSION_NOT_CANCELABLE
UPDATE type::record(fn::essai_id("trois")) SET canceled_at = time::now();

-- test: envoi d'un autre compte : lecture, destinataires, annulation et retrait comme un inconnu
{
    LET $marie = fn::essai_id("marie");
    LET $id = fn::essai_id("trois");
    RETURN fn::mail_jmap_submission_list({ account: $marie, submissions: [$id] }).data.missing == [type::record($id)] AND fn::mail_jmap_submission_list({ account: $marie }).data.submissions == []
        AND fn::mail_jmap_submission_recipients({ account: $marie, submissions: [$id] }).data.submissions == [] AND fn::mail_jmap_submission_query({ account: $marie }).data.submissions == []
        AND fn::mail_submission_cancel({ submission: $id, account: $marie }).error.code == "MAIL_SUBMISSION_NOT_FOUND"
        AND fn::mail_jmap_submission_delete({ submission: $id, account: $marie }).error.code == "MAIL_SUBMISSION_NOT_FOUND"
        AND fn::mail_jmap_submission_find(type::record($marie), type::record($id)) IS NONE;
};

-- test: titulaire qui a la permission mail.send : envoi annoncé ouvert
-- en tant que: jean
RETURN fn::mail_account_scope({}).data.may_send == true;

-- test: titulaire sans la permission mail.send : compte lisible, envoi annoncé fermé
-- en tant que: paul
RETURN fn::mail_account_scope({}).ok AND fn::mail_account_scope({}).data.may_send == false;

-- test: un autre membre et l'administrateur ne lisent rien de l'historique de jean
-- en tant que: admin
RETURN fn::mail_jmap_submission_list({ account: fn::essai_id("jean") }).ok == false AND fn::mail_jmap_submission_query({ account: fn::essai_id("jean") }).ok == false
    AND fn::mail_jmap_submission_changes({ account: fn::essai_id("jean"), since: 0 }).ok == false;

-- test: dépôt SMTP et envoi d'un module : absents de l'historique, sans numéro
{
    LET $since = fn::essai_etat();
    LET $module = fn::essai_module([{ address: "a@ailleurs.test" }]);
    LET $row = (SELECT modseq, send_at, email_id FROM ONLY type::record($module));
    LET $canceled = fn::mail_submission_cancel({ submission: $module }).data;
    RETURN $row.modseq IS NONE AND $row.send_at IS NONE AND $canceled.canceled == 1 AND $canceled.new_state IS NONE AND fn::essai_etat() == $since
        AND fn::mail_jmap_submission_list({ account: fn::essai_id("jean"), submissions: [$module] }).data.missing == [type::record($module)];
};

-- test: dépôt « differe » au nom de jean
-- en tant que: jean
RETURN fn::essai_depot("differe", { hold: { request: "for;3600", seconds: 3600 } }) != NONE;

-- préparation: envoi différé d'une heure, clos
{ fn::essai_clore(fn::essai_id("differe")); };

-- test: différé : départ et fin de vie comptés depuis la date demandée, rien à réserver avant
{
    LET $row = (SELECT hold, send_at, created_at, expires_at FROM ONLY type::record(fn::essai_id("differe")));
    LET $next = (SELECT VALUE next_attempt_at FROM mail_queue_recipient WHERE submission = type::record(fn::essai_id("differe")));
    RETURN $row.hold == "for;3600" AND $row.send_at == $row.created_at + 1h AND $row.expires_at == $row.send_at + 120h AND $next == [$row.send_at, $row.send_at]
        AND fn::essai_vu("differe").undo == "pending" AND array::len(fn::mail_queue_claim({ node: "essai" }).data.items.filter(|$i| $i.submission = type::record(fn::essai_id("differe")))) == 0;
};

-- test: différé : la demande est rendue au titulaire
-- en tant que: jean
RETURN fn::mail_submission_get({ submission: fn::essai_id("differe") }).data.hold == "for;3600";

-- test: différé, droit inchangé au départ : préparé, rien d'arrêté
RETURN fn::essai_partir("differe").data.stopped == false AND fn::essai_vu("differe").undo == "final";

-- test: retard d'un différé compté depuis la date demandée, pas depuis la mise en file
{
    LET $row = type::record(fn::essai_id("differe"));
    LET $recipient = (SELECT id, claim FROM ONLY mail_queue_recipient WHERE submission = $row AND rank = 0 LIMIT 1);
    UPDATE $row SET queued_at = time::now() - 10h;
    LET $failed = fn::mail_queue_fail({ claim: $recipient.claim, items: [{ recipient: <string> $recipient.id, permanent: false, stage: "connect" }] }).data;
    RETURN $failed.items[0].state == "scheduled" AND $failed.dsn == [];
};

-- test: dépôt « delai » au nom de jean
-- en tant que: jean
RETURN fn::essai_depot("delai", {}) != NONE;

-- test: délai d'annulation de l'organisation : premier essai retardé, sendAt inchangé
{
    fn::mail_settings_set({ tenant: "auth_organization:alpha", send_undo_seconds: 60, send_messages_per_day: 2000 });
    LET $id = fn::essai_id("delai");
    LET $closed = fn::essai_clore($id).data;
    fn::mail_settings_set({ tenant: "auth_organization:alpha", clear: ["send_undo_seconds"] });
    LET $row = (SELECT send_at, created_at FROM ONLY type::record($id));
    RETURN $row.send_at == $row.created_at AND (SELECT VALUE next_attempt_at FROM mail_queue_recipient WHERE submission = type::record($id)) == [$closed.queued_at + 1m, $closed.queued_at + 1m]
        AND fn::mail_settings_set({ send_undo_seconds: 121 }).error.code == "MAIL_INVALID_PARAMETERS" AND fn::essai_vu("delai").undo == "pending";
};

-- test: 100 envois différés en attente au plus par compte ; un envoi immédiat reste permis, un abandon rend une place
-- en tant que: jean
{
    LET $hold = { hold: { request: "for;3600", seconds: 3600 } };
    FOR $rank IN 0..100 { fn::essai_depot("dernier", $hold); };
    LET $over = fn::essai_refus($hold, {}).code;
    LET $now = fn::mail_submission_begin(fn::essai_demande({}, {})).ok;
    fn::mail_submission_abort({ submission: fn::essai_id("dernier") });
    RETURN $over == "MAIL_SEND_DELAYED_LIMIT_EXCEEDED" AND $now AND fn::mail_submission_begin(fn::essai_demande($hold, {})).ok;
};

-- préparation: dépôts jamais clos abandonnés
{ UPDATE mail_submission SET aborted_at = time::now() WHERE state = "pending" AND aborted_at IS NONE; };

-- préparation: une identité de plus, et celle de l'alias
{
    fn::essai_garder("identite_deux", fn::mail_identity_create({ account: fn::essai_id("jean"), address: "jean@alpha.test", name: "Deux" }).data.identity.id);
    fn::essai_garder("identite_alias", fn::mail_identity_list({ account: fn::essai_id("jean") }).data.identities[1].id);
};

-- test: six dépôts différés au nom de jean
-- en tant que: jean
{
    LET $hold = { request: "for;3600", seconds: 3600 };
    fn::essai_depot("sans_identite", { hold: $hold, sender_identity: fn::essai_id("identite_deux") });
    LET $begun = fn::mail_submission_begin(fn::essai_demande({ hold: $hold, sender_identity: fn::essai_id("identite_alias") }, { from: "equipe@alpha.test", header_from: ["equipe@alpha.test"] }));
    fn::essai_garder("sans_adresse", <string> $begun.data.submission);
    fn::essai_depot("sans_droit", { hold: $hold });
    fn::essai_depot("suspendu", { hold: $hold });
    fn::essai_depot("organisation", { hold: $hold });
    fn::essai_depot("deux_noeuds", { hold: $hold });
    RETURN $begun.ok;
};

-- préparation: envois différés clos
{ FOR $name IN ["sans_identite", "sans_adresse", "sans_droit", "suspendu", "organisation", "deux_noeuds"] { fn::essai_clore(fn::essai_id($name)); }; };

-- test: identité retirée pendant le différé : tous les destinataires en échec 5.7.1, avis dû, rien à envoyer
{
    fn::mail_identity_delete({ account: fn::essai_id("jean"), identity: fn::essai_id("identite_deux") });
    LET $gone = fn::essai_partir("sans_identite").data;
    LET $rows = fn::mail_jmap_submission_recipients({ account: fn::essai_id("jean"), submissions: [fn::essai_id("sans_identite")] }).data.submissions[0].recipients;
    RETURN $gone.stopped AND $gone.failed == 2 AND array::len($gone.dsn[0].recipients) == 2 AND $gone.dsn[0].action == "failed"
        AND $rows.state == ["failed", "failed"] AND $rows.enhanced == ["5.7.1", "5.7.1"] AND (SELECT VALUE state FROM ONLY type::record(fn::essai_id("sans_identite"))) == "done";
};

-- test: adresse retirée pendant le différé
{
    fn::mail_address_update({ address: fn::essai_id("equipe"), senders: [] });
    LET $gone = fn::essai_partir("sans_adresse").data;
    RETURN $gone.stopped AND $gone.failed == 2 AND array::len($gone.dsn) == 1;
};

-- test: permission mail.send retirée pendant le différé
{
    DELETE auth_has_role;
    LET $gone = fn::essai_partir("sans_droit").data;
    LET $member = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:jean LIMIT 1);
    RELATE $member->auth_has_role->auth_role:courrier;
    RETURN $gone.stopped AND $gone.failed == 2;
};

-- test: compte suspendu pendant le différé : refus et avis, pas d'attente ; le compte rendu actif peut de nouveau envoyer
{
    UPDATE type::record(fn::essai_id("jean")) SET state = "disabled";
    LET $gone = fn::essai_partir("suspendu").data;
    LET $row = (SELECT * FROM ONLY type::record(fn::essai_id("suspendu")));
    LET $off = fn::mail_submission_departure($row);
    UPDATE type::record(fn::essai_id("jean")) SET state = "active";
    RETURN $gone.stopped AND $gone.failed == 2 AND array::len($gone.dsn[0].recipients) == 2 AND $off == { refused: true } AND fn::mail_submission_departure($row) == { refused: false };
};

-- test: organisation suspendue pendant le différé : même refus 5.7.1, avis dû
{
    UPDATE auth_organization:alpha SET state = "suspended";
    LET $gone = fn::essai_partir("organisation").data;
    UPDATE auth_organization:alpha SET state = "active";
    LET $rows = fn::mail_jmap_submission_recipients({ account: fn::essai_id("jean"), submissions: [fn::essai_id("organisation")] }).data.submissions[0].recipients;
    RETURN $gone.stopped AND $gone.failed == 2 AND $gone.dsn[0].action == "failed" AND $rows.enhanced == ["5.7.1", "5.7.1"];
};

-- test: organisation absente (AUTH_ORGANIZATION_NOT_FOUND) : refus définitif, pas une reprise
{
    LET $row = object::extend((SELECT * FROM ONLY type::record(fn::essai_id("organisation"))), { tenant: auth_organization:absente });
    LET $read = fn::auth_organization_get({ organization: "auth_organization:absente" }).error.code;
    RETURN [$read, fn::mail_submission_departure($row)] == ["AUTH_ORGANIZATION_NOT_FOUND", { refused: true }];
};

-- test: départ refusé quand deux nœuds tiennent chacun un destinataire : tous en échec, rien ne repart
{
    LET $row = type::record(fn::essai_id("deux_noeuds"));
    UPDATE mail_queue_recipient SET next_attempt_at = time::now() - 1s WHERE submission = $row;
    LET $first = fn::mail_queue_claim({ node: "n1", limit: 1 }).data;
    LET $second = fn::mail_queue_claim({ node: "n2", limit: 1 }).data;
    UPDATE type::record(fn::essai_id("jean")) SET state = "disabled";
    LET $gone = fn::mail_queue_prepare({ claim: $first.claim, submission: <string> $row, return_token: "abcdefghjkmnpqrstvwxyz7777" }).data;
    LET $late = fn::mail_queue_prepare({ claim: $second.claim, submission: <string> $row, return_token: "abcdefghjkmnpqrstvwxyz8888" }).error.code;
    LET $back = fn::mail_queue_release({ claim: $second.claim, recipients: [<string> $second.items[0].recipient] }).error.code;
    UPDATE type::record(fn::essai_id("jean")) SET state = "active";
    RETURN [$first.items[0].submission, $second.items[0].submission] == [$row, $row]
        AND $gone.stopped AND $gone.failed == 2 AND array::len($gone.dsn[0].recipients) == 2
        AND $late == "MAIL_SUBMISSION_STATE_INVALID" AND $back == "MAIL_QUEUE_CLAIM_LOST"
        AND (SELECT VALUE state FROM mail_queue_recipient WHERE submission = $row) == ["failed", "failed"]
        AND (SELECT VALUE state FROM ONLY $row) == "done";
};

-- test: droit illisible par la session : une erreur, l'envoi est repris plus tard, jamais refusé
-- en tant que: worker
RETURN fn::mail_submission_departure((SELECT * FROM ONLY type::record(fn::essai_id("organisation")))) == { error: "AUTH_PERMISSION_DENIED" };

-- test: date déjà passée : départ immédiat, aucun différé noté
RETURN fn::mail_submission_jmap(type::record(fn::essai_id("jean")), { from: ["jean@alpha.test"], email_id: fn::essai_id("email_jean"), sender_identity: fn::essai_id("identite_jean"), hold: { request: "until;x", until: time::now() - 1d } }, time::now()).hold IS NONE;

-- test: requête : tous les envois clos, avec leurs clés de tri
{
    LET $found = fn::mail_jmap_submission_query({ account: fn::essai_id("jean") }).data;
    LET $ids = fn::mail_jmap_submission_list({ account: fn::essai_id("jean") }).data.submissions.map(|$s| record::id($s.id));
    RETURN array::sort($found.submissions.id) == array::sort($ids) AND array::len($ids) == 11 AND $found.state == fn::essai_etat()
        AND object::keys($found.submissions[0]) == ["email_id", "id", "send_at", "sender_identity", "thread", "undo"]
        AND array::len(fn::mail_jmap_submission_list({ account: fn::essai_id("jean"), limit: 3 }).data.submissions) == 3;
};

-- test: retrait de l'historique : l'envoi continue, il ne se lit plus, et ses résultats ne changent plus l'état
{
    LET $account = fn::essai_id("jean");
    LET $opened = fn::essai_etat();
    LET $stale = fn::mail_jmap_submission_delete({ account: $account, submission: fn::essai_id("delai"), if_state: $opened - 1 }).error.code;
    LET $done = fn::mail_jmap_submission_delete({ account: $account, submission: fn::essai_id("delai"), if_state: $opened }).data;
    LET $left = fn::essai_partir("delai").data;
    RETURN $stale == "MAIL_STATE_MISMATCH" AND $done.new_state == $opened + 1 AND $left.stopped == false AND fn::essai_vu("delai") IS NONE
        AND fn::mail_jmap_submission_changes({ account: $account, since: $opened }).data.destroyed == [string::split(fn::essai_id("delai"), ":")[1]]
        AND fn::mail_jmap_submission_delete({ account: $account, submission: fn::essai_id("delai") }).error.code == "MAIL_SUBMISSION_NOT_FOUND";
};

-- test: jean ne retire pas un envoi lui-même : l'hôte le fait après son contrôle
-- en tant que: jean
RETURN fn::mail_jmap_submission_delete({ account: fn::essai_id("jean"), submission: fn::essai_id("trois") }).error.code == "MAIL_PERMISSION_DENIED";

-- préparation: dépôts abandonnés déjà retirés
{ fn::mail_queue_purge({ limit: 1000 }); };

-- test: historique : 14 jours après sa fin, un envoi est retiré ; 30 jours plus tard, il est supprimé et les états anciens ne se calculent plus
{
    LET $account = fn::essai_id("jean");
    LET $row = type::record(fn::essai_id("un"));
    LET $since = fn::essai_etat();
    UPDATE $row SET done_at = time::now() - 15d;
    LET $first = fn::mail_queue_purge({}).data.submissions;
    LET $listed = fn::mail_jmap_submission_changes({ account: $account, since: $since }).data.destroyed;
    LET $kept = record::exists($row);
    LET $second = fn::mail_queue_purge({}).data.submissions;
    LET $numbered = $row.modseq;
    DELETE $row;
    RETURN $first == 0 AND $second == 0 AND $kept AND $listed == [string::split(fn::essai_id("un"), ":")[1]] AND $numbered == $since + 1;
};

-- préparation: envoi retiré depuis 31 jours, posé par un retrait daté
{
    LET $row = type::record(fn::essai_id("deux"));
    UPDATE $row SET done_at = time::now() - 50d, destroyed_at = time::now() - 31d;
};

-- test: suppression 30 jours après le retrait, plancher avancé
{
    LET $account = fn::essai_id("jean");
    LET $gone = type::record(fn::essai_id("deux")).modseq;
    LET $purged = fn::mail_queue_purge({}).data.submissions;
    RETURN $purged >= 1 AND !record::exists(type::record(fn::essai_id("deux"))) AND fn::mail_jmap_type_state({ id: type::record($account) }, "submission").floor == $gone
        AND fn::mail_jmap_submission_changes({ account: $account, since: 1 }).error.code == "MAIL_CHANGES_TOO_OLD"
        AND fn::mail_jmap_submission_changes({ account: $account, since: $gone }).ok;
};
