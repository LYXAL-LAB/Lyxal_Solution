//! Appels typés de `ConnectStore` : chaque contrat (`XxxParams`, résultat) traverse la frontière
//! Rust ↔ SurrealDB sans perte, sur le parcours complet d'une connexion.

use lyxal_connect::models::{
    AppCreateParams, AppListParams, AppRefParams, AppResolveParams, AppUpdateParams,
    AuditListParams, AuditVerifyParams, ConnectionActivateParams, ConnectionCreateParams,
    ConnectionListParams, ConnectionRefParams, ConnectionState, ConnectionTestParams,
    ConnectionUpdateParams, DefinitionGetParams, DefinitionListParams, DefinitionToggleParams,
    HostList, InboxAckParams, InboxGetParams, InboxListParams, InboxRecordParams, InboxState,
    OauthBeginParams, OauthCompleteParams, OauthConsumeParams, OauthFailParams, OperationGetParams,
    OperationPrepareParams, PurgeParams, RefreshClaimParams, RefreshCompleteParams,
    RefreshDueParams, RefreshExtendParams, RefreshFailParams, RenewDueParams, RenewedParams,
    SettingsGetParams, SettingsSetParams, Subscriber, UsableListParams, UsageTouchParams,
    Visibility, WebhookCreateParams, WebhookListParams, WebhookRefParams, WebhookResolveParams,
    WebhookState,
};
use lyxal_connect::{ConnectStore, DefinitionInstaller, TEST_ECHO};
use lyxal_crypto::sha256_hex;
use lyxal_secrets::models::SealedVersion;
use lyxal_surreal::{ToSql, Value};

use crate::support::{bench, person, run, value};

fn text(id: &lyxal_surreal::RecordId) -> String {
    id.to_sql()
}

fn json_value(value: serde_json::Value) -> Value {
    lyxal_surreal::SurrealValue::into_value(value)
}

#[tokio::test]
async fn typed_contracts_round_trip() {
    let bench = bench().await;
    let store = &bench.store;
    DefinitionInstaller::new(bench.client.clone())
        .install_release("test_echo", TEST_ECHO.source)
        .await
        .expect("installation");
    run(
        &bench.client,
        "CREATE auth_organization:alpha CONTENT { slug: 'alpha', name: 'Alpha' };",
    )
    .await;

    // Réglages
    let settings = store
        .settings_set(SettingsSetParams {
            http_allowed_hosts: Some(HostList {
                exact: vec!["api.exemple.fr".into()],
                suffixes: vec![],
            }),
            inbox_retention_days: Some(5),
            ..Default::default()
        })
        .await
        .expect("réglages");
    assert_eq!(settings.effective.inbox_retention_days, 5);
    assert_eq!(
        settings.effective.http_allowed_hosts.exact,
        vec!["api.exemple.fr"]
    );
    let read = store
        .settings_get(SettingsGetParams::default())
        .await
        .expect("lecture");
    assert_eq!(read.effective.connection_creation, "members");

    // Catalogue
    let list = store
        .definition_list(DefinitionListParams {
            tenant: Some("auth_organization:alpha".into()),
            ..Default::default()
        })
        .await
        .expect("catalogue");
    assert_eq!(list.total, 1);
    assert_eq!(list.items[0].operations.len(), 3);
    assert_eq!(list.items[0].enabled, Some(true));
    let definition = store
        .definition_get(DefinitionGetParams {
            connector: "test_echo".into(),
            ..Default::default()
        })
        .await
        .expect("définition");
    assert_eq!(
        definition.fingerprint,
        sha256_hex(TEST_ECHO.source.as_bytes())
    );
    let operation = store
        .definition_operation_get(OperationGetParams {
            operation: "test_echo@0/ping".into(),
            ..Default::default()
        })
        .await
        .expect("opération");
    assert_eq!(operation.version, "0.1.0");
    let toggled = store
        .definition_disable(DefinitionToggleParams {
            tenant: Some("auth_organization:alpha".into()),
            connector: "test_echo".into(),
            language: None,
        })
        .await
        .expect("désactivation");
    assert!(!toggled.enabled);
    assert!(
        store
            .definition_enable(DefinitionToggleParams {
                tenant: Some("auth_organization:alpha".into()),
                connector: "test_echo".into(),
                language: None,
            })
            .await
            .expect("réactivation")
            .enabled
    );

    // Applications
    let app = store
        .app_create(AppCreateParams {
            connector: "test_echo".into(),
            label: "Lyxal".into(),
            client_id: "lyxal-echo".into(),
            ..Default::default()
        })
        .await
        .expect("application");
    let app_ref = AppRefParams {
        app: text(&app.id),
        language: None,
    };
    assert_eq!(
        store
            .app_get(app_ref.clone())
            .await
            .expect("lecture")
            .client_id,
        "lyxal-echo"
    );
    assert_eq!(
        store
            .app_list(AppListParams::default())
            .await
            .expect("liste")
            .total,
        1
    );
    let updated = store
        .app_update(AppUpdateParams {
            app: text(&app.id),
            label: Some("Lyxal 2".into()),
            ..Default::default()
        })
        .await
        .expect("modification");
    assert_eq!(updated.label, "Lyxal 2");
    let resolved = store
        .app_resolve(AppResolveParams {
            tenant: "auth_organization:alpha".into(),
            connector: "test_echo".into(),
            language: None,
        })
        .await
        .expect("résolution");
    assert_eq!(resolved.scope, "installation");

    // Connexion par jeton
    let connection = store
        .connection_create(ConnectionCreateParams {
            tenant: "auth_organization:alpha".into(),
            connector: "test_echo".into(),
            auth_mode: "bearer".into(),
            label: "Écho".into(),
            visibility: Some(Visibility::Organization),
            ..Default::default()
        })
        .await
        .expect("connexion");
    assert_eq!(connection.state, ConnectionState::Pending);
    let id = text(&connection.id);
    let tested = store
        .connection_test_record(ConnectionTestParams {
            connection: id.clone(),
            ok: true,
            ..Default::default()
        })
        .await
        .expect("essai");
    assert_eq!(tested.last_test_ok, Some(true));
    let active = store
        .connection_activate(ConnectionActivateParams {
            connection: id.clone(),
            account_id: Some("acct-1".into()),
            ..Default::default()
        })
        .await
        .expect("activation");
    assert_eq!(active.state, ConnectionState::Active);
    assert_eq!(
        store
            .connection_get(ConnectionRefParams {
                connection: id.clone(),
                language: None
            })
            .await
            .expect("lecture")
            .account_id
            .as_deref(),
        Some("acct-1")
    );
    assert_eq!(
        store
            .connection_list(ConnectionListParams {
                tenant: "auth_organization:alpha".into(),
                state: Some(ConnectionState::Active),
                ..Default::default()
            })
            .await
            .expect("liste")
            .total,
        1
    );
    let relabeled = store
        .connection_update(ConnectionUpdateParams {
            connection: id.clone(),
            label: Some("Écho 2".into()),
            ..Default::default()
        })
        .await
        .expect("modification");
    assert_eq!(relabeled.label, "Écho 2");

    // Utilisation au nom d'un acteur
    let actor = person(&bench.client, "acteur", &["connect.connection.use"]).await;
    drop(actor);
    run(
        &bench.client,
        "CREATE auth_role:utilisateur CONTENT { scope_key: 'installation', key: 'utilisateur', name: 'Utilisateur', scope: 'organization', system: false };
         RELATE auth_role:utilisateur->auth_role_grants->auth_permission:⟨connect.connection.use⟩;
         RELATE (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:acteur LIMIT 1)->auth_has_role->auth_role:utilisateur;",
    )
    .await;
    let usable = store
        .connection_usable_list(UsableListParams {
            tenant: "auth_organization:alpha".into(),
            actor: Some("auth_identity:acteur".into()),
            ..Default::default()
        })
        .await
        .expect("utilisables");
    assert_eq!(usable.items.len(), 1);
    let prepared = store
        .operation_prepare(OperationPrepareParams {
            tenant: "auth_organization:alpha".into(),
            connection: id.clone(),
            operation: Some("test_echo@0/message_send".into()),
            input: Some(json_value(
                serde_json::json!({ "channel": "general", "text": "Bonjour" }),
            )),
            actor: Some("auth_identity:acteur".into()),
            ..Default::default()
        })
        .await
        .expect("préparation");
    assert_eq!(
        prepared.request_function,
        "connect_op_test_echo_v0_message_send_request"
    );
    assert_eq!(prepared.hosts.exact, vec!["echo.lyxal.test"]);
    assert_eq!(prepared.account.id.as_deref(), Some("acct-1"));
    assert!(
        store
            .usage_touch(UsageTouchParams {
                connection: id.clone(),
                language: None
            })
            .await
            .expect("usage")
            .touched
    );

    // Parcours OAuth : ouverture par la personne, retour et conclusion par la session système
    let member = ConnectStore::new(
        person(
            &bench.client,
            "membre",
            &["connect.catalog.read", "connect.connection.create"],
        )
        .await,
    );
    let begun = member
        .oauth_begin(OauthBeginParams {
            tenant: "auth_organization:alpha".into(),
            connector: "test_echo".into(),
            state_hash: sha256_hex(b"state"),
            browser_hash: sha256_hex(b"browser"),
            code_verifier: Some("v".repeat(43)),
            ..Default::default()
        })
        .await
        .expect("ouverture");
    assert_eq!(begun.authorize.client_id, "lyxal-echo");
    let consumed = store
        .oauth_consume(OauthConsumeParams {
            state_hash: sha256_hex(b"state"),
            browser_hash: Some(sha256_hex(b"browser")),
            ..Default::default()
        })
        .await
        .expect("retour");
    assert_eq!(
        consumed.code_verifier.as_deref(),
        Some("v".repeat(43).as_str())
    );
    let completed = store
        .oauth_complete(OauthCompleteParams {
            session: text(&consumed.session),
            account_id: "acct-oauth".into(),
            scopes: Some(vec!["echo:read".into()]),
            ..Default::default()
        })
        .await
        .expect("conclusion");
    assert_eq!(completed.connection.auth_mode, "oauth2_code");
    assert_eq!(completed.connection.secret_path, consumed.secret_path);
    let failed = store
        .oauth_fail(OauthFailParams {
            session: text(&consumed.session),
            code: "CONNECT_OAUTH_EXCHANGE_FAILED".into(),
            language: None,
        })
        .await
        .expect("échec");
    assert_eq!(failed.return_to, "/");

    // Renouvellement réservé
    let oauth_id = text(&completed.connection.id);
    let claim = store
        .refresh_claim(RefreshClaimParams {
            connection: oauth_id.clone(),
            node: "n1".into(),
            seconds: Some(60),
            language: None,
        })
        .await
        .expect("réservation");
    let extended = store
        .refresh_extend(RefreshExtendParams {
            connection: oauth_id.clone(),
            node: "n1".into(),
            generation: claim.generation,
            seconds: Some(120),
            language: None,
        })
        .await
        .expect("prolongée");
    assert_eq!(extended.generation, claim.generation);
    assert!(extended.until > claim.until);
    // Secret de la connexion absent du coffre-fort : rien n'est écrit, cause rendue
    let missing = store
        .refresh_complete(RefreshCompleteParams {
            connection: oauth_id.clone(),
            node: "n1".into(),
            generation: claim.generation,
            version: SealedVersion {
                secret: "secrets_secret:absent".into(),
                number: 1,
                envelope: "enc:v2:k1:V1".into(),
                key_id: "k1".into(),
                keys: None,
            },
            token_expires_at: None,
            scopes: None,
            language: None,
        })
        .await
        .expect_err("secret absent");
    assert!(missing.is_business_code("CONNECT_SECRET_UNAVAILABLE"));
    let failed = store
        .refresh_fail(RefreshFailParams {
            connection: oauth_id,
            node: "n1".into(),
            generation: claim.generation,
            code: "CONNECT_REMOTE_UNAVAILABLE".into(),
            ..Default::default()
        })
        .await
        .expect("échec");
    assert_eq!(failed.attempts, 1);
    assert!(store
        .refresh_due(RefreshDueParams::default())
        .await
        .expect("dues")
        .items
        .is_empty());

    // Webhooks et boîte d'arrivée
    let webhook = store
        .webhook_create(WebhookCreateParams {
            tenant: Some("auth_organization:alpha".into()),
            connection: Some(id.clone()),
            trigger: "event".into(),
            key_hash: sha256_hex(b"cle"),
            subscriber: Some(Subscriber {
                module: "lyxal_essai".into(),
                reference: Some("r1".into()),
            }),
            ..Default::default()
        })
        .await
        .expect("point d'arrivée");
    assert_eq!(webhook.secret, "generated");
    assert!(webhook.subscription.is_none());
    let webhook_ref = WebhookRefParams {
        webhook: text(&webhook.id),
        language: None,
    };
    let read = store
        .webhook_get(webhook_ref.clone())
        .await
        .expect("lecture");
    assert_eq!(read.trigger, "event");
    assert_eq!(read.state, WebhookState::Active);
    assert_eq!(
        read.subscriber
            .as_ref()
            .and_then(|s| s.reference.as_deref()),
        Some("r1")
    );
    assert_eq!(
        store
            .webhook_list(WebhookListParams {
                tenant: Some("auth_organization:alpha".into()),
                ..Default::default()
            })
            .await
            .expect("liste")
            .total,
        1
    );
    let resolved = store
        .webhook_resolve(WebhookResolveParams {
            key_hash: sha256_hex(b"cle"),
            language: None,
        })
        .await
        .expect("résolution");
    assert_eq!(resolved.verification, "hmac_sha256_hex");
    let recorded = store
        .inbox_record(InboxRecordParams {
            webhook: text(&webhook.id),
            provider_event_id: "evt_1".into(),
            body_hash: sha256_hex(b"{}"),
            body: json_value(serde_json::json!({ "id": "evt_1" })),
            ..Default::default()
        })
        .await
        .expect("message");
    assert!(!recorded.duplicate);
    let inbox = store
        .inbox_get(InboxGetParams {
            inbox: text(&recorded.inbox),
            language: None,
        })
        .await
        .expect("lecture");
    assert!(inbox.body.is_some());
    assert_eq!(
        store
            .inbox_list(InboxListParams {
                tenant: Some("auth_organization:alpha".into()),
                ..Default::default()
            })
            .await
            .expect("liste")
            .total,
        1
    );
    let acked = store
        .inbox_ack(InboxAckParams {
            inbox: text(&recorded.inbox),
            state: Some(InboxState::Dispatched),
            language: None,
        })
        .await
        .expect("prise en compte");
    assert_eq!(acked.state, InboxState::Dispatched);
    let due = store
        .webhook_renew_due(RenewDueParams::default())
        .await
        .expect("abonnements");
    assert_eq!(due.expired, 0);
    let renewed = store
        .webhook_renewed(RenewedParams {
            webhook: text(&webhook.id),
            expires_at: Some(value(&bench.client, "RETURN time::now() + 1h;").await),
            ..Default::default()
        })
        .await
        .expect("renouvelé");
    assert!(renewed.renewed_at.is_some());
    assert_eq!(
        store
            .webhook_delete(webhook_ref)
            .await
            .expect("retrait")
            .state,
        WebhookState::Deleted
    );

    // Révocation, suppression, application supprimée
    assert_eq!(
        store
            .connection_revoke(ConnectionRefParams {
                connection: id.clone(),
                language: None
            })
            .await
            .expect("révocation")
            .state,
        ConnectionState::Revoked
    );
    assert_eq!(
        store
            .connection_delete(ConnectionRefParams {
                connection: id,
                language: None
            })
            .await
            .expect("suppression")
            .state,
        ConnectionState::Deleted
    );
    assert_eq!(
        store
            .app_disable(app_ref.clone())
            .await
            .expect("désactivation")
            .state,
        "disabled"
    );

    // Journal et maintenance
    let journal = store
        .audit_list(AuditListParams {
            tenant: Some("auth_organization:alpha".into()),
            ..Default::default()
        })
        .await
        .expect("journal");
    assert!(journal.total >= 5);
    assert!(
        store
            .audit_verify(AuditVerifyParams {
                tenant: Some("auth_organization:alpha".into()),
                ..Default::default()
            })
            .await
            .expect("vérification")
            .valid
    );
    let purged = store
        .purge_due(PurgeParams::default())
        .await
        .expect("purge");
    assert_eq!(purged.inbox, 0);
}
