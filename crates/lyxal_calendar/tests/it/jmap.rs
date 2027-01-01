// SPDX-License-Identifier: AGPL-3.0-only

//! Agendas lus en JMAP, par le registre des services : lecture, recherche, suites, vie privée et
//! bornes.

use crate::{
    events::{hand, series, visit, Hand},
    import::import_now,
    sharing::share,
    support::{bench, bench_on, Bench, Person},
};
use lyxal_calendar::{
    event::EventError,
    jmap::{CalendarJmap, CALENDARS},
    models::{AccessLevel, AccessRevokeParams, CalendarRecordId},
    CalendarStore,
};
use lyxal_dav::tz::database_version;
use lyxal_jmap::{
    memory::{MemoryBudget, MemoryClass},
    request::CoreLimits,
    service::{JmapServer, JmapSession, JmapUrls, Login, Meter},
};
use serde_json::{json, Value};
use std::sync::Arc;
use surrealdb::types::RecordId;

const MIB: u64 = 1 << 20;

/// Ce nœud, pour plusieurs personnes.
struct Jmap {
    calendars: CalendarJmap,
    server: JmapServer,
    budget: MemoryBudget,
    /// Mémoire d'une requête.
    memory: u64,
}

impl Jmap {
    fn new(bench: &Bench) -> Self {
        let limits = CoreLimits::default();
        let store = CalendarStore::new(bench.client.clone());
        let calendars = CalendarJmap::new(store, bench.bodies.clone(), limits);
        let url = || "https://jmap.example.test/".to_string();
        let urls = JmapUrls {
            api: url(),
            download: url(),
            upload: url(),
            event_source: url(),
            web_socket: url(),
        };
        Self {
            server: JmapServer::new(vec![Arc::new(calendars.clone())], limits, urls),
            calendars,
            budget: MemoryBudget::new(256 * MIB),
            memory: 32 * MIB,
        }
    }

    async fn open(&self, person: &Person) -> JmapSession {
        let login = Login {
            client: person.pool.clone(),
            credential: RecordId::new("auth_app_password", "essai"),
        };
        self.server.open(login).await.unwrap()
    }

    /// Réponses d'une requête ; toute la mémoire prise est rendue.
    async fn calls(&self, person: &Person, calls: Value) -> Vec<Value> {
        let session = self.open(person).await;
        let request =
            json!({ "using": ["urn:ietf:params:jmap:core", CALENDARS], "methodCalls": calls });
        let request = self.server.parse(request.to_string().as_bytes()).unwrap();
        let mut meter = Meter::new(self.budget.reservation(MemoryClass::Read, self.memory));
        let text = self.server.run(&session, request, &mut meter).await;
        drop(meter);
        assert_eq!(self.budget.used(), 0);
        let mut answer: Value = serde_json::from_slice(&text.unwrap()).unwrap();
        let answers = answer["methodResponses"].as_array_mut().unwrap().drain(..);
        answers.map(|mut one| one[1].take()).collect()
    }

    /// Méthode sur les événements de Jean.
    async fn event(&self, person: &Person, method: &str, mut arguments: Value) -> Value {
        arguments["accountId"] = json!("jean");
        let method = format!("CalendarEvent/{method}");
        let mut answers = self.calls(person, json!([[method, arguments, "0"]])).await;
        answers.remove(0)
    }

    async fn calendar(&self, person: &Person, method: &str, mut arguments: Value) -> Value {
        arguments["accountId"] = json!("jean");
        let method = format!("Calendar/{method}");
        let mut answers = self.calls(person, json!([[method, arguments, "0"]])).await;
        answers.remove(0)
    }

    /// Identifiants que trouve ce filtre.
    async fn found(&self, person: &Person, filter: Value) -> Vec<String> {
        let found = self.event(person, "query", json!({ "filter": filter }));
        ids(&found.await["ids"])
    }
}

fn kind(answer: &Value) -> &str {
    answer["type"].as_str().unwrap_or("")
}

fn ids(list: &Value) -> Vec<String> {
    let list = list.as_array().unwrap_or_else(|| panic!("{list}")).iter();
    list.map(|id| id.as_str().unwrap().to_string()).collect()
}

fn name(id: &CalendarRecordId) -> String {
    use lyxal_surreal::ToSql;
    let id = id.to_sql();
    id.split_once(':').unwrap().1.trim_matches('`').to_string()
}

/// Jean, Marie, et l'agenda de Jean partagé à ce niveau.
async fn team(level: AccessLevel) -> (Bench, Jmap, Person, Person, Hand) {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    let marie = bench.colleague("marie").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    share(&jean, level).await;
    let (jmap, hand) = (Jmap::new(&bench), hand(&bench, "jean", "jean").await);
    (bench, jmap, jean, marie, hand)
}

async fn create(hand: &Hand, event: Value) -> String {
    name(&hand.create(event, false).await.unwrap().object)
}

#[tokio::test]
async fn an_account_shows_its_calendars() {
    let (_bench, jmap, jean, marie, _hand) = team(AccessLevel::Read).await;
    let session = jmap.open(&marie).await;
    let accounts = &session.session().accounts;
    let account = accounts.iter().find(|(id, _)| id.as_str() == "jean");
    let account = serde_json::to_value(account.unwrap().1).unwrap();
    assert_eq!(account["isPersonal"], false, "{account}");
    assert_eq!(account["isReadOnly"], true);
    let can = &account["accountCapabilities"][CALENDARS];
    assert_eq!(can["maxExpandedQueryDuration"], "P366D", "{can}");
    assert_eq!(can["maxCalendarsPerEvent"], 1);

    let alarm = "BEGIN:VALARM&#13;\nACTION:DISPLAY&#13;\nDESCRIPTION:Rappel&#13;\nTRIGGER:-PT10M&#13;\nEND:VALARM&#13;\n";
    let body = format!(
        "<d:propertyupdate xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\" xmlns:a=\"http://apple.com/ns/ical/\"><d:set><d:prop>\
         <a:calendar-color>#FF2968FF</a:calendar-color>\
         <c:default-alarm-vevent-datetime>{alarm}</c:default-alarm-vevent-datetime>\
         </d:prop></d:set></d:propertyupdate>"
    );
    let set = jean.send("PROPPATCH", "agenda/", &[], &body).await;
    assert_eq!(set.status, 207, "{}", set.body);
    let read = jmap.calendar(&jean, "get", json!({ "ids": null })).await;
    let own = &read["list"][0];
    assert_eq!(own["color"], "#FF2968", "{read}");
    assert_eq!(own["isDefault"], true);
    assert_eq!(own.get("shareWith"), Some(&Value::Null));
    assert_eq!(own.get("defaultAlertsWithoutTime"), Some(&Value::Null));
    let alerts = own["defaultAlertsWithTime"].as_object().unwrap();
    let alert = alerts.values().next().unwrap();
    assert_eq!(alert["trigger"]["offset"], "-PT10M", "{alert}");
    assert_eq!(own["myRights"]["mayDelete"], true);
    assert_eq!(own["myRights"]["mayWriteAll"], true);

    // Marie voit l'agenda, avec ses droits et sans les réglages de Jean
    let theirs = jmap.calendar(&marie, "get", json!({ "ids": null })).await;
    let seen = &theirs["list"][0];
    assert_eq!(seen["id"], own["id"]);
    assert_eq!(
        seen.get("defaultAlertsWithTime"),
        Some(&Value::Null),
        "{seen}"
    );
    assert_eq!(seen["myRights"]["mayReadItems"], true);
    assert_eq!(seen["myRights"]["mayWriteAll"], false);
    assert_eq!(seen["myRights"]["mayRSVP"], false);

    let since = json!({ "sinceState": theirs["state"] });
    let none = jmap.calendar(&marie, "changes", since.clone()).await;
    assert_eq!(none["updated"], json!([]), "{none}");
    share(&jean, AccessLevel::Write).await;
    let changed = jmap.calendar(&marie, "changes", since).await;
    assert_eq!(changed["updated"], json!([own["id"]]), "{changed}");
    let asked = json!({ "ids": ["absent"], "properties": ["name"] });
    let absent = jmap.calendar(&jean, "get", asked).await;
    assert_eq!(absent["notFound"], json!(["absent"]));
    assert_eq!(jmap.calendars.snapshot()["calendars.unreadable_alarms"], 0);
}

/// Rien n'est lu de ce que les agendas rangent de long sans place réservée, même pour une réponse
/// minuscule ; et rien n'en est lu si personne ne le demande.
#[tokio::test]
async fn calendars_read_their_alarms_within_the_memory() {
    let (_bench, mut jmap, jean, _marie, _hand) = team(AccessLevel::Read).await;
    // « Aucune alarme », soixante fois : longues à lire, rien à rendre
    let none = format!(
        "BEGIN:VALARM&#13;\nACTION:NONE&#13;\nDESCRIPTION:{}&#13;\nTRIGGER:-PT15M&#13;\nEND:VALARM&#13;\n",
        "x".repeat(130)
    );
    let set = async |place: &str, alarms: &str| {
        let body = format!(
            "<d:propertyupdate xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:set><d:prop>\
             <c:calendar-description>{place}</c:calendar-description>\
             <c:default-alarm-vevent-datetime>{alarms}</c:default-alarm-vevent-datetime>\
             </d:prop></d:set></d:propertyupdate>"
        );
        let set = jean.send("PROPPATCH", place, &[], &body).await;
        assert_eq!(set.status, 207, "{}", set.body);
        assert!(set.body.contains("200 OK"), "{}", set.body);
    };
    for number in 0..40 {
        let place = format!("a{number}/");
        let made = jean.send("MKCALENDAR", &place, &[], "").await;
        assert_eq!(made.status, 201, "{}", made.body);
        set(&place, &none.repeat(60)).await;
    }
    let all = json!({ "ids": null, "properties": ["description", "defaultAlertsWithTime"] });
    let read = jmap.calendar(&jean, "get", all.clone()).await;
    let list = read["list"].as_array().unwrap();
    assert_eq!(list.len(), 41);
    for number in 0..40 {
        let place = format!("a{number}/");
        let mut with = list
            .iter()
            .filter(|one| one["description"] == place.as_str());
        assert_eq!(with.next().unwrap()["defaultAlertsWithTime"], json!({}));
    }

    jmap.memory = MIB;
    let refused = jmap.calendar(&jean, "get", all.clone()).await;
    assert_eq!(kind(&refused), "requestTooLarge", "{refused}");
    // Ni l'état ni le nom n'en dépendent
    let light = json!({ "ids": null, "properties": ["name"] });
    let light = jmap.calendar(&jean, "get", light).await;
    assert_eq!(light["list"].as_array().unwrap().len(), 41, "{light}");
    let empty = jmap.calendar(&jean, "get", json!({ "ids": [] })).await;
    assert_eq!(empty["state"], read["state"], "{empty}");
    let since = json!({ "sinceState": read["state"] });
    let same = jmap.calendar(&jean, "changes", since.clone()).await;
    assert_eq!(same["newState"], read["state"], "{same}");
    // Lus par groupes : la place ne grandit pas avec le nombre d'agendas
    jmap.memory = 8 * MIB;
    assert_eq!(jmap.calendar(&jean, "get", all).await, read);

    // Une alarme change l'état de son agenda, et de lui seul
    set("a7/", &none).await;
    let changed = jmap.calendar(&jean, "changes", since).await;
    let [id] = ids(&changed["updated"]).try_into().unwrap();
    let one = json!({ "ids": [id], "properties": ["description"] });
    let one = jmap.calendar(&jean, "get", one).await;
    assert_eq!(one["list"][0]["description"], "a7/");
    assert_eq!(jmap.calendars.snapshot()["calendars.unreadable_alarms"], 0);
}

#[tokio::test]
async fn an_event_and_its_dates_are_read() {
    let (_bench, jmap, jean, marie, hand) = team(AccessLevel::Read).await;
    let mut event = series("serie");
    event["recurrenceOverrides"] = json!({
        "2027-01-18T09:00:00": { "title": "Chantier" }, "2027-02-01T09:00:00": { "excluded": true }
    });
    event["participants"] = json!({
        "a": { "@type": "Participant", "calendarAddress": "mailto:jean@lyxal.test", "roles": { "owner": true, "attendee": true } },
        "b": { "@type": "Participant", "calendarAddress": "mailto:paul@ailleurs.test", "name": "Paul", "roles": { "attendee": true } }
    });
    event["organizerCalendarAddress"] = json!("mailto:jean@lyxal.test");
    let id = create(&hand, event).await;
    let task = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Essai//FR\r\nBEGIN:VTODO\r\nUID:tache\r\nDTSTAMP:20270101T000000Z\r\nSUMMARY:Tâche\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    jean.send("MKCALENDAR", "taches/", &[], "").await;
    let made = jean.put("taches/tache.ics", task).await;
    assert_eq!(made.status, 201, "{}", made.body);

    let date = |day: &str| format!("{id}_2027{day}T090000");
    let asked = [
        id.clone(),
        date("0118"),
        date("0125"),
        date("0201"),
        date("0119"),
        "absent".into(),
        format!("{id}_x"),
    ];
    let read = jmap.event(&jean, "get", json!({ "ids": asked })).await;
    assert_eq!(read["notFound"].as_array().unwrap().len(), 4, "{read}");
    let list = read["list"].as_array().unwrap();
    assert_eq!(list.len(), 3);
    let (whole, changed, plain) = (&list[0], &list[1], &list[2]);
    assert_eq!(whole["baseEventId"], Value::Null, "{whole}");
    assert_eq!(whole["isOrigin"], true);
    assert_eq!(whole["isDraft"], false);
    assert_eq!(whole["useDefaultAlerts"], false);
    assert!(whole.get("utcStart").is_none() && whole.get("iCalendar").is_none());
    assert_eq!(whole["recurrenceOverrides"].as_object().unwrap().len(), 2);
    assert_eq!(changed["baseEventId"], json!(id), "{changed}");
    assert_eq!(changed["title"], "Chantier");
    assert_eq!(changed["recurrenceId"], "2027-01-18T09:00:00");
    assert!(changed.get("recurrenceRule").is_none());
    assert_eq!(
        (&plain["title"], &plain["start"]),
        (&json!("Visite"), &json!("2027-01-25T09:00:00"))
    );

    let some = json!({
        "ids": [date("0125")],
        "properties": ["title", "utcStart", "utcEnd", "recurrenceRule", "calendarIds"]
    });
    let some = jmap.event(&jean, "get", some).await;
    let one = some["list"][0].as_object().unwrap();
    assert_eq!(one["utcStart"], "2027-01-25T08:00:00Z", "{one:?}");
    assert_eq!(one["utcEnd"], "2027-01-25T09:00:00Z");
    assert_eq!(one.get("recurrenceRule"), Some(&Value::Null));
    assert_eq!(one.len(), 6, "{one:?}");

    let bounded = json!({
        "ids": [id], "reduceParticipants": true,
        "recurrenceOverridesAfter": "2027-01-18T08:00:00Z",
        "recurrenceOverridesBefore": "2027-02-01T08:00:00Z"
    });
    let bounded = jmap.event(&marie, "get", bounded).await;
    let bounded = &bounded["list"][0];
    let dates = bounded["recurrenceOverrides"].as_object().unwrap();
    assert_eq!(dates.keys().collect::<Vec<_>>(), ["2027-01-18T09:00:00"]);
    let people = bounded["participants"].as_object().unwrap();
    assert_eq!(people.len(), 1, "{bounded}");
    assert!(!bounded.to_string().contains("paul"));

    for wrong in [
        json!({ "ids": [], "properties": ["inconnue"] }),
        json!({ "ids": [], "properties": ["utcStart", "recurrenceOverrides"] }),
        json!({ "ids": [], "timeZone": "Europe/Nulle" }),
        json!({ "ids": [], "recurrenceOverridesAfter": "hier" }),
    ] {
        let answer = jmap.event(&jean, "get", wrong.clone()).await;
        assert_eq!(kind(&answer), "invalidArguments", "{wrong}");
    }

    // Une tâche n'est pas un événement, même nommée
    let all = jmap.event(&jean, "get", json!({ "ids": null, "properties": ["uid"] }));
    assert_eq!(all.await["list"], json!([{ "id": id, "uid": "serie" }]));
}

/// Ce que JSCalendar ne sait pas dire n'est qu'au propriétaire, même devant un collègue qui écrit.
#[tokio::test]
async fn raw_properties_go_to_the_owner_only() {
    let (bench, jmap, jean, marie, _hand) = team(AccessLevel::Write).await;
    let text = crate::support::event("brut", "Visite")
        .replace("END:VEVENT", "X-INTERNE:note\r\nEND:VEVENT");
    jean.put("agenda/brut.ics", &text).await;
    let asked = json!({ "ids": null, "properties": ["title", "iCalendar"] });
    let own = jmap.event(&jean, "get", asked.clone()).await.to_string();
    assert!(own.contains("x-interne"), "{own}");
    let theirs = jmap.event(&marie, "get", asked).await;
    assert_eq!(theirs["list"][0]["title"], "Visite", "{theirs}");
    assert!(theirs["list"][0].get("iCalendar").is_none(), "{theirs}");

    // Ce que Marie écrit ensuite n'efface rien de ce qu'elle ne voit pas
    let id = CalendarRecordId::new("calendar_object", theirs["list"][0]["id"].as_str().unwrap());
    let theirs = hand(&bench, "marie", "jean").await;
    let title = json!({ "title": "Chantier" });
    theirs.patch(&id, title, false).await.unwrap();
    let text = jean.send("GET", "agenda/brut.ics", &[], "").await.body;
    assert!(text.contains("SUMMARY:Chantier\r\n"), "{text}");
    assert!(text.contains("X-INTERNE:note\r\n"), "{text}");
}

/// Aucune méthode ne laisse deviner ce qu'un événement privé ou secret de Jean cache à Marie.
#[tokio::test]
async fn a_hidden_event_gives_nothing_away() {
    let (_bench, jmap, jean, marie, hand) = team(AccessLevel::Manage).await;
    let start = jmap.event(&marie, "get", json!({ "ids": [] })).await;
    let mut made = Vec::new();
    for (uid, privacy) in [("vu", "public"), ("prive", "private"), ("secret", "secret")] {
        let mut event = series(uid);
        event["privacy"] = json!(privacy);
        event["title"] = json!("Rendez-vous médical");
        event["description"] = json!("Apporter le dossier");
        event["locations"] = json!({ "l": { "@type": "Location", "name": "Cabinet" } });
        event["color"] = json!("red");
        event["recurrenceOverrides"] = json!({ "2027-01-18T09:00:00": { "title": "Opération", "start": "2027-01-18T14:00:00" } });
        event["participants"] = json!({
            "a": { "@type": "Participant", "calendarAddress": "mailto:jean@lyxal.test", "roles": { "owner": true } },
            "b": { "@type": "Participant", "calendarAddress": "mailto:docteur@ailleurs.test", "name": "Docteur", "roles": { "attendee": true } }
        });
        event["organizerCalendarAddress"] = json!("mailto:jean@lyxal.test");
        made.push(create(&hand, event).await);
    }
    let [seen, private, secret] = &made[..] else {
        panic!("{made:?}")
    };

    // Lecture : le créneau seul, dates déplacées comprises
    let day = format!("{private}_20270118T090000");
    let hidden_day = format!("{secret}_20270118T090000");
    let asked = json!({ "ids": [private, day, secret, hidden_day] });
    let read = jmap.event(&marie, "get", asked).await;
    assert_eq!(read["notFound"], json!([secret, hidden_day]), "{read}");
    assert_eq!(read["list"].as_array().unwrap().len(), 2);
    assert_eq!(read["list"][1]["start"], "2027-01-18T14:00:00");
    assert_eq!(read["list"][0]["privacy"], "private");
    for hidden in [
        "médical",
        "Opération",
        "dossier",
        "Cabinet",
        "octeur",
        "red",
        "participants",
    ] {
        assert!(!read.to_string().contains(hidden), "{hidden} : {read}");
    }

    // Recherche : ni trouvé ni distingué par ce qui est caché, affirmé ou nié
    let period = json!({ "after": "2027-01-18T13:00:00", "before": "2027-01-18T16:00:00" });
    for (name, text) in [
        ("text", "médical"),
        ("text", "opération"),
        ("title", "rendez"),
        ("description", "dossier"),
        ("location", "cabinet"),
        ("participant", "docteur"),
        ("owner", "jean"),
    ] {
        let filter = json!({ (name): text });
        assert_eq!(
            jmap.found(&marie, filter.clone()).await,
            [seen.as_str()],
            "{filter}"
        );
        let mut own = jmap.found(&jean, filter.clone()).await;
        own.sort();
        let mut all = made.clone();
        all.sort();
        assert_eq!(own, all, "{filter}");
        // « Pas ce mot » rend l'événement privé, comme tout ce qui ne le dit pas ; jamais le secret
        let not = json!({ "operator": "NOT", "conditions": [filter] });
        assert_eq!(jmap.found(&marie, not).await, [private.as_str()]);
        let mut both = period.clone();
        both[name] = json!(text);
        assert_eq!(jmap.found(&marie, both).await, [seen.as_str()]);
    }
    let mut free = jmap.found(&marie, period).await;
    free.sort();
    let mut two = vec![seen.clone(), private.clone()];
    two.sort();
    assert_eq!(free, two);
    assert!(jmap
        .found(&marie, json!({ "uid": "secret" }))
        .await
        .is_empty());

    // Références : les identifiants d'une recherche ne montrent rien de plus
    let reference = json!([
        ["CalendarEvent/query", { "accountId": "jean", "filter": { "after": "2027-01-01T00:00:00" }, "calculateTotal": true }, "0"],
        ["CalendarEvent/get", { "accountId": "jean", "#ids": { "resultOf": "0", "name": "CalendarEvent/query", "path": "/ids" }, "properties": ["title", "uid"] }, "1"]
    ]);
    let answers = jmap.calls(&marie, reference).await;
    assert_eq!(answers[0]["total"], 2, "{answers:?}");
    let listed = answers[1]["list"].as_array().unwrap();
    let titled = listed.iter().filter(|one| one.get("title").is_some());
    assert_eq!((listed.len(), titled.count()), (2, 1), "{answers:?}");

    // Changements : le secret n'existe pas, et le devenir est une suppression
    let since = json!({ "sinceState": start["state"] });
    let changes = jmap.event(&marie, "changes", since).await;
    let mut created = ids(&changes["created"]);
    created.sort();
    assert_eq!(created, two, "{changes}");
    assert!(!changes.to_string().contains(secret.as_str()));
    let id = CalendarRecordId::new("calendar_object", private.as_str());
    let patch = json!({ "privacy": "secret" });
    hand.patch(&id, patch, false).await.unwrap();
    let since = json!({ "sinceState": changes["newState"] });
    let changes = jmap.event(&marie, "changes", since).await;
    assert_eq!(changes["destroyed"], json!([private]), "{changes}");
    assert_eq!(changes["created"], json!([]));
    assert_eq!(changes["updated"], json!([]));
}

/// Valeurs propres, droits changés, partage retiré.
#[tokio::test]
async fn changes_follow_rights_and_personal_values() {
    let (bench, jmap, jean, marie, mine) = team(AccessLevel::Read).await;
    let id = create(&mine, visit("visite")).await;
    let record = CalendarRecordId::new("calendar_object", id.as_str());
    let state = |answer: &Value| json!({ "sinceState": answer["state"] });
    let asked = json!({ "ids": [id] });
    let first = jmap.event(&marie, "get", asked.clone()).await;
    let theirs = hand(&bench, "marie", "jean").await;
    let own = json!({ "color": "blue" });
    theirs.patch(&record, own, false).await.unwrap();
    let changes = jmap.event(&marie, "changes", state(&first)).await;
    assert_eq!(changes["updated"], json!([id]), "{changes}");
    let second = jmap.event(&marie, "get", asked.clone()).await;
    assert_eq!(second["list"][0]["color"], "blue");
    assert_eq!(changes["newState"], second["state"]);
    // Jean n'en sait rien
    let own = jmap.event(&jean, "get", asked.clone()).await;
    assert!(own["list"][0].get("color").is_none(), "{own}");
    // L'état de l'un ne vaut rien pour l'autre
    let other = jmap.event(&jean, "changes", state(&second)).await;
    assert_eq!(kind(&other), "cannotCalculateChanges");

    share(&jean, AccessLevel::Write).await;
    let changes = jmap.event(&marie, "changes", state(&second)).await;
    assert_eq!(kind(&changes), "cannotCalculateChanges", "{changes}");
    let revoke = AccessRevokeParams {
        calendar: "agenda".into(),
        grantee: "auth_identity:marie".into(),
    };
    jean.calendars.access_revoke(revoke).await.unwrap();
    for (method, arguments) in [
        ("get", asked),
        ("query", json!({})),
        ("changes", state(&second)),
    ] {
        let answer = jmap.event(&marie, method, arguments).await;
        assert_eq!(answer, json!({ "type": "accountNotFound" }), "{method}");
    }
}

#[tokio::test]
async fn pages_of_changes_lead_to_the_present() {
    let (_bench, jmap, jean, _marie, hand) = team(AccessLevel::Read).await;
    let start = jmap.event(&jean, "get", json!({ "ids": [] })).await;
    let mut made = Vec::new();
    for rank in 0..7 {
        made.push(create(&hand, visit(&format!("v{rank}"))).await);
    }
    let (mut since, mut seen) = (start["state"].clone(), Vec::new());
    loop {
        let asked = json!({ "sinceState": since, "maxChanges": 3 });
        let page = jmap.event(&jean, "changes", asked).await;
        let created = ids(&page["created"]);
        assert!(created.len() <= 3, "{page}");
        seen.extend(created);
        since = page["newState"].clone();
        // Une page coupée le dit toujours
        assert_eq!(
            page["hasMoreChanges"],
            json!(seen.len() < made.len()),
            "{page}"
        );
        if page["hasMoreChanges"] == false {
            break;
        }
    }
    seen.sort();
    made.sort();
    assert_eq!(seen, made);
    let now = jmap.event(&jean, "get", json!({ "ids": [] })).await;
    assert_eq!(now["state"], since);
    for wrong in ["", "2", "1.absent-1", "1-5"] {
        let asked = json!({ "sinceState": wrong });
        let answer = jmap.event(&jean, "changes", asked).await;
        assert_eq!(kind(&answer), "cannotCalculateChanges", "{wrong}");
    }
}

#[tokio::test]
async fn a_search_expands_sorts_and_bounds() {
    let (_bench, jmap, jean, _marie, hand) = team(AccessLevel::Read).await;
    let serie = create(&hand, series("serie")).await;
    let mut late = visit("tard");
    late["start"] = json!("2027-01-18T17:00:00");
    late["title"] = json!("Chantier");
    let late = create(&hand, late).await;
    let month = json!({ "after": "2027-01-12T00:00:00", "before": "2027-02-01T00:00:00" });
    let expanded = json!({
        "filter": month, "expandRecurrences": true, "timeZone": "Europe/Paris",
        "sort": [{ "property": "start", "isAscending": false }], "calculateTotal": true
    });
    let all = jmap.event(&jean, "query", expanded.clone()).await;
    let expected = [
        format!("{serie}_20270125T090000"),
        late.clone(),
        format!("{serie}_20270118T090000"),
    ];
    assert_eq!(ids(&all["ids"]), expected, "{all}");
    assert_eq!(all["total"], 3);
    let state = all["queryState"].as_str().unwrap();
    assert!(
        state.ends_with(&format!("~{}", database_version())),
        "{state}"
    );
    let mut page = expanded.clone();
    page["position"] = json!(1);
    page["limit"] = json!(1);
    let page = jmap.event(&jean, "query", page).await;
    assert_eq!(
        (ids(&page["ids"]), &page["position"]),
        (vec![late.clone()], &json!(1))
    );
    let whole = jmap.event(&jean, "query", json!({ "filter": month }));
    assert_eq!(ids(&whole.await["ids"]).len(), 2);

    let unchanged = json!({ "filter": { "title": "chantier" }, "sinceQueryState": state, "calculateTotal": true });
    let same = jmap.event(&jean, "queryChanges", unchanged.clone()).await;
    assert_eq!(
        (&same["total"], &same["added"]),
        (&json!(1), &json!([])),
        "{same}"
    );

    let texts: Vec<Value> = (0..33).map(|_| json!({ "text": "a" })).collect();
    for (asked, refused) in [
        (json!({ "expandRecurrences": true }), "invalidArguments"),
        (
            json!({ "expandRecurrences": true, "filter": { "after": "2027-01-01T00:00:00" } }),
            "invalidArguments",
        ),
        (
            json!({ "expandRecurrences": true, "filter": { "operator": "AND", "conditions": [month] } }),
            "invalidArguments",
        ),
        (
            json!({ "expandRecurrences": true, "filter": { "after": "2027-01-01T00:00:00", "before": "2029-01-01T00:00:00" } }),
            "expandDurationTooLarge",
        ),
        (
            json!({ "filter": { "after": "2027-01-01T00:00:00Z" } }),
            "invalidArguments",
        ),
        (json!({ "filter": { "inconnue": "a" } }), "invalidArguments"),
        (
            json!({ "filter": { "text": "a".repeat(1_025) } }),
            "unsupportedFilter",
        ),
        (
            json!({ "filter": { "operator": "OR", "conditions": texts } }),
            "unsupportedFilter",
        ),
        (
            json!({ "sort": [{ "property": "title" }] }),
            "unsupportedSort",
        ),
        (json!({ "timeZone": "Europe/Nulle" }), "invalidArguments"),
    ] {
        let answer = jmap.event(&jean, "query", asked.clone()).await;
        assert_eq!(kind(&answer), refused, "{asked} {answer}");
    }

    // Écrit depuis : la liste est à relire
    create(&hand, visit("autre")).await;
    let changed = jmap.event(&jean, "queryChanges", unchanged).await;
    assert_eq!(kind(&changed), "cannotCalculateChanges");
}

/// Un texte lourd ou une série sans fin arrêtent la requête, pas le nœud.
#[tokio::test]
async fn a_request_keeps_its_budget() {
    let (_bench, mut jmap, jean, _marie, hand) = team(AccessLevel::Read).await;
    let mut event = series("longue");
    event["recurrenceRule"] = json!({ "frequency": "daily" });
    let long = create(&hand, event).await;
    let read = jmap.event(
        &jean,
        "get",
        json!({ "ids": [format!("{long}_20300111T090000")] }),
    );
    let read = read.await;
    assert_eq!(read["list"][0]["start"], "2030-01-11T09:00:00", "{read}");

    // Chaque date a sa part de la description
    let mut event = series("lourde");
    event["recurrenceRule"] = json!({ "frequency": "daily" });
    // Plus long qu'une ligne du texte : refusé pour sa taille, pas une panne
    event["description"] = json!("é".repeat(40_000));
    let refused = hand.create(event.clone(), false).await;
    assert!(matches!(refused, Err(EventError::TooLarge)));
    event["description"] = json!("é".repeat(30_000));
    let heavy = create(&hand, event).await;
    let start: jiff::civil::Date = "2027-01-11".parse().unwrap();
    let dates = (0..500).map(|day| {
        let day = start + jiff::Span::new().days(day);
        format!("{heavy}_{}T090000", day.strftime("%Y%m%d"))
    });
    let dates: Vec<String> = dates.collect();
    let asked = json!({ "ids": dates });
    let answer = jmap.event(&jean, "get", asked.clone()).await;
    assert_eq!(kind(&answer), "requestTooLarge");
    // Sans elle dans la réponse, tout tient
    let mut titles = asked;
    titles["properties"] = json!(["title"]);
    let answer = jmap.event(&jean, "get", titles).await;
    assert_eq!(answer["list"].as_array().unwrap().len(), 500);

    jmap.memory = MIB;
    for (method, arguments) in [
        ("get", json!({ "ids": [heavy] })),
        ("get", json!({ "ids": null })),
        ("query", json!({})),
        ("changes", json!({ "sinceState": "1", "maxChanges": 5_000 })),
    ] {
        let answer = jmap.event(&jean, method, arguments).await;
        assert_eq!(kind(&answer), "requestTooLarge", "{method}");
    }
}

/// Une requête JMAP, connexion à la base comprise : ouverture des comptes, méthodes, réponse écrite.
/// `LYXAL_BASE=ws://127.0.0.1:8000` mesure un serveur, sur son propre moteur.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure, en version optimisée"]
async fn mesure_jmap() {
    let base = std::env::var("LYXAL_BASE").unwrap_or_else(|_| "mem://".to_string());
    let bench = bench_on(&base).await;
    let jean = bench.colleague("jean").await;
    let marie = bench.colleague("marie").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    // 3 400 événements d'une année, dont 14 séries
    let start: jiff::civil::DateTime = "2026-01-01T08:00:00".parse().unwrap();
    let events: String = (0..3_400_i64)
        .map(|rank| {
            let (hours, rule) = match rank {
                0..14 => (rank, "RRULE:FREQ=WEEKLY\r\n"),
                _ => (rank * 24 * 365 / 3_400, ""),
            };
            let at = start + jiff::Span::new().hours(hours);
            format!(
                "BEGIN:VEVENT\r\nUID:e{rank}\r\nDTSTAMP:20260101T000000Z\r\nDTSTART;TZID=Europe/Paris:{}\r\n\
                 DURATION:PT1H\r\n{rule}SUMMARY:Rendez-vous {rank}\r\n\
                 DESCRIPTION:Point sur le lot {rank}\\, avec les plans\r\nEND:VEVENT\r\n",
                at.strftime("%Y%m%dT%H%M%S")
            )
        })
        .collect();
    let file = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Essai//FR\r\n{events}END:VCALENDAR\r\n"
    );
    assert_eq!(
        import_now(&bench, &jean, file.as_bytes()).await.created,
        3_400
    );
    share(&jean, AccessLevel::Read).await;
    for number in 1..50 {
        let made = jean
            .send("MKCALENDAR", &format!("a{number}/"), &[], "")
            .await;
        assert_eq!(made.status, 201, "{}", made.body);
    }
    let jmap = Jmap::new(&bench);
    let state = jmap.event(&jean, "get", json!({ "ids": [] })).await["state"].clone();
    let query = |from: &str, until: &str| {
        json!(["CalendarEvent/query", {
            "accountId": "jean", "filter": { "after": from, "before": until }, "expandRecurrences": true,
            "timeZone": "Europe/Paris", "sort": [{ "property": "start" }]
        }, "0"])
    };
    let get = json!(["CalendarEvent/get", {
        "accountId": "jean", "#ids": { "resultOf": "0", "name": "CalendarEvent/query", "path": "/ids" }
    }, "1"]);
    let month = || query("2026-06-01T00:00:00", "2026-07-01T00:00:00");
    for (name, person, calls) in [
        (
            "ouverture des comptes",
            &jean,
            json!([["Core/echo", {}, "0"]]),
        ),
        ("mois, query et get", &jean, json!([month(), get])),
        (
            "mois, query et get, collègue",
            &marie,
            json!([month(), get]),
        ),
        (
            "année, query",
            &jean,
            json!([query("2026-01-01T00:00:00", "2027-01-01T00:00:00")]),
        ),
        (
            "changes, 50 agendas",
            &jean,
            json!([["CalendarEvent/changes", { "accountId": "jean", "sinceState": state }, "0"]]),
        ),
    ] {
        let mut times = Vec::new();
        let mut count = 0;
        for _ in 0..40 {
            let start = std::time::Instant::now();
            let answers = jmap.calls(person, calls.clone()).await;
            times.push(start.elapsed().as_millis());
            let last = answers.last().unwrap();
            assert!(last.get("type").is_none(), "{last}");
            let list = last.get("list").or(last.get("ids"));
            count = list.and_then(Value::as_array).map_or(0, Vec::len);
        }
        times.sort_unstable();
        println!(
            "{name} : {count} réponses, médiane {} ms, p95 {} ms",
            times[20], times[37]
        );
    }
}
