-- lyxal-test: assertions
-- Abonnements aux notifications, application fermée (sous-lot 12i, RFC 8620 §7.2) : création et
-- limites, preuve, isolement par mot de passe, réservation, issues, révocation, purge.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "auth.member.read", "auth.organization.settings.manage"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access"] }
-- identité plateforme: { "id": "auth_session:plateforme", "pv": 1, "permissions": ["mail.installation.manage"] }

-- préparation: jean et marie (alpha), autre (beta) ; deux mots de passe de jean, un de marie, un d'autre
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $person IN [["admin", "alpha"], ["jean", "alpha"], ["marie", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test") } };
        LET $member = (RELATE ONLY $identity->auth_member_of->$organization).id;
        RELATE $member->auth_has_role->auth_role:organization_member;
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_identity:plateforme CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "plateforme@lyxal.test" } };
    CREATE auth_session:plateforme CONTENT { identity: auth_identity:plateforme, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_organization_domain:alpha CONTENT { organization: auth_organization:alpha, domain: "alpha.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    CREATE auth_organization_domain:beta CONTENT { organization: auth_organization:beta, domain: "beta.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    LET $domain = <string> fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" }).data.id;
    LET $domain_beta = <string> fn::mail_domain_create({ auth_domain: "auth_organization_domain:beta" }).data.id;
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    CREATE passe:ids CONTENT {
        jean: fn::mail_account_create({ identity: "auth_identity:jean", domain: $domain, local_part: "jean" }).data.account.id,
        marie: fn::mail_account_create({ identity: "auth_identity:marie", domain: $domain, local_part: "marie" }).data.account.id,
        autre: fn::mail_account_create({ identity: "auth_identity:autre", domain: $domain_beta, local_part: "autre" }).data.account.id
    };
    FOR $one IN [["jean", "jean", "alpha", 60d], ["jean2", "jean", "alpha", 3d], ["marie", "marie", "alpha", 60d], ["autre", "autre", "beta", 60d]] {
        CREATE type::record("auth_app_password", $one[0]) CONTENT {
            identity: type::record("auth_identity", $one[1]), organization: type::record("auth_organization", $one[2]), name: "Téléphone",
            password_hash: string::repeat(string::slice(<string> rand::uuid::v4(), 0, 8), 8), permissions: ["mail.mailbox.access"], protocols: ["jmap"], expires_at: time::now() + $one[3]
        };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_compte($name: string) -> record { RETURN (SELECT * FROM ONLY passe:ids)[$name]; };
    DEFINE FUNCTION OVERWRITE fn::essai_cle($name: string) -> string { RETURN string::repeat($name, 87); };
    -- Création d'un abonnement : compte, mot de passe, et ce qui change
    DEFINE FUNCTION OVERWRITE fn::essai_cree($account: string, $password: string, $extra: object) -> object {
        LET $id = string::lowercase(<string> rand::ulid());
        RETURN fn::mail_push_subscription_create(object::extend({
            account: <string> fn::essai_compte($account), app_password: string::concat("auth_app_password:", $password), id: $id, device_client_id: "tablette",
            target: "enc:v2:essai:QUJD", vapid_key: fn::essai_cle("A"), vapid_version: 1, code: string::repeat("c", 43)
        }, $extra));
    };
    -- Abonnement prouvé ; rend sa clé
    DEFINE FUNCTION OVERWRITE fn::essai_prouve($account: string, $password: string, $extra: object) -> string {
        LET $created = fn::essai_cree($account, $password, $extra);
        IF !$created.ok { THROW <string> $created.error; };
        LET $done = fn::mail_push_subscription_update({ account: <string> fn::essai_compte($account), app_password: string::concat("auth_app_password:", $password), id: $created.data.id, code: string::repeat("c", 43) });
        IF !$done.ok { THROW $done.error.code; };
        RETURN $created.data.id;
    };
    DEFINE FUNCTION OVERWRITE fn::essai_fiche($id: string) -> any { RETURN (SELECT * FROM ONLY type::record("mail_push_subscription", $id)); };
    DEFINE FUNCTION OVERWRITE fn::essai_reserve($accounts: array<string>, $extra: object) -> object {
        RETURN fn::mail_push_claim(object::extend({ accounts: $accounts.map(|$a: string| fn::essai_compte($a)), served: fn::mail_push_types(), vapid_key: fn::essai_cle("A"), vapid_version: 1 }, $extra));
    };
    -- Un message lu : Email change seul
    DEFINE FUNCTION OVERWRITE fn::essai_change($account: string) { LET $id = fn::essai_compte($account); UPDATE $id SET states.email += 1, modseq += 1; };
    DEFINE FUNCTION OVERWRITE fn::essai_vide() { DELETE mail_push_subscription; DELETE mail_push_account; };
};

-- test: création : identifiant et expiration rendus, rien de prouvé, numéros du compte notés, rien de secret dans la liste
{
    LET $created = fn::essai_cree("jean", "jean", { types: ["Email", "Inconnu"] });
    LET $row = fn::essai_fiche($created.data.id);
    LET $list = fn::mail_push_subscription_list({ account: <string> fn::essai_compte("jean"), app_password: "auth_app_password:jean" }).data.subscriptions;
    LET $numbers = fn::mail_push_numbers([fn::essai_compte("jean")]);
    LET $key = <string> fn::essai_compte("jean");
    LET $week = $created.data.expires - time::now();
    RETURN $created.ok AND $created.data.id = record::id($row.id) AND $week > 6d23h AND $week <= 7d
        AND $row.verified_at IS NONE AND $row.kept_until = $row.created_at + 24h AND $row.sent = $numbers[$key]
        AND $list = [{ id: $created.data.id, device_client_id: "tablette", types: ["Email", "Inconnu"], expires: $created.data.expires, code: NONE }];
};

-- test: expiration : 30 jours au plus, jamais après celle du mot de passe, passée refusée
{
    LET $now = time::now();
    LET $long = fn::essai_cree("jean", "jean", { expires: $now + 300d }).data.expires - $now;
    LET $short = fn::essai_cree("jean", "jean", { expires: $now + 1h }).data.expires - $now;
    LET $password = fn::essai_cree("jean", "jean2", { expires: $now + 300d }).data.expires;
    LET $past = fn::essai_cree("jean", "jean", { expires: $now - 1h });
    RETURN $long >= 30d AND $long < 30d1m AND $short = 1h AND $password = auth_app_password:jean2.expires_at
        AND $past.error.code = "MAIL_INVALID_PARAMETERS" AND $past.error.details.fields.expires IS NOT NONE;
};

-- test: rien n'est à envoyer avant la preuve ; code faux refusé sans rien écrire ; prouvé, ce qui a changé depuis la création part
{
    fn::essai_vide();
    LET $created = fn::essai_cree("jean", "jean", {}).data;
    fn::essai_change("jean");
    LET $before_proof = fn::essai_reserve(["jean"], {}).data;
    LET $swept = fn::mail_push_sweep({ served: fn::mail_push_types() }).data;
    LET $who = { account: <string> fn::essai_compte("jean"), app_password: "auth_app_password:jean", id: $created.id };
    LET $wrong = fn::mail_push_subscription_update(object::extend($who, { code: string::repeat("d", 43), types: ["Email"] }));
    LET $untouched = fn::essai_fiche($created.id);
    LET $right = fn::mail_push_subscription_update(object::extend($who, { code: string::repeat("c", 43) }));
    LET $row = fn::essai_fiche($created.id);
    LET $claimed = fn::essai_reserve(["jean"], {}).data.claimed;
    LET $list = fn::mail_push_subscription_list({ account: $who.account, app_password: $who.app_password }).data.subscriptions;
    RETURN $before_proof = { claimed: [], later: [], removed: 0, stale_key: false } AND $swept.accounts = [] AND $swept.ready = []
        AND $wrong.error.code = "MAIL_PUSH_VERIFICATION_INVALID" AND $untouched.verified_at IS NONE AND $untouched.types IS NONE
        AND $right.data.verified AND $row.kept_until = $row.expires_at
        AND $claimed.len() = 1 AND $claimed[0].now.Email = $claimed[0].sent.Email + 1 AND $claimed[0].generation = 1 AND $claimed[0].tenant = auth_organization:alpha
        AND $list[0].code = string::repeat("c", 43);
};

-- test: autre mot de passe, autre personne, autre organisation, autre compte : comme un abonnement absent
{
    fn::essai_vide();
    LET $id = fn::essai_prouve("jean", "jean", {});
    LET $others = [["jean", "jean2"], ["marie", "marie"], ["autre", "autre"], ["marie", "jean"]].map(|$one| { account: <string> fn::essai_compte($one[0]), app_password: string::concat("auth_app_password:", $one[1]) });
    LET $lists = $others.map(|$who| fn::mail_push_subscription_list($who).data.subscriptions.len());
    LET $updates = $others.map(|$who| fn::mail_push_subscription_update(object::extend($who, { id: $id, types: [] })).error.code);
    LET $deletes = $others.map(|$who| fn::mail_push_subscription_delete(object::extend($who, { id: $id })).error.code);
    LET $row = fn::essai_fiche($id);
    LET $mine = fn::mail_push_subscription_delete({ account: <string> fn::essai_compte("jean"), app_password: "auth_app_password:jean", id: $id });
    LET $again = fn::mail_push_subscription_delete({ account: <string> fn::essai_compte("jean"), app_password: "auth_app_password:jean", id: $id });
    RETURN $lists = [0, 0, 0, 0] AND array::distinct($updates) = ["MAIL_PUSH_NOT_FOUND"] AND array::distinct($deletes) = ["MAIL_PUSH_NOT_FOUND"]
        AND $row.types IS NONE AND $mine.data.deleted AND $again.error.code = "MAIL_PUSH_NOT_FOUND";
};

-- test: types et expiration : absents, inchangés ; NULL, tous et 7 jours
{
    fn::essai_vide();
    LET $now = time::now();
    LET $id = fn::essai_prouve("jean", "jean", { types: ["Email"], expires: $now + 20d });
    LET $who = { account: <string> fn::essai_compte("jean"), app_password: "auth_app_password:jean", id: $id };
    LET $same = fn::mail_push_subscription_update($who);
    LET $kept = fn::essai_fiche($id);
    LET $none = fn::mail_push_subscription_update(object::extend($who, { types: [], expires: $now + 90d })).data.expires - $now;
    LET $empty = fn::essai_fiche($id).types;
    LET $default = fn::mail_push_subscription_update(object::extend($who, { types: NULL, expires: NULL })).data.expires - $now;
    RETURN $same.ok AND $kept.types = ["Email"] AND $kept.expires_at = $now + 20d AND $none >= 30d AND $none < 30d1m AND $empty = [] AND $default >= 7d AND $default < 7d1m
        AND fn::essai_fiche($id).types IS NONE;
};

-- test: 20 abonnements par compte ; 20 créations par heure, même détruites depuis ; l'heure passée, on recommence ; compte et mot de passe exigés valides
{
    fn::essai_vide();
    FOR $i IN 0..20 { fn::essai_cree("jean", "jean", {}); };
    LET $rate = fn::essai_cree("jean", "jean", {});
    LET $other = fn::essai_cree("marie", "marie", {});
    UPDATE mail_push_account SET since = time::now() - 61m;
    LET $limit = fn::essai_cree("jean", "jean", {});
    DELETE mail_push_subscription WHERE account = fn::essai_compte("jean");
    LET $again = fn::essai_cree("jean", "jean", {});
    LET $account = fn::essai_compte("jean");
    LET $turn = (SELECT VALUE created FROM ONLY mail_push_account WHERE account = $account LIMIT 1);
    LET $absent = fn::essai_cree("jean", "inconnu", {});
    LET $bad = fn::essai_cree("jean", "jean", { target: "https://push.exemple.fr/abc", id: "A B" });
    RETURN $rate.error.code = "MAIL_PUSH_RATE_LIMITED" AND $other.ok AND $limit.error.code = "MAIL_PUSH_LIMIT_REACHED" AND $again.ok AND $turn = 1
        AND $absent.error.code = "MAIL_PERMISSION_DENIED" AND $bad.error.code = "MAIL_INVALID_PARAMETERS";
};

-- test: réservation : ce qui a changé et qui est voulu seulement ; réservé une fois ; quota et objets hors des messages compris
{
    fn::essai_vide();
    LET $all = fn::essai_prouve("jean", "jean", {});
    LET $mailbox = fn::essai_prouve("jean", "jean", { types: ["Mailbox"] });
    LET $nothing = fn::essai_prouve("jean", "jean", { types: [] });
    LET $calm = fn::essai_reserve(["jean", "marie"], {}).data.claimed;
    fn::essai_change("jean");
    LET $unserved = fn::essai_reserve(["jean"], { served: ["Quota"] }).data.claimed;
    LET $other = fn::essai_reserve(["marie"], {}).data.claimed;
    LET $swept = fn::mail_push_sweep({ served: fn::mail_push_types() }).data;
    LET $first = fn::essai_reserve(["jean"], {}).data.claimed;
    LET $second = fn::essai_reserve(["jean"], {}).data;
    LET $busy = fn::mail_push_sweep({ served: fn::mail_push_types() }).data;
    fn::mail_object_state_next(fn::essai_compte("jean"), "vacation");
    LET $account = fn::essai_compte("jean");
    UPDATE $account SET states.mailbox += 1, quota_bytes = 123456;
    LET $third = fn::essai_reserve(["jean"], {}).data.claimed;
    RETURN $calm = [] AND $unserved = [] AND $other = [] AND $swept.accounts = [$account] AND $swept.ready = [$account] AND $swept.next IS NONE
        AND $first.id = [$all] AND $second = { claimed: [], later: [], removed: 0, stale_key: false } AND $busy.ready = []
        AND $third.id = [$mailbox] AND $third[0].now.VacationResponse = 1 AND $third[0].now.Quota[1] = 123456;
};

-- test: envoi accepté : numéros notés, 10 s avant le suivant, annoncé dans later ; issue d'une réservation dépassée refusée
{
    fn::essai_vide();
    LET $id = fn::essai_prouve("jean", "jean", {});
    fn::essai_change("jean");
    LET $claim = fn::essai_reserve(["jean"], {}).data.claimed[0];
    LET $stale = fn::mail_push_record({ id: $id, generation: 0 + $claim.generation + 1, outcome: "gone" });
    LET $bare = fn::mail_push_record({ id: $id, generation: $claim.generation, outcome: "sent" });
    LET $done = fn::mail_push_record({ id: $id, generation: $claim.generation, outcome: "sent", sent: $claim.now });
    LET $row = fn::essai_fiche($id);
    LET $calm = fn::essai_reserve(["jean"], {}).data;
    fn::essai_change("jean");
    LET $soon = fn::essai_reserve(["jean"], {}).data;
    UPDATE mail_push_subscription SET due_at = time::now() - 1s;
    LET $next = fn::essai_reserve(["jean"], {}).data.claimed;
    RETURN $stale.error.code = "MAIL_PUSH_STALE_CLAIM" AND $bare.error.code = "MAIL_INVALID_PARAMETERS" AND $done.data = { removed: false }
        AND $row.sent = $claim.now AND $row.claimed_until IS NONE AND $row.due_at > time::now() + 5s
        AND $calm.claimed = [] AND $calm.later = [] AND $soon.claimed = [] AND $soon.later.len() = 1 AND $soon.later[0].account = fn::essai_compte("jean")
        AND $soon.later[0].wait > 5000 AND $soon.later[0].wait <= 10000 AND $next[0].generation = 2;
};

-- test: arrêt après la réservation : reprise à la fin du bail, l'issue du premier nœud est refusée
{
    fn::essai_vide();
    LET $id = fn::essai_prouve("jean", "jean", {});
    fn::essai_change("jean");
    LET $lost = fn::essai_reserve(["jean"], {}).data.claimed[0];
    UPDATE mail_push_subscription SET claimed_until = time::now() - 1s;
    LET $swept = fn::mail_push_sweep({ served: fn::mail_push_types() }).data.ready;
    LET $taken = fn::essai_reserve(["jean"], {}).data.claimed[0];
    LET $late = fn::mail_push_record({ id: $id, generation: $lost.generation, outcome: "sent", sent: $lost.now });
    RETURN $swept = [fn::essai_compte("jean")] AND $taken.id = $id AND $taken.generation = 2 AND $late.error.code = "MAIL_PUSH_STALE_CLAIM";
};

-- test: échecs : attente doublée, 6 heures au plus, celle du service respectée ; seuls dix refus de suite détruisent ; abonnement clos détruit
{
    fn::essai_vide();
    DEFINE FUNCTION OVERWRITE fn::essai_issue($id: string, $outcome: string, $after: int) -> object {
        UPDATE mail_push_subscription SET due_at = NONE;
        LET $claim = fn::essai_reserve(["jean"], {}).data.claimed[0];
        LET $noted = fn::mail_push_record({ id: $id, generation: $claim.generation, outcome: $outcome, retry_after: $after });
        LET $row = fn::essai_fiche($id);
        RETURN IF $row IS NONE { { removed: $noted.data.removed } } ELSE { { removed: $noted.data.removed, wait: duration::secs($row.due_at + 5s - time::now()) / 10 * 10, refusals: $row.refusals } };
    };
    LET $id = fn::essai_prouve("jean", "jean", {});
    fn::essai_change("jean");
    LET $first = fn::essai_issue($id, "retry", 0);
    LET $second = fn::essai_issue($id, "unknown", 0);
    LET $asked = fn::essai_issue($id, "retry", 3600);
    FOR $i IN 0..9 { fn::essai_issue($id, "refused", 0); };
    LET $nine = fn::essai_fiche($id);
    LET $far = fn::essai_issue($id, "retry", 999999);
    LET $ten = fn::essai_issue($id, "refused", 0);
    LET $gone = fn::essai_prouve("jean", "jean", {});
    fn::essai_change("jean");
    LET $closed = fn::essai_issue($gone, "gone", 0);
    RETURN [$first, $second, $asked] = [{ removed: false, wait: 60, refusals: 0 }, { removed: false, wait: 120, refusals: 0 }, { removed: false, wait: 3600, refusals: 0 }]
        AND $nine.refusals = 9 AND $nine.due_at > time::now() + 359m AND $nine.due_at < time::now() + 361m AND $far.wait = 86400
        AND $ten.removed AND $closed.removed AND (SELECT VALUE id FROM mail_push_subscription) = [];
};

-- test: mot de passe révoqué, expiré, personne désactivée : détruit à la réservation même sans l'événement ; aucun envoi
{
    fn::essai_vide();
    LET $jean = fn::essai_prouve("jean", "jean", {});
    LET $marie = fn::essai_prouve("marie", "marie", {});
    fn::essai_change("jean"); fn::essai_change("marie");
    UPDATE auth_identity:jean SET state = "inactive";
    LET $claim = fn::essai_reserve(["jean", "marie"], {}).data;
    UPDATE auth_identity:jean SET state = "active";
    RETURN $claim.claimed.id = [$marie] AND $claim.removed = 1 AND fn::essai_fiche($jean) IS NONE;
};

-- test: clé VAPID remplacée : abonnement de l'ancienne détruit ; un nœud qui tient encore l'ancienne ne détruit rien et le sait
{
    fn::essai_vide();
    LET $old = fn::essai_prouve("jean", "jean", {});
    LET $new = fn::essai_prouve("jean", "jean", { vapid_key: fn::essai_cle("B"), vapid_version: 2 });
    fn::essai_change("jean");
    LET $late = fn::essai_reserve(["jean"], {}).data;
    UPDATE mail_push_subscription SET claimed_until = NONE;
    LET $current = fn::essai_reserve(["jean"], { vapid_key: fn::essai_cle("B"), vapid_version: 2 }).data;
    RETURN $late.claimed.id = [$old] AND $late.stale_key AND $late.removed = 0
        AND $current.claimed.id = [$new] AND !$current.stale_key AND $current.removed = 1 AND fn::essai_fiche($old) IS NONE;
};

-- test: limite d'une réservation : le reste est annoncé tout de suite ; pages du balayage
{
    fn::essai_vide();
    FOR $i IN 0..5 { fn::essai_prouve("jean", "jean", {}); };
    fn::essai_change("jean");
    LET $page = fn::mail_push_sweep({ served: ["Email"], limit: 3 }).data;
    LET $rest = fn::mail_push_sweep({ served: ["Email"], limit: 3, after: $page.next }).data;
    LET $claim = fn::essai_reserve(["jean"], { limit: 2 }).data;
    RETURN $claim.claimed.len() = 2 AND $claim.later = [{ account: fn::essai_compte("jean"), wait: 0 }]
        AND $page.next IS NOT NONE AND $rest.next IS NONE AND $rest.ready = [fn::essai_compte("jean")];
};

-- test: révocation : ses abonnements seulement, rejouable ; suppression du mot de passe : par la base
{
    fn::essai_vide();
    fn::essai_prouve("jean", "jean", {}); fn::essai_cree("jean", "jean", {});
    LET $kept = fn::essai_prouve("jean", "jean2", {});
    LET $first = fn::mail_push_revoke({ app_password: "auth_app_password:jean" }).data.removed;
    LET $again = fn::mail_push_revoke({ app_password: "auth_app_password:jean" }).data.removed;
    LET $unknown = fn::mail_push_revoke({ app_password: "auth_app_password:inconnu" });
    LET $left = (SELECT VALUE record::id(id) FROM mail_push_subscription);
    DELETE auth_app_password:jean2;
    RETURN $first = 2 AND $again = 0 AND $unknown.data.removed = 0 AND $left = [$kept] AND (SELECT VALUE id FROM mail_push_subscription) = [];
};

-- test: purge : expirés, et non prouvés après 24 h ; d'ici là, ils n'existent plus pour le logiciel
{
    fn::essai_vide();
    LET $kept = fn::essai_prouve("marie", "marie", {});
    LET $expired = fn::essai_prouve("jean", "jean", {});
    LET $unproved = fn::essai_cree("jean", "jean", {}).data.id;
    UPDATE type::record("mail_push_subscription", $expired) SET expires_at = time::now() - 1s;
    LET $list = fn::mail_push_subscription_list({ account: <string> fn::essai_compte("jean"), app_password: "auth_app_password:jean" }).data.subscriptions.id;
    LET $gone = fn::mail_push_subscription_update({ account: <string> fn::essai_compte("jean"), app_password: "auth_app_password:jean", id: $expired, expires: time::now() + 5d });
    fn::essai_change("jean");
    LET $claim = fn::essai_reserve(["jean"], {}).data.claimed;
    LET $one = fn::mail_push_purge({ limit: 1 }).data.purged;
    LET $none = fn::mail_push_purge({}).data.purged;
    RETURN $list = [$unproved] AND $gone.error.code = "MAIL_PUSH_NOT_FOUND" AND $claim = [] AND $one = 1 AND $none = 0
        AND array::sort(SELECT VALUE record::id(id) FROM mail_push_subscription) = array::sort([$kept, $unproved]);
};

-- test: internes : numéros d'un compte sans fiche d'états ni limite, puis d'un compte absent
{
    LET $jean = fn::essai_compte("jean");
    LET $read = fn::mail_push_states([$jean, mail_account:absent]);
    LET $limits = fn::mail_push_limits([$jean.tenant, $jean.tenant]);
    LET $now = fn::mail_push_now($read[0], $limits);
    LET $numbers = fn::mail_push_numbers([$jean, mail_account:absent]);
    RETURN array::len($read) == 1 AND array::len(object::keys($limits)) == 1
        AND $now.Email == $jean.states.email AND $now.EmailDelivery == $jean.states.delivery AND $now.Quota == [$jean.used_bytes, $jean.quota_bytes ?? $limits[<string> $jean.tenant]]
        AND object::keys($now) == array::sort(fn::mail_push_types()) AND object::values($numbers) == [$now]
        AND fn::mail_push_now(object::extend($read[0], { objects: NONE }), $limits).Identity == 0;
};

-- test: internes : ce qui est voulu, servi et changé ; expiration retenue ; mots de passe encore permis
{
    LET $sent = { Email: 1, Quota: [10, -1] };
    LET $grown = { Email: 1, Quota: [11, -1] };
    LET $now = time::now();
    LET $kept = fn::mail_push_expiry($now + 40d, $now + 2d);
    LET $rows = fn::mail_push_permitted([auth_app_password:marie, auth_app_password:inconnu]).rows;
    RETURN fn::mail_push_pending({ sent: $sent }, $grown, ["Email", "Quota"]) AND !fn::mail_push_pending({ sent: $sent }, $grown, ["Email"])
        AND !fn::mail_push_pending({ sent: $sent, types: ["Email"] }, $grown, ["Email", "Quota"]) AND !fn::mail_push_pending({ sent: $sent }, $sent, ["Email", "Quota"])
        AND $kept = $now + 2d AND $rows.app_password = [auth_app_password:marie];
};

-- test: titulaire : aucune fonction, aucune fiche
-- en tant que: jean
{
    LET $who = { account: <string> fn::essai_compte("jean"), app_password: "auth_app_password:jean" };
    LET $codes = [
        fn::mail_push_subscription_list($who), fn::essai_cree("jean", "jean", {}),
        fn::mail_push_subscription_update(object::extend($who, { id: "x" })), fn::mail_push_subscription_delete(object::extend($who, { id: "x" })),
        fn::mail_push_sweep({ served: ["Email"] }), fn::essai_reserve(["jean"], {}), fn::mail_push_record({ id: "x", generation: 1, outcome: "gone" }),
        fn::mail_push_revoke({ app_password: "auth_app_password:jean" }), fn::mail_push_purge({})
    ].map(|$r| $r.error.code);
    RETURN array::distinct($codes) = ["MAIL_PERMISSION_DENIED"] AND (SELECT VALUE id FROM mail_push_subscription) = [] AND (SELECT VALUE id FROM mail_push_account) = [];
};

-- test: administrateur de l'organisation et de l'installation : rien non plus
-- en tant que: admin
{
    RETURN (SELECT VALUE id FROM mail_push_subscription) = [] AND fn::mail_push_subscription_list({ account: <string> fn::essai_compte("jean"), app_password: "auth_app_password:jean" }).error.code = "MAIL_PERMISSION_DENIED"
        AND (DELETE mail_push_subscription RETURN BEFORE) = [];
};

-- test: administrateur de l'installation
-- en tant que: plateforme
{
    RETURN (SELECT VALUE id FROM mail_push_subscription) = [] AND fn::mail_push_sweep({ served: ["Email"] }).error.code = "MAIL_PERMISSION_DENIED";
};
