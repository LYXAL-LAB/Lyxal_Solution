// SPDX-License-Identifier: AGPL-3.0-only

//! Contre-propositions (RFC 5546 §3.2.7 et 3.2.8) dans l'hôte, entre collègues et par courrier.

use crate::imip::{calendar, meeting, Person, CLIENT, JEAN};
use crate::imip_received::{mail, sequence, Post};

const PAUL: &str = "paul@alpha.test";

/// Ce que l'interface dépose dans la boîte de départ.
fn asked(method: &str, uid: &str, lines: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Lyxal//UI//FR\r\nMETHOD:{method}\r\n\
         BEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20270101T000000Z\r\n{lines}\
         END:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

const LATER: &str =
    "DTSTART:20270112T140000Z\r\nDTEND:20270112T150000Z\r\nCOMMENT:Plutôt mardi\r\n";

fn declined(uid: &str, guest: &str) -> String {
    let lines = format!("ATTENDEE:mailto:{guest}\r\nCOMMENT:Salle prise\r\n");
    asked("DECLINECOUNTER", uid, &lines)
}

/// Contre-proposition du client, telle qu'un autre serveur l'enverrait.
fn counter(guest: &str) -> String {
    let text =
        meeting("visite", JEAN, &[("TENTATIVE", guest)]).replace("20270110T09", "20270112T14");
    let text = text.replace("SUMMARY", "COMMENT:Plutôt mardi\r\nSUMMARY");
    mail(guest, "COUNTER", &text)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_client_proposes_another_date_by_mail() {
    let post = Post::start("proposal_mail").await;
    let jean = post.site.jean();
    post.site
        .put(
            "visite",
            &meeting("visite", JEAN, &[("NEEDS-ACTION", CLIENT)]),
        )
        .await;
    assert_eq!(post.site.messages(1).await.len(), 1);
    let mine = post.site.read("visite").await;

    post.give(CLIENT, &counter(CLIENT)).await;
    let [(address, text)] = &jean.arrived("COUNTER").await[..] else {
        panic!("une contre-proposition attendue");
    };
    for one in ["DTSTART:20270112T140000Z", "COMMENT:Plutôt mardi", CLIENT] {
        assert!(text.contains(one), "{one} : {text}");
    }
    // Montrée seulement : ni la date, ni la réponse
    assert_eq!(post.site.read("visite").await, mine);

    // Un autre que l'invité, un expéditeur falsifié
    post.card("autre", "autre@ailleurs.test").await;
    post.give("autre@ailleurs.test", &counter("autre@ailleurs.test"))
        .await;
    post.give("x@pirate.test", &counter(CLIENT)).await;
    let open = jean.arrived("COUNTER").await;
    assert!(open.len() == 1 && open[0].0 == *address, "{open:?}");

    // Refusée : le client reçoit un courrier
    let sent = jean.post(&declined("visite", CLIENT)).await;
    assert_eq!(sent.status, 200, "{}", sent.body);
    assert!(sent.body.contains("1.1;Sent"), "{}", sent.body);
    let messages = post.site.messages(2).await;
    assert_eq!(messages[1].1, CLIENT);
    assert!(messages[1].2.contains("method=DECLINECOUNTER"));
    let refusal = calendar(&messages[1].2);
    assert!(refusal.contains("COMMENT:Salle prise") && refusal.contains("UID:visite"));
    assert!(jean.arrived("COUNTER").await.is_empty());
    assert_eq!(post.site.read("visite").await, mine);

    // Acceptée : Jean déplace la réunion, la proposition disparaît, le client est prévenu
    post.give(CLIENT, &counter(CLIENT)).await;
    assert_eq!(jean.arrived("COUNTER").await.len(), 1);
    let moved = mine.0.replace("20270110T09", "20270112T14");
    post.site.put("visite", &moved).await;
    assert!(jean.arrived("COUNTER").await.is_empty());
    let messages = post.site.messages(3).await;
    assert!(messages[2].2.contains("method=REQUEST"));
    assert!(calendar(&messages[2].2).contains("DTSTART:20270112T140000Z"));
    // Trop tard : la réunion a changé depuis
    post.give(CLIENT, &counter(CLIENT)).await;
    assert!(jean.arrived("COUNTER").await.is_empty());
    post.site.stop().await;
}

/// Un courrier annoncé de nouveau, ou sa copie dans un autre dossier, après la décision de Jean.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_closed_proposal_does_not_come_back() {
    let post = Post::start("proposal_closed").await;
    let jean = post.site.jean();
    let visit = meeting("visite", JEAN, &[("NEEDS-ACTION", CLIENT)]);
    post.site.put("visite", &visit).await;
    post.site.messages(1).await;

    // Refusée
    post.give(CLIENT, &counter(CLIENT)).await;
    assert_eq!(jean.arrived("COUNTER").await.len(), 1);
    let sent = jean.post(&declined("visite", CLIENT)).await;
    assert_eq!(sent.status, 200, "{}", sent.body);
    post.site.messages(2).await;
    post.announce_again().await;
    assert!(jean.arrived("COUNTER").await.is_empty());
    post.announce_copy().await;
    assert!(jean.arrived("COUNTER").await.is_empty());

    // Effacée
    post.give(CLIENT, &counter(CLIENT)).await;
    let [(address, _)] = &jean.arrived("COUNTER").await[..] else {
        panic!("une contre-proposition attendue");
    };
    assert_eq!(jean.ask("DELETE", address, "", "").await.status, 204);
    post.announce_copy().await;
    assert!(jean.arrived("COUNTER").await.is_empty());
    post.site.stop().await;
}

/// Jean, invité par le client, propose une date ; le client refuse.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_client_declines_another_date_by_mail() {
    let post = Post::start("proposal_declined").await;
    let jean = post.site.jean();
    let first = meeting("visite", CLIENT, &[("NEEDS-ACTION", JEAN)]);
    post.give(CLIENT, &mail(CLIENT, "REQUEST", &first)).await;
    let copy = jean.only().await;
    let theirs = jean.read(&copy).await;

    let sent = jean.post(&asked("COUNTER", "visite", LATER)).await;
    assert!(sent.body.contains("1.1;Sent"), "{}", sent.body);
    let messages = post.site.messages(1).await;
    assert!(messages[0].1 == CLIENT && messages[0].2.contains("method=COUNTER"));
    let proposal = calendar(&messages[0].2);
    for one in [
        "DTSTART:20270112T140000Z",
        "COMMENT:Plutôt mardi",
        "SUMMARY:Réunion visite",
    ] {
        assert!(proposal.contains(one), "{one} : {proposal}");
    }
    assert!(!proposal.contains(CLIENT) || proposal.contains("ORGANIZER"));

    let refusal = first.replace("SUMMARY", "COMMENT:Non merci\r\nSUMMARY");
    // D'un autre que l'organisateur, puis de lui
    post.card("autre", "autre@ailleurs.test").await;
    post.give(
        "autre@ailleurs.test",
        &mail("autre@ailleurs.test", "DECLINECOUNTER", &refusal),
    )
    .await;
    assert!(jean.arrived("DECLINECOUNTER").await.is_empty());
    post.give(CLIENT, &mail(CLIENT, "DECLINECOUNTER", &refusal))
        .await;
    let refused = jean.arrived("DECLINECOUNTER").await;
    assert!(refused.len() == 1 && refused[0].1.contains("COMMENT:Non merci"));
    assert_eq!(jean.read(&copy).await, theirs);

    // Interdite par l'organisateur
    let closed =
        sequence(&first, 1).replace("SUMMARY", "X-MICROSOFT-DISALLOW-COUNTER:TRUE\r\nSUMMARY");
    post.give(CLIENT, &mail(CLIENT, "REQUEST", &closed)).await;
    assert_eq!(
        jean.post(&asked("COUNTER", "visite", LATER)).await.status,
        400
    );
    post.site.messages(1).await;
    post.site.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_colleague_proposes_another_date() {
    let post = Post::start("proposal_colleague").await;
    let site = &post.site;
    let (jean, paul) = (
        site.jean(),
        Person::new(site, "proposal_colleague", "paul", "alpha").await,
    );
    site.put("point", &meeting("point", JEAN, &[("NEEDS-ACTION", PAUL)]))
        .await;
    site.quiet().await;
    let copy = paul.only().await;
    let before = (site.read("point").await, paul.read(&copy).await);

    let sent = paul.post(&asked("COUNTER", "point", LATER)).await;
    assert_eq!(sent.status, 200, "{}", sent.body);
    assert!(sent.body.contains("1.2;Delivered"), "{}", sent.body);
    site.quiet().await;
    let open = jean.arrived("COUNTER").await;
    assert!(open.len() == 1 && open[0].1.contains("COMMENT:Plutôt mardi"));
    let sent = jean.post(&declined("point", PAUL)).await;
    assert_eq!(sent.status, 200, "{}", sent.body);
    site.quiet().await;
    assert!(jean.arrived("COUNTER").await.is_empty());
    let refused = paul.arrived("DECLINECOUNTER").await;
    assert!(refused.len() == 1 && refused[0].1.contains("COMMENT:Salle prise"));
    assert_eq!(before, (site.read("point").await, paul.read(&copy).await));

    // Une réunion que Paul n'a pas ; un organisateur qui se propose une date
    assert_eq!(
        paul.post(&asked("COUNTER", "autre", LATER)).await.status,
        404
    );
    assert_eq!(
        jean.post(&asked("COUNTER", "point", LATER)).await.status,
        403
    );

    // Proposition ouverte, puis réunion supprimée
    paul.post(&asked("COUNTER", "point", LATER)).await;
    site.quiet().await;
    assert_eq!(jean.arrived("COUNTER").await.len(), 1);
    let address = format!("{}point.ics", jean.agenda);
    assert_eq!(jean.ask("DELETE", &address, "", "").await.status, 204);
    assert!(jean.arrived("COUNTER").await.is_empty());
    post.site.stop().await;
}
