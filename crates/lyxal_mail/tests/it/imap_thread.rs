// SPDX-License-Identifier: AGPL-3.0-only

//! Fils IMAP de bout en bout (sous-lot 9d) : `THREAD=REFERENCES` (réponses par `In-Reply-To`
//! et `References`, parent manquant, fils réunis par le sujet de base) et
//! `THREAD=ORDEREDSUBJECT` (RFC 5256), arbres de la RFC 5256 §4, numéros de séquence et `UID
//! THREAD` après un effacement, critères de recherche, `CHARSET`, réponse vide.

use lyxal_mail::imap::ImapConfig;

use crate::imap::{deliver, last, setup, Client, Tls};

/// Message d'essai : `Message-ID`, champs de rattachement, sujet, jour de novembre.
fn message(id: &str, links: &str, subject: &str, day: u32) -> String {
    format!(
        "From: Anne <anne@a.test>\r\nTo: Jean <jean@alpha.test>\r\nSubject: {subject}\r\nDate: {day} Nov 2026 10:00:00 +0000\r\nMessage-ID: <{id}@fil.test>\r\n{links}\r\nCorps\r\n"
    )
}

fn thread_line(response: &str) -> &str {
    response
        .lines()
        .find(|line| line.starts_with("* THREAD"))
        .unwrap_or("")
}

#[tokio::test]
async fn references_and_ordered_subject_threads() {
    let (bench, jean, server, _) = setup(ImapConfig::default(), Tls::Implicit).await;
    let messages = [
        message("a", "", "Projet", 2),
        message("b", "In-Reply-To: <a@fil.test>\r\n", "Re: Projet", 3),
        message(
            "c",
            "References: <a@fil.test> <b@fil.test>\r\n",
            "Re: Projet",
            4,
        ),
        message("d", "References: <a@fil.test>\r\n", "Re: Projet", 5),
        message("e", "", "Autre", 1),
        message("f", "References: <absent@fil.test>\r\n", "Re: Orphelin", 6),
        message("g", "References: <absent@fil.test>\r\n", "Re: Orphelin", 7),
        // Réponse sans rattachement : réunie à « Autre » par son sujet de base
        message("h", "", "Re: Autre", 8),
    ];
    for raw in &messages {
        deliver(&bench, &jean, &jean.inbox, raw).await;
    }
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("s", "SELECT INBOX").await;
    let cases = [
        (
            "THREAD REFERENCES UTF-8 ALL",
            "* THREAD (5 8)(1 (2 3)(4))((6)(7))",
        ),
        (
            "THREAD ORDEREDSUBJECT UTF-8 ALL",
            "* THREAD (5 8)(1 (2)(3)(4))(6 7)",
        ),
        (
            "THREAD REFERENCES UTF-8 SUBJECT projet",
            "* THREAD (1 (2 3)(4))",
        ),
        ("THREAD REFERENCES US-ASCII 6", "* THREAD (6)"),
        ("THREAD REFERENCES UTF-8 SUBJECT inexistant", "* THREAD"),
    ];
    for (index, (command, expected)) in cases.iter().enumerate() {
        let response = client.command(&format!("q{index}"), command).await;
        assert_eq!(thread_line(&response), *expected, "{command} : {response}");
        assert!(
            last(&response).contains("OK THREAD completed"),
            "{response}"
        );
    }
    let charset = client
        .command("c", "THREAD ORDEREDSUBJECT X-INCONNU ALL")
        .await;
    assert!(last(&charset).contains("NO [BADCHARSET"), "{charset}");
    let syntax = client.command("b", "THREAD REFS UTF-8 ALL").await;
    assert!(last(&syntax).starts_with("b BAD"), "{syntax}");

    // Premier message effacé : son fil garde un parent manquant ; séquence et UID diffèrent
    client.command("x1", "STORE 1 +FLAGS (\\Deleted)").await;
    client.command("x2", "EXPUNGE").await;
    let uid = client.command("u", "UID THREAD REFERENCES UTF-8 ALL").await;
    assert_eq!(
        thread_line(&uid),
        "* THREAD (5 8)((2 3)(4))((6)(7))",
        "{uid}"
    );
    assert!(last(&uid).contains("OK UID THREAD completed"), "{uid}");
    let sequence = client.command("q", "THREAD REFERENCES UTF-8 ALL").await;
    assert_eq!(
        thread_line(&sequence),
        "* THREAD (4 7)((1 2)(3))((5)(6))",
        "{sequence}"
    );
}
