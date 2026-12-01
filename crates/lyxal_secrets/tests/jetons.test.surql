-- lyxal-test: assertions
-- Sorte managed_token (jeton écrit et renouvelé par un module de l'hôte) : création réservée à
-- la session système, deux versions gardées, aucune entrée de journal ni événement par écriture
-- ou lecture du consommateur, compteurs sur la fiche, résumé journalier token.activity, refus
-- journalisés, chaîne du journal vérifiée.
--
-- identité redacteur: { "id": "auth_session:redacteur", "pv": 1, "permissions": ["secrets.secret.list", "secrets.secret.write", "secrets.secret.delete", "secrets.audit.read"] }
-- identité humain: { "id": "auth_session:humain", "pv": 1, "permissions": ["secrets.secret.list", "secrets.value.read"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["secrets.worker"] }

-- préparation: organisation, identités, sessions et clé d'alpha
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    FOR $n IN ["redacteur", "humain"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_identity:worker CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "worker@lyxal.test" } };
    CREATE auth_session:worker CONTENT { identity: auth_identity:worker, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    fn::secrets_tenant_key_create({ tenant: "auth_organization:alpha", purpose: "secrets", key_id: "k1", wrapped: "enc:v2:m1:K1" });
    LET $plain = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: "api/brevo", kind: "api_key" }).data.id;
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    CREATE passe:s SET plain = $plain;
};

-- test: une personne ne crée pas de managed_token
-- en tant que: redacteur
RETURN fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: "connect/connections/c1/credentials", kind: "managed_token", consumers: ["lyxal_connect"] }).error.code = "SECRETS_KIND_RESERVED";

-- test: session système : un seul consommateur, visibilité restricted, sans période de rotation
{
    LET $base = { tenant: "auth_organization:alpha", path: "connect/connections/c1/credentials", kind: "managed_token" };
    RETURN fn::secrets_secret_create($base).error.code = "SECRETS_KIND_RESERVED"
        AND fn::secrets_secret_create(object::extend($base, { consumers: ["lyxal_connect", "autre"] })).error.code = "SECRETS_KIND_RESERVED"
        AND fn::secrets_secret_create(object::extend($base, { consumers: ["lyxal_connect"], visibility: "revealable" })).error.code = "SECRETS_KIND_RESERVED"
        AND fn::secrets_secret_create(object::extend($base, { consumers: ["lyxal_connect"], rotation_period: 30d })).error.code = "SECRETS_KIND_RESERVED";
};

-- test: création par la session système : visibilité restricted par défaut, compteurs à zéro, journalisée
{
    LET $r = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: "connect/connections/c1/credentials", kind: "managed_token", consumers: ["lyxal_connect"] });
    UPDATE passe:s SET token = $r.data.id;
    RETURN $r.ok AND $r.data.visibility = "restricted" AND $r.data.token_writes = 0 AND $r.data.token_reads = 0
        AND array::len(SELECT * FROM secrets_audit WHERE event.action = "secret.create" AND event.path = "connect/connections/c1/credentials") = 1;
};

-- test: la première version est journalisée et publiée comme aujourd'hui
{
    LET $t = <string> (SELECT VALUE token FROM ONLY passe:s);
    LET $r = fn::secrets_version_add({ secret: $t, number: 1, envelope: "enc:v2:k1:V1", key_id: "k1" });
    RETURN $r.ok AND $r.data.labels = { current: 1 }
        AND array::len(SELECT * FROM secrets_audit WHERE event.action = "version.create" AND event.secret = $t) = 1
        AND array::len(SELECT * FROM event_outbox WHERE event_type = "secrets.version.created" AND payload.secret_id = $t) = 1
        AND (SELECT VALUE token_writes FROM ONLY <record> $t) = 0;
};

-- test: renouvellements : deux versions gardées, ni entrée de journal ni événement, écritures comptées
{
    LET $t = <string> (SELECT VALUE token FROM ONLY passe:s);
    LET $results = [
        fn::secrets_version_add({ secret: $t, number: 2, envelope: "enc:v2:k1:V2", key_id: "k1" }),
        fn::secrets_version_add({ secret: $t, number: 3, envelope: "enc:v2:k1:V3", key_id: "k1" }),
        fn::secrets_version_add({ secret: $t, number: 4, envelope: "enc:v2:k1:V4", key_id: "k1" }),
        fn::secrets_version_add({ secret: $t, number: 5, envelope: "enc:v2:k1:V5", key_id: "k1" })
    ];
    LET $f = (SELECT * FROM ONLY <record> $t);
    LET $live = (SELECT VALUE number FROM secrets_version WHERE secret = <record> $t AND state != "destroyed" ORDER BY number ASC);
    RETURN $results.all(|$r| $r.ok) AND $f.labels = { current: 5, previous: 4 } AND $live = [4, 5]
        AND $f.token_writes = 4 AND $f.last_token_write_at IS NOT NONE AND $f.token_activity_from IS NOT NONE
        AND array::len(SELECT * FROM secrets_audit WHERE event.secret = $t AND event.action IN ["version.create", "version.destroy"]) = 1
        AND array::len(SELECT * FROM event_outbox WHERE payload.secret_id = $t AND event_type IN ["secrets.version.created", "secrets.version.destroyed", "secrets.version.labeled"]) = 1;
};

-- test: un secret ordinaire garde le nombre de versions de ses réglages et son journal complet
{
    LET $s = <string> (SELECT VALUE plain FROM ONLY passe:s);
    fn::secrets_version_add({ secret: $s, number: 1, envelope: "enc:v2:k1:P1", key_id: "k1" });
    fn::secrets_version_add({ secret: $s, number: 2, envelope: "enc:v2:k1:P2", key_id: "k1" });
    fn::secrets_version_add({ secret: $s, number: 3, envelope: "enc:v2:k1:P3", key_id: "k1" });
    RETURN array::len(SELECT * FROM secrets_version WHERE secret = <record> $s AND state != "destroyed") = 3
        AND array::len(SELECT * FROM secrets_audit WHERE event.secret = $s AND event.action = "version.create") = 3
        AND (SELECT VALUE token_writes FROM ONLY <record> $s) = 0;
};

-- test: une personne n'écrit pas de version d'un managed_token, la session système pas d'étape pending
{
    LET $t = <string> (SELECT VALUE token FROM ONLY passe:s);
    RETURN fn::secrets_version_add({ secret: $t, number: 6, envelope: "enc:v2:k1:V6", key_id: "k1", stage: "pending" }).error.code = "SECRETS_KIND_RESERVED"
        AND fn::secrets_version_add({ secret: $t, number: 6, envelope: "enc:v2:k1:V6", key_id: "k1", stage: "proposed" }).error.code = "SECRETS_KIND_RESERVED";
};

-- test: rédacteur : version d'un managed_token refusée
-- en tant que: redacteur
{
    LET $t = <string> (SELECT VALUE token FROM ONLY passe:s);
    RETURN fn::secrets_version_add({ secret: $t, number: 6, envelope: "enc:v2:k1:V6", key_id: "k1" }).error.code = "SECRETS_KIND_RESERVED";
};

-- test: écriture directe d'une version par un rédacteur refusée par la garde
-- en tant que: redacteur
-- attendu-erreur: SECRETS_KIND_RESERVED
CREATE secrets_version CONTENT { secret: (SELECT VALUE token FROM ONLY passe:s), tenant: auth_organization:alpha, number: 6, envelope: "enc:v2:k1:V6", key_id: "k1", created_by: auth_identity:redacteur };

-- test: rien n'a été écrit par l'écriture directe
RETURN array::len(SELECT * FROM secrets_version WHERE secret = (SELECT VALUE token FROM ONLY passe:s) AND number = 6) = 0;

-- test: la sorte ne se prend ni ne se quitte ; consommateur, visibilité et rotation figés
-- en tant que: redacteur
{
    LET $t = <string> (SELECT VALUE token FROM ONLY passe:s);
    LET $s = <string> (SELECT VALUE plain FROM ONLY passe:s);
    RETURN fn::secrets_secret_update({ secret: $t, kind: "token" }).error.code = "SECRETS_KIND_RESERVED"
        AND fn::secrets_secret_update({ secret: $s, kind: "managed_token" }).error.code = "SECRETS_KIND_RESERVED"
        AND fn::secrets_secret_update({ secret: $t, visibility: "revealable" }).error.code = "SECRETS_KIND_RESERVED"
        AND fn::secrets_secret_update({ secret: $t, rotation_period: 30d }).error.code = "SECRETS_KIND_RESERVED"
        AND fn::secrets_secret_update({ secret: $t, consumers: ["autre"] }).error.code = "SECRETS_KIND_RESERVED"
        AND fn::secrets_secret_update({ secret: $t, description: "Jeton Google de Dupont" }).ok;
};

-- test: écriture directe des compteurs par un rédacteur refusée par la garde
-- en tant que: redacteur
-- attendu-erreur: SECRETS_PERMISSION_DENIED
UPDATE (SELECT VALUE token FROM ONLY passe:s) SET token_writes = 0;

-- test: compteurs inchangés après l'écriture directe refusée
RETURN (SELECT VALUE token_writes FROM ONLY (SELECT VALUE token FROM ONLY passe:s)) = 4;

-- test: lecture du consommateur sans ticket : valeur en service, comptée une fois par minute, sans entrée de journal
{
    LET $t = <string> (SELECT VALUE token FROM ONLY passe:s);
    LET $a = fn::secrets_managed_token_read({ secret: $t, consumer: "lyxal_connect" });
    LET $b = fn::secrets_managed_token_read({ tenant: "auth_organization:alpha", path: "connect/connections/c1/credentials", consumer: "lyxal_connect" });
    LET $f = (SELECT * FROM ONLY <record> $t);
    RETURN $a.ok AND $a.data.envelope = "enc:v2:k1:V5" AND $a.data.number = 5 AND $a.data.key_id = "k1"
        AND $a.data.context = { tenant: "alpha", module: "lyxal_secrets", resource: "secrets_version", record_id: record::id(<record> $t) + ":5", field: "value" }
        AND $b.ok AND $b.data.number = 5
        AND $f.token_reads = 1 AND $f.last_token_read_at IS NOT NONE
        AND array::len(SELECT * FROM secrets_audit WHERE event.secret = $t AND event.action = "secret.read") = 0
        AND array::len(SELECT * FROM secrets_read_ticket WHERE secret = <record> $t) = 0;
};

-- test: lecture refusée : autre consommateur, secret ordinaire, paramètres invalides
{
    LET $t = <string> (SELECT VALUE token FROM ONLY passe:s);
    LET $s = <string> (SELECT VALUE plain FROM ONLY passe:s);
    RETURN fn::secrets_managed_token_read({ secret: $t, consumer: "lyxal_notification" }).error.code = "SECRETS_CONSUMER_NOT_ALLOWED"
        AND fn::secrets_managed_token_read({ secret: $s, consumer: "lyxal_connect" }).error.code = "SECRETS_KIND_RESERVED"
        AND fn::secrets_managed_token_read({ secret: $t }).error.code = "SECRETS_INVALID_PARAMETERS"
        AND fn::secrets_managed_token_read({ consumer: "lyxal_connect" }).error.code = "SECRETS_INVALID_PARAMETERS"
        AND fn::secrets_managed_token_read({ tenant: "auth_organization:alpha", path: "connect/absent", consumer: "lyxal_connect" }).error.code = "SECRETS_SECRET_NOT_FOUND";
};

-- test: lecture sans ticket réservée à la session système
-- en tant que: worker
RETURN fn::secrets_managed_token_read({ secret: <string> (SELECT VALUE token FROM ONLY passe:s), consumer: "lyxal_connect" }).error.code = "SECRETS_PERMISSION_DENIED";

-- test: une personne ne lit jamais un managed_token (visibilité restricted)
-- en tant que: humain
RETURN fn::secrets_read_begin({ secret: <string> (SELECT VALUE token FROM ONLY passe:s) }).error.code = "SECRETS_REVEAL_FORBIDDEN";

-- test: un refus constaté par le service reste journalisé
{
    LET $t = <string> (SELECT VALUE token FROM ONLY passe:s);
    LET $r = fn::secrets_audit_denied({ secret: $t, code: "SECRETS_CONSUMER_NOT_ALLOWED", session_kind: "system", consumer: "lyxal_notification" });
    RETURN $r.ok AND array::len(SELECT * FROM secrets_audit WHERE event.secret = $t AND event.action = "secret.read" AND event.outcome = "denied") = 1;
};

-- test: désactivé, le jeton n'est plus lu
{
    LET $t = <string> (SELECT VALUE token FROM ONLY passe:s);
    fn::secrets_secret_disable({ secret: $t });
    LET $r = fn::secrets_managed_token_read({ secret: $t, consumer: "lyxal_connect" });
    fn::secrets_secret_enable({ secret: $t });
    RETURN $r.error.code = "SECRETS_SECRET_DISABLED" AND fn::secrets_managed_token_read({ secret: $t, consumer: "lyxal_connect" }).ok;
};

-- test: résumé journalier : rien tant que le jour n'est pas clos
-- en tant que: worker
RETURN fn::secrets_managed_token_activity({}).data.summarized = 0;

-- préparation: activité commencée hier (session système)
UPDATE (SELECT VALUE token FROM ONLY passe:s) SET token_activity_from = time::floor(time::now(), 1d) - 1h;

-- test: résumé journalier : une entrée token.activity, compteurs remis à zéro, aucun événement
-- en tant que: worker
{
    LET $r = fn::secrets_managed_token_activity({ limit: 10 });
    RETURN $r.ok AND $r.data.summarized = 1;
};

-- test: entrée token.activity écrite, compteurs remis à zéro, chaîne du journal vérifiée
{
    LET $t = <string> (SELECT VALUE token FROM ONLY passe:s);
    LET $f = (SELECT * FROM ONLY <record> $t);
    LET $e = (SELECT VALUE event FROM secrets_audit WHERE event.secret = $t AND event.action = "token.activity");
    RETURN array::len($e) = 1 AND $e[0].details.writes = 4 AND $e[0].details.reads = 1
        AND $e[0].details.labels = { current: 5, previous: 4 } AND $e[0].details.first_at IS NOT NULL
        AND $f.token_writes = 0 AND $f.token_reads = 0 AND $f.token_activity_from IS NONE
        AND array::len(SELECT * FROM event_outbox WHERE payload.secret_id = $t AND event_type = "secrets.secret.updated") = 1
        AND fn::secrets_audit_verify({ tenant: "auth_organization:alpha" }).data.valid
        AND !string::contains(<string> (SELECT * FROM secrets_audit), "V5");
};

-- test: fonctions internes de la sorte : versions gardées, opération silencieuse, refus
{
    LET $f = (SELECT * FROM ONLY (SELECT VALUE token FROM ONLY passe:s));
    RETURN fn::secrets_versions_kept($f) = 2
        AND fn::secrets_versions_kept({ kind: "api_key", tenant: auth_organization:alpha }) = 10
        AND fn::secrets_managed_token_quiet("managed_token") AND !fn::secrets_managed_token_quiet("api_key")
        AND fn::secrets_managed_token_refusal($f, $f) IS NONE
        AND fn::secrets_managed_token_refusal($f, object::extend($f, { kind: "token" })) = "SECRETS_KIND_RESERVED";
};

-- test: résumé journalier réservé au worker
-- en tant que: redacteur
RETURN fn::secrets_managed_token_activity({}).error.code = "SECRETS_PERMISSION_DENIED"
    AND fn::secrets_managed_token_activity({ limit: 0 }).error.code = "SECRETS_INVALID_PARAMETERS";

-- préparation: protection contre la purge de l'organisation (irréversible)
fn::secrets_settings_set({ tenant: "auth_organization:alpha", purge_protection: true });

-- test: suppression d'un managed_token réservée à la session système
-- en tant que: redacteur
RETURN fn::secrets_managed_token_delete({ secret: <string> (SELECT VALUE token FROM ONLY passe:s), consumer: "lyxal_connect" }).error.code = "SECRETS_PERMISSION_DENIED";

-- test: suppression refusée : autre consommateur, secret ordinaire, paramètres invalides
{
    LET $t = <string> (SELECT VALUE token FROM ONLY passe:s);
    LET $s = <string> (SELECT VALUE plain FROM ONLY passe:s);
    RETURN fn::secrets_managed_token_delete({ secret: $t, consumer: "lyxal_notification" }).error.code = "SECRETS_CONSUMER_NOT_ALLOWED"
        AND fn::secrets_managed_token_delete({ secret: $s, consumer: "lyxal_connect" }).error.code = "SECRETS_KIND_RESERVED"
        AND fn::secrets_managed_token_delete({ consumer: "lyxal_connect" }).error.code = "SECRETS_INVALID_PARAMETERS"
        AND fn::secrets_managed_token_delete({ tenant: "auth_organization:alpha", path: "connect/absent", consumer: "lyxal_connect" }).error.code = "SECRETS_SECRET_NOT_FOUND";
};

-- test: point 5 : purge immédiate malgré la protection contre la purge, fiche et versions effacées, journalisée
{
    LET $t = <string> (SELECT VALUE token FROM ONLY passe:s);
    LET $r = fn::secrets_managed_token_delete({ tenant: "auth_organization:alpha", path: "connect/connections/c1/credentials", consumer: "lyxal_connect" });
    LET $actions = (SELECT VALUE event.action FROM secrets_audit WHERE event.secret = $t ORDER BY seq ASC);
    RETURN $r.ok AND $r.data.purged AND $r.data.path = "connect/connections/c1/credentials"
        AND !record::exists(<record> $t)
        AND array::len(SELECT * FROM secrets_version WHERE secret = <record> $t) = 0
        AND $actions[array::len($actions) - 2] = "secret.delete" AND $actions[array::len($actions) - 1] = "secret.purge"
        AND fn::secrets_audit_verify({ tenant: "auth_organization:alpha" }).data.valid;
};

-- test: un secret ordinaire garde la protection contre la purge (suppression douce seulement)
{
    LET $s = <string> (SELECT VALUE plain FROM ONLY passe:s);
    fn::secrets_secret_delete({ secret: $s });
    RETURN fn::secrets_secret_purge({ secret: $s }).error.code = "SECRETS_PURGE_PROTECTED" AND record::exists(<record> $s);
};

-- préparation: secrets ordinaires rangés par un module pour lui seul, partagé, ou plus largement lisible
{
    LET $own = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: "connect/connections/c2/credentials", kind: "api_key", consumers: ["lyxal_connect"], visibility: "restricted" }).data.id;
    LET $old = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: "connect/webhooks/w1/signing_secret", kind: "signing_key", consumers: ["lyxal_connect"], visibility: "restricted" }).data.id;
    LET $shared = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: "partage/cle", kind: "api_key", consumers: ["lyxal_connect", "lyxal_notification"], visibility: "restricted" }).data.id;
    LET $open = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: "lisible/cle", kind: "api_key", consumers: ["lyxal_connect"], visibility: "revealable" }).data.id;
    fn::secrets_version_add({ secret: <string> $own, number: 1, envelope: "enc:v2:k1:AAAA", key_id: "k1" });
    fn::secrets_secret_delete({ secret: <string> $old });
    UPSERT passe:s MERGE { own: $own, old: $old, shared: $shared, open: $open };
};

-- test: fonctions internes de la destruction : fiche trouvée par chemin, absente, destruction directe
{
    LET $tmp = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: "interne/jetable", kind: "generic", consumers: ["lyxal_connect"], visibility: "restricted" }).data.id;
    LET $found = fn::secrets_owned_secret_find({ tenant: "auth_organization:alpha", path: "interne/jetable", consumer: "lyxal_connect" });
    LET $missing = fn::secrets_owned_secret_find({ tenant: "auth_organization:alpha", path: "interne/absent", consumer: "lyxal_connect" });
    LET $destroyed = fn::secrets_owned_secret_destroy($found.secret, "fr");
    RETURN $found.secret.id = $tmp AND $found.consumer = "lyxal_connect" AND $found.language = "fr"
        AND $missing.error.error.code = "SECRETS_SECRET_NOT_FOUND"
        AND $destroyed.ok AND !record::exists($tmp);
};

-- test: destruction immédiate d'un secret ordinaire réservée à la session système
-- en tant que: redacteur
RETURN fn::secrets_consumer_secret_destroy({ secret: <string> (SELECT VALUE own FROM ONLY passe:s), consumer: "lyxal_connect" }).error.code = "SECRETS_PERMISSION_DENIED";

-- test: destruction refusée : managed_token, consommateurs multiples, visibilité plus large, autre consommateur, fiche absente, paramètres
RETURN fn::secrets_consumer_secret_destroy({ tenant: "auth_organization:alpha", path: "connect/absent", consumer: "lyxal_connect" }).error.code = "SECRETS_SECRET_NOT_FOUND"
    AND fn::secrets_consumer_secret_destroy({ secret: <string> (SELECT VALUE shared FROM ONLY passe:s), consumer: "lyxal_connect" }).error.code = "SECRETS_CONSUMER_NOT_ALLOWED"
    AND fn::secrets_consumer_secret_destroy({ secret: <string> (SELECT VALUE open FROM ONLY passe:s), consumer: "lyxal_connect" }).error.code = "SECRETS_CONSUMER_NOT_ALLOWED"
    AND fn::secrets_consumer_secret_destroy({ secret: <string> (SELECT VALUE own FROM ONLY passe:s), consumer: "lyxal_notification" }).error.code = "SECRETS_CONSUMER_NOT_ALLOWED"
    AND fn::secrets_consumer_secret_destroy({ consumer: "lyxal_connect" }).error.code = "SECRETS_INVALID_PARAMETERS"
    AND record::exists(<record> (SELECT VALUE own FROM ONLY passe:s));

-- test: secret ordinaire du seul consommateur détruit aussitôt malgré la protection (actif, ou déjà en suppression douce), journalisé
{
    LET $own = (SELECT VALUE own FROM ONLY passe:s);
    LET $old = (SELECT VALUE old FROM ONLY passe:s);
    LET $r = fn::secrets_consumer_secret_destroy({ tenant: "auth_organization:alpha", path: "connect/connections/c2/credentials", consumer: "lyxal_connect" });
    LET $r2 = fn::secrets_consumer_secret_destroy({ secret: <string> $old, consumer: "lyxal_connect" });
    LET $actions = (SELECT VALUE event.action FROM secrets_audit WHERE event.secret = <string> $own ORDER BY seq ASC);
    RETURN $r.ok AND $r.data.purged AND $r.data.path = "connect/connections/c2/credentials" AND $r2.ok
        AND !record::exists($own) AND !record::exists($old)
        AND array::len(SELECT * FROM secrets_version WHERE secret = $own) = 0
        AND $actions[array::len($actions) - 2] = "secret.delete" AND $actions[array::len($actions) - 1] = "secret.purge"
        AND fn::secrets_audit_verify({ tenant: "auth_organization:alpha" }).data.valid;
};
