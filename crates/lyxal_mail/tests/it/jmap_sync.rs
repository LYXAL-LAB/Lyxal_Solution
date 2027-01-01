// SPDX-License-Identifier: AGPL-3.0-only

//! Synchronisation JMAP (sous-lot 12a), par un modèle aléatoire (plan du lot 12, §14) : des suites
//! tirées au hasard de dépôts, drapeaux, `\Deleted` posé puis retiré, déplacements, copies,
//! effacements, dossiers créés, supprimés, changés de rôle ou d'abonnement. Des clients simulés
//! n'appliquent que les réponses des fonctions `/changes`, chacun à sa taille de page et à ses
//! moments ; après chaque synchronisation, leur état est identique à une lecture complète, pour
//! les messages, les fils, les dossiers et leurs compteurs (recalculés ici, sans la base).
//!
//! Une partie des écritures passe par les méthodes JMAP (sous-lot 12e), plusieurs objets par
//! appel : leur `oldState` est l'état d'avant, leur `newState` celui d'après, et chaque objet
//! annoncé fait est exactement comme demandé.
//!
//! D'autres clients tiennent une liste par `fn::mail_email_query_changes`, du compte entier ou d'un
//! dossier, ou par `Email/queryChanges`, filtrée au hasard : à chaque synchronisation, elle est
//! identique, dans le même ordre, à la requête relancée.
//!
//! Une suite se rejoue par sa graine : `LYXAL_JMAP_SEED=<n> cargo test -p lyxal_mail jmap_sync`.
//! `LYXAL_JMAP_STEPS` allonge les suites.

use std::collections::{BTreeMap, BTreeSet};

use bytes::Bytes;
use lyxal_mail::models::{
    EmailQueryChangesParams, EmailQueryParams, ExpungeParams, FlagsSetParams, JmapChanges,
    JmapStates, MailValue, Mailbox, MailboxCreateParams, MailboxDeleteParams, MailboxListParams,
    MailboxUpdateParams, MessageTarget, SubscriptionSetParams, SyncPoint, TransferParams,
};
use lyxal_mail::{AccountGrant, Delivery, DeliveryFlags, MailError, MailResult};
use lyxal_surreal::{SurrealValue, ToSql};
use serde_json::{json, Map, Value};

use crate::jmap_write::Jmap;
use crate::support::{bench, code, Bench, Person};

/// Objets d'un type : identifiant → (propriétés, compteurs).
type Objects = BTreeMap<String, (String, String)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Email,
    Thread,
    Mailbox,
}

const KINDS: [Kind; 3] = [Kind::Email, Kind::Thread, Kind::Mailbox];

impl Kind {
    fn state(self, states: &JmapStates) -> i64 {
        match self {
            Kind::Email => states.email,
            Kind::Thread => states.thread,
            Kind::Mailbox => states.mailbox,
        }
    }
}

/// Fiche d'un message, lue entière.
#[derive(Debug, Clone, SurrealValue)]
struct Row {
    id: String,
    mailbox: String,
    email_id: String,
    thread: String,
    seen: bool,
    answered: bool,
    flagged: bool,
    deleted: bool,
    draft: bool,
    keywords: Vec<String>,
}

impl Row {
    fn unread(&self) -> bool {
        !self.seen && !self.draft
    }
}

/// Lecture complète du compte.
struct Truth {
    objects: [Objects; 3],
    states: JmapStates,
    rows: Vec<Row>,
    boxes: Vec<Mailbox>,
}

/// Client qui ne tient son état que par les réponses `/changes`.
struct Client {
    limit: i64,
    objects: [Objects; 3],
    points: [SyncPoint; 3],
}

/// Client qui ne tient les résultats d'une requête que par `queryChanges`.
struct ListClient {
    /// Dossier de la requête ; `None` : tout le compte.
    mailbox: Option<String>,
    ids: Vec<String>,
    state: i64,
}

/// Comme [`ListClient`], par JMAP, pour une requête filtrée.
struct FilteredClient {
    query: Value,
    ids: Vec<String>,
    state: Value,
    /// Purges faites au dernier état.
    purges: usize,
}

struct Scene<'a> {
    bench: &'a Bench,
    jean: &'a Person,
    grant: AccountGrant,
    rng: fastrand::Rng,
    messages: usize,
    folders: usize,
    /// Purges de pierres tombales faites.
    purges: usize,
    jmap: Jmap,
}

impl Scene<'_> {
    async fn truth(&self) -> Truth {
        let account = &self.jean.account;
        let rows: Vec<Row> = self
            .bench
            .values(&format!(
                "SELECT <string> id AS id, <string> mailbox AS mailbox, email_id, thread, seen, \
                 answered, flagged, deleted, draft, keywords FROM mail_message WHERE account = {account}"
            ))
            .await;
        let subscribed: BTreeSet<String> = self
            .bench
            .values::<String>(&format!(
                "SELECT VALUE path FROM mail_subscription WHERE account = {account}"
            ))
            .await
            .into_iter()
            .collect();
        let boxes = self
            .bench
            .system
            .mailbox_list(MailboxListParams {
                account: Some(account.clone()),
            })
            .await
            .expect("dossiers");
        let shown: Vec<&Row> = rows.iter().filter(|row| !row.deleted).collect();
        let trash = boxes
            .iter()
            .find(|mailbox| mailbox.role.as_deref() == Some("trash"))
            .map(|mailbox| mailbox.id.to_sql());
        let is_trash = |mailbox: &str| trash.as_deref() == Some(mailbox);

        let mut emails = Objects::new();
        let mut threads: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
        for row in &shown {
            let shape = format!(
                "{} {} {} {} {} {} {:?}",
                row.mailbox,
                row.thread,
                row.seen,
                row.answered,
                row.flagged,
                row.draft,
                row.keywords
            );
            assert!(emails
                .insert(row.email_id.clone(), (shape, String::new()))
                .is_none());
            threads
                .entry(row.thread.clone())
                .or_default()
                .insert(&row.email_id);
        }
        let mut folders = Objects::new();
        for mailbox in &boxes {
            let id = mailbox.id.to_sql();
            let mine: Vec<&&Row> = shown.iter().filter(|row| row.mailbox == id).collect();
            let here: BTreeSet<&str> = mine.iter().map(|row| row.thread.as_str()).collect();
            // RFC 8621 §2 : la corbeille compte à part
            let unread: BTreeSet<&str> = shown
                .iter()
                .filter(|row| {
                    row.unread()
                        && if is_trash(&id) {
                            row.mailbox == id
                        } else {
                            !is_trash(&row.mailbox)
                        }
                })
                .map(|row| row.thread.as_str())
                .collect();
            let expected = (
                mine.len() as i64,
                mine.iter().filter(|row| row.unread()).count() as i64,
                here.len() as i64,
                here.intersection(&unread).count() as i64,
            );
            let kept = (
                mailbox.visible_total,
                mailbox.unread,
                mailbox.total_threads,
                mailbox.unread_threads,
            );
            assert_eq!(kept, expected, "compteurs de {}", mailbox.path);
            let shape = format!(
                "{} {:?} {:?} {} {}",
                mailbox.name,
                mailbox.parent,
                mailbox.role,
                mailbox.sort_order,
                subscribed.contains(&mailbox.path)
            );
            let key = id.trim_start_matches("mail_mailbox:").to_string();
            folders.insert(key, (shape, format!("{expected:?}")));
        }
        let threads = threads
            .into_iter()
            .map(|(id, emails)| (id, (format!("{emails:?}"), String::new())))
            .collect();
        let states = self
            .bench
            .system
            .jmap_states(self.grant.scope())
            .await
            .expect("états");
        Truth {
            objects: [emails, threads, folders],
            states,
            rows,
            boxes,
        }
    }

    /// Un appel `/changes` appliqué au client ; vrai s'il est à jour.
    async fn page(&self, client: &mut Client, kind: Kind, truth: &Truth) -> bool {
        let at = kind as usize;
        let from = client.points[at];
        let params = self.grant.changes(from, Some(client.limit));
        let system = &self.bench.system;
        let answer: MailResult<(JmapChanges, bool)> = match kind {
            Kind::Email => system.email_changes(params).await.map(|c| (c, false)),
            Kind::Thread => system.thread_changes(params).await.map(|c| (c, false)),
            Kind::Mailbox => system
                .mailbox_changes(params)
                .await
                .map(|c| (c.changes, c.counters_only)),
        }
        .map_err(MailError::from);
        let (changes, counters_only) = match answer {
            Ok(answer) => answer,
            Err(error) => {
                // cannotCalculateChanges : le client relit tout
                assert!(
                    ["MAIL_CHANGES_UNAVAILABLE", "MAIL_CHANGES_TOO_OLD"]
                        .contains(&error.code().as_str()),
                    "{error:?}"
                );
                client.objects[at] = truth.objects[at].clone();
                client.points[at] = SyncPoint::at(kind.state(&truth.states));
                return true;
            }
        };
        let all: Vec<&String> = [&changes.created, &changes.updated, &changes.destroyed]
            .into_iter()
            .flatten()
            .collect();
        assert!(all.len() as i64 <= client.limit, "page trop longue");
        assert_eq!(
            all.iter().collect::<BTreeSet<_>>().len(),
            all.len(),
            "un identifiant dans deux listes : {changes:?}"
        );
        assert!(changes.state > from.state || !changes.more, "sans avance");

        let held = &mut client.objects[at];
        for id in &changes.destroyed {
            held.remove(id);
        }
        for id in &changes.updated {
            assert!(held.contains_key(id), "{kind:?} modifié inconnu : {id}");
        }
        for id in changes.created.iter().chain(&changes.updated) {
            let mut current = truth.objects[at]
                .get(id)
                .unwrap_or_else(|| panic!("{kind:?} rendu mais absent : {id}"))
                .clone();
            if counters_only && changes.updated.contains(id) {
                current.0.clone_from(&held[id].0);
            }
            held.insert(id.clone(), current);
        }
        client.points[at] = changes.next();
        !changes.more
    }

    async fn sync(&self, client: &mut Client, truth: &Truth) {
        for kind in KINDS {
            while !self.page(client, kind, truth).await {}
            let at = kind as usize;
            assert_eq!(
                client.objects[at], truth.objects[at],
                "{kind:?} par pages de {}",
                client.limit
            );
        }
    }

    /// Requête entière, par fenêtres de `window` fiches ; contrôlée contre les fiches lues.
    async fn listed(&self, mailbox: Option<&str>, window: i64, truth: &Truth) -> Vec<String> {
        let mut params = EmailQueryParams {
            mailbox: mailbox.map(str::to_owned),
            limit: Some(window),
            ..self.grant.query()
        };
        let mut ids = Vec::new();
        loop {
            let system = &self.bench.system;
            let page = system.email_query(params.clone()).await.expect("requête");
            assert_eq!(page.state, truth.states.email);
            assert!(page.matched.is_none() && page.unindexed.is_empty());
            ids.extend(page.rows.into_iter().map(|row| row.id));
            params.after = page.next;
            if params.after.is_none() {
                break;
            }
        }
        let expected: BTreeSet<&str> = truth
            .rows
            .iter()
            .filter(|row| !row.deleted && mailbox.is_none_or(|mailbox| row.mailbox == mailbox))
            .map(|row| row.email_id.as_str())
            .collect();
        assert_eq!(ids.len(), expected.len(), "doublon ou manque");
        assert_eq!(
            ids.iter().map(String::as_str).collect::<BTreeSet<_>>(),
            expected
        );
        ids
    }

    async fn sync_list(&mut self, client: &mut ListClient, truth: &Truth) {
        let window = self.rng.i64(1..=9);
        let full = self.listed(client.mailbox.as_deref(), window, truth).await;
        let max_changes = self.rng.bool().then_some(3);
        let changes = self
            .bench
            .system
            .email_query_changes(EmailQueryChangesParams {
                account: self.grant.query().account,
                since: client.state,
                mailbox: client.mailbox.clone(),
                max_changes,
            })
            .await
            .map_err(MailError::from);
        match changes {
            Ok(changes) => {
                assert_eq!(changes.state, truth.states.email);
                assert_eq!(changes.total, full.len() as i64);
                let count = changes.removed.len() + changes.added.len();
                assert!(max_changes.is_none_or(|max| count <= max as usize));
                client.ids.retain(|id| !changes.removed.contains(id));
                for added in changes.added {
                    assert!(!client.ids.contains(&added.id), "ajouté mais déjà là");
                    client.ids.insert(added.rank as usize, added.id);
                }
                assert_eq!(client.ids, full, "requête sur {:?}", client.mailbox);
            }
            Err(error) => {
                let code = error.code();
                let expected = match code.as_str() {
                    "MAIL_QUERY_CHANGES_TOO_MANY" => max_changes.is_some(),
                    "MAIL_QUERY_CHANGES_UNSUPPORTED" => client.mailbox.as_ref().is_some_and(|id| {
                        truth.boxes.iter().all(|mailbox| mailbox.id.to_sql() != *id)
                    }),
                    code => ["MAIL_CHANGES_UNAVAILABLE", "MAIL_CHANGES_TOO_OLD"].contains(&code),
                };
                assert!(expected, "{error:?}");
                client.ids = full;
            }
        }
        client.state = truth.states.email;
    }

    /// Filtre tiré au hasard, parmi ceux dont `Email/queryChanges` sait suivre les résultats.
    fn filter(&mut self, truth: &Truth, depth: usize) -> Value {
        if depth > 0 && self.rng.f32() < 0.6 {
            let operator = ["AND", "OR", "NOT"][self.rng.usize(..3)];
            let count = self.rng.usize(1..=3);
            let conditions: Vec<Value> =
                (0..count).map(|_| self.filter(truth, depth - 1)).collect();
            return json!({ "operator": operator, "conditions": conditions });
        }
        let mailbox = |rng: &mut fastrand::Rng| {
            let found = &truth.boxes[rng.usize(..truth.boxes.len())];
            key(&found.id.to_sql())
        };
        let keyword = ["$seen", "$flagged", "$draft", "$answered", "lot"][self.rng.usize(..5)];
        match self.rng.u32(0..8) {
            0..2 => json!({ "inMailbox": mailbox(&mut self.rng) }),
            2 => {
                let (one, other) = (mailbox(&mut self.rng), mailbox(&mut self.rng));
                json!({ "inMailboxOtherThan": [one, other] })
            }
            3..5 => json!({ "hasKeyword": keyword }),
            5..7 => json!({ "notKeyword": keyword }),
            _ => json!({ "minSize": self.rng.u32(80..120), "hasAttachment": false }),
        }
    }

    /// Applique `Email/queryChanges`, puis compare avec la même requête refaite. Faux si les
    /// changements n'ont pas pu être calculés.
    async fn sync_filtered(&mut self, client: &mut FilteredClient, truth: &Truth) -> bool {
        let mut asked = client.query.clone();
        asked["sinceQueryState"] = client.state.clone();
        let max_changes = (self.rng.f32() < 0.2).then_some(2);
        asked["maxChanges"] = json!(max_changes);
        let changes = self.jmap.call("Email/queryChanges", asked).await;
        let now = self.jmap.call("Email/query", client.query.clone()).await;
        let told = format!("{} : {changes}", client.query);
        assert_eq!(now["canCalculateChanges"], true, "{told}");
        let full: Vec<String> = serde_json::from_value(now["ids"].clone()).unwrap();
        let purged = client.purges != self.purges;
        client.purges = self.purges;
        client.state = now["queryState"].clone();
        if let Some(error) = changes["type"].as_str() {
            match error {
                "tooManyChanges" => assert!(max_changes.is_some(), "{told}"),
                // Traces purgées, ou liste d'un seul dossier, supprimé depuis
                "cannotCalculateChanges" => assert!(
                    purged || {
                        let known = truth.boxes.iter().map(|found| key(&found.id.to_sql()));
                        let left = known.fold(client.query.to_string(), |text, id| {
                            text.replace(&format!(r#""inMailbox":"{id}""#), "")
                        });
                        left.contains(r#""inMailbox":"#)
                    },
                    "{told}"
                ),
                _ => panic!("{told}"),
            }
            client.ids = full;
            return false;
        }
        let removed = ids_of(&changes, "removed");
        client.ids.retain(|id| !removed.contains(id));
        let added = changes["added"].as_array().unwrap();
        assert!(max_changes.is_none_or(|max| removed.len() + added.len() <= max));
        for added in added {
            let id = added["id"].as_str().unwrap().to_owned();
            assert!(!client.ids.contains(&id), "ajouté mais déjà là : {told}");
            client
                .ids
                .insert(added["index"].as_u64().unwrap() as usize, id);
        }
        assert_eq!(client.ids, full, "{told}");
        assert_eq!(changes["newQueryState"], now["queryState"], "{told}");
        assert_eq!(changes["total"], now["total"], "{told}");
        true
    }

    fn some(&mut self, rows: &[Row], max: usize) -> MessageTarget {
        let count = self.rng.usize(1..=max).min(rows.len());
        MessageTarget::Messages {
            messages: self
                .rng
                .choose_multiple(rows, count)
                .into_iter()
                .map(|row| row.id.clone())
                .collect(),
        }
    }

    async fn deliver(&mut self, mailbox: String) -> MailResult<()> {
        self.messages += 1;
        let number = self.messages;
        let mut raw = format!(
            "From: a@ailleurs.test\r\nSubject: S{number}\r\nMessage-ID: <m{number}@essai.test>\r\n"
        );
        if number > 1 && self.rng.f32() < 0.6 {
            let parent = self.rng.usize(1..number);
            raw.push_str(&format!("In-Reply-To: <m{parent}@essai.test>\r\n"));
        }
        raw.push_str("\r\nTexte\r\n");
        let delivery = Delivery {
            account: self.jean.account.clone(),
            mailbox,
            raw: Bytes::from(raw),
            received_at: None,
            flags: DeliveryFlags {
                seen: self.rng.f32() < 0.3,
                draft: self.rng.f32() < 0.15,
                deleted: self.rng.f32() < 0.1,
                ..DeliveryFlags::default()
            },
        };
        self.bench
            .ingest
            .deliver(&self.jean.store, delivery)
            .await
            .map(drop)
    }

    /// Une écriture tirée au hasard, au nom du titulaire.
    async fn write(&mut self, truth: &Truth) -> MailResult<()> {
        let store = &self.jean.store;
        let account = Some(self.jean.account.clone());
        let mailbox = &truth.boxes[self.rng.usize(..truth.boxes.len())];
        let target = mailbox.id.to_sql();
        let draw = self.rng.u32(0..100);
        if draw < 30 || truth.rows.is_empty() {
            return self.deliver(target).await;
        }
        match draw {
            30..55 => {
                let all = ["$seen", "$deleted", "$flagged", "$draft", "lot"];
                let count = self.rng.usize(1..=3);
                let names = self.rng.choose_multiple(all, count);
                let split = self.rng.usize(0..=count);
                let list = |names: &[&str]| Some(names.iter().map(|n| (*n).to_string()).collect());
                store
                    .message_flags_set(FlagsSetParams {
                        selection: self.some(&truth.rows, 4),
                        add: list(&names[..split]),
                        remove: list(&names[split..]),
                        replace: None,
                        unchanged_since: None,
                    })
                    .await?;
            }
            55..72 => {
                store
                    .message_move(TransferParams {
                        selection: self.some(&truth.rows, 4),
                        target,
                    })
                    .await?;
            }
            72..80 => {
                store
                    .message_copy(TransferParams {
                        selection: self.some(&truth.rows, 3),
                        target,
                    })
                    .await?;
            }
            80..86 => {
                let from = truth.rows[self.rng.usize(..truth.rows.len())]
                    .mailbox
                    .clone();
                let messages = truth
                    .rows
                    .iter()
                    .filter(|row| row.mailbox == from)
                    .take(3)
                    .map(|row| row.id.clone())
                    .collect();
                store
                    .message_expunge(ExpungeParams {
                        mailbox: from,
                        messages: Some(messages),
                        ..ExpungeParams::default()
                    })
                    .await?;
            }
            86..90 => {
                self.folders += 1;
                store
                    .mailbox_create(MailboxCreateParams {
                        account,
                        name: Some(format!("Dossier {}", self.folders)),
                        parent: self.rng.bool().then_some(target),
                        ..MailboxCreateParams::default()
                    })
                    .await?;
            }
            90..93 if mailbox.role.is_none() => {
                store
                    .mailbox_delete(MailboxDeleteParams {
                        mailbox: target,
                        remove_messages: true,
                    })
                    .await?;
            }
            93..96 if mailbox.role.as_deref() != Some("inbox") => {
                // Corbeille retirée ou donnée à un autre dossier : fils non lus recomptés
                let trash = truth
                    .boxes
                    .iter()
                    .find(|mailbox| mailbox.role.as_deref() == Some("trash"));
                let params = match trash {
                    Some(trash) => MailboxUpdateParams {
                        mailbox: trash.id.to_sql(),
                        clear: vec!["role".into()],
                        ..MailboxUpdateParams::default()
                    },
                    None => MailboxUpdateParams {
                        mailbox: target,
                        role: Some("trash".into()),
                        ..MailboxUpdateParams::default()
                    },
                };
                store.mailbox_update(params).await?;
            }
            96..98 => {
                store
                    .subscription_set(SubscriptionSetParams {
                        path: mailbox.path.clone(),
                        subscribed: self.rng.bool(),
                        account,
                    })
                    .await?;
            }
            98.. => {
                // Pierres tombales échues purgées : les états plus anciens ne se calculent plus
                self.purges += 1;
                self.bench
                    .run(
                        "LET $rows = (SELECT * FROM mail_tombstone); DELETE mail_tombstone; \
                         FOR $row IN $rows { CREATE mail_tombstone CONTENT object::extend($row, { created_at: time::now() - 400d }); }; \
                         LET $purged = fn::mail_tombstone_purge({ limit: 5 }); IF !$purged.ok { THROW $purged.error.code; };",
                    )
                    .await;
            }
            _ => {}
        }
        Ok(())
    }
}

/// Clé d'une fiche.
fn key(record: &str) -> String {
    record.split_once(':').expect("fiche").1.to_owned()
}

fn ids_of(answer: &Value, name: &str) -> BTreeSet<String> {
    match &answer[name] {
        Value::Null => BTreeSet::new(),
        Value::Array(ids) => ids.iter().map(|id| id.as_str().unwrap().into()).collect(),
        Value::Object(ids) => ids.keys().cloned().collect(),
        other => panic!("{name} : {other}"),
    }
}

impl Scene<'_> {
    /// Un appel JMAP tiré au hasard, contrôlé contre une lecture complète.
    async fn write_by_jmap(&mut self, truth: &Truth) {
        let on_emails = self.rng.f32() < 0.6;
        let (method, arguments) = if on_emails {
            ("Email/set", self.email_set(truth))
        } else {
            ("Mailbox/set", self.mailbox_set(truth))
        };
        let kind = if on_emails {
            Kind::Email
        } else {
            Kind::Mailbox
        };
        let answer = self.jmap.call(method, arguments.clone()).await;
        let now = self.truth().await;
        let state = |truth: &Truth| json!(format!("1.{}", kind.state(&truth.states)));
        let told = format!("{method} {arguments} → {answer}");
        assert_eq!(answer["oldState"], state(truth), "{told}");
        assert_eq!(answer["newState"], state(&now), "{told}");
        let (earlier, later) = (&truth.objects[kind as usize], &now.objects[kind as usize]);
        let (updated, destroyed) = (ids_of(&answer, "updated"), ids_of(&answer, "destroyed"));
        let mut gone: BTreeSet<String> = earlier.keys().cloned().collect();
        gone.retain(|id| !later.contains_key(id));
        assert_eq!(gone, destroyed, "{told}");
        let created: BTreeSet<String> = answer["created"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(_, made)| made["id"].as_str().unwrap().to_owned())
            .collect();
        let new: BTreeSet<String> = later
            .keys()
            .filter(|id| !earlier.contains_key(*id))
            .cloned()
            .collect();
        assert_eq!(new, created, "{told}");
        for (id, before_after) in later {
            // Compteurs exceptés : ils suivent aussi les autres objets
            let same = earlier.get(id).is_none_or(|old| old.0 == before_after.0);
            assert!(
                same || updated.contains(id),
                "{id} changé sans être annoncé : {told}"
            );
        }
        for id in updated.iter().filter(|id| !destroyed.contains(*id)) {
            let patch = &arguments["update"][id];
            if on_emails {
                let row = now.rows.iter().find(|row| row.email_id == *id);
                self.email_as_asked(row.expect("message annoncé modifié"), patch, &told);
            } else {
                let found = now
                    .boxes
                    .iter()
                    .find(|found| key(&found.id.to_sql()) == *id);
                let found = found.expect("dossier annoncé modifié");
                if let Some(name) = patch.get("name") {
                    assert_eq!(*name, found.name, "{told}");
                }
                if let Some(parent) = patch.get("parentId") {
                    let above = found.parent.as_ref().map(|above| key(&above.to_sql()));
                    assert_eq!(*parent, json!(above), "{told}");
                }
                if let Some(role) = patch.get("role") {
                    assert_eq!(*role, json!(found.role), "{told}");
                }
            }
        }
    }

    fn email_as_asked(&self, row: &Row, patch: &Value, told: &str) {
        for (path, asked) in patch.as_object().unwrap() {
            let held = |keyword: &str| match keyword {
                "$seen" => row.seen,
                "$flagged" => row.flagged,
                "$draft" => row.draft,
                "$answered" => row.answered,
                other => row.keywords.iter().any(|name| name == other),
            };
            if let Some(keyword) = path.strip_prefix("keywords/") {
                assert_eq!(held(keyword), *asked == json!(true), "{told}");
            } else if path == "keywords" {
                for keyword in ["$seen", "$flagged", "$draft", "$answered", "lot"] {
                    assert_eq!(held(keyword), asked.get(keyword).is_some(), "{told}");
                }
            } else {
                let mailbox = asked.as_object().unwrap().keys().next().unwrap();
                assert_eq!(key(&row.mailbox), *mailbox, "{told}");
            }
        }
    }

    fn email_set(&mut self, truth: &Truth) -> Value {
        let any_box = |rng: &mut fastrand::Rng| {
            let found = &truth.boxes[rng.usize(..truth.boxes.len())];
            key(&found.id.to_sql())
        };
        let mut create = Map::new();
        for rank in 0..self.rng.usize(0..=2) {
            self.messages += 1;
            let number = self.messages;
            let parent = self.rng.usize(0..number);
            create.insert(
                format!("c{rank}"),
                json!({
                    "mailboxIds": { any_box(&mut self.rng): true },
                    "keywords": if self.rng.bool() { json!({ "$draft": true }) } else { json!({}) },
                    "subject": format!("S{number}"),
                    "messageId": [format!("m{number}@essai.test")],
                    "inReplyTo": [format!("m{parent}@essai.test")],
                    "bodyValues": { "t": { "value": "Texte" } },
                    "textBody": [{ "partId": "t", "type": "text/plain" }],
                }),
            );
        }
        let mut update = Map::new();
        let count = self.rng.usize(0..=4).min(truth.rows.len());
        // Le même changement pour tous, ou chacun le sien
        let shared = self.rng.bool().then(|| self.email_patch(truth));
        for row in self.rng.choose_multiple(&truth.rows, count) {
            let patch = match &shared {
                Some(patch) => patch.clone(),
                None => self.email_patch(truth),
            };
            update.insert(row.email_id.clone(), patch);
        }
        let count = self.rng.usize(0..=2).min(truth.rows.len());
        let destroy = self.rng.choose_multiple(&truth.rows, count);
        let destroy: Vec<&str> = destroy.iter().map(|row| row.email_id.as_str()).collect();
        json!({ "create": create, "update": update, "destroy": destroy })
    }

    fn email_patch(&mut self, truth: &Truth) -> Value {
        let mut patch = Map::new();
        if self.rng.bool() {
            let found = &truth.boxes[self.rng.usize(..truth.boxes.len())];
            let mailbox = key(&found.id.to_sql());
            patch.insert("mailboxIds".into(), json!({ mailbox: true }));
        }
        let all = ["$seen", "$flagged", "$draft", "$answered", "lot"];
        let count = self.rng.usize(0..=3);
        let names = self.rng.choose_multiple(all, count);
        if self.rng.bool() {
            let names = names.into_iter().map(|name| (name.to_owned(), json!(true)));
            patch.insert("keywords".into(), Value::Object(names.collect()));
        } else {
            for name in names {
                let value = if self.rng.bool() {
                    json!(true)
                } else {
                    Value::Null
                };
                patch.insert(format!("keywords/{name}"), value);
            }
        }
        Value::Object(patch)
    }

    fn mailbox_set(&mut self, truth: &Truth) -> Value {
        let keys: Vec<String> = truth.boxes.iter().map(|b| key(&b.id.to_sql())).collect();
        let ordinary: Vec<&Mailbox> = truth.boxes.iter().filter(|b| b.role.is_none()).collect();
        let mut create = Map::new();
        for rank in 0..self.rng.usize(0..=2) {
            self.folders += 1;
            // Le second peut être le parent du premier : l'ordre de la liste ne compte pas
            let parent = match self.rng.u32(0..3) {
                0 => json!("#c1"),
                1 => json!(self.rng.choice(&keys).unwrap()),
                _ => Value::Null,
            };
            let parent = if rank == 1 && parent == json!("#c1") {
                Value::Null
            } else {
                parent
            };
            let made = json!({ "name": format!("Dossier {}", self.folders), "parentId": parent, "isSubscribed": self.rng.bool() });
            create.insert(format!("c{rank}"), made);
        }
        let mut update = Map::new();
        if ordinary.len() >= 2 && self.rng.f32() < 0.5 {
            // Deux dossiers échangent leurs noms et leurs places
            let pair = self.rng.choose_multiple(&ordinary, 2);
            for (one, two) in [(pair[0], pair[1]), (pair[1], pair[0])] {
                let parent = two.parent.as_ref().map(|above| key(&above.to_sql()));
                let patch = json!({ "name": two.name, "parentId": parent });
                update.insert(key(&one.id.to_sql()), patch);
            }
        } else if let Some(found) = self.rng.choice(&truth.boxes) {
            let patch = match self.rng.u32(0..4) {
                0 => json!({ "parentId": self.rng.choice(&keys) }),
                1 => json!({ "sortOrder": self.rng.u32(0..100), "isSubscribed": self.rng.bool() }),
                2 => json!({ "role": if found.role.is_some() { None } else { Some("trash") } }),
                _ => {
                    self.folders += 1;
                    json!({ "name": format!("Dossier {}", self.folders) })
                }
            };
            update.insert(key(&found.id.to_sql()), patch);
        }
        let count = self.rng.usize(0..=2).min(ordinary.len());
        let destroy = self.rng.choose_multiple(&ordinary, count);
        let destroy: Vec<String> = destroy.iter().map(|b| key(&b.id.to_sql())).collect();
        json!({
            "create": create, "update": update, "destroy": destroy,
            "onDestroyRemoveEmails": self.rng.bool()
        })
    }
}

async fn replay(seed: u64, steps: usize) {
    println!("graine {seed}, {steps} écritures");
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let grant = AccountGrant::check(&jean.store, None)
        .await
        .expect("droits");
    let mut scene = Scene {
        bench: &bench,
        jean: &jean,
        grant,
        rng: fastrand::Rng::with_seed(seed),
        messages: 0,
        folders: 0,
        purges: 0,
        jmap: Jmap::open(&bench, &jean).await,
    };
    let mut truth = scene.truth().await;
    let mut clients: Vec<Client> = [1, 2, 3, 7, 500]
        .into_iter()
        .map(|limit| Client {
            limit,
            objects: truth.objects.clone(),
            points: KINDS.map(|kind| SyncPoint::at(kind.state(&truth.states))),
        })
        .collect();
    let mut lists: Vec<ListClient> = [None, None]
        .into_iter()
        .chain(truth.boxes.iter().map(|mailbox| Some(mailbox.id.to_sql())))
        .map(|mailbox| ListClient {
            mailbox,
            ids: Vec::new(),
            state: truth.states.email,
        })
        .collect();
    let mut filtered = Vec::new();
    for rank in 0..12 {
        let filter = scene.filter(&truth, 2);
        let mut query = json!({ "filter": filter, "calculateTotal": rank % 3 == 0 });
        if rank % 4 == 0 {
            query["sort"] = json!([{ "property": "receivedAt", "isAscending": true }]);
        }
        let reply = scene.jmap.call("Email/query", query.clone()).await;
        filtered.push(FilteredClient {
            query,
            ids: serde_json::from_value(reply["ids"].clone()).unwrap(),
            state: reply["queryState"].clone(),
            purges: 0,
        });
    }
    let mut calculated = 0;
    for step in 0..steps {
        if scene.rng.f32() < 0.4 {
            scene.write_by_jmap(&truth).await;
        } else if let Err(error) = scene.write(&truth).await {
            // Refus attendus d'une suite tirée au hasard : emboîtement, dossier non vide, rôle pris
            assert!(
                error.code().starts_with("MAIL_"),
                "écriture {step} : {error:?}"
            );
        }
        truth = scene.truth().await;
        for client in &mut clients {
            for kind in KINDS {
                let point = client.points[kind as usize];
                // Même état : le client ne demande rien, ses données doivent être justes
                if point == SyncPoint::at(kind.state(&truth.states)) {
                    assert_eq!(
                        client.objects[kind as usize], truth.objects[kind as usize],
                        "{kind:?} changé sans que son état change (écriture {step})"
                    );
                }
            }
            match scene.rng.u32(0..10) {
                0..2 => scene.sync(client, &truth).await,
                // Une page seulement : d'autres écritures passent avant la suivante
                2..5 => {
                    let kind = KINDS[scene.rng.usize(..KINDS.len())];
                    scene.page(client, kind, &truth).await;
                }
                _ => {}
            }
        }
        for list in &mut lists {
            if scene.rng.f32() < 0.25 {
                scene.sync_list(list, &truth).await;
            }
        }
        for client in &mut filtered {
            if scene.rng.f32() < 0.25 {
                calculated += usize::from(scene.sync_filtered(client, &truth).await);
            }
        }
    }
    // Douze requêtes, une fois sur quatre : les refus restent l'exception
    assert!(calculated > steps * 2, "{calculated} calculs");
    for list in &mut lists {
        scene.sync_list(list, &truth).await;
    }
    for client in &mut clients {
        scene.sync(client, &truth).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clients_that_only_apply_changes_end_with_the_full_state() {
    let setting = |name: &str| std::env::var(name).ok().map(|n| n.parse().expect("nombre"));
    let steps = setting("LYXAL_JMAP_STEPS").unwrap_or(60) as usize;
    let seeds = setting("LYXAL_JMAP_SEED").map_or_else(|| vec![1, 2, 3], |seed: u64| vec![seed]);
    for seed in seeds {
        replay(seed, steps).await;
    }
}

/// Des écritures passent pendant les appels : la liste finit égale à la requête refaite.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_filtered_list_survives_writes_during_its_changes() {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let jmap = Jmap::open(&bench, &jean).await;
    let deliver = async |number: usize| {
        let raw = format!("Subject: S{number}\r\n\r\nTexte\r\n");
        let delivery = Delivery {
            account: jean.account.clone(),
            mailbox: jean.inbox.clone(),
            raw: Bytes::from(raw),
            received_at: None,
            flags: DeliveryFlags::default(),
        };
        let done = bench.ingest.deliver(&jean.store, delivery).await;
        done.expect("dépôt").id.to_sql()
    };
    let mut records = Vec::new();
    for number in 0..60 {
        records.push(deliver(number).await);
    }
    let query = json!({ "filter": { "notKeyword": "$flagged" } });
    let first = jmap.call("Email/query", query.clone()).await;
    let done = std::sync::atomic::AtomicBool::new(false);
    let write = async {
        for (rank, record) in records.iter().enumerate() {
            let flag = FlagsSetParams {
                selection: MessageTarget::Messages {
                    messages: vec![record.clone()],
                },
                add: Some(vec!["$flagged".into()]),
                remove: None,
                replace: None,
                unchanged_since: None,
            };
            jean.store.message_flags_set(flag).await.expect("drapeau");
            deliver(100 + rank).await;
        }
        done.store(true, std::sync::atomic::Ordering::Release);
    };
    let follow = async {
        let mut ids: Vec<Value> = serde_json::from_value(first["ids"].clone()).unwrap();
        let (mut state, mut refused) = (first["queryState"].clone(), 0);
        loop {
            let last = done.load(std::sync::atomic::Ordering::Acquire);
            let mut asked = query.clone();
            asked["sinceQueryState"] = state.clone();
            let changes = jmap.call("Email/queryChanges", asked).await;
            if changes["type"] == "cannotCalculateChanges" {
                assert!(!last, "compte au repos : {changes}");
                refused += 1;
                continue;
            }
            let removed = changes["removed"].as_array().expect("retirés");
            ids.retain(|id| !removed.contains(id));
            for added in changes["added"].as_array().unwrap() {
                let index = added["index"].as_u64().unwrap() as usize;
                assert!(index <= ids.len(), "{changes}");
                ids.insert(index, added["id"].clone());
            }
            state = changes["newQueryState"].clone();
            if last {
                println!("{refused} refus pendant les écritures");
                return ids;
            }
        }
    };
    let ((), ids) = tokio::join!(write, follow);
    let full = jmap.call("Email/query", query).await;
    assert_eq!(json!(ids), full["ids"]);
}

#[tokio::test]
async fn the_account_grant_is_only_given_to_its_holder() {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let marie = bench.person("marie", "alpha", &domain).await;
    let grant = AccountGrant::check(&jean.store, Some(&jean.account))
        .await
        .expect("titulaire");
    assert_eq!(grant.account().to_sql(), jean.account);
    assert_eq!(grant.tenant().to_sql(), "auth_organization:alpha");
    assert_eq!(
        code(AccountGrant::check(&marie.store, Some(&jean.account)).await),
        "MAIL_ACCOUNT_NOT_FOUND"
    );
}

/// `Email/get` ne rouvre pas le fichier pour la taille d'une pièce jointe : la taille décodée est
/// rangée avec la structure, quand un encodage la change.
#[tokio::test]
async fn the_decoded_size_of_each_part_is_kept_with_the_message() {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let raw = "From: a@ailleurs.test\r\nMIME-Version: 1.0\r\n\
        Content-Type: multipart/mixed; boundary=f\r\n\r\n\
        --f\r\nContent-Type: text/plain\r\n\r\nBonjour\r\n\
        --f\r\nContent-Type: application/pdf\r\nContent-Transfer-Encoding: base64\r\n\r\n\
        JVBERi0xLjQK\r\n--f--\r\n";
    let message = bench
        .ingest
        .deliver(
            &jean.store,
            Delivery {
                account: jean.account.clone(),
                mailbox: jean.inbox.clone(),
                raw: Bytes::from(raw),
                received_at: None,
                flags: DeliveryFlags::default(),
            },
        )
        .await
        .expect("dépôt");
    let Some(MailValue::Object(structure)) = message.structure else {
        panic!("structure attendue");
    };
    let Some(MailValue::Array(parts)) = structure.get("parts") else {
        panic!("parties attendues");
    };
    let sizes: Vec<_> = parts
        .iter()
        .map(|part| match part {
            MailValue::Object(part) => {
                ["size", "decoded_size"].map(|name| part.get(name).map(ToSql::to_sql))
            }
            _ => panic!("partie attendue"),
        })
        .collect();
    assert_eq!(
        sizes,
        [
            [Some("7".to_string()), None],
            [Some("12".to_string()), Some("9".to_string())]
        ]
    );
}
