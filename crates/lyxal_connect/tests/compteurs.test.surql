-- lyxal-test: assertions
-- Compteurs d'utilisation (PR A6, plan §5.6) : cumuls d'un nœud écrits par lots
-- (fn::connect_usage_flush, session système : UPSERT par clé [organisation, jour, connexion,
-- service], connecteur lu sur la connexion, cumul mal adressé écarté, contrôles par lyxal_core),
-- lecture d'une période (fn::connect_usage_list, droit connect.audit.read de l'organisation,
-- sommes, filtres, pages, période bornée), conservation réglable de l'installation et purge
-- (fn::connect_purge_due), droits (écriture réservée à la session système, lecture par
-- connect.audit.read, écritures directes refusées par la table).
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.audit.read", "connect.connection.read"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.connection.read", "connect.connection.use"] }
-- identité robot: { "id": "auth_session:robot", "pv": 1, "permissions": ["connect.worker", "connect.audit.read"] }
-- identité beta: { "id": "auth_session:beta", "pv": 1, "permissions": ["connect.audit.read"] }

-- préparation: organisations, identités, sessions, connexions
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Conseil" };
    FOR $n IN ["admin", "membre", "robot"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_identity:beta CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "beta@lyxal.test" } };
    RELATE auth_identity:beta->auth_member_of->auth_organization:beta;
    CREATE auth_session:beta CONTENT { identity: auth_identity:beta, organization: auth_organization:beta, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE connect_connection:c1 CONTENT { tenant: auth_organization:alpha, connector: "google", major: 1, auth_mode: "oauth2_code", owner: auth_identity:admin, label: "Agenda", secret_path: "connect/connections/c1/credentials", state: "active", created_by: "system" };
    CREATE connect_connection:c2 CONTENT { tenant: auth_organization:alpha, connector: "slack", major: 1, auth_mode: "oauth2_code", owner: auth_identity:admin, label: "Équipe", secret_path: "connect/connections/c2/credentials", state: "active", created_by: "system" };
    CREATE connect_connection:b1 CONTENT { tenant: auth_organization:beta, connector: "stripe", major: 1, auth_mode: "bearer", owner: auth_identity:beta, label: "Paiements", secret_path: "connect/connections/b1/credentials", state: "active", created_by: "system" };
};

-- test: cumuls écrits par lots : une ligne par jour, organisation, connexion et service, ajoutés par UPSERT ; connecteur lu sur la connexion
{
    LET $today = time::floor(time::now(), 1d);
    LET $first = fn::connect_usage_flush({ batch: rand::uuid::v7(), items: [
        { tenant: "auth_organization:alpha", connection: "connect_connection:c1", service: "calendar", day: $today, succeeded: 3, failed: 1, bytes_sent: 120, bytes_received: 4000 },
        { tenant: "auth_organization:alpha", connection: "connect_connection:c1", service: "drive", day: $today, succeeded: 2, bytes_received: 900 },
        { tenant: "auth_organization:alpha", connection: "connect_connection:c2", day: $today, refused: 4 },
        { tenant: "auth_organization:beta", connection: "connect_connection:b1", service: "payments", day: $today - 2d, succeeded: 7 }
    ] });
    LET $second = fn::connect_usage_flush({ batch: rand::uuid::v7(), items: [
        { tenant: "auth_organization:alpha", connection: "connect_connection:c1", service: "calendar", day: $today + 3h, succeeded: 2, refused: 1, bytes_sent: 30 }
    ] });
    LET $row = (SELECT * FROM ONLY type::record("connect_usage", [auth_organization:alpha, $today, connect_connection:c1, "calendar"]));
    LET $refusals = (SELECT * FROM ONLY type::record("connect_usage", [auth_organization:alpha, $today, connect_connection:c2, ""]));
    RETURN $first.ok AND $first.data == { written: 4, skipped: 0, replayed: false } AND $second.data == { written: 1, skipped: 0, replayed: false }
        AND $row.connector = "google" AND $row.service = "calendar" AND $row.day = $today AND $row.tenant = auth_organization:alpha
        AND $row.succeeded = 5 AND $row.refused = 1 AND $row.failed = 1 AND $row.bytes_sent = 150 AND $row.bytes_received = 4000
        AND $refusals.connector = "slack" AND $refusals.service = "" AND $refusals.refused = 4 AND $refusals.succeeded = 0
        AND count(SELECT id FROM connect_usage) = 4;
};

-- test: cumul mal adressé (connexion inconnue, ou d'une autre organisation) écarté sans rien écrire
{
    LET $flushed = fn::connect_usage_flush({ batch: rand::uuid::v7(), items: [
        { tenant: "auth_organization:beta", connection: "connect_connection:c1", service: "calendar", day: time::now(), succeeded: 1 },
        { tenant: "auth_organization:alpha", connection: "connect_connection:absente", day: time::now(), refused: 1 }
    ] });
    RETURN $flushed.data == { written: 0, skipped: 2, replayed: false } AND count(SELECT id FROM connect_usage) = 4;
};

-- test: cumuls contrôlés par lyxal_core : lot vide ou trop grand, champ inconnu, jour hors de la conservation, nombre négatif
{
    LET $empty = fn::connect_usage_flush({ batch: rand::uuid::v7(), items: [] });
    LET $big = fn::connect_usage_flush({ batch: rand::uuid::v7(), items: array::map(array::range(0, 501), |$n| { tenant: "auth_organization:alpha", connection: "connect_connection:c1", day: time::now(), succeeded: 1 }) });
    LET $bad = fn::connect_usage_flush({ batch: rand::uuid::v7(), items: [
        { tenant: "auth_organization:alpha", connection: "connect_connection:c1", day: time::now(), succeeded: 1 },
        { tenant: "auth_organization:alpha", connection: "connect_connection:c1", day: time::now() - 500d, succeeded: -1, acteur: "auth_identity:admin" }
    ] });
    LET $future = fn::connect_usage_flush({ batch: rand::uuid::v7(), items: [{ tenant: "auth_organization:alpha", connection: "connect_connection:c1", day: time::now() + 3d }] });
    RETURN $empty.error.code = "CONNECT_INVALID_PARAMETERS" AND $big.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $bad.error.code = "CONNECT_INVALID_PARAMETERS" AND array::len($bad.error.details.fields.items) = 1 AND $bad.error.details.fields.items[0].index = 1
        AND $future.error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_usage_flush({}).error.code = "CONNECT_INVALID_PARAMETERS"
        AND math::sum((SELECT VALUE succeeded FROM connect_usage)) = 14;
};

-- test: lecture d'une période par connect.audit.read : lignes les plus récentes d'abord, sommes, filtres, pages
-- en tant que: admin
{
    LET $all = fn::connect_usage_list({ tenant: "auth_organization:alpha" });
    LET $google = fn::connect_usage_list({ tenant: "auth_organization:alpha", connector: "google", limit: 1 });
    LET $c2 = fn::connect_usage_list({ tenant: "auth_organization:alpha", connection: "connect_connection:c2" });
    LET $page = fn::connect_usage_list({ tenant: "auth_organization:alpha", limit: 1, start: 2 });
    LET $old = fn::connect_usage_list({ tenant: "auth_organization:alpha", from: time::now() - 90d, to: time::now() - 10d });
    RETURN $all.ok AND $all.data.total = 3 AND $all.data.to = time::floor(time::now(), 1d) AND $all.data.from = time::floor(time::now(), 1d) - 29d
        AND $all.data.totals == { succeeded: 7, refused: 5, failed: 1, bytes_sent: 150, bytes_received: 4900 }
        AND $all.data.items[0].connector = "google" AND $all.data.items[0].service = "calendar" AND $all.data.items[2].connector = "slack"
        AND $google.data.total = 2 AND array::len($google.data.items) = 1 AND $google.data.totals.succeeded = 7
        AND $c2.data.total = 1 AND $c2.data.items[0].refused = 4 AND $c2.data.items[0].connection = connect_connection:c2
        AND array::len($page.data.items) = 1 AND $page.data.items[0].connector = "slack"
        AND $old.data.total = 0 AND $old.data.totals.succeeded = 0;
};

-- test: lecture limitée à l'organisation demandée (les compteurs de Beta lus par Beta seulement)
-- en tant que: beta
RETURN fn::connect_usage_list({ tenant: "auth_organization:beta" }).data.totals.succeeded = 7
    AND fn::connect_usage_list({ tenant: "auth_organization:alpha" }).error.code = "CONNECT_PERMISSION_DENIED"
    AND count(SELECT id FROM connect_usage) = 1;

-- test: période inversée, trop longue ou paramètre inconnu refusés
-- en tant que: admin
RETURN fn::connect_usage_list({ tenant: "auth_organization:alpha", from: time::now(), to: time::now() - 2d }).error.code = "CONNECT_USAGE_RANGE_INVALID"
    AND fn::connect_usage_list({ tenant: "auth_organization:alpha", from: time::now() - 400d }).error.code = "CONNECT_USAGE_RANGE_INVALID"
    AND fn::connect_usage_list({ tenant: "auth_organization:alpha", from: time::now() - 399d }).ok
    AND fn::connect_usage_list({ tenant: "auth_organization:alpha", limit: 5000 }).error.code = "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_usage_list({ tenant: "auth_organization:alpha", acteur: "x" }).error.code = "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_usage_list({}).error.code = "CONNECT_INVALID_PARAMETERS";

-- test: compteurs invisibles et illisibles sans connect.audit.read
-- en tant que: membre
RETURN count(SELECT id FROM connect_usage) = 0
    AND fn::connect_usage_list({ tenant: "auth_organization:alpha" }).error.code = "CONNECT_PERMISSION_DENIED";

-- test: écriture des cumuls réservée à la session système (même pour connect.worker)
-- en tant que: robot
RETURN fn::connect_usage_flush({ batch: rand::uuid::v7(), items: [{ tenant: "auth_organization:alpha", connection: "connect_connection:c1", day: time::now(), succeeded: 1 }] }).error.code = "CONNECT_PERMISSION_DENIED"
    AND math::sum((SELECT VALUE succeeded FROM connect_usage)) = 7;

-- test: compteurs créés, modifiés ou supprimés directement par une personne : refusés par la table
-- en tant que: admin
{
    LET $created = (CREATE connect_usage CONTENT { tenant: auth_organization:alpha, day: time::floor(time::now(), 1d), connection: connect_connection:c1, connector: "google", service: "faux", succeeded: 99 });
    UPDATE connect_usage SET succeeded = 0;
    DELETE connect_usage;
    RETURN array::len($created) = 0 AND math::sum((SELECT VALUE succeeded FROM connect_usage)) = 7 AND count(SELECT id FROM connect_usage) = 3;
};

-- test: conservation réglée pour l'installation seulement (30 à 3 650 jours, 400 par défaut)
{
    LET $default = fn::connect_settings_get({}).data.effective.usage_retention_days;
    LET $tenant = fn::connect_settings_set({ tenant: "auth_organization:alpha", usage_retention_days: 60 });
    LET $low = fn::connect_settings_set({ usage_retention_days: 10 });
    LET $set = fn::connect_settings_set({ usage_retention_days: 30 });
    RETURN $default = 400 AND $tenant.error.code = "CONNECT_INVALID_PARAMETERS" AND $tenant.error.details.fields.usage_retention_days = ["CONNECT_INSTALLATION_ONLY"]
        AND $low.error.code = "CONNECT_INVALID_PARAMETERS" AND $set.ok AND $set.data.effective.usage_retention_days = 30;
};

-- test: purge des compteurs au-delà de la conservation de l'installation, les autres gardés
{
    -- Ligne ancienne écrite directement (la fonction refuse un jour hors de la conservation)
    CREATE type::record("connect_usage", [auth_organization:alpha, time::floor(time::now(), 1d) - 45d, connect_connection:c1, "calendar"]) CONTENT {
        tenant: auth_organization:alpha, day: time::floor(time::now(), 1d) - 45d, connection: connect_connection:c1, connector: "google", service: "calendar", succeeded: 9
    };
    LET $purged = fn::connect_purge_due({});
    LET $again = fn::connect_purge_due({});
    RETURN $purged.ok AND $purged.data.usage = 1 AND $again.data.usage = 0 AND count(SELECT id FROM connect_usage) = 4
        AND count(SELECT id FROM connect_usage WHERE day < time::now() - 31d) = 0;
};

-- test: lot renvoyé après une réponse perdue (même identifiant) : reconnu, rien n'est ajouté une seconde fois ; identifiant contrôlé par lyxal_core
{
    LET $batch = rand::uuid::v7();
    LET $today = time::floor(time::now(), 1d);
    LET $lot = [{ tenant: "auth_organization:alpha", connection: "connect_connection:c2", service: "chat", day: $today, succeeded: 2, bytes_sent: 10 }];
    LET $sent = fn::connect_usage_flush({ batch: $batch, items: $lot });
    LET $again = fn::connect_usage_flush({ batch: $batch, items: $lot });
    LET $row = (SELECT * FROM ONLY type::record("connect_usage", [auth_organization:alpha, $today, connect_connection:c2, "chat"]));
    LET $text = fn::connect_usage_flush({ batch: <string> rand::uuid::v7(), items: $lot });
    LET $missing = fn::connect_usage_flush({ items: $lot });
    RETURN $sent.data == { written: 1, skipped: 0, replayed: false } AND $again.data == { written: 0, skipped: 0, replayed: true }
        AND $row.succeeded = 2 AND $row.bytes_sent = 10
        AND record::exists(type::record("connect_usage_batch", $batch))
        AND (SELECT VALUE items FROM ONLY type::record("connect_usage_batch", $batch)) = 1
        AND $text.error.code = "CONNECT_INVALID_PARAMETERS" AND $missing.error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: lots inscrits purgés après 7 jours par connect.purge (lots récents gardés)
{
    CREATE connect_usage_batch:vieux CONTENT { at: time::now() - 8d, items: 3 };
    LET $lots = count(SELECT id FROM connect_usage_batch);
    LET $purged = fn::connect_purge_due({});
    RETURN $purged.ok AND $purged.data.usage_batches = 1 AND !record::exists(connect_usage_batch:vieux)
        AND count(SELECT id FROM connect_usage_batch) = $lots - 1 AND $lots > 1;
};

-- test: lots inscrits invisibles et intouchables par une personne, même connect.worker et connect.audit.read
-- en tant que: robot
{
    LET $created = (CREATE connect_usage_batch CONTENT { at: time::now(), items: 1 } RETURN id);
    RETURN count(SELECT id FROM connect_usage_batch) = 0 AND array::len($created) = 0;
};
