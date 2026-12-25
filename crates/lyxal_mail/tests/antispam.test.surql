-- lyxal-test: assertions
-- Anti-spam (lot 11, sous-lot 11b) : réglages de l'installation et de l'organisation ; verdict
-- rangé à la remise (mot-clé $junk dans Junk, réponse reconnue apprise) et publié sans donnée
-- personnelle ; apprentissage par les gestes du titulaire (déplacement, copie, mots-clés, retour)
-- et organisation sans apprentissage ; compteurs du modèle tenus par la garde ; écritures directes
-- refusées ; listes d'expéditeurs (titulaire, organisation, limites par la fonction et par la
-- garde) ; préparation du verdict ; clé de hachage ; échantillons et modèle sous bail ; réputation ;
-- remise à zéro par l'administrateur ; quarantaine (remise retenue hors des boîtes, place comptée,
-- liste du titulaire, nombres de l'administrateur, libération une fois, retrait, échéance) ;
-- purges ; suppression du compte et de l'organisation.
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
    fn::storage_bucket_create({ tenant: "auth_organization:alpha", name: "lyxal-mail", encrypted: true, emit_events: false });
    fn::storage_bucket_create({ tenant: "auth_organization:beta", name: "lyxal-mail", encrypted: true, emit_events: false });
    LET $box = |$account, $role| <string> (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account AND role = $role LIMIT 1);
    CREATE passe:ids CONTENT {
        jean: <string> $jean, marie: <string> $marie, autre: <string> $autre,
        jean_inbox: $box($jean, "inbox"), jean_junk: $box($jean, "junk"), jean_trash: $box($jean, "trash"), jean_archive: $box($jean, "archive"), jean_sent: $box($jean, "sent"),
        marie_inbox: $box($marie, "inbox")
    };
    DEFINE FUNCTION OVERWRITE fn::essai_id($name: string) -> string { RETURN (SELECT * FROM ONLY passe:ids)[$name]; };
    DEFINE FUNCTION OVERWRITE fn::essai_garder($name: string, $kept: any) -> any { UPSERT passe:garde MERGE object::from_entries([[$name, $kept]]); RETURN $kept; };
    DEFINE FUNCTION OVERWRITE fn::essai_garde($name: string) -> any { RETURN (SELECT * FROM ONLY passe:garde)[$name]; };
};

-- préparation: aides d'essai : empreintes, fichier écrit, élément de remise, remise d'un message, échantillons, événements
{
    DEFINE FUNCTION OVERWRITE fn::essai_cle($n: int) -> string { RETURN string::concat(string::repeat("0", 60), <string> (1000 + $n)); };
    DEFINE FUNCTION OVERWRITE fn::essai_empreinte($n: int) -> string { RETURN string::concat(string::repeat("a", 28), <string> (1000 + $n)); };
    DEFINE FUNCTION OVERWRITE fn::essai_fichier($account: string, $key: string, $size: int) -> string {
        LET $tenant = (SELECT VALUE tenant FROM ONLY type::record($account));
        LET $bucket = (SELECT VALUE id FROM ONLY storage_bucket WHERE tenant = $tenant AND name = "lyxal-mail" LIMIT 1);
        LET $object = fn::storage_object_begin({ bucket: <string> $bucket, key: $key, filename: "message.eml", declared_size: $size }).data;
        fn::storage_object_commit({ object: <string> $object.id, size: $size, content_type: "message/rfc822", blake3: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262", content_key: "enc:v2:essai-files-1:QUJD" });
        RETURN <string> $object.id;
    };
    DEFINE FUNCTION OVERWRITE fn::essai_element($account: string, $n: int, $spam: object, $extra: object) -> object {
        LET $reserved = fn::mail_delivery_begin({ account: $account, size: 100, delivery_key: fn::essai_cle($n) }).data;
        RETURN object::extend({
            content: <string> $reserved.content, object: fn::essai_fichier($account, $reserved.storage_key, 100), received_at: time::now(), delivery_key: fn::essai_cle($n),
            envelope: { subject: "Offre", from: [{ name: "Expéditeur", address: "exp@ailleurs.test" }] }, structure: { type: "text/plain", size: 100 },
            message_id: string::concat("m", <string> $n, "@ailleurs.test"),
            reception: { spf: "pass", dkim: "pass", dmarc: "pass", iprev: "pass", antivirus: "not_scanned", spam: $spam, tls: true }
        }, $extra);
    };
    DEFINE FUNCTION OVERWRITE fn::essai_remise($account: string, $items: array) -> object {
        RETURN fn::mail_delivery_commit({ account: $account, items: $items });
    };
    DEFINE FUNCTION OVERWRITE fn::essai_echantillons($account: string) -> array {
        RETURN (SELECT label, source, state FROM mail_spam_sample WHERE account = type::record($account) ORDER BY labeled_at, id);
    };
    DEFINE FUNCTION OVERWRITE fn::essai_etiquette($message: any) -> any {
        LET $row = (SELECT account, content FROM ONLY type::record(<string> $message));
        RETURN (SELECT label, source FROM ONLY fn::mail_spam_sample_key($row.account, $row.content));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_compteurs_justes($tenant: record<auth_organization>) -> bool {
        LET $model = (SELECT ham_samples, spam_samples FROM ONLY fn::mail_spam_model_key($tenant));
        RETURN $model.ham_samples == count(SELECT VALUE id FROM mail_spam_sample WHERE tenant = $tenant AND label = "ham")
            AND $model.spam_samples == count(SELECT VALUE id FROM mail_spam_sample WHERE tenant = $tenant AND label = "spam");
    };
    DEFINE FUNCTION OVERWRITE fn::essai_evenements($type: string) -> array {
        RETURN (SELECT VALUE payload FROM event_outbox WHERE event_type = $type ORDER BY created_at);
    };
};

-- test: internes : surcharges de scores, mots-clés appris, identifiants, modèle actif, réglages par défaut, gardes et purges sans objet
{
    LET $jean = type::record(fn::essai_id("jean"));
    LET $settings = fn::mail_settings_effective({ tenant: auth_organization:alpha });
    RETURN fn::mail_spam_scores_check({ RBL_SPAMHAUS: 2.5, USER_ALLOW: -100 }).valid
        AND fn::mail_spam_scores_check({ rbl: 1 }).code == "CORE_VALIDATION_FORMAT"
        AND fn::mail_spam_scores_check({ RBL: 101 }).code == "CORE_VALIDATION_TOO_LARGE"
        AND fn::mail_spam_scores_check({ RBL: "fort" }).code == "CORE_VALIDATION_TYPE"
        AND fn::mail_spam_scores_check([1]).code == "CORE_VALIDATION_TYPE"
        AND fn::mail_spam_keyword_label([], ["$junk"]) == "spam" AND fn::mail_spam_keyword_label(["$seen"], ["$seen", "nonjunk"]) == "ham"
        AND fn::mail_spam_keyword_label(["$junk"], ["$junk", "travail"]) IS NONE AND fn::mail_spam_keyword_label([], ["$junk", "$notjunk"]) IS NONE
        AND fn::mail_spam_model_key(auth_organization:alpha) == mail_spam_model:alpha
        AND fn::mail_spam_sample_key($jean, mail_content:c1) == type::record("mail_spam_sample", string::concat(<string> record::id($jean), "_c1"))
        AND fn::mail_spam_reputation_key($jean, "ab") == type::record("mail_spam_reputation", string::concat(<string> record::id($jean), "_ab"))
        AND fn::mail_spam_model_active({ version: 1, object: storage_object:m, ham_samples: 100, spam_samples: 100 }, 100)
        AND !fn::mail_spam_model_active({ version: 2, object: NONE, ham_samples: 100, spam_samples: 100 }, 100)
        AND !fn::mail_spam_model_active({ version: 0, ham_samples: 100, spam_samples: 100 }, 100)
        AND !fn::mail_spam_model_active({ version: 3, ham_samples: 100, spam_samples: 99 }, 100)
        AND $settings.{ spam_enabled, spam_junk_score, spam_quarantine_score, spam_reject_score, spam_scores, spam_learning, spam_learn_replies, spam_traps, spam_dnsbl, spam_model_bits, spam_min_samples, spam_sample_retention_days, spam_quarantine_retention_days }
            == { spam_enabled: true, spam_junk_score: 5.0, spam_quarantine_score: NONE, spam_reject_score: NONE, spam_scores: {}, spam_learning: true, spam_learn_replies: true, spam_traps: true, spam_dnsbl: [], spam_model_bits: 20, spam_min_samples: 100, spam_sample_retention_days: 180, spam_quarantine_retention_days: 30 }
        AND fn::mail_spam_refusal("mail_spam_sample", { tenant: auth_organization:absente }, NONE) IS NONE
        AND fn::mail_spam_purge(10) == { samples: 0, reputation: 0, quarantine: 0 }
        AND fn::mail_spam_account_purge($jean, 10) == 0
        AND fn::mail_spam_tenant(auth_organization:beta) == auth_organization:beta;
};

-- test: internes : empreintes, résultat anti-spam d'une remise, élément d'inscription d'échantillons, portée des listes, geste sans apprentissage, compteurs sans objet
{
    LET $jean = type::record(fn::essai_id("jean"));
    LET $jean_id = fn::essai_id("jean");
    RETURN fn::mail_spam_hash_check("0123456789abcdef0123456789abcdef").valid
        AND !fn::mail_spam_hash_check("0123456789ABCDEF0123456789ABCDEF").valid AND !fn::mail_spam_hash_check("0123").valid
        AND fn::mail_spam_hashes_check([]).valid AND fn::mail_spam_hashes_check([fn::essai_empreinte(1), fn::essai_empreinte(2)]).value == [fn::essai_empreinte(1), fn::essai_empreinte(2)]
        AND !fn::mail_spam_hashes_check([fn::essai_empreinte(1), "XYZ"]).valid AND !fn::mail_spam_prepare_account_check({ account: $jean_id, reputation: array::map(<array> (0..9), |$n| fn::essai_empreinte($n)) }).valid
        AND !fn::mail_spam_hashes_check([string::concat(fn::essai_empreinte(1), " ", fn::essai_empreinte(2))]).valid AND !fn::mail_spam_hashes_check(NONE).valid
        AND fn::mail_spam_prepare_account_check({ account: $jean_id, reputation: [fn::essai_empreinte(1)] }).valid
        AND !fn::mail_spam_prepare_account_check({ account: $jean_id, reputation: [], replies: [] }).valid AND !fn::mail_spam_prepare_account_check("x").valid
        AND fn::mail_spam_listed(auth_organization:alpha, "absent@ailleurs.test") == []
        AND !fn::mail_spam_replied({ id: mail_mailbox:absent, account: $jean }, ["m1@ailleurs.test"])
        AND fn::mail_delivery_spam_check({ verdict: "junk", score: 6.5, percent: 65 }, false).valid
        AND fn::mail_delivery_spam_check({ verdict: "not_scanned" }, false).valid
        AND !fn::mail_delivery_spam_check({ verdict: "not_scanned", score: 1.0, percent: 10 }, false).valid
        AND !fn::mail_delivery_spam_check({ verdict: "ham" }, false).valid
        AND !fn::mail_delivery_spam_check({ verdict: "quarantine", score: 20.0, percent: 100 }, false).valid
        AND fn::mail_spam_sample_item_check({ sample: "mail_spam_sample:x" }).valid
        AND fn::mail_spam_sample_item_check({ sample: "mail_spam_sample:x", features: <bytes> "abc", reputation: [{ hash: "0123456789abcdef0123456789abcdef", kind: "dkim" }] }).valid
        AND !fn::mail_spam_sample_item_check({ sample: "mail_spam_sample:x", reputation: [{ hash: "0123456789abcdef0123456789abcdef", kind: "sent_to" }] }).valid
        AND !fn::mail_spam_sample_item_check({ sample: "mail_spam_sample:x", autre: 1 }).valid
        AND fn::mail_spam_sender_scope(NONE, auth_organization:alpha).scope_key == "organization"
        AND fn::mail_spam_sender_scope($jean, auth_organization:alpha).code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_spam_sender_scope($jean, NONE).scope_key == <string> record::id($jean)
        AND fn::mail_spam_sender_scope(mail_account:absent, NONE).code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_spam_gesture({ id: $jean, tenant: auth_organization:alpha }, [], "archive", "copy") == { written: 0 }
        AND fn::mail_spam_gesture({ id: $jean, tenant: auth_organization:alpha }, [], "inbox", "move") == { written: 0 }
        AND fn::mail_spam_counters_apply("mail_spam_reputation", NONE, { tenant: auth_organization:alpha }) IS NONE
        AND fn::mail_spam_counters_apply("mail_spam_sample", { tenant: auth_organization:absente, label: "ham" }, NONE) IS NONE;
};

-- test: réglages de l'installation (exploitant) : listes DNS (domaines en minuscules, sans doublon), modèle, conservation ; seuils par défaut de l'installation
RETURN fn::mail_settings_set({ spam_dnsbl: ["ZEN.Spamhaus.org", "zen.spamhaus.org", "bl.spamcop.net"], spam_dnsbl_key: "mail/dnsbl/spamhaus", spam_min_samples: 1, spam_model_bits: 18, spam_sample_retention_days: 30, spam_junk_score: 4.5 }).ok
    AND fn::mail_settings_effective({ tenant: auth_organization:alpha }).{ spam_dnsbl, spam_dnsbl_key, spam_min_samples, spam_model_bits, spam_junk_score }
        == { spam_dnsbl: ["zen.spamhaus.org", "bl.spamcop.net"], spam_dnsbl_key: "mail/dnsbl/spamhaus", spam_min_samples: 1, spam_model_bits: 18, spam_junk_score: 4.5 }
    AND fn::mail_settings_set({ spam_dnsbl: ["pas une zone"] }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_settings_set({ spam_model_bits: 30 }).error.code == "MAIL_INVALID_PARAMETERS";

-- test: réglages de l'organisation par l'administrateur : seuils, surcharges en nombres flottants (étendent celles de l'installation), apprentissage ; réglages de l'installation refusés ; surcharges invalides ; effacement
-- en tant que: admin
{
    LET $set = fn::mail_settings_set({ tenant: "auth_organization:alpha", spam_junk_score: 6, spam_quarantine_score: 12.5, spam_scores: { RBL_SPAMCOP: 3, USER_BLOCK: 20.5 } });
    LET $misplaced = fn::mail_settings_set({ tenant: "auth_organization:alpha", spam_min_samples: 5 });
    LET $bad = fn::mail_settings_set({ tenant: "auth_organization:alpha", spam_scores: { "pas un nom": 1 } });
    LET $effective = fn::mail_settings_get({ tenant: "auth_organization:alpha" }).data.effective;
    LET $cleared = fn::mail_settings_set({ tenant: "auth_organization:alpha", clear: ["spam_quarantine_score"] });
    RETURN $set.ok AND $set.data.spam_junk_score == 6.0 AND type::is_float($set.data.spam_scores.RBL_SPAMCOP)
        AND $misplaced.error.details.fields == { spam_min_samples: ["installation_only"] }
        AND $bad.error.details.fields == { spam_scores: ["CORE_VALIDATION_FORMAT"] }
        AND $effective.spam_junk_score == 6.0 AND $effective.spam_quarantine_score == 12.5 AND $effective.spam_scores == { RBL_SPAMCOP: 3.0, USER_BLOCK: 20.5 }
        AND $cleared.ok AND fn::mail_settings_effective({ tenant: auth_organization:alpha }).spam_quarantine_score IS NONE;
};

-- test: un membre ne règle pas l'anti-spam de son organisation
-- en tant que: jean
RETURN fn::mail_settings_set({ tenant: "auth_organization:alpha", spam_enabled: false }).error.code == "MAIL_PERMISSION_DENIED";

-- test: remise : verdict non analysé, verdict junk (mot-clé $junk dans Junk seulement), réponse reconnue apprise (échantillon sain reply), message envoyé rangé dans sent ; verdict rangé
{
    LET $jean = fn::essai_id("jean");
    LET $done = fn::essai_remise($jean, [
        fn::essai_element($jean, 1, { verdict: "not_scanned" }, {}),
        fn::essai_element($jean, 2, { verdict: "junk", score: 7.5, percent: 75 }, { targets: [{ special_use: "junk" }, { special_use: "archive" }] }),
        fn::essai_element($jean, 3, { verdict: "ham", score: -2.0, percent: 0 }, { learn: { label: "ham", source: "reply" } }),
        fn::essai_element($jean, 4, { verdict: "not_scanned" }, { targets: [{ special_use: "sent" }], message_id: "envoi-1@alpha.test" })
    ]);
    IF !$done.ok OR array::any($done.data.items, |$i| $i.error IS NOT NONE) { RETURN $done; };
    fn::essai_garder("message_inbox", <string> $done.data.items[0].messages[0].message);
    fn::essai_garder("message_junk", <string> $done.data.items[1].messages[0].message);
    fn::essai_garder("message_ham", <string> $done.data.items[2].messages[0].message);
    LET $junk = (SELECT keywords, reception FROM ONLY $done.data.items[1].messages[0].message);
    LET $archive = (SELECT VALUE keywords FROM ONLY $done.data.items[1].messages[1].message);
    RETURN $junk.keywords == ["$junk"] AND $archive == [] AND $junk.reception.spam == { verdict: "junk", score: 7.5, percent: 75 }
        AND (SELECT VALUE reception.spam FROM ONLY $done.data.items[0].messages[0].message) == { verdict: "not_scanned" }
        AND fn::essai_echantillons($jean) == [{ label: "ham", source: "reply", state: "pending" }]
        AND fn::essai_compteurs_justes(auth_organization:alpha)
        AND (SELECT VALUE bits FROM ONLY mail_spam_model:alpha) == 18;
};

-- test: remise : résultats anti-spam mal formés (score d'un message non analysé, verdict inconnu, pourcentage hors bornes, apprentissage d'une autre source) refusés
{
    LET $jean = fn::essai_id("jean");
    LET $element = |$n, $spam, $extra| fn::essai_element($jean, $n, $spam, $extra);
    RETURN fn::essai_remise($jean, [$element(9, { verdict: "not_scanned", score: 1.0, percent: 10 }, {})]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_remise($jean, [$element(10, { verdict: "quarantine", score: 1.0, percent: 10 }, {})]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_remise($jean, [$element(11, { verdict: "junk", score: 1.0, percent: 101 }, {})]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_remise($jean, [$element(12, { verdict: "junk", score: 1.0 }, {})]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_remise($jean, [$element(13, { verdict: "ham", score: 0.0, percent: 0 }, { learn: { label: "ham", source: "move" } })]).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: événement mail.message.received : verdict publié (spam), sans adresse ni sujet
{
    LET $payloads = fn::essai_evenements("mail.message.received");
    RETURN array::len($payloads) == 5 AND array::sort::asc($payloads.spam) == ["ham", "junk", "junk", "not_scanned", "not_scanned"]
        AND !(<string> $payloads CONTAINS "ailleurs.test") AND !(<string> $payloads CONTAINS "Offre");
};

-- test: gestes du titulaire : déplacement vers Junk (indésirable), hors de Junk (sain), déplacement vers la corbeille sans apprentissage, copie vers Junk (indésirable), mots-clés $NotJunk (inchangé) puis junk ; compteurs justes
-- en tant que: jean
{
    LET $moved = fn::mail_message_move({ messages: [fn::essai_garde("message_inbox")], target: fn::essai_id("jean_junk") });
    LET $after_move = fn::essai_etiquette($moved.data.moved[0].id);
    LET $back = fn::mail_message_move({ messages: [<string> $moved.data.moved[0].id], target: fn::essai_id("jean_inbox") });
    LET $after_back = fn::essai_etiquette($back.data.moved[0].id);
    LET $junk_to_trash = fn::mail_message_move({ messages: [fn::essai_garde("message_junk")], target: fn::essai_id("jean_trash") });
    LET $after_trash = fn::essai_etiquette($junk_to_trash.data.moved[0].id);
    LET $copied = fn::mail_message_copy({ messages: [fn::essai_garde("message_ham")], target: fn::essai_id("jean_junk") });
    LET $after_copy = fn::essai_etiquette(fn::essai_garde("message_ham"));
    LET $flag_ham = fn::mail_message_flags_set({ messages: [<string> $back.data.moved[0].id], add: ["$NotJunk"] });
    LET $after_notjunk = fn::essai_etiquette($back.data.moved[0].id);
    LET $flag_spam = fn::mail_message_flags_set({ messages: [<string> $back.data.moved[0].id], add: ["junk"] });
    LET $after_flags = fn::essai_etiquette($back.data.moved[0].id);
    RETURN $moved.ok AND $back.ok AND $junk_to_trash.ok AND $copied.ok AND $flag_ham.ok AND $flag_spam.ok
        AND $after_move == { label: "spam", source: "move" } AND $after_back == { label: "ham", source: "move" }
        AND $after_trash IS NONE AND $after_copy == { label: "spam", source: "copy" }
        AND $after_notjunk == { label: "ham", source: "move" } AND $after_flags == { label: "spam", source: "keyword" }
        AND count(SELECT VALUE id FROM mail_spam_sample WHERE account = type::record(fn::essai_id("jean"))) == 2;
};

-- test: compteurs du modèle tenus par la garde après les gestes (deux indésirables)
RETURN fn::essai_compteurs_justes(auth_organization:alpha) AND (SELECT ham_samples, spam_samples FROM ONLY mail_spam_model:alpha) == { ham_samples: 0, spam_samples: 2 };

-- test: retour du titulaire : messages réétiquetés (étiquette inchangée non réécrite), message d'un autre compte invisible
-- en tant que: jean
{
    LET $messages = (SELECT VALUE <string> id FROM mail_message WHERE account = type::record(fn::essai_id("jean")) AND mailbox = type::record(fn::essai_id("jean_inbox")));
    LET $ham = fn::mail_spam_feedback({ messages: $messages, label: "ham" });
    LET $again = fn::mail_spam_feedback({ messages: $messages, label: "ham" });
    LET $foreign = fn::mail_spam_feedback({ messages: [fn::essai_id("marie_inbox")], label: "spam" });
    LET $bad = fn::mail_spam_feedback({ messages: $messages, label: "peut-être" });
    RETURN array::len($messages) == 2 AND $ham.data.recorded == 2 AND $again.data.recorded == 0
        AND $foreign.error.code == "MAIL_INVALID_PARAMETERS" AND $bad.error.code == "MAIL_INVALID_PARAMETERS"
        AND array::distinct((SELECT VALUE source FROM mail_spam_sample WHERE account = type::record(fn::essai_id("jean")))) == ["feedback"];
};

-- test: compteurs du modèle déplacés par le réétiquetage (deux sains)
RETURN fn::essai_compteurs_justes(auth_organization:alpha) AND (SELECT ham_samples, spam_samples FROM ONLY mail_spam_model:alpha) == { ham_samples: 2, spam_samples: 0 };

-- test: un autre membre ne voit pas les échantillons de jean et ne peut pas lui donner de retour
-- en tant que: marie
{
    LET $message = fn::essai_garde("message_ham");
    RETURN count(SELECT VALUE id FROM mail_spam_sample) == 0
        AND fn::mail_spam_feedback({ messages: [$message], label: "spam" }).error.code == "MAIL_MESSAGE_NOT_FOUND";
};

-- test: écriture directe d'un échantillon par le titulaire : traits fournis refusés par la garde
-- en tant que: jean
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
{
    LET $content = (SELECT VALUE content FROM ONLY type::record(fn::essai_garde("message_ham")));
    UPDATE fn::mail_spam_sample_key(type::record(fn::essai_id("jean")), $content) SET state = "trained";
};

-- test: écriture directe : l'administrateur ne fausse pas les compteurs du modèle (champ fermé) et ne fait pas avancer sa version (garde)
-- en tant que: admin
{
    LET $earlier = (SELECT ham_samples, spam_samples, version FROM ONLY mail_spam_model:alpha);
    UPDATE mail_spam_model:alpha SET ham_samples = 1000;
    LET $later = (SELECT ham_samples, spam_samples, version FROM ONLY mail_spam_model:alpha);
    RETURN $earlier == $later AND $later.ham_samples > 0;
};

-- test: écriture directe du modèle par l'administrateur hors remise à zéro refusée
-- en tant que: admin
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
UPDATE mail_spam_model:alpha SET version = 5;

-- test: l'administrateur coupe l'apprentissage de son organisation
-- en tant que: admin
RETURN fn::mail_settings_set({ tenant: "auth_organization:alpha", spam_learning: false }).ok;

-- test: organisation sans apprentissage : retour refusé (MAIL_SPAM_LEARNING_DISABLED), déplacement vers Junk sans échantillon, aucun échantillon écrit
-- en tant que: jean
{
    LET $count = count(SELECT VALUE id FROM mail_spam_sample WHERE account = type::record(fn::essai_id("jean")));
    LET $feedback = fn::mail_spam_feedback({ messages: [fn::essai_garde("message_ham")], label: "spam" });
    LET $moved = fn::mail_message_move({ messages: [fn::essai_garde("message_ham")], target: fn::essai_id("jean_archive") });
    fn::essai_garder("message_ham", <string> $moved.data.moved[0].id);
    LET $learned = fn::mail_spam_learn({ id: type::record(fn::essai_id("jean")), tenant: auth_organization:alpha }, fn::mail_settings_effective({ tenant: auth_organization:alpha }), [{ content: mail_content:absent, label: "spam", source: "feedback" }]);
    RETURN $feedback.error.code == "MAIL_SPAM_LEARNING_DISABLED" AND $moved.ok AND $learned == { written: 0 }
        AND count(SELECT VALUE id FROM mail_spam_sample WHERE account = type::record(fn::essai_id("jean"))) == $count;
};

-- test: l'administrateur rétablit l'apprentissage (valeur de l'installation)
-- en tant que: admin
RETURN fn::mail_settings_set({ tenant: "auth_organization:alpha", clear: ["spam_learning"] }).ok AND fn::mail_settings_effective({ tenant: auth_organization:alpha }).spam_learning;

-- test: listes du titulaire : approuvé (adresse mise en minuscules), domaine bloqué, doublon, invalide, liste filtrée et paginée, retrait
-- en tant que: jean
{
    LET $allow = fn::mail_spam_sender_add({ kind: "allow", value: " Chef@Partenaire.TEST " });
    LET $block = fn::mail_spam_sender_add({ account: fn::essai_id("jean"), kind: "block", value: "@Pourriel.test" });
    LET $twice = fn::mail_spam_sender_add({ kind: "block", value: "chef@partenaire.test" });
    LET $invalid = fn::mail_spam_sender_add({ kind: "block", value: "pas une adresse" });
    LET $bad_domain = fn::mail_spam_sender_add({ kind: "block", value: "@-mauvais" });
    LET $temp = fn::mail_spam_sender_add({ kind: "block", value: "@temporaire.test" });
    LET $page = fn::mail_spam_sender_list({ limit: 2 }).data;
    LET $next = fn::mail_spam_sender_list({ cursor: <string> $page.cursor }).data;
    LET $blocks = fn::mail_spam_sender_list({ kind: "block" }).data;
    LET $removed = fn::mail_spam_sender_remove({ entry: <string> $temp.data.entry });
    LET $again = fn::mail_spam_sender_remove({ entry: <string> $temp.data.entry });
    fn::essai_garder("allow", <string> $allow.data.entry);
    RETURN $allow.data.value == "chef@partenaire.test" AND $allow.data.kind == "allow"
        AND $block.data.value == "@pourriel.test"
        AND $twice.error.code == "MAIL_SPAM_SENDER_EXISTS" AND $invalid.error.code == "MAIL_SPAM_SENDER_INVALID" AND $bad_domain.error.code == "MAIL_SPAM_SENDER_INVALID"
        AND array::len($page.items) == 2 AND $page.cursor IS NOT NONE AND array::len($next.items) == 1 AND $next.cursor IS NONE
        AND array::sort::asc($blocks.items.value) == ["@pourriel.test", "@temporaire.test"]
        AND $removed.data.entry == $temp.data.entry AND $again.error.code == "MAIL_SPAM_SENDER_NOT_FOUND"
        AND fn::mail_spam_sender_add({ tenant: "auth_organization:alpha", kind: "block", value: "@x.test" }).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_spam_sender_add({ account: fn::essai_id("jean"), tenant: "auth_organization:alpha", kind: "block", value: "@x.test" }).error.code == "MAIL_INVALID_PARAMETERS"
        -- Domaine accentué : à écrire sous sa forme ASCII (xn--…), la seule comparée à la réception
        AND array::all(["@café.test", "chef@café.test"], |$v| fn::mail_spam_sender_add({ kind: "block", value: $v }).error.code == "MAIL_SPAM_SENDER_INVALID");
};

-- test: listes : un autre membre ne lit ni ne retire celles de jean ; l'administrateur tient celle de l'organisation, sans lire celles des comptes
-- en tant que: admin
{
    LET $foreign = fn::mail_spam_sender_list({ account: fn::essai_id("jean") });
    LET $remove = fn::mail_spam_sender_remove({ entry: fn::essai_garde("allow") });
    LET $org = fn::mail_spam_sender_add({ tenant: "auth_organization:alpha", kind: "allow", value: "@partenaire.test" });
    LET $org_block = fn::mail_spam_sender_add({ kind: "block", value: "@ailleurs.test", tenant: "auth_organization:alpha" });
    LET $list = fn::mail_spam_sender_list({ tenant: "auth_organization:alpha" }).data;
    RETURN $foreign.error.code == "MAIL_ACCOUNT_NOT_FOUND" AND $remove.error.code == "MAIL_SPAM_SENDER_NOT_FOUND"
        AND $org.ok AND $org_block.ok AND array::sort::asc($list.items.value) == ["@ailleurs.test", "@partenaire.test"]
        AND fn::mail_spam_sender_list({ tenant: "auth_organization:beta" }).error.code == "MAIL_PERMISSION_DENIED";
};

-- test: limite de la liste d'un compte par la fonction (500 entrées) puis par la garde (écriture directe)
{
    LET $marie = type::record(fn::essai_id("marie"));
    FOR $n IN <array> (0..500) {
        CREATE type::record("mail_spam_sender", string::concat("lim", <string> $n)) CONTENT { tenant: auth_organization:alpha, account: $marie, kind: "block", value: string::concat("@d", <string> $n, ".test") };
    };
    LET $limit = fn::mail_spam_sender_add({ account: <string> $marie, kind: "block", value: "@encore.test" });
    RETURN $limit.error.code == "MAIL_SPAM_SENDER_LIMIT" AND $limit.error.details.limit == 500;
};

-- test: limite de la liste par la garde : écriture directe au-delà de 500 entrées refusée
-- attendu-erreur: MAIL_SPAM_SENDER_LIMIT
CREATE mail_spam_sender:lim_trop CONTENT { tenant: auth_organization:alpha, account: type::record(fn::essai_id("marie")), kind: "block", value: "@trop.test" };

-- test: préparation du verdict (compte de service) : listes (approuvé seulement pour un expéditeur authentifié, domaine d'organisation), réputation existante, réponse reconnue dans sent, modèle, réglages
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    LET $marie = fn::essai_id("marie");
    UPSERT fn::mail_spam_reputation_key(type::record($jean), fn::essai_empreinte(1)) CONTENT { tenant: auth_organization:alpha, account: type::record($jean), kind: "from", ham: 2, spam: 0, last: ["ham", "ham"] };
    LET $accounts = [{ account: $jean, reputation: [fn::essai_empreinte(1), fn::essai_empreinte(2)] }, { account: $marie, reputation: [] }];
    LET $replies = ["inconnu@alpha.test", "envoi-1@alpha.test"];
    LET $signed = fn::mail_spam_prepare({ tenant: "auth_organization:alpha", accounts: $accounts, replies: $replies, sender: { address: "Chef@partenaire.test", domain: "partenaire.test", org_domain: "partenaire.test", authenticated: true } });
    LET $forged = fn::mail_spam_prepare({ tenant: "auth_organization:alpha", accounts: $accounts, replies: $replies, sender: { address: "chef@partenaire.test", domain: "partenaire.test", authenticated: false } });
    LET $blocked = fn::mail_spam_prepare({ tenant: "auth_organization:alpha", accounts: $accounts, replies: $replies, sender: { address: "x@ailleurs.test", domain: "ailleurs.test", authenticated: true } });
    LET $none = fn::mail_spam_prepare({ tenant: "auth_organization:alpha", accounts: [{ account: $jean, reputation: [] }] });
    IF !$signed.ok { RETURN $signed; };
    RETURN $signed.data.accounts == [
            { account: type::record($jean), allow: true, block: false, replied: true },
            { account: type::record($marie), allow: true, block: false, replied: false }
        ]
        AND $signed.data.reputation == [{ account: type::record($jean), hash: fn::essai_empreinte(1), ham: 2, spam: 0, last: ["ham", "ham"] }]
        AND $forged.data.accounts.allow == [false, false]
        AND $blocked.data.accounts.block == [true, true] AND $blocked.data.accounts.allow == [false, false]
        AND $none.data.accounts[0].{ allow, block, replied } == { allow: false, block: false, replied: false }
        AND $signed.data.model == { version: 0, bits: 18, active: false, reset_at: NONE }
        AND $signed.data.settings.{ junk_score, scores, min_samples, dnsbl } == { junk_score: 6.0, scores: { RBL_SPAMCOP: 3.0, USER_BLOCK: 20.5 }, min_samples: 1, dnsbl: ["zen.spamhaus.org", "bl.spamcop.net"] };
};

-- test: préparation refusée : compte d'une autre organisation, comptes en double, empreinte mal formée, membre sans droit
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    RETURN fn::mail_spam_prepare({ tenant: "auth_organization:alpha", accounts: [{ account: fn::essai_id("autre"), reputation: [] }] }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_spam_prepare({ tenant: "auth_organization:alpha", accounts: [{ account: $jean, reputation: [] }, { account: $jean, reputation: [] }] }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_spam_prepare({ tenant: "auth_organization:alpha", accounts: [{ account: $jean, reputation: ["XYZ"] }] }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: la préparation est réservée au compte de service
-- en tant que: jean
RETURN fn::mail_spam_prepare({ tenant: "auth_organization:alpha", accounts: [{ account: fn::essai_id("jean"), reputation: [] }] }).error.code == "MAIL_PERMISSION_DENIED";

-- test: clé de hachage du modèle : posée une fois (la première gagne), enveloppe qui nomme une autre clé
-- en tant que: worker
{
    LET $first = fn::mail_spam_key_set({ tenant: "auth_organization:alpha", sealed: "enc:v2:files-alpha:QUJD", key_id: "files-alpha" });
    LET $second = fn::mail_spam_key_set({ tenant: "auth_organization:alpha", sealed: "enc:v2:files-alpha:REVG", key_id: "files-alpha" });
    LET $mismatch = fn::mail_spam_key_set({ tenant: "auth_organization:alpha", sealed: "enc:v2:files-x:QUJD", key_id: "files-alpha" });
    RETURN $first.data.created AND $first.data.sealed == "enc:v2:files-alpha:QUJD" AND !$second.data.created AND $second.data.sealed == "enc:v2:files-alpha:QUJD"
        AND $mismatch.error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: clé de hachage : jamais remplacée par une autre, même par le compte de service (garde)
-- en tant que: worker
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
UPDATE mail_spam_model:alpha SET key = { sealed: "enc:v2:files-alpha:WFla", key_id: "files-alpha", created_at: time::now() };

-- test: état du modèle par l'administrateur (sans clé ni bail) ; membre refusé ; organisation sans modèle
-- en tant que: admin
{
    LET $status = fn::mail_spam_model_status({}).data;
    LET $read = (SELECT * FROM ONLY mail_spam_model:alpha);
    RETURN $status.version == 0 AND !$status.active AND $status.ham_samples + $status.spam_samples == 2
        AND $read.key IS NONE AND $read.lease IS NONE AND $read.tenant == auth_organization:alpha
        AND fn::mail_spam_model_status({ tenant: "auth_organization:beta" }).error.code == "MAIL_PERMISSION_DENIED";
};

-- test: état du modèle : membre refusé ; autre organisation sans modèle
-- en tant que: autre
RETURN fn::mail_spam_model_status({}).error.code == "MAIL_SPAM_MODEL_NOT_FOUND"
    AND fn::mail_spam_model_reset({}).error.code == "MAIL_SPAM_MODEL_NOT_FOUND"
    AND fn::mail_spam_model_status({ tenant: "auth_organization:alpha" }).error.code == "MAIL_PERMISSION_DENIED";

-- test: échantillons sous bail : réservation par un nœud, seconde réservation vide, traits et réputation rangés, bail perdu, échantillon absent, réétiquetage puis réputation déplacée
-- en tant que: worker
{
    LET $claim = fn::mail_spam_sample_claim({ node: "n1", generation: 1, limit: 1 }).data;
    LET $empty_claim = fn::mail_spam_sample_claim({ node: "n2", generation: 1 }).data;
    LET $none_left = fn::mail_spam_sample_claim({ node: "n3", generation: 1 }).data;
    LET $first = $claim.samples[0];
    LET $identities = [{ hash: fn::essai_empreinte(5), kind: "from" }, { hash: fn::essai_empreinte(6), kind: "ip" }];
    LET $lost = fn::mail_spam_sample_record({ node: "n1", generation: 2, items: [{ sample: <string> $first.sample, features: <bytes> "x" }] }).data;
    LET $recorded = fn::mail_spam_sample_record({ node: "n1", generation: 1, items: [
        { sample: <string> $first.sample, features: <bytes> "traits", reputation: $identities },
        { sample: "mail_spam_sample:absent" }
    ] }).data;
    LET $row = (SELECT state, applied, features, lease, reputation FROM ONLY $first.sample);
    LET $rep = (SELECT kind, ham, spam, last FROM fn::mail_spam_reputation_key($first.account, fn::essai_empreinte(5)));
    fn::essai_garder("sample", <string> $first.sample);
    fn::essai_garder("sample_label", $first.label);
    RETURN array::len($claim.samples) == 1 AND $claim.until > time::now() AND array::len($empty_claim.samples) == 1 AND $empty_claim.samples[0].sample != $first.sample
        AND $none_left == { samples: [], until: NONE }
        AND $lost == { recorded: 0, lost: [$first.sample], missing: [] }
        AND $recorded == { recorded: 1, lost: [], missing: [mail_spam_sample:absent] }
        AND $row.state == "trained" AND $row.applied == $first.label AND $row.features == <bytes> "traits" AND $row.lease IS NONE AND $row.reputation == $identities
        AND $rep[0].kind == "from" AND (IF $first.label = "ham" { $rep[0].ham == 1 AND $rep[0].spam == 0 } ELSE { $rep[0].spam == 1 AND $rep[0].ham == 0 }) AND $rep[0].last == [$first.label]
        AND fn::mail_spam_sample_record({ node: "n1", generation: 1, items: [] }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_spam_sample_record({ node: "n1", generation: 1, items: [{ sample: "mail_spam_sample:x" }, { sample: "mail_spam_sample:x" }] }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_spam_sample_record({ node: "n1", generation: 1, items: [{ sample: "mail_spam_sample:x", reputation: [{ hash: "zz", kind: "from" }] }] }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: réétiquetage d'un échantillon appris par le titulaire : remis à apprendre, traits gardés
-- en tant que: jean
{
    LET $sample = type::record(fn::essai_garde("sample"));
    LET $content = (SELECT VALUE content FROM ONLY $sample);
    LET $other = IF fn::essai_garde("sample_label") = "ham" { "spam" } ELSE { "ham" };
    LET $messages = (SELECT VALUE <string> id FROM mail_message WHERE content = $content);
    LET $fed = fn::mail_spam_feedback({ messages: $messages, label: $other });
    LET $row = (SELECT state, label, applied, features FROM ONLY $sample);
    RETURN $fed.data.recorded == 1 AND $row.state == "pending" AND $row.label == $other AND $row.applied == fn::essai_garde("sample_label") AND $row.features == <bytes> "traits";
};

-- test: réputation déplacée par le nouvel apprentissage (ancienne étiquette retirée, nouvelle ajoutée, une fois)
-- en tant que: worker
{
    LET $sample = type::record(fn::essai_garde("sample"));
    LET $claim = fn::mail_spam_sample_claim({ node: "n1", generation: 3, limit: 2000 }).data;
    LET $recorded = fn::mail_spam_sample_record({ node: "n1", generation: 3, items: [{ sample: <string> $sample }] }).data;
    LET $account = (SELECT VALUE account FROM ONLY $sample);
    LET $rep = (SELECT ham, spam, last FROM ONLY fn::mail_spam_reputation_key($account, fn::essai_empreinte(5)));
    LET $old = fn::essai_garde("sample_label");
    RETURN $sample IN $claim.samples.sample AND $recorded.recorded == 1
        AND (IF $old = "ham" { $rep.ham == 0 AND $rep.spam == 1 } ELSE { $rep.ham == 1 AND $rep.spam == 0 })
        AND $rep.last == [$old, IF $old = "ham" { "spam" } ELSE { "ham" }];
};

-- test: retard de l'apprentissage et contenu à relire : un échantillon à apprendre sans traits est rendu avec son fichier, sa taille et le domaine du compte ; plus aucun à apprendre ensuite
-- en tant que: worker
{
    LET $sample = type::record(fn::essai_garde("sample"));
    UPDATE $sample SET state = "pending", features = NONE, lease = NONE;
    LET $late = fn::mail_spam_training_backlog({}).data;
    LET $claim = fn::mail_spam_sample_claim({ node: "n4", generation: 1, limit: 2000 }).data;
    LET $mine = array::find($claim.samples, |$s| $s.sample = $sample);
    fn::mail_spam_sample_record({ node: "n4", generation: 1, items: array::map($claim.samples, |$s| { sample: <string> $s.sample, features: <bytes> "traits" }) });
    LET $busy = (SELECT VALUE id FROM mail_spam_sample WHERE state = "pending");
    UPDATE $busy SET state = "trained", lease = NONE, features = <bytes> "autres";
    RETURN $late.oldest IS NOT NONE AND $late.waiting_seconds >= 0
        AND type::is_record($mine.object, "storage_object") AND $mine.size == 100 AND $mine.domain == "alpha.test" AND $mine.features IS NONE
        AND fn::mail_spam_training_backlog({}).data == { oldest: NONE, waiting_seconds: 0 };
};

-- test: pages d'échantillons relus par l'entraîneur : du plus récent au plus ancien, page par page à égalité de date, une étiquette à la fois, jamais ceux d'une autre organisation
-- en tant que: worker
{
    UPDATE mail_spam_sample SET labeled_at = d"2026-12-01T00:00:00Z" WHERE tenant = auth_organization:alpha;
    LET $walk = |$label: string| {
        LET $size = count(SELECT VALUE id FROM mail_spam_sample WHERE tenant = auth_organization:alpha AND label = $label);
        RETURN array::fold(<array> (0..($size + 1)), { seen: [], cursor: NONE, open: true }, |$acc, $i| {
            IF !$acc.open { RETURN $acc; };
            LET $page = fn::mail_spam_sample_page(object::extend({ tenant: "auth_organization:alpha", label: $label, limit: 1 }, IF $acc.cursor IS NONE { {} } ELSE { { cursor: $acc.cursor } })).data;
            RETURN { seen: array::concat($acc.seen, $page.samples.sample), cursor: $page.cursor, open: $page.cursor IS NOT NONE };
        }).seen;
    };
    LET $ham = $walk("ham");
    LET $spam = $walk("spam");
    LET $all = (SELECT VALUE id FROM mail_spam_sample WHERE tenant = auth_organization:alpha);
    LET $page = fn::mail_spam_sample_page({ tenant: "auth_organization:alpha", label: "ham", trained: true }).data;
    RETURN array::len($all) >= 2 AND array::len($ham) + array::len($spam) == array::len($all) AND array::len(array::distinct(array::concat($ham, $spam))) == array::len($all)
        AND array::len($page.samples) == array::len($ham) AND $page.cursor IS NONE AND array::all($page.samples, |$s| type::is_bytes($s.features))
        AND fn::mail_spam_sample_page({ tenant: "auth_organization:beta", label: "ham" }).data == { samples: [], cursor: NONE }
        AND fn::mail_spam_sample_page({ tenant: "auth_organization:alpha", label: "junk" }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: échantillons et modèle réservés au compte de service
-- en tant que: jean
RETURN fn::mail_spam_model_open({ tenant: "auth_organization:alpha" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_spam_sample_page({ tenant: "auth_organization:alpha", label: "ham" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_spam_retrain_due({}).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_spam_training_backlog({}).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_spam_sample_claim({ node: "n1", generation: 1 }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_spam_sample_record({ node: "n1", generation: 1, items: [{ sample: "mail_spam_sample:x" }] }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_spam_model_claim({ tenant: "auth_organization:alpha", node: "n1" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_spam_model_commit({ tenant: "auth_organization:alpha", node: "n1", generation: 1, version: 1 }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_spam_key_set({ tenant: "auth_organization:alpha", sealed: "enc:v2:k:QUJD", key_id: "k" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_spam_sent_record({ items: [{ account: fn::essai_id("jean"), hash: fn::essai_empreinte(9) }] }).error.code == "MAIL_PERMISSION_DENIED";

-- préparation: fichiers du modèle dans le bucket du courrier d'alpha
{
    fn::essai_garder("model_1", fn::essai_fichier(fn::essai_id("jean"), "spam/model-1", 64));
    fn::essai_garder("model_2", fn::essai_fichier(fn::essai_id("jean"), "spam/model-2", 64));
    fn::essai_garder("model_beta", fn::essai_fichier(fn::essai_id("autre"), "spam/model-b", 64));
};

-- test: bail du modèle : pris par n1 (génération 1), refusé à n2, renouvelé par n1 ; version écrite (fichier, entraînement, événement) ; version, fichier, génération ou nœud faux refusés ; fichier remplacé rangé parmi les retirés, puis supprimé ; bail rendu
-- en tant que: worker
{
    LET $n1 = fn::mail_spam_model_claim({ tenant: "auth_organization:alpha", node: "n1" }).data;
    LET $n2 = fn::mail_spam_model_claim({ tenant: "auth_organization:alpha", node: "n2" }).data;
    LET $renewed = fn::mail_spam_model_claim({ tenant: "auth_organization:alpha", node: "n1", lease_seconds: 600 }).data;
    LET $base = { tenant: "auth_organization:alpha", node: "n1", generation: 1 };
    LET $v1 = fn::mail_spam_model_commit(object::extend($base, { version: 1, object: fn::essai_garde("model_1"), kind: "online" }));
    LET $stale = fn::mail_spam_model_commit(object::extend($base, { version: 1, object: fn::essai_garde("model_2"), kind: "online" }));
    LET $foreign = fn::mail_spam_model_commit(object::extend($base, { version: 2, object: fn::essai_garde("model_beta"), kind: "full" }));
    LET $half = fn::mail_spam_model_commit(object::extend($base, { version: 2, object: fn::essai_garde("model_2") }));
    LET $wrong_generation = fn::mail_spam_model_commit({ tenant: "auth_organization:alpha", node: "n1", generation: 2, version: 2, object: fn::essai_garde("model_2"), kind: "full" });
    LET $wrong_node = fn::mail_spam_model_commit({ tenant: "auth_organization:alpha", node: "n2", generation: 1, version: 1 });
    LET $v2 = fn::mail_spam_model_commit(object::extend($base, { version: 2, object: fn::essai_garde("model_2"), kind: "full" }));
    LET $cleared = fn::mail_spam_model_commit(object::extend($base, { version: 2, cleared: [fn::essai_garde("model_1")], release: true }));
    LET $model = (SELECT version, object, retired, lease, trained_kind, trained_at, retrained_at FROM ONLY mail_spam_model:alpha);
    RETURN $n1.acquired AND $n1.generation == 1 AND $n1.key.key_id == "files-alpha" AND $n1.version == 0 AND $n1.bits == 18
        AND $n2 == { acquired: false } AND $renewed.acquired AND $renewed.generation == 1 AND $renewed.until > $n1.until
        AND $v1.data == { version: 1, retired: [] }
        AND $stale.error.code == "MAIL_INVALID_PARAMETERS" AND $foreign.error.code == "MAIL_INVALID_PARAMETERS" AND $half.error.code == "MAIL_INVALID_PARAMETERS"
        AND $wrong_generation.error.code == "MAIL_SPAM_LEASE_LOST" AND $wrong_node.error.code == "MAIL_SPAM_LEASE_LOST"
        AND $v2.data == { version: 2, retired: [type::record(fn::essai_garde("model_1"))] }
        AND $cleared.data == { version: 2, retired: [] }
        AND $model.version == 2 AND $model.object == type::record(fn::essai_garde("model_2")) AND $model.lease IS NONE AND $model.trained_kind == "full" AND $model.retrained_at IS NOT NONE
        AND fn::mail_spam_model_claim({ tenant: "auth_organization:alpha", node: "n2" }).data.generation == 2
        AND fn::mail_spam_model_claim({ tenant: "auth_organization:beta", node: "n2" }).error.code == "MAIL_SPAM_MODEL_NOT_FOUND"
        AND fn::mail_spam_model_commit({ tenant: "auth_organization:beta", node: "n2", generation: 1, version: 1 }).error.code == "MAIL_SPAM_MODEL_NOT_FOUND";
};

-- test: modèle ouvert par un nœud qui juge (clé scellée, fichier) ; réentraînement dû après une étiquette changée, soldé par le réentraînement complet qui l'a vue, pas par un plus ancien ; fichiers retirés à supprimer
-- en tant que: worker
{
    LET $opened = fn::mail_spam_model_open({ tenant: "auth_organization:alpha" }).data;
    LET $model = mail_spam_model:alpha;
    LET $changed = (SELECT VALUE relabeled_at FROM ONLY $model);
    LET $due = fn::mail_spam_retrain_due({}).data;
    UPDATE $model SET lease = NONE;
    LET $claim = fn::mail_spam_model_claim({ tenant: "auth_organization:alpha", node: "n5" }).data;
    LET $base = { tenant: "auth_organization:alpha", node: "n5", generation: $claim.generation };
    UPDATE $model SET object = NONE;
    LET $half = fn::mail_spam_retrain_due({}).data;
    UPDATE $model SET object = type::record(fn::essai_garde("model_2")), retired = [type::record(fn::essai_garde("model_1"))], relabeled_at = NONE;
    LET $clean = fn::mail_spam_retrain_due({ limit: 1 }).data;
    UPDATE $model SET retired = [], relabeled_at = $changed;
    fn::essai_garder("reprise", $base);
    RETURN $opened.version == 2 AND $opened.bits == 18 AND $opened.object == type::record(fn::essai_garde("model_2")) AND $opened.key.key_id == "files-alpha"
        AND fn::mail_spam_model_open({ tenant: "auth_organization:beta" }).error.code == "MAIL_SPAM_MODEL_NOT_FOUND"
        AND $changed IS NOT NONE AND $claim.relabeled_at == $changed
        AND $due.models == [{ tenant: auth_organization:alpha, retrain: true }] AND $due.next IS NONE
        AND $half.models == []
        AND $clean.models == [{ tenant: auth_organization:alpha, retrain: false }] AND $clean.next == $model
        AND fn::mail_spam_retrain_due({ limit: 1, after: "mail_spam_model:alpha" }).data == { models: [], next: NONE };
};

-- test: étiquette changée pendant un réentraînement complet : reste due ; soldée par le suivant
-- en tant que: worker
{
    LET $base = fn::essai_garde("reprise");
    LET $changed = (SELECT VALUE relabeled_at FROM ONLY mail_spam_model:alpha);
    fn::mail_spam_model_commit(object::extend($base, { version: 3, object: fn::essai_garde("model_1"), kind: "full", relabeled_at: $changed - 1s }));
    LET $still = (SELECT VALUE relabeled_at FROM ONLY mail_spam_model:alpha);
    fn::mail_spam_model_commit(object::extend($base, { version: 4, object: fn::essai_garde("model_2"), kind: "full", relabeled_at: $changed, cleared: [fn::essai_garde("model_1")] }));
    LET $final = (SELECT version, relabeled_at, retired FROM ONLY mail_spam_model:alpha);
    UPDATE mail_spam_model:alpha SET version = 4, retired = [], lease = NONE;
    RETURN $still == $changed AND $final.version == 4 AND $final.relabeled_at IS NONE;
};

-- test: événements mail.spam.model_trained : une publication par version, sans donnée personnelle
{
    LET $events = fn::essai_evenements("mail.spam.model_trained");
    RETURN $events.version == [1, 2, 3, 4] AND $events.kind == ["online", "full", "full", "full"] AND object::keys($events[0]) == ["at", "ham_samples", "kind", "spam_samples", "tenant", "version"];
};

-- test: modèle actif quand il est entraîné et a assez d'échantillons des deux sortes (réglage de l'installation : 2)
-- en tant que: admin
RETURN fn::mail_spam_model_status({}).data.{ active, version } == { active: true, version: 4 };

-- test: destinataires écrits comptés sains (sent_to) ; compte absent ignoré ; empreinte en majuscules refusée
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    LET $sent = fn::mail_spam_sent_record({ items: [{ account: $jean, hash: fn::essai_empreinte(9) }, { account: $jean, hash: fn::essai_empreinte(9) }, { account: "mail_account:absent", hash: fn::essai_empreinte(9) }] });
    LET $rep = (SELECT kind, ham, spam, last FROM ONLY fn::mail_spam_reputation_key(type::record($jean), fn::essai_empreinte(9)));
    RETURN $sent.data.recorded == 2 AND $rep == { kind: "sent_to", ham: 2, spam: 0, last: ["ham", "ham"] }
        AND fn::mail_spam_sent_record({ items: [{ account: $jean, hash: string::uppercase(fn::essai_empreinte(9)) }] }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_spam_sent_record({ items: [] }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- préparation: aides de la quarantaine : élément retenu, état d'un compte
{
    DEFINE FUNCTION OVERWRITE fn::essai_retenu($account: string, $n: int, $reason: string, $extra: object) -> object {
        RETURN fn::essai_element($account, $n, { verdict: "quarantine", score: 22.5, percent: 100 }, object::extend({ targets: [{ quarantine: $reason }] }, $extra));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_compte($account: string) -> object {
        RETURN (SELECT used_bytes, message_count, quarantine_count, quarantine_oldest FROM ONLY type::record($account));
    };
    DEFINE FUNCTION OVERWRITE fn::essai_volume_juste($account: string) -> bool {
        LET $id = type::record($account);
        RETURN (SELECT VALUE used_bytes FROM ONLY $id) == math::sum(SELECT VALUE size FROM mail_message WHERE account = $id) + math::sum(SELECT VALUE size FROM mail_quarantine WHERE account = $id AND released_at IS NONE);
    };
};

-- test: quarantaine : remise retenue hors des boîtes, contenu lu une fois, place comptée, événement sans donnée personnelle, rejeu reconnu
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    LET $avant = fn::essai_compte($jean);
    LET $item = fn::essai_retenu($jean, 40, "score", { received_at: time::now() - 2h });
    LET $done = fn::essai_remise($jean, [$item]).data.items[0];
    LET $row = (SELECT * FROM ONLY type::record(<string> $done.quarantine));
    LET $apres = fn::essai_compte($jean);
    LET $again = fn::essai_remise($jean, [$item]).data.items[0];
    LET $begin = fn::mail_delivery_begin({ account: $jean, size: 100, delivery_key: fn::essai_cle(40) }).data;
    fn::essai_garder("q1", <string> $done.quarantine);
    fn::essai_garder("q1_content", <string> $row.content);
    RETURN $done.messages == [] AND !$done.duplicate AND !$done.discarded AND $row.reason == "score" AND $row.score == 22.5 AND $row.size == 100
        AND $row.envelope == { from: "Expéditeur <exp@ailleurs.test>", subject: "Offre" } AND $row.expires_at > time::now() + 29d
        AND (SELECT refs, state, expires_at FROM ONLY $row.content) == { refs: 1, state: "stored", expires_at: NONE }
        AND $apres.used_bytes == $avant.used_bytes + 100 AND $apres.message_count == $avant.message_count AND $apres.quarantine_count == 1 AND $apres.quarantine_oldest == $row.received_at
        AND $again.duplicate AND $begin.duplicate AND $begin.messages == [] AND fn::essai_compte($jean) == $apres
        AND count(SELECT VALUE id FROM mail_message WHERE content = $row.content) == 0;
};

-- test: quarantaine : l'événement ne porte ni expéditeur, ni sujet, ni score ; aucun mail.message.received
{
    LET $publie = array::last(fn::essai_evenements("mail.spam.quarantined"));
    RETURN $publie.{ tenant, account, quarantine, reason } == { tenant: "auth_organization:alpha", account: fn::essai_id("jean"), quarantine: fn::essai_garde("q1"), reason: "score" }
        AND array::sort(object::keys($publie)) == ["account", "at", "quarantine", "reason", "tenant"];
};

-- test: quarantaine : cible seule, verdict quarantine exigé avec elle et refusé sans elle
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    LET $item = fn::essai_retenu($jean, 41, "score", {});
    LET $code = |$i: any| fn::essai_remise($jean, [$i]).error.code;
    RETURN $code(object::extend($item, { targets: [{ quarantine: "score" }, { special_use: "inbox" }] })) == "MAIL_INVALID_PARAMETERS"
        AND $code(object::extend($item, { targets: [{ quarantine: "score", special_use: "junk" }] })) == "MAIL_INVALID_PARAMETERS"
        AND $code(object::extend($item, { targets: [{ quarantine: "autre" }] })) == "MAIL_INVALID_PARAMETERS"
        AND $code(object::extend($item, { targets: [{ special_use: "junk" }] })) == "MAIL_INVALID_PARAMETERS"
        AND $code(object::extend($item, { reception: object::extend($item.reception, { spam: { verdict: "junk", score: 6.0, percent: 60 } }) })) == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_delivery_spam_check({ verdict: "quarantine", score: 20.0, percent: 100 }, true).valid;
};

-- test: quarantaine : un message au-delà du quota est refusé sans rien écrire (l'expéditeur réessaie), contenu toujours réservé
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    LET $item = fn::essai_retenu($jean, 42, "attachment", {});
    LET $used = (SELECT VALUE used_bytes FROM ONLY type::record($jean));
    UPDATE type::record($jean) SET quota_bytes = $used + 99;
    LET $refused = fn::essai_remise($jean, [$item]).data.items[0];
    UPDATE type::record($jean) SET quota_bytes = $used + 100;
    LET $kept = fn::essai_remise($jean, [$item]).data.items[0];
    fn::essai_garder("q2", <string> $kept.quarantine);
    -- Compte plein : la libération passe tout de même, la place est déjà comptée
    RETURN $refused.error.code == "MAIL_QUOTA_EXCEEDED" AND $kept.quarantine IS NOT NONE AND (SELECT VALUE quarantine_count FROM ONLY type::record($jean)) == 2;
};

-- test: quarantaine invisible d'un autre membre
-- en tant que: marie
RETURN count(SELECT VALUE id FROM mail_quarantine) == 0 AND fn::mail_quarantine_list({}).data == { items: [], cursor: NONE }
    AND fn::mail_quarantine_list({ account: fn::essai_id("jean") }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
    AND fn::mail_quarantine_list({ cursor: fn::essai_garde("q1") }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_quarantine_release({ quarantine: fn::essai_garde("q1") }).error.code == "MAIL_QUARANTINE_NOT_FOUND"
    AND fn::mail_quarantine_delete({ quarantine: fn::essai_garde("q1") }).error.code == "MAIL_QUARANTINE_NOT_FOUND"
    AND fn::mail_quarantine_summary({}).error.code == "MAIL_PERMISSION_DENIED";

-- test: quarantaine : l'administrateur ne lit que des nombres (M11), et ne libère rien
-- en tant que: admin
{
    LET $summary = fn::mail_quarantine_summary({}).data;
    RETURN count(SELECT VALUE id FROM mail_quarantine) == 0
        AND $summary.accounts.{ account, count } == [{ account: type::record(fn::essai_id("jean")), count: 2 }] AND $summary.accounts[0].oldest < time::now() - 1h AND $summary.cursor IS NONE
        AND object::keys($summary.accounts[0]) == ["account", "count", "oldest"]
        AND fn::mail_quarantine_list({ account: fn::essai_id("jean") }).error.code == "MAIL_ACCOUNT_NOT_FOUND"
        AND fn::mail_quarantine_release({ quarantine: fn::essai_garde("q1") }).error.code == "MAIL_QUARANTINE_NOT_FOUND"
        AND fn::mail_quarantine_summary({ tenant: "auth_organization:beta" }).error.code == "MAIL_PERMISSION_DENIED";
};

-- test: quarantaine : liste du titulaire, du plus récent au plus ancien, par pages
-- en tant que: jean
{
    LET $all = fn::mail_quarantine_list({}).data;
    LET $first = fn::mail_quarantine_list({ limit: 1 }).data;
    LET $second = fn::mail_quarantine_list({ limit: 1, cursor: <string> $first.cursor }).data;
    RETURN $all.items.quarantine == [type::record(fn::essai_garde("q2")), type::record(fn::essai_garde("q1"))] AND $all.cursor IS NONE
        AND $all.items.reason == ["attachment", "score"] AND $all.items[1].envelope.subject == "Offre"
        AND $first.items.quarantine == [$all.items[0].quarantine] AND $second.items.quarantine == [$all.items[1].quarantine] AND $second.cursor IS NONE;
};

-- test: quarantaine : le titulaire n'écrit pas un faux message reçu (résultats de réception inventés)
-- en tant que: jean
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
{
    LET $row = (SELECT * FROM ONLY type::record(fn::essai_garde("q1")));
    LET $box = (SELECT id, uid_next FROM ONLY type::record(fn::essai_id("jean_inbox")));
    LET $owner = (SELECT tenant, identity FROM ONLY $row.account);
    LET $item = object::extend($row.entry, { received_at: $row.received_at, reception: object::extend($row.entry.reception, { dmarc: "fail" }) });
    LET $content = (SELECT id, protection, size FROM ONLY $row.content);
    fn::mail_delivery_inscribe($row.account, $owner, $content, $item, { mailbox: $box.id, seen: false, answered: false, flagged: false, deleted: false, draft: false, keywords: [] }, { thread: "t", orphan: false }, "e");
};

-- test: quarantaine : fiche close sans message inscrit refusée par la garde
-- en tant que: jean
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
UPDATE type::record(fn::essai_garde("q1")) SET released_at = time::now(), entry = NONE;

-- test: quarantaine : libération par le titulaire : message inscrit une fois dans la boîte de réception, comme une remise, échantillon sain
-- en tant que: jean
{
    LET $jean = fn::essai_id("jean");
    LET $avant = fn::essai_compte($jean);
    LET $held = (SELECT received_at FROM ONLY type::record(fn::essai_garde("q1")));
    LET $freed = fn::mail_quarantine_release({ quarantine: fn::essai_garde("q1") });
    LET $message = (SELECT * FROM ONLY $freed.data.message);
    LET $apres = fn::essai_compte($jean);
    fn::essai_garder("q1_message", <string> $freed.data.message);
    RETURN $freed.ok AND $message.mailbox == type::record(fn::essai_id("jean_inbox")) AND $message.origin == "delivery" AND !$message.seen AND $message.keywords == []
        AND $message.received_at == $held.received_at AND $message.message_id == "m40@ailleurs.test" AND $message.reception.spam.verdict == "quarantine"
        AND $apres.used_bytes == $avant.used_bytes AND $apres.message_count == $avant.message_count + 1 AND $apres.quarantine_count == 1 AND $apres.quarantine_oldest > $avant.quarantine_oldest
        AND (SELECT refs, state FROM ONLY $message.content) == { refs: 1, state: "stored" }
        AND fn::essai_etiquette($message.id) == { label: "ham", source: "release" }
        AND fn::mail_quarantine_release({ quarantine: fn::essai_garde("q1") }).error.code == "MAIL_QUARANTINE_RELEASED"
        AND fn::mail_quarantine_delete({ quarantine: fn::essai_garde("q1") }).error.code == "MAIL_QUARANTINE_RELEASED"
        AND count(SELECT VALUE id FROM mail_message WHERE content = $message.content) == 1
        AND fn::mail_quarantine_list({}).data.items.quarantine == [type::record(fn::essai_garde("q2"))];
};

-- test: quarantaine : volume juste, événement mail.message.received publié à la libération seulement
RETURN fn::essai_volume_juste(fn::essai_id("jean"))
    AND array::len(array::filter(fn::essai_evenements("mail.message.received"), |$e| $e.message == fn::essai_garde("q1_message") AND $e.spam == "quarantine")) == 1;

-- test: quarantaine : fiche libérée jamais rouverte
-- en tant que: jean
-- attendu-erreur: MAIL_QUARANTINE_RELEASED
UPDATE type::record(fn::essai_garde("q1")) SET released_at = time::now() + 1s;

-- test: quarantaine : inscription directe par un titulaire filtrée
-- en tant que: jean
RETURN (CREATE mail_quarantine:q9 CONTENT { tenant: auth_organization:alpha, account: type::record(fn::essai_id("jean")), content: type::record(fn::essai_garde("q1_content")), size: 100, score: 15.0, reason: "score",
    envelope: { date: NONE, from: NONE, subject: NONE }, received_at: time::now(), expires_at: time::now() + 30d }) == [];

-- test: quarantaine, internes : identifiants plus petits pour un message plus récent, fiche fermée à un message qu'elle ne retient pas ; quota de jean levé
{
    LET $jean = type::record(fn::essai_id("jean"));
    UPDATE $jean SET quota_bytes = NONE;
    LET $old = fn::mail_quarantine_key_text($jean, d"1970-01-01T00:00:00Z");
    LET $new = fn::mail_quarantine_key_text($jean, time::now());
    LET $held = type::record(fn::essai_garde("q2"));
    RETURN $new < $old AND string::len($new) == string::len($old) AND string::starts_with($new, string::concat(<string> record::id($jean), "_"))
        AND !fn::mail_quarantine_held({ content: mail_content:absent, account: $jean })
        AND !fn::mail_quarantine_held({ content: (SELECT VALUE content FROM ONLY $held), account: type::record(fn::essai_id("marie")) })
        AND fn::mail_quarantine_load($held).{ code, id: row.id } == { code: NONE, id: $held }
        AND fn::mail_quarantine_load(mail_quarantine:absente).code == "MAIL_QUARANTINE_NOT_FOUND";
};

-- test: quarantaine : inscription sur le contenu d'un autre compte refusée par la garde
-- en tant que: worker
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
{
    LET $item = fn::essai_retenu(fn::essai_id("jean"), 46, "score", {});
    fn::mail_quarantine_put(type::record(fn::essai_id("marie")), auth_organization:alpha, { id: type::record($item.content), size: 100 }, $item, "score", 30);
};

-- test: quarantaine : compte désactivé : ni libération, ni retrait
{
    LET $jean = type::record(fn::essai_id("jean"));
    fn::mail_account_update({ account: <string> $jean, state: "disabled" });
    LET $release = fn::mail_quarantine_release({ quarantine: fn::essai_garde("q2") });
    LET $delete = fn::mail_quarantine_delete({ quarantine: fn::essai_garde("q2") });
    LET $enabled = fn::mail_account_update({ account: <string> $jean, state: "active" });
    RETURN $enabled.ok AND $release.error.code == "MAIL_ACCOUNT_DISABLED" AND $delete.error.code == "MAIL_ACCOUNT_DISABLED";
};

-- test: quarantaine : retrait par le titulaire : contenu libéré, place rendue
-- en tant que: jean
{
    LET $jean = fn::essai_id("jean");
    LET $content = (SELECT VALUE content FROM ONLY type::record(fn::essai_garde("q2")));
    LET $avant = fn::essai_compte($jean);
    LET $done = fn::mail_quarantine_delete({ quarantine: fn::essai_garde("q2") });
    LET $apres = fn::essai_compte($jean);
    RETURN $done.data.quarantine == type::record(fn::essai_garde("q2")) AND $apres.used_bytes == $avant.used_bytes - 100 AND $apres.quarantine_count == 0 AND $apres.quarantine_oldest IS NONE
        AND (SELECT refs, state FROM ONLY $content) == { refs: 0, state: "released" }
        AND fn::mail_quarantine_delete({ quarantine: fn::essai_garde("q2") }).error.code == "MAIL_QUARANTINE_NOT_FOUND";
};

-- test: quarantaine : fiches échues ni listées ni libérables, retirées par la maintenance ; les autres gardées
{
    LET $jean = type::record(fn::essai_id("jean"));
    LET $rows = array::map([43, 44], |$n| {
        LET $item = fn::essai_retenu(<string> $jean, $n, "dmarc", { received_at: time::now() - 1h });
        LET $content = (UPDATE ONLY type::record($item.content) SET state = "stored", object = type::record($item.object));
        RETURN fn::mail_quarantine_put($jean, auth_organization:alpha, { id: $content.id, size: 100 }, $item, "dmarc", 0);
    });
    LET $kept = fn::essai_remise(<string> $jean, [fn::essai_retenu(<string> $jean, 45, "dmarc", {})]).data.items[0].quarantine;
    LET $listed = fn::mail_quarantine_list({ account: <string> $jean }).data.items.quarantine;
    LET $late = fn::mail_quarantine_release({ quarantine: <string> $rows[0] }).error.code;
    LET $purged = fn::mail_delivery_purge({}).data;
    LET $account = fn::essai_compte(<string> $jean);
    RETURN $listed == [$kept] AND $late == "MAIL_QUARANTINE_NOT_FOUND" AND $purged.quarantine_removed == 2 AND !record::exists($rows[0]) AND record::exists($kept)
        AND $account.quarantine_count == 1 AND $account.quarantine_oldest == (SELECT VALUE received_at FROM ONLY $kept) AND fn::essai_volume_juste(<string> $jean);
};

-- test: remise à zéro du modèle refusée à un membre
-- en tant que: jean
RETURN fn::mail_spam_model_reset({ tenant: "auth_organization:alpha" }).error.code == "MAIL_PERMISSION_DENIED";

-- test: remise à zéro par l'administrateur : échantillons et réputation effacés, compteurs à zéro, clé, fichier et bail retirés, version gardée
-- en tant que: admin
{
    LET $reset = fn::mail_spam_model_reset({});
    LET $status = fn::mail_spam_model_status({}).data;
    RETURN $reset.ok AND $reset.data.reset AND $reset.data.samples > 0
        AND $status.{ version, ham_samples, spam_samples, trained_at, active } == { version: 4, ham_samples: 0, spam_samples: 0, trained_at: NONE, active: false };
};

-- test: événement mail.spam.model_reset publié une fois, sans donnée personnelle
{
    LET $events = fn::essai_evenements("mail.spam.model_reset");
    RETURN array::len($events) == 1 AND object::keys($events[0]) == ["at", "tenant"];
};

-- test: après la remise à zéro (compte de service) : plus d'échantillon ni de réputation, clé retirée, fichier à supprimer ; nouvelle clé posée
-- en tant que: worker
{
    LET $model = (SELECT key, object, retired, version FROM ONLY mail_spam_model:alpha);
    LET $key = fn::mail_spam_key_set({ tenant: "auth_organization:alpha", sealed: "enc:v2:files-alpha:TkVX", key_id: "files-alpha" });
    RETURN count(SELECT VALUE id FROM mail_spam_sample WHERE tenant = auth_organization:alpha) == 0
        AND count(SELECT VALUE id FROM mail_spam_reputation WHERE tenant = auth_organization:alpha) == 0
        AND $model.key IS NONE AND $model.object IS NONE AND $model.retired == [type::record(fn::essai_garde("model_2"))] AND $model.version == 4
        AND $key.data.created AND $key.data.sealed == "enc:v2:files-alpha:TkVX";
};

-- test: clé de hachage lue par un nœud ({ tenant }) : clé, date de remise à zéro, apprentissage ; organisation sans modèle : aucune clé ; réservée au compte de service
-- en tant que: worker
{
    LET $alpha = fn::mail_spam_key_open({ tenant: "auth_organization:alpha" }).data;
    LET $beta = fn::mail_spam_key_open({ tenant: "auth_organization:beta" }).data;
    RETURN $alpha.key.sealed == "enc:v2:files-alpha:TkVX" AND $alpha.reset_at IS NOT NONE AND $alpha.learning
        AND $beta.key IS NONE AND $beta.reset_at IS NONE
        AND fn::mail_spam_key_open({}).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: clé de hachage et adresses pièges fermées aux membres et à l'administrateur
-- en tant que: admin
RETURN fn::mail_spam_key_open({ tenant: "auth_organization:alpha" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_spam_trap_record({ tenant: "auth_organization:alpha", digest: string::repeat("a", 64), features: <bytes> "x" }).error.code == "MAIL_PERMISSION_DENIED";

-- test: message d'une adresse piège : appris une fois, indésirable, sans compte, contenu ni réputation ; clé d'avant la remise à zéro refusée ; réglage spam_traps coupé ; compteurs justes
{
    LET $reset = (SELECT VALUE reset_at FROM ONLY mail_spam_model:alpha);
    LET $params = { tenant: "auth_organization:alpha", digest: string::repeat("b", 64), features: <bytes> "traits", reset_at: $reset };
    LET $first = fn::mail_spam_trap_record($params);
    LET $again = fn::mail_spam_trap_record(object::extend($params, { digest: string::repeat("B", 64) }));
    LET $stale = fn::mail_spam_trap_record(object::extend($params, { digest: string::repeat("c", 64), reset_at: $reset - 1s }));
    fn::mail_settings_set({ tenant: "auth_organization:alpha", spam_traps: false });
    LET $off = fn::mail_spam_trap_record(object::extend($params, { digest: string::repeat("d", 64) }));
    LET $prepared = fn::mail_spam_prepare({ tenant: "auth_organization:alpha", accounts: [] });
    fn::mail_settings_set({ tenant: "auth_organization:alpha", clear: ["spam_traps"] });
    LET $id = fn::mail_spam_trap_key(auth_organization:alpha, string::repeat("b", 64));
    LET $row = (SELECT * FROM ONLY $id);
    LET $claimed = fn::mail_spam_sample_claim({ node: "n9", generation: 1 }).data.samples[WHERE sample = $id][0];
    LET $trained = fn::mail_spam_sample_record({ node: "n9", generation: 1, items: [{ sample: <string> $id }] });
    RETURN $first.data.result == "recorded" AND $again.data.result == "known" AND $stale.data.result == "stale" AND $off.data.result == "disabled"
        AND $prepared.data.settings.traps == false AND $prepared.data.accounts == [] AND $prepared.data.organization == { allow: false, block: false }
        AND $row.{ label, source, state, account, content, reputation } == { label: "spam", source: "trap", state: "pending", account: NONE, content: NONE, reputation: [] }
        AND $claimed.account IS NONE AND $claimed.features == <bytes> "traits" AND $trained.data.recorded == 1
        AND (SELECT VALUE state FROM ONLY $id) == "trained"
        AND count(SELECT VALUE id FROM mail_spam_sample WHERE source = "trap") == 1
        AND fn::essai_compteurs_justes(auth_organization:alpha);
};

-- test: adresses pièges : 200 messages appris par 24 heures et par organisation
{
    LET $reset = (SELECT VALUE reset_at FROM ONLY mail_spam_model:alpha);
    FOR $n IN 1..200 {
        CREATE fn::mail_spam_trap_key(auth_organization:alpha, fn::essai_cle($n)) CONTENT { tenant: auth_organization:alpha, label: "spam", source: "trap", features: <bytes> "x", labeled_at: time::now() - 1h, expires_at: time::now() + 1d };
    };
    LET $full = fn::mail_spam_trap_record({ tenant: "auth_organization:alpha", digest: string::repeat("e", 64), features: <bytes> "x", reset_at: $reset });
    DELETE mail_spam_sample WHERE source = "trap";
    RETURN $full.data.result == "limit" AND fn::essai_compteurs_justes(auth_organization:alpha);
};

-- test: échantillon de piège écrit par un membre, ou sain, refusé par la garde
-- en tant que: worker
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
CREATE fn::mail_spam_trap_key(auth_organization:alpha, string::repeat("f", 64)) CONTENT { tenant: auth_organization:alpha, label: "ham", source: "trap", features: <bytes> "x", labeled_at: time::now(), expires_at: time::now() + 1d };

-- test: fichier de modèle annoncé avant son écriture : gardé par le bail tant qu'il n'est pas validé, à reprendre par la tâche ; soldé par la validation ou par le bail suivant ; clé hors de spam-model/ refusée
-- en tant que: worker
{
    UPDATE mail_spam_model:alpha SET retired = [], lease = NONE, relabeled_at = NONE;
    LET $who = { tenant: "auth_organization:alpha", node: "n7" };
    LET $first = fn::mail_spam_model_claim($who).data;
    LET $announced = fn::mail_spam_model_claim(object::extend($who, { writing: "spam-model/a" })).data;
    LET $second = fn::mail_spam_model_claim(object::extend($who, { writing: "spam-model/b" })).data;
    LET $object = fn::essai_fichier(fn::essai_id("jean"), "spam-model/b", 64);
    LET $base = { tenant: "auth_organization:alpha", node: "n7", generation: $first.generation };
    LET $done = fn::mail_spam_model_commit(object::extend($base, { version: $first.version + 1, object: $object, kind: "online" }));
    LET $kept = (SELECT VALUE writing.key FROM ONLY mail_spam_model:alpha);
    LET $due = fn::mail_spam_retrain_due({}).data.models;
    fn::mail_spam_model_commit(object::extend($base, { version: $first.version + 1, abandoned: ["spam-model/a"], release: true }));
    RETURN $first.writing == [] AND $second.writing.key == ["spam-model/a", "spam-model/b"] AND $announced.generation == $first.generation AND $announced.writing.key == ["spam-model/a"]
        AND $done.ok AND $kept == ["spam-model/a"] AND $due == [{ tenant: auth_organization:alpha, retrain: false }]
        AND (SELECT VALUE writing FROM ONLY mail_spam_model:alpha) == [] AND fn::mail_spam_retrain_due({}).data.models == []
        AND fn::mail_spam_model_claim(object::extend($who, { writing: "messages/a" })).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: purge de maintenance : échantillons échus retirés (compteurs justes), réputation récente gardée
-- en tant que: worker
{
    LET $jean = fn::essai_id("jean");
    LET $message = fn::essai_garde("message_ham");
    fn::mail_message_move({ messages: [$message], target: fn::essai_id("jean_junk") });
    UPDATE mail_spam_sample SET expires_at = time::now() - 1s WHERE account = type::record($jean);
    fn::mail_spam_sent_record({ items: [{ account: $jean, hash: fn::essai_empreinte(10) }] });
    LET $purged = fn::mail_delivery_purge({});
    RETURN $purged.ok AND $purged.data.spam_samples_removed == 1 AND $purged.data.spam_reputation_removed == 0
        AND count(SELECT VALUE id FROM mail_spam_sample WHERE account = type::record($jean)) == 0
        AND fn::essai_compteurs_justes(auth_organization:alpha);
};

-- préparation: suppression du compte de marie (liste de 500 entrées, échantillon, réputation)
{
    LET $marie = type::record(fn::essai_id("marie"));
    LET $done = fn::essai_remise(<string> $marie, [fn::essai_element(<string> $marie, 20, { verdict: "ham", score: 0.0, percent: 0 }, { learn: { label: "ham", source: "reply" } })]);
    LET $held = fn::essai_remise(<string> $marie, [fn::essai_retenu(<string> $marie, 21, "score", {})]).data.items[0].quarantine;
    IF $held IS NONE { THROW "ESSAI_QUARANTAINE"; };
    fn::mail_spam_reputation_add(auth_organization:alpha, $marie, [{ hash: fn::essai_empreinte(20), kind: "dkim" }], "spam", 1);
    fn::mail_account_delete({ account: <string> $marie });
};

-- test: suppression du compte : purge par étapes de ses données anti-spam (listes par lots), puis de ses contenus, puis du compte ; compteurs justes
-- en tant que: worker
{
    LET $marie = type::record(fn::essai_id("marie"));
    LET $steps = array::map(<array> (0..10), |$i| fn::mail_account_purge_step({ limit: 200 }));
    IF array::any($steps, |$s| !$s.ok) { RETURN $steps; };
    RETURN !record::exists($marie) AND count(SELECT VALUE id FROM mail_quarantine WHERE account = $marie) == 0 AND count(SELECT VALUE id FROM mail_content WHERE account = $marie) == 0 AND count(SELECT VALUE id FROM mail_spam_sender WHERE account = $marie) == 0
        AND count(SELECT VALUE id FROM mail_spam_sample WHERE account = $marie) == 0
        AND count(SELECT VALUE id FROM mail_spam_reputation WHERE account = $marie) == 0
        AND count(SELECT VALUE id FROM mail_spam_sender WHERE tenant = auth_organization:alpha AND account IS NONE) == 2
        AND fn::essai_compteurs_justes(auth_organization:alpha);
};

-- test: suppression de l'organisation alpha : modèle, échantillons, réputation, listes et quarantaine emportés ; beta intacte
{
    LET $beta = fn::mail_spam_key_set({ tenant: "auth_organization:beta", sealed: "enc:v2:files-beta:QUJD", key_id: "files-beta" });
    DELETE auth_organization:alpha;
    RETURN $beta.ok AND !record::exists(mail_spam_model:alpha) AND record::exists(mail_spam_model:beta)
        AND count(SELECT VALUE id FROM mail_spam_sample WHERE tenant = auth_organization:alpha) == 0
        AND count(SELECT VALUE id FROM mail_spam_reputation WHERE tenant = auth_organization:alpha) == 0
        AND count(SELECT VALUE id FROM mail_spam_sender WHERE tenant = auth_organization:alpha) == 0
        AND count(SELECT VALUE id FROM mail_quarantine WHERE tenant = auth_organization:alpha) == 0;
};
