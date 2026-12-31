// SPDX-License-Identifier: AGPL-3.0-only

//! Index plein texte (sous-lots 9b et 9c) de bout en bout : jetons écrits à la remise, contenus pas
//! encore indexés vérifiés par la session, worker qui rattrape, deux nœuds sans contenu indexé
//! deux fois, recherche d'IMAP par l'index (mots, racines, débuts de mots, en-têtes, `NOT`,
//! `OR`, drapeaux), contrôle du titulaire avant toute lecture de l'index (un non-titulaire est
//! refusé, la lecture sous la session système n'est jamais offerte à une session d'utilisateur),
//! aucun texte au journal ; texte des pièces jointes trouvé par `BODY` (indexé ou vérifié par la
//! session), PDF chiffré compté et non lu, réindexation des contenus d'une version plus basse.

use bytes::Bytes;
use lyxal_mail::changes::ChangeHub;
use lyxal_mail::imap::ImapConfig;
use lyxal_mail::models::{
    SearchExtracted, SearchIndexItem, SearchIndexWriteParams, SearchLeaf, SearchTextResolveParams,
};
use lyxal_mail::net::MemoryBudget;
use lyxal_mail::{Delivery, DeliveryFlags, MailIngest, MailboxGrant, SearchIndex, SearchSettings};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use crate::imap::{
    deliver_retrying, last, serve_with_search, Client, FakeAuthenticator, Known, Tls, MESSAGE,
};
use crate::support::{bench, code, Bench, Person};

const SECOND: &str = "From: Anne <anne@b.test>\r\n\
To: Jean <jean@alpha.test>\r\n\
Subject: Deux\r\n\
X-Ticket: Dossier 42\r\n\
\r\n\
Corps avec la facture de novembre, merci de la régler rapidement.\r\n";

const THIRD: &str = "From: =?UTF-8?Q?Ren=C3=A9e?= <renee@c.test>\r\n\
Subject: Trois\r\n\
Content-Type: text/html; charset=utf-8\r\n\
\r\n\
<p>Rendez-vous <b>mardi</b> pour les factures</p>\r\n";

const FOURTH: &str = "From: Luc <luc@d.test>\r\n\
Subject: Quatre\r\n\
\r\n\
Le rapport annuel confidentiel est joint.\r\n";

fn result_line(response: &str) -> &str {
    response
        .lines()
        .find(|line| line.starts_with("* SEARCH") || line.starts_with("* ESEARCH"))
        .unwrap_or("")
}

fn index(bench: &Bench) -> SearchIndex {
    SearchIndex::new(
        bench.system.clone(),
        bench.storage.clone(),
        bench.file_keys.clone(),
        SearchSettings::default(),
    )
}

async fn deposit(ingest: &MailIngest, person: &Person, raw: &str) -> i64 {
    deliver_retrying(
        ingest,
        &person.store,
        Delivery {
            account: person.account.clone(),
            mailbox: person.inbox.clone(),
            raw: Bytes::from(raw.to_string()),
            received_at: None,
            flags: DeliveryFlags::default(),
        },
    )
    .await
    .expect("dépôt")
    .uid
}

async fn states(bench: &Bench, person: &Person) -> Vec<String> {
    bench
        .values::<String>(&format!(
            "SELECT VALUE state FROM mail_search_doc WHERE account = {} ORDER BY state",
            person.account
        ))
        .await
}

#[tokio::test]
async fn imap_search_is_served_by_the_index_and_unindexed_contents_are_verified() {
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
    let _other = tracing::Dispatch::new(tracing::subscriber::NoSubscriber::default());

    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let index = index(&bench);
    let indexing = bench.ingest.clone().with_search(index.clone());
    // Trois messages indexés à la remise ; le quatrième déposé sans index (rattrapage)
    for raw in [MESSAGE, SECOND, THIRD] {
        deposit(&indexing, &jean, raw).await;
    }
    deposit(&bench.ingest, &jean, FOURTH).await;
    assert_eq!(
        states(&bench, &jean).await,
        ["indexed", "indexed", "indexed", "pending"]
    );
    let metrics = index.snapshot();
    assert_eq!(metrics["search_indexed_on_delivery"], 3, "{metrics:?}");
    assert_eq!(metrics["search_keys_created"], 1, "{metrics:?}");
    // Rien de lisible dans la base : des jetons opaques seulement
    let terms = bench
        .values::<String>("SELECT VALUE terms FROM mail_search_doc WHERE state = 'indexed'")
        .await;
    for words in terms {
        // Mots entiers : quatre lettres peuvent se suivre par hasard dans un jeton
        assert!(!words
            .split(' ')
            .any(|token| ["facture", "paul"].contains(&token)));
        assert!(words
            .split(' ')
            .all(|token| token.len() == 16 && token.bytes().all(|b| b.is_ascii_alphanumeric())));
    }

    let mut authenticator = FakeAuthenticator::default();
    authenticator.users.insert(
        "jean@alpha.test".into(),
        Known {
            store: jean.store.clone(),
            permitted: true,
            revoked: Arc::new(AtomicBool::new(false)),
            unavailable: Arc::new(AtomicBool::new(false)),
        },
    );
    let server = serve_with_search(
        &bench,
        authenticator,
        ImapConfig::default(),
        Tls::Implicit,
        MemoryBudget::new(256 << 20),
        ChangeHub::default(),
        Some(index.clone()),
    )
    .await;
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("s", "SELECT INBOX").await;
    client.command("f", "STORE 2 +FLAGS (\\Seen)").await;
    let cases = [
        // Mots, racines, dans n'importe quel ordre ; HTML ramené au texte
        ("BODY \"café\"", "* SEARCH 1"),
        ("BODY CAFE", "* SEARCH 1"),
        ("BODY facture", "* SEARCH 2 3"),
        ("BODY \"novembre facture\"", "* SEARCH 2"),
        ("BODY réglé", "* SEARCH 2"),
        ("BODY mardi", "* SEARCH 3"),
        ("BODY absent", "* SEARCH"),
        // Contenu pas encore indexé : lu et vérifié par la session
        ("BODY rapport", "* SEARCH 4"),
        ("TEXT confidentiel", "* SEARCH 4"),
        ("TEXT Paul", "* SEARCH 1"),
        ("TEXT ticket", "* SEARCH 2"),
        // Débuts de mots du sujet et des adresses ; texte court : enveloppe en base
        ("FROM pau", "* SEARCH 1"),
        ("FROM \"renée\"", "* SEARCH 3"),
        ("FROM anne@b.te", "* SEARCH 2"),
        ("FROM lu", "* SEARCH 4"),
        ("FROM luc", "* SEARCH 4"),
        ("SUBJECT deu", "* SEARCH 2"),
        ("SUBJECT EUX", "* SEARCH"),
        ("TO jean", "* SEARCH 1 2"),
        ("HEADER From \"Paul <paul@\"", "* SEARCH 1"),
        ("HEADER X-Ticket \"dossier 42\"", "* SEARCH 2"),
        ("HEADER X-Ticket \"\"", "* SEARCH 2"),
        ("HEADER X-Autre dossier", "* SEARCH"),
        ("HEADER Message-ID devis@", "* SEARCH 1"),
        // Opérateurs et critères mêlés
        ("NOT BODY facture", "* SEARCH 1 4"),
        ("OR BODY corps SUBJECT quatre", "* SEARCH 2 4"),
        ("SEEN BODY facture", "* SEARCH 2"),
        ("UNSEEN BODY facture", "* SEARCH 3"),
        ("2:4 NOT TEXT facture", "* SEARCH 4"),
        (
            "NOT (FROM anne OR BODY mardi TEXT rapport)",
            "* SEARCH 1 2 3 4",
        ),
        ("NOT (FROM anne BODY corps)", "* SEARCH 1 3 4"),
        ("BODY \"...\"", "* SEARCH 1 2 3 4"),
    ];
    for (rank, (criteria, expected)) in cases.iter().enumerate() {
        let response = client
            .command(&format!("q{rank}"), &format!("SEARCH {criteria}"))
            .await;
        assert_eq!(result_line(&response), *expected, "{criteria} : {response}");
        assert!(
            last(&response).contains("OK SEARCH completed"),
            "{response}"
        );
    }
    let reads = index.snapshot()["search_index_reads"];
    assert!(reads >= 20, "{reads}");
    // Tri et fils : même recherche par l'index (contrôle du titulaire, contenus
    // pas encore indexés vérifiés), puis clés lues au nom de l'utilisateur
    let sorted = client
        .command(
            "t1",
            "SORT (REVERSE ARRIVAL) UTF-8 OR BODY facture BODY rapport",
        )
        .await;
    assert!(
        sorted.lines().any(|line| line == "* SORT 4 3 2"),
        "{sorted}"
    );
    let threaded = client
        .command("t2", "THREAD ORDEREDSUBJECT UTF-8 BODY facture")
        .await;
    assert!(
        threaded.lines().any(|line| line == "* THREAD (2)(3)"),
        "{threaded}"
    );
    assert!(index.snapshot()["search_index_reads"] >= reads + 2);

    // Le worker rattrape le quatrième ; la recherche ne lit plus aucun message
    assert_eq!(index.index_pending().await.expect("lot"), 1);
    assert_eq!(index.index_pending().await.expect("lot"), 0);
    assert_eq!(
        states(&bench, &jean).await,
        ["indexed", "indexed", "indexed", "indexed"]
    );
    let read_before = server.handler.snapshot()["search.content_read"];
    let response = client.command("r", "SEARCH BODY rapport").await;
    assert_eq!(result_line(&response), "* SEARCH 4", "{response}");
    assert_eq!(
        server.handler.snapshot()["search.content_read"],
        read_before
    );
    client.command("x", "LOGOUT").await;
    drop(server);
    let log = String::from_utf8_lossy(&captured.lock().unwrap()).into_owned();
    for secret in [
        "confidentiel",
        "rapport",
        "renée",
        "facture",
        "jean@alpha.test",
    ] {
        assert!(!log.contains(secret), "{secret} dans le journal");
    }
}

#[tokio::test]
async fn a_non_holder_is_refused_before_any_reading_of_the_index() {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let marie = bench.person("marie", "alpha", &domain).await;
    let index = index(&bench);
    let indexing = bench.ingest.clone().with_search(index.clone());
    deposit(&indexing, &jean, SECOND).await;
    let reads = || index.snapshot()["search_index_reads"];

    // Un autre membre de l'organisation : refusé par le contrôle du titulaire, rien n'est lu
    let refused = MailboxGrant::check(&marie.store, &jean.inbox).await;
    assert!(["MAIL_MAILBOX_NOT_FOUND", "MAIL_PERMISSION_DENIED"].contains(&code(refused).as_str()));
    assert_eq!(reads(), 0);

    // La lecture de l'index n'est offerte qu'à la session système : ni le titulaire ni un autre
    // membre ne la font eux-mêmes
    let params = || SearchTextResolveParams {
        mailbox: jean.inbox.clone(),
        account: jean.account.clone(),
        leaves: vec![SearchLeaf {
            terms: vec![vec!["abcdefghijklmnop".to_string()]],
        }],
        text_version: 1,
        uid_min: None,
        uid_max: None,
    };
    for store in [&jean.store, &marie.store] {
        let refused = store
            .search_text_resolve(params())
            .await
            .map_err(lyxal_mail::MailError::from);
        assert_eq!(code(refused), "MAIL_PERMISSION_DENIED");
    }

    // Le titulaire passe le contrôle ; l'index trouve son message
    let grant = MailboxGrant::check(&jean.store, &jean.inbox)
        .await
        .expect("contrôle");
    let criterion = index
        .criterion(lyxal_mail_proto::text::CriterionKind::Body, "facture")
        .expect("critère");
    let texts = index
        .resolve(&grant, &[criterion], None)
        .await
        .expect("ensembles");
    assert_eq!((texts.found, texts.unindexed), (vec![vec![1]], vec![]));
    assert_eq!(reads(), 1);

    // Clés des messages (SORT, THREAD, POP3 ; décision du CTO du 2026-12-03) : même contrôle,
    // lecture sous la session système seulement ; ni le titulaire ni un autre membre ne la font
    // eux-mêmes, et un dossier d'un autre compte que celui contrôlé n'est pas lu
    for store in [&jean.store, &marie.store] {
        let refused = store
            .message_keys_sizes(grant.keys())
            .await
            .map_err(lyxal_mail::MailError::from);
        assert_eq!(code(refused), "MAIL_PERMISSION_DENIED");
    }
    let sizes = bench
        .system
        .message_keys_sizes(grant.keys())
        .await
        .expect("tailles");
    assert_eq!(
        sizes.items.iter().map(|row| row.uid).collect::<Vec<_>>(),
        [1]
    );
    let other = lyxal_mail::models::MessageKeysParams {
        account: marie.account.clone(),
        ..grant.keys()
    };
    let refused = bench
        .system
        .message_keys_sort(other)
        .await
        .map_err(lyxal_mail::MailError::from);
    assert_eq!(code(refused), "MAIL_MAILBOX_NOT_FOUND");
}

#[tokio::test]
async fn two_nodes_index_a_backlog_without_sharing_a_content() {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    for rank in 0..40 {
        deposit(
            &bench.ingest,
            &jean,
            &format!("From: a@b.test\r\nSubject: n{rank}\r\n\r\nbonjour numero{rank}\r\n"),
        )
        .await;
    }
    let first = index(&bench);
    let second = index(&bench);
    // Les deux nœuds réservent en même temps ; un conflit de transaction (réservation de la
    // même fiche) est un lot perdu sans effet, repris au tour suivant
    for _ in 0..20 {
        let (a, b) = tokio::join!(first.index_pending(), second.index_pending());
        if matches!((a, b), (Ok(0), Ok(0))) {
            break;
        }
    }
    assert_eq!(first.index_pending().await.expect("lot"), 0);
    let written = first.snapshot()["search_indexed"] + second.snapshot()["search_indexed"];
    assert_eq!(written, 40);
    assert!(states(&bench, &jean)
        .await
        .iter()
        .all(|state| state == "indexed"));
    // Une seule clé de recherche pour le compte, même créée par deux nœuds à la fois
    let created =
        first.snapshot()["search_keys_created"] + second.snapshot()["search_keys_created"];
    assert_eq!(created, 1);
    let grant = MailboxGrant::check(&jean.store, &jean.inbox)
        .await
        .expect("contrôle");
    let criterion = first
        .criterion(lyxal_mail_proto::text::CriterionKind::Body, "numero17")
        .expect("critère");
    let texts = second
        .resolve(&grant, &[criterion], None)
        .await
        .expect("ensembles");
    assert_eq!(texts.found, vec![vec![18]]);
}

#[tokio::test]
async fn the_index_stage_computes_terms_once_for_every_account_served() {
    use lyxal_mail::delivery::{PipelineResult, ReceivedMessage, RecipientTarget, TargetAccount};
    use lyxal_mail::models::MailDatetime;
    use lyxal_mail::DeliveryPipeline;

    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let marie = bench.person("marie", "alpha", &domain).await;
    let index = index(&bench);
    let pipeline = DeliveryPipeline::new(bench.ingest.clone().with_search(index.clone()));
    let raw = Bytes::from(SECOND.to_string());
    let tenant = lyxal_surreal::RecordId::new("auth_organization", "alpha");
    let target = |person: &Person, address: &str| RecipientTarget {
        address: address.to_string(),
        rcpt: address.to_string(),
        tenant: tenant.clone(),
        accounts: vec![TargetAccount::plain(
            lyxal_surreal::RecordId::parse_simple(&person.account).expect("compte"),
        )],
    };
    let message = ReceivedMessage {
        received: raw.clone(),
        stored: raw,
        sender: "anne@b.test".into(),
        recipients: vec![
            target(&jean, "jean@alpha.test"),
            target(&marie, "marie@alpha.test"),
        ],
        traps: Vec::new(),
        authentication: ["pass".into(), "pass".into(), "pass".into(), "pass".into()],
        quarantine: false,
        tls: true,
        received_at: MailDatetime::now(),
        origin: None,
        smtputf8: false,
        require_tls: false,
        analysis: None,
    };
    let result = pipeline.deliver(&message).await;
    assert!(
        matches!(&result, PipelineResult::Delivered { outcomes } if outcomes.len() == 2),
        "{result:?}"
    );
    // Deux comptes servis, deux clés de recherche, deux documents indexés à la remise
    let metrics = index.snapshot();
    assert_eq!(metrics["search_indexed_on_delivery"], 2, "{metrics:?}");
    assert_eq!(metrics["search_keys_created"], 2, "{metrics:?}");
    assert_eq!(states(&bench, &jean).await, ["indexed"]);
    assert_eq!(states(&bench, &marie).await, ["indexed"]);
    // Jetons propres à chaque compte : aucun jeton commun aux deux documents
    let tokens = |person: &Person| {
        let account = person.account.clone();
        let bench = &bench;
        async move {
            bench
                .value::<String>(&format!(
                    "RETURN (SELECT VALUE terms FROM ONLY mail_search_doc WHERE account = {account} LIMIT 1);"
                ))
                .await
        }
    };
    let (a, b) = (tokens(&jean).await, tokens(&marie).await);
    let a: std::collections::HashSet<&str> = a.split(' ').collect();
    assert!(b.split(' ').all(|token| !a.contains(token)));
}

/// Archive ZIP rangée (sans compression ; le lecteur ne contrôle pas le CRC).
fn stored_zip(members: &[(&str, &[u8])]) -> Vec<u8> {
    let (mut out, mut central) = (Vec::new(), Vec::new());
    for (name, data) in members {
        let offset = u32::try_from(out.len()).unwrap();
        let size = u32::try_from(data.len()).unwrap();
        let mut fields = vec![0u8; 12];
        fields.extend_from_slice(&size.to_le_bytes());
        fields.extend_from_slice(&size.to_le_bytes());
        fields.extend_from_slice(&u16::try_from(name.len()).unwrap().to_le_bytes());
        fields.extend_from_slice(&[0, 0]);
        out.extend_from_slice(b"PK\x03\x04\x14\x00");
        out.extend_from_slice(&fields);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        central.extend_from_slice(b"PK\x01\x02\x14\x00\x14\x00");
        central.extend_from_slice(&fields);
        central.extend_from_slice(&[0; 10]);
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let start = u32::try_from(out.len()).unwrap();
    let count = u16::try_from(members.len()).unwrap();
    out.extend_from_slice(&central);
    out.extend_from_slice(b"PK\x05\x06\x00\x00\x00\x00");
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&u32::try_from(central.len()).unwrap().to_le_bytes());
    out.extend_from_slice(&start.to_le_bytes());
    out.extend_from_slice(&[0, 0]);
    out
}

fn docx(text: &str) -> Vec<u8> {
    let document = format!(
        r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:body></w:document>"#
    );
    stored_zip(&[
        (
            "_rels/.rels",
            br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#,
        ),
        ("word/document.xml", document.as_bytes()),
    ])
}

/// PDF d'une ligne de texte ; `encrypt` ajoute un dictionnaire `/Encrypt`.
fn pdf(text: &str, encrypt: bool) -> Vec<u8> {
    let content = format!("BT /F1 12 Tf 72 720 Td ({text}) Tj ET");
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_string(),
        format!("<< /Length {} >>\nstream\n{content}\nendstream", content.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
    ];
    if encrypt {
        objects.push("<< /Filter /Standard /V 1 /R 2 /O <00> /U <00> /P -4 >>".to_string());
    }
    let mut out = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.push_str(&format!("{} 0 obj\n{object}\nendobj\n", index + 1));
    }
    let xref = out.len();
    out.push_str(&format!(
        "xref\n0 {}\n0000000000 65535 f \n",
        objects.len() + 1
    ));
    for offset in offsets {
        out.push_str(&format!("{offset:010} 00000 n \n"));
    }
    let extra = if encrypt { " /Encrypt 6 0 R" } else { "" };
    out.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R{extra} >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    ));
    out.into_bytes()
}

/// Message à pièces jointes `(type, nom, contenu)` en base64.
fn with_attachments(subject: &str, parts: &[(&str, &str, Vec<u8>)]) -> String {
    use base64::Engine;
    let mut raw = format!(
        "From: Anne <anne@b.test>\r\nTo: Jean <jean@alpha.test>\r\nSubject: {subject}\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=pj\r\n\r\n--pj\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nVoir les pièces.\r\n"
    );
    for (content_type, name, data) in parts {
        raw.push_str(&format!(
            "--pj\r\nContent-Type: {content_type}\r\nContent-Disposition: attachment; filename={name}\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n",
            base64::engine::general_purpose::STANDARD.encode(data)
        ));
    }
    raw.push_str("--pj--\r\n");
    raw
}

#[tokio::test]
async fn attachment_text_is_searched_and_older_versions_are_reindexed() {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let index = index(&bench);
    let indexing = bench.ingest.clone().with_search(index.clone());
    let docx_type = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    // 1 : DOCX lu et PDF chiffré (illisible), indexés à la remise
    deposit(
        &indexing,
        &jean,
        &with_attachments(
            "Chantier",
            &[
                (docx_type, "planning.docx", docx("Réfection de la toiture")),
                (
                    "application/pdf",
                    "paie.pdf",
                    pdf("Bulletin de salaire", true),
                ),
            ],
        ),
    )
    .await;
    // 2 : PDF lu, déposé sans index (vérifié par la session, puis rattrapé)
    deposit(
        &bench.ingest,
        &jean,
        &with_attachments(
            "Devis",
            &[(
                "application/pdf",
                "devis.pdf",
                pdf("Devis du couvreur", false),
            )],
        ),
    )
    .await;
    assert_eq!(states(&bench, &jean).await, ["indexed", "pending"]);
    let extracted = bench
        .value::<SearchExtracted>(&format!(
            "RETURN (SELECT VALUE extracted FROM ONLY mail_search_doc WHERE account = {} AND state = 'indexed' LIMIT 1);",
            jean.account
        ))
        .await;
    assert_eq!(
        (extracted.read, extracted.unread, extracted.unreadable),
        (1, 0, 1)
    );
    let metrics = index.snapshot();
    assert_eq!(metrics["search_attachments_read"], 1, "{metrics:?}");
    assert_eq!(metrics["search_pdf_encrypted"], 1, "{metrics:?}");

    let mut authenticator = FakeAuthenticator::default();
    authenticator.users.insert(
        "jean@alpha.test".into(),
        Known {
            store: jean.store.clone(),
            permitted: true,
            revoked: Arc::new(AtomicBool::new(false)),
            unavailable: Arc::new(AtomicBool::new(false)),
        },
    );
    let server = serve_with_search(
        &bench,
        authenticator,
        ImapConfig::default(),
        Tls::Implicit,
        MemoryBudget::new(256 << 20),
        ChangeHub::default(),
        Some(index.clone()),
    )
    .await;
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("s", "SELECT INBOX").await;
    for (rank, (criteria, expected)) in [
        ("BODY toiture", "* SEARCH 1"),
        ("BODY planning", "* SEARCH 1"),
        ("BODY paie", "* SEARCH 1"),
        ("BODY bulletin", "* SEARCH"),
        // Pas encore indexé : pièce jointe lue par la session
        ("BODY couvreur", "* SEARCH 2"),
        ("TEXT devis", "* SEARCH 2"),
        ("BODY pièces", "* SEARCH 1 2"),
    ]
    .iter()
    .enumerate()
    {
        let response = client
            .command(&format!("a{rank}"), &format!("SEARCH {criteria}"))
            .await;
        assert_eq!(result_line(&response), *expected, "{criteria} : {response}");
    }

    // Rattrapage
    assert_eq!(index.index_pending().await.expect("lot"), 1);
    // 3 : rangé par la version 1 du découpage (avant les pièces jointes) : tenu pour pas encore
    // indexé, remis à indexer par la réindexation, puis réécrit en version 2
    deposit(
        &bench.ingest,
        &jean,
        &with_attachments(
            "Ancien",
            &[(docx_type, "ancien.docx", docx("Charpente ancienne"))],
        ),
    )
    .await;
    let content = bench
        .value::<String>(&format!(
            "RETURN (SELECT VALUE <string> content FROM ONLY mail_search_doc WHERE account = {} AND state = 'pending' LIMIT 1);",
            jean.account
        ))
        .await;
    let written = bench
        .system
        .search_index_write(SearchIndexWriteParams {
            items: vec![SearchIndexItem {
                content,
                version: 1,
                terms: "abcdefghijklmnop".to_string(),
                truncated: false,
                extracted: SearchExtracted::default(),
            }],
            claim: None,
        })
        .await
        .expect("écriture en version 1");
    assert_eq!(written.written, 1);
    // La session apprend le troisième message
    client.command("n", "NOOP").await;
    let response = client.command("b", "SEARCH BODY charpente").await;
    assert_eq!(result_line(&response), "* SEARCH 3", "{response}");
    let result = index.reindex_older().await.expect("réindexation");
    assert_eq!((result.marked, result.next), (1, false));
    assert_eq!(
        states(&bench, &jean).await,
        ["indexed", "indexed", "pending"]
    );
    assert_eq!(index.index_pending().await.expect("lot"), 1);
    let versions = bench
        .values::<i64>(&format!(
            "SELECT VALUE version FROM mail_search_doc WHERE account = {};",
            jean.account
        ))
        .await;
    assert_eq!(versions, [2, 2, 2]);
    let read_before = server.handler.snapshot()["search.content_read"];
    let response = client.command("c", "SEARCH BODY charpente").await;
    assert_eq!(result_line(&response), "* SEARCH 3", "{response}");
    assert_eq!(
        server.handler.snapshot()["search.content_read"],
        read_before
    );
    assert_eq!(index.reindex_older().await.expect("rien").marked, 0);
    assert_eq!(index.snapshot()["search_reindexed"], 1);
    client.command("x", "LOGOUT").await;
}

pub(crate) struct CaptureWriter(pub(crate) Arc<Mutex<Vec<u8>>>);

impl std::io::Write for CaptureWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
