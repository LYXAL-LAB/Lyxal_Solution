//! Parcours de bout en bout : événement `auth.*` → déclenchement → worker → serveur SMTP de test.

use base64::Engine;
use lyxal_auth::models::OrganizationCreateParams;
use lyxal_auth::{AuthStore, InvitationRequest, InvitationService};
use lyxal_crypto::{CryptoEngine, SecretBytes, StaticKeyResolver};
use lyxal_notification::consumer::AuthMessagePayload;
use lyxal_notification::models::FailureClass;
use lyxal_notification::secret::event_context;
use lyxal_notification::{
    AuthMessageHandler, InvitationCreated, JobOutcome, NotificationEmailWorker, NotificationStore,
    SecretCodec, SendWorkerSettings, VerificationRequested,
};
use lyxal_runtime::worker::CancellationToken;
use lyxal_surreal::{SurrealValue, ToSql};
use std::sync::Arc;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use crate::smtp_server::TestSmtpServer;
use crate::support::{crypto, dispatcher, installed_client, smtp_relay, vault};

#[derive(Debug, PartialEq, SurrealValue)]
struct Suppressed {
    address: String,
    reason: String,
    source: Option<String>,
}

#[derive(Debug, SurrealValue)]
struct Published {
    event_id: String,
    payload: serde_json::Value,
}

/// Worker d'envoi sur le relais SMTP de test, intégration principale de l'installation (son
/// secret dans le coffre-fort).
pub(crate) async fn worker(
    client: &Surreal<Any>,
    engine: &Arc<CryptoEngine<StaticKeyResolver>>,
    server: &TestSmtpServer,
) -> NotificationEmailWorker<StaticKeyResolver> {
    let vault = vault(client);
    smtp_relay(client, &vault, server.port).await;
    NotificationEmailWorker::new(
        NotificationStore::new(client.clone()),
        SecretCodec::new(engine.clone()),
        dispatcher(&vault, None),
        SendWorkerSettings::default(),
    )
    .expect("worker")
}

/// Corps décodé d'un message MIME simple (parties en quoted-printable ou Base64).
pub(crate) fn decoded(data: &str) -> String {
    let mut out = String::new();
    for part in data.split("\n--") {
        let Some((headers, body)) = part.split_once("\n\n") else {
            out.push_str(part);
            continue;
        };
        let lower = headers.to_ascii_lowercase();
        if lower.contains("content-transfer-encoding: base64") {
            let compact: String = body
                .split_whitespace()
                .take_while(|l| !l.starts_with("--"))
                .collect();
            if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(compact) {
                out.push_str(&String::from_utf8_lossy(&bytes));
            }
        } else if lower.contains("content-transfer-encoding: quoted-printable") {
            let joined = body.replace("=\n", "");
            let mut bytes = Vec::new();
            let raw = joined.as_bytes();
            let mut i = 0;
            while i < raw.len() {
                if raw[i] == b'=' && i + 2 < raw.len() {
                    if let Ok(byte) = u8::from_str_radix(&joined[i + 1..i + 3], 16) {
                        bytes.push(byte);
                        i += 3;
                        continue;
                    }
                }
                bytes.push(raw[i]);
                i += 1;
            }
            out.push_str(&String::from_utf8_lossy(&bytes));
        } else {
            out.push_str(body);
        }
        out.push('\n');
    }
    out
}

async fn dump(client: &Surreal<Any>) -> String {
    let mut response = client
        .query("RETURN [(SELECT * FROM notification_run), (SELECT * FROM notification_job), (SELECT * FROM notification_message), (SELECT * FROM notification_delivery_log), (SELECT * FROM event_outbox)]")
        .await
        .expect("lecture");
    let all: Vec<serde_json::Value> = response.take(0).expect("valeur");
    serde_json::Value::Array(all).to_string()
}

#[tokio::test]
async fn invitation_from_auth_is_delivered_once_and_leaves_no_secret() {
    let client = installed_client().await;
    let engine = crypto();
    let auth = AuthStore::new(client.clone());
    let organization = auth
        .organization_create(OrganizationCreateParams {
            locale: None,
            branding: None,
            custom_data: None,
            slug: "alpha".into(),
            name: "Alpha BTP".into(),
            description: None,
            mfa_required: None,
            owner: None,
        })
        .await
        .expect("organisation");
    InvitationService::new(
        auth,
        engine.clone(),
        "https://lyxal.test/invitations/accept",
    )
    .expect("service")
    .invite(InvitationRequest {
        organization: organization.id.to_sql(),
        email: "claire@exemple.fr".into(),
        roles: vec![],
        expires_at: None,
    })
    .await
    .expect("invitation");

    // Événement tel que publié par lyxal_auth (charge utile JSON, comme la livre lyxal_event)
    let mut response = client
        .query("SELECT <string> event_id AS event_id, payload FROM ONLY event_outbox WHERE event_type = 'auth.invitation.created' LIMIT 1")
        .await
        .expect("outbox");
    let published: Option<Published> = response.take(0).expect("événement");
    let published = published.expect("événement publié");
    let event: InvitationCreated =
        serde_json::from_value(published.payload.clone()).expect("contrat auth.invitation.created");
    assert_eq!(event.organization_name, "Alpha BTP");

    let handler = AuthMessageHandler::new(
        NotificationStore::new(client.clone()),
        SecretCodec::new(engine.clone()),
    );
    handler
        .deliver(&event, &published.event_id)
        .await
        .expect("déclenchement");
    // Livraison au moins une fois : le rejeu ne crée rien de plus
    handler
        .deliver(&event, &published.event_id)
        .await
        .expect("rejeu");
    let mut response = client
        .query("SELECT VALUE secret FROM notification_run")
        .await
        .expect("déclenchements");
    let secrets: Vec<Option<String>> = response.take(0).expect("secrets");
    assert_eq!(secrets.len(), 1, "un seul déclenchement");
    let queued = secrets[0].clone().expect("secret en file");
    assert!(queued.starts_with("enc:v2:"));
    // Personne invitée sans compte : abonné email:<adresse> de l'organisation, sans identité
    let mut response = client
        .query("SELECT VALUE [subscriber_id, tenant, identity] FROM notification_subscriber")
        .await
        .expect("abonnés");
    let subscribers: Vec<(
        String,
        lyxal_surreal::RecordId,
        Option<lyxal_surreal::RecordId>,
    )> = response.take(0).expect("abonnés");
    assert_eq!(
        subscribers,
        vec![(
            "email:claire@exemple.fr".to_string(),
            organization.id.clone(),
            None
        )]
    );
    assert_ne!(
        Some(queued.as_str()),
        published.payload["secret"].as_str(),
        "secret rescellé pour la file"
    );

    let server = TestSmtpServer::start().await;
    let outcomes = worker(&client, &engine, &server)
        .await
        .run_once(&CancellationToken::new())
        .await
        .expect("envoi");
    assert_eq!(outcomes, vec![JobOutcome::Sent]);

    let received = server.received();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].rcpt, "claire@exemple.fr");
    let body = decoded(&received[0].data);
    let start = body
        .find("https://lyxal.test/invitations/accept#token=")
        .expect("lien d'acceptation");
    let link: String = body[start..]
        .chars()
        .take_while(|c| !c.is_whitespace() && *c != '"' && *c != '<')
        .collect();
    let token = link.rsplit('=').next().expect("jeton").to_string();
    assert_eq!(token.len(), 43, "jeton complet");
    assert!(body.contains("Alpha BTP"));

    // Aucune trace du jeton ni du lien en clair dans la base ; secret effacé après l'envoi
    let stored = dump(&client).await;
    assert!(!stored.contains(&token), "jeton absent de la base");
    let mut response = client
        .query("SELECT VALUE status FROM ONLY notification_run LIMIT 1; SELECT VALUE secret FROM ONLY notification_run LIMIT 1")
        .await
        .expect("déclenchement");
    let status: Option<String> = response.take(0).expect("état");
    let secret: Option<String> = response.take(1).expect("secret");
    assert_eq!((status.as_deref(), secret), (Some("completed"), None));
    // Parcours sensible : aucun objet conservé
    let mut response = client
        .query("SELECT VALUE subject FROM ONLY notification_message LIMIT 1")
        .await
        .expect("message");
    let subject: Option<String> = response.take(0).expect("objet");
    assert_eq!(subject, None);
}

fn verification(
    engine: &CryptoEngine<StaticKeyResolver>,
    email: &str,
    event_id: &str,
    signed_for: &str,
) -> VerificationRequested {
    let context = event_context(
        None,
        "lyxal_auth",
        "auth.verification.requested",
        signed_for,
    )
    .expect("contexte");
    let secret = engine
        .seal(
            &SecretBytes::new(
                br#"{"action_url":"https://lyxal.test/verify?t=abc","code":"482913"}"#.to_vec(),
            )
            .expect("secret"),
            &context,
        )
        .expect("scellement")
        .encode();
    let _ = event_id;
    VerificationRequested {
        message: AuthMessagePayload {
            tenant: None,
            identity_id: Some("auth_identity:x".to_string()),
            recipient_email: email.to_string(),
            recipient_locale: Some("en".to_string()),
            recipient_name: None,
            expires_at: "2099-01-01T00:00:00Z".to_string(),
            secret,
        },
    }
}

#[tokio::test]
async fn envelope_sealed_for_another_event_is_refused() {
    let client = installed_client().await;
    let engine = crypto();
    let handler = AuthMessageHandler::new(
        NotificationStore::new(client.clone()),
        SecretCodec::new(engine.clone()),
    );
    let event_id = uuid::Uuid::now_v7().to_string();
    let other = uuid::Uuid::now_v7().to_string();
    let event = verification(&engine, "a@exemple.fr", &event_id, &other);
    let error = handler
        .deliver(&event, &event_id)
        .await
        .expect_err("enveloppe d'un autre événement");
    assert_eq!(error.code(), "NOTIFICATION_SECRET_UNAVAILABLE");
    assert!(!error.is_retryable(), "lettre morte");
    let mut response = client
        .query("RETURN array::len(SELECT * FROM notification_run)")
        .await
        .expect("lecture");
    let runs: Option<i64> = response.take(0).expect("nombre");
    assert_eq!(runs, Some(0));
}

#[tokio::test]
async fn transient_failure_is_retried_and_rejected_recipient_is_suppressed() {
    let client = installed_client().await;
    let engine = crypto();
    let handler = AuthMessageHandler::new(
        NotificationStore::new(client.clone()),
        SecretCodec::new(engine.clone()),
    );
    for email in ["lent@exemple.fr", "absent@exemple.fr"] {
        let event_id = uuid::Uuid::now_v7().to_string();
        handler
            .deliver(
                &verification(&engine, email, &event_id, &event_id),
                &event_id,
            )
            .await
            .expect("déclenchement");
    }
    let server = TestSmtpServer::start().await;
    server.script("lent@exemple.fr", vec!["451 4.3.0 réessayez plus tard"]);
    server.script("absent@exemple.fr", vec!["550 5.1.1 utilisateur inconnu"]);
    let worker = worker(&client, &engine, &server).await;

    let mut outcomes = worker
        .run_once(&CancellationToken::new())
        .await
        .expect("premier tour");
    outcomes.sort_by_key(|o| format!("{o:?}"));
    assert_eq!(
        outcomes,
        vec![
            JobOutcome::Failed(FailureClass::RecipientRejected),
            JobOutcome::Failed(FailureClass::Transient)
        ]
    );
    assert!(server.received().is_empty());

    // Nouvelle tentative avancée à maintenant : envoyée
    client
        .query("UPDATE notification_job SET next_retry_at = time::now() WHERE status = 'queued'")
        .await
        .expect("avance");
    assert_eq!(
        worker
            .run_once(&CancellationToken::new())
            .await
            .expect("second tour"),
        vec![JobOutcome::Sent]
    );
    let received = server.received();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].rcpt, "lent@exemple.fr");
    assert!(
        decoded(&received[0].data).contains("482913"),
        "code de vérification envoyé"
    );

    let mut response = client
        .query("SELECT address, reason, source FROM notification_suppression")
        .await
        .expect("suppressions");
    let suppressed: Vec<Suppressed> = response.take(0).expect("liste");
    assert_eq!(
        suppressed,
        vec![Suppressed {
            address: "absent@exemple.fr".into(),
            reason: "hard_bounce".into(),
            source: Some("550".into())
        }]
    );
}

#[tokio::test]
async fn shutdown_releases_reserved_jobs_without_sending() {
    let client = installed_client().await;
    let engine = crypto();
    let handler = AuthMessageHandler::new(
        NotificationStore::new(client.clone()),
        SecretCodec::new(engine.clone()),
    );
    let event_id = uuid::Uuid::now_v7().to_string();
    handler
        .deliver(
            &verification(&engine, "arret@exemple.fr", &event_id, &event_id),
            &event_id,
        )
        .await
        .expect("déclenchement");
    let server = TestSmtpServer::start().await;
    let worker = worker(&client, &engine, &server).await;

    let cancelled = CancellationToken::new();
    cancelled.cancel();
    assert_eq!(
        worker.run_once(&cancelled).await.expect("tour annulé"),
        vec![JobOutcome::Released]
    );
    assert!(
        server.received().is_empty(),
        "aucun envoi après l'annulation"
    );
    let mut response = client
        .query("SELECT VALUE attempts FROM ONLY notification_job LIMIT 1")
        .await
        .expect("étape");
    let attempts: Option<i64> = response.take(0).expect("tentatives");
    assert_eq!(attempts, Some(0), "aucune tentative comptée");

    assert_eq!(
        worker
            .run_once(&CancellationToken::new())
            .await
            .expect("reprise"),
        vec![JobOutcome::Sent]
    );
}

/// Alerte de sécurité de bout en bout : événement publié par `lyxal_auth` (contrat de la charge
/// utile), déclenchement idempotent, e-mail envoyé ; aucune alerte pour le premier mot de passe.
#[tokio::test]
async fn security_alert_from_auth_is_delivered_once() {
    use lyxal_notification::{MfaEnrolled, PasswordChanged, SecurityAlertHandler};

    let client = installed_client().await;
    let engine = crypto();
    client
        .query("CREATE auth_identity:alerte CONTENT { schema: auth_identity_schema:default_v1, traits: { email: 'alerte@exemple.fr', name: { first: 'Inès' } } }; RETURN fn::auth_mfa_publish({ event_type: 'auth.mfa.enrolled', identity: auth_identity:alerte, data: { method: 'passkey', label: 'Téléphone' } });")
        .await
        .expect("événement publié")
        .check()
        .expect("publication");
    let mut response = client
        .query("SELECT <string> event_id AS event_id, payload FROM ONLY event_outbox WHERE event_type = 'auth.mfa.enrolled' LIMIT 1")
        .await
        .expect("événement");
    let published: Option<Published> = response.take(0).expect("lecture");
    let published = published.expect("événement présent");
    let event: MfaEnrolled =
        serde_json::from_value(published.payload).expect("contrat de la charge utile");
    let handler = SecurityAlertHandler::new(NotificationStore::new(client.clone()));
    handler
        .deliver(&event, &published.event_id)
        .await
        .expect("déclenchement");
    // Livraison au moins une fois : un second passage ne crée rien
    handler
        .deliver(&event, &published.event_id)
        .await
        .expect("rejeu");
    // Premier mot de passe (création du compte) : aucune alerte
    let first: PasswordChanged = serde_json::from_value(serde_json::json!({
        "identity_id": "auth_identity:alerte", "recipient_email": "alerte@exemple.fr", "first": true
    }))
    .expect("événement");
    handler
        .deliver(&first, &uuid::Uuid::now_v7().to_string())
        .await
        .expect("ignoré");

    let server = TestSmtpServer::start().await;
    let worker = worker(&client, &engine, &server).await;
    assert_eq!(
        worker
            .run_once(&CancellationToken::new())
            .await
            .expect("envoi"),
        vec![JobOutcome::Sent]
    );
    let received = server.received();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].rcpt, "alerte@exemple.fr");
    let body = decoded(&received[0].data);
    assert!(body.contains("Inès"), "{body}");
    assert!(body.contains("passkey « Téléphone »"), "{body}");
    // Personne qui a un compte : abonné auth:<clé> de l'installation, lié à son compte ; parcours
    // critique : aucun lien de désabonnement
    let mut response = client
        .query("SELECT VALUE [subscriber_id, scope_key, <string> identity] FROM notification_subscriber")
        .await
        .expect("abonnés");
    let subscribers: Vec<(String, String, String)> = response.take(0).expect("abonnés");
    assert_eq!(
        subscribers,
        vec![(
            "auth:alerte".to_string(),
            "installation".to_string(),
            "auth_identity:alerte".to_string()
        )]
    );
    assert!(!received[0].data.contains("List-Unsubscribe"));
}

/// Alertes des mots de passe d'application publiées par `lyxal_auth` : création et révocation
/// par un administrateur envoyées au titulaire ; aucune pour une révocation par le titulaire.
#[tokio::test]
async fn app_password_alerts_reach_the_holder_except_his_own_revocation() {
    use lyxal_notification::{AppPasswordCreated, AppPasswordRevoked, SecurityAlertHandler};

    let client = installed_client().await;
    let engine = crypto();
    client
        .query(
            "CREATE auth_organization:alpha CONTENT { slug: 'alpha', name: 'Alpha' };
             CREATE auth_identity:titulaire CONTENT { schema: auth_identity_schema:default_v1, traits: { email: 'titulaire@exemple.fr', name: { first: 'Inès' } } };
             CREATE auth_app_password:telephone CONTENT { identity: auth_identity:titulaire, organization: auth_organization:alpha, name: 'Téléphone', password_hash: string::repeat('a', 64), permissions: ['mail.mailbox.access'], protocols: ['imap'] };
             CREATE auth_app_password:portable CONTENT { identity: auth_identity:titulaire, organization: auth_organization:alpha, name: 'Portable', password_hash: string::repeat('b', 64), permissions: ['mail.mailbox.access'], protocols: ['imap'] };
             UPDATE auth_app_password:telephone SET revoked_at = time::now(), revoked_reason = 'admin';
             UPDATE auth_app_password:portable SET revoked_at = time::now(), revoked_reason = 'owner', revoked_by = auth_identity:titulaire;",
        )
        .await
        .expect("événements publiés")
        .check()
        .expect("publication");
    let mut response = client
        .query("SELECT <string> event_id AS event_id, payload FROM event_outbox WHERE event_type = 'auth.app_password.created' ORDER BY payload.name; SELECT <string> event_id AS event_id, payload FROM event_outbox WHERE event_type = 'auth.app_password.revoked' ORDER BY payload.name")
        .await
        .expect("événements");
    let created: Vec<Published> = response.take(0).expect("créations");
    let revoked: Vec<Published> = response.take(1).expect("révocations");
    assert_eq!((created.len(), revoked.len()), (2, 2));
    let handler = SecurityAlertHandler::new(NotificationStore::new(client.clone()));
    // Création du téléphone (une alerte) ; création du portable ignorée ici pour compter juste
    let event: AppPasswordCreated =
        serde_json::from_value(created[1].payload.clone()).expect("contrat de la création");
    assert_eq!(event.alert.name.as_deref(), Some("Téléphone"));
    handler
        .deliver(&event, &created[1].event_id)
        .await
        .expect("alerte de création");
    // Révocation par le titulaire (portable) : aucune alerte ; par un administrateur : alerte
    for published in &revoked {
        let event: AppPasswordRevoked =
            serde_json::from_value(published.payload.clone()).expect("contrat de la révocation");
        handler
            .deliver(&event, &published.event_id)
            .await
            .expect("alerte de révocation");
    }

    let server = TestSmtpServer::start().await;
    let worker = worker(&client, &engine, &server).await;
    let mut sent = Vec::new();
    loop {
        let outcomes = worker
            .run_once(&CancellationToken::new())
            .await
            .expect("envoi");
        if outcomes.is_empty() {
            break;
        }
        sent.extend(outcomes);
    }
    assert_eq!(sent, vec![JobOutcome::Sent, JobOutcome::Sent]);
    let bodies: Vec<String> = server
        .received()
        .iter()
        .map(|message| decoded(&message.data))
        .collect();
    assert_eq!(bodies.len(), 2);
    assert!(
        bodies
            .iter()
            .any(|b| b.contains("mot de passe d'application a été créé")
                && b.contains("« Téléphone »")),
        "{bodies:?}"
    );
    assert!(
        bodies
            .iter()
            .any(|b| b.contains("« Téléphone » de votre compte a été révoqué")),
        "{bodies:?}"
    );
    assert!(!bodies.iter().any(|b| b.contains("Portable")), "{bodies:?}");
}
