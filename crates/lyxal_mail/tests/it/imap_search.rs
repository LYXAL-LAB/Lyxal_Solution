// SPDX-License-Identifier: AGPL-3.0-only

//! Recherche IMAP de bout en bout (sous-lot 8e), par dialogues scriptés sur une vraie socket :
//! critères des métadonnées (drapeaux, enveloppe, tailles, dates, `OLDER` / `YOUNGER`,
//! `MODSEQ`, ensembles), critères du texte lus dans le message chiffré (`BODY`, `TEXT`,
//! `HEADER` hors enveloppe), `NOT` et `OR` mêlant les deux, `SEARCH` (rev1) et `ESEARCH`
//! (`RETURN`, rev2), `SAVE` et `$`, `CHARSET`, bornes (`NO [LIMIT]`), et aucun critère au
//! journal.

use lyxal_mail::imap::ImapConfig;
use std::sync::{Arc, Mutex};

use crate::imap::{deliver, last, setup, Client, Tls, MESSAGE};

const SECOND: &str = "From: Anne <anne@b.test>\r\n\
To: Jean <jean@alpha.test>\r\n\
Subject: Deux\r\n\
X-Ticket: Dossier 42\r\n\
\r\n\
Corps avec la facture de novembre\r\n";

const THIRD: &str = "From: =?UTF-8?Q?Ren=C3=A9e?= <renee@c.test>\r\n\
Subject: Trois\r\n\
Content-Type: text/html; charset=utf-8\r\n\
\r\n\
<p>Rendez-vous <b>mardi</b></p>\r\n";

/// Ligne `* SEARCH` ou `* ESEARCH` d'une réponse.
fn result_line(response: &str) -> &str {
    response
        .lines()
        .find(|line| line.starts_with("* SEARCH") || line.starts_with("* ESEARCH"))
        .unwrap_or("")
}

#[tokio::test]
async fn search_metadata_and_text_in_rev1_and_rev2() {
    let (bench, jean, server, _) = setup(ImapConfig::default(), Tls::Implicit).await;
    for raw in [MESSAGE, SECOND, THIRD] {
        deliver(&bench, &jean, &jean.inbox, raw).await;
    }
    let (mut client, _) = Client::connect(&server).await;
    let login = client.login("jean@alpha.test").await;
    assert!(
        login.contains("ESEARCH") && login.contains("SEARCHRES") && login.contains("WITHIN"),
        "{login}"
    );
    client.command("s", "SELECT INBOX").await;
    let cases = [
        ("ALL", "* SEARCH 1 2 3"),
        ("FROM paul", "* SEARCH 1"),
        ("FROM \"renée\"", "* SEARCH 3"),
        ("SUBJECT DEUX", "* SEARCH 2"),
        ("HEADER Message-ID devis@", "* SEARCH 1"),
        ("HEADER Message-ID \"<devis@ailleurs.test>\"", "* SEARCH 1"),
        ("HEADER From \"Paul <paul@\"", "* SEARCH 1"),
        ("BODY \"café\"", "* SEARCH 1"),
        ("BODY devis.pdf", "* SEARCH"),
        ("BODY mardi", "* SEARCH 3"),
        ("TEXT FACTURE", "* SEARCH 2"),
        ("TEXT Paul", "* SEARCH 1"),
        ("HEADER X-Ticket \"dossier 42\"", "* SEARCH 2"),
        ("HEADER X-Ticket \"\"", "* SEARCH 2"),
        ("NOT BODY \"café\"", "* SEARCH 2 3"),
        ("OR BODY corps SUBJECT devis", "* SEARCH 1 2"),
        ("NOT (FROM anne OR BODY mardi TEXT noir)", "* SEARCH 1 2 3"),
        ("FROM anne OR BODY mardi TEXT corps", "* SEARCH 2"),
        ("2:3 NOT TEXT facture", "* SEARCH 3"),
        ("LARGER 200", "* SEARCH 1"),
        ("SMALLER 200", "* SEARCH 2 3"),
        ("SINCE 1-Jan-2020 YOUNGER 3600", "* SEARCH 1 2 3"),
        ("OLDER 3600", "* SEARCH"),
        ("BEFORE 1-Jan-2020", "* SEARCH"),
        ("SENTON 3-Nov-2026", "* SEARCH 1"),
        ("UNSEEN", "* SEARCH 1 2 3"),
        ("RECENT", "* SEARCH"),
        ("UID 2:*", "* SEARCH 2 3"),
    ];
    for (index, (criteria, expected)) in cases.iter().enumerate() {
        let response = client
            .command(&format!("q{index}"), &format!("SEARCH {criteria}"))
            .await;
        assert_eq!(result_line(&response), *expected, "{criteria} : {response}");
        assert!(
            last(&response).contains("OK SEARCH completed"),
            "{response}"
        );
    }

    // Drapeaux : lecture par l'index (dossier, seen) ; UID SEARCH rend des UID
    client
        .command("f", "STORE 1 +FLAGS (\\Seen $Facture)")
        .await;
    let unseen = client.command("u", "UID SEARCH UNSEEN UNDELETED").await;
    assert_eq!(result_line(&unseen), "* SEARCH 2 3", "{unseen}");
    let keyword = client.command("k", "SEARCH KEYWORD $facture").await;
    assert_eq!(result_line(&keyword), "* SEARCH 1", "{keyword}");
    let modseq = client.command("m", "SEARCH MODSEQ 1 SEEN").await;
    assert!(
        result_line(&modseq).starts_with("* SEARCH 1 (MODSEQ "),
        "{modseq}"
    );

    // ESEARCH par RETURN, en rev1
    let extended = client
        .command("e1", "SEARCH RETURN (MIN MAX COUNT) ALL")
        .await;
    assert_eq!(
        result_line(&extended),
        "* ESEARCH (TAG \"e1\") MIN 1 MAX 3 COUNT 3",
        "{extended}"
    );
    let none = client
        .command("e2", "UID SEARCH RETURN (COUNT MIN) NOT ALL")
        .await;
    assert_eq!(
        result_line(&none),
        "* ESEARCH (TAG \"e2\") UID COUNT 0",
        "{none}"
    );

    // SAVE puis $ (RFC 5182) : aucune réponse ESEARCH pour SAVE seul
    let saved = client
        .command("v1", "UID SEARCH RETURN (SAVE) UNSEEN")
        .await;
    assert_eq!(result_line(&saved), "", "{saved}");
    assert!(last(&saved).starts_with("v1 OK"), "{saved}");
    let fetched = client.command("v2", "UID FETCH $ (FLAGS)").await;
    assert!(
        fetched.contains("* 2 FETCH (") && fetched.contains("* 3 FETCH ("),
        "{fetched}"
    );
    assert!(!fetched.contains("* 1 FETCH"), "{fetched}");
    let within = client.command("v3", "SEARCH $ BODY mardi").await;
    assert_eq!(result_line(&within), "* SEARCH 3", "{within}");
    let bounds = client
        .command("v4", "SEARCH RETURN (SAVE MIN) FROM a")
        .await;
    assert_eq!(
        result_line(&bounds),
        "* ESEARCH (TAG \"v4\") MIN 1",
        "{bounds}"
    );
    let kept = client.command("v5", "SEARCH $").await;
    assert_eq!(result_line(&kept), "* SEARCH 1", "{kept}");

    // Jeu de caractères inconnu ; UTF-8 et autres jeux connus décodés
    let charset = client.command("c1", "SEARCH CHARSET X-INCONNU ALL").await;
    assert!(last(&charset).contains("NO [BADCHARSET"), "{charset}");
    let utf8 = client
        .command("c2", "SEARCH CHARSET UTF-8 SUBJECT trois")
        .await;
    assert_eq!(result_line(&utf8), "* SEARCH 3", "{utf8}");

    // rev2 : ESEARCH sans RETURN ; un nouveau SELECT vide le résultat gardé
    client.command("r", "ENABLE IMAP4rev2").await;
    let rev2 = client.command("r1", "SEARCH UNSEEN").await;
    assert_eq!(
        result_line(&rev2),
        "* ESEARCH (TAG \"r1\") ALL 2:3",
        "{rev2}"
    );
    let empty = client.command("r2", "SEARCH SEEN DELETED").await;
    assert_eq!(result_line(&empty), "* ESEARCH (TAG \"r2\")", "{empty}");
    client.command("r3", "SELECT INBOX").await;
    let reset = client.command("r4", "SEARCH $").await;
    assert_eq!(result_line(&reset), "* ESEARCH (TAG \"r4\")", "{reset}");
}

#[tokio::test]
async fn search_bounds_answer_no_limit_and_never_a_partial_result() {
    let config = ImapConfig {
        search_max_messages: 100,
        search_content_max_messages: 2,
        ..ImapConfig::default()
    };
    let (bench, jean, server, _) = setup(config, Tls::Implicit).await;
    for raw in [MESSAGE, SECOND, THIRD] {
        deliver(&bench, &jean, &jean.inbox, raw).await;
    }
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("s", "SELECT INBOX").await;

    // Texte : trois candidats pour deux permis → refus sans rien lire ; critères qui
    // restreignent les candidats → réponse
    let refused = client.command("t1", "SEARCH BODY corps").await;
    assert!(last(&refused).starts_with("t1 NO [LIMIT]"), "{refused}");
    assert_eq!(result_line(&refused), "", "{refused}");
    let narrowed = client.command("t2", "SEARCH 2:3 BODY corps").await;
    assert_eq!(result_line(&narrowed), "* SEARCH 2", "{narrowed}");
    // Résultat gardé vidé par une recherche SAVE refusée
    client.command("t3", "SEARCH RETURN (SAVE) ALL").await;
    let failed = client.command("t4", "SEARCH RETURN (SAVE) TEXT x").await;
    assert!(last(&failed).starts_with("t4 NO [LIMIT]"), "{failed}");
    let cleared = client.command("t5", "SEARCH $").await;
    assert_eq!(result_line(&cleared), "* SEARCH", "{cleared}");

    // Plus de 100 messages parcourus : refus ; borne par les UID de la commande : réponse
    for tag in ["c1", "c2", "c3", "c4", "c5", "c6"] {
        let copied = client.command(tag, "COPY 1:* INBOX").await;
        assert!(last(&copied).starts_with(&format!("{tag} OK")), "{copied}");
    }
    client.command("n", "NOOP").await;
    let wide = client.command("w1", "SEARCH FROM paul").await;
    assert!(last(&wide).starts_with("w1 NO [LIMIT]"), "{wide}");
    let bounded = client.command("w2", "UID SEARCH UID 1:50 FROM paul").await;
    assert!(
        result_line(&bounded).starts_with("* SEARCH 1 4 7"),
        "{bounded}"
    );
    // Lecture par l'index : seuls les messages trouvés comptent
    let seen = client.command("w3", "SEARCH SEEN").await;
    assert_eq!(result_line(&seen), "* SEARCH", "{seen}");
    let metrics = server.handler.snapshot();
    assert!(metrics["search.limited"] >= 3, "{metrics:?}");
    assert!(metrics["search.content_read"] >= 2, "{metrics:?}");
}

#[tokio::test]
async fn text_search_can_be_refused_entirely_and_criteria_never_reach_the_log() {
    let captured = Arc::new(Mutex::new(Vec::<u8>::new()));
    let writer = {
        let captured = captured.clone();
        move || CaptureWriter(captured.clone())
    };
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_ansi(false)
        .with_writer(writer)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    // Second abonné vivant : l'intérêt des points de journal est évalué à chaque passage, et
    // non d'après le premier fil (un autre essai, sans abonné) qui les a rencontrés
    let _other = tracing::Dispatch::new(tracing::subscriber::NoSubscriber::default());
    let config = ImapConfig {
        search_content_max_messages: 0,
        ..ImapConfig::default()
    };
    let (bench, jean, server, _) = setup(config, Tls::Implicit).await;
    deliver(&bench, &jean, &jean.inbox, SECOND).await;
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("s", "SELECT INBOX").await;
    let refused = client.command("t", "SEARCH TEXT confidentiel-zz").await;
    assert!(last(&refused).starts_with("t NO [LIMIT]"), "{refused}");
    let metadata = client.command("m", "SEARCH SUBJECT secret-yy").await;
    assert_eq!(result_line(&metadata), "* SEARCH", "{metadata}");
    client.command("x", "LOGOUT").await;
    drop(server);
    let log = String::from_utf8_lossy(&captured.lock().unwrap()).into_owned();
    assert!(
        log.contains("SEARCH"),
        "le nom de la commande est journalisé"
    );
    for secret in ["confidentiel-zz", "secret-yy", "jean@alpha.test"] {
        assert!(!log.contains(secret), "{secret} dans le journal");
    }
}

struct CaptureWriter(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for CaptureWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
