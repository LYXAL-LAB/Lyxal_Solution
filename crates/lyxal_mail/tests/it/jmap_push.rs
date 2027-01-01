// SPDX-License-Identifier: AGPL-3.0-only

//! Notifications JMAP (sous-lot 12h), sans HTTP : du changement en base au message prêt à envoyer,
//! par les vraies requêtes `LIVE`, le vrai hub et les droits de la personne.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use lyxal_jmap::push::PushTypes;
use lyxal_mail::changes::{ChangeHub, ChangeHubSettings, Feed};
use lyxal_mail::jmap::push::{Follower, Person as Connected, PushEnd, PushEvent};
use lyxal_mail::login::LoginRefusal;
use lyxal_surreal::{RecordId, SurrealPool, ToSql};
use serde_json::{json, Value};

use crate::imap::{deliver, MESSAGE};
use crate::imap_sync::{run_worker, until_live};
use crate::jmap_write::Jmap;
use crate::support::{bench, Bench, Person};

const ALL: [&str; 9] = [
    "Email",
    "EmailDelivery",
    "EmailSubmission",
    "Identity",
    "Mailbox",
    "Quota",
    "SieveScript",
    "Thread",
    "VacationResponse",
];

/// Personne connectée par un mot de passe d'application.
#[derive(Clone)]
struct Fake {
    client: SurrealPool,
    session: RecordId,
}

impl Fake {
    /// Mot de passe et session neufs de `name`.
    async fn new(bench: &Bench, person: &Person, name: &str) -> Self {
        let key = uuid::Uuid::new_v4().simple().to_string();
        let hash = key.repeat(2);
        bench
            .run(&format!(
                "CREATE auth_app_password:⟨{key}⟩ CONTENT {{ identity: auth_identity:{name}, organization: auth_organization:alpha, name: 'Tablette', password_hash: '{hash}', permissions: ['mail.mailbox.access'], protocols: ['jmap'], expires_at: time::now() + 1d }};
                 FOR $member IN (SELECT VALUE id FROM auth_member_of WHERE in = auth_identity:{name} AND array::len(->auth_has_role) = 0) {{ RELATE $member->auth_has_role->auth_role:organization_member; }};
                 CREATE auth_session:⟨{key}⟩ CONTENT {{ kind: 'app_password', app_password: auth_app_password:⟨{key}⟩, identity: auth_identity:{name}, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1h }};"
            ))
            .await;
        Self {
            client: person.client.clone().into(),
            session: RecordId::new("auth_session", key),
        }
    }
}

#[async_trait]
impl Connected for Fake {
    async fn client(&self, _renew: bool) -> Result<SurrealPool, LoginRefusal> {
        Ok(self.client.clone())
    }

    fn session(&self) -> RecordId {
        self.session.clone()
    }

    fn credential(&self) -> RecordId {
        RecordId::new("auth_app_password", "essai")
    }
}

fn quick() -> ChangeHub {
    ChangeHub::new(ChangeHubSettings {
        fallback_interval: Duration::from_millis(200),
        reconnect_delay: Duration::from_millis(50),
        settle_delay: Duration::from_secs(2),
        ..ChangeHubSettings::default()
    })
}

/// Écriture commencée avant l'ouverture des requêtes `LIVE` et validée après la première
/// relecture : ni l'une ni l'autre ne la voit, la seconde relecture l'annonce. IMAP est réveillé
/// de même.
#[tokio::test]
async fn a_write_already_running_when_the_queries_open_is_told() {
    let (bench, jean, _) = two().await;
    let hub = quick();
    let jmap = Jmap::open(&bench, &jean).await;
    // La fiche des états existe
    let set = json!({ "update": { "singleton": { "isEnabled": true } } });
    jmap.call("VacationResponse/set", set).await;
    let mut follower = follow(&jmap, &hub, &Fake::new(&bench, &jean, "jean").await).await;
    follower.enable(PushTypes::All, None);
    let mut imap = hub.subscribe(&jean.account.to_string());
    let write = format!(
        "BEGIN; UPDATE {account} SET states.email += 1, modseq += 1; \
         UPDATE mail_object_state SET vacation = (vacation ?? 0) + 1; SLEEP 1s; COMMIT;",
        account = jean.account
    );
    let open = async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        let worker = run_worker(&hub, &bench);
        until_live(&hub, 1).await;
        imap.mark_seen();
        worker
    };
    let ((), worker) = tokio::join!(bench.run(&write), open);
    let (told, _) = message(&mut follower, &jmap.account).await;
    assert_eq!(told["Email"], state(&jmap, "Email").await);
    assert_eq!(
        told["VacationResponse"],
        state(&jmap, "VacationResponse").await
    );
    let woken = tokio::time::timeout(Duration::from_secs(5), imap.changed()).await;
    assert!(woken.is_ok());
    drop((follower, imap));
    worker.stop().await;
}

async fn follow(jmap: &Jmap, hub: &ChangeHub, fake: &Fake) -> Follower {
    let followed = jmap
        .mail()
        .follow(hub, fake.client.clone(), Arc::new(fake.clone()))
        .await;
    followed.expect("suivi").expect("compte")
}

/// Prochain message du compte `account` : ses états, et l'identifiant de l'ensemble.
async fn message(follower: &mut Follower, account: &str) -> (BTreeMap<String, Value>, String) {
    let waited = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            match follower.next().await {
                PushEvent::Changed { change, id, .. } => return (change, id),
                PushEvent::Confirmed | PushEvent::Unconfirmed => {}
                PushEvent::End(end) => panic!("{end:?}"),
            }
        }
    });
    let (change, id) = waited.await.expect("notification");
    let written = serde_json::to_value(change).unwrap();
    assert_eq!(written["@type"], "StateChange");
    let changed = written["changed"].as_object().unwrap();
    assert_eq!(changed.keys().collect::<Vec<_>>(), [account]);
    let states = serde_json::from_value(changed[account].clone()).unwrap();
    (states, id)
}

/// Rien n'arrive pendant `for_`.
async fn silence(follower: &mut Follower, for_: Duration) {
    let waited = tokio::time::timeout(for_, async {
        loop {
            match follower.next().await {
                PushEvent::Confirmed | PushEvent::Unconfirmed => {}
                other => return other,
            }
        }
    });
    if let Ok(event) = waited.await {
        panic!("{event:?}");
    }
}

async fn ending(follower: &mut Follower) -> PushEnd {
    let waited = tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            if let PushEvent::End(end) = follower.next().await {
                return end;
            }
        }
    });
    waited.await.expect("fin")
}

/// État d'un type, lu comme un logiciel.
async fn state(jmap: &Jmap, name: &str) -> Value {
    let read = format!("{name}/get");
    jmap.call(&read, json!({ "ids": [] })).await["state"].take()
}

async fn two() -> (Bench, Person, Person) {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let marie = bench.person("marie", "alpha", &domain).await;
    (bench, jean, marie)
}

/// Chaque type est annoncé, avec l'état que rend sa lecture ; jamais pour un autre compte.
#[tokio::test]
async fn every_type_is_told_with_the_state_a_client_reads() {
    let (bench, jean, marie) = two().await;
    let hub = quick();
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    let (jmap, hers) = (
        Jmap::open(&bench, &jean).await,
        Jmap::open(&bench, &marie).await,
    );
    let mut follower = follow(&jmap, &hub, &Fake::new(&bench, &jean, "jean").await).await;
    let mut other = follow(&hers, &hub, &Fake::new(&bench, &marie, "marie").await).await;
    let first = follower.enable(PushTypes::All, None).expect("identifiant");
    other.enable(PushTypes::All, None).expect("identifiant");

    deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    let (told, second) = message(&mut follower, &jmap.account).await;
    let names: Vec<&str> = told.keys().map(String::as_str).collect();
    // Déposé par la personne, et non reçu : pas d'`EmailDelivery`
    assert_eq!(names, ["Email", "Mailbox", "Quota", "Thread"]);
    for name in ["Email", "Mailbox", "Thread", "Quota"] {
        assert_eq!(told[name], state(&jmap, name).await, "{name}");
    }

    let away = json!({ "update": { "singleton": { "isEnabled": true, "textBody": "Absent" } } });
    jmap.call("VacationResponse/set", away).await;
    let (told, _) = message(&mut follower, &jmap.account).await;
    assert_eq!(
        told,
        BTreeMap::from([(
            "VacationResponse".to_owned(),
            state(&jmap, "VacationResponse").await
        )])
    );
    let identities = jmap.call("Identity/get", json!({ "ids": null })).await;
    let id = identities["list"][0]["id"].as_str().unwrap();
    let renamed = json!({ "update": { id: { "name": "Jean" } } });
    jmap.call("Identity/set", renamed).await;
    let (told, last) = message(&mut follower, &jmap.account).await;
    assert_eq!(told["Identity"], state(&jmap, "Identity").await);

    // Un identifiant gardé par le client : ce qui a changé depuis, rien s'il est à jour
    let mut again = follow(&jmap, &hub, &Fake::new(&bench, &jean, "jean").await).await;
    assert_eq!(again.enable(PushTypes::All, Some(&last)), Some(last));
    for (since, expected) in [
        (
            &*first,
            vec![
                "Email",
                "Identity",
                "Mailbox",
                "Quota",
                "Thread",
                "VacationResponse",
            ],
        ),
        (&*second, vec!["Identity", "VacationResponse"]),
        ("inconnu", ALL.to_vec()),
    ] {
        assert_eq!(again.enable(PushTypes::All, Some(since)), None);
        let (told, _) = message(&mut again, &jmap.account).await;
        assert_eq!(
            told.keys().map(String::as_str).collect::<Vec<_>>(),
            expected
        );
    }
    // Un seul type voulu, puis plus aucun
    let only = PushTypes::Only(["Thread".to_owned()].into());
    again.enable(only, Some("inconnu"));
    assert_eq!(message(&mut again, &jmap.account).await.0.len(), 1);
    again.disable();
    deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    silence(&mut again, Duration::from_millis(500)).await;
    // Rien n'est jamais arrivé chez marie
    silence(&mut other, Duration::from_millis(500)).await;
    worker.stop().await;
}

/// Une rafale fait peu de messages, et le dernier porte l'état final.
#[tokio::test]
async fn a_burst_is_grouped_and_ends_on_the_last_state() {
    let (bench, jean, _) = two().await;
    let hub = ChangeHub::default();
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    let jmap = Jmap::open(&bench, &jean).await;
    let mut follower = follow(&jmap, &hub, &Fake::new(&bench, &jean, "jean").await).await;
    follower.enable(PushTypes::All, None);
    let burst = async {
        for _ in 0..30 {
            deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
        }
    };
    let started = Instant::now();
    let mut messages = 0u64;
    let mut email = Value::Null;
    let read = async {
        loop {
            if let PushEvent::Changed { change, .. } = follower.next().await {
                messages += 1;
                let change = serde_json::to_value(change).unwrap();
                email = change["changed"][&jmap.account]["Email"].clone();
            }
        }
    };
    let burst = async {
        burst.await;
        tokio::time::sleep(Duration::from_secs(2)).await;
    };
    tokio::select! { () = burst => {}, () = read => {} }
    assert!(messages >= 1 && messages <= started.elapsed().as_secs() + 1);
    assert_eq!(email, state(&jmap, "Email").await);
    worker.stop().await;
}

/// Sans requête `LIVE`, la relecture du nœud suffit ; sans l'une ni l'autre, la connexion se ferme.
#[tokio::test]
async fn a_lost_live_query_is_read_again_then_given_up() {
    let (bench, jean, _) = two().await;
    let hub = quick();
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    let jmap = Jmap::open(&bench, &jean).await;
    let mut follower = follow(&jmap, &hub, &Fake::new(&bench, &jean, "jean").await).await;
    follower.enable(PushTypes::All, None);

    // Requête supprimée par la base, sans rien dire au nœud ; un changement manque
    for feed in [Feed::Accounts, Feed::Objects] {
        let id = hub.live_query(feed).expect("requête");
        bench.run(&format!("KILL u'{id}'")).await;
    }
    deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    hub.probe_live();
    let (told, _) = message(&mut follower, &jmap.account).await;
    assert_eq!(told["Email"], state(&jmap, "Email").await);
    until_live(&hub, 2).await;
    worker.stop().await;
    assert!(hub.stale_for().is_some());

    let short = ChangeHub::new(ChangeHubSettings {
        give_up_after: Duration::from_millis(100),
        ..quick().settings().clone()
    });
    let mut follower = follow(&jmap, &short, &Fake::new(&bench, &jean, "jean").await).await;
    assert_eq!(ending(&mut follower).await, PushEnd::Unreachable);
}

/// Droits : contrôlés par session. Perdus, ils ferment ses connexions et elles seules.
#[tokio::test]
async fn lost_rights_end_the_connections_of_their_session() {
    let (bench, jean, marie) = two().await;
    let hub = quick();
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    let jmap = Jmap::open(&bench, &jean).await;
    let hers = Jmap::open(&bench, &marie).await;
    let (one, other) = (
        Fake::new(&bench, &jean, "jean").await,
        Fake::new(&bench, &jean, "jean").await,
    );
    let mut same = tokio::task::JoinSet::new();
    for _ in 0..10 {
        let mut follower = follow(&jmap, &hub, &one).await;
        same.spawn(async move { ending(&mut follower).await });
    }
    let mut second = follow(&jmap, &hub, &other).await;
    let mut third = follow(&hers, &hub, &Fake::new(&bench, &marie, "marie").await).await;
    silence(&mut second, Duration::from_millis(600)).await;
    assert!(same.try_join_next().is_none());

    // Session révoquée : l'autre session de la même personne garde sa connexion
    let revoked = format!(
        "UPDATE {} SET state = 'revoked', revoked_at = time::now()",
        one.session.to_sql()
    );
    bench.run(&revoked).await;
    while let Some(end) = same.join_next().await {
        assert_eq!(end.unwrap(), PushEnd::Denied);
    }
    silence(&mut second, Duration::from_millis(600)).await;
    // Mot de passe révoqué, puis droit retiré à la personne
    let revoked = format!(
        "UPDATE {}.app_password SET revoked_at = time::now()",
        other.session.to_sql()
    );
    bench.run(&revoked).await;
    assert_eq!(ending(&mut second).await, PushEnd::Denied);
    silence(&mut third, Duration::from_millis(400)).await;
    bench
        .run("DELETE auth_has_role WHERE in.in = auth_identity:marie")
        .await;
    assert_eq!(ending(&mut third).await, PushEnd::Denied);

    // Compte supprimé : aussitôt, sans attendre un contrôle
    let slow = ChangeHub::default();
    let running = run_worker(&slow, &bench);
    until_live(&slow, 1).await;
    let fake = Fake::new(&bench, &jean, "jean").await;
    let mut follower = follow(&jmap, &slow, &fake).await;
    follower.enable(PushTypes::All, None);
    bench.run(&format!("DELETE {}", jean.account)).await;
    let started = Instant::now();
    assert_eq!(ending(&mut follower).await, PushEnd::Denied);
    assert!(started.elapsed() < Duration::from_secs(5));
    let opened = jmap
        .mail()
        .follow(&slow, fake.client.clone(), Arc::new(fake.clone()))
        .await;
    assert!(opened.expect("lecture").is_none());
    drop(follower);
    assert_eq!(slow.subscriptions(), 0);
    running.stop().await;
    worker.stop().await;
}

/// Un doute est levé sans attendre l'intervalle, même quand une autre connexion n'est plus lue ;
/// nombreux, ils aboutissent tous.
#[tokio::test]
async fn a_doubt_is_settled_at_once() {
    let (bench, jean, _) = two().await;
    let hub = ChangeHub::default();
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    let jmap = Jmap::open(&bench, &jean).await;
    let fake = Fake::new(&bench, &jean, "jean").await;
    let mut unread = follow(&jmap, &hub, &fake).await;
    unread.check_now();
    let mut tasks = tokio::task::JoinSet::new();
    for number in 0..40 {
        let fake = match number {
            0..10 => fake.clone(),
            _ => Fake::new(&bench, &jean, "jean").await,
        };
        let mut follower = follow(&jmap, &hub, &fake).await;
        follower.check_now();
        tasks.spawn(async move {
            let next = tokio::time::timeout(Duration::from_secs(5), follower.next()).await;
            assert!(matches!(next, Ok(PushEvent::Confirmed)), "{next:?}");
        });
    }
    while let Some(done) = tasks.join_next().await {
        done.unwrap();
    }
    worker.stop().await;
}

/// Contrôle impossible : la connexion le sait, attend, puis se ferme ; elle reprend si la base
/// répond à nouveau.
#[tokio::test]
async fn unverifiable_rights_are_told_then_end_the_connection() {
    let (bench, jean, _) = two().await;
    let hub = ChangeHub::new(ChangeHubSettings {
        give_up_after: Duration::from_secs(4),
        ..quick().settings().clone()
    });
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    let jmap = Jmap::open(&bench, &jean).await;
    let mut follower = follow(&jmap, &hub, &Fake::new(&bench, &jean, "jean").await).await;
    let saved: String = bench
        .value("RETURN (INFO FOR DB).functions.auth_app_password_permitted")
        .await;
    bench
        .run("REMOVE FUNCTION fn::auth_app_password_permitted")
        .await;
    let unsure = async { while !matches!(follower.next().await, PushEvent::Unconfirmed) {} };
    let waited = tokio::time::timeout(Duration::from_secs(5), unsure).await;
    waited.expect("contrôle impossible annoncé");
    bench.run(&saved).await;
    silence(&mut follower, Duration::from_secs(5)).await;
    bench
        .run("REMOVE FUNCTION fn::auth_app_password_permitted")
        .await;
    assert_eq!(ending(&mut follower).await, PushEnd::Unreachable);
    worker.stop().await;
}

/// Limite de l'organisation changée : aucune requête `LIVE` ne la dit, la relecture l'annonce.
#[tokio::test]
async fn a_changed_limit_of_the_organization_is_told() {
    let (bench, jean, _) = two().await;
    let hub = quick();
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    let jmap = Jmap::open(&bench, &jean).await;
    let mut follower = follow(&jmap, &hub, &Fake::new(&bench, &jean, "jean").await).await;
    follower.enable(PushTypes::All, None);
    bench
        .run("RETURN fn::mail_settings_set({ tenant: 'auth_organization:alpha', default_quota_bytes: 123456 });")
        .await;
    let (told, _) = message(&mut follower, &jmap.account).await;
    assert_eq!(told.keys().collect::<Vec<_>>(), ["Quota"]);
    assert_eq!(told["Quota"], state(&jmap, "Quota").await);
    worker.stop().await;
}

/// Suite tirée au hasard d'écritures, de coupures et de reprises : un client qui ne garde que les
/// notifications finit avec les états de la base.
#[tokio::test]
async fn whatever_happens_a_client_ends_up_to_date() {
    let (bench, jean, marie) = two().await;
    let hub = quick();
    let mut worker = Some(run_worker(&hub, &bench));
    until_live(&hub, 1).await;
    let jmap = Jmap::open(&bench, &jean).await;
    let mut follower = follow(&jmap, &hub, &Fake::new(&bench, &jean, "jean").await).await;
    // Rien de connu : tout est annoncé une fois
    follower.enable(PushTypes::All, Some(""));
    let known = tokio::sync::Mutex::new(BTreeMap::new());
    let seed = fastrand::u64(..);
    let mut rng = fastrand::Rng::with_seed(seed);
    let read = async {
        loop {
            if let PushEvent::Changed { change, .. } = follower.next().await {
                let change = serde_json::to_value(change).unwrap();
                let states = change["changed"][&jmap.account]
                    .as_object()
                    .unwrap()
                    .clone();
                known.lock().await.extend(states);
            }
        }
    };
    let write = async {
        for step in 0..60 {
            match rng.u8(0..10) {
                0..=3 => drop(deliver(&bench, &jean, &jean.inbox, MESSAGE).await),
                4 => drop(deliver(&bench, &marie, &marie.inbox, MESSAGE).await),
                5 => {
                    let made = json!({ "create": { "k": { "name": format!("D{step}") } } });
                    jmap.call("Mailbox/set", made).await;
                }
                6 => {
                    let quota = rng.u64(1_000_000..2_000_000);
                    let set = format!("UPDATE {} SET quota_bytes = {quota}", jean.account);
                    bench.run(&set).await;
                }
                7 => {
                    let text = json!({ "isEnabled": true, "textBody": format!("Absent {step}") });
                    let set = json!({ "update": { "singleton": text } });
                    jmap.call("VacationResponse/set", set).await;
                }
                8 => match worker.take() {
                    Some(running) => running.stop().await,
                    None => worker = Some(run_worker(&hub, &bench)),
                },
                _ => tokio::time::sleep(Duration::from_millis(rng.u64(0..300))).await,
            }
        }
        if worker.is_none() {
            worker = Some(run_worker(&hub, &bench));
        }
        let wanted = ["Email", "Mailbox", "Thread", "Quota", "VacationResponse"];
        for attempt in 0.. {
            let mut late = Vec::new();
            for name in wanted {
                let now = state(&jmap, name).await;
                if known.lock().await.get(name) != Some(&now) {
                    late.push((name, now));
                }
            }
            if late.is_empty() {
                break;
            }
            assert!(
                attempt < 50,
                "graine {seed} : {late:?} {:?}",
                known.lock().await
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    };
    tokio::select! { () = write => {}, () = read => {} }
    assert_eq!(known.lock().await.len(), ALL.len());
    if let Some(running) = worker {
        running.stop().await;
    }
}
