// SPDX-License-Identifier: AGPL-3.0-only

//! Rotation de la clé « fichiers » d'une organisation : la clé de recherche d'un compte et la clé
//! de hachage de l'anti-spam sont rescellées par la maintenance du courrier ; l'ancienne clé n'est
//! détruite que lorsque le stockage et le courrier l'ont libérée, et les clés HMAC ne changent pas.

use lyxal_crypto::{sign_hmac_sha256, HmacKey, SecretContext};
use lyxal_mail::search::SearchKeys;
use lyxal_runtime::worker::CancellationToken;
use lyxal_secrets::{RotatorRegistry, SealedFileKey, SecretsMaintenance, SecretsStore};
use lyxal_storage::StorageCleanup;
use lyxal_surreal::RecordId;

use crate::support::{bench, Bench};

async fn state(bench: &Bench, key_id: &str) -> String {
    bench
        .value(&format!(
            "RETURN SELECT VALUE state FROM ONLY secrets_tenant_key WHERE key_id = '{key_id}' LIMIT 1;"
        ))
        .await
}

#[tokio::test]
async fn a_files_key_rotation_reseals_the_mail_keys_before_the_old_key_is_destroyed() {
    let bench = bench().await;
    let stop = CancellationToken::new();
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let tenant = RecordId::new("auth_organization", "alpha");
    let account = RecordId::parse_simple(&jean.account).expect("compte");
    let search = || SearchKeys::new(bench.system.clone(), bench.file_keys.clone());
    let (search_key, created) = search().key(&tenant, &account).await.expect("clé");
    assert!(created);
    let context =
        SecretContext::with_tenant("alpha", "lyxal_mail", "mail_spam_model", "alpha", "key")
            .expect("contexte");
    let spam_key = HmacKey::generate().expect("clé");
    let sealed = bench
        .file_keys
        .seal_hmac_key(Some(&tenant), &spam_key, &context)
        .await
        .expect("scellement");
    let old = sealed.key_id().to_string();
    bench
        .run(&format!(
            "LET $posed = fn::mail_spam_key_set({{ tenant: 'auth_organization:alpha', sealed: '{}', key_id: '{old}' }}); IF !$posed.ok {{ THROW $posed.error.code }};",
            sealed.as_str()
        ))
        .await;

    // Clé « fichiers » vieillie au-delà de sa période : la maintenance du coffre-fort la remplace
    bench
        .run(&format!(
            "LET $k = (SELECT * FROM ONLY secrets_tenant_key WHERE key_id = '{old}' LIMIT 1);
             DELETE $k.id;
             CREATE secrets_tenant_key CONTENT {{ tenant: $k.tenant, purpose: 'files', key_id: $k.key_id, wrapped: $k.wrapped, created_at: time::now() - 400d }};"
        ))
        .await;
    let rotated = SecretsMaintenance::new(
        SecretsStore::new(bench.client.clone()),
        Some(bench.master.clone()),
        RotatorRegistry::new(),
        10,
    )
    .run(&stop)
    .await
    .expect("rotation");
    assert_eq!(rotated.tenant_keys_rotated, 1);

    // Le stockage n'a plus besoin de l'ancienne clé : elle reste, le courrier s'en sert
    let cleaned = StorageCleanup::new(bench.storage_store.clone(), bench.backends.clone(), 10)
        .with_file_keys(bench.file_keys.clone())
        .run(&stop)
        .await
        .expect("nettoyage");
    assert_eq!(
        (
            cleaned.retired_keys_released,
            cleaned.retired_keys_destroyed
        ),
        (1, 0)
    );
    assert_eq!(state(&bench, &old).await, "decrypt_only");

    // Rescellées aussitôt ; libérée seulement une heure après le retrait
    let report = bench.maintenance.run(&stop).await.expect("maintenance");
    assert_eq!(
        (
            report.keys_resealed,
            report.keys_released,
            report.keys_failed
        ),
        (2, 0, 0)
    );
    assert_eq!(state(&bench, &old).await, "decrypt_only");
    bench
        .run(&format!(
            "UPDATE secrets_tenant_key SET retired_at = time::now() - 2h WHERE key_id = '{old}';"
        ))
        .await;
    let report = bench.maintenance.run(&stop).await.expect("maintenance");
    assert_eq!(
        (
            report.keys_resealed,
            report.keys_released,
            report.keys_failed
        ),
        (0, 1, 0)
    );
    assert_eq!(state(&bench, &old).await, "destroyed");

    // Mêmes clés HMAC sous leur nouvelle enveloppe
    let (again, created) = search().key(&tenant, &account).await.expect("clé relue");
    assert!(!created);
    assert_eq!(
        sign_hmac_sha256(&search_key, b"facture"),
        sign_hmac_sha256(&again, b"facture")
    );
    let stored: String = bench
        .value("RETURN SELECT VALUE key.sealed FROM ONLY mail_spam_model:alpha;")
        .await;
    let stored = SealedFileKey::parse(&stored).expect("enveloppe");
    assert_ne!(stored.key_id(), old);
    let reopened = bench
        .file_keys
        .open_hmac_key(Some(&tenant), &stored, &context)
        .await
        .expect("clé relue");
    assert_eq!(
        sign_hmac_sha256(&spam_key, b"facture"),
        sign_hmac_sha256(&reopened, b"facture")
    );
}
