// SPDX-License-Identifier: AGPL-3.0-only

//! Socle anti-spam (sous-lot 11b) : contrats Rust des fonctions `fn::mail_spam_*` lus et écrits
//! par les enveloppes `MailStore` (réglages, listes d'expéditeurs, préparation du verdict, clé,
//! baux et versions du modèle, échantillons, destinataires écrits). Les règles sont éprouvées
//! par `tests/antispam.test.surql`.

use std::collections::BTreeMap;

use lyxal_mail::models::{
    SettingsGetParams, SettingsSetParams, SpamKeySetParams, SpamModelClaimParams,
    SpamModelCommitParams, SpamModelRefParams, SpamPrepareAccount, SpamPrepareParams,
    SpamSampleClaimParams, SpamSampleRecordItem, SpamSampleRecordParams, SpamSender,
    SpamSenderAddParams, SpamSenderKind, SpamSenderListParams, SpamSenderRemoveParams,
    SpamSentItem, SpamSentRecordParams,
};
use lyxal_surreal::ToSql;

use crate::support::{bench, code};

const HASH: &str = "0123456789abcdef0123456789abcdef";

#[tokio::test]
async fn the_antispam_contracts_round_trip_through_the_store() {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;

    // Réglages : surcharges entières rangées en nombres décimaux, lues par les réglages effectifs
    bench
        .system
        .settings_set(SettingsSetParams {
            spam_scores: Some(BTreeMap::from([("RULE_A".to_string(), 3.0)])),
            spam_min_samples: Some(1),
            ..SettingsSetParams::default()
        })
        .await
        .expect("réglages de l'installation");
    bench
        .run("RETURN fn::mail_settings_set({ tenant: 'auth_organization:alpha', spam_scores: { RULE_B: -2 }, spam_quarantine_score: 12 });")
        .await;
    let view = bench
        .system
        .settings_get(SettingsGetParams {
            tenant: Some("auth_organization:alpha".to_string()),
        })
        .await
        .expect("réglages de l'organisation");
    assert_eq!(
        view.effective.spam_scores,
        BTreeMap::from([("RULE_A".to_string(), 3.0), ("RULE_B".to_string(), -2.0)])
    );
    assert_eq!(view.effective.spam_quarantine_score, Some(12.0));
    assert_eq!(view.effective.spam_junk_score, 5.0);
    assert!(view.effective.spam_enabled && view.effective.spam_learning);

    // Listes d'expéditeurs du titulaire
    let added = jean
        .store
        .spam_sender_add(SpamSenderAddParams {
            account: None,
            tenant: None,
            kind: SpamSenderKind::Allow,
            value: "Paul@Ailleurs.test".to_string(),
        })
        .await
        .expect("expéditeur approuvé");
    assert_eq!(added.value, "paul@ailleurs.test");
    let page = jean
        .store
        .spam_sender_list(SpamSenderListParams::default())
        .await
        .expect("liste");
    assert_eq!(page.items, vec![added.clone()]);
    assert!(page.cursor.is_none());

    // Préparation du verdict par le worker : approuvé seulement si l'expéditeur est authentifié
    let prepared = bench
        .system
        .spam_prepare(SpamPrepareParams {
            tenant: "auth_organization:alpha".to_string(),
            accounts: vec![SpamPrepareAccount {
                account: jean.account.clone(),
                reputation: vec![HASH.to_string()],
                replies: vec!["inconnu@ailleurs.test".to_string()],
            }],
            sender: Some(SpamSender {
                address: Some("paul@ailleurs.test".to_string()),
                domain: Some("ailleurs.test".to_string()),
                org_domain: Some("ailleurs.test".to_string()),
                authenticated: true,
            }),
        })
        .await
        .expect("préparation");
    assert_eq!(prepared.settings.min_samples, 1);
    assert!(prepared.model.is_none());
    let account = &prepared.accounts[0];
    assert!(account.allow && !account.block && !account.replied);
    assert!(account.reputation.is_empty());

    let removed = jean
        .store
        .spam_sender_remove(SpamSenderRemoveParams {
            entry: added.entry.to_sql(),
        })
        .await
        .expect("retrait");
    assert_eq!(removed.entry, added.entry);

    // Destinataires écrits : réputation sent_to comptée saine
    let sent = bench
        .system
        .spam_sent_record(SpamSentRecordParams {
            items: vec![SpamSentItem {
                account: jean.account.clone(),
                hash: HASH.to_string(),
            }],
        })
        .await
        .expect("destinataires écrits");
    assert_eq!(sent.recorded, 1);

    // Clé, bail et version du modèle
    let key = bench
        .system
        .spam_key_set(SpamKeySetParams {
            tenant: "auth_organization:alpha".to_string(),
            sealed: "enc:v2:fichiers-alpha:AAAA".to_string(),
            key_id: "fichiers-alpha".to_string(),
        })
        .await
        .expect("clé");
    assert_eq!(key.created, Some(true));
    let lease = bench
        .system
        .spam_model_claim(SpamModelClaimParams {
            tenant: "auth_organization:alpha".to_string(),
            node: "n1".to_string(),
            lease_seconds: None,
        })
        .await
        .expect("bail");
    assert!(lease.acquired);
    assert_eq!(lease.key.expect("clé du modèle").key_id, "fichiers-alpha");
    let generation = lease.generation.expect("génération");
    let committed = bench
        .system
        .spam_model_commit(SpamModelCommitParams {
            tenant: "auth_organization:alpha".to_string(),
            node: "n1".to_string(),
            generation,
            version: lease.version.expect("version"),
            object: None,
            kind: None,
            cleared: Vec::new(),
            release: true,
        })
        .await
        .expect("version gardée");
    assert!(committed.retired.is_empty());

    // Échantillons : aucun à réserver ; un échantillon effacé est rendu manquant
    let batch = bench
        .system
        .spam_sample_claim(SpamSampleClaimParams {
            node: "n1".to_string(),
            generation: 1,
            limit: None,
            lease_seconds: None,
        })
        .await
        .expect("réservation");
    assert!(batch.samples.is_empty() && batch.until.is_none());
    let recorded = bench
        .system
        .spam_sample_record(SpamSampleRecordParams {
            node: "n1".to_string(),
            generation: 1,
            items: vec![SpamSampleRecordItem {
                sample: "mail_spam_sample:absent".to_string(),
                features: None,
                reputation: None,
            }],
        })
        .await
        .expect("inscription");
    assert_eq!(recorded.recorded, 0);
    assert_eq!(recorded.missing.len(), 1);

    // État et remise à zéro par la session système
    let status = bench
        .system
        .spam_model_status(SpamModelRefParams {
            tenant: Some("auth_organization:alpha".to_string()),
        })
        .await
        .expect("état");
    assert!(!status.active);
    let reset = bench
        .system
        .spam_model_reset(SpamModelRefParams {
            tenant: Some("auth_organization:alpha".to_string()),
        })
        .await
        .expect("remise à zéro");
    assert!(reset.reset);

    // Le titulaire n'a pas l'état du modèle
    assert_eq!(
        code(
            jean.store
                .spam_model_status(SpamModelRefParams::default())
                .await
                .map_err(lyxal_mail::MailError::from)
        ),
        "MAIL_PERMISSION_DENIED"
    );
}
