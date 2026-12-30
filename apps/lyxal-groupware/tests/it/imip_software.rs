// SPDX-License-Identifier: AGPL-3.0-only

//! Courriers d'agenda à la forme de logiciels réels, dans les deux sens. Personnes, titres et
//! identifiants fictifs ; formes prises dans des sources publiques :
//!
//! * Exchange et Outlook.com : `request_outlook_com.txt` (nextcloud/mail, `tests/data/imip`) et
//!   `outlook-test-invite.eml` (comm-central, `calendar/test/browser/invitations/data`) ;
//! * Outlook, réponse et contre-proposition : [MS-OXCICAL] §3.3.2, §2.1.3.1.1.20.59 et .60,
//!   [MS-STANOICAL] §2.2.118 et §2.2.122 (pas d'`ORGANIZER`) ;
//! * Gmail : `meet-meeting-invite.eml` (comm-central, même dossier) ;
//! * Thunderbird : `calendar/itip/CalItipEmailTransport.sys.mjs`, `_createTempImipFile` ;
//! * Apple : iCalendar de `DeliverNewEventTest.php` (sabre-io/dav) et `BrokerUpdateEventTest.php`
//!   (sabre-io/vobject) ; ses parties MIME ne sont pas publiées, celles d'ici sont les plus simples.

use base64::{engine::general_purpose::STANDARD, Engine};

use crate::imip::{calendar, Person, CLIENT, JEAN};
use crate::imip_received::Post;

/// `VTIMEZONE` d'Exchange : nom Windows, règles depuis 1601.
const ROMANCE: &str = "BEGIN:VTIMEZONE\r\nTZID:Romance Standard Time\r\nBEGIN:STANDARD\r\nDTSTART:16010101T030000\r\nTZOFFSETFROM:+0200\r\nTZOFFSETTO:+0100\r\nRRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=-1SU;BYMONTH=10\r\nEND:STANDARD\r\nBEGIN:DAYLIGHT\r\nDTSTART:16010101T020000\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0200\r\nRRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=-1SU;BYMONTH=3\r\nEND:DAYLIGHT\r\nEND:VTIMEZONE\r\n";
/// Celui d'Apple : nom IANA, règles depuis 1996.
const PARIS: &str = "BEGIN:VTIMEZONE\r\nTZID:Europe/Paris\r\nBEGIN:DAYLIGHT\r\nTZOFFSETFROM:+0100\r\nRRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU\r\nDTSTART:19960331T020000\r\nTZNAME:CEST\r\nTZOFFSETTO:+0200\r\nEND:DAYLIGHT\r\nBEGIN:STANDARD\r\nTZOFFSETFROM:+0200\r\nRRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU\r\nDTSTART:19961027T030000\r\nTZNAME:CET\r\nTZOFFSETTO:+0100\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n";
/// `UID` d'Outlook, plié comme Exchange le plie.
const OUTLOOK_UID: &str = "040000008200E00074C5B7101A82E0080000000010C4F838346AC801000000000000000\r\n 0100000002009EB53F098B249AD66CBE6BB3B8B99";

fn encoded(text: &str) -> String {
    let body = STANDARD.encode(text);
    let lines = body.as_bytes().chunks(76);
    let lines = lines.map(|line| std::str::from_utf8(line).unwrap().to_string() + "\r\n");
    lines.collect()
}

fn head(subject: &str, id: &str) -> String {
    format!("From: Marge Client <{CLIENT}>\r\nTo: {JEAN}\r\nSubject: {subject}\r\nDate: Mon, 4 Jan 2027 09:00:00 +0000\r\nMessage-ID: <{id}@ailleurs.test>\r\n")
}

/// Exchange : trois parties, texte et HTML en ISO-8859-1, agenda en Base64.
fn exchange(subject: &str, id: &str, method: &str, text: &str) -> String {
    let mark = format!("_000_{id}EURP190MB0540EURP_");
    format!(
        "{}Accept-Language: fr-FR, en-US\r\nContent-Language: fr-FR\r\nX-MS-Has-Attach:\r\nContent-Type: multipart/alternative;\r\n\tboundary=\"{mark}\"\r\nMIME-Version: 1.0\r\n\r\n\
         --{mark}\r\nContent-Type: text/plain; charset=\"iso-8859-1\"\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nR=E9union de chantier\r\n\r\n\
         --{mark}\r\nContent-Type: text/html; charset=\"iso-8859-1\"\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n<html>\r\n<body dir=3D\"ltr\">R=E9union de chantier</body>\r\n</html>\r\n\r\n\
         --{mark}\r\nContent-Type: text/calendar; charset=\"utf-8\"; method={method}\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n--{mark}--\r\n",
        head(subject, id),
        encoded(text)
    )
}

/// Gmail : l'agenda dans l'alternative en quoted-printable, puis joint en Base64.
fn gmail(id: &str, method: &str, text: &str) -> String {
    let quoted = text.replace('=', "=3D").replace('é', "=C3=A9");
    format!(
        "{}Content-Type: multipart/mixed; boundary=\"000000000000{id}6205\"\r\nMIME-Version: 1.0\r\n\r\n\
         --000000000000{id}6205\r\nContent-Type: multipart/alternative; boundary=\"000000000000{id}6005\"\r\n\r\n\
         --000000000000{id}6005\r\nContent-Type: text/plain; charset=\"UTF-8\"; format=flowed; delsp=yes\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n\
         --000000000000{id}6005\r\nContent-Type: text/html; charset=\"UTF-8\"\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n<p>R=C3=A9union</p>\r\n\
         --000000000000{id}6005\r\nContent-Type: text/calendar; charset=\"UTF-8\"; method={method}\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n{quoted}\r\n\
         --000000000000{id}6005--\r\n\
         --000000000000{id}6205\r\nContent-Type: application/ics; name=\"invite.ics\"\r\nContent-Disposition: attachment; filename=\"invite.ics\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n--000000000000{id}6205--\r\n",
        head("Invitation: Reunion", id),
        encoded("Réunion"),
        encoded(text)
    )
}

/// Thunderbird : en 8 bits, ces séparateurs-là, deux lignes vides après l'en-tête.
fn thunderbird(id: &str, method: &str, text: &str) -> String {
    format!(
        "{}MIME-Version: 1.0\r\nContent-type: multipart/mixed; boundary=\"Boundary_(ID_qyG4ZdjoAsiZ+Jo19dCbWQ)\"\r\n\r\n\r\n\
         --Boundary_(ID_qyG4ZdjoAsiZ+Jo19dCbWQ)\r\nContent-type: multipart/alternative;\r\n boundary=\"Boundary_(ID_ryU4ZdJoASiZ+Jo21dCbwA)\"\r\n\r\n\r\n\
         --Boundary_(ID_ryU4ZdJoASiZ+Jo21dCbwA)\r\nContent-type: text/plain; charset=UTF-8\r\nContent-transfer-encoding: 8BIT\r\n\r\nRéunion\r\n\r\n\r\n\
         --Boundary_(ID_ryU4ZdJoASiZ+Jo21dCbwA)\r\nContent-type: text/calendar; method={method}; charset=UTF-8\r\nContent-transfer-encoding: 8BIT\r\n\r\n{text}\r\n\r\n\
         --Boundary_(ID_ryU4ZdJoASiZ+Jo21dCbwA)--\r\n\r\n\
         --Boundary_(ID_qyG4ZdjoAsiZ+Jo19dCbWQ)\r\nContent-type: application/ics; name=invite.ics\r\nContent-transfer-encoding: 8BIT\r\nContent-disposition: attachment; filename=invite.ics\r\n\r\n{text}\r\n\r\n\
         --Boundary_(ID_qyG4ZdjoAsiZ+Jo19dCbWQ)--\r\n",
        head("Invitation : Reunion", id)
    )
}

/// Apple : l'agenda seul à côté du texte.
fn apple(id: &str, method: &str, text: &str) -> String {
    format!(
        "{}Content-Type: multipart/alternative; boundary=\"Apple-Mail={id}\"\r\nMIME-Version: 1.0\r\n\r\n--Apple-Mail={id}\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nInvitation\r\n--Apple-Mail={id}\r\nContent-Type: text/calendar; charset=utf-8; method={method}\r\nContent-Transfer-Encoding: base64\r\n\r\n{}--Apple-Mail={id}--\r\n",
        head("Reunion", id),
        encoded(text)
    )
}

fn invitations() -> [(&'static str, String, &'static str); 4] {
    let outlook = format!(
        "BEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nPRODID:Microsoft Exchange Server 2010\r\nVERSION:2.0\r\n{ROMANCE}BEGIN:VEVENT\r\nORGANIZER;CN=Marge Client:mailto:{CLIENT}\r\nATTENDEE;ROLE=REQ-PARTICIPANT;PARTSTAT=NEEDS-ACTION;RSVP=TRUE;CN=Jean \r\n Martin:mailto:{JEAN}\r\nDESCRIPTION;LANGUAGE=fr-FR:Ordre du jour\\, plans\\n\r\nUID:{OUTLOOK_UID}\r\nSUMMARY;LANGUAGE=fr-FR:Réunion de chantier\r\nDTSTART;TZID=Romance Standard Time:20270112T100000\r\nDTEND;TZID=Romance Standard Time:20270112T110000\r\nCLASS:PUBLIC\r\nPRIORITY:5\r\nDTSTAMP:20270104T090000Z\r\nTRANSP:OPAQUE\r\nSTATUS:CONFIRMED\r\nSEQUENCE:0\r\nLOCATION;LANGUAGE=fr-FR:Baraque\r\nX-MICROSOFT-CDO-APPT-SEQUENCE:0\r\nX-MICROSOFT-CDO-OWNERAPPTID:-720128027\r\nX-MICROSOFT-CDO-BUSYSTATUS:TENTATIVE\r\nX-MICROSOFT-CDO-INTENDEDSTATUS:BUSY\r\nX-MICROSOFT-CDO-ALLDAYEVENT:FALSE\r\nX-MICROSOFT-CDO-IMPORTANCE:1\r\nX-MICROSOFT-CDO-INSTTYPE:0\r\nX-MICROSOFT-DONOTFORWARDMEETING:FALSE\r\nX-MICROSOFT-DISALLOW-COUNTER:FALSE\r\nX-MICROSOFT-LOCATIONS:[]\r\nBEGIN:VALARM\r\nDESCRIPTION:REMINDER\r\nTRIGGER;RELATED=START:-PT15M\r\nACTION:DISPLAY\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    let google = format!(
        "BEGIN:VCALENDAR\r\nPRODID:-//Google Inc//Google Calendar 70.9054//EN\r\nVERSION:2.0\r\nCALSCALE:GREGORIAN\r\nMETHOD:REQUEST\r\nBEGIN:VEVENT\r\nDTSTART:20270113T090000Z\r\nDTEND:20270113T100000Z\r\nDTSTAMP:20270104T091220Z\r\nORGANIZER;CN=Marge:mailto:{CLIENT}\r\nUID:65m17hsdolmotv3kvmrtg40ont@google.com\r\nATTENDEE;CUTYPE=INDIVIDUAL;ROLE=REQ-PARTICIPANT;PARTSTAT=ACCEPTED;RSVP=TRUE\r\n ;CN=Marge;X-NUM-GUESTS=0:mailto:{CLIENT}\r\nATTENDEE;CUTYPE=INDIVIDUAL;ROLE=REQ-PARTICIPANT;PARTSTAT=NEEDS-ACTION;RSVP=\r\n TRUE;CN={JEAN};X-NUM-GUESTS=0:mailto:{JEAN}\r\nX-MICROSOFT-CDO-OWNERAPPTID:-410050292\r\nCREATED:20270104T091220Z\r\nDESCRIPTION:Essai. <b>Gras</b>.&nbsp\\;<br>\\n\\n-::~:~::~:~:~::-\r\nLAST-MODIFIED:20270104T091220Z\r\nLOCATION:\r\nSEQUENCE:0\r\nSTATUS:CONFIRMED\r\nSUMMARY:Réunion Google\r\nTRANSP:OPAQUE\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    let mozilla = format!(
        "BEGIN:VCALENDAR\r\nPRODID:-//Mozilla.org/NONSGML Mozilla Calendar V1.1//EN\r\nVERSION:2.0\r\nMETHOD:REQUEST\r\n{PARIS}BEGIN:VEVENT\r\nCREATED:20270104T090000Z\r\nLAST-MODIFIED:20270104T090000Z\r\nDTSTAMP:20270104T090000Z\r\nUID:0c1ea2f0-6a0e-4f0e-8d5b-7d6d1a2f3b4c\r\nSUMMARY:Réunion Thunderbird\r\nORGANIZER;CN=Marge Client;PARTSTAT=ACCEPTED;ROLE=CHAIR:mailto:{CLIENT}\r\nATTENDEE;RSVP=TRUE;PARTSTAT=NEEDS-ACTION;ROLE=REQ-PARTICIPANT:mailto:{JEAN}\r\nDTSTART;TZID=Europe/Paris:20270114T100000\r\nDTEND;TZID=Europe/Paris:20270114T110000\r\nTRANSP:OPAQUE\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    let mac = format!(
        "BEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nVERSION:2.0\r\nPRODID:-//Apple Inc.//Mac OS X 10.10.1//EN\r\nCALSCALE:GREGORIAN\r\n{PARIS}BEGIN:VEVENT\r\nCREATED:20270104T090000Z\r\nUID:AADC6438-18CF-4B52-8DD2-EF9AD75ADE83\r\nDTEND;TZID=Europe/Paris:20270115T110000\r\nTRANSP:OPAQUE\r\nATTENDEE;CN=\"Marge Client\";CUTYPE=INDIVIDUAL;PARTSTAT=ACCEPTED:mailto:{CLIENT}\r\nATTENDEE;CN=\"Jean Martin\";CUTYPE=INDIVIDUAL;EMAIL=\"{JEAN}\";\r\n PARTSTAT=NEEDS-ACTION;ROLE=REQ-PARTICIPANT;RSVP=TRUE:mailto:{JEAN}\r\nSUMMARY:Réunion Apple\r\nDTSTART;TZID=Europe/Paris:20270115T100000\r\nDTSTAMP:20270104T090422Z\r\nORGANIZER;CN=\"Marge Client\":mailto:{CLIENT}\r\nSEQUENCE:4\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    [
        (
            "20270112",
            exchange("Reunion", "HE1", "REQUEST", &outlook),
            "SUMMARY;LANGUAGE=fr-FR:Réunion de chantier",
        ),
        (
            "20270113",
            gmail("8c6d", "REQUEST", &google),
            "SUMMARY:Réunion Google",
        ),
        (
            "20270114",
            thunderbird("tb1", "REQUEST", &mozilla),
            "SUMMARY:Réunion Thunderbird",
        ),
        (
            "20270115",
            apple("A1B2", "REQUEST", &mac),
            "SUMMARY:Réunion Apple",
        ),
    ]
}

/// Adresses de ce que Jean a entre ces deux heures UTC.
async fn between(jean: &Person, from: &str, until: &str) -> Vec<String> {
    let body = format!("<c:calendar-query xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:prop><d:getetag/></d:prop><c:filter><c:comp-filter name=\"VCALENDAR\"><c:comp-filter name=\"VEVENT\"><c:time-range start=\"{from}\" end=\"{until}\"/></c:comp-filter></c:comp-filter></c:filter></c:calendar-query>");
    let headers = "Depth: 1\r\nContent-Type: application/xml\r\n";
    let reply = jean.ask("REPORT", &jean.agenda, headers, &body).await;
    assert_eq!(reply.status, 207, "{}", reply.body);
    let paths = reply
        .body
        .split("href>")
        .filter(|one| one.contains(".ics</"));
    paths
        .map(|one| one.split("</").next().unwrap().to_string())
        .collect()
}

/// Leurs invitations entrent à la bonne heure, et nos réponses disent ce qu'ils attendent.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn invitations_of_real_software_are_understood_and_answered() {
    let post = Post::start("software_requests").await;
    let jean = post.site.jean();
    for (n, (day, message, title)) in invitations().into_iter().enumerate() {
        post.give(CLIENT, &message).await;
        // 10 h à Paris : 9 h UTC, quel que soit le nom du fuseau
        let early = between(&jean, &format!("{day}T080000Z"), &format!("{day}T090000Z")).await;
        assert!(early.is_empty(), "{title}");
        let [path] =
            &between(&jean, &format!("{day}T090000Z"), &format!("{day}T091500Z")).await[..]
        else {
            panic!("{title} : introuvable à son heure");
        };
        let text = jean.read(path).await;
        assert!(
            text.contains(title) && !text.contains("BEGIN:VALARM"),
            "{text}"
        );

        let line = |text: &str, start: &str| {
            let mut lines = text.lines();
            lines
                .find(|line| line.starts_with(start))
                .map(str::to_string)
        };
        let yes = text.replace("PARTSTAT=NEEDS-ACTION", "PARTSTAT=ACCEPTED");
        assert_eq!(jean.put(path, &yes).await.status, 204);
        let messages = post.site.messages(n + 1).await;
        let (_, to, raw) = &messages[n];
        assert!(to == CLIENT && raw.contains("text/calendar; method=REPLY; charset=UTF-8"));
        let reply = calendar(raw);
        assert!(reply.contains("METHOD:REPLY"));
        for one in ["UID:", "DTSTART", "SUMMARY"] {
            assert_eq!(line(&reply, one), line(&text, one), "{one} : {reply}");
        }
        assert_eq!(reply.matches("ATTENDEE").count(), 1);
        assert!(reply.contains("PARTSTAT=ACCEPTED") && reply.contains(&format!("mailto:{JEAN}")));
        assert!(line(&reply, "ORGANIZER").unwrap().ends_with(CLIENT));
        if let Some((_, zone)) = line(&text, "DTSTART;TZID=")
            .as_deref()
            .and_then(|one| one.split_once('='))
        {
            let zone = zone.split(':').next().unwrap();
            assert!(reply.contains(&format!("TZID:{zone}")), "{reply}");
        }
    }
    post.site.stop().await;
}

/// Leurs réponses, contre-propositions, refus et annulations.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn answers_of_real_software_are_understood() {
    let post = Post::start("software_answers").await;
    let jean = post.site.jean();
    let uid = OUTLOOK_UID.replace("\r\n ", "");
    let mine = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Essai//FR\r\n{PARIS}BEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20270104T090000Z\r\nDTSTART;TZID=Europe/Paris:20270112T100000\r\nDTEND;TZID=Europe/Paris:20270112T110000\r\nSEQUENCE:0\r\nSUMMARY:Réunion de chantier\r\nORGANIZER:mailto:{JEAN}\r\nATTENDEE;PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:{CLIENT}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n");
    post.site.put("sortie", &mine).await;
    let messages = post.site.messages(1).await;
    assert!(calendar(&messages[0].2).contains(&format!("UID:{uid}")));

    // Outlook n'écrit pas ORGANIZER, et son heure est en UTC
    let outlook = |method: &str, more: &str| {
        let text = format!("BEGIN:VCALENDAR\r\nPRODID:-//Microsoft Corporation//Outlook 12.0 MIMEDIR//EN\r\nVERSION:2.0\r\nMETHOD:{method}\r\nX-MS-OLK-FORCEINSPECTOROPEN:TRUE\r\nBEGIN:VEVENT\r\n{more}CLASS:PUBLIC\r\nCREATED:20270105T174434Z\r\nLAST-MODIFIED:20270105T174439Z\r\nLOCATION:Baraque\r\nPRIORITY:5\r\nSEQUENCE:0\r\nTRANSP:OPAQUE\r\nUID:{OUTLOOK_UID}\r\nX-MICROSOFT-CDO-BUSYSTATUS:BUSY\r\nX-MICROSOFT-CDO-IMPORTANCE:1\r\nX-MS-OLK-AUTOFILLLOCATION:FALSE\r\nX-MS-OLK-CONFTYPE:0\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n");
        exchange("Reponse", &format!("OLK{method}"), method, &text)
    };
    let shown = post.site.read("sortie").await;
    let proposal = format!("ATTENDEE;PARTSTAT=TENTATIVE:mailto:{CLIENT}\r\nCOMMENT:Plutôt l'après-midi\\n\r\nDTEND:20270112T150000Z\r\nDTSTAMP:20270105T174434Z\r\nDTSTART:20270112T140000Z\r\nSUMMARY:New Time Proposed: Réunion de chantier\r\nX-MS-OLK-ORIGINALEND:20270112T100000Z\r\nX-MS-OLK-ORIGINALSTART:20270112T090000Z\r\n");
    post.give(CLIENT, &outlook("COUNTER", &proposal)).await;
    let [(_, text)] = &jean.arrived("COUNTER").await[..] else {
        panic!("une contre-proposition attendue");
    };
    assert!(text.contains("DTSTART:20270112T140000Z") && text.contains("Plutôt l'après-midi"));
    assert_eq!(post.site.read("sortie").await, shown);

    let yes = format!("ATTENDEE;PARTSTAT=ACCEPTED:mailto:{CLIENT}\r\nDTEND:20270112T100000Z\r\nDTSTAMP:20270105T184434Z\r\nDTSTART:20270112T090000Z\r\nSUMMARY:Accepted: Réunion de chantier\r\n");
    post.give(CLIENT, &outlook("REPLY", &yes)).await;
    let (text, _) = post.site.read("sortie").await;
    assert!(
        text.contains("PARTSTAT=ACCEPTED") && text.contains("SCHEDULE-STATUS=2.0"),
        "{text}"
    );
    assert!(
        text.contains("SUMMARY:Réunion de chantier") && text.contains("DTSTART;TZID=Europe/Paris:")
    );

    // Thunderbird change d'avis
    let no = format!("BEGIN:VCALENDAR\r\nPRODID:-//Mozilla.org/NONSGML Mozilla Calendar V1.1//EN\r\nVERSION:2.0\r\nMETHOD:REPLY\r\n{PARIS}BEGIN:VEVENT\r\nCREATED:20270105T174434Z\r\nLAST-MODIFIED:20270106T174434Z\r\nDTSTAMP:20270106T174434Z\r\nUID:{uid}\r\nSUMMARY:Réunion de chantier\r\nORGANIZER:mailto:{JEAN}\r\nATTENDEE;PARTSTAT=DECLINED;RSVP=TRUE:mailto:{CLIENT}\r\nDTSTART;TZID=Europe/Paris:20270112T100000\r\nDTEND;TZID=Europe/Paris:20270112T110000\r\nSEQUENCE:0\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n");
    post.give(CLIENT, &thunderbird("tb2", "REPLY", &no)).await;
    let (text, _) = post.site.read("sortie").await;
    assert!(text.contains("PARTSTAT=DECLINED"), "{text}");

    // Leur réunion : Jean propose, Thunderbird refuse, puis Exchange annule la sienne
    let [(_, exchanged, _), _, (_, mozilla, _), _] = invitations();
    post.give(CLIENT, &mozilla).await;
    let path = between(&jean, "20270114T090000Z", "20270114T100000Z")
        .await
        .remove(0);
    let known = jean.read(&path).await;
    let id = "0c1ea2f0-6a0e-4f0e-8d5b-7d6d1a2f3b4c";
    let asked = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:x\r\nMETHOD:COUNTER\r\nBEGIN:VEVENT\r\nUID:{id}\r\nDTSTAMP:20270105T000000Z\r\nDTSTART:20270114T140000Z\r\nDTEND:20270114T150000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n");
    assert_eq!(jean.post(&asked).await.status, 200);
    let messages = post.site.messages(2).await;
    let sent = calendar(&messages[1].2);
    // Ce que Thunderbird compare et ce qu'Outlook montre
    assert!(
        sent.contains("X-MS-OLK-ORIGINALSTART:20270114T090000Z"),
        "{sent}"
    );
    let refusal = format!("BEGIN:VCALENDAR\r\nPRODID:-//Mozilla.org/NONSGML Mozilla Calendar V1.1//EN\r\nVERSION:2.0\r\nMETHOD:DECLINECOUNTER\r\nBEGIN:VEVENT\r\nDTSTAMP:20270106T000000Z\r\nUID:{id}\r\nSUMMARY:Réunion Thunderbird\r\nORGANIZER;CN=Marge Client:mailto:{CLIENT}\r\nATTENDEE;PARTSTAT=TENTATIVE:mailto:{JEAN}\r\nDTSTART:20270114T140000Z\r\nDTEND:20270114T150000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n");
    post.give(CLIENT, &thunderbird("tb3", "DECLINECOUNTER", &refusal))
        .await;
    assert_eq!(jean.arrived("DECLINECOUNTER").await.len(), 1);
    assert_eq!(jean.read(&path).await, known);

    // Le même identifiant qu'une réunion de Jean : refusée, la sienne reste
    let before = post.site.read("sortie").await;
    post.give(CLIENT, &exchanged).await;
    assert_eq!(post.site.read("sortie").await, before);
    let cancel = format!("BEGIN:VCALENDAR\r\nMETHOD:CANCEL\r\nPRODID:Microsoft Exchange Server 2010\r\nVERSION:2.0\r\n{ROMANCE}BEGIN:VEVENT\r\nORGANIZER;CN=Marge Client:mailto:{CLIENT}\r\nATTENDEE;ROLE=REQ-PARTICIPANT;PARTSTAT=NEEDS-ACTION;RSVP=TRUE;CN=Jean:mailto:{JEAN}\r\nUID:{id}\r\nSUMMARY;LANGUAGE=fr-FR:Annulé : Réunion\r\nDTSTART;TZID=Romance Standard Time:20270114T100000\r\nDTEND;TZID=Romance Standard Time:20270114T110000\r\nDTSTAMP:20270107T090000Z\r\nSTATUS:CANCELLED\r\nSEQUENCE:1\r\nX-MICROSOFT-CDO-APPT-SEQUENCE:1\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n");
    post.give(CLIENT, &exchange("Annule", "HE2", "CANCEL", &cancel))
        .await;
    assert!(jean.read(&path).await.contains("STATUS:CANCELLED"));
    post.site.stop().await;
}
