// SPDX-License-Identifier: AGPL-3.0-only

//! Purge et rotation de la clé « fichiers ».

use crate::support::{bench, event};
use lyxal_calendar::MaintenanceReport;
use lyxal_secrets::{RotatorRegistry, SecretsMaintenance, SecretsStore};
use tokio_util::sync::CancellationToken;

#[tokio::test]
async fn a_deleted_calendar_is_emptied() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    for name in ["a", "b", "c"] {
        jean.put(&format!("agenda/{name}.ics"), &event(name, name))
            .await;
    }
    jean.send("DELETE", "agenda/", &[], "").await;
    let stop = CancellationToken::new();
    let report = bench.maintenance.run(&stop).await.unwrap();
    assert!(report.deleting >= 3, "{report:?}");
    let left: Vec<i64> = bench
        .values("SELECT VALUE count FROM (SELECT count() FROM calendar_object, calendar_body, calendar_collection GROUP ALL)")
        .await;
    assert!(left.iter().all(|count| *count == 0), "{left:?}");
}

#[tokio::test]
async fn texts_survive_a_rotation_and_free_the_old_key() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    for name in ["a", "b", "c"] {
        jean.put(&format!("agenda/{name}.ics"), &event(name, name))
            .await;
    }
    // Version que les invités ont, et valeurs personnelles : deux autres textes, sous la clé du premier
    bench
        .run(
            "LET $b = (SELECT * FROM ONLY calendar_body LIMIT 1);
             LET $o = type::record('calendar_object', record::id($b.id));
             LET $c = $o.collection;
             CREATE type::record('calendar_announced', record::id($b.id)) CONTENT { tenant: $c.tenant, object: $o, collection: $c, content: $b.content, sealed_key: $b.sealed_key };
             CREATE auth_identity:lise CONTENT { schema: auth_identity_schema:default_v1, traits: { email: 'lise@lyxal.test' } };
             RELATE auth_identity:lise->auth_member_of->auth_organization:alpha;
             RELATE auth_identity:lise->calendar_access->$c CONTENT { tenant: $c.tenant, level: 'read', name: 'x' };
             CREATE type::record('calendar_personal', record::id($b.id)) CONTENT { tenant: $c.tenant, identity: auth_identity:lise, object: $o, collection: $c, seq: 1, size: 10, content: $b.content, sealed_key: $b.sealed_key };",
        )
        .await;
    let before = jean.send("GET", "agenda/a.ics", &[], "").await;
    // Clé vieillie au-delà de sa période
    bench
        .run(
            "LET $k = (SELECT * FROM ONLY secrets_tenant_key LIMIT 1);
             DELETE $k.id;
             CREATE secrets_tenant_key CONTENT { tenant: $k.tenant, purpose: 'files', key_id: $k.key_id, wrapped: $k.wrapped, created_at: time::now() - 400d };",
        )
        .await;
    let stop = CancellationToken::new();
    let store = SecretsStore::new(bench.client.clone());
    let master = Some(bench.master.clone());
    let secrets = SecretsMaintenance::new(store, master, RotatorRegistry::new(), 10);
    assert_eq!(secrets.run(&stop).await.unwrap().tenant_keys_rotated, 1);

    let report = bench.maintenance.run(&stop).await.unwrap();
    let resealed = MaintenanceReport {
        keys_resealed: 5,
        ..MaintenanceReport::default()
    };
    assert_eq!(report, resealed);
    // Libérée une heure après le retrait
    bench
        .run("UPDATE secrets_tenant_key SET retired_at = time::now() - 2h WHERE retired_at IS NOT NONE;")
        .await;
    let report = bench.maintenance.run(&stop).await.unwrap();
    let released = MaintenanceReport {
        keys_released: 1,
        ..MaintenanceReport::default()
    };
    assert_eq!(report, released);
    let after = jean.send("GET", "agenda/a.ics", &[], "").await;
    assert_eq!(
        (after.body.as_str(), after.header("etag")),
        (before.body.as_str(), before.header("etag"))
    );
}

/// Réglages d'une personne partie sans agenda, page après page.
#[tokio::test]
async fn settings_of_people_gone_are_erased() {
    let bench = bench().await;
    bench.person("jean").await;
    bench
        .run(
            "CREATE calendar_inbox:jean CONTENT { tenant: auth_organization:alpha, identity: auth_identity:jean };
             DELETE auth_member_of WHERE in = auth_identity:jean;",
        )
        .await;
    let stop = CancellationToken::new();
    let changed = MaintenanceReport {
        settings: 1,
        ..MaintenanceReport::default()
    };
    // Datés, puis effacés après le délai
    assert_eq!(bench.maintenance.run(&stop).await.unwrap(), changed);
    let quiet = bench.maintenance.run(&stop).await.unwrap();
    assert_eq!(quiet, MaintenanceReport::default());
    bench
        .run("UPDATE calendar_inbox SET departed_at = time::now() - 40d;")
        .await;
    assert_eq!(bench.maintenance.run(&stop).await.unwrap(), changed);
    let left: Vec<surrealdb::types::RecordId> =
        bench.values("SELECT VALUE id FROM calendar_inbox;").await;
    assert!(left.is_empty());
}
