// SPDX-License-Identifier: AGPL-3.0-only

//! Notifications JMAP (sous-lot 12h), sans HTTP : du changement en base au message prêt à envoyer,
//! par les vraies requêtes `LIVE`, le vrai hub et les droits de la personne.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use lyxal_jmap::push::PushTypes;
use lyxal_mail::changes::{ChangeHub, ChangeHubSettings, Feed};
use lyxal_mail::jmap::push::{Follower, Person as Connected, PushEnd, PushEvent};
use lyxal_mail::login::LoginRefusal;
use lyxal_surreal::SurrealPool;
use serde_json::{json, Value};

use crate::imap::{deliver, MESSAGE};
use crate::imap_sync::{run_worker, until_live};
use crate::jmap_write::Jmap;
use crate::support::{bench, token_in, Bench, Person};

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

/// Personne connectée dont l'essai choisit la session.
#[derive(Clone)]
struct Fake {
    client: SurrealPool,
    /// Session rendue après un renouvellement.
    renewed: SurrealPool,
    refused: Arc<AtomicBool>,
    unavailable: Arc<AtomicBool>,
    renewals: Arc<AtomicUsize>,
    /// Sessions demandées : une par contrôle.
    asked: Arc<AtomicUsize>,
    session: String,
    /// Demandes en même temps, et le plus grand nombre vu.
    together: Arc<(AtomicUsize, AtomicUsize)>,
}

impl Fake {
    fn new(person: &Person) -> Self {
        let client = SurrealPool::from(person.client.clone());
        Self {
            renewed: client.clone(),
            client,
            refused: Arc::default(),
            unavailable: Arc::default(),
            renewals: Arc::default(),
            asked: Arc::default(),
            session: uuid::Uuid::new_v4().to_string(),
            together: Arc::default(),
        }
    }
}

#[async_trait]
impl Connected for Fake {
    async fn client(&self, renew: bool) -> Result<SurrealPool, LoginRefusal> {
        if self.unavailable.load(Ordering::SeqCst) {
            return Err(LoginRefusal::Unavailable);
        }
        if self.refused.load(Ordering::SeqCst) {
            return Err(LoginRefusal::Invalid);
        }
        if renew {
            self.renewals.fetch_add(1, Ordering::SeqCst);
        }
        let together = self.together.0.fetch_add(1, Ordering::SeqCst) + 1;
        self.together.1.fetch_max(together, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(10)).await;
        self.together.0.fetch_sub(1, Ordering::SeqCst);
        let renewed = self.renewals.load(Ordering::SeqCst) > 0;
        self.asked.fetch_add(1, Ordering::SeqCst);
        Ok(if renewed { &self.renewed } else { &self.client }.clone())
    }

    fn session(&self) -> String {
        self.session.clone()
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
    let mut follower = follow(&jmap, &hub, &Fake::new(&jean)).await;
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
    let waited = tokio::time::timeout(Duration::from_secs(10), async {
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
    let mut follower = follow(&jmap, &hub, &Fake::new(&jean)).await;
    let mut other = follow(&hers, &hub, &Fake::new(&marie)).await;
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
    let mut again = follow(&jmap, &hub, &Fake::new(&jean)).await;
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
    let mut follower = follow(&jmap, &hub, &Fake::new(&jean)).await;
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
    let mut follower = follow(&jmap, &hub, &Fake::new(&jean)).await;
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
    let mut follower = follow(&jmap, &short, &Fake::new(&jean)).await;
    assert_eq!(ending(&mut follower).await, PushEnd::Unreachable);
}

/// Droits : gardés par un jeton neuf, perdus une fois refusés ou le compte supprimé.
#[tokio::test]
async fn lost_rights_end_the_connection_and_changed_ones_do_not() {
    let (bench, jean, marie) = two().await;
    let hub = quick();
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    let jmap = Jmap::open(&bench, &jean).await;

    // Jeton dépassé, droits encore suffisants : renouvelé une fois, connexion gardée
    let database = bench.value::<String>("RETURN session::db()").await;
    let stale = jean.client.clone();
    stale
        .authenticate(token_in(&database, "auth_session:jean", &[]))
        .await
        .expect("jeton");
    let fake = Fake::new(&jean);
    let changed = Fake {
        client: fake.renewed.clone(),
        renewed: fake.renewed.clone(),
        ..fake.clone()
    };
    let mut follower = follow(&jmap, &hub, &changed).await;
    follower.enable(PushTypes::All, None);
    silence(&mut follower, Duration::from_millis(600)).await;
    assert_eq!(changed.renewals.load(Ordering::SeqCst), 0);
    let mut expired = Fake {
        client: stale.clone().into(),
        ..fake.clone()
    };
    let mut follower = {
        let opened = jmap
            .mail()
            .follow(&hub, fake.client.clone(), Arc::new(expired.clone()))
            .await;
        opened.expect("suivi").expect("compte")
    };
    follower.enable(PushTypes::All, None);
    silence(&mut follower, Duration::from_millis(600)).await;
    assert_eq!(expired.renewals.load(Ordering::SeqCst), 1);

    // Base injoignable : la connexion attend ; mot de passe révoqué : elle se ferme
    expired.unavailable.store(true, Ordering::SeqCst);
    silence(&mut follower, Duration::from_millis(500)).await;
    expired.unavailable.store(false, Ordering::SeqCst);
    expired.refused.store(true, Ordering::SeqCst);
    assert_eq!(ending(&mut follower).await, PushEnd::Denied);

    // Droit retiré : même le jeton neuf est refusé
    expired = Fake {
        client: stale.clone().into(),
        renewed: stale.into(),
        ..Fake::new(&jean)
    };
    let opened = jmap
        .mail()
        .follow(&hub, fake.client.clone(), Arc::new(expired))
        .await;
    let mut follower = opened.expect("suivi").expect("compte");
    assert_eq!(ending(&mut follower).await, PushEnd::Denied);
    // Même titulaire exigé : la session d'une autre personne ferme aussi
    let opened = jmap
        .mail()
        .follow(&hub, fake.client.clone(), Arc::new(Fake::new(&marie)))
        .await;
    let mut follower = opened.expect("suivi").expect("compte");
    assert_eq!(ending(&mut follower).await, PushEnd::Denied);

    // Compte supprimé : aussitôt, sans attendre un contrôle
    let slow = ChangeHub::default();
    let second = run_worker(&slow, &bench);
    until_live(&slow, 1).await;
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
    second.stop().await;
    worker.stop().await;
}

/// Dix connexions d'une même session : un contrôle par intervalle, et le refus les ferme toutes.
#[tokio::test]
async fn connections_of_one_session_share_a_check() {
    let (bench, jean, _) = two().await;
    let hub = quick();
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    let jmap = Jmap::open(&bench, &jean).await;
    let (one, other) = (Fake::new(&jean), Fake::new(&jean));
    let mut tasks = tokio::task::JoinSet::new();
    for fake in std::iter::repeat_n(&one, 10).chain([&other]) {
        let mut follower = follow(&jmap, &hub, fake).await;
        tasks.spawn(async move { ending(&mut follower).await });
    }
    let first = one.asked.load(Ordering::SeqCst);
    tokio::time::sleep(Duration::from_secs(4)).await;
    let asked = one.asked.load(Ordering::SeqCst) - first;
    // 20 intervalles de 200 ms, et leurs relectures qui prennent un peu de temps
    assert!((4..=25).contains(&asked), "{asked}");
    one.refused.store(true, Ordering::SeqCst);
    for _ in 0..10 {
        assert_eq!(tasks.join_next().await.unwrap().unwrap(), PushEnd::Denied);
    }
    // L'autre session de la même personne garde sa connexion
    let last = tokio::time::timeout(Duration::from_millis(600), tasks.join_next()).await;
    assert!(last.is_err());
    other.refused.store(true, Ordering::SeqCst);
    assert_eq!(tasks.join_next().await.unwrap().unwrap(), PushEnd::Denied);
    worker.stop().await;
}

/// Une connexion que son client ne lit plus n'attend plus rien : son contrôle en cours finit quand même,
/// et ne retient pas celui des autres connexions de la même session.
#[tokio::test]
async fn an_unread_connection_does_not_hold_the_checks() {
    let (bench, jean, _) = two().await;
    let hub = ChangeHub::default();
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    let jmap = Jmap::open(&bench, &jean).await;
    let fake = Fake::new(&jean);
    let mut unread = follow(&jmap, &hub, &fake).await;
    let mut read = follow(&jmap, &hub, &fake).await;
    unread.check_now();
    // Le contrôle commence, et la connexion n'est plus suivie
    let started = tokio::time::timeout(Duration::from_millis(5), unread.next()).await;
    assert!(started.is_err());
    read.check_now();
    let next = tokio::time::timeout(Duration::from_secs(5), read.next()).await;
    assert!(matches!(next, Ok(PushEvent::Confirmed)), "{next:?}");
    drop((unread, read));
    worker.stop().await;
}

/// Les contrôles de nombreuses connexions passent par seize au plus à la fois, et aboutissent tous.
#[tokio::test]
async fn many_checks_wait_for_their_turn() {
    let (bench, jean, _) = two().await;
    let hub = quick();
    let jmap = Jmap::open(&bench, &jean).await;
    let first = Fake::new(&jean);
    let mut followers = Vec::new();
    for number in 0..40 {
        let fake = Fake {
            session: number.to_string(),
            ..first.clone()
        };
        followers.push(follow(&jmap, &hub, &fake).await);
    }
    let mut tasks = tokio::task::JoinSet::new();
    for mut follower in followers {
        follower.check_now();
        tasks.spawn(async move { while !matches!(follower.next().await, PushEvent::Confirmed) {} });
    }
    while let Some(done) = tasks.join_next().await {
        done.unwrap();
    }
    assert!(first.asked.load(Ordering::SeqCst) >= 40);
    assert_eq!(first.together.1.load(Ordering::SeqCst), 16);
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
    let mut follower = follow(&jmap, &hub, &Fake::new(&jean)).await;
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
