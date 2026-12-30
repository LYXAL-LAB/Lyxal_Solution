#!/usr/bin/env python3
"""Banc de mesure du modèle `lyxal_mail` (lot 4c du programme courrier, plan §16 et §19).

Complète le banc du lot 0 (`bench_mailbox.py`, tables d'essai sans permission) : il installe le
vrai module `lyxal_mail` et ses dépendances dans un serveur `surreal` jetable (comme
`scripts/ci/test_lyxal_modules.py`), crée une organisation, un membre et son compte, charge une
boîte de N messages par `fn::mail_message_create`, puis mesure (médiane et 95e centile du temps
vu par le client, connexion gardée ouverte) :

  * la remise par `fn::mail_message_create` sous une session de membre (permissions des tables
    évaluées sur chaque fiche lue ou écrite), sous le compte de service et sous la session système ;
  * la contention du compteur de modifications du compte (décision M6) : quatre clients qui
    remettent dans le même compte, dans un même dossier puis dans quatre dossiers ; conflits de
    transaction comptés, rejoués trois fois au plus comme le fera le service Rust ;
  * le changement d'un drapeau (`fn::mail_message_flags_set`) ;
  * une page de 50 messages (par date et par UID), une plage de 1 000 UID, et les changements depuis un numéro de
    modification avec pierres tombales (`fn::mail_message_changes`), sous une session de membre
    et sous la session système : l'écart est le coût des permissions des tables, évaluées sur
    les seules fiches lues (plages d'identifiants bornées, décision P1).

Avec `--imap` (lot 8b, plan du lot 8, §20 côté base, à lancer avec `--fast-load` pour une grande
boîte) : liste des UID du dossier (`SELECT`, projection `uid` par pages de 50 000), drapeaux de
tout le dossier (`UID FETCH 1:* (UID FLAGS MODSEQ)`, projection `flags` par pages de 5 000),
changement d'un drapeau par UID (`UID STORE`), `LIST` de 200 dossiers avec leurs abonnements,
recherche `UNSEEN` et `FROM` sur tout le dossier (`fn::mail_message_search` par fenêtres de
50 000), effacement de 10 000 messages `\\Deleted` (`EXPUNGE`, lots de 500), sous une session de
membre et sous la session système ; analyse de l'écart membre / système d'une plage de 1 000 UID
(projections, requête directe hors fonction, plan `EXPLAIN`) ; compteurs `deleted_count` et
`keywords` comparés au contenu réel.

Avec `--fulltext-body` (lot 9a, plan du lot 9, §3.2, §3.6.4 et §9.4 côté base ; `--fulltext-only`
pour ces seules mesures) : index plein texte du schéma réel (`mail_search_doc`, jetons opaques
d'un compte : HMAC-SHA256 de chaque mot sous une clé d'essai, tronqué à 80 bits, base32, comme le
calculera le sous-lot 9b), corpus synthétique de `--words` mots par message tirés d'un
vocabulaire de 40 000 mots selon une loi de Zipf, boîte de N messages pour jean et de N / 10 pour
marie (partition par compte). Mesures : vérification qu'une mise à jour de la seule liste
`messages` d'un document ne fait pas recalculer l'index (`UPDATE … SET messages +=` sur des
documents indexés, contre des documents vides et contre une réécriture des jetons) ; écriture des
jetons (`fn::mail_search_index_write`, lots de 32 au chargement, un message à la fois ensuite) ;
recherches comme la session IMAP du sous-lot 9b (décisions du CTO après 9a : contrôle du
titulaire par `fn::mail_mailbox_scope` au nom du membre, ensembles lus une fois sous la session
système par `fn::mail_search_text_resolve`, puis fenêtres de `fn::mail_message_search` au nom du
membre avec la part des ensembles de chaque fenêtre) : mot fréquent, moyen, rare, deux mots, mot
et drapeau, mot sans drapeau, négation, petit compte, contenus pas encore indexés ; réservation par le worker sur un arriéré
(`fn::mail_search_pending`) et réindexation (`fn::mail_search_reindex`) ; place sur disque avec
`--engine rocksdb` (après le chargement, puis après un redémarrage et `--settle` secondes de
repos : SurrealDB 3.3.4 n'offre pas de compactage à la demande).

Avec `--sort-thread` (sous-lots 9d et 9f, plan du lot 9, §5.3 et §9.4 côté base ; à lancer avec
une grande boîte) : boîte chargée par écriture directe avec des clés de tri et des fils variés
(sujets de base, adresses, dates d'envoi et décalages, une réponse sur deux rattachée à un message
précédent par `References`), puis comme la session IMAP (contrôle du titulaire une fois par
`fn::mail_mailbox_scope` au nom du membre, clés lues sous la session système, décision du CTO du
2026-12-03) : lecture des
projections `sort` et `thread` de `fn::mail_message_keys` (lecture propre du sous-lot 9f) de tout
le dossier (`SORT … ALL`, `THREAD … ALL` : messages connus de la vue, sans recherche) par plages
de 5 000 UID, et d'un message sur cinq par listes de 5 000 UID (trouvés épars, sous le seuil de
densité d'une plage de la session) ; recherche d'un critère vrai pour
tout le dossier (`UNFLAGGED`, fenêtres de 50 000 de `fn::mail_message_search`), première étape
d'un `SORT` qui n'est pas `ALL` ; pour comparaison, tri fait par SurrealDB (`ORDER BY sent_at`
sur tout le dossier, sans puis avec un index `(mailbox, sent_at)` d'essai).
Le tri et le calcul des fils eux-mêmes sont faits en Rust : mesurés par les essais `#[ignore]`
`measure_sort_of_200_000_messages` (`lyxal_mail`) et `measure_threads_of_100_000_messages`
(`lyxal_mail_proto`).

Avec `--moves` : déplacement et effacement de 100 messages (`fn::mail_message_move`,
`fn::mail_message_expunge` sans et avec `\\Deleted` posé), sous une session de membre, dans la base
complète de l'hôte `lyxal-groupware` (tous les modules de son `build.rs`) puis dans celle du module
seul : le coût d'un `DELETE` de SurrealDB croît avec le nombre de tables de la base et dépend du
moteur de disque (`ROADMAP.md` du module, « Suppressions lentes de SurrealDB »).

Seuils de la décision C5 (lot 0) : page et synchronisation en moins de 100 ms, changement de
drapeau en moins de 20 ms, remise d'au moins 300 messages par seconde. Objectifs du lot 8 (§20) :
`SELECT` de 100 000 messages ≤ 1,5 s, drapeaux de 100 000 messages ≤ 10 s, `UID STORE` ≤ 30 ms
p95, `LIST` de 200 dossiers ≤ 50 ms p95 (membre ; sinon règle de lecture allégée sur les
dossiers), `SEARCH UNSEEN` ≤ 2 s, `SEARCH FROM` ≤ 10 s, `EXPUNGE` de 10 000 ≤ 30 s. Hors CI.
Usage :

    python3 -I scripts/bench/mailbox/bench_mail_module.py --messages 20000 --out resultats.json
    python3 -I scripts/bench/mailbox/bench_mail_module.py --messages 100000 --fast-load --imap --out resultats.json
    python3 -I scripts/bench/mailbox/bench_mail_module.py --messages 100000 --fulltext-only --engine rocksdb \\
        --data-dir /chemin/vide --out resultats.json
    python3 -I scripts/bench/mailbox/bench_mail_module.py --messages 100000 --sort-thread --repeat 3 --out resultats.json

    python3 -I scripts/bench/mailbox/bench_mail_module.py --messages 2000 --moves --engine rocksdb \\
        --data-dir /chemin/vide --out resultats.json

Binaire : `${LYXAL_SURREAL_BIN:-surreal}` (3.3.4). Moteur en mémoire, RocksDB ou SurrealKV (`--engine`).
"""

import argparse
import base64
import hashlib
import hmac
import http.client
import json
import os
import platform
import random
import re
import statistics
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
sys.dont_write_bytecode = True
import test_lyxal_modules as modules  # noqa: E402

THRESHOLDS = {"page": 100.0, "sync": 100.0, "flag": 20.0}
SETUP = """
CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha" };
CREATE auth_identity:jean CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "jean@bench.test" } };
RELATE auth_identity:jean->auth_member_of->auth_organization:alpha;
CREATE auth_session:jean CONTENT { identity: auth_identity:jean, organization: auth_organization:alpha, idle_expires_at: time::now() + 1d, expires_at: time::now() + 1d };
CREATE auth_identity:worker CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "worker@bench.test" } };
CREATE auth_session:worker CONTENT { identity: auth_identity:worker, idle_expires_at: time::now() + 1d, expires_at: time::now() + 1d };
CREATE auth_organization_domain:alpha CONTENT { organization: auth_organization:alpha, domain: "bench.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
LET $domain = fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" }).data.id;
LET $account = fn::mail_account_create({ identity: "auth_identity:jean", domain: <string> $domain, local_part: "jean" }).data.account.id;
FOR $n IN [1, 2, 3, 4] { fn::mail_mailbox_create({ account: <string> $account, name: string::concat("B", <string> $n) }); };
-- Contenus stockés du banc : fiche lyxal_storage simulée (aucun octet n'est écrit au lot 4c)
DEFINE FUNCTION OVERWRITE fn::banc_contenus($account: record<mail_account>, $count: int) -> array {
    RETURN (<array> (0..$count)).map(|$i| {
        LET $content = (CREATE ONLY mail_content CONTENT { tenant: auth_organization:alpha, account: $account,
            key: string::concat(<string> record::id($account), "/", <string> rand::uuid::v7(), ".eml"), size: 4096, expires_at: time::now() + 1d });
        UPDATE $content.id SET state = "stored", object = storage_object:banc;
        RETURN <string> $content.id;
    });
};
RETURN { account: <string> $account, boxes: (SELECT VALUE [path, <string> id] FROM mail_mailbox WHERE account = $account) };
"""


def message_sql(content, mailbox, index):
    return (f'fn::mail_message_create({{ content: "{content}", mailbox: "{mailbox}", received_at: time::now(), '
            f'message_id: "m{index}@banc.test", base_subject: "Sujet {index % 97}", '
            f'envelope: {{ subject: "Sujet {index % 97}", from: [{{ name: "Expéditeur", address: "exp{index % 13}@ailleurs.test" }}], '
            f'to: [{{ address: "jean@bench.test" }}] }}, structure: {{ type: "text/plain", size: 4096, lines: 80 }} }})')


class Client:
    """Connexion HTTP gardée ouverte vers /sql, sous une session (jeton) ou la session système."""

    def __init__(self, server, database, token=None):
        self.connection = http.client.HTTPConnection("127.0.0.1", server.port, timeout=600)
        self.headers = {"Accept": "application/json", "surreal-ns": modules.NS, "surreal-db": database.db,
                        "Authorization": f"Bearer {token}" if token else f"Basic {server.auth}"}

    def sql(self, body):
        self.connection.request("POST", "/sql", body=body.encode(), headers=self.headers)
        response = self.connection.getresponse()
        return json.loads(response.read())

    def one(self, body):
        start = time.perf_counter()
        result = self.sql(body)[-1]
        elapsed = (time.perf_counter() - start) * 1000
        if result["status"] != "OK":
            raise RuntimeError(str(result["result"])[:300])
        return result["result"], elapsed


def stats(times):
    ordered = sorted(times)
    return {"count": len(ordered), "p50_ms": round(statistics.median(ordered), 2),
            "p95_ms": round(ordered[min(len(ordered) - 1, int(0.95 * len(ordered)))], 2)}


def contents(client, account, count):
    return client.one(f'RETURN fn::banc_contenus({account}, {count});')[0]


FAST_LOAD = """FOR $c IN {ids} {{
    LET $box = (SELECT uid_next FROM ONLY {inbox});
    LET $m = (SELECT VALUE modseq FROM ONLY {account}) + 1;
    CREATE fn::mail_message_key({inbox}, $box.uid_next) CONTENT {{ tenant: auth_organization:alpha, account: {account}, owner: auth_identity:jean, mailbox: {inbox},
        content: type::record($c), origin: "import", uid: $box.uid_next, modseq: $m, create_modseq: $m, email_id: <string> rand::uuid::v7(), thread: <string> rand::uuid::v7(),
        received_at: time::now(), size: 4096, keywords: [], message_id: string::concat($c, "@banc.test"), base_subject: "Sujet",
        envelope: {{ subject: "Sujet", from: [{{ name: "Expéditeur", address: "exp@ailleurs.test" }}], to: [{{ address: "jean@bench.test" }}] }},
        structure: {{ type: "text/plain", size: 4096, lines: 80 }} }};
}};"""


def load(client, account, inbox, total, fast=False):
    """Boîte de `total` messages ; `fast` : écriture directe sous la session système (gardes et
    compteurs exécutés, sans la validation des paramètres), pour les grandes boîtes."""
    done, start = 0, time.perf_counter()
    while done < total:
        batch = min(500 if fast else 200, total - done)
        ids = contents(client, account, batch)
        if fast:
            result = client.sql(FAST_LOAD.format(ids=json.dumps(ids), inbox=inbox, account=account))[-1]
            if result["status"] != "OK":
                raise RuntimeError(str(result["result"])[:300])
        else:
            body = "\n".join(f"{message_sql(c, inbox, done + i)};" for i, c in enumerate(ids))
            for result in client.sql(body):
                if result["status"] != "OK" or not result["result"]["ok"]:
                    raise RuntimeError(str(result["result"])[:300])
        done += batch
        print(f"  chargement : {done}/{total}", file=sys.stderr)
    return round(total / (time.perf_counter() - start), 1)


def delivery(client, root, account, mailbox, count, start_index):
    ids = contents(root, account, count)
    times = []
    for i, content in enumerate(ids):
        result, elapsed = client.one(f"RETURN {message_sql(content, mailbox, start_index + i)};")
        if not result["ok"]:
            raise RuntimeError(result["error"]["code"])
        times.append(elapsed)
    measured = stats(times)
    measured["per_second"] = round(1000 * count / sum(times), 1)
    return measured


def contention(server, database, token, root, account, mailboxes, per_client):
    """Quatre clients remettent en même temps dans le même compte ; conflit → rejeu (3 au plus)."""
    prepared = [contents(root, account, per_client) for _ in mailboxes]
    report = {"conflicts": 0, "failed": 0, "times": []}
    lock = threading.Lock()

    def run(slot):
        client = Client(server, database, token)
        for i, content in enumerate(prepared[slot]):
            for attempt in range(4):
                start = time.perf_counter()
                result = client.sql(f"RETURN {message_sql(content, mailboxes[slot], 1_000_000 + slot * per_client + i)};")[-1]
                elapsed = (time.perf_counter() - start) * 1000
                ok = result["status"] == "OK" and result["result"]["ok"]
                with lock:
                    if ok:
                        report["times"].append(elapsed)
                    elif attempt < 3:
                        report["conflicts"] += 1
                    else:
                        report["failed"] += 1
                if ok:
                    break

    start = time.perf_counter()
    threads = [threading.Thread(target=run, args=(slot,)) for slot in range(len(mailboxes))]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    wall = time.perf_counter() - start
    measured = stats(report["times"]) if report["times"] else {}
    measured.update(conflicts=report["conflicts"], failed=report["failed"],
                    per_second=round(len(report["times"]) / wall, 1))
    return measured


def repeat(client, body, repetitions):
    times = []
    for _ in range(repetitions):
        result, elapsed = client.one(body)
        if isinstance(result, dict) and result.get("ok") is False:
            raise RuntimeError(result["error"]["code"])
        times.append(elapsed)
    return stats(times)


def repeat_error(client, body, code, repetitions):
    times = []
    for _ in range(repetitions):
        result, elapsed = client.one(body)
        if result.get("ok") is not False or result["error"]["code"] != code:
            raise RuntimeError(str(result)[:300])
        times.append(elapsed)
    return stats(times)


def walk(client, call, field):
    """Pages successives d'une fonction (curseur `field` de la page précédente) : durée totale
    vue par le client, en millisecondes, et éléments rendus."""
    cursor, total_ms, items, calls = None, 0.0, [], 0
    while True:
        result, elapsed = client.one(call(cursor))
        if not result["ok"]:
            raise RuntimeError(result["error"]["code"])
        total_ms += elapsed
        calls += 1
        data = result["data"]
        items += data["uids"] if field == "next_uid" else data["items"]
        cursor = data.get(field) if field == "next_uid" else (data["next"] or {}).get("uid_min")
        if cursor is None:
            return {"total_ms": round(total_ms, 1), "items": len(items), "calls": calls}


def imap(root, jean, account, inbox, repetitions):
    """Mesures du lot 8b (plan du lot 8, §20 côté base) sur la boîte de réception chargée."""
    measures = {}
    total = root.one(f"RETURN (SELECT VALUE total FROM ONLY {inbox});")[0]
    # Un message sur trois lu, un sur sept avec un mot-clé : critères de recherche variés
    root.one(f"""FOR $chunk IN (<array> (0..(<int> math::ceil(<float> {total} / 500.0)))) {{
        LET $uids = (<array> (($chunk * 500 + 1)..math::min([$chunk * 500 + 501, {total} + 1])));
        fn::mail_message_flags_set({{ mailbox: "{inbox}", uids: $uids.filter(|$u| $u % 3 = 0), add: ["$seen"] }});
        fn::mail_message_flags_set({{ mailbox: "{inbox}", uids: $uids.filter(|$u| $u % 7 = 0), add: ["banc"] }});
    }};""")
    for who, client in (("member", jean), ("root", root)):
        measures[f"select_uids_{who}"] = walk(client, lambda cursor: f'RETURN fn::mail_message_list({{ mailbox: "{inbox}", fields: "uid", limit: 50000, uid_min: {cursor or 1} }});', "next")
        measures[f"fetch_flags_all_{who}"] = walk(client, lambda cursor: f'RETURN fn::mail_message_list({{ mailbox: "{inbox}", fields: "flags", limit: 5000, uid_min: {cursor or 1} }});', "next")
        measures[f"search_unseen_{who}"] = walk(client, lambda cursor: f'RETURN fn::mail_message_search({{ mailbox: "{inbox}", criteria: [{{ op: "flag", name: "seen" }}, {{ op: "not" }}], limit: 50000, uid_min: {cursor or 1} }});', "next_uid")
        measures[f"search_from_{who}"] = walk(client, lambda cursor: f'RETURN fn::mail_message_search({{ mailbox: "{inbox}", criteria: [{{ op: "header", field: "from", value: "absent.test" }}], limit: 50000, uid_min: {cursor or 1} }});', "next_uid")
        measures[f"search_keyword_{who}"] = walk(client, lambda cursor: f'RETURN fn::mail_message_search({{ mailbox: "{inbox}", criteria: [{{ op: "keyword", value: "banc" }}], limit: 50000, uid_min: {cursor or 1} }});', "next_uid")
    measures["store_uid_member"] = repeat_fn(jean, lambda i: f'RETURN fn::mail_message_flags_set({{ mailbox: "{inbox}", uids: [{total}], {"add" if i % 2 == 0 else "remove"}: ["$flagged"] }});', repetitions)
    # Écart membre / système d'une plage de 1 000 UID : projections, requête directe hors fonction, plan
    for who, client in (("member", jean), ("root", root)):
        for fields in ("uid", "flags", "summary", "full"):
            measures[f"uid_range_1000_{fields}_{who}"] = repeat(client, f'RETURN fn::mail_message_list({{ mailbox: "{inbox}", uid_min: 1, limit: 1000, fields: "{fields}" }});', repetitions)
        rng = f'type::record("mail_message", fn::mail_message_key_text({inbox}, 1)..fn::mail_message_key_text({inbox}, 1001))'
        measures[f"raw_range_1000_uid_{who}"] = repeat(client, f"RETURN (SELECT VALUE uid FROM {rng} WHERE mailbox = {inbox});", repetitions)
        measures[f"raw_range_1000_all_{who}"] = repeat(client, f"RETURN array::len(SELECT * FROM {rng} WHERE mailbox = {inbox});", repetitions)
        measures[f"raw_range_1000_no_filter_{who}"] = repeat(client, f"RETURN array::len(SELECT VALUE uid FROM {rng});", repetitions)
        measures[f"explain_range_{who}"] = client.one(f"SELECT uid FROM {rng} WHERE mailbox = {inbox} EXPLAIN;")[0]
    # LIST de 200 dossiers et de leurs abonnements
    count = root.one(f"RETURN (SELECT VALUE mailbox_count FROM ONLY {account});")[0]
    root.one(f'FOR $n IN <array> (0..{max(0, 200 - count)}) {{ fn::mail_mailbox_create({{ account: "{account}", path: string::concat("Banc/D", <string> $n) }}); }};')
    measures["list_200_member"] = repeat(jean, 'RETURN { boxes: fn::mail_mailbox_list({}), subscriptions: fn::mail_subscription_list({}) };', repetitions)
    measures["list_200_mailboxes_member"] = repeat(jean, "RETURN fn::mail_mailbox_list({});", repetitions)
    measures["list_200_subscriptions_member"] = repeat(jean, "RETURN fn::mail_subscription_list({});", repetitions)
    measures["list_200_root"] = repeat(root, f'RETURN {{ boxes: fn::mail_mailbox_list({{ account: "{account}" }}), subscriptions: fn::mail_subscription_list({{ account: "{account}" }}) }};', repetitions)
    # EXPUNGE de 10 000 messages \Deleted (un sur dix, répartis dans le dossier), lots de 500
    marked = [uid for uid in range(1, total + 1) if uid % 10 == 0][:10000]
    for start in range(0, len(marked), 500):
        root.one(f'RETURN fn::mail_message_flags_set({{ mailbox: "{inbox}", uids: {json.dumps(marked[start:start + 500])}, add: ["$deleted"] }});')
    deleted_before = root.one(f"RETURN (SELECT VALUE deleted_count FROM ONLY {inbox});")[0]
    times, gone, more = [], 0, True
    while more:
        result, elapsed = jean.one(f'RETURN fn::mail_message_expunge({{ mailbox: "{inbox}" }});')
        if not result["ok"]:
            raise RuntimeError(result["error"]["code"])
        times.append(elapsed)
        gone += len(result["data"]["expunged"])
        more = result["data"]["more"]
    measures["expunge_deleted_member"] = {"marked": len(marked), "deleted_count_before": deleted_before, "expunged": gone,
                                          "calls": len(times), "total_ms": round(sum(times), 1), "per_call": stats(times)}
    measures["consistent_imap"] = root.one(f"""RETURN {{
        deleted_count: (SELECT VALUE deleted_count FROM ONLY {inbox}) == count(SELECT id FROM mail_message WHERE mailbox = {inbox} AND deleted = true),
        keywords: array::len(array::complement(array::distinct(array::flatten(SELECT VALUE keywords FROM mail_message WHERE mailbox = {inbox})), (SELECT VALUE keywords FROM ONLY {inbox}))) == 0,
        subscriptions: count(SELECT id FROM mail_subscription WHERE account = {account}) == (SELECT VALUE mailbox_count FROM ONLY {account})
    }};""")[0]
    for name, limit in (("select_uids_member", 1500.0), ("fetch_flags_all_member", 10000.0), ("search_unseen_member", 2000.0),
                        ("search_from_member", 10000.0), ("expunge_deleted_member", 30000.0)):
        measures[name]["objective_ms"] = limit
        measures[name]["holds"] = measures[name]["total_ms"] <= limit
    for name, limit in (("store_uid_member", 30.0), ("list_200_member", 50.0)):
        measures[name]["objective_p95_ms"] = limit
        measures[name]["holds"] = measures[name]["p95_ms"] <= limit
    return measures


SORT_LOAD = """FOR $c IN {ids} {{
    LET $box = (SELECT uid_next FROM ONLY {inbox});
    LET $n = $box.uid_next;
    LET $m = (SELECT VALUE modseq FROM ONLY {account}) + 1;
    LET $reply = $n > 1 AND $n % 2 = 0;
    LET $parent = string::concat("m", <string> ($n - 1 - ($n % 7)), "@banc.test");
    CREATE fn::mail_message_key({inbox}, $n) CONTENT {{ tenant: auth_organization:alpha, account: {account}, owner: auth_identity:jean, mailbox: {inbox},
        content: type::record($c), origin: "import", uid: $n, modseq: $m, create_modseq: $m, email_id: <string> rand::uuid::v7(), thread: <string> rand::uuid::v7(),
        received_at: time::now(), sent_at: d"2026-01-01T00:00:00Z" + <duration> string::concat(<string> (($n * 7919) % 31536000), "s"),
        sent_offset: (($n % 5) - 2) * 60, size: 4096, keywords: [],
        message_id: string::concat("m", <string> $n, "@banc.test"), base_subject: string::concat("Sujet ", <string> ($n % 997)), subject_reply: $reply,
        sort_from: string::concat("exp", <string> ($n % 13)), sort_to: "jean", sort_display_from: string::concat("expéditeur ", <string> ($n % 101)),
        envelope: {{ subject: "Sujet", from: [{{ name: "Expéditeur", address: "exp@ailleurs.test" }}], to: [{{ address: "jean@bench.test" }}],
            in_reply_to: IF $reply {{ [$parent] }} ELSE {{ [] }}, references: IF $reply {{ [$parent] }} ELSE {{ [] }} }},
        structure: {{ type: "text/plain", size: 4096, lines: 80 }} }};
}};"""


def scope(user, inbox):
    """Contrôle du titulaire (`fn::mail_mailbox_scope`, au nom du membre) : compte du dossier et
    durée."""
    result, elapsed = user.one(f'RETURN fn::mail_mailbox_scope({{ mailbox: "{inbox}" }});')
    if not result["ok"]:
        raise RuntimeError(result["error"]["code"])
    return result["data"]["account"], elapsed


def walk_keys(user, system, inbox, field, total, step=1, chunk=5000):
    """Projection `field` de `fn::mail_message_keys` des UID `1, 1 + step, …` du dossier (UID 1 à
    `total`), 5 000 par appel, comme la session IMAP : contrôle du titulaire une fois au nom du
    membre, puis plages d'UID pour tout le dossier (`step` 1), listes d'UID sinon, sous la session
    système. Durée totale (contrôle compris), appels, éléments."""
    uids = list(range(1, total + 1, step))
    account, total_ms = scope(user, inbox)
    calls, items = 1, 0
    for start in range(0, len(uids), chunk):
        part = uids[start:start + chunk]
        selection = (f"uid_min: {part[0]}, uid_max: {part[-1]}" if step == 1 else f"uids: {json.dumps(part)}")
        limit = f", limit: {len(part)}" if step == 1 else ""
        result, elapsed = system.one(f'RETURN fn::mail_message_keys({{ mailbox: "{inbox}", account: "{account}", {selection}{limit}, fields: "{field}" }});')
        if not result["ok"]:
            raise RuntimeError(result["error"]["code"])
        total_ms += elapsed
        calls += 1
        items += len(result["data"]["items"])
    return {"total_ms": round(total_ms, 1), "calls": calls, "items": items}


def sort_thread(root, jean, account, inbox, total, repetitions):
    """Mesures du sous-lot 9d côté base (plan du lot 9, §5.3, §9.4)."""
    measures = {}
    done, start = 0, time.perf_counter()
    while done < total:
        batch = min(500, total - done)
        ids = contents(root, account, batch)
        result = root.sql(SORT_LOAD.format(ids=json.dumps(ids), inbox=inbox, account=account))[-1]
        if result["status"] != "OK":
            raise RuntimeError(str(result["result"])[:300])
        done += batch
        print(f"  chargement : {done}/{total}", file=sys.stderr)
    measures["load_per_second_root"] = round(total / (time.perf_counter() - start), 1)
    runs = {"search_unflagged": [], "sort_projection": [], "thread_projection": [],
            "sort_projection_sparse": [], "thread_projection_sparse": []}
    for _ in range(repetitions):
        runs["search_unflagged"].append(walk(jean, lambda cursor: f'RETURN fn::mail_message_search({{ mailbox: "{inbox}", criteria: [{{ op: "flag", name: "flagged" }}, {{ op: "not" }}], limit: 50000, uid_min: {cursor or 1} }});', "next_uid"))
        runs["sort_projection"].append(walk_keys(jean, root, inbox, "sort", total))
        runs["thread_projection"].append(walk_keys(jean, root, inbox, "thread", total))
        runs["sort_projection_sparse"].append(walk_keys(jean, root, inbox, "sort", total, step=5))
        runs["thread_projection_sparse"].append(walk_keys(jean, root, inbox, "thread", total, step=5))
    for name, values in runs.items():
        measured = stats([run["total_ms"] for run in values])
        measured.update(calls=values[0]["calls"], items=values[0]["items"])
        # Recherche au nom du membre ; clés : contrôle au nom du membre, lecture système
        measures[f"{name}_member" if name == "search_unflagged" else f"{name}_scoped"] = measured
    # Tri fait par SurrealDB, pour comparaison : tout le dossier, sans puis avec un index d'essai
    order = f"RETURN array::len(SELECT uid, sent_at FROM mail_message WHERE mailbox = {inbox} ORDER BY sent_at);"
    measures["surreal_order_by_sent_at_member"] = repeat(jean, order, repetitions)
    measures["surreal_order_by_sent_at_root"] = repeat(root, order, repetitions)
    root.one("DEFINE INDEX OVERWRITE banc_tri_sent_at ON TABLE mail_message FIELDS mailbox, sent_at;")
    measures["surreal_order_by_sent_at_indexed_member"] = repeat(jean, order, repetitions)
    measures["surreal_order_by_sent_at_indexed_root"] = repeat(root, order, repetitions)
    measures["explain_order_indexed"] = root.one(f"SELECT uid FROM mail_message WHERE mailbox = {inbox} ORDER BY sent_at EXPLAIN;")[0]
    root.one("REMOVE INDEX banc_tri_sent_at ON TABLE mail_message;")
    # Objectifs du plan (§9.4) : SORT (DATE) UTF-8 ALL ≤ 3 s, THREAD=REFERENCES UTF-8 ALL ≤ 5 s de
    # bout en bout ; part de la base ici (ALL : aucune recherche), tri et fils en Rust à ajouter
    measures["sort_all_database_part_p50_ms"] = measures["sort_projection_scoped"]["p50_ms"]
    measures["thread_all_database_part_p50_ms"] = measures["thread_projection_scoped"]["p50_ms"]
    return measures


def pop3(root, jean, account, inbox, total, repetitions):
    """Mesures des sous-lots 9e et 9f côté base (plan du lot 9, §6.2, §9.4) : photographie de la
    boîte de POP3 (contrôle du titulaire au nom du membre, puis projection `size` de
    `fn::mail_message_keys` en pages de 50 000 sous la session système)
    comparée à la liste des UID de `SELECT` d'IMAP (projection `uid` de `fn::mail_message_list`) ; fiche d'un message relue par `RETR` (projection `flags`
    d'un UID) ; `\\Seen` posé par `RETR`."""
    measures = {}
    done, start = 0, time.perf_counter()
    while done < total:
        batch = min(500, total - done)
        ids = contents(root, account, batch)
        result = root.sql(SORT_LOAD.format(ids=json.dumps(ids), inbox=inbox, account=account))[-1]
        if result["status"] != "OK":
            raise RuntimeError(str(result["result"])[:300])
        done += batch
        print(f"  chargement : {done}/{total}", file=sys.stderr)
    measures["load_per_second_root"] = round(total / (time.perf_counter() - start), 1)
    sizes = lambda account: lambda cursor: f'RETURN fn::mail_message_keys({{ mailbox: "{inbox}", account: "{account}", fields: "size", limit: 50000, uid_min: {cursor or 1} }});'
    uids = lambda cursor: f'RETURN fn::mail_message_list({{ mailbox: "{inbox}", fields: "uid", limit: 50000, uid_min: {cursor or 1} }});'
    runs = {"snapshot_size": [], "select_uid": []}
    for _ in range(repetitions):
        owner, scope_ms = scope(jean, inbox)
        snapshot = walk(root, sizes(owner), "uid_min")
        snapshot.update(total_ms=round(snapshot["total_ms"] + scope_ms, 1), calls=snapshot["calls"] + 1)
        runs["snapshot_size"].append(snapshot)
        runs["select_uid"].append(walk(jean, uids, "uid_min"))
    for name, values in runs.items():
        measured = stats([run["total_ms"] for run in values])
        measured.update(calls=values[0]["calls"], items=values[0]["items"])
        measures[f"{name}_scoped" if name == "snapshot_size" else f"{name}_member"] = measured
    middle = max(1, total // 2)
    measures["retr_row_member"] = repeat_fn(jean, lambda i: f'RETURN fn::mail_message_list({{ mailbox: "{inbox}", uids: [{1 + (i * 7919) % total}], limit: 1, fields: "flags" }});', repetitions)
    measures["retr_seen_member"] = repeat_fn(jean, lambda i: f'RETURN fn::mail_message_flags_set({{ mailbox: "{inbox}", uids: [{1 + (i * 104729 + middle) % total}], add: ["$seen"] }});', repetitions)
    # Objectif du plan (§9.4) : STAT d'une boîte de 50 000 messages ≤ 2 s de bout en bout
    measures["stat_database_part_p50_ms"] = measures["snapshot_size_scoped"]["p50_ms"]
    return measures


FT_VOCABULARY = 40000
FT_KEY = b"cle-de-recherche-du-banc"
FT_BATCH = 32
FT_LOAD = """FOR $c IN {ids} {{
    LET $box = (SELECT uid_next FROM ONLY {inbox});
    LET $m = (SELECT VALUE modseq FROM ONLY {account}) + 1;
    CREATE fn::mail_message_key({inbox}, $box.uid_next) CONTENT {{ tenant: auth_organization:alpha, account: {account}, owner: {owner}, mailbox: {inbox},
        content: type::record($c), origin: "import", uid: $box.uid_next, modseq: $m, create_modseq: $m, email_id: <string> rand::uuid::v7(), thread: <string> rand::uuid::v7(),
        received_at: time::now(), size: 4096, keywords: [], seen: $box.uid_next % 3 = 0, message_id: string::concat($c, "@banc.test"), base_subject: "Sujet",
        envelope: {{ subject: "Sujet", from: [{{ name: "Expéditeur", address: "exp@ailleurs.test" }}] }}, structure: {{ type: "text/plain", size: 4096, lines: 80 }} }};
}};"""
FT_MARIE = """
CREATE auth_identity:marie CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "marie@bench.test" } };
RELATE auth_identity:marie->auth_member_of->auth_organization:alpha;
CREATE auth_session:marie CONTENT { identity: auth_identity:marie, organization: auth_organization:alpha, idle_expires_at: time::now() + 1d, expires_at: time::now() + 1d };
LET $domain = (SELECT VALUE id FROM ONLY mail_domain LIMIT 1);
LET $account = fn::mail_account_create({ identity: "auth_identity:marie", domain: <string> $domain, local_part: "marie" }).data.account.id;
RETURN { account: <string> $account, inbox: <string> (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account AND role = "inbox" LIMIT 1) };
"""


class DiskServer(modules.core.SurrealServer):
    """Serveur SurrealDB jetable sur disque (RocksDB ou SurrealKV, dossier `path`), arrêtable et
    redémarrable."""

    def __init__(self, engine, path):
        super().__init__()
        self.engine, self.path = engine, path

    def __enter__(self):
        return self.start()

    def start(self):
        log = tempfile.TemporaryFile()
        self.process = subprocess.Popen(
            [modules.core.SURREAL, "start", "--log", "error", "--user", self.user, "--pass", self.password,
             "--bind", f"127.0.0.1:{self.port}", f"{self.engine}:{self.path}"], stdout=subprocess.DEVNULL, stderr=log)
        # Une grande base RocksDB peut mettre plusieurs minutes à rouvrir : sonde patiente
        deadline = time.monotonic() + 900
        while time.monotonic() < deadline and self.process.poll() is None:
            try:
                ready = subprocess.run([modules.core.SURREAL, "is-ready", "--endpoint", self.endpoint],
                                       capture_output=True, timeout=30).returncode == 0
            except subprocess.TimeoutExpired:
                ready = False
            if ready:
                return self
            time.sleep(1)
        log.seek(0)
        raise RuntimeError("Serveur sur disque non démarré : " + log.read().decode(errors="replace")[-2000:])

    def stop(self):
        self.process.terminate()
        self.process.wait(timeout=300)
        self.process = None


class HostDatabase(modules.ModuleDatabase):
    """Base de l'hôte `lyxal-groupware` : tous les modules de son `build.rs`, comme en service."""

    def install(self):
        listed = re.findall(r'\("(lyxal_\w+)", None\)', (ROOT / "apps/lyxal-groupware/build.rs").read_text())
        original = modules.install_order

        def order(name):
            if name != self.module:
                return original(name)
            return list(dict.fromkeys(dependency for module in listed for dependency in original(module)))

        modules.install_order = order
        try:
            super().install()
        finally:
            modules.install_order = original


def moves(server, total, repetitions):
    """100 messages déplacés, effacés, puis marqués \\Deleted et effacés, une transaction par appel."""
    measures = {}
    for kind, name in ((HostDatabase, "hote"), (modules.ModuleDatabase, "module")):
        print(f"Déplacements, base {name}…", file=sys.stderr)
        database = kind(server, "lyxal_mail", name, [])
        database.install()
        # Jeton de 15 minutes : redemandé avant chaque série
        root = Client(server, database)

        def member():
            return Client(server, database, database.token({"id": "auth_session:jean", "pv": 1, "permissions": ["mail.mailbox.access"]}))

        setup = root.sql(SETUP)[-1]["result"]
        account, boxes = setup["account"], dict(setup["boxes"])
        inbox, target = boxes["INBOX"], boxes["B1"]
        load(root, account, inbox, total, True)
        uids = lambda first: json.dumps(list(range(first, first + 100)))
        series = {
            "move_100": lambda i: f'RETURN fn::mail_message_move({{ mailbox: "{inbox}", uids: {uids(1 + 100 * i)}, target: "{target}" }});',
            "expunge_100": lambda i: f'RETURN fn::mail_message_expunge({{ mailbox: "{target}", messages: (SELECT VALUE <string> id FROM mail_message WHERE mailbox = {target} LIMIT 100) }});',
            "flag_deleted_100": lambda i: f'RETURN fn::mail_message_flags_set({{ mailbox: "{inbox}", uids: {uids(1 + 100 * (repetitions + i))}, add: ["$deleted"] }});',
            "expunge_deleted_100": lambda i: f'RETURN fn::mail_message_expunge({{ mailbox: "{inbox}", uids: {uids(1 + 100 * (repetitions + i))} }});',
        }
        if total < 200 * repetitions:
            raise SystemExit("--moves demande au moins 200 × --repeat messages")
        measures[name] = {"tables": root.one("RETURN array::len(object::keys((INFO FOR DB).tables));")[0]}
        for label, body in series.items():
            measures[name][label] = repeat_fn(member(), body, repetitions)
        measures[name]["left"] = root.one(f"RETURN array::len(SELECT VALUE id FROM mail_message WHERE account = {account});")[0]
        measures[name]["one_delete"] = one_delete(root)
    return measures


def one_delete(root):
    """Coût d'un `DELETE` nu : 20 fiches d'une table d'essai sans champ ni événement, retirées d'un coup."""
    root.sql("DEFINE TABLE banc_nu SCHEMALESS; FOR $i IN 0..20 { CREATE type::record('banc_nu', $i); };")
    return round(root.one("DELETE banc_nu;")[1] / 20, 2)


def disk_mib(path):
    total = sum(entry.stat().st_size for entry in Path(path).rglob("*") if entry.is_file())
    return round(total / 1048576, 1)


def ft_token(account, word):
    """Jeton opaque d'un mot pour un compte : HMAC-SHA256 tronqué à 80 bits, base32 en minuscules (16 caractères)."""
    digest = hmac.new(FT_KEY, f"{account}\x00{word}".encode(), hashlib.sha256).digest()[:10]
    return base64.b32encode(digest).decode().lower()


class Corpus:
    """Messages synthétiques : `words` mots tirés d'un vocabulaire de 40 000 selon une loi de Zipf."""

    def __init__(self, words, seed):
        self.words, self.random = words, random.Random(seed)
        self.vocabulary = [f"m{rank}" for rank in range(FT_VOCABULARY)]
        weights, total = [], 0.0
        for rank in range(1, FT_VOCABULARY + 1):
            total += 1.0 / rank
            weights.append(total)
        self.cumulative = weights
        self.frequency = {}

    def message(self):
        drawn = list(dict.fromkeys(self.random.choices(self.vocabulary, cum_weights=self.cumulative, k=self.words)))
        for word in drawn:
            self.frequency[word] = self.frequency.get(word, 0) + 1
        return drawn

    def word_near(self, share, count):
        """Mot présent dans la part `share` des `count` messages (le plus proche)."""
        return min(self.frequency, key=lambda word: abs(self.frequency[word] / count - share))


def ft_load(root, account, owner, inbox, total, corpus):
    """Charge `total` messages (contenus et documents, messages par écriture directe, jetons par
    fn::mail_search_index_write en lots de 32) ; temps de chaque étape."""
    timing = {"contents_s": 0.0, "messages_s": 0.0, "index_s": 0.0, "index_calls": []}
    done = 0
    while done < total:
        batch = min(500, total - done)
        start = time.perf_counter()
        ids = contents(root, account, batch)
        timing["contents_s"] += time.perf_counter() - start
        start = time.perf_counter()
        result = root.sql(FT_LOAD.format(ids=json.dumps(ids), inbox=inbox, account=account, owner=owner))[-1]
        if result["status"] != "OK":
            raise RuntimeError(str(result["result"])[:300])
        timing["messages_s"] += time.perf_counter() - start
        for chunk in range(0, batch, FT_BATCH):
            items = [{"content": content, "version": 1, "terms": " ".join(ft_token(account, w) for w in corpus.message())}
                     for content in ids[chunk:chunk + FT_BATCH]]
            data, elapsed = root.one(f"RETURN fn::mail_search_index_write({json.dumps({'items': items})});")
            if not data["ok"] or data["data"]["written"] != len(items):
                raise RuntimeError(str(data)[:300])
            timing["index_s"] += elapsed / 1000
            timing["index_calls"].append(elapsed)
        done += batch
        print(f"  index plein texte : {done}/{total}", file=sys.stderr)
    calls = timing.pop("index_calls")
    timing.update({key: round(value, 1) for key, value in timing.items()})
    timing["index_per_message_ms"] = round(1000 * timing["index_s"] / total, 2)
    timing["index_call_32"] = stats(calls)
    return timing


def server_ms(result):
    """Temps d'exécution annoncé par le serveur (champ `time` d'une réponse /sql), en ms."""
    text = result["time"]
    for unit, factor in (("ns", 1e-6), ("µs", 1e-3), ("us", 1e-3), ("ms", 1.0), ("s", 1000.0)):
        if text.endswith(unit):
            return float(text[:-len(unit)]) * factor
    raise ValueError(text)


FT_WINDOW = 50000


def ft_search(user, system, inbox, account, groups, program, repetitions):
    """Recherche de tout le dossier comme la session IMAP du sous-lot 9b (décisions du CTO après
    9a) : contrôle du titulaire une fois (`fn::mail_mailbox_scope`, au nom de l'utilisateur),
    ensembles lus une fois dans l'index sous la session système (`fn::mail_search_text_resolve`)
    et gardés ; puis, sauf pour des feuilles text seules en conjonction (`program` absent :
    résultat calculé par la session), fenêtres de 50 000 UID de `fn::mail_message_search` (au nom
    de l'utilisateur) qui reçoivent chacune la part des ensembles de leur fenêtre. `groups` : un
    critère par feuille, chacun une liste de groupes de jetons."""
    uid_max = system.one(f"RETURN (SELECT VALUE uid_next FROM ONLY {inbox}) - 1;")[0]
    runs = []
    leaves = json.dumps({"mailbox": inbox, "account": account, "leaves": [{"terms": terms} for terms in groups], "text_version": 1})
    for _ in range(repetitions):
        start = time.perf_counter()
        _, scope_ms = scope(user, inbox)
        resolved, resolve_ms = system.one(f"RETURN fn::mail_search_text_resolve({leaves});")
        if not resolved["ok"]:
            raise RuntimeError(resolved["error"]["code"])
        found = [set(uids) for uids in resolved["data"]["found"]]
        unindexed = set(resolved["data"]["unindexed"])
        calls, items, maybe = 2, 0, 0
        if program is None:
            upper = set.intersection(*[uids | unindexed for uids in found])
            sure = set.intersection(*found)
            items, maybe = len(upper), len(upper - sure)
        else:
            low = 1
            while low <= uid_max:
                high = min(uid_max, low + FT_WINDOW - 1)
                texts = {"found": [sorted(uid for uid in uids if low <= uid <= high) for uids in found],
                         "unindexed": sorted(uid for uid in unindexed if low <= uid <= high)}
                result, _ = user.one(f'RETURN fn::mail_message_search({{ mailbox: "{inbox}", criteria: {json.dumps(program)}, '
                                     f"texts: {json.dumps(texts)}, limit: 50000, uid_min: {low}, uid_max: {high} }});")
                if not result["ok"]:
                    raise RuntimeError(result["error"]["code"])
                calls += 1
                items += len(result["data"]["uids"])
                maybe += len(result["data"]["unindexed"])
                low = result["data"]["next_uid"] or high + 1
        runs.append({"total_ms": (time.perf_counter() - start) * 1000, "items": items, "maybe": maybe, "calls": calls,
                     "scope_ms": scope_ms, "resolve_ms": resolve_ms})
    measured = stats([run["total_ms"] for run in runs])
    measured.update(found=runs[0]["items"], to_verify=runs[0]["maybe"], calls=runs[0]["calls"],
                    scope_p50_ms=round(statistics.median(run["scope_ms"] for run in runs), 2),
                    resolve_p50_ms=round(statistics.median(run["resolve_ms"] for run in runs), 2))
    return measured


def fulltext(server, database, root, jean, service, account, inbox, args):
    """Mesures du lot 9a (plan du lot 9, §3.2, §3.6.4, §9.4 côté base)."""
    measures = {"words_per_message": args.words, "vocabulary": FT_VOCABULARY}
    marie_setup = root.sql(FT_MARIE)[-1]["result"]
    corpus_jean, corpus_marie = Corpus(args.words, 7), Corpus(args.words, 11)
    print("Index plein texte : chargement…", file=sys.stderr)
    measures["load_jean"] = ft_load(root, account, "auth_identity:jean", inbox, args.messages, corpus_jean)
    small = max(100, args.messages // 10)
    measures["load_marie"] = ft_load(root, marie_setup["account"], "auth_identity:marie", marie_setup["inbox"], small, corpus_marie)
    # Jetons d'accès émis après le chargement, valables un jour (ceux du banc expirent après 15 minutes)
    expires = int(time.time()) + 86400

    def session(identity, permission):
        return Client(server, database, database.token({"id": f"auth_session:{identity}", "pv": 1, "permissions": [permission], "exp": expires}))

    jean, service, marie = session("jean", "mail.mailbox.access"), session("worker", "mail.worker"), session("marie", "mail.mailbox.access")
    if args.engine == "rocksdb":
        measures["disk_after_load_mib"] = disk_mib(args.data_dir)
    # 1. Une mise à jour de la seule liste messages fait-elle recalculer l'index des jetons ?
    indexed = root.one(f'RETURN (SELECT VALUE id FROM mail_search_doc WHERE account = {account} AND state = "indexed" LIMIT 200);')[0]
    empty = contents(root, account, 200)
    blank = [f"mail_search_doc:{content.split(':', 1)[1]}" for content in empty]
    check = {}
    for name, docs in (("indexed", indexed), ("pending_empty", blank)):
        times = []
        for doc in docs:
            times.append(server_ms(root.sql(f"UPDATE {doc} SET messages += mail_message:banc_essai RETURN NONE;")[-1]))
            root.sql(f"UPDATE {doc} SET messages -= mail_message:banc_essai RETURN NONE;")
        check[f"messages_update_{name}_server"] = stats(times)
    rewrite = []
    for doc in indexed[:50]:
        terms = " ".join(ft_token(account, w) for w in corpus_jean.message())
        rewrite.append(server_ms(root.sql(f"UPDATE {doc} SET terms = {json.dumps(terms)} RETURN NONE;")[-1]))
    check["terms_rewrite_indexed_server"] = stats(rewrite)
    # Recalcul : la mise à jour coûte sur un document indexé au moins la moitié du surcoût d'une réécriture des jetons
    base = check["messages_update_pending_empty_server"]["p50_ms"]
    check["messages_update_reindexes"] = check["messages_update_indexed_server"]["p50_ms"] - base > 0.5 * (check["terms_rewrite_indexed_server"]["p50_ms"] - base)
    measures["messages_update_check"] = check
    # Copie d'un message (membre) : la garde ajoute la copie au document du contenu
    measures["copy_one_member"] = repeat_fn(jean, lambda i: f'RETURN fn::mail_message_copy({{ mailbox: "{inbox}", uids: [{i + 1}], target: "{inbox}" }});', args.repeat)
    # 2. Écriture des jetons d'un message à la fois (compte de service), comme à la remise
    fresh = contents(root, account, args.repeat)
    single = []
    for content in fresh:
        terms = " ".join(ft_token(account, w) for w in corpus_jean.message())
        data, elapsed = service.one(f"RETURN fn::mail_search_index_write({json.dumps({'items': [{'content': content, 'version': 1, 'terms': terms}]})});")
        if not data["ok"]:
            raise RuntimeError(str(data)[:300])
        single.append(elapsed)
    measures["index_write_one_worker"] = stats(single)
    # 3. Recherches sous la session d'un membre
    count = args.messages
    words = {"frequent": corpus_jean.word_near(0.5, count), "medium": corpus_jean.word_near(0.02, count), "rare": corpus_jean.word_near(0.0005, count)}
    measures["words"] = {name: {"word": word, "share": round(corpus_jean.frequency[word] / count, 5)} for name, word in words.items()}
    terms = lambda name, owner=account: [[ft_token(owner, words[name])]]  # noqa: E731
    text = {"op": "text", "set": 0}
    repetitions = max(3, args.repeat // 3)
    print("Index plein texte : recherches…", file=sys.stderr)
    measures["search_frequent_member"] = ft_search(jean, root, inbox, account, [terms("frequent")], None, repetitions)
    measures["search_medium_member"] = ft_search(jean, root, inbox, account, [terms("medium")], None, repetitions)
    measures["search_rare_member"] = ft_search(jean, root, inbox, account, [terms("rare")], None, repetitions)
    measures["search_two_words_member"] = ft_search(jean, root, inbox, account, [terms("medium") + terms("rare")], None, repetitions)
    measures["search_frequent_seen_member"] = ft_search(jean, root, inbox, account, [terms("frequent")], [text, {"op": "flag", "name": "seen"}, {"op": "and", "count": 2}], repetitions)
    measures["search_frequent_not_seen_member"] = ft_search(jean, root, inbox, account, [terms("frequent")], [text, {"op": "flag", "name": "seen"}, {"op": "not"}, {"op": "and", "count": 2}], repetitions)
    measures["search_not_rare_member"] = ft_search(jean, root, inbox, account, [terms("rare")], [text, {"op": "not"}], repetitions)
    marie_words = {"frequent": corpus_marie.word_near(0.5, small), "rare": corpus_marie.word_near(0.005, small)}
    for name, word in marie_words.items():
        measures[f"search_small_account_{name}_member"] = ft_search(marie, root, marie_setup["inbox"], marie_setup["account"], [[[ft_token(marie_setup["account"], word)]]], None, repetitions)
    measures["explain_text_root"] = root.one(f'SELECT id FROM mail_search_doc WHERE terms @1,OR@ "{ft_token(account, words["rare"])}" AND account = {account} AND state = "indexed" AND version = 1 EXPLAIN;')[0]
    # Contenus pas encore indexés : 1 000 documents remis à pending (écriture directe, version gardée)
    root.one(f'UPDATE (SELECT VALUE id FROM mail_search_doc WHERE account = {account} AND state = "indexed" LIMIT 1000) SET state = "pending";')
    measures["search_rare_1000_unindexed_member"] = ft_search(jean, root, inbox, account, [terms("rare")], None, repetitions)
    root.one(f'UPDATE (SELECT VALUE id FROM mail_search_doc WHERE account = {account} AND state = "pending" AND version = 1) SET state = "indexed";')
    for name, limit in (("search_frequent_member", 2000.0), ("search_rare_member", 200.0)):
        measures[name]["objective_p95_ms"] = limit
        measures[name]["holds"] = measures[name]["p95_ms"] <= limit
    # 4. Réindexation et réservation par le worker sur un arriéré (tous les documents de jean)
    print("Index plein texte : réindexation et réservation…", file=sys.stderr)
    reindex, marked = [], 1
    while marked:
        data, elapsed = service.one(f'RETURN fn::mail_search_reindex({{ below_version: 2, account: "{account}", limit: 10000 }});')
        marked = data["data"]["marked"] if data["data"]["next"] else 0
        reindex.append(elapsed)
    measures["reindex_10000_worker"] = stats(reindex)
    measures["status_backlog_member"] = repeat(jean, f'RETURN fn::mail_search_status({{ account: "{account}" }});', max(5, args.repeat // 3))
    measures["pending_backlog"] = jean.one(f'RETURN fn::mail_search_status({{ account: "{account}" }}).data.pending;')[0]
    for limit in (32, 500):
        measures[f"pending_reserve_{limit}_worker"] = repeat_fn(service, lambda i: f"RETURN fn::mail_search_pending({{ version: 2, limit: {limit} }});", max(5, args.repeat // 3))
    measures["consistent_index"] = root.one(f"""RETURN {{
        documents: count(SELECT id FROM mail_search_doc) == count(SELECT id FROM mail_content),
        status: math::sum(object::values(fn::mail_search_status({{ account: "{account}" }}).data)) == count(SELECT id FROM mail_search_doc WHERE account = {account}),
        messages: array::len(array::flatten(SELECT VALUE messages FROM mail_search_doc WHERE account = {account})) == count(SELECT id FROM mail_message WHERE account = {account})
    }};""")[0]
    return measures


def repeat_fn(client, body, repetitions):
    times = []
    for i in range(repetitions):
        result, elapsed = client.one(body(i))
        if isinstance(result, dict) and result.get("ok") is False:
            raise RuntimeError(result["error"]["code"])
        times.append(elapsed)
    return stats(times)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--messages", type=int, default=20000)
    parser.add_argument("--delivery", type=int, default=300)
    parser.add_argument("--repeat", type=int, default=30)
    parser.add_argument("--fast-load", action="store_true", help="charger la boîte par écriture directe (session système)")
    parser.add_argument("--imap", action="store_true", help="mesures du lot 8b (plan du lot 8, §20 côté base)")
    parser.add_argument("--imap-only", action="store_true", help="mesures du lot 8b seulement, sans celles du lot 4c")
    parser.add_argument("--fulltext-body", action="store_true", help="mesures du lot 9a (index plein texte du schéma réel)")
    parser.add_argument("--fulltext-only", action="store_true", help="mesures du lot 9a seulement")
    parser.add_argument("--words", type=int, default=250, help="mots tirés par message (index plein texte)")
    parser.add_argument("--sort-thread", action="store_true", help="mesures du sous-lot 9d seulement (SORT, THREAD, côté base)")
    parser.add_argument("--pop3", action="store_true", help="mesures du sous-lot 9e seulement (photographie de POP3, côté base)")
    parser.add_argument("--moves", action="store_true", help="mesures du déplacement et de l'effacement seulement, base complète de l'hôte puis module seul")
    parser.add_argument("--engine", choices=["memory", "rocksdb", "surrealkv"], default="memory")
    parser.add_argument("--data-dir", type=Path, help="dossier de données vide ou absent (rocksdb, surrealkv)")
    parser.add_argument("--settle", type=int, default=60, help="secondes de repos après le redémarrage (rocksdb)")
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    if args.engine != "memory" and (args.data_dir is None or (args.data_dir.exists() and any(args.data_dir.iterdir()))):
        parser.error("--engine rocksdb ou surrealkv exige --data-dir vide ou absent")
    results = {"machine": {"platform": platform.platform(), "python": platform.python_version(), "cpus": os.cpu_count()},
               "messages": args.messages, "engine": args.engine, "measures": {}}
    measures = results["measures"]
    server_context = DiskServer(args.engine, args.data_dir) if args.engine != "memory" else modules.core.SurrealServer()
    with server_context as server:
        if args.moves:
            results["moves"] = moves(server, args.messages, args.repeat)
            text = json.dumps(results, indent=2, ensure_ascii=False)
            if args.out:
                args.out.write_text(text + "\n")
            print(text)
            return
        database = modules.ModuleDatabase(server, "lyxal_mail", "banc", [])
        database.install()
        member = database.token({"id": "auth_session:jean", "pv": 1, "permissions": ["mail.mailbox.access"]})
        worker = database.token({"id": "auth_session:worker", "pv": 1, "permissions": ["mail.worker"]})
        root, jean, service = Client(server, database), Client(server, database, member), Client(server, database, worker)
        setup = root.sql(SETUP)[-1]["result"]
        account, boxes = setup["account"], dict(setup["boxes"])
        inbox = boxes["INBOX"]
        if args.pop3:
            print("POP3…", file=sys.stderr)
            results["pop3"] = pop3(root, jean, account, inbox, args.messages, args.repeat)
            text = json.dumps(results, indent=2, ensure_ascii=False)
            if args.out:
                args.out.write_text(text + "\n")
            print(text)
            return
        if args.sort_thread:
            print("Tri et fils…", file=sys.stderr)
            results["sort_thread"] = sort_thread(root, jean, account, inbox, args.messages, args.repeat)
            text = json.dumps(results, indent=2, ensure_ascii=False)
            if args.out:
                args.out.write_text(text + "\n")
            print(text)
            return
        if args.fulltext_body or args.fulltext_only:
            results["fulltext"] = fulltext(server, database, root, jean, service, account, inbox, args)
            if args.engine != "memory":
                results["fulltext"]["disk_after_measures_mib"] = disk_mib(args.data_dir)
                # Mesures gardées avant le redémarrage (une réouverture en échec ne les perd pas)
                if args.out:
                    args.out.write_text(json.dumps(results, indent=2, ensure_ascii=False) + "\n")
                server.stop()
                results["fulltext"]["disk_after_stop_mib"] = disk_mib(args.data_dir)
                server.start()
                time.sleep(args.settle)
                results["fulltext"]["disk_after_restart_mib"] = disk_mib(args.data_dir)
                results["fulltext"]["settle_seconds"] = args.settle
        if args.fulltext_only:
            text = json.dumps(results, indent=2, ensure_ascii=False)
            if args.out:
                args.out.write_text(text + "\n")
            print(text)
            return
        print("Chargement de la boîte…", file=sys.stderr)
        measures["load_per_second_root"] = load(root, account, inbox, args.messages, args.fast_load)
        if args.imap or args.imap_only:
            print("Mesures IMAP…", file=sys.stderr)
            results["imap"] = imap(root, jean, account, inbox, args.repeat)
        if args.imap_only:
            text = json.dumps(results, indent=2, ensure_ascii=False)
            if args.out:
                args.out.write_text(text + "\n")
            print(text)
            return
        print("Remise…", file=sys.stderr)
        measures["delivery_member"] = delivery(jean, root, account, inbox, args.delivery, 2_000_000)
        measures["delivery_worker"] = delivery(service, root, account, inbox, args.delivery, 3_000_000)
        measures["delivery_root"] = delivery(root, root, account, inbox, args.delivery, 4_000_000)
        # Part de la validation des paramètres (lyxal_core) : même appel, refusé juste après elle
        # (dossier absent), sous la session système
        refused = message_sql("mail_content:absent", "mail_mailbox:absent", 0)
        measures["delivery_validation_only_root"] = repeat_error(root, f"RETURN {refused};", "MAIL_MAILBOX_NOT_FOUND", args.repeat)
        print("Contention…", file=sys.stderr)
        per_client = max(25, args.delivery // 4)
        measures["contention_same_mailbox"] = contention(server, database, member, root, account, [inbox] * 4, per_client)
        measures["contention_four_mailboxes"] = contention(server, database, member, root, account,
                                                           [boxes[f"B{n}"] for n in range(1, 5)], per_client)
        print("Lectures…", file=sys.stderr)
        last = root.one(f'RETURN (SELECT VALUE id FROM ONLY mail_message WHERE mailbox = {inbox} ORDER BY uid DESC LIMIT 1);')[0]
        measures["flag_member"] = repeat(jean, f'RETURN fn::mail_message_flags_set({{ messages: ["{last}"], replace: [IF rand::bool() {{ "$seen" }} ELSE {{ "$flagged" }}] }});', args.repeat)
        for who, client in (("member", jean), ("root", root)):
            measures[f"page_first_{who}"] = repeat(client, f'RETURN fn::mail_message_list({{ mailbox: "{inbox}", limit: 50 }});', args.repeat)
            measures[f"page_uid_{who}"] = repeat(client, f'RETURN fn::mail_message_list({{ mailbox: "{inbox}", uid_min: 1, limit: 50 }});', args.repeat)
            measures[f"uid_range_1000_{who}"] = repeat(client, f'RETURN fn::mail_message_list({{ mailbox: "{inbox}", uid_min: 1, limit: 1000 }});', args.repeat)
        # Changements : 1 000 drapeaux (deux lots de 500) et 200 effacements depuis un point de synchronisation
        since = root.one(f"RETURN (SELECT VALUE modseq FROM ONLY {account});")[0]
        ids = root.one(f'RETURN (SELECT VALUE <string> id FROM mail_message WHERE mailbox = {inbox} ORDER BY uid LIMIT 1200);')[0]
        for chunk in (ids[:500], ids[500:1000]):
            root.one(f"RETURN fn::mail_message_flags_set({{ messages: {json.dumps(chunk)}, add: [\"banc\"] }});")
        root.one(f'RETURN fn::mail_message_expunge({{ mailbox: "{inbox}", messages: {json.dumps(ids[1000:1200])} }});')
        for who, client in (("member", jean), ("root", root)):
            measures[f"changes_1200_{who}"] = repeat(client, f'RETURN fn::mail_message_changes({{ account: "{account}", since: {since}, limit: 5000 }});', max(5, args.repeat // 3))
            measures[f"changes_mailbox_{who}"] = repeat(client, f'RETURN fn::mail_message_changes({{ mailbox: "{inbox}", since: {since}, limit: 1000 }});', max(5, args.repeat // 3))
        consistent = root.one(f"""RETURN {{
            account: (SELECT VALUE message_count FROM ONLY {account}) == array::len(SELECT VALUE id FROM mail_message WHERE account = {account}),
            uids: array::len(SELECT VALUE id FROM mail_message WHERE mailbox = {inbox}) == array::len(array::distinct(SELECT VALUE uid FROM mail_message WHERE mailbox = {inbox})),
            dates: count(SELECT id FROM mail_message WHERE mailbox_order != fn::mail_message_date_key_text(mailbox, received_at, uid)) == 0
        }};""")[0]
        results["consistent"] = consistent
    for name, threshold in (("flag_member", THRESHOLDS["flag"]), ("page_first_member", THRESHOLDS["page"]),
                            ("changes_1200_member", THRESHOLDS["sync"])):
        measures[name]["threshold_ms"] = threshold
        measures[name]["holds"] = measures[name]["p95_ms"] < threshold
    measures["delivery_member"]["holds_300_per_second"] = measures["delivery_member"]["per_second"] >= 300
    text = json.dumps(results, indent=2, ensure_ascii=False)
    if args.out:
        args.out.write_text(text + "\n")
    print(text)


if __name__ == "__main__":
    main()
