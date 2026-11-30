//! Sorte `managed_token` par le client d'un module (`SecretsClient`) : création, écritures et
//! lectures sans entrée de journal par opération, deux versions gardées, refus journalisés,
//! résumé journalier écrit par la maintenance.

use lyxal_crypto::SecretBytes;
use lyxal_runtime::worker::CancellationToken;
use lyxal_secrets::{RotatorRegistry, SecretsClient, SecretsMaintenance};
use lyxal_surreal::ToSql;

use crate::support::{bench, code, ALPHA};

const PATH: &str = "connect/connections/c1/credentials";

fn value(text: &str) -> SecretBytes {
    SecretBytes::new(text.as_bytes().to_vec()).expect("valeur")
}

#[tokio::test]
async fn managed_token_is_written_and_read_without_an_entry_per_operation() {
    let bench = bench().await;
    let connect = SecretsClient::new(
        bench.store.clone(),
        Some(bench.master.clone()),
        "lyxal_connect",
    );
    let record = connect
        .create_managed_token(Some(ALPHA.to_string()), PATH, Some("Jeton d'essai".into()))
        .await
        .expect("fiche");
    assert_eq!(record.kind, "managed_token");
    assert_eq!(record.consumers, vec!["lyxal_connect".to_string()]);
    assert_eq!(record.visibility, "restricted");

    for round in 1..=4 {
        connect
            .write_managed_token(
                Some(ALPHA.to_string()),
                PATH,
                value(&format!(r#"{{"access_token":"a{round}"}}"#)),
            )
            .await
            .expect("écriture");
    }
    for _ in 0..3 {
        let read = connect
            .read_managed_token(Some(ALPHA.to_string()), PATH)
            .await
            .expect("lecture");
        assert_eq!(read.number, 4);
        assert_eq!(read.value.expose_secret(), br#"{"access_token":"a4"}"#);
    }

    let live: Vec<i64> = bench
        .values(&format!(
            "SELECT VALUE number FROM secrets_version WHERE secret = {} AND state != 'destroyed' ORDER BY number ASC",
            record.id.to_sql()
        ))
        .await;
    assert_eq!(live, vec![3, 4]);
    let journal = bench.journal(Some(ALPHA)).await;
    let actions: Vec<&str> = journal
        .iter()
        .filter_map(|e| e.event["action"].as_str())
        .collect();
    assert_eq!(
        actions.iter().filter(|a| **a == "version.create").count(),
        1
    );
    assert!(!actions.contains(&"version.destroy"));
    assert!(!actions.contains(&"secret.read"));
    let counted: (i64, i64) = (
        bench
            .value(&format!(
                "RETURN (SELECT VALUE token_writes FROM ONLY {})",
                record.id.to_sql()
            ))
            .await,
        bench
            .value(&format!(
                "RETURN (SELECT VALUE token_reads FROM ONLY {})",
                record.id.to_sql()
            ))
            .await,
    );
    assert_eq!(counted, (3, 1));
}

#[tokio::test]
async fn another_consumer_is_refused_and_the_refusal_is_journaled() {
    let bench = bench().await;
    let connect = SecretsClient::new(
        bench.store.clone(),
        Some(bench.master.clone()),
        "lyxal_connect",
    );
    connect
        .create_managed_token(Some(ALPHA.to_string()), PATH, None)
        .await
        .expect("fiche");
    connect
        .write_managed_token(Some(ALPHA.to_string()), PATH, value("x"))
        .await
        .expect("écriture");
    let other = SecretsClient::new(
        bench.store.clone(),
        Some(bench.master.clone()),
        "lyxal_notification",
    );
    assert_eq!(
        code(
            other
                .read_managed_token(Some(ALPHA.to_string()), PATH)
                .await
        ),
        "SECRETS_CONSUMER_NOT_ALLOWED"
    );
    let journal = bench.journal(Some(ALPHA)).await;
    assert!(journal
        .iter()
        .any(|e| e.event["action"] == "secret.read" && e.event["outcome"] == "denied"));
    // Un secret ordinaire ne se lit pas sans ticket
    let plain = bench.secret(Some(ALPHA), "api/brevo").await;
    bench.put(&plain, b"cle").await;
    assert_eq!(
        code(
            connect
                .read_managed_token(Some(ALPHA.to_string()), "api/brevo")
                .await
        ),
        "SECRETS_KIND_RESERVED"
    );
}

#[tokio::test]
async fn maintenance_writes_one_activity_entry_per_closed_day() {
    let bench = bench().await;
    let connect = SecretsClient::new(
        bench.store.clone(),
        Some(bench.master.clone()),
        "lyxal_connect",
    );
    let record = connect
        .create_managed_token(Some(ALPHA.to_string()), PATH, None)
        .await
        .expect("fiche");
    for round in 0..3 {
        connect
            .write_managed_token(Some(ALPHA.to_string()), PATH, value(&format!("v{round}")))
            .await
            .expect("écriture");
    }
    let maintenance = SecretsMaintenance::new(
        bench.store.clone(),
        Some(bench.master.clone()),
        RotatorRegistry::new(),
        10,
    );
    let report = maintenance
        .run(&CancellationToken::new())
        .await
        .expect("passage");
    assert_eq!(report.tokens_summarized, 0, "jour en cours : pas de résumé");
    bench
        .run(&format!(
            "UPDATE {} SET token_activity_from = time::floor(time::now(), 1d) - 1h",
            record.id.to_sql()
        ))
        .await;
    let report = maintenance
        .run(&CancellationToken::new())
        .await
        .expect("passage");
    assert_eq!(report.tokens_summarized, 1);
    let journal = bench.journal(Some(ALPHA)).await;
    let activity: Vec<_> = journal
        .iter()
        .filter(|e| e.event["action"] == "token.activity")
        .collect();
    assert_eq!(activity.len(), 1);
}

/// Point 5 du sous-plan §8.8 (validé par le CTO) : un `managed_token` supprimé est purgé aussitôt,
/// même sous la protection contre la purge.
#[tokio::test]
async fn deleted_managed_token_is_purged_at_once_despite_purge_protection() {
    let bench = bench().await;
    bench
        .run("fn::secrets_settings_set({ tenant: 'auth_organization:alpha', purge_protection: true });")
        .await;
    let connect = SecretsClient::new(
        bench.store.clone(),
        Some(bench.master.clone()),
        "lyxal_connect",
    );
    let record = connect
        .create_managed_token(Some(ALPHA.to_string()), PATH, None)
        .await
        .expect("fiche");
    connect
        .write_managed_token(Some(ALPHA.to_string()), PATH, value("jeton"))
        .await
        .expect("écriture");
    let purged = connect
        .delete_managed_token(Some(ALPHA.to_string()), PATH)
        .await
        .expect("purge");
    assert!(purged.purged);
    let left: i64 = bench
        .value(&format!(
            "RETURN count(SELECT id FROM secrets_version WHERE secret = {})",
            record.id.to_sql()
        ))
        .await;
    assert_eq!(left, 0);
    let journal = bench.journal(Some(ALPHA)).await;
    assert!(journal.iter().any(|e| e.event["action"] == "secret.purge"));
    assert_eq!(
        code(
            connect
                .read_managed_token(Some(ALPHA.to_string()), PATH)
                .await
        ),
        "SECRETS_SECRET_NOT_FOUND"
    );
    let other = SecretsClient::new(
        bench.store.clone(),
        Some(bench.master.clone()),
        "lyxal_notification",
    );
    connect
        .create_managed_token(Some(ALPHA.to_string()), PATH, None)
        .await
        .expect("fiche recréée");
    assert_eq!(
        code(
            other
                .delete_managed_token(Some(ALPHA.to_string()), PATH)
                .await
        ),
        "SECRETS_CONSUMER_NOT_ALLOWED"
    );
}

#[tokio::test]
async fn a_sealed_version_is_written_by_the_consumer_and_never_replaces_a_newer_one() {
    use lyxal_secrets::models::SealedVersion;

    let bench = bench().await;
    let connect = SecretsClient::new(
        bench.store.clone(),
        Some(bench.master.clone()),
        "lyxal_connect",
    );
    connect
        .create_managed_token(Some(ALPHA.to_string()), PATH, None)
        .await
        .expect("fiche");
    connect
        .write_managed_token(
            Some(ALPHA.to_string()),
            PATH,
            value(r#"{"access_token":"a1"}"#),
        )
        .await
        .expect("première version");
    // Deux écrivains scellent la même version suivante
    let first = connect
        .seal_managed_token(
            Some(ALPHA.to_string()),
            PATH,
            &value(r#"{"access_token":"a2"}"#),
        )
        .await
        .expect("scellée");
    let late = connect
        .seal_managed_token(
            Some(ALPHA.to_string()),
            PATH,
            &value(r#"{"access_token":"en-retard"}"#),
        )
        .await
        .expect("scellée");
    assert_eq!((first.number, late.number), (2, 2));
    assert_eq!(first.keys, Some(vec!["access_token".to_string()]));
    assert!(!format!("{first:?}").contains(&first.envelope));
    // Rien n'est écrit au scellement
    assert_eq!(
        connect
            .read_managed_token(Some(ALPHA.to_string()), PATH)
            .await
            .expect("lecture")
            .number,
        1
    );
    // Écrite par le contrat public fn::secrets_version_add (transaction du consommateur)
    let add = |sealed: &SealedVersion| {
        format!(
            "RETURN fn::secrets_version_add({{ secret: '{}', number: {}, envelope: '{}', key_id: '{}' }})",
            sealed.secret, sealed.number, sealed.envelope, sealed.key_id
        )
    };
    let written: bool = bench.value(&format!("{}.ok", add(&first))).await;
    assert!(written);
    let refused: String = bench.value(&format!("{}.error.code", add(&late))).await;
    assert_eq!(refused, "SECRETS_VERSION_CONFLICT");
    let read = connect
        .read_managed_token(Some(ALPHA.to_string()), PATH)
        .await
        .expect("lecture");
    assert_eq!(read.number, 2);
    assert_eq!(read.value.expose_secret(), br#"{"access_token":"a2"}"#);

    // Une autre sorte de secret n'est pas scellée ainsi
    bench.secret(Some(ALPHA), "api/brevo").await;
    assert_eq!(
        code(
            connect
                .seal_managed_token(Some(ALPHA.to_string()), "api/brevo", &value("x"))
                .await
        ),
        "SECRETS_INVALID_PARAMETERS"
    );
}
