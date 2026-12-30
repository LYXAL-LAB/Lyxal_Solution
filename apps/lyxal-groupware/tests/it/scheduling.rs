// SPDX-License-Identifier: AGPL-3.0-only

//! Réunions entre collègues dans l'hôte : cas de planification de CalDAVTester
//! (`scripts/tests/CalDAV/implicit*.xml`, Apache-2.0), transposés. Jean organise, Paul est invité.

use crate::imip::{meeting, Person, Site, JEAN};

const PAUL: &str = "paul@alpha.test";

async fn team(name: &str) -> (Site, Person, Person) {
    let site = Site::start(name).await;
    let paul = Person::new(&site, name, "paul", "alpha").await;
    let jean = site.jean();
    (site, jean, paul)
}

fn invitation(status: &str) -> String {
    let text = meeting("chantier", JEAN, &[("ACCEPTED", JEAN), (status, PAUL)]);
    text.replace(
        "DTSTART:20270110T090000Z\r\n",
        "DTSTART:20270110T090000Z\r\nDTEND:20270110T100000Z\r\nSEQUENCE:0\r\n",
    )
}

fn weekly() -> String {
    invitation("NEEDS-ACTION").replace("SEQUENCE:0", "RRULE:FREQ=WEEKLY;COUNT=10\r\nSEQUENCE:0")
}

fn path(person: &Person) -> String {
    format!("{}chantier.ics", person.agenda)
}

/// Jean enregistre `text`, et Paul reçoit ce qu'il doit recevoir.
async fn saved(site: &Site, jean: &Person, text: &str) {
    let done = jean.put(&path(jean), text).await;
    assert!(
        matches!(done.status, 201 | 204),
        "{} {}",
        done.status,
        done.body
    );
    site.quiet().await;
}

fn line<'a>(text: &'a str, start: &str) -> Option<&'a str> {
    text.lines().find(|line| line.starts_with(start))
}

/// `PARTSTAT` de Paul.
fn answer(text: &str) -> &str {
    let mut lines = text.lines();
    let found = lines.find(|line| line.starts_with("ATTENDEE") && line.contains(PAUL));
    let found = found.unwrap().split_once("PARTSTAT=").unwrap().1;
    found.split([';', ':']).next().unwrap()
}

/// `implicitpartstatchange.xml` et `implicitsequence.xml`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_server_asks_and_the_guest_answers() {
    let (site, jean, paul) = team("scheduling_answers").await;
    // Jean ne répond pas pour Paul
    saved(&site, &jean, &invitation("ACCEPTED")).await;
    let copy = paul.only().await;
    assert_eq!(answer(&jean.read(&path(&jean)).await), "NEEDS-ACTION");
    let theirs = paul.read(&copy).await;
    assert_eq!(answer(&theirs), "NEEDS-ACTION");
    assert_eq!(paul.arrived("REQUEST").await.len(), 1);

    let yes = theirs.replace("PARTSTAT=NEEDS-ACTION", "PARTSTAT=ACCEPTED");
    assert_eq!(paul.put(&copy, &yes).await.status, 204);
    site.quiet().await;
    let mine = jean.read(&path(&jean)).await;
    assert_eq!(answer(&mine), "ACCEPTED");
    assert!(mine.contains("SCHEDULE-STATUS=2.0"), "{mine}");
    assert_eq!(jean.arrived("REPLY").await.len(), 1);

    // Nouveau titre : la réponse reste ; nouvelle heure, sans monter SEQUENCE : tout est redemandé
    let renamed = mine.replace("Réunion chantier", "Toiture");
    saved(&site, &jean, &renamed).await;
    assert_eq!(answer(&paul.read(&copy).await), "ACCEPTED");
    let moved = renamed
        .replace("20270110T1", "20270111T1")
        .replace("20270110T0", "20270111T0");
    saved(&site, &jean, &moved).await;
    for text in [jean.read(&path(&jean)).await, paul.read(&copy).await] {
        assert_eq!(answer(&text), "NEEDS-ACTION");
        assert_eq!(line(&text, "SEQUENCE"), Some("SEQUENCE:1"));
    }
    // Un logiciel qui n'a pas relu renvoie l'ancienne SEQUENCE
    let count = paul.arrived("REQUEST").await.len();
    saved(
        &site,
        &jean,
        &moved.replace(
            "PARTSTAT=ACCEPTED;SCHEDULE",
            "PARTSTAT=NEEDS-ACTION;SCHEDULE",
        ),
    )
    .await;
    let mine = jean.read(&path(&jean)).await;
    assert_eq!(line(&mine, "SEQUENCE"), Some("SEQUENCE:1"));
    assert_eq!(paul.arrived("REQUEST").await.len(), count);

    // Supprimée, puis créée de nouveau avec le même UID et une SEQUENCE plus basse
    assert_eq!(jean.ask("DELETE", &path(&jean), "", "").await.status, 204);
    site.quiet().await;
    assert!(paul.read(&copy).await.contains("STATUS:CANCELLED"));
    tokio::time::sleep(std::time::Duration::from_millis(1_100)).await;
    saved(
        &site,
        &jean,
        &invitation("NEEDS-ACTION").replace("SUMMARY:", "SUMMARY:Encore "),
    )
    .await;
    let back = paul.read(&copy).await;
    assert!(
        back.contains("SUMMARY:Encore") && !back.contains("CANCELLED"),
        "{back}"
    );
    site.stop().await;
}

/// `implicitcancels.xml`, `impliciterrors.xml` (« Two EXDATEs », organisateur retiré) et
/// `implicitdeletecalendar.xml`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_is_cancelled_is_cancelled_for_the_guest() {
    let (site, jean, paul) = team("scheduling_cancels").await;
    saved(&site, &jean, &weekly()).await;
    let copy = paul.only().await;
    // Une date, puis une autre, puis les mêmes dans l'autre ordre
    let without = |dates: &str| weekly().replace("RRULE", &format!("EXDATE:{dates}\r\nRRULE"));
    for (dates, count) in [
        ("20270117T090000Z", 1),
        ("20270117T090000Z,20270124T090000Z", 2),
        ("20270124T090000Z,20270117T090000Z", 2),
    ] {
        saved(&site, &jean, &without(dates)).await;
        let theirs = paul.read(&copy).await;
        assert!(
            theirs.contains(dates.split(',').next().unwrap()),
            "{theirs}"
        );
        assert_eq!(paul.arrived("REQUEST").await.len(), 1 + count, "{dates}");
    }

    // Paul retiré en même temps que l'heure change : annulée à l'heure qu'il connaît
    let alone = meeting(
        "chantier",
        JEAN,
        &[("ACCEPTED", JEAN), ("NEEDS-ACTION", "autre@ailleurs.test")],
    );
    saved(&site, &jean, &alone.replace("T090000Z", "T150000Z")).await;
    let theirs = paul.read(&copy).await;
    assert!(
        theirs.contains("STATUS:CANCELLED") && theirs.contains("DTSTART:20270110T090000Z"),
        "{theirs}"
    );
    // Il l'efface : personne n'est prévenu
    let replies = jean.arrived("REPLY").await.len();
    assert_eq!(paul.ask("DELETE", &copy, "", "").await.status, 204);
    site.quiet().await;
    assert_eq!(jean.arrived("REPLY").await.len(), replies);

    // Marquée annulée ; puis une réunion qui n'en est plus une
    saved(&site, &jean, &invitation("NEEDS-ACTION")).await;
    let copy = paul.only().await;
    let marked = invitation("NEEDS-ACTION").replace("SEQUENCE:0", "SEQUENCE:0\r\nSTATUS:CANCELLED");
    saved(&site, &jean, &marked).await;
    assert!(paul.read(&copy).await.contains("STATUS:CANCELLED"));
    paul.ask("DELETE", &copy, "", "").await;
    saved(&site, &jean, &invitation("NEEDS-ACTION")).await;
    let copy = paul.only().await;
    let private: String = invitation("NEEDS-ACTION")
        .split_inclusive("\r\n")
        .filter(|line| !line.starts_with("ORGANIZER") && !line.starts_with("ATTENDEE"))
        .collect();
    saved(&site, &jean, &private).await;
    assert!(paul.read(&copy).await.contains("STATUS:CANCELLED"));
    paul.ask("DELETE", &copy, "", "").await;

    // Tout l'agenda supprimé : les réunions à venir sont annulées, pas celles d'avant
    saved(&site, &jean, &invitation("NEEDS-ACTION")).await;
    let old = meeting("ancienne", JEAN, &[("NEEDS-ACTION", PAUL)]).replace("20270110", "20200110");
    site.put("ancienne", &old).await;
    let own = meeting("chez-paul", PAUL, &[("NEEDS-ACTION", JEAN)]);
    let theirs = format!("{}chez-paul.ics", paul.agenda);
    assert_eq!(paul.put(&theirs, &own).await.status, 201);
    site.quiet().await;
    assert_eq!(jean.members(&jean.agenda).await.len(), 3);
    assert_eq!(paul.members(&paul.agenda).await.len(), 3);
    assert_eq!(jean.ask("DELETE", &jean.agenda, "", "").await.status, 204);
    site.quiet().await;
    assert_eq!(
        jean.ask("PROPFIND", &jean.agenda, "Depth: 0\r\n", "")
            .await
            .status,
        404
    );
    for one in paul.members(&paul.agenda).await {
        let text = paul.read(&one).await;
        let expected = text.contains("UID:chantier");
        assert_eq!(text.contains("STATUS:CANCELLED"), expected, "{text}");
        // Jean, invité, a refusé en partant
        assert_eq!(text.contains("PARTSTAT=DECLINED"), one == theirs, "{text}");
    }
    site.stop().await;
}

/// `implicitattendeedelete.xml`, `implicitscheduleagent.xml` et `impliciterrors.xml`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_guest_may_leave_and_software_may_write_itself() {
    let (site, jean, paul) = team("scheduling_leaves").await;
    saved(&site, &jean, &invitation("NEEDS-ACTION")).await;
    let copy = paul.only().await;
    let no = paul
        .read(&copy)
        .await
        .replace("PARTSTAT=NEEDS-ACTION", "PARTSTAT=DECLINED");
    paul.put(&copy, &no).await;
    site.quiet().await;
    assert_eq!(answer(&jean.read(&path(&jean)).await), "DECLINED");
    // Déjà refusée : l'effacer ne dit rien de plus
    paul.ask("DELETE", &copy, "", "").await;
    site.quiet().await;
    assert_eq!(jean.arrived("REPLY").await.len(), 1);
    // Une nouvelle heure la lui propose de nouveau
    let mine = jean.read(&path(&jean)).await;
    saved(&site, &jean, &mine.replace("T090000Z", "T080000Z")).await;
    let copy = paul.only().await;
    assert_eq!(answer(&paul.read(&copy).await), "NEEDS-ACTION");
    // Effacée sans répondre d'abord : refusée
    paul.ask("DELETE", &copy, "", "").await;
    site.quiet().await;
    assert_eq!(answer(&jean.read(&path(&jean)).await), "DECLINED");
    assert_eq!(jean.ask("DELETE", &path(&jean), "", "").await.status, 204);
    site.quiet().await;

    // Jean écrit lui-même à Paul, puis laisse faire le serveur, puis reprend la main
    let agent = |agent: &str| {
        invitation("NEEDS-ACTION").replace(
            &format!(":mailto:{PAUL}"),
            &format!("{agent}:mailto:{PAUL}"),
        )
    };
    let count = paul.arrived("REQUEST").await.len();
    saved(&site, &jean, &agent(";SCHEDULE-AGENT=CLIENT")).await;
    assert!(paul.members(&paul.agenda).await.is_empty());
    assert!(!jean.read(&path(&jean)).await.contains("SCHEDULE-STATUS"));
    saved(&site, &jean, &agent("")).await;
    let copy = paul.only().await;
    assert_eq!(paul.arrived("REQUEST").await.len(), count + 1);
    saved(&site, &jean, &agent(";SCHEDULE-AGENT=NONE")).await;
    assert!(paul.read(&copy).await.contains("STATUS:CANCELLED"));
    paul.ask("DELETE", &copy, "", "").await;
    site.quiet().await;

    // Paul gère sa réponse avec un organisateur que son logiciel prévient
    let own = meeting("ailleurs", JEAN, &[("ACCEPTED", PAUL)]);
    let own = own.replace("ORGANIZER:", "ORGANIZER;SCHEDULE-AGENT=CLIENT:");
    let theirs = format!("{}ailleurs.ics", paul.agenda);
    let count = jean.arrived("REPLY").await.len();
    assert_eq!(paul.put(&theirs, &own).await.status, 201);
    assert_eq!(paul.ask("DELETE", &theirs, "", "").await.status, 204);
    site.quiet().await;
    assert_eq!(jean.arrived("REPLY").await.len(), count);

    // Une réunion à deux organisateurs est refusée ; un organisateur ne se remplace pas
    let two = weekly().replace(
        "END:VCALENDAR",
        &format!("BEGIN:VEVENT\r\nUID:chantier\r\nDTSTAMP:20270101T000000Z\r\nRECURRENCE-ID:20270117T090000Z\r\nDTSTART:20270117T100000Z\r\nORGANIZER:mailto:{PAUL}\r\nATTENDEE:mailto:{JEAN}\r\nEND:VEVENT\r\nEND:VCALENDAR"),
    );
    let other = invitation("NEEDS-ACTION").replace(
        &format!("ORGANIZER:mailto:{JEAN}"),
        &format!("ORGANIZER:mailto:{PAUL}"),
    );
    for text in [two, other] {
        let refused = jean.put(&path(&jean), &text).await;
        assert_eq!(refused.status, 403, "{}", refused.body);
        assert!(
            refused.body.contains("same-organizer-in-all-components"),
            "{}",
            refused.body
        );
    }
    site.stop().await;
}
