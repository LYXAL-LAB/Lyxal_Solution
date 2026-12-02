// SPDX-License-Identifier: AGPL-3.0-only

//! Tri IMAP de bout en bout (sous-lot 9d), par dialogues scriptés sur une vraie socket : chaque
//! critère de `SORT` (RFC 5256 §3) et de `SORT=DISPLAY` (RFC 5957), `REVERSE`, égalités
//! départagées par le numéro de séquence, sujet de base (RFC 5256 §2.1), `UID SORT`, critères
//! de recherche, `CHARSET`, `ESORT` (RFC 5267 : `MIN`, `MAX`, `COUNT`, `ALL` dans l'ordre du
//! tri, `SAVE` puis `$`), `MODSEQ`, réponse `SORT` en IMAP4rev2, bornes (`NO [LIMIT]`) ; date
//! de `Date` dans le fuseau de l'en-tête pour `SENTON` et `ENVELOPE` (question Q6).

use lyxal_mail::imap::ImapConfig;

use crate::imap::{deliver, last, setup, Client, Tls};

/// Message d'essai : en-têtes, puis un corps de `body` octets.
fn message(headers: &str, body: usize) -> String {
    format!("{headers}\r\n{}\r\n", "x".repeat(body))
}

/// Quatre messages aux clés de tri connues (dates en UTC : D < B < A < C).
fn messages() -> [String; 4] {
    [
        // A : 2 novembre à 23 h 30 en −02:00 (3 novembre à 01 h 30 UTC)
        message(
            "From: =?UTF-8?Q?Zo=C3=A9_Martin?= <anne@a.test>\r\nTo: bob@b.test\r\nCc: carl@c.test\r\nSubject: Re: Banane\r\nDate: Mon, 2 Nov 2026 23:30:00 -0200\r\nMessage-ID: <a@tri.test>\r\n",
            1_000,
        ),
        // B : 3 novembre à 00 h 30 UTC
        message(
            "From: Bernard <bernard@b.test>\r\nTo: Alice <zed@z.test>\r\nSubject: [liste] abricot\r\nDate: Tue, 3 Nov 2026 00:30:00 +0000\r\nMessage-ID: <b@tri.test>\r\n",
            10,
        ),
        // C : 4 novembre à 07 h UTC
        message(
            "From: <claire@c.test>\r\nTo: Bob <bob@b.test>\r\nCc: aaron@a.test\r\nSubject: Cerise (fwd)\r\nDate: Wed, 4 Nov 2026 08:00:00 +0100\r\nMessage-ID: <c@tri.test>\r\n",
            3_000,
        ),
        // D : 2 novembre à midi UTC
        message(
            "From: anne <anne@a.test>\r\nTo: <alice@a.test>\r\nSubject: banane\r\nDate: Mon, 2 Nov 2026 12:00:00 +0000\r\nMessage-ID: <d@tri.test>\r\n",
            2_000,
        ),
    ]
}

/// Ligne de résultat d'une réponse (`* SORT`, `* ESEARCH`, `* SEARCH`).
fn result_line(response: &str) -> &str {
    response
        .lines()
        .find(|line| {
            line.starts_with("* SORT")
                || line.starts_with("* ESEARCH")
                || line.starts_with("* SEARCH")
        })
        .unwrap_or("")
}

#[tokio::test]
async fn sort_every_criterion_esort_and_sent_dates_in_their_zone() {
    let (bench, jean, server, _) = setup(ImapConfig::default(), Tls::Implicit).await;
    for raw in messages() {
        deliver(&bench, &jean, &jean.inbox, &raw).await;
    }
    let (mut client, _) = Client::connect(&server).await;
    let login = client.login("jean@alpha.test").await;
    for capability in [
        " SORT ",
        " SORT=DISPLAY ",
        " ESORT ",
        " THREAD=ORDEREDSUBJECT ",
        " THREAD=REFERENCES",
    ] {
        assert!(login.contains(capability), "{capability} : {login}");
    }
    client.command("s", "SELECT INBOX").await;
    let cases = [
        ("SORT (DATE) UTF-8 ALL", "* SORT 4 2 1 3"),
        ("SORT (REVERSE DATE) UTF-8 ALL", "* SORT 3 1 2 4"),
        ("SORT (ARRIVAL) UTF-8 ALL", "* SORT 1 2 3 4"),
        ("SORT (REVERSE ARRIVAL) UTF-8 ALL", "* SORT 4 3 2 1"),
        // Sujets de base : abricot, Banane et banane (égaux : séquence), Cerise
        ("SORT (SUBJECT) UTF-8 ALL", "* SORT 2 1 4 3"),
        ("SORT (FROM) UTF-8 ALL", "* SORT 1 4 2 3"),
        ("SORT (DISPLAYFROM) UTF-8 ALL", "* SORT 4 2 3 1"),
        ("SORT (TO) UTF-8 ALL", "* SORT 4 1 3 2"),
        ("SORT (DISPLAYTO) UTF-8 ALL", "* SORT 2 4 3 1"),
        // Cc absent : chaîne vide, en tête
        ("SORT (CC) UTF-8 ALL", "* SORT 2 4 3 1"),
        ("SORT (SIZE) UTF-8 ALL", "* SORT 2 1 4 3"),
        ("SORT (SUBJECT REVERSE SIZE) UTF-8 ALL", "* SORT 2 4 1 3"),
        ("SORT (DATE) UTF-8 FROM anne", "* SORT 4 1"),
        ("SORT (DATE) US-ASCII 2:3", "* SORT 2 3"),
        ("SORT (DATE) ISO-8859-1 SUBJECT banane", "* SORT 4 1"),
        ("SORT (DATE) UTF-8 SUBJECT inexistant", "* SORT"),
    ];
    for (index, (command, expected)) in cases.iter().enumerate() {
        let response = client.command(&format!("q{index}"), command).await;
        assert_eq!(result_line(&response), *expected, "{command} : {response}");
        assert!(last(&response).contains("OK SORT completed"), "{response}");
    }
    let uid = client
        .command("u", "UID SORT (SUBJECT REVERSE SIZE) UTF-8 ALL")
        .await;
    assert_eq!(result_line(&uid), "* SORT 2 4 1 3", "{uid}");
    assert!(last(&uid).contains("OK UID SORT completed"), "{uid}");
    let charset = client.command("c", "SORT (DATE) X-INCONNU ALL").await;
    assert!(last(&charset).contains("NO [BADCHARSET"), "{charset}");
    let syntax = client.command("b", "SORT DATE UTF-8 ALL").await;
    assert!(last(&syntax).starts_with("b BAD"), "{syntax}");

    // ESORT : MIN et MAX dans l'ordre du tri, ALL dans l'ordre du tri
    let bounds = client
        .command("e1", "SORT RETURN (MIN MAX COUNT) (DATE) UTF-8 ALL")
        .await;
    assert_eq!(
        result_line(&bounds),
        "* ESEARCH (TAG \"e1\") MIN 4 MAX 3 COUNT 4",
        "{bounds}"
    );
    let all = client
        .command("e2", "UID SORT RETURN (ALL) (REVERSE DATE) UTF-8 ALL")
        .await;
    assert_eq!(
        result_line(&all),
        "* ESEARCH (TAG \"e2\") UID ALL 3,1:2,4",
        "{all}"
    );
    let empty = client
        .command("e3", "SORT RETURN () (DATE) UTF-8 ALL")
        .await;
    assert_eq!(
        result_line(&empty),
        "* ESEARCH (TAG \"e3\") ALL 4,2,1,3",
        "{empty}"
    );
    // SAVE seul : aucune réponse ESEARCH ; $ désigne ensuite les messages trouvés
    let saved = client
        .command("v1", "SORT RETURN (SAVE) (DATE) UTF-8 FROM anne")
        .await;
    assert_eq!(result_line(&saved), "", "{saved}");
    assert!(last(&saved).starts_with("v1 OK"), "{saved}");
    let kept = client.command("v2", "SEARCH $").await;
    assert_eq!(result_line(&kept), "* SEARCH 1 4", "{kept}");
    // SAVE avec MAX seul : seul le dernier dans l'ordre du tri est gardé (RFC 5182 §2.4)
    let max = client
        .command("v3", "SORT RETURN (SAVE MAX) (DATE) UTF-8 ALL")
        .await;
    assert_eq!(result_line(&max), "* ESEARCH (TAG \"v3\") MAX 3", "{max}");
    let kept = client.command("v4", "SEARCH $").await;
    assert_eq!(result_line(&kept), "* SEARCH 3", "{kept}");
    // MODSEQ des messages trouvés (RFC 7162 §3.1.5)
    let modseq = client.command("m", "SORT (DATE) UTF-8 MODSEQ 1").await;
    assert!(
        result_line(&modseq).starts_with("* SORT 4 2 1 3 (MODSEQ "),
        "{modseq}"
    );

    // Date de Date dans le fuseau de l'en-tête (question Q6)
    let on = client.command("d1", "SEARCH SENTON 2-Nov-2026").await;
    assert_eq!(result_line(&on), "* SEARCH 1 4", "{on}");
    let next = client.command("d2", "SEARCH SENTON 3-Nov-2026").await;
    assert_eq!(result_line(&next), "* SEARCH 2", "{next}");
    let before = client.command("d3", "SEARCH SENTBEFORE 3-Nov-2026").await;
    assert_eq!(result_line(&before), "* SEARCH 1 4", "{before}");
    let since = client.command("d4", "SEARCH SENTSINCE 3-Nov-2026").await;
    assert_eq!(result_line(&since), "* SEARCH 2 3", "{since}");
    let envelope = client.command("d5", "FETCH 1,3 ENVELOPE").await;
    assert!(
        envelope.contains("\"Mon, 2 Nov 2026 23:30:00 -0200\""),
        "{envelope}"
    );
    assert!(
        envelope.contains("\"Wed, 4 Nov 2026 08:00:00 +0100\""),
        "{envelope}"
    );

    // IMAP4rev2 : SORT sans RETURN rend toujours * SORT
    client.command("r", "ENABLE IMAP4rev2").await;
    let rev2 = client.command("r1", "SORT (DATE) UTF-8 ALL").await;
    assert_eq!(result_line(&rev2), "* SORT 4 2 1 3", "{rev2}");
}

#[tokio::test]
async fn sort_and_thread_bounds_answer_no_limit() {
    let config = ImapConfig {
        sort_max_messages: 100,
        thread_max_messages: 100,
        ..ImapConfig::default()
    };
    let (bench, jean, server, _) = setup(config, Tls::Implicit).await;
    for raw in messages() {
        deliver(&bench, &jean, &jean.inbox, &raw).await;
    }
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("s", "SELECT INBOX").await;
    // 4 → 128 messages
    for tag in ["c1", "c2", "c3", "c4", "c5"] {
        let copied = client.command(tag, "COPY 1:* INBOX").await;
        assert!(last(&copied).starts_with(&format!("{tag} OK")), "{copied}");
    }
    client.command("n", "NOOP").await;
    let sort = client.command("l1", "SORT (DATE) UTF-8 ALL").await;
    assert!(last(&sort).starts_with("l1 NO [LIMIT]"), "{sort}");
    assert_eq!(result_line(&sort), "", "{sort}");
    let thread = client.command("l2", "THREAD REFERENCES UTF-8 ALL").await;
    assert!(last(&thread).starts_with("l2 NO [LIMIT]"), "{thread}");
    assert!(!thread.contains("* THREAD"), "{thread}");
    // Résultat gardé vidé par un tri SAVE refusé (RFC 5182 §2.1)
    client.command("v1", "SEARCH RETURN (SAVE) 1:2").await;
    let failed = client
        .command("v2", "SORT RETURN (SAVE) (DATE) UTF-8 ALL")
        .await;
    assert!(last(&failed).starts_with("v2 NO [LIMIT]"), "{failed}");
    let cleared = client.command("v3", "SEARCH $").await;
    assert_eq!(result_line(&cleared), "* SEARCH", "{cleared}");
    // Recherche bornée : réponse
    let bounded = client.command("b1", "SORT (REVERSE SIZE) UTF-8 1:4").await;
    assert_eq!(result_line(&bounded), "* SORT 3 4 1 2", "{bounded}");
    let threads = client
        .command("b2", "THREAD ORDEREDSUBJECT UTF-8 1:4")
        .await;
    assert!(threads.contains("* THREAD "), "{threads}");
    let metrics = server.handler.snapshot();
    assert!(metrics["search.limited"] >= 3, "{metrics:?}");
}
