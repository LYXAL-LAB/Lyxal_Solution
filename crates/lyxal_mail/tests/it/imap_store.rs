// SPDX-License-Identifier: AGPL-3.0-only

//! Contrats SurrealQL du lot 8b vus du Rust (`MailStore`, session du titulaire) : abonnements,
//! dossiers créés et renommés par chemin, projections `uid` et `flags`, écritures désignées par
//! UID (`MessageTarget::Uids`), effacement en mode `all`, recherche sur les métadonnées
//! (`SearchNode`, notation postfixe), réglage `max_keywords_per_mailbox`. Les règles sont
//! essayées par `tests/imap.test.surql` ; ici, l'écriture et la lecture des types Rust.

use bytes::Bytes;
use lyxal_mail::models::{
    ExpungeParams, FlagsSetParams, MailboxCreateParams, MailboxRefParams, MailboxUpdateParams,
    MessageListParams, MessageSearchParams, MessageTarget, SearchHeader, SearchNode,
    SettingsGetParams, SettingsSetParams, SubscriptionListParams, SubscriptionSetParams,
    SystemFlag, TransferParams, UidRange,
};
use lyxal_mail::{Delivery, DeliveryFlags, MailError};
use lyxal_surreal::{Datetime, ToSql};

use crate::support::{bench, code};

fn message(subject: &str, from: &str) -> Bytes {
    Bytes::from(format!(
        "From: {from}\r\nTo: Jean <jean@alpha.test>\r\nSubject: {subject}\r\nDate: Tue, 3 Nov 2026 10:00:00 +0100\r\nMessage-ID: <{subject}@ailleurs.test>\r\n\r\nBonjour.\r\n"
    ))
}

#[tokio::test]
async fn imap_contracts_round_trip_through_rust_types() {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let store = &jean.store;

    // Abonnements : six dossiers abonnés, nom inexistant, désabonnement
    let state = store
        .subscription_set(SubscriptionSetParams {
            path: "Projets/Futur".to_string(),
            subscribed: true,
            account: None,
        })
        .await
        .expect("abonnement");
    assert!(state.subscribed);
    assert_eq!(state.path, "Projets/Futur");
    let page = store
        .subscription_list(SubscriptionListParams::default())
        .await
        .expect("abonnements");
    assert_eq!(page.items.len(), 7);
    let future = page
        .items
        .iter()
        .find(|item| item.path == "Projets/Futur")
        .expect("abonnement inexistant");
    assert!(!future.exists);
    assert_eq!(page.next, None);
    // Lecture page par page : le curseur rend tous les abonnements, sans doublon ni manque
    let mut paged = Vec::new();
    let mut after = None;
    loop {
        let part = store
            .subscription_list(SubscriptionListParams {
                after: after.take(),
                limit: Some(3),
                ..SubscriptionListParams::default()
            })
            .await
            .expect("page d'abonnements");
        paged.extend(part.items);
        match part.next {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    assert_eq!(paged, page.items);

    // Dossiers par chemin : parents créés et abonnés, renommage suivi par les abonnements
    let created = store
        .mailbox_create(MailboxCreateParams {
            path: Some("Projets/2026".to_string()),
            ..MailboxCreateParams::default()
        })
        .await
        .expect("création par chemin");
    assert_eq!(created.path, "Projets/2026");
    assert_eq!((created.deleted_count, created.keywords.len()), (0, 0));
    assert_eq!(created.keywords_full, None);
    let parent = created.parent.clone().expect("parent créé").to_sql();
    let renamed = store
        .mailbox_update(MailboxUpdateParams {
            mailbox: parent,
            path: Some("Clients/Projets".to_string()),
            ..MailboxUpdateParams::default()
        })
        .await
        .expect("renommage par chemin");
    assert_eq!(renamed.path, "Clients/Projets");
    let paths: Vec<String> = store
        .subscription_list(SubscriptionListParams::default())
        .await
        .expect("abonnements")
        .items
        .into_iter()
        .map(|item| item.path)
        .filter(|path| path.starts_with("Clients"))
        .collect();
    assert_eq!(
        paths,
        [
            "Clients",
            "Clients/Projets",
            "Clients/Projets/2026",
            "Clients/Projets/Futur"
        ]
    );

    // Trois messages dans la boîte de réception (UID 1 à 3)
    for (rank, (subject, from)) in [
        ("facture", "Compta <compta@dupont.test>"),
        ("chantier", "Paul <paul@chantier.test>"),
        ("devis", "Compta <compta@dupont.test>"),
    ]
    .into_iter()
    .enumerate()
    {
        bench
            .ingest
            .deliver(
                store,
                Delivery {
                    account: jean.account.clone(),
                    mailbox: jean.inbox.clone(),
                    raw: message(subject, from),
                    received_at: None,
                    flags: DeliveryFlags {
                        seen: rank == 1,
                        keywords: vec!["Projet".to_string()],
                        ..DeliveryFlags::default()
                    },
                },
            )
            .await
            .expect("dépôt");
    }

    // Projections uid et flags, UID épars
    let uids = store
        .message_list_uids(MessageListParams {
            mailbox: jean.inbox.clone(),
            fields: Some("uid".to_string()),
            limit: Some(2),
            ..MessageListParams::default()
        })
        .await
        .expect("UID");
    assert_eq!(uids.items, [1, 2]);
    assert_eq!(uids.next.and_then(|next| next.uid_min), Some(3));
    let flags = store
        .message_list_flags(MessageListParams {
            mailbox: jean.inbox.clone(),
            fields: Some("flags".to_string()),
            uids: Some(vec![3, 2, 99]),
            ..MessageListParams::default()
        })
        .await
        .expect("drapeaux");
    assert_eq!(
        flags
            .items
            .iter()
            .map(|row| (row.uid, row.seen))
            .collect::<Vec<_>>(),
        [(2, true), (3, false)]
    );
    assert_eq!(flags.items[0].keywords, ["projet"]);

    // Écritures par UID : drapeaux (état rendu), copie (COPYUID), déplacement
    let set = store
        .message_flags_set(FlagsSetParams {
            selection: MessageTarget::Uids {
                mailbox: jean.inbox.clone(),
                uids: vec![1, 2, 99],
            },
            add: Some(vec!["$deleted".to_string()]),
            ..FlagsSetParams::default()
        })
        .await
        .expect("drapeaux par UID");
    assert_eq!(set.updated.len(), 2);
    assert!(set.updated.iter().all(|row| row.deleted));
    assert!(set.unchanged.is_empty() && set.conflicts.is_empty());
    let inbox = store
        .mailbox_get(MailboxRefParams {
            mailbox: jean.inbox.clone(),
        })
        .await
        .expect("dossier");
    assert_eq!(inbox.deleted_count, 2);
    assert_eq!(inbox.keywords, ["projet"]);
    assert_eq!(inbox.keywords_full, Some(false));
    let copied = store
        .message_copy(TransferParams {
            selection: MessageTarget::Uids {
                mailbox: jean.inbox.clone(),
                uids: vec![3],
            },
            target: jean.archive.clone(),
        })
        .await
        .expect("copie par UID");
    assert_eq!((copied.copied[0].source_uid, copied.copied[0].uid), (3, 1));
    let archive = store
        .mailbox_get(MailboxRefParams {
            mailbox: jean.archive.clone(),
        })
        .await
        .expect("dossier");
    assert_eq!(copied.uid_validity, archive.uid_validity);
    let moved = store
        .message_move(TransferParams {
            selection: MessageTarget::Uids {
                mailbox: jean.inbox.clone(),
                uids: vec![2],
            },
            target: jean.archive.clone(),
        })
        .await
        .expect("déplacement par UID");
    assert_eq!((moved.moved[0].from_uid, moved.moved[0].uid), (2, 2));

    // Recherche : programme postfixe, en-tête et drapeau
    let found = store
        .message_search(MessageSearchParams {
            mailbox: jean.inbox.clone(),
            criteria: vec![
                SearchNode::Header {
                    field: SearchHeader::From,
                    value: "COMPTA".to_string(),
                },
                SearchNode::Flag {
                    name: SystemFlag::Deleted,
                },
                SearchNode::Not,
                SearchNode::And { count: 2 },
            ],
            uid_min: None,
            uid_max: None,
            limit: None,
            texts: None,
        })
        .await
        .expect("recherche");
    assert_eq!(found.uids, [3]);
    assert_eq!((found.scanned, found.next_uid), (2, None));
    let every = store
        .message_search(MessageSearchParams {
            mailbox: jean.archive.clone(),
            criteria: vec![
                SearchNode::Uid {
                    ranges: vec![UidRange { min: 1, max: 1 }],
                },
                SearchNode::ReceivedSince {
                    value: Datetime::from_timestamp(0, 0).expect("date"),
                },
                SearchNode::Keyword {
                    value: "PROJET".to_string(),
                },
                SearchNode::Or { count: 3 },
                SearchNode::All,
                SearchNode::And { count: 2 },
            ],
            uid_min: Some(1),
            uid_max: None,
            limit: Some(1000),
            texts: None,
        })
        .await
        .expect("recherche");
    assert_eq!(every.uids, [1, 2]);

    // Effacement par UID (\Deleted seulement), puis en mode all
    let expunged = store
        .message_expunge(ExpungeParams {
            mailbox: jean.inbox.clone(),
            uids: Some(vec![1, 3]),
            ..ExpungeParams::default()
        })
        .await
        .expect("UID EXPUNGE");
    assert_eq!(
        expunged
            .expunged
            .iter()
            .map(|entry| entry.uid)
            .collect::<Vec<_>>(),
        [1]
    );
    let emptied = store
        .message_expunge(ExpungeParams {
            mailbox: jean.archive.clone(),
            all: Some(true),
            ..ExpungeParams::default()
        })
        .await
        .expect("vidage");
    assert_eq!((emptied.expunged.len(), emptied.more), (2, false));
    assert_eq!(
        code(
            store
                .message_expunge(ExpungeParams {
                    mailbox: jean.archive.clone(),
                    uids: Some(vec![1]),
                    all: Some(true),
                    ..ExpungeParams::default()
                })
                .await
                .map_err(MailError::from)
        ),
        "MAIL_INVALID_PARAMETERS"
    );

    // Réglage des mots-clés par dossier (session système)
    let stored = bench
        .system
        .settings_set(SettingsSetParams {
            tenant: Some("auth_organization:alpha".to_string()),
            max_keywords_per_mailbox: Some(200),
            ..SettingsSetParams::default()
        })
        .await
        .expect("réglage");
    assert_eq!(stored.max_keywords_per_mailbox, Some(200));
    let view = bench
        .system
        .settings_get(SettingsGetParams {
            tenant: Some("auth_organization:alpha".to_string()),
        })
        .await
        .expect("réglages");
    assert_eq!(view.effective.max_keywords_per_mailbox, 200);
}
