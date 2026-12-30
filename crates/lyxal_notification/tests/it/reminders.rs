//! Rappels d'agenda : événement `calendar.alarm.due` → parcours `calendar_reminder` → fil,
//! e-mail (au choix) et push.

use crate::{flow, smtp_server::TestSmtpServer, support::*};
use lyxal_crypto::{CryptoEngine, SecretBytes, StaticKeyResolver};
use lyxal_notification::{
    secret::event_context, CalendarAlarmDue, CalendarReminderHandler, NotificationChannelWorker,
    NotificationStore, SecretCodec, SendWorkerSettings,
};
use lyxal_runtime::worker::CancellationToken;
use serde_json::{json, Value};
use surrealdb::{engine::any::Any, Surreal};

const EVENT_ID: &str = "0198c2f0-0000-7000-8000-000000000001";

async fn rows(client: &Surreal<Any>, query: &str) -> Vec<Value> {
    let response = client.query(query).await.expect("requête");
    let mut response = response.check().expect("requête acceptée");
    response.take(0).expect("lignes")
}

fn due(engine: &CryptoEngine<StaticKeyResolver>, change: Value) -> CalendarAlarmDue {
    let context = event_context(
        Some("alpha"),
        "lyxal_calendar",
        "calendar.alarm.due",
        EVENT_ID,
    );
    let text = json!({ "title": "Coulage dalle & murs", "place": "Lyon" }).to_string();
    let secret = SecretBytes::new(text.into_bytes()).expect("secret");
    let secret = engine.seal(&secret, &context.expect("contexte"));
    let mut event = json!({
        "alarm_id": "a1b2", "identity": "auth_identity:jean", "tenant": "alpha",
        "calendar_id": "calendar_collection:c", "object_id": "calendar_object:o",
        "occurrence": null, "trigger_at": "2027-07-10T06:45:00Z", "starts_at": "2099-07-10T07:00:00Z",
        "all_day": false, "timezone": "Europe/Paris", "expires_at": "2099-07-10T08:00:00Z",
        "secret": secret.expect("scellement").encode(),
    });
    for (name, value) in change.as_object().expect("objet") {
        event[name] = value.clone();
    }
    serde_json::from_value(event).expect("contrat calendar.alarm.due")
}

async fn prepared(traits: &str) -> Surreal<Any> {
    let client = installed_client().await;
    rows(
        &client,
        &format!(
            "CREATE auth_organization:alpha CONTENT {{ slug: 'alpha', name: 'Alpha' }};
             CREATE auth_identity:jean CONTENT {{ schema: auth_identity_schema:default_v1, traits: {{ email: 'jean@lyxal.test', {traits} }} }};
             DELETE auth_address WHERE identity = auth_identity:jean;
             CREATE auth_address CONTENT {{ identity: auth_identity:jean, channel: 'email', value: 'jean@lyxal.test', usage: 'verification', verified_at: time::now() }};
             RELATE auth_identity:jean->auth_member_of->auth_organization:alpha;"
        ),
    )
    .await;
    client
}

async fn told(client: &Surreal<Any>) -> Vec<Value> {
    let worker = NotificationChannelWorker::<StaticKeyResolver>::in_app(
        NotificationStore::new(client.clone()),
        SendWorkerSettings::default(),
    );
    let worker = worker.expect("worker du fil");
    worker
        .run_once(&CancellationToken::new())
        .await
        .expect("tour du worker");
    rows(client, "SELECT title, text, data FROM notification_inbox").await
}

#[tokio::test]
async fn a_reminder_reaches_the_feed_once_without_its_title() {
    let client = prepared("locale: 'fr'").await;
    let engine = crypto();
    let handler = CalendarReminderHandler::new(
        NotificationStore::new(client.clone()),
        SecretCodec::new(engine.clone()),
    );
    let event = due(&engine, json!({}));
    handler.deliver(&event, EVENT_ID).await.expect("rappel");
    handler.deliver(&event, EVENT_ID).await.expect("rejeu");
    let items = told(&client).await;
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0]["title"], "Rappel de votre agenda");
    // Dans le fuseau de l'événement, faute de celui de la personne
    let text = items[0]["text"].as_str().expect("texte");
    assert_eq!(text, "Votre agenda : 10 juillet 2099 à 09:00.");
    assert_eq!(items[0]["data"]["object"], "calendar_object:o");
    // Ni e-mail, éteint par défaut, ni titre en clair nulle part
    let jobs = rows(
        &client,
        "SELECT VALUE type FROM notification_job WHERE status != 'skipped'",
    )
    .await;
    assert_eq!(jobs, [json!("in_app")]);
    let all = rows(&client, "RETURN [(SELECT * FROM notification_run), (SELECT * FROM notification_job), (SELECT * FROM notification_inbox), (SELECT * FROM notification_message), (SELECT * FROM event_outbox)]").await;
    assert!(!Value::Array(all).to_string().contains("dalle"));
    let debug = format!("{event:?}");
    assert!(!debug.contains("enc:v2") && !debug.contains("jean"));
}

#[tokio::test]
async fn an_email_when_chosen_has_the_title_and_the_time_of_the_person() {
    let client = prepared("locale: 'en', timezone: 'Europe/London'").await;
    let engine = crypto();
    let store = NotificationStore::new(client.clone());
    let handler = CalendarReminderHandler::new(store, SecretCodec::new(engine.clone()));
    // Un premier rappel crée l'abonné, qui choisit l'e-mail
    let first = due(&engine, json!({ "alarm_id": "premier" }));
    handler.deliver(&first, EVENT_ID).await.expect("rappel");
    told(&client).await;
    let chosen = rows(&client, "RETURN [fn::notification_preference_set({ tenant: 'auth_organization:alpha', level: 'subscriber_workflow', subscriber_id: 'auth:jean', workflow: 'notification_workflow:calendar_reminder', channels: { email: true } })]").await;
    assert_eq!(chosen[0]["ok"], true, "{chosen:?}");
    let event = due(&engine, json!({}));
    handler.deliver(&event, EVENT_ID).await.expect("rappel");
    told(&client).await;
    let server = TestSmtpServer::start().await;
    let worker = flow::worker(&client, &engine, &server).await;
    worker
        .run_once(&CancellationToken::new())
        .await
        .expect("envoi");
    let received = server.received();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].rcpt, "jean@lyxal.test");
    let body = flow::decoded(&received[0].data);
    assert!(
        body.contains("Coulage dalle & murs") && body.contains("Place: Lyon"),
        "{body}"
    );
    assert!(
        body.contains("at 08:00") || body.contains("at 8:00"),
        "{body}"
    );
    // L'objet conservé est neutre, le secret effacé
    let kept = rows(
        &client,
        "SELECT VALUE subject FROM notification_message WHERE subject IS NOT NONE",
    )
    .await;
    assert!(!Value::Array(kept).to_string().contains("dalle"));
    let secrets = rows(&client, "SELECT VALUE id FROM notification_run WHERE secret IS NOT NONE AND idempotency_key CONTAINS 'a1b2'").await;
    assert!(secrets.is_empty());
}

#[tokio::test]
async fn late_foreign_and_all_day_reminders() {
    let client = prepared("locale: 'fr', timezone: 'America/New_York'").await;
    let engine = crypto();
    let handler = CalendarReminderHandler::new(
        NotificationStore::new(client.clone()),
        SecretCodec::new(engine.clone()),
    );
    for change in [
        json!({ "expires_at": "2020-01-01T00:00:00Z" }),
        json!({ "identity": "auth_identity:partie" }),
    ] {
        handler
            .deliver(&due(&engine, change), EVENT_ID)
            .await
            .expect("ignoré");
    }
    assert!(told(&client).await.is_empty());
    // Secret d'un autre événement : lettre morte
    let other = "0198c2f0-0000-7000-8000-000000000002";
    let refused = handler.deliver(&due(&engine, json!({})), other).await;
    assert!(!refused.expect_err("autre événement").is_retryable());

    // Le 11 juillet à Paris est encore le 10 à New York : une journée ne change pas de date
    let day = json!({ "all_day": true, "starts_at": "2099-07-10T22:00:00Z" });
    handler
        .deliver(&due(&engine, day), EVENT_ID)
        .await
        .expect("rappel");
    let items = told(&client).await;
    let text = items[0]["text"].as_str().expect("texte");
    assert!(
        text.contains("11 juillet 2099") && !text.contains("00:00"),
        "{text}"
    );
}
