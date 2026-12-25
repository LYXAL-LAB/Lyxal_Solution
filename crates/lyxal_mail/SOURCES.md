# `lyxal_mail` — provenance des sources

Registre de provenance exigé par les décisions F4 et P2 du programme courrier, agendas et
contacts ; ce document porte aussi le rapport complet du tri du code propriétaire de Stalwart, commun aux cinq crates. **Règle : tout élément porté d'un projet extérieur est inscrit ici** — fichier ou
dossier de Lyxal, projet d'origine, commit, licence, chemin d'origine — dans le même changement
que le code. Un élément absent de ce registre ne doit pas exister dans le crate.

## 1. Sources figées (décision C2)

Les sources ne sont pas versées dans le dépôt. `scripts/sources/fetch_sources.sh` les clone dans
`.sources/<nom>/` (dossier ignoré par Git), vérifie le commit reçu et n'exécute rien de ce
qu'il récupère. Changer de commit est un changement comme un autre : plan, registre mis à jour,
validation du CTO (décision P14).

| Nom local | Projet | Adresse | Commit figé | Version | Licence déclarée par le projet |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `stalwart` | Stalwart | <https://github.com/stalwartlabs/stalwart> | `3adead91f3c87e7415b58c9ed8e6ec05a5dda521` | 1.1.1 (16 nov. 2026) | `AGPL-3.0-only OR LicenseRef-SEL` — option AGPL retenue ; parties `LicenseRef-SEL` seule jamais utilisées |
| `mox` | Mox | <https://github.com/mjl-/mox> | `b32f0def9763b2644ad7bd1e8b3894786e80858b` | après v0.0.17 (27 oct. 2026) | MIT (`LICENSE.MIT`) ; liste des suffixes publics sous MPL-2.0 |
| `rustical` | RustiCal | <https://github.com/lennart-k/rustical> | `0698bb6b89b51207652eb60973a86364c3446ecb` | 0.19.1 | `AGPL-3.0-or-later` |
| `sabre_dav` | sabre/dav | <https://github.com/sabre-io/dav> | `be1d58d6bce7ca33313b02909f9088c93c35db02` | après 4.7.1 (1er nov. 2026) | BSD-3-Clause |
| `kumomta` | KumoMTA | <https://github.com/KumoCorp/kumomta> | `81f191dff64876f84ca949b7e1d7771ba335800b` | 11 nov. 2026 (ajouté au lot 6, modèle de l'envoi) | Apache-2.0 |
| `pigeonhole` | Pigeonhole (Dovecot) | <https://github.com/dovecot/pigeonhole> | `1a57373a68439e323dcadc142d358515fe833e9e` | 13 nov. 2026 (ajouté au sous-lot 10a, question Q11 : fichiers `.svtest` de la suite de conformité, jamais copiés) | LGPL-2.1 |

Bibliothèques prises en **dépendances** (crates.io, non copiées) : `mail-parser` 1.0.1,
`mail-builder` 2.0.1, `mail-send` 0.7.0 — toutes `Apache-2.0 OR MIT`. Elles entrent dans
`Cargo.lock` avec le lot qui les ajoute ; `cargo deny check licenses` contrôle l'arbre
(`deny.toml` à la racine). `mail-auth` (`Apache-2.0 OR MIT`) n'est **jamais** une dépendance
d'un paquet du workspace (décision S1 du lot 5, contrôle `check_crypto_dependencies.py`) : seul
l'oracle différentiel `tools/dkim_oracle/`, hors du workspace, en dépend, au commit
`c862df2c6fcd7b9f7eada5fe2d3dc9e6def43429` (0.16.0, 17 nov. 2026, dépôt Git
<https://github.com/stalwartlabs/mail-auth>).

Les quatre premiers clones ont été faits et vérifiés par le script le 18 novembre 2026, depuis
GitHub (et, pour l'essai de l'option `--from`, depuis un miroir local). KumoMTA a été lu pour le
plan du lot 6 dans un clone partiel hors du dépôt ; son entrée du script n'a pas été rejouée.

## 2. Code propriétaire de Stalwart : jamais utilisé (décisions F5 et C3)

`scripts/sources/strip_sel.py`, lancé par `fetch_sources.sh` après le clone, retire de la copie
de travail `.sources/stalwart/` :

* les **fichiers** sous `LicenseRef-SEL` seule (ligne `SPDX-License-Identifier: LicenseRef-SEL`
  hors de tout extrait) : ils sont supprimés ;
* les **extraits** sous `LicenseRef-SEL` dans les fichiers à double licence (blocs
  `SPDX-SnippetBegin` … `SPDX-SnippetEnd`) : leurs lignes sont retirées.

Seule cette copie triée sert de source aux lots suivants. Le dossier `.git` du clone garde les
objets d'origine : après toute commande Git qui restaure des fichiers, relancer
`fetch_sources.sh`, qui refait le tri et la vérification.

### 2.1. Rapport par crate (commit `3adead9`, tri du 18 novembre 2026)

| Crate Stalwart | Fichiers supprimés (`LicenseRef-SEL` seule) | Lignes de ces fichiers | Fichiers avec extraits | Extraits retirés | Lignes d'extraits retirées | Fichiers `.rs` après tri | Lignes `.rs` après tri | Usage prévu dans Lyxal |
| :--- | -: | -: | -: | -: | -: | -: | -: | :--- |
| `calcard` | 0 | 0 | 0 | 0 | 0 | 74 | 43 166 | `lyxal_dav` |
| `common` | 20 | 5 696 | 38 | 166 | 1 804 | 213 | 60 624 | en partie (`network` : hôte et `lyxal_mail`) |
| `coordinator` | 0 | 0 | 1 | 1 | 13 | 13 | 1 031 | non repris |
| `crypto` | 0 | 0 | 0 | 0 | 0 | 47 | 9 696 | non repris à ce jour (niveau B : `rpgp`, décision C7) |
| `dav` | 0 | 0 | 8 | 23 | 245 | 49 | 21 866 | `lyxal_dav`, `lyxal_calendar`, `lyxal_contacts` |
| `dav-proto` | 0 | 0 | 0 | 0 | 0 | 28 | 8 894 | `lyxal_dav` |
| `directory` | 0 | 0 | 2 | 2 | 16 | 20 | 3 993 | non repris (comptes : `lyxal_auth`) |
| `email` | 0 | 0 | 8 | 22 | 159 | 51 | 15 232 | `lyxal_mail` (modèle) |
| `groupware` | 0 | 0 | 2 | 3 | 37 | 49 | 25 938 | `lyxal_calendar`, `lyxal_contacts` |
| `http` | 1 | 301 | 5 | 19 | 262 | 16 | 6 301 | modèle |
| `http-proto` | 0 | 0 | 0 | 0 | 0 | 5 | 752 | non repris |
| `imap` | 0 | 0 | 3 | 4 | 46 | 43 | 14 327 | `lyxal_mail` |
| `imap-proto` | 0 | 0 | 0 | 0 | 0 | 51 | 8 771 | `lyxal_mail_proto` |
| `jmap` | 2 | 893 | 20 | 81 | 1 004 | 152 | 52 558 | `lyxal_mail` ; agendas et contacts : `lyxal_calendar`, `lyxal_contacts` |
| `jmap-proto` | 0 | 0 | 1 | 1 | 12 | 60 | 18 023 | `lyxal_mail_proto` |
| `jmap-tools` | 0 | 0 | 0 | 0 | 0 | 15 | 3 853 | non repris |
| `main` | 0 | 0 | 2 | 13 | 79 | 3 | 1 625 | non repris |
| `managesieve` | 0 | 0 | 1 | 1 | 9 | 17 | 1 999 | `lyxal_mail`, `lyxal_mail_proto` |
| `nlp` | 0 | 0 | 0 | 0 | 0 | 24 | 8 278 | `lyxal_mail_proto` (classifieur FTRL, jetons typés ; lot 11, décision J1) |
| `pop3` | 0 | 0 | 0 | 0 | 0 | 13 | 2 091 | `lyxal_mail`, `lyxal_mail_proto` |
| `registry` | 0 | 0 | 11 | 1 447 | 23 866 | 37 | 104 519 | non repris (configuration de Stalwart) |
| `s3` | 0 | 0 | 0 | 0 | 0 | 8 | 1 755 | non repris |
| `scim` | 17 | 4 565 | 0 | 0 | 0 | 0 | 0 | hors programme (tout est propriétaire) |
| `scim-proto` | 16 | 4 024 | 0 | 0 | 0 | 0 | 0 | hors programme (tout est propriétaire) |
| `services` | 0 | 0 | 15 | 46 | 862 | 42 | 13 805 | modèle (tâches de fond) |
| `sieve` | 0 | 0 | 0 | 0 | 0 | 100 | 24 113 | `lyxal_mail_proto` |
| `smtp` | 1 | 76 | 6 | 25 | 227 | 65 | 24 272 | `lyxal_mail` |
| `smtp-proto` | 0 | 0 | 0 | 0 | 0 | 9 | 4 393 | `lyxal_mail_proto` |
| `smtp-report` | 0 | 0 | 0 | 0 | 0 | 14 | 3 891 | `lyxal_mail_proto` |
| `spam-filter` | 5 | 1 000 | 2 | 3 | 21 | 31 | 10 122 | `lyxal_mail_proto` (analyses, règles, scores) ; `lyxal_mail` (modèle de l'étape de remise et de l'entraînement) ; lot 11 |
| `store` | 4 | 736 | 22 | 98 | 890 | 128 | 38 099 | modèle seulement (décision P4) |
| `telemetry` | 0 | 0 | 0 | 0 | 0 | 26 | 3 609 | non repris |
| `text-extract` | 0 | 0 | 0 | 0 | 0 | 117 | 22 762 | `lyxal_mail` |
| `trc` | 0 | 0 | 3 | 111 | 2 324 | 25 | 15 705 | non repris (journal de Stalwart) |
| `types` | 0 | 0 | 0 | 0 | 0 | 27 | 9 112 | non repris |
| `utils` | 0 | 0 | 1 | 1 | 12 | 35 | 5 506 | non repris |
| **Total** | **66** | **17 291** | **151** | **2 067** | **31 888** | **1 607** | **590 681** | |

Avant tri : 639 860 lignes de Rust (mesure du programme, §3.1). Retiré : 66 fichiers
entiers et 2 067 extraits dans 151 fichiers à double licence, soit
49 179 lignes. Après tri : 1 607 fichiers `.rs`, 590 681 lignes.

Le programme (§3.1) comptait « 2 070 extraits » : ce nombre est celui des lignes
`SPDX-License-Identifier: LicenseRef-SEL` hors en-tête de fichier. Trois d'entre elles sont dans
un fichier lui-même entièrement propriétaire (`store/src/backend/composite/sharded_blob.rs`),
supprimé en entier : il reste 2 067 extraits dans les fichiers gardés.

Crates sans aucune partie propriétaire : `calcard`, `crypto`, `dav-proto`, `http-proto`,
`imap-proto`, `jmap-tools`, `nlp`, `pop3`, `s3`, `sieve`, `smtp-proto`, `smtp-report`,
`telemetry`, `text-extract`, `types`. Hors du dossier `crates/` : aucune.

### 2.2. Fichiers supprimés (66)

* `crates/common/src/enterprise/` : `alerts.rs`, `config.rs`, `license.rs`, `logo.rs`, `mod.rs`
* `crates/common/src/enterprise/ai/` : `anthropic.rs`, `config.rs`, `error.rs`, `gemini.rs`, `limits.rs`, `mod.rs`, `ollama.rs`, `openai.rs`, `schema.rs`, `transport.rs`, `typesafe.rs`, `verdict.rs`
* `crates/common/src/telemetry/metrics/` : `store.rs`, `test_data.rs`
* `crates/common/src/telemetry/tracers/` : `store.rs`
* `crates/http/src/api/` : `telemetry.rs`
* `crates/jmap/src/registry/mapping/` : `archived_item.rs`, `telemetry.rs`
* `crates/scim-proto/src/` : `attributes.rs`, `etag.rs`, `filter.rs`, `json.rs`, `lib.rs`, `path.rs`
* `crates/scim-proto/src/message/` : `bulk.rs`, `error.rs`, `list.rs`, `mod.rs`, `patch.rs`, `search.rs`
* `crates/scim-proto/src/schema/` : `group.rs`, `mod.rs`, `spc.rs`, `user.rs`
* `crates/scim/src/` : `auth.rs`, `bulk.rs`, `context.rs`, `discovery.rs`, `error.rs`, `lib.rs`, `request.rs`
* `crates/scim/src/groups/` : `get.rs`, `mod.rs`, `patch.rs`, `set.rs`
* `crates/scim/src/query/` : `cursor.rs`, `mod.rs`
* `crates/scim/src/users/` : `get.rs`, `mod.rs`, `patch.rs`, `set.rs`
* `crates/smtp/src/queue/` : `tenant.rs`
* `crates/spam-filter/src/analysis/ai/` : `context.rs`, `facts.rs`, `gate.rs`, `mod.rs`, `verdict.rs`
* `crates/store/src/backend/composite/` : `mod.rs`, `read_replica.rs`, `sharded_blob.rs`, `sharded_lookup.rs`

Ce que couvrent ces fichiers : licence et marque de l'édition Entreprise, IA (modèles et
anti-spam), alertes et télémétrie en direct, SCIM, réplicas et répartition du stockage, quotas
par organisation de la file (`queue/tenant.rs`), restauration des éléments supprimés
(`archived_item.rs`).

### 2.3. Extraits retirés dans les crates qui alimentent `lyxal_mail`

* `crates/smtp/src/inbound/data.rs` : 1 extrait(s), 6 ligne(s)
* `crates/smtp/src/queue/encrypt.rs` : 1 extrait(s), 6 ligne(s)
* `crates/smtp/src/queue/mod.rs` : 2 extrait(s), 12 ligne(s)
* `crates/smtp/src/queue/spool.rs` : 6 extrait(s), 50 ligne(s)
* `crates/smtp/src/reporting/analysis.rs` : 9 extrait(s), 109 ligne(s)
* `crates/smtp/src/reporting/index.rs` : 6 extrait(s), 44 ligne(s)
* `crates/imap/src/op/acl.rs` : 1 extrait(s), 24 ligne(s)
* `crates/imap/src/op/append.rs` : 1 extrait(s), 6 ligne(s)
* `crates/imap/src/op/copy_move.rs` : 2 extrait(s), 16 ligne(s)
* `crates/managesieve/src/op/putscript.rs` : 1 extrait(s), 9 ligne(s)
* `crates/email/src/message/copy.rs` : 9 extrait(s), 65 ligne(s)
* `crates/email/src/message/delete.rs` : 2 extrait(s), 16 ligne(s)
* `crates/email/src/message/delivery.rs` : 1 extrait(s), 10 ligne(s)
* `crates/email/src/message/ingest.rs` : 4 extrait(s), 35 ligne(s)
* `crates/email/src/message/ingest_metadata.rs` : 2 extrait(s), 11 ligne(s)
* `crates/email/src/message/index/metadata.rs` : 2 extrait(s), 11 ligne(s)
* `crates/email/src/message/index/mod.rs` : 1 extrait(s), 5 ligne(s)
* `crates/email/src/message/ingest/group.rs` : 1 extrait(s), 6 ligne(s)
* `crates/spam-filter/src/analysis/mod.rs` : 1 extrait(s), 6 ligne(s)
* `crates/spam-filter/src/analysis/score.rs` : 2 extrait(s), 15 ligne(s)
* `crates/jmap/src/api/acl.rs` : 2 extrait(s), 32 ligne(s)
* `crates/jmap/src/api/mod.rs` : 1 extrait(s), 6 ligne(s)
* `crates/jmap/src/blob/download.rs` : 2 extrait(s), 31 ligne(s)
* `crates/jmap/src/email/copy.rs` : 2 extrait(s), 15 ligne(s)
* `crates/jmap/src/file/mod.rs` : 2 extrait(s), 12 ligne(s)
* `crates/jmap/src/principal/get.rs` : 2 extrait(s), 18 ligne(s)
* `crates/jmap/src/principal/query.rs` : 3 extrait(s), 18 ligne(s)
* `crates/jmap/src/registry/get.rs` : 12 extrait(s), 102 ligne(s)
* `crates/jmap/src/registry/mod.rs` : 1 extrait(s), 22 ligne(s)
* `crates/jmap/src/registry/query.rs` : 3 extrait(s), 49 ligne(s)
* `crates/jmap/src/registry/set.rs` : 17 extrait(s), 208 ligne(s)
* `crates/jmap/src/registry/mapping/action.rs` : 2 extrait(s), 30 ligne(s)
* `crates/jmap/src/registry/mapping/domain.rs` : 2 extrait(s), 21 ligne(s)
* `crates/jmap/src/registry/mapping/index_queue.rs` : 2 extrait(s), 12 ligne(s)
* `crates/jmap/src/registry/mapping/mod.rs` : 4 extrait(s), 27 ligne(s)
* `crates/jmap/src/registry/mapping/oauth_client.rs` : 1 extrait(s), 6 ligne(s)
* `crates/jmap/src/registry/mapping/principal.rs` : 4 extrait(s), 120 ligne(s)
* `crates/jmap/src/registry/mapping/queued_message.rs` : 9 extrait(s), 134 ligne(s)
* `crates/jmap/src/registry/mapping/report.rs` : 7 extrait(s), 63 ligne(s)
* `crates/jmap/src/registry/mapping/task.rs` : 3 extrait(s), 78 ligne(s)

La liste complète, fichier par fichier, est dans `.sources/reports/stalwart_sel.json` après un
passage de `fetch_sources.sh`.

### 2.4. Vérification

* Après tri : **0** ligne `SPDX-License-Identifier: LicenseRef-SEL` et **0** extrait
  propriétaire restants (`strip_sel.py --check`, code de sortie 0).
* Mentions de `LicenseRef-SEL` qui restent, admises et comptées par le script :
  1 609 mentions de la **double licence**
  (`AGPL-3.0-only OR LicenseRef-SEL` : en-têtes SPDX des fichiers gardés, champ `license` de
  `Cargo.toml`, `api/v1/openapi.yml`) — ces en-têtes ne sont pas modifiés ; `README.md` (notice
  de licence du projet, 1 mention) ; `resources/scripts/ossify.py` (script de tri de l'éditeur,
  qui cite le marqueur, 3 mentions). Toute autre mention fait échouer la vérification.
* **Contrôle croisé avec le script de l'éditeur.** `resources/scripts/ossify.py` (Stalwart,
  `AGPL-3.0-only`) a été lu, pas exécuté (aucun code des clones n'est lancé). Ses règles sont
  réécrites dans `strip_sel.py` (option `--compare-ossify`) : appliquées au commit figé, elles
  donnent **le même résultat fichier par fichier** (0 différence sur 1 805 fichiers examinés).
  Écarts de méthode : `ossify.py` ne lit que les `.rs` et ne regarde que le premier commentaire
  du fichier ; il vide la racine d'un crate entièrement propriétaire (`scim/src/lib.rs`,
  `scim-proto/src/lib.rs`) au lieu de la supprimer ; il ne signale pas un extrait non fermé.
  Aucun de ces cas ne change le résultat sur ce commit.
* Limite : le tri suit les marqueurs posés par l'éditeur. Du code propriétaire qui ne porterait
  aucun marqueur ne serait pas détecté. Après tri, il reste hors extrait 182 attributs qui
  citent la fonctionnalité Cargo `enterprise` : 172 `not(feature = "enterprise")` (code de la
  version libre) et 10 conditions positives, sous en-tête de double licence, dans
  `common` (5), `store` (2), `services` (1), `main` (1) et `common/telemetry` (1) — aucun
  dans les crates de protocole. Le plan de chaque lot qui porte un de ces fichiers les relève.
* Test du script : `python3 -I scripts/sources/tests/test_strip_sel.py` (arbre synthétique),
  lancé par `scripts/ci/ci_local.sh` et par la CI.

## 3. Éléments portés

Chaque lot ajoute ses lignes. Les éléments portés dans l'hôte `apps/lyxal-groupware` sont
inscrits dans son propre registre (`apps/lyxal-groupware/SOURCES.md`).

| Élément de Lyxal (fichier ou dossier) | Projet | Commit | Licence | Chemin d'origine | Nature (porté / modèle) | Lot |
| :--- | :--- | :--- | :--- | :--- | :--- | :- |
| `src/net/limit.rs` (`ConnectionLimiter`, `InFlight`) | Stalwart | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue | `crates/common/src/network/limiter.rs` (`ConcurrencyLimiter`, `InFlight`) | porté (plafond seul ; prise de place atomique ; limites par compte et débits non repris) | 3 |
| `src/net/memory.rs` (`MemoryBudget`, `MemoryReservation`, `ReservationScope`) | Stalwart | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue | `crates/common/src/network/memory.rs` | porté (plafond global porté par le budget ; somme réservée jamais au-delà du budget ; seuil souple non repris) | 3 |
| `src/net/ratelimit.rs` (`IpRateLimiter`, `WindowLimit`) et ses essais | Mox | `b32f0de` | MIT (avis : `LICENSES/MIT-Mox.txt`) | `ratelimit/ratelimit.go`, `ratelimit/ratelimit_test.go` | porté (transposé de Go ; réseaux suivis bornés, sans `panic!`, IPv4 transportée ramenée à l'IPv4, compteurs à zéro retirés) | 3 |
| `src/net/session.rs` (contrat des sessions) | Stalwart | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL` | `crates/common/src/network/mod.rs` (`SessionData`, `SessionStream`, `SessionResult::UpgradeTls`) | modèle | 3 |
| Valeurs des limites par réseau (30 / 90 / 270 ouvertes, 300 / 900 / 2 700 par minute) | Mox | `b32f0de` | MIT | `smtpserver/server.go` (`limiterConnections`, `limiterConnectionRate`) | modèle (valeurs par défaut de l'hôte) | 3 |
| `schema/03_mail_account.surql`, `schema/05_mail_mailbox.surql`, `schema/07_mail_message.surql`, `schema/08_mail_tombstone.surql`, `functions/mail_guard.surql` (un message dans un seul dossier, copie sur le même contenu, numéro de modification unique par compte, compteur d'UIDVALIDITY du compte, drapeaux système en booléens, mots-clés en minuscules triés, fiche laissée à la place d'un message déplacé ou effacé) | Mox | `b32f0de` | MIT | `store/account.go` (`Message`, `Mailbox`, `SyncState.LastModSeq`, `NextUIDValidity`) | modèle (réécrit en SurrealQL ; pierres tombales dans une table à part, conservation réglable, plancher des changements) | 4 |
| `functions/mail_access.surql` (`fn::mail_thread_assign`) | Mox | `b32f0de` | MIT | `store/threads.go` (rattachement par `In-Reply-To`, `References`, `Message-ID`, sujet de base) | modèle (réécrit en SurrealQL ; ancêtres cherchés du plus proche au plus lointain, avis de non-remise, aucune fusion de fils après coup) | 4 |
| Modèle des messages (état JMAP par compte, identifiant stable d'un message déplacé, fils immuables) | Stalwart | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL` | `crates/email/src/message/` (études du lot 0 ; copie triée absente de l'espace de travail du lot 4c : non relu) | modèle (étude seulement, aucun code) | 4 |

### 3.1. Lot 5b : DNS et authenticité (`src/dns/`, `src/auth/`)

Aucune copie de `mail-auth` n'était disponible hors ligne (ni `.sources/`, ni registre Cargo)
quand le lot 5b a été écrit : **SPF, la lecture des balises DKIM, DMARC, `iprev` et
`Authentication-Results` sont écrits depuis les RFC** (7208, 6376, 8301, 8463, 7489, 8601 ;
RFC 8617 lue seulement, ARC écrit au sous-lot 7d, §3.11), sans code de `mail-auth` ni de Mox. Le clone de
`mail-auth` fait ensuite pour l'oracle (S2) n'a servi qu'à en lire l'interface publique. La
liste des suffixes publics est embarquée par une crate (décision S4, lot 5c, voir §3.2) ;
l'algorithme de <https://publicsuffix.org/list/> est aussi réécrit depuis sa description pour une
liste fournie par l'appelant (`PublicSuffixList`), et les essais utilisent une liste de neuf
règles écrite pour Lyxal.

| Élément de Lyxal (fichier ou dossier) | Projet | Commit | Licence | Chemin d'origine | Nature (porté / modèle) | Lot |
| :--- | :--- | :--- | :--- | :--- | :--- | :- |
| `src/dns/static_resolver.rs` (`StaticResolver` : tables de réponses par type, pannes par type et nom) | Mox | `b32f0de` | MIT | `dns/mock.go` (`MockResolver`) | modèle (réécrit en Rust ; distinction « n'existe pas » / « aucun enregistrement », délais et compte des requêtes ajoutés) | 5 |
| `src/auth/spf/tests.rs` (développement des macros, annexe A de la RFC 7208, plusieurs domaines, scénarios et limites) | Mox | `b32f0de` | MIT (avis : `LICENSES/MIT-Mox.txt`, en-tête SPDX du fichier) | `spf/spf_test.go` (`TestExpand`, `TestVerify`, `TestVerifyMultipleDomain`, `TestVerifyScenarios`) | porté (cas d'essai transposés en Rust ; résultats seuls comparés ; cas propres à Lyxal ajoutés) | 5 |
| `src/auth/dmarc/tests.rs` (lecture, recherche, alignement, `sp`, `pct`, pannes, suffixe public) | Mox | `b32f0de` | MIT (avis : `LICENSES/MIT-Mox.txt`, en-tête SPDX du fichier) | `dmarc/dmarc_test.go` (`TestLookup`, `TestVerify`), `dmarc/parse_test.go` | porté (cas d'essai transposés ; matrice d'alignement, décisions S6 et domaines d'auteur ajoutés) | 5 |
| `src/auth/dkim/tests.rs` : liste des cas de la RFC 6376 §6.1 vérifiés | Mox | `b32f0de` | MIT | `dkim/dkim_test.go` (`TestVerify`) | modèle (liste des cas seulement ; messages signés par `lyxal_crypto`, aucun code repris) | 5 |
| `src/auth/iprev.rs` (essais) | Mox | `b32f0de` | MIT | `iprev/iprev_test.go` | modèle (cas inspirés, réécrits) | 5 |
| Corpus DKIM lu par `src/auth/dkim/tests.rs` et par l'oracle | `mail-auth` 0.16.0 | `c862df2` | `Apache-2.0 OR MIT` | `resources/dkim/001.txt` à `003.txt` | non copié ici : lu depuis `crates/lyxal_crypto/tests/fixtures/dkim/mail_auth/` (licences à côté) | 5 |
| `tools/dkim_oracle/` (oracle différentiel, hors du workspace) | — | — | `AGPL-3.0-only` (lie `lyxal_mail`) ; dépend de `mail-auth` (`Apache-2.0 OR MIT`) au commit `c862df2` | — | écrit pour Lyxal ; lit `resources/dkim/` d'un clone de `mail-auth` passé en argument (non copié) | 5 |

La suite d'essais SPF de la RFC 7208 (format YAML, présente dans `resources/spf/` de
`mail-auth`) n'est pas reprise : sa licence n'est pas vérifiée (plan du lot 5, §19).

### 3.2. Lot 5c : remise et liste des suffixes publics

Le SurrealQL de la réception (`schema/10_mail_delivery.surql`, `schema/11_mail_network_block.surql`,
`functions/mail_delivery.surql`, `functions/mail_block.surql`, l'événement
`mail.message.received`) et le service de remise (`src/delivery/mod.rs`, `MailIngest::receive`) sont
**écrits pour Lyxal** depuis le plan du lot 5 (§9, §10.3) : aucun code de Stalwart ni de Mox n'y
est repris (Mox sert de modèle pour une seule règle : préférer un doublon à une perte, RFC 5321
§6.1). Le cache des clés « fichiers » (`crates/lyxal_secrets/src/files.rs`, `MIT OR Apache-2.0`)
est écrit pour Lyxal, sans code AGPL.

| Élément de Lyxal | Source | Version | Licence | Nature |
| :--- | :--- | :--- | :--- | :--- |
| `src/auth/psl.rs` (`EmbeddedSuffixList`) | crate `psl` (<https://github.com/addr-rs/psl>), dépendance de `lyxal_mail` | `=2.1.263` (figée dans `Cargo.toml` ; somme de contrôle dans `Cargo.lock`) ; avec `psl-types` 2.0.11, déjà dans l'arbre par `addr` | licence déclarée de la crate : `MIT/Apache-2.0` (acceptée par `cargo deny check licenses`, sans exception) ; la crate embarque, compilée en code Rust, la « Public Suffix List » de Mozilla (<https://publicsuffix.org/list/>), dont le texte est sous **MPL-2.0** | dépendance (décision S4) : aucune ligne de la liste n'est copiée dans le dépôt ; la liste est celle du jour de publication de la version figée ; mise à jour par plan (décision P14) |

La licence déclarée par la crate `psl` ne mentionne pas la MPL-2.0 des données qu'elle embarque
(fichier `data/rules.txt` et code généré `src/list.rs` de la crate) : point signalé au CTO avec
le lot 5c ; le repli de la décision S4 (fichier de la liste copié sous MPL-2.0, exception nommée
dans `deny.toml`) reste possible sans changer `OrganizationalDomain`.

### 3.3. Lot 5d : session SMTP et chaîne de remise

La session SMTP entrante (`src/smtp/` : `session.rs`, `checks.rs`, `handler.rs`, `block.rs`,
`config.rs`, `metrics.rs`, `resolver.rs`), la chaîne de remise (`src/delivery/pipeline.rs`) et
leurs essais (`tests/it/smtp.rs`, `tests/it/smtp_load.rs`) sont **écrits pour Lyxal** depuis le
plan du lot 5 (§7, §11, §12) et les RFC (5321, 1870, 2034, 2920, 3030, 3207, 3463, 3848, 6152,
6531, 7489, 8601) : aucun code de Stalwart ni de Mox n'y est repris. Les comportements que le plan
tire de ces projets sont repris comme modèles seulement :

| Élément de Lyxal | Projet | Commit | Licence | Chemin d'origine (cité par le plan) | Nature | Lot |
| :--- | :--- | :--- | :--- | :--- | :--- | :- |
| `src/smtp/session.rs` : machine d'états, réponses par commande, `VRFY` réduit à `252`, en-tête `Received` | Stalwart | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL` | `crates/smtp/src/inbound/{session,ehlo,mail,rcpt,vrfy}.rs` | modèle (plan §7.1 à §7.4 ; aucun fichier relu ni copié dans ce lot) | 5 |
| `src/smtp/session.rs` : refus de toute fin de ligne isolée (`500 5.5.2`, « possible SMTP smuggling »), données avant `354` refusées, refus unique après les données | Mox | `b32f0de` | MIT | `smtpserver/server.go` | modèle (plan §7.4, décisions S7, S8) | 5 |
| `src/delivery/pipeline.rs` : remise directe en boîte après les contrôles, au lieu d'une file | Mox | `b32f0de` | MIT | `smtpserver/server.go` (`deliver`) | modèle (plan §3, §12) | 5 |
| `src/smtp/session.rs` : DMARC de plusieurs domaines d'auteur, le plus sévère l'emporte | Stalwart | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL` | `crates/smtp/src/inbound/data.rs` (`conflicting_author_domains`) | modèle (plan §6 ; logique dans `src/auth/dmarc.rs`, lot 5b) | 5 |
| `src/smtp/session/submission.rs`, `src/submission/` : dépôt authentifié (`AUTH` sous TLS, droit d'expéditeur sur l'enveloppe et les en-têtes, `Bcc` retiré, `Date` et `Message-ID` ajoutés, `Received` sans adresse IP) | Stalwart | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL` | `crates/smtp/src/inbound/{auth,mail}.rs` | modèle (plan du lot 6, §8 ; aucun fichier relu ni copié dans ce sous-lot) | 6 |
| idem : `AUTH` (`=`, `*`), refus de `MAIL` sans authentification, traitement du message soumis | Mox | `b32f0de` | MIT | `smtpserver/server.go` (`cmdAuth`, `submit`) | modèle (plan du lot 6, §8 ; RFC 4954, 6409, 8314) | 6 |

### 3.4. Lot 6d et 6f : envoi, avis reçus et transfert (`src/outbound/`, `src/dkim.rs`, `src/dsn/`, `src/smtp/session/returns.rs`)

Le worker d'envoi, la résolution des MX, le client SMTP, le pool de connexions, les limites, le
relais, la route locale, la préparation des envois, la signature et le provisionnement DKIM et
les avis produits sont **écrits pour Lyxal** (décision E1, écart X6) depuis le plan du lot 6
(§5 à §7, §9, §10) et les RFC (5321, 2920, 3207, 3461, 3463, 3464, 6376, 7435, 7505, 8463) ;
aucun code n'est copié. Modèles :

| Élément de Lyxal | Projet | Commit | Licence | Chemin d'origine (cité par le plan) | Nature |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `outbound/dispatcher.rs` : un enregistrement par destinataire, regroupé par envoi et destination pour une transaction ; reprise sous bail | Mox ; Stalwart | `b32f0de` ; `3adead9` | MIT ; `AGPL-3.0-only OR LicenseRef-SEL` | `queue/queue.go` (`Msg`) ; `crates/smtp/src/queue/{mod,lease}.rs` | modèle |
| `outbound/client.rs` : accueil, `EHLO` puis `HELO`, `STARTTLS` puis nouvel `EHLO`, `PIPELINING` de `MAIL`, `RCPT`, `DATA`, `RSET` sans destinataire accepté, repli en clair après une poignée de main ratée | Mox | `b32f0de` | MIT | `smtpclient/client.go` | modèle |
| `outbound/mx.rs` : 5 MX, 2 adresses par MX, IPv4 puis IPv6 | Stalwart | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL` | `crates/common/src/config/smtp/queue.rs` (`max_mx_hosts`, `max_multihomed`) | valeurs par défaut |
| `outbound/pool.rs` : connexions par destination, inactivité de 60 s, messages par connexion, débit par destination | KumoMTA | `81f191dff648` | Apache-2.0 | `docs/reference/kumo/make_egress_path/*` | modèle |
| `dkim.rs` : en-têtes signés et sur-signés | Mox | `b32f0de` | MIT | `mox-/config.go` | liste reprise, étendue (`List-*`, RFC 8058) |
| `dsn/mod.rs` : avis groupés par envoi, une fois par destinataire | Mox | `b32f0de` | MIT | `queue/dsn.go` | modèle |
| `dsn/bounce.rs`, `smtp/session/returns.rs` : avis reçu relié à son envoi par l'identifiant porté dans l'adresse d'enveloppe ; refus des avis à expéditeur vide vers une adresse ordinaire | Mox ; brouillon BATV (`draft-levine-smtp-batv`, idée seulement) | `b32f0de` | MIT | `queue/queue.go` (`FromID`) | modèle (sous-lot 6f ; jeton tiré au hasard et rangé en base, sans HMAC : décision E20) |

### 3.5. Échéancier de la file (mesure du sous-lot 6d)

`schema/14_mail_queue_due.surql` range une fiche par **seconde** programmée (au lieu d'une fiche
par destinataire, sous-lot 6c) : écrit pour Lyxal, sans modèle extérieur ; raison et mesures dans
le `README.md` (« Mesure de la réservation »).

### 3.6. Sous-lot 8c : session IMAP (`src/imap/`, `src/login.rs`)

| Fichier Lyxal | Nature | Source |
| :--- | :--- | :--- |
| `src/imap/session.rs`, `src/imap/session/{mailbox,write}.rs`, `src/imap/selected.rs`, `src/imap/mod.rs` | modèle | Stalwart `imap/src/core/{session,client,view,mailbox}.rs`, `op/{list,select,store,copy_move,expunge,append}.rs` (`3adead9`, lus pour leur organisation) ; Mox `imapserver/server.go` (une commande à la fois, revalidation de la vue, `DELETE` d'un parent refusé, `RECENT` à 0, `EXPUNGEISSUED`) |
| `src/imap/session/fetch.rs`, `src/imap/structure.rs` | écrit pour Lyxal sur la RFC 9051 §6.4.5 et la RFC 3516 | Stalwart `op/fetch/{section,structure}.rs` n'est **pas** porté (écart au plan §17.3) : ses types (`email::message::metadata`) n'ont pas d'équivalent ; la navigation dans les parties est écrite sur `lyxal_mail_proto::mime`, l'écriture d'`ENVELOPE` et de `BODYSTRUCTURE` est celle de `lyxal_mail_proto` (portée en 8a) |
| `src/login.rs` | écrit pour Lyxal (traits du dépôt du lot 6, renommés et communs) | — |
| `tests/it/imap.rs` | écrit pour Lyxal | dialogues inspirés des essais de Mox `imapserver/*_test.go`, sans cas transposé mot pour mot |
| `src/imap/session/{sync,idle}.rs` (sous-lot 8d) | écrit pour Lyxal sur les RFC 7162 et 2177 | fonctionnement repris de Stalwart `op/idle.rs` et de Mox `imapserver/server.go` (lus pour leur organisation : relecture à la fin des commandes, `MODSEQ` même en `.SILENT`, `VANISHED` des effacements) |
| `src/imap/idle.rs` (sous-lot 8d) | écrit pour Lyxal | modèle interne : `FeedHubWorker` de `lyxal-server` (requête `LIVE` unique, reprise, contrôle par `INFO FOR TABLE`) |
| `tests/it/imap_sync.rs` (sous-lot 8d) | écrit pour Lyxal | exemples de la RFC 7162 (§3.1, §3.2.5) adaptés |

### 3.7. Sous-lot 9e : session POP3 (`src/pop3/`)

| Fichier Lyxal | Nature | Source |
| :--- | :--- | :--- |
| `src/pop3/session.rs`, `src/pop3/mod.rs` | modèle | Stalwart `pop3/src/{client,session,mailbox,lib}.rs`, `op/{authenticate,list,fetch,delete,mod}.rs` (`3adead9`, copie limitée au dossier `crates/pop3`, sans aucune partie propriétaire : rapport §2.1, revérifié le 2 décembre 2026 ; lus pour leur organisation : photographie de la boîte à l'authentification, marques de `DELE` en mémoire, effacement à `QUIT`, aucun verrou de la boîte) ; session IMAP du lot 8 (machine d'états, délais, budget mémoire, authentification commune). Écarts : `RETR` et `TOP` lus en flux du contenu chiffré (Stalwart lisait le message entier en mémoire) ; message marqué par `DELE` refusé à `RETR`, `LIST`, `UIDL` et exclu de `STAT` (RFC 1939 §5 ; Stalwart les servait) ; `UTF8` dans l'état d'autorisation seulement (RFC 6856 §2) ; `USER` jamais recopié dans la réponse |
| `src/pop3/{config,errors,metrics}.rs` | écrit pour Lyxal | sur le modèle de `src/imap/{config,errors,metrics}.rs` |
| `tests/it/pop3.rs` | écrit pour Lyxal | dialogues sur les exemples de la RFC 1939 (§7 à §9) et de la RFC 2449 |

### 3.8. Sous-lot 9f : lecture des clés, conformité et mesures

| Fichier Lyxal | Nature | Source |
| :--- | :--- | :--- |
| `functions/mail_message.surql` (`fn::mail_message_keys`, `fn::mail_message_key_rows`), `src/imap/session/sort.rs` (lectures par plages de 5 000 et seuil de densité, `i;ascii-casemap` en majuscules) | écrit pour Lyxal | décision du CTO après le sous-lot 9d (requête propre plus légère) ; RFC 4790 §9.2 |
| `tests/it/keys_load.rs` (mesures de bout en bout de `SORT`, `THREAD`, `STAT`, `RETR`) | écrit pour Lyxal | sur le modèle de `tests/it/imap_load.rs` (lot 8) |
| `apps/lyxal-groupware/tests/it/pop3test.rs`, `scripts/conformance/pop3.sh`, `scripts/conformance/pop3_poplib.py`, mode `stress-sort` de `scripts/conformance/imaptest.sh` | écrit pour Lyxal | clients extérieurs `poplib` et `fetchmail`, `imaptest` (`lyxal_mail_proto/SOURCES.md` §7) |

### 3.9. Sous-lot 10d : session ManageSieve (`src/managesieve/`)

| Fichier Lyxal | Nature | Source |
| :--- | :--- | :--- |
| `src/managesieve/session.rs`, `src/managesieve/mod.rs` | modèle | Stalwart `managesieve/src/core/{client,session}.rs`, `op/{authenticate,checkscript,deletescript,getscript,havespace,listscripts,logout,noop,putscript,renamescript,setactive}.rs` (`3adead9`, copie triée : l'extrait propriétaire de `op/putscript.rs`, §2.3, jamais lu ; lus pour leur organisation : capacités à l'accueil et après `STARTTLS`, défi SASL vide, `SETACTIVE ""` qui désactive, `RENAMESCRIPT` vers un nom pris refusé, `NOOP` avec étiquette, `UNAUTHENTICATE`) ; session POP3 du sous-lot 9e (boucle, délais, budget mémoire, authentification commune). Écarts : opérations par les fonctions `fn::mail_sieve_*` au nom de l'utilisateur (Stalwart écrivait dans son magasin) ; script compilé hors de la boucle asynchrone avant toute écriture ; littéraux réservés sur le budget mémoire avant lecture et bornés par `sieve_max_script_bytes` de l'organisation ; `OK (WARNINGS)` quand l'organisation refuse les redirections hors de l'installation ; nom mis en forme NFC |
| `src/managesieve/{config,errors,metrics}.rs` | écrit pour Lyxal | sur le modèle de `src/pop3/{config,errors,metrics}.rs` ; traduction des codes `MAIL_SIEVE_*` du thème `error/filtres/` en codes de réponse de la RFC 5804 |
| `tests/it/managesieve.rs` | écrit pour Lyxal | dialogues sur les exemples de la RFC 5804 (§2.1 à §2.14) |

### 3.10. Sous-lot 10e : conformité, mesures

| Fichier Lyxal | Nature | Source |
| :--- | :--- | :--- |
| `functions/mail_sieve.surql` (`fn::mail_sieve_script_activate` par nom), `functions/mail_delivery.surql` (script du compte expéditeur rendu pour une adresse de retour), `src/dsn/bounce.rs` | écrit pour Lyxal | décisions du CTO au 10d (`SETACTIVE`) et au 10c (avis reçus en `rp=`, Q12) |
| `apps/lyxal-groupware/tests/it/managesieve.rs` (`managesievetest_server`), `scripts/conformance/managesieve.sh`, `scripts/conformance/managesieve_sievelib.py` | écrit pour Lyxal | clients extérieurs `sievelib` et `sieve-connect` (`lyxal_mail_proto/SOURCES.md` §7), sur le modèle de `scripts/conformance/pop3.sh` |

### 3.11. Sous-lot 7d : ARC (`src/auth/arc/`)

| Fichier Lyxal | Nature | Source |
| :--- | :--- | :--- |
| `src/auth/arc/{mod,verify,seal}.rs`, `src/smtp/arc_trust.rs`, scellement de `src/outbound/prepare.rs` | écrit pour Lyxal | RFC 8617 (§4, §5.1, §5.2), d'après le résumé du plan du lot 7 §8 ; cryptographie par `lyxal_crypto` seulement ; ni code ni cryptographie de `mail-auth` (son module `arc` n'a pas été lu) |
| `src/auth/arc/tests.rs` | écrit pour Lyxal | chaînes publiées `resources/arc/001.txt` et `002.txt` de `mail-auth` 0.16.0 (`c862df2`, `Apache-2.0 OR MIT`), non copiées ici : lues depuis `crates/lyxal_crypto/tests/fixtures/arc/mail_auth/` (licences à côté, empreintes dans `crates/lyxal_crypto/SOURCES.md`) |
| `tests/it/arc.rs` | écrit pour Lyxal | sur le modèle de `tests/it/emitted.rs` (7c) |

### 3.12. Lot 7 : conformité et mesures

| Fichier Lyxal | Nature | Source |
| :--- | :--- | :--- |
| `tests/it/mox.rs` | modèle (cas d'essai transposés, valeurs reprises, code écrit pour Lyxal) | Mox `b32f0de` (MIT, avis `LICENSES/MIT-Mox.txt`) : `mtasts/mtasts_test.go` (`TestFetch` : statuts et corps du serveur de politique), `dane/dane_test.go` (`TestDial`, partie DNS) |
| `tests/fixtures/arc_test_suite/validation.json` | copié (données d'essai converties de YAML en JSON, sans autre changement) | suite de validation ARC de ValiMail, <https://github.com/ValiMail/arc_test_suite>, commit `f137dcb9d6d5baeef1310024ce9ccca94a9a92c8`, `tests/arc-draft-validation-tests.yml`, licence MIT (« Copyright <2017> ValiMail Inc. », avis copié dans `tests/fixtures/arc_test_suite/LICENSE.txt`) ; source non inscrite dans `fetch_sources.sh` (lue une fois pour la conversion) |
| `tests/fixtures/arc_test_suite/convert.py`, `tests/it/arc_suite.rs` | écrit pour Lyxal | format de la suite (`README.md` de ValiMail) |
| `tests/it/measures_reports.rs` | écrit pour Lyxal | objectifs du plan du lot 7 §15.4, sur le modèle de `tests/it/measures.rs` |
| `src/auth/dkim/tags.rs` (sceau refusé dans le `h=` d'une ARC-Message-Signature) | écrit pour Lyxal | RFC 8617 §4.1.2, écart relevé par la suite de ValiMail |

`mail-auth` n'est pas pris comme oracle d'ARC dans les essais : `check_crypto_dependencies.py`
l'interdit en dépendance de tout paquet du workspace, essais compris (§1) ; l'oracle hors du
workspace `tools/dkim_oracle/` n'est pas étendu à ARC (`ROADMAP.md`).

### 3.13. Lot 11 : réputation anti-spam (sous-lot 11e)

| Fichier Lyxal | Nature | Source |
| :--- | :--- | :--- |
| `src/spam/reputation.rs` | modèle (ordre des historiques, seuils et conclusions ; code écrit pour Lyxal sur des compteurs) | Mox `b32f0de` (MIT, avis `LICENSES/MIT-Mox.txt`) : `smtpserver/reputation.go` (`reputation`) ; `smtpserver/analyze.go` lu pour la place du signal. Écarts : décision J56 du plan |
| `src/spam/reputation/tests.rs` | porté (cas d'essai transposés, en-tête SPDX du fichier) | Mox `b32f0de` (MIT) : `smtpserver/reputation_test.go` (`TestReputation`) |
| listes d'expéditeurs, adresses pièges, journal des fichiers de modèle, `tests/it/antispam.rs`, `tests/it/spam_learning.rs` | écrit pour Lyxal | plan du lot 11, §4.7 à §4.9 |

Aucun code de Stalwart n'est repris au 11e (Stalwart 1.1.1 n'a pas de module de réputation).

### 3.14. Lot 11 : quarantaine et conformité (sous-lot 11f)

Quarantaine (`functions/mail_quarantine.surql`, `src/models/quarantine.rs`,
`tests/it/quarantine.rs`) : écrite pour Lyxal, aucune source reprise. Corpus public de SpamAssassin
(`https://spamassassin.apache.org/old/publiccorpus`) : lu sur place, **jamais versé** ; son
`readme.html` laisse les droits aux auteurs des messages et demande de ne pas les renvoyer dans un
système de courrier réel ni d'interroger des listes DNS avec eux. Archives et empreintes SHA-256
figées dans `scripts/sources/fetch_sources.sh`.

Chaque fichier porté garde son en-tête `SPDX-FileCopyrightText` d'origine, déclare sa licence
retenue (`AGPL-3.0-only` pour Stalwart, `MIT` pour Mox) et décrit ses modifications pour Lyxal
OS. Textes des licences : `LICENSES/AGPL-3.0-only.txt` (copie de `LICENSES/AGPL-3.0-only.txt` de
Stalwart au commit figé), `LICENSES/MIT-Mox.txt` (copie de `LICENSE.MIT` de Mox).

« Porté » : code repris et adapté. « Modèle » : fonctionnement repris, code réécrit. Les
mentions de droit d'auteur et de licence des fichiers portés sont conservées dans les fichiers.
