// SPDX-License-Identifier: AGPL-3.0-only

//! Tâches et notes de bout en bout (sous-lot 17a).

use crate::support::{bench, Person};

const OPEN: &str = r#"<C:prop-filter name="COMPLETED"><C:is-not-defined/></C:prop-filter><C:prop-filter name="STATUS"><C:text-match negate-condition="yes">CANCELLED</C:text-match></C:prop-filter>"#;

fn text(kind: &str, lines: &str) -> String {
    let uid = lines.split_once('\n').map_or(lines, |(uid, _)| uid);
    let rest = &lines[uid.len()..];
    format!("BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\nBEGIN:{kind}\nUID:{uid}\nDTSTAMP:20270101T000000Z{rest}\nEND:{kind}\nEND:VCALENDAR\n")
        .replace('\n', "\r\n")
}

async fn list(person: &Person, address: &str, kind: &str) {
    let body = format!("<C:mkcalendar xmlns=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><set><prop><C:supported-calendar-component-set><C:comp name=\"{kind}\"/></C:supported-calendar-component-set></prop></set></C:mkcalendar>");
    let xml = [("content-type", "application/xml")];
    let made = person.send("MKCALENDAR", address, &xml, &body).await;
    assert_eq!(made.status, 201, "{}", made.body);
}

/// Noms trouvés, triés, et réponse entière.
async fn find(
    person: &Person,
    address: &str,
    kind: &str,
    data: &str,
    filter: &str,
) -> (Vec<String>, String) {
    let body = format!("<C:calendar-query xmlns=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><prop><getetag/>{data}</prop><C:filter><C:comp-filter name=\"VCALENDAR\"><C:comp-filter name=\"{kind}\">{filter}</C:comp-filter></C:comp-filter></C:filter></C:calendar-query>");
    let headers = [("content-type", "application/xml"), ("depth", "1")];
    let reply = person.send("REPORT", address, &headers, &body).await;
    assert_eq!(reply.status, 207, "{}", reply.body);
    let mut names: Vec<_> = reply
        .body
        .split(".ics</d:href>")
        .filter_map(|part| Some(part.rsplit_once('/')?.1.to_string()))
        .collect();
    names.pop();
    names.sort();
    (names, reply.body)
}

fn range(start: &str, end: &str) -> String {
    format!("<C:time-range start=\"{start}T000000Z\" end=\"{end}T000000Z\"/>")
}

#[tokio::test]
async fn a_list_of_tasks_is_searched_by_period_and_state() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    list(&jean, "rappels/", "VTODO").await;
    for (name, lines) in [
        ("sans", "sans\nSUMMARY:Un jour"),
        ("due", "due\nDUE;VALUE=DATE:20270310"),
        (
            "faite",
            "faite\nCREATED:20270201T080000Z\nCOMPLETED:20270205T080000Z\nSTATUS:COMPLETED",
        ),
        ("duree", "duree\nDTSTART:20270309T080000Z\nDURATION:P2D"),
        ("annulee", "annulee\nDUE:20270501T080000Z\nSTATUS:CANCELLED"),
        ("etat", "etat\nDUE:20270601T080000Z\nSTATUS:NEEDS-ACTION"),
    ] {
        let made = jean
            .put(&format!("rappels/{name}.ics"), &text("VTODO", lines))
            .await;
        assert_eq!(made.status, 201, "{name} : {}", made.body);
    }
    let event = text("VEVENT", "e\nDTSTART:20270310T080000Z");
    assert_eq!(jean.put("rappels/e.ics", &event).await.status, 403);

    let march = find(
        &jean,
        "rappels/",
        "VTODO",
        "",
        &range("20270309", "20270312"),
    )
    .await;
    assert_eq!(march.0, ["due", "duree", "sans"]);
    let february = find(
        &jean,
        "rappels/",
        "VTODO",
        "",
        &range("20270204", "20270206"),
    )
    .await;
    assert_eq!(february.0, ["faite", "sans"]);
    let all = find(&jean, "rappels/", "VTODO", "", "").await;
    assert_eq!(all.0.len(), 6);
    let done =
        r#"<C:prop-filter name="STATUS"><C:text-match>COMPLETED</C:text-match></C:prop-filter>"#;
    assert_eq!(
        find(&jean, "rappels/", "VTODO", "", done).await.0,
        ["faite"]
    );
    // Tâches à faire, comme les demande la bibliothèque caldav : `STATUS` absent ne répond pas au critère
    assert_eq!(find(&jean, "rappels/", "VTODO", "", OPEN).await.0, ["etat"]);
    let open = r#"<C:prop-filter name="COMPLETED"><C:is-not-defined/></C:prop-filter>"#;
    assert_eq!(find(&jean, "rappels/", "VTODO", "", open).await.0.len(), 5);
}

#[tokio::test]
async fn one_date_of_a_repeated_task_is_completed() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let master = "BEGIN:VTODO\nUID:r\nDTSTAMP:20270101T000000Z\nSUMMARY:Poubelles\nDTSTART:20270301T070000Z\nDUE:20270301T080000Z\nRRULE:FREQ=WEEKLY\nEND:VTODO\n";
    let done = "BEGIN:VTODO\nUID:r\nDTSTAMP:20270101T000000Z\nRECURRENCE-ID:20270308T070000Z\nSUMMARY:Poubelles\nDTSTART:20270308T070000Z\nDUE:20270308T080000Z\nSTATUS:COMPLETED\nCOMPLETED:20270308T073000Z\nEND:VTODO\n";
    let whole = |parts: &str| {
        format!("BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\n{parts}END:VCALENDAR\n")
            .replace('\n', "\r\n")
    };
    assert_eq!(jean.put("agenda/r.ics", &whole(master)).await.status, 201);
    let both = whole(&format!("{master}{done}"));
    assert_eq!(jean.put("agenda/r.ics", &both).await.status, 204);
    assert_eq!(jean.send("GET", "agenda/r.ics", &[], "").await.body, both);

    let expand = r#"<C:calendar-data><C:expand start="20270301T000000Z" end="20270316T000000Z"/></C:calendar-data>"#;
    let two = range("20270301", "20270316");
    let (names, body) = find(&jean, "agenda/", "VTODO", expand, &two).await;
    assert_eq!(names, ["r"]);
    assert_eq!(body.matches("BEGIN:VTODO").count(), 3, "{body}");
    assert_eq!(body.matches("STATUS:COMPLETED").count(), 1, "{body}");
    for due in ["20270301T080000Z", "20270308T080000Z", "20270315T080000Z"] {
        assert!(body.contains(&format!("DUE:{due}")), "{due} : {body}");
    }
    let far = find(
        &jean,
        "agenda/",
        "VTODO",
        "",
        &range("20350101", "20350110"),
    )
    .await;
    assert_eq!(far.0, ["r"]);
    let between = find(
        &jean,
        "agenda/",
        "VTODO",
        "",
        &range("20270302", "20270303"),
    )
    .await;
    assert!(between.0.is_empty());
}

#[tokio::test]
async fn notes_are_found_on_their_day() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    list(&jean, "notes/", "VJOURNAL").await;
    for (name, lines) in [
        (
            "jour",
            "jour\nDTSTART;VALUE=DATE:20270310\nSUMMARY:Chantier",
        ),
        ("instant", "instant\nDTSTART:20270312T100000Z"),
        ("libre", "libre\nSUMMARY:Sans date"),
    ] {
        let made = jean
            .put(&format!("notes/{name}.ics"), &text("VJOURNAL", lines))
            .await;
        assert_eq!(made.status, 201, "{name} : {}", made.body);
    }
    for (start, end, names) in [
        ("20270310", "20270311", vec!["jour"]),
        ("20270309", "20270313", vec!["instant", "jour"]),
        ("20270311", "20270312", vec![]),
    ] {
        let found = find(&jean, "notes/", "VJOURNAL", "", &range(start, end)).await;
        assert_eq!(found.0, names, "{start}");
    }
    let all = find(&jean, "notes/", "VJOURNAL", "", "").await;
    assert_eq!(all.0, ["instant", "jour", "libre"]);
}
