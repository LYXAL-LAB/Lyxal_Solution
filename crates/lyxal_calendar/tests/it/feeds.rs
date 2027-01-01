// SPDX-License-Identifier: AGPL-3.0-only

//! Adresses `.ics` : texte rendu, mémoire réservée, droits relus en cours de lecture.

use crate::support::{bench, event, Bench};
use lyxal_calendar::{
    models::{CalendarDatetime, FeedAuditParams, FeedListParams, FeedRevokeParams, PersonRef},
    CalendarError, CalendarFeeds, CalendarStore, FeedRequest, NewFeed,
};
use lyxal_dav::webdav::DavMemory;
use lyxal_surreal::ToSql;
use tokio::task::JoinSet;

/// Mémoire demandée, et ce que le nœud peut en donner.
struct Memory {
    limit: usize,
    held: usize,
}

impl DavMemory for Memory {
    fn hold(&mut self, bytes: usize) -> bool {
        self.held = self.held.max(bytes);
        bytes <= self.limit
    }
}

fn memory(limit: usize) -> Memory {
    Memory { limit, held: 0 }
}

fn feeds(bench: &Bench) -> CalendarFeeds {
    let store = CalendarStore::new(bench.client.clone());
    CalendarFeeds::new(store, bench.bodies.clone())
}

fn request(level: &str) -> FeedRequest {
    FeedRequest {
        calendar: "agenda".into(),
        label: "Famille".into(),
        level: level.into(),
        expires_at: None,
        person: PersonRef {
            identity: "auth_identity:jean".into(),
            tenant: "auth_organization:alpha".into(),
        },
    }
}

/// Demain, dans la fenêtre d'une adresse.
async fn tomorrow(bench: &Bench) -> String {
    let query = "RETURN time::format(time::now() + 1d, '%Y%m%d');";
    bench.values::<String>(query).await.remove(0)
}

#[tokio::test]
async fn a_calendar_is_read_at_the_level_of_each_address() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    // Le premier parcours crée l'agenda principal
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let day = tomorrow(&bench).await;
    for n in 0..3 {
        let text = event(&format!("n{n}"), &format!("Dalle {n}")).replace("20270110", &day);
        let text = match n {
            2 => text.replace("END:VEVENT", "CLASS:PRIVATE\r\nEND:VEVENT"),
            _ => text,
        };
        let done = jean.put(&format!("agenda/n{n}.ics"), &text).await;
        assert_eq!(done.status, 201, "{}", done.body);
    }
    bench
        .run("fn::calendar_settings_set({ tenant: 'auth_organization:alpha', feed_level: 'details' });")
        .await;
    let feeds = feeds(&bench);
    let mut texts = Vec::new();
    for level in ["busy", "details"] {
        let NewFeed { feed: made, token } = feeds.create(request(level)).await.unwrap();
        assert_eq!((&*made.label, made.expires_at), ("Famille", None));
        let digest = CalendarFeeds::digest(token.expose_secret()).unwrap();
        let open = feeds.open(&digest).await.unwrap();
        assert_eq!(open.etag(), feeds.open(&digest).await.unwrap().etag());
        let mut held = memory(usize::MAX);
        let read = feeds.render(&open, &mut held).await.unwrap();
        assert!(!read.cut && read.unreadable == 0);
        assert!(held.held > 8 * 1024 * 1024, "page réservée : {}", held.held);
        // Le nœud n'en a pas assez : rien n'est rendu
        let short = feeds.render(&open, &mut memory(1024 * 1024)).await;
        assert!(matches!(short, Err(CalendarError::Memory)));
        texts.push((read.text, open.etag().to_string()));
    }
    let [(busy, first), (details, second)] = texts.try_into().unwrap();
    assert_ne!(first, second);
    assert_eq!(busy.matches("SUMMARY:Occupé").count(), 3, "{busy}");
    assert!(!busy.contains("Dalle"));
    assert!(details.contains("SUMMARY:Dalle 0") && details.contains("SUMMARY:Dalle 1"));
    assert!(
        !details.contains("Dalle 2") && !details.contains("UID:n"),
        "{details}"
    );

    // Ses adresses pour lui ; le contrôle, pour l'administrateur seulement
    let listed = jean.calendars.feed_list(FeedListParams {
        calendar: "agenda".into(),
    });
    assert_eq!(listed.await.unwrap().items.len(), 2);
    let audit = jean.calendars.feed_audit(FeedAuditParams {
        tenant: "auth_organization:alpha".into(),
        limit: 10,
        after: None,
    });
    assert!(audit.await.is_err());
}

#[tokio::test]
async fn an_address_cut_during_a_read_gives_nothing_more() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    // Le premier parcours crée l'agenda principal
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let feeds = feeds(&bench);
    let NewFeed { feed: made, token } = feeds.create(request("busy")).await.unwrap();
    let digest = CalendarFeeds::digest(token.expose_secret()).unwrap();
    let before = feeds.open(&digest).await.unwrap();
    let text = event("a", "Dalle").replace("20270110", &tomorrow(&bench).await);
    assert_eq!(jean.put("agenda/a.ics", &text).await.status, 201);
    let after = feeds.open(&digest).await.unwrap();
    assert_ne!(before.etag(), after.etag());
    let revoked = jean.calendars.feed_revoke(FeedRevokeParams {
        feed: made.feed.to_sql(),
    });
    assert!(revoked.await.unwrap().revoked);
    let read = feeds.render(&after, &mut memory(usize::MAX)).await;
    let refusal = read.err().unwrap();
    assert_eq!(refusal.refusal(), Some("CALENDAR_FEED_NOT_FOUND"));
    // Même refus qu'une adresse qui n'a jamais existé
    for digest in [digest, "0".repeat(64)] {
        let refused = feeds.open(&digest).await.err().unwrap();
        assert_eq!(refused.refusal(), Some("CALENDAR_FEED_NOT_FOUND"));
    }
    let past = FeedRequest {
        expires_at: Some(CalendarDatetime::from_timestamp(1, 0).unwrap()),
        ..request("busy")
    };
    let refused = feeds.create(past).await.err().unwrap();
    assert_eq!(refused.refusal(), Some("CALENDAR_INVALID_PARAMETERS"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn simultaneous_creations_stop_at_ten() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let feeds = feeds(&bench);
    for round in 0..20 {
        bench.run("DELETE calendar_feed;").await;
        for _ in 0..9 {
            feeds.create(request("busy")).await.unwrap();
        }
        let mut racing = JoinSet::new();
        for _ in 0..8 {
            let feeds = feeds.clone();
            racing.spawn(async move { feeds.create(request("busy")).await.map(|_| ()) });
        }
        let ended = racing.join_all().await;
        let made = ended.iter().filter(|one| one.is_ok()).count();
        assert_eq!(made, 1, "tour {round}");
        for refused in ended.iter().filter_map(|one| one.as_ref().err()) {
            assert_eq!(refused.refusal(), Some("CALENDAR_FEED_LIMIT"));
        }
    }
}
