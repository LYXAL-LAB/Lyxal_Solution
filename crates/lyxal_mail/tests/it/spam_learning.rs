// SPDX-License-Identifier: AGPL-3.0-only

//! Classifieur anti-spam et apprentissage (lot 11, sous-lot 11d), de bout en bout.
//!
//! 100 messages déplacés vers « Junk » et 100 remis en boîte par leur titulaire entraînent le
//! modèle de l'organisation ; un message SMTP semblable change alors de verdict, sur le nœud qui
//! a appris puis sur un second nœud (modèle chargé en arrière-plan, message remis sans lui en
//! attendant). Isolation entre organisations, réponse reconnue, contenu effacé, étiquette
//! changée et réentraînement complet, fichier de modèle perdu, remise à zéro, nœud arrêté en
//! plein lot, mesures sans donnée personnelle.

use std::collections::{BTreeMap, BTreeSet};

use bytes::Bytes;
use lyxal_mail::auth::{DkimResult, DmarcResult, IprevResult, SpfResult};
use lyxal_mail::models::{
    DeliveryTarget, MessageTarget, Reception, SpamLabel, SpamModelRefParams, SpamSampleClaimParams,
    SpamSamplePageParams, SpecialUse, TransferParams,
};
use lyxal_mail::{delivery_key, DeliveryOutcome, ReceivedDelivery, SpamSettings};
use lyxal_storage::PutRequest;
use lyxal_surreal::{RecordId, ToSql};
use tokio_util::sync::CancellationToken;

use crate::smtp::{messages_in, people, serve, Client, Options, Server};
use crate::support::{bench, Bench, Person};

const SPAM_WORDS: [&str; 24] = [
    "gagnez",
    "casino",
    "gratuit",
    "bonus",
    "jackpot",
    "cliquez",
    "offre",
    "urgent",
    "credit",
    "rapide",
    "pilule",
    "miracle",
    "loterie",
    "millions",
    "transfert",
    "heritage",
    "crypto",
    "investir",
    "garanti",
    "remise",
    "promotion",
    "exclusif",
    "virement",
    "cadeau",
];
const HAM_WORDS: [&str; 24] = [
    "reunion",
    "chantier",
    "devis",
    "planning",
    "beton",
    "facture",
    "equipe",
    "livraison",
    "toiture",
    "charpente",
    "plan",
    "etage",
    "client",
    "visite",
    "mesure",
    "cloture",
    "reserve",
    "architecte",
    "permis",
    "dossier",
    "materiel",
    "grue",
    "fondation",
    "maconnerie",
];

/// Texte de vingt mots tirés d'une liste, différent pour chaque rang.
pub(crate) fn words(from: &[&str], rank: usize) -> String {
    (0..20)
        .map(|index| from[(rank * 7 + index * (1 + rank % 5) + index * index) % from.len()])
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn message(id: &str, text: &str, more: &str) -> String {
    format!(
        "From: <paul@ailleurs.test>\r\nTo: <jean@alpha.test>\r\nSubject: note\r\nDate: Tue, 3 Nov 2026 10:00:00 +0100\r\nMessage-ID: <{id}@ailleurs.test>\r\n{more}MIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{text}\r\n"
    )
}

pub(crate) async fn deposit(
    bench: &Bench,
    person: &Person,
    organization: &str,
    into: SpecialUse,
    raw: String,
) -> String {
    let raw = Bytes::from(raw);
    let outcome = bench
        .ingest
        .receive(ReceivedDelivery {
            account: person.account.clone(),
            tenant: RecordId::new("auth_organization", organization),
            targets: vec![DeliveryTarget::special_use(into)],
            delivery_key: delivery_key(&person.account, "paul@ailleurs.test", &raw),
            raw,
            received_at: None,
            reception: Reception::new(
                SpfResult::Pass,
                DkimResult::Pass,
                DmarcResult::Pass,
                IprevResult::Pass,
                false,
                true,
            ),
            terms: None,
            learn: None,
            notice: false,
        })
        .await
        .expect("remise");
    match outcome {
        DeliveryOutcome::Delivered { messages } => messages[0].message.to_sql(),
        other => panic!("remise inattendue : {other:?}"),
    }
}

pub(crate) async fn folder(bench: &Bench, person: &Person, role: &str) -> String {
    bench
        .value(&format!(
            "RETURN <string> (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = {} AND role = '{role}' LIMIT 1);",
            person.account
        ))
        .await
}

/// Déplacement par le titulaire, dans sa session ; rend les nouvelles fiches.
pub(crate) async fn relocate(person: &Person, messages: Vec<String>, target: &str) -> Vec<String> {
    person
        .store
        .message_move(TransferParams {
            selection: MessageTarget::Messages { messages },
            target: target.to_string(),
        })
        .await
        .expect("déplacement")
        .moved
        .iter()
        .map(|moved| moved.id.to_sql())
        .collect()
}

/// `each` messages rangés en « Junk » puis `each` remis en boîte par leur titulaire.
async fn teach(bench: &Bench, person: &Person, organization: &str, each: usize) -> Vec<String> {
    let mut spam = Vec::new();
    let mut ham = Vec::new();
    for rank in 0..each {
        let id = format!("s{rank}.{organization}");
        spam.push(
            deposit(
                bench,
                person,
                organization,
                SpecialUse::Inbox,
                message(&id, &words(&SPAM_WORDS, rank), ""),
            )
            .await,
        );
        let id = format!("h{rank}.{organization}");
        ham.push(
            deposit(
                bench,
                person,
                organization,
                SpecialUse::Junk,
                message(&id, &words(&HAM_WORDS, rank), ""),
            )
            .await,
        );
    }
    let junk = folder(bench, person, "junk").await;
    let spam = relocate(person, spam, &junk).await;
    relocate(person, ham, &person.inbox).await;
    spam
}

/// Altère les octets rangés d'un fichier.
async fn corrupt(bench: &Bench, object: &str) {
    let path: String = bench
        .value(&format!("RETURN (SELECT VALUE path FROM ONLY {object});"))
        .await;
    let path = bench.root.path().join(path);
    let mut bytes = std::fs::read(&path).expect("octets rangés");
    let middle = bytes.len() / 2;
    bytes[middle] ^= 0xff;
    std::fs::write(&path, bytes).expect("octets altérés");
}

fn node(name: &'static str) -> Options {
    let mut options = Options::new();
    options.spam = Some(SpamSettings::default());
    options.node = name;
    options
}

fn trainer(server: &Server) -> lyxal_mail::SpamTrainer {
    server
        .spam
        .as_ref()
        .and_then(|engine| engine.trainer())
        .cloned()
        .expect("entraîneur")
}

fn metrics(server: &Server) -> BTreeMap<String, u64> {
    server.spam.as_ref().expect("moteur").snapshot()
}

async fn send(server: &Server, to: &str, message: &str) {
    let (mut client, _) = Client::connect(server).await;
    client.cmd("EHLO client.ailleurs.test").await;
    let reply = client
        .transaction("paul@ailleurs.test", &[to], message)
        .await;
    assert!(reply.starts_with("250 "), "{reply}");
    client.cmd("QUIT").await;
}

/// Le classifieur seul fait pencher le verdict : seuil juste au-dessus des règles.
async fn small_threshold(bench: &Bench, samples: u32) {
    bench
        .run(&format!(
            "RETURN fn::mail_settings_set({{ spam_junk_score: 15, spam_min_samples: {samples}, spam_scores: {{ PROB_SPAM_HIGH: 40, PROB_SPAM_MEDIUM: 40, PROB_SPAM_LOW: 40 }} }});"
        ))
        .await;
}

async fn model(bench: &Bench, organization: &str) -> lyxal_mail::models::SpamModelStatus {
    bench
        .system
        .spam_model_status(SpamModelRefParams {
            tenant: Some(format!("auth_organization:{organization}")),
        })
        .await
        .expect("état du modèle")
}

#[tokio::test]
async fn moved_messages_train_the_organization_and_change_its_verdicts() {
    let bench = bench().await;
    let (_, jean, marie) = people(&bench).await;
    let beta = bench.domain("beta").await;
    let luc = bench.person("luc", "beta", &beta).await;
    small_threshold(&bench, 100).await;
    let one = serve(&bench, node("n1")).await;

    // Avant tout apprentissage : boîte de réception, classifieur non consulté
    let spam = |id: &str, rank: usize| message(id, &words(&SPAM_WORDS, rank), "");
    send(&one, "jean@alpha.test", &spam("avant", 200)).await;
    assert_eq!(messages_in(&bench, &jean.inbox).await.len(), 1);

    teach(&bench, &jean, "alpha", 100).await;
    let report = trainer(&one).train_pending().await.expect("apprentissage");
    assert_eq!(
        (report.claimed, report.trained, report.versions),
        (200, 200, 1)
    );
    let again = trainer(&one).train_pending().await.expect("lot vide");
    assert_eq!(again.claimed, 0);
    let state = model(&bench, "alpha").await;
    assert!(state.active);
    assert_eq!(
        (state.version, state.ham_samples, state.spam_samples),
        (1, 100, 100)
    );

    // Même nœud : poids déjà en mémoire. Message de même vocabulaire, jamais vu : indésirable
    let inbox = messages_in(&bench, &jean.inbox).await.len();
    let junk = folder(&bench, &jean, "junk").await;
    let filed = messages_in(&bench, &junk).await.len();
    send(&one, "jean@alpha.test", &spam("apres", 201)).await;
    assert_eq!(messages_in(&bench, &junk).await.len(), filed + 1);
    send(
        &one,
        "jean@alpha.test",
        &message("sain", &words(&HAM_WORDS, 202), ""),
    )
    .await;
    assert_eq!(messages_in(&bench, &jean.inbox).await.len(), inbox + 1);

    // Collègue de la même organisation : profite de l'apprentissage commun
    send(&one, "marie@alpha.test", &spam("collegue", 203)).await;
    assert!(messages_in(&bench, &marie.inbox).await.is_empty());

    // Autre organisation : rien n'a changé pour elle, aucun modèle
    send(&one, "luc@beta.test", &spam("voisin", 204)).await;
    assert_eq!(messages_in(&bench, &luc.inbox).await.len(), 1);
    let models: i64 = bench
        .value("RETURN count(SELECT id FROM mail_spam_model);")
        .await;
    assert_eq!(models, 1);

    // Second nœud : modèle absent de sa mémoire, message remis sans lui, puis chargé
    let two = serve(&bench, node("n2")).await;
    let inbox = messages_in(&bench, &jean.inbox).await.len();
    send(&two, "jean@alpha.test", &spam("froid", 205)).await;
    assert_eq!(messages_in(&bench, &jean.inbox).await.len(), inbox + 1);
    assert_eq!(metrics(&two)["classifier.not_cached"], 1);
    assert_eq!(trainer(&two).load_requested().await, 1);
    let filed = messages_in(&bench, &junk).await.len();
    send(&two, "jean@alpha.test", &spam("chaud", 206)).await;
    assert_eq!(messages_in(&bench, &junk).await.len(), filed + 1);
    let snapshot = metrics(&two);
    assert_eq!(snapshot["classifier.consulted"], 1, "{snapshot:?}");
    assert_eq!(snapshot["model_cache.models"], 1);
    assert!(snapshot["model_cache.bytes"] > 0);

    // Mesures : ni adresse, ni organisation, ni mot des messages
    let snapshot = metrics(&one);
    assert_eq!(snapshot["learning.samples_ham"], 100, "{snapshot:?}");
    assert_eq!(snapshot["learning.samples_spam"], 100);
    for key in snapshot.keys().map(|key| key.to_ascii_lowercase()) {
        for word in ["@", "alpha", "ailleurs", "paul", "jean", "casino", "devis"] {
            assert!(!key.contains(word), "{key}");
        }
    }
}

#[tokio::test]
async fn two_organizations_never_share_a_key_a_file_or_a_verdict() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    let beta = bench.domain("beta").await;
    let luc = bench.person("luc", "beta", &beta).await;
    small_threshold(&bench, 1).await;
    let server = serve(&bench, node("n1")).await;
    // Même contenu, étiquettes opposées d'une organisation à l'autre
    teach(&bench, &jean, "alpha", 12).await;
    for rank in 0..12 {
        for (from, into, id) in [
            (&SPAM_WORDS, SpecialUse::Junk, "s"),
            (&HAM_WORDS, SpecialUse::Inbox, "h"),
        ] {
            let target = match into {
                SpecialUse::Junk => luc.inbox.clone(),
                _ => folder(&bench, &luc, "junk").await,
            };
            let raw = message(&format!("{id}{rank}.beta"), &words(from, rank), "");
            let stored = deposit(&bench, &luc, "beta", into, raw).await;
            relocate(&luc, vec![stored], &target).await;
        }
    }
    let report = trainer(&server).train_pending().await.expect("lot");
    assert_eq!((report.trained, report.versions), (48, 2));
    let raw = message("commun", &words(&SPAM_WORDS, 90), "");
    let before = messages_in(&bench, &luc.inbox).await.len();
    send(&server, "luc@beta.test", &raw).await;
    assert_eq!(messages_in(&bench, &luc.inbox).await.len(), before + 1);
    let junk = folder(&bench, &jean, "junk").await;
    let before = messages_in(&bench, &junk).await.len();
    send(&server, "jean@alpha.test", &raw).await;
    assert_eq!(messages_in(&bench, &junk).await.len(), before + 1);
    // Clé et fichier propres à chacune ; fichiers dans le bucket chiffré de leur organisation
    let distinct: i64 = bench
        .value("RETURN count(array::distinct(SELECT VALUE key.sealed FROM mail_spam_model)) + count(array::distinct(SELECT VALUE object FROM mail_spam_model));")
        .await;
    assert_eq!(distinct, 4);
    let owned: bool = bench
        .value("RETURN array::all((SELECT VALUE tenant == object.tenant AND object.content_key IS NOT NONE FROM mail_spam_model), |$same: bool| $same);")
        .await;
    assert!(owned);
}

#[tokio::test]
async fn an_answer_to_a_sent_message_is_learned_as_ham() {
    let bench = bench().await;
    let (_, jean, marie) = people(&bench).await;
    small_threshold(&bench, 100).await;
    deposit(
        &bench,
        &jean,
        "alpha",
        SpecialUse::Sent,
        message("question", "Question", ""),
    )
    .await;
    let server = serve(&bench, node("n1")).await;
    let answer = |id: &str| {
        message(
            id,
            "Voici la reponse",
            "In-Reply-To: <question@ailleurs.test>\r\nReferences: <autre@ailleurs.test> <question@ailleurs.test>\r\n",
        )
    };
    send(&server, "jean@alpha.test", &answer("r1")).await;
    // Marie n'a rien écrit : la même réponse ne lui apprend rien
    send(&server, "marie@alpha.test", &answer("r2")).await;
    let learned: Vec<String> = bench
        .values("SELECT VALUE string::concat(<string> account, ' ', label, ' ', source) FROM mail_spam_sample;")
        .await;
    assert_eq!(learned, vec![format!("{} ham reply", jean.account)]);
    assert_eq!(messages_in(&bench, &marie.inbox).await.len(), 1);

    // Réglage coupé : plus rien
    bench
        .run("RETURN fn::mail_settings_set({ tenant: 'auth_organization:alpha', spam_learn_replies: false });")
        .await;
    send(&server, "jean@alpha.test", &answer("r3")).await;
    let learned: i64 = bench
        .value("RETURN count(SELECT id FROM mail_spam_sample);")
        .await;
    assert_eq!(learned, 1);
}

#[tokio::test]
async fn a_sender_filed_as_junk_is_remembered_by_this_account_only() {
    let bench = bench().await;
    let (_, jean, marie) = people(&bench).await;
    bench
        .run("RETURN fn::mail_settings_set({ spam_junk_score: 50, spam_scores: { REP_SENDER_SPAM: 90 } });")
        .await;
    let server = serve(&bench, node("n1")).await;
    let trainer = trainer(&server);
    let junk = folder(&bench, &jean, "junk").await;
    let text = |id: &str| message(id, "Bonjour, voici le compte rendu.", "");

    send(&server, "jean@alpha.test", &text("premier")).await;
    let first = messages_in(&bench, &jean.inbox).await;
    assert_eq!(first.len(), 1);
    let first = relocate(&jean, first, &junk).await;
    trainer.train_pending().await.expect("apprentissage");
    let mut kinds: Vec<String> = bench
        .values("SELECT VALUE string::concat(<string> account, ' ', kind, ' ', <string> ham, ' ', <string> spam) FROM mail_spam_reputation;")
        .await;
    kinds.sort();
    let expected: Vec<String> = ["from", "from_domain", "from_org", "ip", "spf"]
        .iter()
        .map(|kind| format!("{} {kind} 0 1", jean.account))
        .collect();
    assert_eq!(kinds, expected);

    // Même expéditeur, authentifié : boîte de réception pour marie (ce message rappelle au nœud
    // que l'organisation a désormais une clé), « Junk » pour jean
    send(&server, "marie@alpha.test", &text("voisine")).await;
    send(&server, "jean@alpha.test", &text("second")).await;
    assert!(messages_in(&bench, &jean.inbox).await.is_empty());
    assert_eq!(messages_in(&bench, &junk).await.len(), 2);
    assert_eq!(messages_in(&bench, &marie.inbox).await.len(), 1);

    // Remords : la réputation suit l'étiquette, sans compter deux fois
    relocate(&jean, first, &jean.inbox).await;
    trainer.train_pending().await.expect("étiquette changée");
    let counts: Vec<String> = bench
        .values("SELECT VALUE string::concat(<string> ham, ' ', <string> spam) FROM mail_spam_reputation WHERE kind = 'from';")
        .await;
    assert_eq!(counts, vec!["1 0".to_string()]);
    send(&server, "jean@alpha.test", &text("troisieme")).await;
    assert_eq!(messages_in(&bench, &jean.inbox).await.len(), 2);
    let snapshot = metrics(&server);
    assert_eq!(snapshot["tag.REP_SENDER_SPAM"], 1, "{snapshot:?}");
    assert_eq!(snapshot["tag.REP_SENDER_HAM"], 1);
}

/// Décision J50 : un arrêt brutal entre l'écriture d'un fichier de modèle et sa validation.
#[tokio::test]
async fn a_model_file_written_but_never_validated_is_deleted_and_no_other() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    small_threshold(&bench, 1).await;
    let server = serve(&bench, node("n1")).await;
    let trainer = trainer(&server);
    let cancel = CancellationToken::new();
    teach(&bench, &jean, "alpha", 3).await;
    trainer.train_pending().await.expect("première version");
    let announced: i64 = bench
        .value("RETURN array::len((SELECT VALUE writing FROM ONLY mail_spam_model:alpha));")
        .await;
    assert_eq!(announced, 0);
    let files = || async {
        let mut keys: Vec<String> = bench
            .values("SELECT VALUE key FROM storage_object WHERE string::contains(key, 'spam-model/') AND state != 'deleted';")
            .await;
        keys.sort();
        keys
    };
    let current: String = bench
        .value("RETURN (SELECT VALUE object.key FROM ONLY mail_spam_model:alpha);")
        .await;
    let bucket: String = bench
        .value("RETURN <string> (SELECT VALUE id FROM ONLY storage_bucket WHERE tenant = auth_organization:alpha AND name = 'lyxal-mail' LIMIT 1);")
        .await;
    // Écrits puis abandonnés : `orphelin` annoncé, `etranger` jamais annoncé
    for key in ["spam-model/orphelin", "spam-model/etranger"] {
        bench
            .storage
            .put(
                PutRequest {
                    bucket: bucket.clone(),
                    key: key.to_string(),
                    filename: "model.bin".to_string(),
                    content_type: Some("application/octet-stream".to_string()),
                    size: Some(3),
                },
                futures::stream::iter([Ok::<Bytes, std::convert::Infallible>(Bytes::from_static(
                    b"abc",
                ))]),
            )
            .await
            .expect("fichier");
    }
    // En cours d'écriture, annoncé et jamais commencé, annoncé il y a deux jours, courant
    bench
        .run(&format!(
            "LET $begun = fn::storage_object_begin({{ bucket: '{bucket}', key: 'spam-model/en-cours', filename: 'model.bin', declared_size: 3 }}); IF !$begun.ok {{ THROW $begun.error.code; }};
             UPDATE mail_spam_model:alpha SET writing = [{{ key: 'spam-model/orphelin', at: time::now() }}, {{ key: 'spam-model/en-cours', at: time::now() }}, {{ key: 'spam-model/absent', at: time::now() }}, {{ key: 'spam-model/ancien', at: time::now() - 2d }}, {{ key: '{current}', at: time::now() }}];"
        ))
        .await;

    let report = trainer.retrain_due(&cancel).await.expect("passage");
    assert_eq!(
        (report.retrained, report.files_removed, report.failed),
        (0, 1, 0)
    );
    let mut kept = vec![
        current.clone(),
        "spam-model/en-cours".to_string(),
        "spam-model/etranger".to_string(),
    ];
    kept.sort();
    assert_eq!(files().await, kept);
    let writing: String = bench
        .value(
            "RETURN array::join((SELECT VALUE writing.key FROM ONLY mail_spam_model:alpha), ' ');",
        )
        .await;
    assert_eq!(writing, "spam-model/en-cours spam-model/absent");

    // Le modèle courant se lit toujours
    let other = serve(&bench, node("n2")).await;
    send(
        &other,
        "jean@alpha.test",
        &message("lu", &words(&HAM_WORDS, 7), ""),
    )
    .await;
    assert_eq!(self::trainer(&other).load_requested().await, 1);
}

#[tokio::test]
async fn a_changed_label_retrains_the_model_and_replaced_files_are_deleted() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    small_threshold(&bench, 1).await;
    let server = serve(&bench, node("n1")).await;
    let spam = teach(&bench, &jean, "alpha", 10).await;
    let trainer = trainer(&server);
    let cancel = CancellationToken::new();
    trainer.train_pending().await.expect("premier lot");

    // Rien de changé : pas de réentraînement
    let idle = trainer.retrain_due(&cancel).await.expect("passage");
    assert_eq!((idle.retrained, idle.failed), (0, 0));

    // Remords : cinq messages reviennent en boîte
    relocate(&jean, spam[..5].to_vec(), &jean.inbox).await;
    trainer.train_pending().await.expect("second lot");
    let report = trainer.retrain_due(&cancel).await.expect("réentraînement");
    assert_eq!(
        (report.retrained, report.samples, report.failed),
        (1, 20, 0),
        "{report:?}"
    );
    let state = model(&bench, "alpha").await;
    assert_eq!(
        (state.version, state.ham_samples, state.spam_samples),
        (3, 15, 5)
    );
    // Pages de l'entraîneur : la suite rendue se redonne telle quelle, sans doublon ni manque
    let mut params = SpamSamplePageParams {
        tenant: "auth_organization:alpha".to_string(),
        label: SpamLabel::Ham,
        trained: true,
        cursor: None,
        limit: 4,
    };
    let mut seen = BTreeSet::new();
    let mut pages = 0;
    loop {
        let page = bench
            .system
            .spam_sample_page(params.clone())
            .await
            .expect("page");
        pages += 1;
        for sample in &page.samples {
            assert!(seen.insert(sample.sample.to_sql()));
        }
        params.cursor = page.cursor;
        if params.cursor.is_none() {
            break;
        }
    }
    assert_eq!((pages, seen.len()), (4, 15));
    let again = trainer.retrain_due(&cancel).await.expect("rien à refaire");
    assert_eq!(again.retrained, 0);

    // Un seul fichier de modèle reste, celui de la version courante, et il se lit
    let files: i64 = bench
        .value("RETURN count(SELECT id FROM storage_object WHERE string::contains(<string> key, 'spam-model/') AND state = 'available');")
        .await;
    assert_eq!(files, 1);
    let other = serve(&bench, node("n2")).await;
    let raw = message("lu", &words(&HAM_WORDS, 77), "");
    send(&other, "jean@alpha.test", &raw).await;
    self::trainer(&other).load_requested().await;
    let raw = message("lu2", &words(&HAM_WORDS, 78), "");
    send(&other, "jean@alpha.test", &raw).await;
    assert_eq!(metrics(&other)["classifier.consulted"], 1);
    assert!(!trainer.retraining_failing());
}

#[tokio::test]
async fn erased_contents_lost_files_and_dead_nodes_do_not_stop_learning() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    small_threshold(&bench, 1).await;
    let server = serve(&bench, node("n1")).await;
    let trainer = trainer(&server);
    let spam = teach(&bench, &jean, "alpha", 6).await;

    // Un nœud a réservé le lot puis s'est arrêté : rien à prendre avant la fin de son bail
    let claimed = bench
        .system
        .spam_sample_claim(SpamSampleClaimParams {
            node: "mort".to_string(),
            generation: 1,
            limit: None,
            lease_seconds: None,
        })
        .await
        .expect("réservation");
    assert_eq!(claimed.samples.len(), 12);
    assert_eq!(trainer.train_pending().await.expect("rien").claimed, 0);
    bench
        .run("UPDATE mail_spam_sample SET lease.until = time::now() - 1s;")
        .await;

    // Un contenu effacé avant d'être appris : marqué appris sans traits, jamais repris
    bench.run(&format!("DELETE {};", spam[0])).await;
    let object: String = bench
        .value("RETURN <string> (SELECT VALUE content.object FROM ONLY mail_spam_sample WHERE label = 'ham' LIMIT 1);")
        .await;
    corrupt(&bench, &object).await;
    let report = trainer.train_pending().await.expect("lot");
    assert_eq!(report.versions, 1, "{report:?}");
    assert!(metrics(&server)["learning.samples_unreadable"] >= 1);
    assert_eq!(trainer.train_pending().await.expect("rien").claimed, 0);

    // Fichier du modèle altéré (sa suppression est refusée tant qu'il est courant) : un nœud neuf
    // remet les messages sans classifieur
    let file: String = bench
        .value("RETURN <string> (SELECT VALUE object FROM ONLY mail_spam_model LIMIT 1);")
        .await;
    assert!(bench.storage.delete(&file).await.is_err());
    corrupt(&bench, &file).await;
    let other = serve(&bench, node("n2")).await;
    for id in ["p1", "p2"] {
        send(
            &other,
            "jean@alpha.test",
            &message(id, &words(&SPAM_WORDS, 50), ""),
        )
        .await;
        self::trainer(&other).load_requested().await;
    }
    assert_eq!(metrics(&other)["classifier.not_cached"], 2);
    // L'apprentissage suivant reconstruit le modèle des traits gardés
    let more = deposit(
        &bench,
        &jean,
        "alpha",
        SpecialUse::Inbox,
        message("suite", &words(&SPAM_WORDS, 51), ""),
    )
    .await;
    relocate(&jean, vec![more], &folder(&bench, &jean, "junk").await).await;
    let report = trainer.train_pending().await.expect("reconstruit");
    assert_eq!((report.trained, report.versions), (1, 1));

    // Remise à zéro : plus aucun verdict du classifieur, sur aucun nœud, même modèle en mémoire
    bench
        .system
        .spam_model_reset(SpamModelRefParams {
            tenant: Some("auth_organization:alpha".to_string()),
        })
        .await
        .expect("remise à zéro");
    let before = metrics(&server).get("classifier.consulted").copied();
    send(
        &server,
        "jean@alpha.test",
        &message("zero", &words(&SPAM_WORDS, 52), ""),
    )
    .await;
    assert_eq!(
        metrics(&server).get("classifier.consulted").copied(),
        before
    );
}

/// Texte de `count` mots de six lettres tirés d'un vocabulaire de `size` mots.
fn long_text(seed: u64, count: usize, size: u64) -> String {
    let mut state = seed;
    let mut text = String::with_capacity(count * 7);
    for index in 0..count {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let mut word = (state >> 33) % size;
        for _ in 0..6 {
            text.push(char::from(b'a' + (word % 26) as u8));
            word = word / 26 + word.wrapping_mul(31) % 7;
        }
        text.push_str(if index % 12 == 11 { "\r\n" } else { " " });
    }
    text
}

/// Mesures du plan (§12), à lancer seules et en version optimisée :
/// `cargo test --release -p lyxal_mail --test it -- --ignored --nocapture spam_learning_measures`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "mesure"]
async fn spam_learning_measures() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    small_threshold(&bench, 1).await;
    let server = serve(&bench, node("n1")).await;
    let trainer = trainer(&server);

    // 200 échantillons de 10 Kio (contenus lus, déchiffrés, découpés, hachés, appris)
    let (mut spam, mut ham) = (Vec::new(), Vec::new());
    for rank in 0..100 {
        let text = long_text(rank, 1_460, 20_000);
        let raw = message(&format!("s{rank}"), &format!("casino {text}"), "");
        spam.push(deposit(&bench, &jean, "alpha", SpecialUse::Inbox, raw).await);
        let text = long_text(rank + 1_000, 1_460, 20_000);
        let raw = message(&format!("h{rank}"), &format!("chantier {text}"), "");
        ham.push(deposit(&bench, &jean, "alpha", SpecialUse::Junk, raw).await);
    }
    let junk = folder(&bench, &jean, "junk").await;
    relocate(&jean, spam, &junk).await;
    relocate(&jean, ham, &jean.inbox).await;
    let started = std::time::Instant::now();
    let report = trainer.train_pending().await.expect("lot");
    println!(
        "MESURE lot en ligne de {} échantillons de 10 Kio : {:?}",
        report.trained,
        started.elapsed()
    );

    // Verdicts : message de 5 000 mots distincts, 1 puis 2 comptes
    for (id, to) in [
        ("un", vec!["jean@alpha.test"]),
        ("deux", vec!["jean@alpha.test", "marie@alpha.test"]),
    ] {
        let before = metrics(&server);
        for rank in 0..25 {
            let raw = message(
                &format!("{id}{rank}"),
                &long_text(9_000 + rank, 5_000, 4_000_000_000),
                "",
            );
            let (mut client, _) = Client::connect(&server).await;
            client.cmd("EHLO client.ailleurs.test").await;
            let reply = client.transaction("paul@ailleurs.test", &to, &raw).await;
            assert!(reply.starts_with("250 "), "{reply}");
        }
        let after = metrics(&server);
        let delta = |name: &str| {
            after.get(name).copied().unwrap_or(0) - before.get(name).copied().unwrap_or(0)
        };
        println!(
            "MESURE verdict du classifieur, 5 000 mots, {} compte(s) : {} µs en moyenne ({} consultations) ; temps 1 de l'analyse, jetons compris {} µs",
            to.len(),
            delta("classify_micros") / delta("classify_count").max(1),
            delta("classify_count"),
            delta("phase1_micros") / delta("phase1_count").max(1),
        );
    }

    // Réentraînement complet de 10 000 échantillons gardés (fiches recopiées, garde levée
    // pour cette mesure : une vraie fiche a la clé de son compte et de son contenu)
    bench
        .run("REMOVE EVENT mail_spam_sample_guard ON TABLE mail_spam_sample; LET $kept = (SELECT * OMIT id FROM mail_spam_sample WHERE state = 'trained'); FOR $copy IN 1..50 { INSERT INTO mail_spam_sample $kept; };")
        .await;
    bench
        .run("UPDATE mail_spam_model SET relabeled_at = time::now();")
        .await;
    let started = std::time::Instant::now();
    let report = trainer
        .retrain_due(&CancellationToken::new())
        .await
        .expect("réentraînement");
    println!(
        "MESURE réentraînement : {report:?} en {:?}",
        started.elapsed()
    );
    let sizes: Vec<i64> = bench
        .values("SELECT VALUE object.size FROM mail_spam_model;")
        .await;
    let features: i64 = bench
        .value("RETURN math::max(SELECT VALUE bytes::len(features) FROM mail_spam_sample WHERE features IS NOT NONE);")
        .await;
    println!("MESURE fichier du modèle (2^20 par défaut) : {sizes:?} octets ; traits d'un échantillon : {features} octets au plus");
}

/// Coût d'un déplacement vers « Junk », échantillon compris (plan du lot 11, §12) : apprentissage
/// coupé, puis actif ; un message à la fois, puis 1 000 en deux appels (500 au plus par appel).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "mesure"]
async fn spam_learning_move_measures() {
    let bench = bench().await;
    let (_, jean, _) = people(&bench).await;
    let junk = folder(&bench, &jean, "junk").await;
    for round in 0..2 {
        for learning in [false, true] {
            bench
                .run(&format!(
                    "RETURN fn::mail_settings_set({{ spam_learning: {learning} }});"
                ))
                .await;
            let mut messages = Vec::new();
            for rank in 0..1_100 {
                let raw = message(&format!("d{round}{learning}{rank}"), "bonjour", "");
                messages.push(deposit(&bench, &jean, "alpha", SpecialUse::Inbox, raw).await);
            }
            let whole = messages.split_off(100);
            let mut times = Vec::new();
            for one in messages {
                let started = std::time::Instant::now();
                relocate(&jean, vec![one], &junk).await;
                times.push(started.elapsed());
            }
            times.sort();
            let started = std::time::Instant::now();
            for part in whole.chunks(500) {
                relocate(&jean, part.to_vec(), &junk).await;
            }
            println!(
                "MESURE déplacement, apprentissage {learning} : un message p50 {:?}, p95 {:?} ; 1 000 messages {:?}",
                times[50],
                times[95],
                started.elapsed()
            );
        }
    }
}
