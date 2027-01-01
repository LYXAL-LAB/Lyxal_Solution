// SPDX-License-Identifier: AGPL-3.0-only

//! Événements écrits en JSCalendar : invitations retenues puis envoyées, valeurs de chacun, dates.

use crate::{
    invitations::{listed, read, team},
    sharing::share,
    support::{bench, cpu_ms, event, Bench, Person},
};
use lyxal_calendar::{
    event::{Change, EventChange, EventError, EventPerson, EventSeen, EventUpdate, EventWriter},
    models::{AccessLevel, CalendarRecordId},
    CalendarStore, ScheduleSignal,
};
use lyxal_dav::{jscalendar::RecurrenceKey, json::Object};
use serde_json::{json, Value};

pub type Answer = Result<Vec<EventSeen>, EventError>;

/// Une personne et l'agenda où elle écrit.
pub struct Hand {
    writer: EventWriter,
    person: EventPerson,
    pub calendar: CalendarRecordId,
}

pub fn object(value: Value) -> Object {
    value.as_object().cloned().unwrap()
}

pub fn key(text: &str) -> Option<RecurrenceKey> {
    Some(RecurrenceKey::from_local(text).unwrap())
}

fn listed_changes(changes: Vec<(Option<RecurrenceKey>, Change)>) -> Vec<EventChange> {
    let changes = changes.into_iter();
    let changes = changes.map(|(instance, change)| EventChange { instance, change });
    changes.collect()
}

/// Agenda de `owner`, écrit par `name`.
pub async fn hand(bench: &Bench, name: &str, owner: &str) -> Hand {
    let query = format!("SELECT VALUE id FROM calendar_collection WHERE owner = auth_identity:{owner} ORDER BY id LIMIT 1");
    let store = CalendarStore::new(bench.client.clone());
    Hand {
        writer: EventWriter::new(store, bench.bodies.clone(), ScheduleSignal::default()),
        person: EventPerson {
            identity: CalendarRecordId::new("auth_identity", name),
            tenant: CalendarRecordId::new("auth_organization", "alpha"),
        },
        calendar: bench.values(&query).await.remove(0),
    }
}

impl Hand {
    pub async fn create(&self, event: Value, notify: bool) -> Result<EventSeen, EventError> {
        let event = object(event);
        let made = self
            .writer
            .create(&self.person, &self.calendar, event, notify);
        let made = made.await?;
        self.is_stored(std::slice::from_ref(&made)).await;
        Ok(made)
    }

    /// Ce qu'une écriture rend, sans relire la base, est ce que la base relue rend.
    async fn is_stored(&self, seen: &[EventSeen]) {
        for one in seen {
            let update = EventUpdate {
                object: one.object.clone(),
                calendar: None,
                changes: listed_changes(vec![(one.instance, Change::Patch(Object::new()))]),
                notify: false,
            };
            let stored = self.writer.update(&self.person, update).await;
            let Some(event) = &one.event else {
                assert!(matches!(stored, Err(EventError::NotFound)));
                continue;
            };
            let stored = stored.unwrap().remove(0);
            assert_eq!((event, one.draft), (&stored.event.unwrap(), stored.draft));
        }
    }

    pub async fn change(
        &self,
        id: &CalendarRecordId,
        changes: Vec<(Option<RecurrenceKey>, Change)>,
        notify: bool,
    ) -> Answer {
        let update = EventUpdate {
            object: id.clone(),
            calendar: None,
            changes: listed_changes(changes),
            notify,
        };
        let seen = self.writer.update(&self.person, update).await?;
        self.is_stored(&seen).await;
        Ok(seen)
    }

    /// Événement entier après ce patch.
    pub async fn patch(
        &self,
        id: &CalendarRecordId,
        patch: Value,
        notify: bool,
    ) -> Result<Object, EventError> {
        let changes = vec![(None, Change::Patch(object(patch)))];
        let seen = self.change(id, changes, notify).await?.remove(0);
        Ok(seen.event.unwrap())
    }

    /// Événement tel que la personne le voit.
    async fn look(&self, id: &CalendarRecordId) -> Object {
        self.patch(id, json!({}), false).await.unwrap()
    }
}

fn refused<T>(answer: Result<T, EventError>) -> String {
    match answer.err().expect("un refus") {
        EventError::Invalid { property } => property,
        other => format!("{other:?}"),
    }
}

/// Jean et son agenda.
pub async fn jean() -> (Bench, Person, Hand) {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let hand = hand(&bench, "jean", "jean").await;
    (bench, jean, hand)
}

pub fn visit(uid: &str) -> Value {
    json!({
        "@type": "Event", "uid": uid, "title": "Visite", "start": "2027-01-11T09:00:00",
        "timeZone": "Europe/Paris", "duration": "PT1H"
    })
}

pub fn series(uid: &str) -> Value {
    let mut event = visit(uid);
    event["recurrenceRule"] = json!({"frequency": "weekly", "count": 5});
    event
}

async fn address(bench: &Bench, id: &CalendarRecordId) -> String {
    use lyxal_surreal::ToSql;
    let names = format!("SELECT VALUE name FROM {}", id.to_sql());
    format!("agenda/{}", bench.values::<String>(&names).await.remove(0))
}

#[tokio::test]
async fn an_event_is_completed_changed_and_removed() {
    let (bench, jean, hand) = jean().await;
    let given = json!({
        "title": "Visite", "description": null, "utcStart": "2027-01-11T08:00:00Z",
        "utcEnd": "2027-01-11T09:30:00Z", "timeZone": "Europe/Paris", "created": "2999-01-01T00:00:00Z"
    });
    let made = hand.create(given, true).await.unwrap();
    let event = made.event.unwrap();
    assert_eq!(event["start"], "2027-01-11T09:00:00");
    assert_eq!(event["duration"], "PT1H30M");
    assert_eq!(event["@type"], "Event");
    assert!(!event["uid"].as_str().unwrap().is_empty());
    assert!(event["created"].as_str() <= event["updated"].as_str());
    assert!(!event.contains_key("utcStart") && !event.contains_key("description"));
    let address = address(&bench, &made.object).await;
    let text = read(&jean, &address).await;
    assert!(
        text.contains("DTSTART;TZID=Europe/Paris:20270111T090000"),
        "{text}"
    );

    // `sequence` avance pour ce que d'autres verraient, sauf si le client dit mieux
    let id = &made.object;
    let sequence = |event: Object| event.get("sequence").and_then(Value::as_u64).unwrap_or(0);
    let changed = hand.patch(id, json!({"title": "Visite 2"}), true).await;
    assert_eq!(sequence(changed.unwrap()), 1);
    let painted = hand.patch(id, json!({"color": "red"}), true).await.unwrap();
    assert_eq!(painted["color"], "red");
    assert_eq!(sequence(painted), 1);
    let said = json!({"title": "Visite 3", "sequence": 7});
    assert_eq!(sequence(hand.patch(id, said, true).await.unwrap()), 7);

    for (patch, name) in [
        (json!({"uid": "autre"}), "uid"),
        (json!({"method": "request"}), "method"),
        (json!({"isOrigin": false}), "isOrigin"),
        (json!({"hideAttendees": true}), "hideAttendees"),
        (json!({"mayInviteSelf": true}), "mayInviteSelf"),
        (json!({"isDraft": true}), "isDraft"),
        (
            json!({"iCalendar": {"@type": "ICalComponent", "name": "vevent"}}),
            "iCalendar",
        ),
        (
            json!({"start": "2027-01-12T09:00:00", "utcStart": "2027-01-12T08:00:00Z"}),
            "utcStart",
        ),
        (json!({"duration": "une heure"}), "duration"),
        (json!({"title": 5}), "title"),
        (json!({"absent/dedans": 5}), "absent"),
        (
            json!({"recurrenceRule": {"@type": "RecurrenceRule", "frequency": "weekly"},
                "recurrenceOverrides": {"2027-01-18T09:00:00": {"isDraft": false}}}),
            "recurrenceOverrides",
        ),
    ] {
        assert_eq!(
            refused(hand.patch(id, patch.clone(), true).await),
            name,
            "{patch}"
        );
    }
    // Un nom reçu n'est jamais répété en entier
    let long = json!({"é".repeat(5000): 1});
    let name = refused(hand.patch(id, long, true).await);
    assert!(!name.is_empty() && name.chars().count() <= 128);
    assert_eq!(hand.look(id).await["title"], "Visite 3");

    let gone = hand
        .change(id, vec![(None, Change::Destroy)], true)
        .await
        .unwrap();
    assert!(gone[0].event.is_none());
    assert_eq!(refused(hand.patch(id, json!({}), true).await), "NotFound");
    assert_eq!(jean.send("GET", &address, &[], "").await.status, 404);
}

/// Réunion d'Anne avec Bruno.
fn meeting() -> Value {
    let mut event = visit("reunion");
    event["participants"] = json!({
        "a": {"@type": "Participant", "name": "Anne", "calendarAddress": "mailto:anne@lyxal.test",
            "participationStatus": "accepted", "roles": {"attendee": true}},
        "b": {"@type": "Participant", "name": "Bruno", "calendarAddress": "mailto:bruno@lyxal.test",
            "participationStatus": "needs-action", "expectReply": true, "roles": {"attendee": true}}
    });
    event
}

async fn announced(bench: &Bench, id: &CalendarRecordId) -> Option<i64> {
    use lyxal_surreal::ToSql;
    let query = format!("SELECT VALUE announced FROM {}", id.to_sql());
    bench.values::<Option<i64>>(&query).await.remove(0)
}

async fn spend_invitations(bench: &Bench, sent: u32) {
    let query = format!("UPSERT fn::calendar_message_day(auth_identity:anne) SET origin = auth_identity:anne, sent = {sent};");
    bench.run(&query).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn what_is_written_quietly_is_told_later() {
    let (bench, anne, bruno) = team().await;
    let hand = hand(&bench, "anne", "anne").await;
    let made = hand.create(meeting(), false).await.unwrap();
    let id = &made.object;
    let organizer = &made.event.unwrap()["organizerCalendarAddress"];
    assert_eq!(organizer, "mailto:anne@lyxal.test");
    assert_eq!(
        (bench.deliver().await, announced(&bench, id).await),
        (0, Some(0))
    );
    hand.patch(id, json!({"title": "Visite du toit"}), false)
        .await
        .unwrap();
    assert_eq!(
        (bench.deliver().await, announced(&bench, id).await),
        (0, Some(0))
    );

    // Prévenus : ils reçoivent la réunion entière, à jour
    hand.patch(id, json!({"color": "red"}), true).await.unwrap();
    assert_eq!(
        (bench.deliver().await, announced(&bench, id).await),
        (1, None)
    );
    let copy = &listed(&bruno, "agenda/").await[0];
    assert!(read(&bruno, copy).await.contains("SUMMARY:Visite du toit"));

    // Déplacée sans le dire, puis un envoi refusé : la version que Bruno a reste gardée
    let later = json!({"start": "2027-01-11T15:00:00"});
    hand.patch(id, later, false).await.unwrap();
    assert_eq!(bench.deliver().await, 0);
    let kept = announced(&bench, id).await;
    assert!(kept > Some(0));
    spend_invitations(&bench, 1000).await;
    let title = json!({"title": "Visite du toit et de la cave"});
    let failed = hand.patch(id, title.clone(), true).await;
    assert_eq!(refused(failed), "TooManyMessages");
    let address = address(&bench, id).await;
    let mine = read(&anne, &address).await;
    let put = anne.put(&address, &mine.replace("toit", "jardin")).await;
    assert!(put.status >= 400, "{}", put.status);
    assert_eq!(announced(&bench, id).await, kept);
    assert_eq!(hand.look(id).await["title"], "Visite du toit");
    spend_invitations(&bench, 0).await;
    hand.patch(id, title, true).await.unwrap();
    assert_eq!(
        (bench.deliver().await, announced(&bench, id).await),
        (1, None)
    );
    let text = read(&bruno, copy).await;
    assert!(
        text.contains("20270111T150000") && text.contains("cave"),
        "{text}"
    );

    // La même chose, dite par un logiciel CalDAV
    let later = json!({"start": "2027-01-11T17:00:00"});
    hand.patch(id, later, false).await.unwrap();
    let mine = read(&anne, &address).await;
    let put = anne.put(&address, &mine.replace("cave", "cour")).await;
    assert_eq!(put.status, 204, "{}", put.body);
    assert_eq!(
        (bench.deliver().await, announced(&bench, id).await),
        (1, None)
    );
    let text = read(&bruno, copy).await;
    assert!(
        text.contains("20270111T170000") && text.contains("cour"),
        "{text}"
    );

    // Supprimée sans le dire : Bruno garde sa réunion
    hand.change(id, vec![(None, Change::Destroy)], false)
        .await
        .unwrap();
    assert_eq!(bench.deliver().await, 0);
    assert!(!read(&bruno, copy).await.contains("CANCELLED"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_draft_is_told_once_it_is_no_longer_one() {
    let (bench, _anne, bruno) = team().await;
    let hand = hand(&bench, "anne", "anne").await;
    let mut draft = meeting();
    draft["isDraft"] = json!(true);
    let made = hand.create(draft, true).await.unwrap();
    assert!(made.draft);
    let id = &made.object;
    let title = json!({"title": "Visite du toit", "isDraft": true});
    hand.patch(id, title, true).await.unwrap();
    assert_eq!(
        (bench.deliver().await, announced(&bench, id).await),
        (0, Some(0))
    );
    let ready = vec![(None, Change::Patch(object(json!({"isDraft": false}))))];
    let seen = hand.change(id, ready, true).await.unwrap();
    assert!(!seen[0].draft);
    assert_eq!(
        (bench.deliver().await, announced(&bench, id).await),
        (1, None)
    );
    assert_eq!(listed(&bruno, "agenda/").await.len(), 1);
    let again = hand.patch(id, json!({"isDraft": true}), true).await;
    assert_eq!(refused(again), "isDraft");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_participant_nobody_can_reach_refuses_the_invitation() {
    let (bench, _anne, _bruno) = team().await;
    let hand = hand(&bench, "anne", "anne").await;
    let mut event = meeting();
    event["participants"]["b"]["calendarAddress"] =
        json!("urn:uuid:3d5b4a52-0000-4000-8000-000000000000");
    let failed = hand.create(event.clone(), true).await;
    assert_eq!(refused(failed), "NoScheduleMethod");
    hand.create(event, false).await.unwrap();
}

#[tokio::test]
async fn each_person_keeps_their_own_values() {
    let (bench, owner, jean) = jean().await;
    bench.person("marie").await;
    share(&owner, AccessLevel::Read).await;
    // L'agenda partagé n'a jamais été ouvert par Marie
    let marie = hand(&bench, "marie", "jean").await;
    let mut event = series("serie");
    event["color"] = json!("red");
    event["keywords"] = json!({"toit": true});
    let made = jean.create(event, true).await.unwrap();
    let id = &made.object;
    assert!(!marie.look(id).await.contains_key("color"));

    let own = json!({
        "color": "blue", "freeBusyStatus": "free",
        "alerts": {"a": {"@type": "Alert", "trigger": {"@type": "OffsetTrigger", "offset": "-PT10M"}}}
    });
    let seen = marie.patch(id, own, true).await.unwrap();
    assert_eq!(
        (&seen["color"], &seen["title"]),
        (&json!("blue"), &json!("Visite"))
    );
    let day = key("2027-01-18T09:00:00");
    let one = vec![(day, Change::Patch(object(json!({"color": "green"}))))];
    let seen = marie.change(id, one, true).await.unwrap();
    assert_eq!(seen[0].event.as_ref().unwrap()["color"], "green");
    let whole = marie.look(id).await;
    let dates = json!({"2027-01-18T09:00:00": {"color": "green"}});
    assert_eq!(whole["recurrenceOverrides"], dates);

    // Rien de commun n'a bougé, et Jean ne voit que les siennes
    let mine = jean.look(id).await;
    assert_eq!(mine["color"], "red");
    assert!(!mine.contains_key("alerts") && !mine.contains_key("recurrenceOverrides"));
    assert_eq!(mine.get("sequence").and_then(Value::as_u64).unwrap_or(0), 0);

    for patch in [
        json!({"title": "Vu"}),
        json!({"color": "red", "title": "Vu"}),
    ] {
        assert_eq!(refused(marie.patch(id, patch, true).await), "Forbidden");
    }
    let gone = vec![(None, Change::Destroy)];
    assert_eq!(refused(marie.change(id, gone, true).await), "Forbidden");
    assert_eq!(marie.look(id).await["color"], "blue");
    let bad =
        json!({"keywords": (0..65).map(|n| (n.to_string(), json!(true))).collect::<Object>()});
    assert_eq!(refused(marie.patch(id, bad, true).await), "keywords");

    // Elle écrit : ce qui est commun change, les valeurs de Jean restent
    share(&owner, AccessLevel::Write).await;
    let both = json!({"title": "Visite du toit", "color": "yellow"});
    let seen = marie.patch(id, both, true).await.unwrap();
    assert_eq!(
        (&seen["title"], &seen["color"]),
        (&json!("Visite du toit"), &json!("yellow"))
    );
    let mine = jean.look(id).await;
    assert_eq!(
        (&mine["title"], &mine["color"]),
        (&json!("Visite du toit"), &json!("red"))
    );
    assert_eq!(mine["keywords"], json!({"toit": true}));
    let one = vec![(
        day,
        Change::Patch(object(json!({"title": "Relevé", "color": null}))),
    )];
    marie.change(id, one, true).await.unwrap();
    let dates = &jean.look(id).await["recurrenceOverrides"];
    assert_eq!(dates, &json!({"2027-01-18T09:00:00": {"title": "Relevé"}}));

    // Un événement neuf, avec ses rappels à elle
    let mut event = visit("neuf");
    event["color"] = json!("pink");
    let made = marie.create(event, true).await.unwrap();
    assert_eq!(made.event.unwrap()["color"], "pink");
    assert!(!jean.look(&made.object).await.contains_key("color"));
}

#[tokio::test]
async fn private_events_belong_to_their_owner() {
    let (bench, owner, jean) = jean().await;
    bench.person("marie").await;
    share(&owner, AccessLevel::Write).await;
    let marie = hand(&bench, "marie", "jean").await;
    let mut ids = Vec::new();
    for privacy in ["public", "private", "secret"] {
        let mut event = visit(privacy);
        event["privacy"] = json!(privacy);
        ids.push(jean.create(event, true).await.unwrap().object);
    }
    let kept: Vec<String> = bench
        .values("SELECT VALUE privacy FROM calendar_object ORDER BY uid")
        .await;
    assert_eq!(kept, ["private", "public", "secret"]);
    for patch in [json!({"title": "Vu"}), json!({"color": "red"})] {
        assert_eq!(
            refused(marie.patch(&ids[1], patch.clone(), true).await),
            "Forbidden"
        );
        assert_eq!(refused(marie.patch(&ids[2], patch, true).await), "NotFound");
    }
    let hidden = marie
        .patch(&ids[0], json!({"privacy": "private"}), true)
        .await;
    assert_eq!(refused(hidden), "privacy");
    let mut event = visit("nouveau");
    event["privacy"] = json!("secret");
    assert_eq!(refused(marie.create(event, true).await), "privacy");

    // Un `uid` pris se dit seulement de ce qu'elle voit
    let Err(EventError::Exists { object }) = marie.create(visit("public"), true).await else {
        panic!("uid déjà pris");
    };
    assert_eq!(object, ids[0]);
    assert_eq!(
        refused(marie.create(visit("secret"), true).await),
        "Forbidden"
    );

    // Une autre organisation, ou personne
    for (identity, tenant) in [("jean", "beta"), ("inconnu", "alpha")] {
        let mut stranger = hand(&bench, "jean", "jean").await;
        stranger.person.identity = CalendarRecordId::new("auth_identity", identity);
        stranger.person.tenant = CalendarRecordId::new("auth_organization", tenant);
        let seen = refused(stranger.patch(&ids[0], json!({"title": "Vu"}), true).await);
        assert!(["NotFound", "Forbidden"].contains(&seen.as_str()), "{seen}");
        let made = refused(stranger.create(visit("intrus"), true).await);
        assert!(["NotFound", "Forbidden"].contains(&made.as_str()), "{made}");
    }
}

#[tokio::test]
async fn dates_of_a_series_change_together() {
    let (_bench, _owner, jean) = jean().await;
    let mut event = series("serie");
    event["alerts"] =
        json!({"a": {"@type": "Alert", "trigger": {"@type": "OffsetTrigger", "offset": "-PT10M"}}});
    let id = &jean.create(event, true).await.unwrap().object;
    let (second, third) = (key("2027-01-18T09:00:00"), key("2027-01-25T09:00:00"));
    let changes = vec![
        (
            second,
            Change::Patch(object(
                json!({"start": "2027-01-19T14:00:00", "title": "Relevé"}),
            )),
        ),
        (third, Change::Destroy),
    ];
    let seen = jean.change(id, changes, true).await.unwrap();
    let moved = seen[0].event.as_ref().unwrap();
    assert_eq!(moved["start"], "2027-01-19T14:00:00");
    assert_eq!(moved["recurrenceId"], "2027-01-18T09:00:00");
    assert!(seen[1].event.is_none());
    let whole = jean.look(id).await;
    assert_eq!(
        whole["recurrenceOverrides"],
        json!({
            "2027-01-18T09:00:00": {"start": "2027-01-19T14:00:00", "title": "Relevé"},
            "2027-01-25T09:00:00": {"excluded": true}
        })
    );
    assert_eq!(whole["sequence"], 1);

    // Un rappel vu est retenu par la série (§6.2)
    let fourth = key("2027-02-01T09:00:00");
    let at = "2027-02-01T07:50:00Z";
    let read = vec![(
        fourth,
        Change::Patch(object(json!({"alerts/a/acknowledged": at}))),
    )];
    jean.change(id, read, true).await.unwrap();
    let whole = jean.look(id).await;
    assert_eq!(whole["alerts"]["a"]["acknowledged"], at);
    assert_eq!(whole["recurrenceOverrides"].as_object().unwrap().len(), 2);
    assert_eq!(whole["sequence"], 1);

    // Tout, ou rien
    let half = vec![
        (fourth, Change::Patch(object(json!({"title": "Perdu"})))),
        (third, Change::Patch(object(json!({"title": "Perdu"})))),
    ];
    assert_eq!(refused(jean.change(id, half, true).await), "NotFound");
    let bad = vec![(fourth, Change::Patch(object(json!({"isDraft": false}))))];
    assert_eq!(refused(jean.change(id, bad, true).await), "isDraft");
    assert_eq!(jean.look(id).await, whole);
}

#[tokio::test]
async fn dates_without_their_series_share_an_object() {
    let (bench, _owner, jean) = jean().await;
    let date = |at: &str| {
        let mut event = visit("seule");
        event["start"] = json!(at);
        event["recurrenceId"] = json!(at);
        event["recurrenceIdTimeZone"] = json!("Europe/Paris");
        event
    };
    let (first, second) = ("2027-01-11T09:00:00", "2027-01-18T09:00:00");
    let one = jean.create(date(first), true).await.unwrap();
    let two = jean.create(date(second), true).await.unwrap();
    assert_eq!((&one.object, one.instance), (&two.object, key(first)));
    assert_eq!(two.instance, key(second));
    assert_eq!(two.event.unwrap()["start"], second);
    let id = &one.object;
    let Err(EventError::Exists { object }) = jean.create(date(second), true).await else {
        panic!("date déjà là");
    };
    assert_eq!(&object, id);
    // La série ne remplace pas ses dates sans qu'elles soient retirées
    assert!(matches!(
        jean.create(series("seule"), true).await,
        Err(EventError::Exists { .. })
    ));

    let title = Change::Patch(crate::events::object(json!({"title": "Relevé"})));
    let seen = jean
        .change(id, vec![(key(second), title)], true)
        .await
        .unwrap();
    assert_eq!(seen[0].event.as_ref().unwrap()["title"], "Relevé");
    jean.change(id, vec![(key(first), Change::Destroy)], true)
        .await
        .unwrap();
    let left: Vec<Vec<String>> = bench
        .values("SELECT VALUE instances.key FROM calendar_object")
        .await;
    assert_eq!(left, [["20270118T090000"]]);
    jean.change(id, vec![(key(second), Change::Destroy)], true)
        .await
        .unwrap();
    assert!(bench
        .values::<CalendarRecordId>("SELECT VALUE id FROM calendar_object")
        .await
        .is_empty());
}

/// Marie écrit dans l'agenda de Jean : sur chaque date reçue sans sa série, ses valeurs à elle.
#[tokio::test]
async fn dates_without_their_series_keep_their_own_values() {
    let (bench, owner, jean) = jean().await;
    bench.person("marie").await;
    share(&owner, AccessLevel::Write).await;
    let marie = hand(&bench, "marie", "jean").await;
    let days = [
        "2027-01-11T09:00:00",
        "2027-01-18T09:00:00",
        "2027-01-25T09:00:00",
    ];
    let date = |at: &str, color: Option<&str>| {
        let mut event = visit("seule");
        event["start"] = json!(at);
        event["recurrenceId"] = json!(at);
        event["recurrenceIdTimeZone"] = json!("Europe/Paris");
        if let Some(color) = color {
            event["color"] = json!(color);
        }
        event
    };
    let patch = |day: &str, patch: Value| (key(day), Change::Patch(object(patch)));
    let colors = async |hand: &Hand, id: &CalendarRecordId| {
        let changes = days.map(|day| patch(day, json!({}))).to_vec();
        let seen = hand.change(id, changes, false).await.unwrap();
        let color = |one: EventSeen| one.event.unwrap().get("color").cloned();
        seen.into_iter().map(color).collect::<Vec<_>>()
    };
    // La première, neuve avec sa couleur à elle, ne la donne pas aux suivantes
    let made = marie.create(date(days[0], Some("blue")), false).await;
    let id = made.unwrap().object;
    jean.create(date(days[1], Some("red")), false)
        .await
        .unwrap();
    jean.create(date(days[2], None), false).await.unwrap();
    assert_eq!(colors(&marie, &id).await, [Some(json!("blue")), None, None]);

    let changes = vec![
        patch(days[1], json!({"color": "green"})),
        patch(days[2], json!({"keywords": {"toit": true}})),
    ];
    marie.change(&id, changes, false).await.unwrap();
    let green = vec![patch(days[2], json!({"color": "pink"}))];
    marie.change(&id, green, false).await.unwrap();
    let expected = ["blue", "green", "pink"].map(|color| Some(json!(color)));
    assert_eq!(colors(&marie, &id).await, expected);
    assert_eq!(colors(&jean, &id).await, [None, Some(json!("red")), None]);

    // Une date supprimée emporte ses valeurs, et elles seules
    let gone = vec![(key(days[1]), Change::Destroy)];
    marie.change(&id, gone, false).await.unwrap();
    jean.create(date(days[1], None), false).await.unwrap();
    let expected = [Some(json!("blue")), None, Some(json!("pink"))];
    assert_eq!(colors(&marie, &id).await, expected);

    // La série arrive, avec l'une de ces dates en exception
    let name: Vec<String> = bench.values("SELECT VALUE name FROM calendar_object").await;
    let series = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Essai//FR\r\n\
        BEGIN:VEVENT\r\nUID:seule\r\nDTSTAMP:20270101T000000Z\r\nDTSTART;TZID=Europe/Paris:20270111T090000\r\n\
        DURATION:PT1H\r\nRRULE:FREQ=WEEKLY;COUNT=5\r\nSUMMARY:Visite\r\nEND:VEVENT\r\n\
        BEGIN:VEVENT\r\nUID:seule\r\nDTSTAMP:20270101T000000Z\r\nRECURRENCE-ID;TZID=Europe/Paris:20270125T090000\r\n\
        DTSTART;TZID=Europe/Paris:20270125T140000\r\nDURATION:PT1H\r\nSUMMARY:Plus tard\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let put = owner.put(&format!("agenda/{}", name[0]), series).await;
    assert_eq!(put.status, 204, "{}", put.body);
    assert_eq!(colors(&marie, &id).await, expected);
    let whole = marie.look(&id).await;
    assert!(!whole.contains_key("color"), "{whole:?}");
    assert_eq!(whole["recurrenceOverrides"][days[2]]["title"], "Plus tard");
    assert!(!jean.look(&id).await["recurrenceOverrides"]
        .to_string()
        .contains("color"));
    marie
        .patch(&id, json!({"color": "black"}), false)
        .await
        .unwrap();
    let expected = ["blue", "black", "pink"].map(|color| Some(json!(color)));
    assert_eq!(colors(&marie, &id).await, expected);
}

#[tokio::test]
async fn an_event_moves_and_keeps_what_the_text_says() {
    let (bench, owner, jean) = jean().await;
    owner.send("MKCALENDAR", "pro/", &[], "").await;
    let text = event("texte", "Chantier").replace("END:VEVENT", "X-NOTE:gardée\r\nEND:VEVENT");
    assert_eq!(owner.put("agenda/a.ics", &text).await.status, 201);
    let id: CalendarRecordId = bench
        .values("SELECT VALUE id FROM calendar_object")
        .await
        .remove(0);
    let place = "SELECT VALUE id FROM calendar_collection WHERE owner = auth_identity:jean";
    let places: Vec<CalendarRecordId> = bench.values(place).await;
    let home = "SELECT VALUE collection FROM calendar_object";
    let home: CalendarRecordId = bench.values(home).await.remove(0);
    let away = places.into_iter().find(|one| *one != home).unwrap();
    let update = EventUpdate {
        object: id,
        calendar: Some(away),
        changes: listed_changes(vec![(
            None,
            Change::Patch(object(json!({"title": "Toit"}))),
        )]),
        notify: false,
    };
    jean.writer.update(&jean.person, update).await.unwrap();
    assert_eq!(owner.send("GET", "agenda/a.ics", &[], "").await.status, 404);
    let moved = read(&owner, "pro/a.ics").await;
    assert!(
        moved.contains("SUMMARY:Toit") && moved.contains("X-NOTE:gardée"),
        "{moved}"
    );
}

/// Mesures : `cargo test --release … -- --ignored --nocapture mesure_event`.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "mesure"]
async fn mesure_event() {
    let (bench, owner, jean) = jean().await;
    for rank in 0..1_000 {
        let name = format!("n{rank}");
        let (address, text) = (format!("agenda/{name}.ics"), event(&name, "Chantier"));
        let made = owner.put(&address, &text);
        assert_eq!(made.await.status, 201);
    }
    let id = jean.create(series("serie"), true).await.unwrap().object;
    let day = key("2027-01-18T09:00:00");
    let mut times = [const { Vec::new() }; 4];
    for rank in 0..50 {
        let title = |what: &str| {
            let title = json!({"title": format!("{what} {rank}")});
            Change::Patch(object(title))
        };
        let write = |changes| EventUpdate {
            object: id.clone(),
            calendar: None,
            changes: listed_changes(changes),
            notify: true,
        };
        let mut cpu = cpu_ms();
        let mut clock = std::time::Instant::now();
        let mut lap = |times: &mut Vec<(u128, u64)>| {
            times.push((clock.elapsed().as_millis(), cpu_ms() - cpu));
            cpu = cpu_ms();
            clock = std::time::Instant::now();
        };
        let new = object(visit(&format!("neuf{rank}")));
        let made = jean.writer.create(&jean.person, &jean.calendar, new, true);
        made.await.unwrap();
        lap(&mut times[0]);
        let update = write(vec![(None, title("Titre"))]);
        jean.writer.update(&jean.person, update).await.unwrap();
        lap(&mut times[1]);
        // Un autre titre que celui de la série : sinon, rien n'est écrit
        let update = write(vec![(day, title("Date"))]);
        jean.writer.update(&jean.person, update).await.unwrap();
        lap(&mut times[2]);
        let text = event("n1", &format!("Titre {rank}"));
        let made = owner.put("agenda/n1.ics", &text);
        assert_eq!(made.await.status, 204);
        lap(&mut times[3]);
    }
    for (name, times) in ["création", "titre", "une date", "CalDAV"]
        .iter()
        .zip(&mut times)
    {
        times.sort_unstable();
        let cpu = times.iter().map(|(_, cpu)| cpu).sum::<u64>() / 50;
        println!(
            "{name} : médiane {} ms, p95 {} ms, processeur {cpu} ms",
            times[25].0, times[47].0
        );
    }
    drop(bench);
}
