# `lyxal_mail_proto` — provenance des sources

Registre de provenance exigé par les décisions F4 et P2 du programme courrier, agendas et
contacts. **Règle : tout élément porté d'un projet extérieur est inscrit ici** — fichier ou
dossier de Lyxal, projet d'origine, commit, licence, chemin d'origine — dans le même changement
que le code. Un élément absent de ce registre ne doit pas exister dans le crate.

## 1. Sources figées (décision C2)

Les sources ne sont pas versées dans le dépôt. `scripts/sources/fetch_sources.sh` les clone dans
`.sources/` (ignoré par Git) et vérifie le commit. Changer de commit est un changement comme un
autre : plan, registre mis à jour, validation du CTO (décision P14).

| Source | Adresse | Commit figé | Licence | Usage pour ce crate |
| :--- | :--- | :--- | :--- | :--- |
| Stalwart 1.1.1 | <https://github.com/stalwartlabs/stalwart> | `3adead91f3c87e7415b58c9ed8e6ec05a5dda521` | `AGPL-3.0-only OR LicenseRef-SEL` (option AGPL retenue) | Source principale : `crates/smtp-proto`, `imap-proto`, `text-extract`, `pop3`, `sieve`, `managesieve`, `smtp-report` |
| Mox | <https://github.com/mjl-/mox> | `b32f0def9763b2644ad7bd1e8b3894786e80858b` | MIT | Complément : comportements, cas de test |
| `mail-parser` | <https://crates.io/crates/mail-parser> | version 1.0.1 (dépendance ; commit du paquet `a56d5f1dc0050a9de123df926081e436334ba9e5`) ; corpus d'essai copié de la version 0.11.9 (commit `918cc0c891f5e2a0009ccab4e935e91f68c673be`) | Apache-2.0 OR MIT | Lecture des messages (lot 4) ; corpus d'essai (§3) |
| Pigeonhole (Dovecot) | <https://github.com/dovecot/pigeonhole> | `1a57373a68439e323dcadc142d358515fe833e9e` (13 nov. 2026) | LGPL-2.1 | Suite de conformité de Sieve : 148 fichiers `.svtest` lus dans `.sources/pigeonhole` par le banc d'essai (§10), **jamais copiés** dans le dépôt (sous-lot 10a, question Q11) |
| `stalwartlabs/spam-filter` v3.0.8 | <https://github.com/stalwartlabs/spam-filter> | `3a8ce00dcd988c281a6f4fb46204a351f5887105` | `MIT OR Apache-2.0` (« Copyright (C) 2024, Stalwart Labs » ; avis : `LICENSES/MIT-spam-filter.txt`) | Règles et listes de l'anti-spam embarquées (sous-lot 11a, décision J2, §16) |
| Stalwart 0.15.5 | <https://github.com/stalwartlabs/stalwart> | `9aecfc1dfd53a87c8918a6a98123c50af2001998` | `AGPL-3.0-only OR LicenseRef-SEL` (option AGPL retenue) | Corpus d'essai de l'anti-spam : 18 fichiers `.test` de `tests/resources/smtp/antispam/` (sous-lot 11a, §16) |
| `disposable-email-domains` | <https://github.com/disposable/disposable-email-domains> (branche `gh-pages`) | `2a4b519dc349edfd3ccabded34c683ac06b84332` | MIT (« Copyright (c) 2017 Andrei Simionescu, Stefan Meinecke greenSec GmbH » ; avis : `LICENSES/MIT-disposable-email-domains.txt`) | Liste des domaines jetables (`domains_mx.txt`, 64 322 lignes) embarquée (sous-lot 11a, décision J2) |

## 2. Code propriétaire de Stalwart : jamais utilisé (décisions F5 et C3)

Seule la copie de travail triée par `scripts/sources/strip_sel.py` sert de source. Résultat du
tri pour les crates de Stalwart qui alimentent ce crate (commit figé ; rapport complet dans
[`crates/lyxal_mail/SOURCES.md`](../lyxal_mail/SOURCES.md)) :

| Crate Stalwart | Fichiers `.rs` après tri | Lignes après tri | Fichiers sous `LicenseRef-SEL` seule (supprimés) | Extraits sous `LicenseRef-SEL` (retirés) |
| :--- | -: | -: | -: | -: |
| `smtp-proto` | 9 | 4 393 | 0 | 0 |
| `imap-proto` | 51 | 8 771 | 0 | 0 |
| `text-extract` | 117 (et 4 tables `.bin`) | 22 762 | 0 | 0 |
| `sieve` | 100 | 24 113 | 0 | 0 |
| `managesieve` | 17 | 1 999 | 0 | 1 (`src/op/putscript.rs`, 9 lignes : quota de l'organisation, jamais utilisé) |
| `smtp-report` | 14 | 3 891 | 0 | 0 |
| `jmap-proto` | 60 | 18 023 | 0 | 1 (`src/error/request.rs`, 12 lignes) |
| `spam-filter` | 31 | 10 122 | 5 (`src/analysis/ai/*` : avis par un modèle de langage) | 3 (`src/analysis/mod.rs` et `src/analysis/score.rs`, 21 lignes : passage par l'IA) |

`mail-parser` 1.0.1 exige Rust 1.98 : le workspace y est passé au lot 4 (décision du CTO du
21 novembre 2026). Arbre ajouté : `mail-parser` 1.0.1, `encodify` 1.0.2, `hashify` 0.3.2
(`Apache-2.0 OR MIT`), `memchr`, `simdutf8` et `encoding_rs` (déjà présents) ; contrôlé par
`cargo deny check licenses`.

Lot 5 (`smtp`) : `memchr` 2 (`Unlicense OR MIT`, déjà dans l'arbre par `mail-parser`) devient
une dépendance directe ; aucune autre dépendance.

Lot 6 (`smtp::client`, `AUTH`, `dsn`) : `base64` 0.22 (`MIT OR Apache-2.0`) et `zeroize` 1
(`Apache-2.0 OR MIT`), déjà dans l'arbre par `lyxal_mail` et `lyxal_crypto`, deviennent des
dépendances directes ; aucune autre dépendance, aucun paquet ajouté à l'arbre. `mail-auth` n'est
jamais utilisé.

Lot 9b (`text`) : `whatlang` 0.18 (MIT, **paquet nouveau** prévu par le plan du lot 9, §8.5) ;
`unicode-segmentation`, `unicode-normalization` et `rust-stemmers` (MIT OR Apache-2.0, MIT ;
déjà dans l'arbre) deviennent des dépendances directes. `Cargo.lock` : `whatlang` et ses deux
dépendances `hashbrown` 0.15 et `foldhash` 0.1 (MIT OR Apache-2.0, Zlib), seules entrées
nouvelles.

Sous-lot 9c (`extract`) : `miniz_oxide` 0.9 (`MIT OR Zlib OR Apache-2.0`, déjà dans l'arbre et
employé par `lyxal_connect`), `hashify` 0.3 (`Apache-2.0 OR MIT`, déjà dans l'arbre par
`mail-parser`) et `encoding_rs` 0.8 (`(Apache-2.0 OR MIT) AND BSD-3-Clause`, déjà dans l'arbre
par `mail-parser`) deviennent des dépendances directes ; **aucun paquet ajouté à l'arbre**.
Dépendances de Stalwart `text-extract` non reprises : `flate2` et `zlib-rs` (remplacés par
`miniz_oxide`, module `extract::inflate`), `aws-lc-rs` et `md5` (déchiffrement PDF non porté,
§8). Développement : aucune dépendance nouvelle (`zip` de Stalwart remplacé par un écrivain ZIP
des essais, `tests/extract_support`).

Lot 8 (`imap`, `sasl`) : `encodify` 1.0.2 (`Apache-2.0 OR MIT`, déjà dans l'arbre par
`mail-parser`) devient une dépendance directe (UTF-7 modifié des noms de dossiers) ; aucun
paquet ajouté à l'arbre (`Cargo.lock` : une ligne de dépendance, aucune entrée nouvelle).
`hashify` et `bytes`, cités par le plan (§17.4), ne sont finalement pas employés : les tables de
mots-clés sont de simples comparaisons sans égard à la casse, les tampons des `Vec<u8>`.

Sous-lot 11a (`spam`) : **paquets nouveaux** `decancer` 4.0.0 (MIT ; noms guéris des
homographes), `unicode-security` 0.1.3 (`MIT OR Apache-2.0` ; scripts mêlés et confusables) et
sa dépendance `unicode-script` 0.5.9 (`MIT OR Apache-2.0`), comme les emploie Stalwart ;
`psl` 2.1 (`MIT OR Apache-2.0`, liste publique des suffixes), `idna` 1 (`MIT OR Apache-2.0`),
`http` 1 (`MIT OR Apache-2.0`, lecture des adresses), `infer` 0.22 (MIT, type réel des pièces)
et `toml` (`MIT OR Apache-2.0`), déjà dans l'arbre, deviennent des dépendances directes ;
`ahash` et `bumpalo` l'étaient déjà (sous-lot 10a), `bumpalo` est ajouté aux cibles de fuzzing.
`Cargo.lock` : `decancer`, `unicode-security` et `unicode-script`, seules entrées nouvelles.
Contrôlé par `cargo deny check licenses`. Dépendances de Stalwart `spam-filter` non reprises : `mail-auth`
(types remplacés par ceux de `spam::input`), `hyper` et `reqwest` (redirections non suivies,
décision J3), `sha1`, `sha2`, `md5` (fonction `hash` non reprise, décision J25), `nlp` (parties reprises :
§16, classifieur), `store`, `trc`. Le classifieur (sous-lot 11d) emploie `unicode-properties`
(`MIT OR Apache-2.0`, déjà dans l'arbre).

**Tri revérifié au sous-lot 11a** (21 décembre 2026) : `strip_sel.py --check` sur la copie triée
(`.sources/stalwart`) rend 0 partie propriétaire restante ; les 5 fichiers `LicenseRef-SEL` de
`spam-filter` (`src/analysis/ai/`) sont absents de la copie et les 3 extraits retirés de
`src/analysis/mod.rs` et `src/analysis/score.rs` n'y figurent plus ; seule cette copie a été lue.
Fichiers de `common` lus pour le portage (`src/expr/`, `src/scripts/functions/unicode.rs`,
`src/scripts/mod.rs`, `src/config/mailstore/spamfilter.rs`) et de `utils` (`src/text`) : copie
triée seulement ; aucun extrait propriétaire n'y a été porté.

**Tri revérifié au sous-lot 8a** (30 novembre 2026, plan §4.1) : `strip_sel.py --check` sur la
copie triée de Stalwart (`.sources/stalwart`) rend 0 partie propriétaire restante ; les
51 fichiers `.rs` de `crates/imap-proto` portent tous la première ligne SPDX
`AGPL-3.0-only OR LicenseRef-SEL` ; aucun bloc `SPDX-Snippet` ; `imap-proto` figure parmi les
crates sans aucune partie propriétaire du rapport `.sources/reports/stalwart_sel.md`. Aucun
extrait `LicenseRef-SEL` n'a été lu ni porté ; `crates/imap` (extraits retirés de
`op/{acl,append,copy_move}.rs`) n'a pas été ouvert dans ce sous-lot.

## 3. Éléments repris

La lecture MIME (lot 4) est écrite pour Lyxal OS autour de la dépendance `mail-parser`. La
syntaxe SMTP (lots 5 et 6) et les avis de non-remise (lot 6) sont écrits pour Lyxal OS sur le
**modèle** de Stalwart `smtp-proto` et de Mox : aucune ligne de code n'est recopiée (voir §4 et
§5), pas plus que dans la syntaxe JMAP (§17). La syntaxe IMAP (lot 8) est au contraire **portée** de Stalwart `imap-proto` (décision I1,
voir §6), comme la syntaxe POP3 (sous-lot 9e) de Stalwart `pop3` (voir §9) et l'interprète Sieve
(sous-lot 10a) de Stalwart `sieve` (voir §10). Chaque lot ajoute
ses lignes. Les corrections du sous-lot 9f (clés de tri tirées de la première entrée d'un champ,
enveloppes `[fwd: …]` imbriquées, commentaire seul dans un groupe, route source dans le champ
`adl` d'`ENVELOPE`) sont écrites pour Lyxal sur les RFC 5256, 5322 et 9051, d'après les écarts
relevés par `imaptest` (§7) : aucun code repris.

| Élément de Lyxal (fichier ou dossier) | Projet | Commit | Licence | Chemin d'origine | Nature (porté / modèle / copié) | Lot |
| :--- | :--- | :--- | :--- | :--- | :--- | :- |
| `tests/corpus/mail-parser/rfc/*.eml` (10 messages) | `mail-parser` | 0.11.9 (`918cc0c`) | `Apache-2.0 OR MIT`, option MIT retenue (avis : `LICENSES/MIT-mail-parser.txt`) | `resources/eml/rfc/*.eml` | copié (données d'essai, sans modification) | 4 |
| `tests/corpus/mail-parser/malformed/*.eml` (23 messages) | `mail-parser` | 0.11.9 (`918cc0c`) | idem | `resources/eml/malformed/*.eml` | copié (données d'essai, sans modification) | 4 |
| `src/smtp/command.rs` (jeu de commandes, paramètres `SIZE`, `BODY`, `SMTPUTF8`, DSN), `src/smtp/receiver.rs` (récepteur de lignes) | Stalwart `smtp-proto` | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue | `crates/smtp-proto/src/request/{parser,receiver,mod}.rs`, `src/lib.rs` | modèle | 5 |
| `src/smtp/data.rs` (`DATA`, `BDAT`) | Stalwart `smtp-proto` ; Mox | `3adead9` ; `b32f0de` | idem ; MIT | `crates/smtp-proto/src/request/receiver.rs` ; `smtp/data.go` (`DataReader`, refus des fins isolées) | modèle | 5 |
| `src/smtp/response.rs` (réponses, réponse à `EHLO`) | Stalwart `smtp-proto` ; Mox | `3adead9` ; `b32f0de` | idem ; MIT | `crates/smtp-proto/src/response/generate.rs` ; `smtpserver/server.go` (`cmdHello`) | modèle | 5 |
| `src/smtp/address.rs` (chemins, boîtes, domaines, adresses littérales, route source) | Mox | `b32f0de` | MIT | `smtpserver/parse.go` (`xpath`, `xbarePath`, `xlocalpart`, `xipdomain`) | modèle | 5 |
| `src/smtp/error.rs` (codes de réponse et codes étendus) | Mox | `b32f0de` | MIT | `smtp/codes.go`, `smtpserver/server.go` | modèle | 5 |
| `tests/smtp_data.rs` (`mox_data_reader_cases`) | Mox | `b32f0de` | MIT | `smtp/data_test.go` (`TestDataReader`) | porté (cas d'essai transposés ; un cas inversé par la décision S7) | 5 |
| `tests/corpus/smtp/rfc*.txt` (11 dialogues) | RFC 5321 (annexe D, §3.3, §4.1), 2920 (§3.2), 3030 (§4.1, §4.2), 1870 (§8), 3207 (§5), 3461, 6531 | — | IETF Trust (Legal Provisions, extraits courts cités) | exemples des RFC | copié (dialogues transcrits, mis au format du corpus) ; `rfc5321-paths` et `rfc3461-dsn` assemblés à partir des adresses et paramètres des normes, `rfc6531`, fin de `rfc3030` et adresses non ASCII écrits pour Lyxal | 5 |
| `src/smtp/client/reply.rs` (`ReplyReader`) | Stalwart `smtp-proto` ; Mox | `3adead9` ; `b32f0de` | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue ; MIT | `crates/smtp-proto/src/response/parser.rs` ; `smtpclient/client.go` (`read1`, `readecode`, `parseEcode`) | modèle | 6 |
| `src/smtp/client/extensions.rs` (`ServerExtensions`) | Stalwart `smtp-proto` ; Mox | `3adead9` ; `b32f0de` | idem ; MIT | `crates/smtp-proto/src/response/parser.rs` (`EhloResponse::parse`) ; `smtpclient/client.go` (`hello`) | modèle | 6 |
| `src/smtp/client/command.rs` (`ClientCommand`) | Stalwart `smtp-proto` ; Mox | `3adead9` ; `b32f0de` | idem ; MIT | `crates/smtp-proto/src/request/mod.rs` ; `smtpclient/client.go` (`DeliverMultiple`) | modèle | 6 |
| `src/smtp/client/stuffer.rs` (`DotStuffer`) | Mox | `b32f0de` | MIT | `smtp/data.go` (`DataWrite`) | modèle (CRLF final ajouté au lieu d'être exigé) | 6 |
| `src/smtp/auth.rs` (`AuthExchange`), commande `AUTH` de `src/smtp/command.rs` | Stalwart `smtp-proto` et `smtp` ; Mox | `3adead9` ; `b32f0de` | idem ; MIT | `crates/smtp-proto/src/request/parser.rs` (`AUTH`) et `crates/smtp/src/inbound/auth.rs` (`handle_sasl_response` : défis `334` de `PLAIN` et `LOGIN` ; fichier `AGPL-3.0-only OR LicenseRef-SEL` de la copie triée) ; `smtpserver/server.go` (`cmdAuth`) | modèle | 6 |
| `src/smtp/xtext.rs` (xtext, `utf-8-addr-xtext`) | Mox | `b32f0de` | MIT | `dsn/parse.go` (`parseAddress`, séquences `\x{...}`) | modèle | 6 |
| `src/dsn/` (`DsnBuilder`, `parse_dsn`) | Mox | `b32f0de` | MIT | `dsn/dsn.go` (`Compose`), `dsn/parse.go` (`Parse`, `Decode`, `parseRecipientHeader`, `removeComments`) | modèle | 6 |
| `tests/smtp_client.rs` (`mox_error_cases`, `ehlo_extensions_mox`) | Mox | `b32f0de` | MIT | `smtpclient/client_test.go` (`TestErrors`, `TestClient`) | porté (réponses des dialogues transposées en lectures) | 6 |
| `tests/dsn.rs` (`mox_ascii_dsn`, `mox_utf8_dsn`) | Mox | `b32f0de` | MIT | `dsn/dsn_test.go` (`TestDSN`) | porté (messages et vérifications des parties transposés) | 6 |
| `src/sasl.rs` (éléments SASL, `PLAIN`) | Stalwart `smtp-proto` et `smtp` ; Mox | `3adead9` ; `b32f0de` | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue ; MIT | comme `src/smtp/auth.rs` (lot 6), dont il est sorti ; `imapserver/server.go` (`cmdAuthenticate`) | modèle (déplacement du code du lot 6, sans ligne nouvelle de Stalwart ni de Mox) | 8 |
| `src/imap/mod.rs` (`Command`, `ResponseCode`, `StatusResponse`) | Stalwart `imap-proto` | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue | `crates/imap-proto/src/lib.rs` | porté | 8 |
| `src/imap/receiver.rs` (`Receiver`, `Token`, `Request`) | Stalwart `imap-proto` | `3adead9` | idem | `crates/imap-proto/src/receiver.rs` | porté (§6) | 8 |
| `src/imap/flag.rs` (`Flag`, `Keyword`) | Stalwart `imap-proto` | `3adead9` | idem | `crates/imap-proto/src/protocol/mod.rs` (`Flag`), `src/parser/mod.rs` (`Flag::parse_imap`) | porté (`types::keyword::Keyword` remplacé) | 8 |
| `src/imap/sequence.rs` (`Sequence`, `parse_sequence_set`) | Stalwart `imap-proto` | `3adead9` | idem | `crates/imap-proto/src/protocol/mod.rs` (`Sequence`), `src/parser/mod.rs` (`parse_sequence_set`, chemin rapide), `src/protocol/expunge.rs` (`VanishedFilter`, devenu `Sequence::resolve`) | porté | 8 |
| `src/imap/date.rs` | Stalwart `imap-proto` | `3adead9` | idem | `crates/imap-proto/src/parser/mod.rs` (`parse_datetime`, `parse_date`), `src/protocol/mod.rs` (`quoted_timestamp`) | porté (`jiff` remplacé par `time`) | 8 |
| `src/imap/utf7.rs` | Stalwart `imap-proto` | `3adead9` | idem | `crates/imap-proto/src/receiver.rs` (`unwrap_mailbox_name_strict`), `src/protocol/mod.rs` (`quoted_mailbox_name`) | porté | 8 |
| `src/imap/parser/` (`append`, `authenticate`, `copy_move`, `create`, `enable`, `fetch`, `id`, `list`, `login`, `mailbox`, `quota`, `rename`, `search`, `select`, `status`, `store`, `mod`) | Stalwart `imap-proto` | `3adead9` | idem | `crates/imap-proto/src/parser/{append,authenticate,copy_move,create,enable,fetch,id,list,lsub,login,delete,subscribe,quota,rename,search,select,status,store,mod}.rs` ; `acl`, `metadata`, `sort`, `thread`, `uidbatches` non portés (décision I3) | porté (§6) | 8 |
| `src/imap/response/` (`append`, `authenticate`, `capability`, `copy_move`, `create`, `delete`, `enable`, `expunge`, `fetch`, `id`, `list`, `login`, `namespace`, `quota`, `rename`, `search`, `select`, `status`, `store`, `subscribe`, `mod`) | Stalwart `imap-proto` | `3adead9` | idem | `crates/imap-proto/src/protocol/*.rs` (mêmes noms) ; `acl`, `metadata`, `thread`, `uidbatches` non portés | porté (§6) | 8 |
| `src/imap/response/envelope.rs` (`ENVELOPE`, `BODYSTRUCTURE`) | — | — | — | grammaire de la RFC 9051 (§7.5.2, §9) | écrit pour Lyxal depuis les types de `mime` ; choix du réencodage RFC 2047 repris de `imap-proto` (`quoted_or_literal_encoded_string`) | 8 |
| `src/imap/error.rs`, `src/imap/limits.rs` | — | — | — | remplacent `trc` (journal de Stalwart, jamais lu) et les constantes de `receiver.rs` | écrit pour Lyxal | 8 |
| `tests/imap_commands.rs` (listes `bad` et cas acceptés), `tests/imap_responses.rs` (`mox_utf7_cases`) | Mox | `b32f0de` | MIT | `imapserver/{fetch,store,status,list,condstore,server,delete,rename,subscribe,unsubscribe,expunge,unselect,quota,authenticate,copy,move,lsub}_test.go` (commandes de `transactf` dont l'issue tient à la syntaxe), `imapserver/utf7_test.go` (`TestUTF7`) | porté (cas transposés en lectures de commandes ; issues tenant à l'état de la session écartées) | 8 |
| `tests/imap_commands.rs`, `tests/imap_responses.rs` (exemples) | RFC 9051 (§6.3, §6.4, §7, §8), 7162 (§3.1.5, §3.2.5), 4315, 5258 (§5), 5819, 6154 (§6), 4731 | — | IETF Trust (extraits courts cités) | exemples des RFC | copié (commandes et réponses transcrites) | 8 |
| `src/text/` (termes de l'index plein texte : mots, normalisation, langue, racines, préfixes, champs) | Stalwart `nlp`, `store` | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue | `crates/nlp/src/{language/detect.rs,language/stemmer.rs,tokenizers/word.rs}`, `crates/store/src/search` (champs, borne de 1 Mio) | modèle (écrit pour Lyxal autour de `unicode-segmentation`, `whatlang` et `rust-stemmers` ; le plan prévoyait un portage : aucune ligne de Stalwart n'a été nécessaire) | 9 |
| `src/extract/` (texte des pièces jointes : PDF, Office Open XML, OpenDocument, EPUB, RTF ; sauf `inflate.rs`) | Stalwart `text-extract` | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue ; parties reprises par Stalwart de projets tiers sous Apache-2.0, MIT, BSD-3-Clause et licence d'Unicode (mentions : `LICENSES/text-extract-CREDITS.md`, texte d'Apache-2.0 : `LICENSES/Apache-2.0.txt`) | `crates/text-extract/src/**` sauf `pdf/crypt/` (non porté, §8) ; `src/lib.rs` devenu `extract/mod.rs` | porté (§8) | 9c |
| `src/extract/pdf/tables/cid_{japan1,gb1,cns1,korea1}.bin` | Stalwart `text-extract` (données d'Adobe) | `3adead9` | BSD-3-Clause (Adobe ; mention dans `LICENSES/text-extract-CREDITS.md`, §2) | `crates/text-extract/src/pdf/tables/*.bin` | copié (tables de correspondance, sans modification) | 9c |
| `LICENSES/text-extract-CREDITS.md` | Stalwart `text-extract` | `3adead9` | mentions des projets tiers | `crates/text-extract/CREDITS.md` | copié (sans modification ; ses sections sur `pdf/crypt` et sur les fichiers d'essai ne concernent pas Lyxal, §8) | 9c |
| `src/extract/inflate.rs`, `src/text/attachments.rs` | Stalwart `email` (modèle de `attachment.rs` : indices, budgets du message, langue par pièce) | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue | `crates/email/src/message/index/attachment.rs` | écrit pour Lyxal (`inflate.rs` : adaptateur de `miniz_oxide` à la forme d'appel de `flate2`) ; modèle pour `attachments.rs`, sans `catch_unwind` | 9c |
| `tests/extract.rs`, `tests/text_attachments.rs`, `tests/extract_support/`, cibles `fuzz/fuzz_targets/extract_*` | — | — | — | — | écrit pour Lyxal : documents d'essai construits en mémoire (aucun fichier d'essai de Stalwart, absent de son dépôt au commit figé) | 9c |
| `src/imap/parser/sort.rs`, `src/imap/parser/thread.rs`, `src/imap/response/sort.rs` (`SortCriterion`, `Comparator`, `Arguments`, `Response`) | Stalwart `imap-proto` | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue | `crates/imap-proto/src/parser/{sort,thread}.rs`, `src/protocol/{search,thread}.rs` (`Sort`, `Comparator`, `Algorithm`) | modèle (écrit pour Lyxal sur l'analyseur de `SEARCH` porté au lot 8, dont il reprend `RETURN`, le jeu de caractères et les critères ; le plan prévoyait un portage : les ~190 lignes de la source n'apportaient rien de plus que la grammaire de la RFC 5256, et leurs erreurs recopiaient l'entrée) | 9d |
| `src/imap/response/thread.rs` (réponse `* THREAD` en arbre), `src/imap/thread.rs` (`ORDEREDSUBJECT`, `REFERENCES`, `Threader`, `ThreadTree`) | — | — | — | RFC 5256 §2.1, §2.2 et §4 | écrit pour Lyxal (Stalwart n'écrit que des suites plates et ne calcule pas ces arbres) | 9d |
| `src/mime/sort.rs` (`SortKeys`), `src/mime/subject.rs` (sujet de base et marque de réponse) | — | — | — | RFC 5256 §2.1 et §3, RFC 5957 | écrit pour Lyxal ; `subject.rs` remplace `thread_name` de `mail-parser` (décision du CTO du 2026-12-03) | 9d, 9f |
| `tests/imap_commands.rs` (`sort_thread_and_esort`), essais de `src/imap/thread.rs` et `src/imap/response/thread.rs` (exemples) | RFC 5256 (§4), 5267 (§3.3), 5957 | — | IETF Trust (extraits courts cités) | exemples des RFC | copié (commandes et arbres de réponse transcrits ; messages d'essai qui les produisent écrits pour Lyxal) | 9d |
| `src/pop3/mod.rs` (`Command`, `Mechanism`) | Stalwart `pop3` | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue | `crates/pop3/src/protocol/mod.rs` | porté (§9) | 9e |
| `src/pop3/request.rs` (`Receiver`, `RequestError`) | Stalwart `pop3` | `3adead9` | idem | `crates/pop3/src/protocol/request.rs` | porté (§9 : lecture par lignes entières) | 9e |
| `src/pop3/response.rs` (réponses, `Capabilities`, `ResponseCode`) | Stalwart `pop3` | `3adead9` | idem | `crates/pop3/src/protocol/response.rs` | porté (§9) | 9e |
| `src/pop3/dot_stuffer.rs` (`DotStuffer`, `MessageEnd`) | Stalwart `pop3` | `3adead9` | idem | `crates/pop3/src/protocol/dot_stuffer.rs`, `MessageEnd` de `src/protocol/response.rs` | porté (§9 : morceaux reçus un à un) | 9e |
| `TopFilter` de `src/pop3/dot_stuffer.rs`, essais de `src/pop3/` et cible `fuzz/fuzz_targets/pop3_request.rs` | — | — | — | RFC 1939 §7 (`TOP`) | écrit pour Lyxal (Stalwart coupait le message entier en mémoire par la position de ses en-têtes ; ses essais sont dans un dépôt séparé, non publié) | 9e |
| `src/sieve/engine/` (compilateur, code compilé et sa vérification, exécution, 87 fichiers) | Stalwart `sieve` | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue | `crates/sieve/src/` (`lib.rs` devenu `engine/mod.rs`) | porté (§10 : sans `unsafe`, profil, bornes, échéance) | 10a |
| `src/sieve/mod.rs` (façade : `Profile`, `Compiler`, `CompiledScript`, `ScriptSummary`, `Runtime`, `Execution`, `Request`, `Action`, `Outcome`), `src/sieve/engine/runtime/arena.rs` (chaînes de l'arène) | — | — | — | plan du lot 10, §4 à §6 | écrit pour Lyxal (`arena.rs` garde la mention de Stalwart : l'interface de l'arène d'origine est reprise) | 10a |
| `src/sieve/testsuite.rs` (banc de la suite Pigeonhole, extension `vnd.dovecot.testsuite`), `tests/sieve.rs`, `tests/sieve_measures.rs`, cibles `fuzz/fuzz_targets/sieve_compile.rs` et `sieve_run.rs` | — | — | — | commandes d'essai décrites par Pigeonhole (`doc/`, `tests/`), exemples des RFC 5228, 5229, 5230, 5232, 5233, 5235, 5293, 5429, 5490, 6609, 7352 | écrit pour Lyxal ; aucun fichier de Pigeonhole copié | 10a |
| `tests/corpus/mox/dmarc/{google,mailru,outlook,xs4all,yahoo}.eml` (5 rapports DMARC réels) | Mox | `b32f0de` | MIT (avis : `LICENSES/MIT-Mox.txt`) | `testdata/dmarc-reports/*.eml` | copié (données d'essai, sans modification) | 7 |
| `tests/corpus/mox/tls/{example,microsoft}.eml` (2 rapports TLS SMTP) | Mox | `b32f0de` | idem | `testdata/tlsreports/*.eml` | copié (données d'essai, sans modification) | 7 |
| `tests/mox_conformance.rs` (cas transposés, §15) | Mox | `b32f0de` | MIT | `mtasts/{parse,mtasts}_test.go`, `tlsrpt/parse_test.go`, `dmarcrpt/parse_test.go` | modèle (cas d'essai transposés) | 7 |
| `src/spam/analysis/{date,dmarc,domain,ehlo,from,headers,html,ip,messageid,mime,mime_types,received,recipient,replyto,subject,url}.rs` | Stalwart `spam-filter` | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue | `crates/spam-filter/src/analysis/*.rs` (mêmes noms) | porté (§16) | 11a |
| `src/spam/context.rs` (`SpamContext`) | Stalwart `spam-filter` | `3adead9` | idem | `src/lib.rs`, `src/analysis/{mod,init}.rs`, `src/modules/sanitize.rs` | porté (§16 : types de `mail-auth` remplacés) | 11a |
| `src/spam/html.rs`, `src/spam/texts.rs` | Stalwart `spam-filter` | `3adead9` | idem | `src/modules/html.rs`, `src/texts.rs` | porté (§16) | 11a |
| `src/spam/tokens/` (jetons des textes : mots, liens, adresses) | Stalwart `nlp` | `3adead9` | idem | `crates/nlp/src/tokenizers/{types.rs,mod.rs,types/scan.rs}` | porté (§16 : tables Unicode remplacées par `char::is_alphabetic`, variante SWAR non reprise) | 11a |
| `src/spam/util.rs` (`levenshtein_distance`, `cosine_similarity`, `SniffPrefix`) | Stalwart `common` | `3adead9` | idem | `crates/common/src/scripts/functions/{text,array,sniff}.rs` | porté | 11a |
| `src/spam/resolve.rs` (variables, `key_exists`, listes DNS en questions différées) | Stalwart `spam-filter` et `common` | `3adead9` | idem | `crates/spam-filter/src/modules/{expression,dnsbl}.rs`, `crates/common/src/config/mailstore/spamfilter.rs` (`IpResolver`) | porté (§16 : DNS différé, décision J27) | 11a |
| `src/spam/rules.rs` (passe des règles), `src/spam/score.rs` (score, verdict, confiance) | Stalwart `spam-filter` et `common` | `3adead9` | idem | `crates/spam-filter/src/analysis/{rules,score}.rs`, `crates/common/src/config/mailstore/spamfilter.rs` (`spam_percentage`) | porté (§16 : une seule passe, sans IA) | 11a |
| `src/spam/expr/` (`tokenizer`, `parser`, `functions`, `variable`, `mod`) | Stalwart `common` et `utils` | `3adead9` | idem | `crates/common/src/expr/{tokenizer,parser,variable,if_block,eval,mod}.rs`, `src/expr/functions/{mod,text,array,email,misc}.rs`, `crates/utils/src/text` | porté (§16 : sous-ensemble fermé, décision J25) | 11a |
| `src/spam/chars.rs` | Stalwart `common` | `3adead9` | idem | `crates/common/src/scripts/functions/unicode.rs` (`CharUtils`), `src/scripts/mod.rs` (`IsMixedCharset`) | porté | 11a |
| `src/spam/mod.rs`, `src/spam/input.rs` (façade `Analysis`, questions, `Tags`, `SpamInput`), `src/spam/analysis/mod.rs` (ordre et échéance), `src/spam/expr/tests.rs`, `src/spam/tests/`, `tests/spam.rs`, `tests/spam_measures.rs`, cibles `fuzz/fuzz_targets/spam_{analyze,expr}.rs` | — | — | — | plan du lot 11 (§4, §8, §9) | écrit pour Lyxal | 11a |
| `src/spam/data/rules/{composites,dnsbl,from,header,recipient,subject,url}.toml`, `src/spam/data/lists/{scores,file_extensions,trusted_domains,url_redirectors}.txt` | `stalwartlabs/spam-filter` | v3.0.8 (`3a8ce00`) | `MIT OR Apache-2.0`, option MIT retenue (avis : `LICENSES/MIT-spam-filter.txt`) | `rules/*.toml`, `lists/*.txt` | copié (sans modification ; 5 règles écartées à la lecture, §16) | 11a |
| `src/spam/data/lists/disposable_domains.txt` | `disposable-email-domains` | `2a4b519` (`gh-pages`) | MIT (avis : `LICENSES/MIT-disposable-email-domains.txt`) | `domains_mx.txt` | copié (sans modification) | 11a |
| `src/spam/data/lists/lyxal_scores.txt` (points des étiquettes `REP_*`, `USER_ALLOW`, `USER_BLOCK`) | — | — | `AGPL-3.0-only` | — | écrit pour Lyxal (lu après `scores.txt`, laissé sans modification) | 11e |
| `tests/corpus/stalwart-antispam/` (22 fichiers) | Stalwart | 0.15.5 (`9aecfc1`) | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue | `tests/resources/smtp/antispam/*.test` | copié (données d'essai, sans modification ; écarts relevés dans `src/spam/tests/corpus.rs`, §16) | 11a |

« Porté » : code repris et adapté. « Modèle » : fonctionnement repris, code réécrit. « Copié » :
fichier repris tel quel. Les mentions de droit d'auteur et de licence des fichiers portés sont
conservées dans les fichiers ; les fichiers copiés du corpus, qui n'en portent pas, relèvent de
l'avis `LICENSES/MIT-mail-parser.txt`. Les cas d'essai transposés de Mox relèvent de l'avis
`LICENSES/MIT-Mox.txt` (copie de `LICENSE.MIT` de Mox) ; les dialogues des RFC sont de courts
extraits cités. Texte de la licence du crate : `LICENSES/AGPL-3.0-only.txt` (copie de celui de
`crates/lyxal_mail`).

## 4. Syntaxe SMTP : modèle plutôt que portage (lot 5)

Le plan du lot 5 (§4) prévoyait de porter `smtp-proto` « presque tel quel ». Après lecture de la
source (copie triée, commit `3adead9`, 9 fichiers, aucun `LicenseRef-SEL`), le code a été **écrit
pour Lyxal OS** en reprenant le fonctionnement de Stalwart et de Mox, parce que la source
contredit des décisions du plan :

* `request/parser.rs` saute tout CR où qu'il soit et accepte LF seul comme fin de commande ;
  `request/receiver.rs` lit plusieurs commandes d'un même tampon (décision S7 : CRLF strict ;
  `STARTTLS` et `BDAT` : aucune lecture au-delà de la frontière) ;
* l'UTF-8 invalide est converti avec perte (`from_utf8_lossy`) dans les adresses ;
* `<Postmaster>` est rendu comme un chemin vide, confondu avec `<>` (plan §7.3 : `postmaster` est
  résolu) ;
* le texte des réponses n'est pas assaini (`response/generate.rs`).

Mox a servi de modèle pour la grammaire des chemins, les tolérances (espaces après `FROM:`,
espaces en fin de ligne, texte après une adresse littérale de `EHLO`), la longueur de la partie
locale (128) et la détection des fins de ligne isolées ; la décision S7 est plus stricte que Mox
(tout LF isolé est refusé). Les fichiers écrits portent `SPDX-License-Identifier: AGPL-3.0-only`
sans mention de droit d'auteur de Stalwart, aucun code n'étant recopié.

## 5. Client SMTP, `AUTH` et avis : modèle (lot 6, décision E1)

Écrits pour Lyxal OS comme au lot 5 : aucune ligne de Stalwart ni de Mox n'est recopiée. Écarts
voulus à la source :

* `response/parser.rs` de Stalwart accepte un LF seul comme fin de ligne de réponse ; le
  `ReplyReader` exige CRLF (comme le serveur, décision S7) et borne lignes et nombre de lignes ;
* Mox (`DataWrite`) refuse, comme le `DotStuffer`, les CR et LF isolés, mais refuse aussi un
  contenu sans CRLF final ; le `DotStuffer` l'écrit en flux et ajoute ce CRLF (sans effet sur
  DKIM, RFC 6376 §3.4.3) ;
* Mox (`dsn.go`) n'écrit que les en-têtes du message d'origine et ne lit pas `RET`, `ENVID` ;
  `DsnBuilder` joint le message entier sous `RET=FULL` (256 Kio au plus) et écrit
  `Original-Envelope-Id` ;
* Mox (`parse.go`) refuse un avis à un champ répété, sans `Reporting-MTA` ou à l'action
  inconnue ; `parse_dsn` garde le premier champ, accepte l'absence du groupe du message et
  ignore (en les comptant) les groupes de destinataire illisibles ;
* l'échange `AUTH` de Stalwart (`inbound/auth.rs`) accepte un `authzid` quelconque et le confie
  à l'annuaire ; `AuthExchange` refuse un `authzid` différent de `authcid` (plan §3.2).

Les cas d'essai de Mox transposés (`client_test.go`, `dsn_test.go`) relèvent de l'avis
`LICENSES/MIT-Mox.txt`.

## 6. Syntaxe IMAP : portage de Stalwart `imap-proto` (lot 8, décision I1)

Source : `crates/imap-proto/` de la copie triée (`3adead9`), 51 fichiers sous
`AGPL-3.0-only OR LicenseRef-SEL`, sans aucune partie propriétaire (tri revérifié, §2).
**Chaque fichier porté garde la mention `SPDX-FileCopyrightText: 2020 Stalwart Labs LLC`,
déclare `SPDX-License-Identifier: AGPL-3.0-only` (option AGPL de la double licence) et porte une
ligne « Modifié pour Lyxal OS » qui résume ses changements.** Texte de la licence :
`LICENSES/AGPL-3.0-only.txt` (déjà présent) ; aucun avis nouveau n'est nécessaire.

Les trois crates internes de Stalwart sont remplacés : `trc` (journal, contient des extraits
propriétaires ailleurs, jamais lu) par `ImapParseError`, `ParseFailure`, `ReceiveError`
(texte fixe, aucune donnée du client) ; `types` (`Keyword`, `Id`, `Acl`) par `imap::Keyword`
(atome de 128 octets au plus, comme `fn::mail_keywords_rule`) et `ObjectId` (RFC 8474) ;
`utils` (`ChainedBytes`, `bitmap`) par des tranches empruntées et l'écriture en flux des
littéraux. Dépendances externes de Stalwart non reprises : `jiff` (remplacé par `time`),
`ahash`, `compact_str`, `smallvec`, `itoa`, `hashify`.

Écarts voulus à la source, outre la réduction aux extensions du plan §3.2 (`ACL`, `METADATA`,
`SORT`, `THREAD`, `UIDBATCHES`, `UIDONLY`, `PREVIEW`, `MULTIAPPEND`, `UNAUTHENTICATE`,
`JMAPACCESS`, `MESSAGELIMIT` retirés ; `SORT` et `THREAD` réécrits pour Lyxal au sous-lot 9d,
§3) :

* **Récepteur** : bornes du plan §4.3 (ligne `max_line_bytes`, commande `max_command_bytes`,
  64 Kio avant authentification, littéral 64 Kio hors message d'`APPEND`, 1 000 littéraux,
  étiquette 128 octets) ; **`LITERAL-`** (décision I4) : un littéral non synchronisé de plus de
  4 096 octets est refusé avant lecture et ferme la connexion (Stalwart annonce `LITERAL+` et
  saute le littéral) ; le littéral synchronisé est remis à la décision de la session
  (`LiteralWanted`, `accept_literal`, `refuse_literal`) au lieu d'un `+` implicite ; **une erreur
  saute le reste de sa ligne** (littéraux non synchronisés compris) — Stalwart relisait la suite
  de la ligne comme une nouvelle commande, d'où plusieurs `BAD` pour une ligne ; le point d'arrêt
  d'une borne dépassée ne dépend pas du découpage de l'entrée (défaut trouvé par la cible de
  fuzzing `imap_receiver`, corrigé et couvert par un essai) ; annonce de littéral illisible
  (taille de plus de dix chiffres, autre chose que CRLF après `}`) : connexion fermée (note de
  Mox) ; étiquette contrôlée (`tag` de la RFC 9051 §9), ligne vide après l'étiquette, `UID`
  seul et `UID UID` refusés (Stalwart avalait la fin de ligne et lisait la ligne suivante comme
  la commande), octet nul refusé hors littéral, CR refusé dans une chaîne entre guillemets ;
  jetons distinguant atome, chaîne et littéral (`NIL` et `"NIL"` ne se confondent plus) ;
  dans la liste entre parenthèses d'une section de `FETCH` (`HEADER.FIELDS (X.Example)`), `.`,
  `<`, `>`, `[` et `]` lus comme caractères du nom de champ (Stalwart coupait `X.Example`) ;
  lecture d'une ligne brute pour `AUTHENTICATE` et `DONE` ; tampons effacés (`zeroize`) et
  `Debug` sans les arguments (mots de passe de `LOGIN`).
* **Analyseurs** : messages d'erreur fixes, jamais une recopie de l'entrée (Stalwart y recopiait
  les arguments) ; argument de trop refusé partout ; `SEARCH` rendu en arbre par une pile
  explicite, 64 niveaux et 1 000 nœuds (Stalwart : liste à marqueurs, 32 niveaux, nœuds non
  bornés) ; `CHARSET` inconnu refusé `NO [BADCHARSET]` (Stalwart l'ignorait) ; `APPEND` réduit à
  un message, littéral exigé ; `ID` garde le nom du logiciel (64 caractères, sans caractère de
  commande) ; contrôles repris des cas de Mox : `CHANGEDSINCE 0`, `VANISHED` sans
  `CHANGEDSINCE`, `QRESYNC` à zéro, `*` dans les ensembles de `QRESYNC`, `QRESYNC` répété, champ
  d'`ID` répété, `RECURSIVEMATCH` sans option de base, macros de `FETCH` dans une liste ;
  `UID` ajouté d'office à `UID FETCH` ; noms de dossiers en UTF-7 modifié décodés strictement
  (forme non canonique refusée ; Stalwart est tolérant hors de `CREATE`), UTF-8 brut d'une
  session rev1 toléré comme Stalwart, `INBOX` sans égard à la casse.
* **Réponses** : chaînes entre guillemets sans CR ni LF (une chaîne qui en porte devient un
  littéral ; Stalwart pouvait écrire un CRLF entre guillemets) ; texte des réponses d'état
  nettoyé ; `OBJECTID` de Stalwart (identifiants base32 de son magasin) remplacé par `MAILBOXID`,
  `EMAILID`, `THREADID` de la RFC 8474 ; noms des réponses `STATUS` de `LIST-STATUS` écrits dans
  le codage de la réponse `LIST` (Stalwart y passait la version) ; `INTERNALDATE` écrite avec son
  décalage ; `PERMANENTFLAGS`, `UIDNEXT`, `UIDVALIDITY`, `HIGHESTMODSEQ`, `NOMODSEQ` en codes de
  réponse ; jamais de `\Recent` ni de code `UNSEEN` (décision I16) ; en-têtes de littéral
  séparés pour l'écriture en flux des grands contenus (décision I30).

Tolérances gardées de Stalwart, plus larges que Mox : blancs en fin de commande, LF seul en fin
de ligne (aucune contrebande possible : un serveur IMAP ne relaie rien), échappement d'un autre
caractère que `"` ou `\` dans une chaîne. Le numéro de séquence `0`, lu par Stalwart, est
refusé à la lecture, comme tout zéro en tête (`nz-number`, RFC 9051 §9) : `0:*` couvrait tout
le dossier.

Les cas d'essai de Mox transposés (`*_test.go`, `utf7_test.go`) relèvent de l'avis
`LICENSES/MIT-Mox.txt`. Un cas de `utf7_test.go` n'est pas repris : `&Jjo-&-` (décalage jugé
« superflu » par Mox) est la forme canonique de « ☺& » pour `encodify` et la RFC 3501 §5.1.3
(`&-` représente `&`).

## 7. Outils extérieurs (lots 8 à 12, décision I27)

| Outil | Version | Licence | Usage |
| :--- | :--- | :--- | :--- |
| `imap-codec` (crates.io) | `=1.0.0` (`tools/imap_oracle/Cargo.lock`) | `MIT OR Apache-2.0` (crates.io, vérifié le 30 novembre 2026) | Oracle différentiel hors du workspace : relit les réponses de `imap::response` ; jamais une dépendance d'un paquet du workspace, aucun code repris |
| `imaptest` (Dovecot) | commit `f0fbd425be10348a5fc95abdd440fc65d1aaedea` de `dovecot/imaptest`, avec les bibliothèques de `dovecot/core` au commit `bf4b1eadd502e25e63d94ddacc882e180dce81a3` | MIT (`COPYING`, `COPYING.MIT`) ; bibliothèques de Dovecot MIT ou LGPL-2.1 (même `COPYING`) | Banc de conformité extérieur (`scripts/conformance/imaptest.sh`, modes `scripts`, `stress` et `stress-sort` du sous-lot 9f), construit hors du dépôt suivi et lancé contre l'hôte ; jamais lié ni distribué, aucun code repris |
| `poplib` (bibliothèque standard de Python) | celle de l'interpréteur du système (Python 3.13 au passage du sous-lot 9f) | PSF-2.0 | Client POP3 indépendant (`scripts/conformance/pop3_poplib.py`, lancé par `scripts/conformance/pop3.sh`, sous-lot 9f) ; aucun code repris |
| `fetchmail` | paquet du système (6.4.38 d'Ubuntu au passage du sous-lot 9f) | GPL-2.0-or-later | Client POP3 indépendant lancé comme programme par `scripts/conformance/pop3.sh` (hors CI, sous-lot 9f) ; jamais lié ni distribué, aucun code repris |
| `sievelib` (PyPI) | `==1.6.0`, installé par pip dans un environnement virtuel du dossier de travail | MIT (`COPYING` et métadonnées du paquet, vérifiés le 4 décembre 2026) | Client ManageSieve indépendant (`scripts/conformance/managesieve_sievelib.py`, lancé par `scripts/conformance/managesieve.sh`, hors CI, sous-lot 10e) ; jamais lié ni distribué, aucun code repris |
| `sieve-connect` | paquet du système (0.90 d'Ubuntu au passage du sous-lot 10e) | BSD-3-Clause (`copyright` du paquet Debian, vérifié le 4 décembre 2026) | Client ManageSieve indépendant lancé comme programme par `scripts/conformance/managesieve.sh` (hors CI, sous-lot 10e) ; jamais lié ni distribué, aucun code repris |
| Suites et logiciels JMAP | `scripts/conformance/README.md` | même table | Suites `fastmail/JMAP-TestSuite` et `jmapio/jmap-test-suite`, logiciels `aerc`, `meli`, `jmapc` et `jmap-client`, lancés contre l'hôte par `scripts/conformance/jmap.sh` (hors CI, sous-lot 12j) ; Bulwark et Twake Mail, lus seulement. Jamais liés ni distribués, aucun code repris : les requêtes rejouées en CI (`apps/lyxal-groupware/tests/it/jmap_software.rs`) sont écrites pour Lyxal d'après le comportement observé |

`mime::search` (texte pour la recherche) est écrit pour Lyxal, sans code repris.

## 8. Texte des pièces jointes : portage de Stalwart `text-extract` (sous-lot 9c, décision R5)

Source : `crates/text-extract/` de la copie triée (`3adead9`), 117 fichiers `.rs` (22 762 lignes)
sous `AGPL-3.0-only OR LicenseRef-SEL`, **sans aucune partie propriétaire** (aucune ligne
`SPDX-License-Identifier: LicenseRef-SEL`, aucun bloc `SPDX-Snippet` : vérifié le 1er décembre
2026 sur la copie triée). Portés : 111 fichiers dans `src/extract/` (21 970 lignes après
retraits et mise en forme), plus les quatre tables CID d'Adobe. Comme au lot 8, **chaque fichier
porté garde la mention `SPDX-FileCopyrightText: 2020 Stalwart Labs LLC`, déclare
`SPDX-License-Identifier: AGPL-3.0-only` et porte une ligne « Modifié pour Lyxal OS »**.

Stalwart a lui-même repris du code, des algorithmes et des données de projets tiers (pdf.js et
Apache PDFBox sous Apache-2.0 ; pdfminer.six, lopdf sous MIT ; pypdf, tables d'Adobe sous
BSD-3-Clause ; hayro, pdf_oxide sous MIT ou Apache-2.0 ; données d'Unicode) : ses mentions sont
copiées sans modification dans `LICENSES/text-extract-CREDITS.md`, et le texte de la licence
Apache-2.0 dans `LICENSES/Apache-2.0.txt`. Toutes ces licences sont compatibles avec
l'AGPL-3.0-only du crate. MuPDF (AGPL) et poppler (GPL) n'ont servi à Stalwart que d'idées, sans
code ni données (selon ces mentions).

Écarts voulus à la source :

* **Déchiffrement PDF non porté** (plan §4, questions Q5 et §11.3 des standards) : le module
  `pdf/crypt/` (7 fichiers, 832 lignes : RC4, AES-CBC par `aws-lc-rs`, MD5 par `md5`,
  dérivation des clés) n'est pas repris ; `pdf/document/crypt.rs` ne garde que la détection d'un
  dictionnaire `/Encrypt` (document refusé par `Error::Encrypted`, nouveau), y compris quand une
  réparation tardive le découvre ; la notion de « propriétaire » d'une chaîne (`owner`), qui ne
  servait qu'à dériver la clé d'un objet, est retirée de la couche des objets ; l'étape `Crypt`
  d'une chaîne de filtres reste lue (filtre identité d'un document non chiffré).
* **`flate2` remplacé par `miniz_oxide`** : `extract::inflate::Decompress` (écrit pour Lyxal)
  offre la même forme d'appel (`total_in`, `total_out`, `reset`, `decompress`) sur
  `miniz_oxide::inflate::stream` en DEFLATE brut ; tables CID décompressées par
  `decompress_to_vec_with_limit` (taille attendue exigée).
* **Échéance** (ajout de Lyxal, plan §4 : délai par message) : `Output` lit l'horloge tous les
  64 appels et se dit plein à l'échéance ; toutes les boucles de lecture qui consultent
  `is_full` (pages PDF, parties d'archive, XML, RTF) s'arrêtent ; `Extractor::extract_until`,
  `Extraction::timed_out`.
* **Édition 2021** : les 55 chaînes `if let … && …` de l'édition 2024 réécrites en `if`
  imbriqués ou en `match` ; deux types de retour `impl Iterator` reçoivent leurs durées de vie
  explicites.
* **Essais de Stalwart retirés** : les modules d'essai (`#[cfg(all(test, stalwart_tests))]`, dans
  un dépôt `stalwart-tests` séparé, non publié) et les éléments qui ne servaient qu'à eux
  (sommes de contrôle des tables CID, accesseurs, champs `id` et `rotate` d'une page) ; les
  fichiers d'essai cités par `CREDITS.md` (§3) ne sont pas dans le dépôt de Stalwart au commit
  figé : le corpus d'essai de Lyxal est construit en mémoire par les essais.
* **Types publics documentés** (`#![deny(missing_docs)]`) ; `Limits` devient `Copy` ; aucun
  `catch_unwind` (Stalwart en entourait l'appel) : la lecture ne s'arrête que par ses bornes.

Sûreté de la source, relevée avant le portage : aucun `unsafe`, aucun `unwrap`, `expect`,
`panic!` ni `unreachable!` (les lints du crate le vérifient) ; indexation directe
(`clippy::indexing_slicing`) seulement dans des tables de taille fixe, par un octet ou un indice
masqué ; récursion bornée (profondeur RTF, arbre des pages, chaînes de renvois, `usecmap`).

## 9. Syntaxe POP3 : portage de Stalwart `pop3` (sous-lot 9e, décision R8)

Source : `crates/pop3/` de Stalwart au commit figé `3adead9`, 13 fichiers `.rs` (2 091 lignes)
sous `AGPL-3.0-only OR LicenseRef-SEL`, **sans aucune partie propriétaire** (rapport du tri,
`crates/lyxal_mail/SOURCES.md` §2 ; revérifié le 2 décembre 2026 : `strip_sel.py --check` sur le
seul dossier `crates/pop3` rend 0 partie propriétaire, 13 mentions de double licence, aucun bloc
`SPDX-Snippet`). Seul `src/protocol/` (4 fichiers, 834 lignes) est porté ; `src/{client,session,
mailbox,lib}.rs` et `src/op/` (session, authentification, opérations sur le magasin de
Stalwart) ont servi de **modèle** à `lyxal_mail::pop3`, sans ligne reprise (voir
`crates/lyxal_mail/SOURCES.md`). Comme aux sous-lots précédents, **chaque fichier porté garde la
mention `SPDX-FileCopyrightText: 2020 Stalwart Labs LLC`, déclare
`SPDX-License-Identifier: AGPL-3.0-only` et porte une ligne « Modifié pour Lyxal OS »**.

Crates internes de Stalwart remplacés : `utils::chained_bytes::ChainedBytes` (le message entier
en mémoire) par des morceaux reçus un à un ; `trc` (réponse d'erreur tirée du journal) par
`RequestError` à texte fixe et la traduction des erreurs du courrier dans `lyxal_mail::pop3`.
Dépendance externe non reprise : `itoa` (remplacé par `write!`).

Écarts voulus à la source :

* **`APOP` non porté** (décision R8 : un mot de passe d'application haché ne peut pas servir
  l'empreinte MD5 d'`APOP`, et MD5 n'est pas offert par `lyxal_crypto`) : la commande est
  inconnue ; aucun horodatage dans la bannière. Mécanismes SASL autres que `PLAIN` reconnus
  comme « non offerts », sans que leur nom soit gardé.
* **Récepteur** : lignes entières au lieu d'un automate octet par octet ; 512 octets au plus
  (RFC 2449 §4), `AUTH` et ligne de l'échange SASL 1 088 octets (RFC 5034 §4) ; une ligne trop
  longue est sautée jusqu'à sa fin puis refusée (Stalwart coupait chaque argument à 256 octets et
  acceptait une ligne sans fin) ; `CRLF` exigé, CR isolé et octet nul refusés ; numéro de
  message 0 refusé à la lecture ; `PASS` : tout le reste de la ligne est le mot de passe (RFC 1939
  §7 le permet ; Stalwart refusait un mot de passe avec espace) ; mot de passe et données SASL
  dans des tampons effacés et jamais affichés ; ligne SASL lue à la demande de la session
  (Stalwart réécrivait l'état de son automate) ; regroupement des `DELE` (`DeleMany`) retiré.
* **Réponses** : `UIDL` en `<UIDVALIDITY>.<UID>` (Stalwart les accolait sans séparateur : `1` et
  `23` donnaient le même texte que `12` et `3`) ; `CAPA` selon l'état (`USER` et `SASL PLAIN`
  seulement sous TLS avant l'authentification, `STLS` seulement en clair), `AUTH-RESP-CODE`
  ajouté, ni `EXPIRE NEVER` ni `IMPLEMENTATION` (aucun nom de logiciel annoncé) ; codes de
  réponse de la RFC 3206 (`[AUTH]`, `[SYS/TEMP]`, `[SYS/PERM]`, `[IN-USE]`) ; `+OK` seul permis.
* **Bourrage en flux** : `DotStuffer` (algorithme de Stalwart : recherche des LF par `memchr`,
  passage à la copie octet par octet après huit lignes courtes) gardé, appliqué à des morceaux
  successifs ; compte préalable des octets bourrés (`wire_len`) retiré : `RETR` annonce la
  taille rangée ; filtre de `TOP` écrit pour Lyxal sur le flux.
* **Essais de Stalwart** : dans un dépôt `stalwart-tests` séparé, non publié ; les essais de
  `src/pop3/` sont écrits pour Lyxal (dont une propriété : le bourrage en flux, quel que soit le
  découpage, égale un bourrage de référence octet par octet).

Sûreté de la source, relevée avant le portage : aucun `unsafe` ; un `unwrap` (`params.last_mut()`
d'`AUTH`) et un `unreachable!` de session non repris ; indexation directe seulement dans le
tampon de quatre octets du nom de commande.

## 10. Interprète Sieve : portage de Stalwart `sieve` (sous-lot 10a)

Source : `crates/sieve/` de Stalwart au commit figé `3adead9` (paquet `sieve-rs` 1.1.1), 100
fichiers `.rs` (24 113 lignes) sous `AGPL-3.0-only OR LicenseRef-SEL`, **sans aucune partie
propriétaire** (100 mentions de double licence, aucun bloc `SPDX-Snippet`, aucun fichier retiré
par `strip_sel.py`). 87 fichiers sont portés dans `src/sieve/engine/` (18 151 lignes) ; chaque
fichier garde la mention `SPDX-FileCopyrightText: 2020 Stalwart Labs LLC`, déclare
`SPDX-License-Identifier: AGPL-3.0-only` et porte une ligne « Modifié pour Lyxal OS ». La
façade publique (`src/sieve/mod.rs`) et le banc d'essai (`src/sieve/testsuite.rs`) sont écrits
pour Lyxal. Les essais de Stalwart n'étaient pas dans le paquet (le dépôt `sieve-rs`, consulté au
commit `f213a84`, n'en a pas non plus de publiés) : tous les essais sont écrits pour Lyxal.

**Non portés** (13 fichiers et les parties correspondantes des autres) : expressions et fonctions
propres à Stalwart (`compiler/grammar/expr/`, `runtime/expression.rs`, `FunctionMap`, `eval`,
`let`, `vnd.stalwart.*`), `enotify` (`action_notify.rs`, `test_notify.rs`), `extlists`
(`test_extlists.rs`), `convert` (`action_convert.rs`), `mboxmetadata` et `servermetadata`
(`test_metadata.rs`), `include :global` (refusé à la compilation : `Global scripts (include
:global) are not supported`), changement de l'enveloppe par le script (`set :envelope`),
lecture et écriture du code compilé en octets (`Sieve::from_bytes`, `to_bytes`, `LoadError`,
`ScriptArena`, `serde`) : les scripts compilés vivent seulement en mémoire, extensions DSN et
`deliverby` (`envelope-dsn`, `redirect-dsn`, `envelope-deliverby`, `redirect-deliverby` :
paramètres `:notify`, `:ret`, `:by…` de `redirect`, parties `orcpt`, `envid`, `notify`, `ret`
et `:zone` d'`envelope`), retirées du compilateur au sous-lot 10e (décision du CTO : aucune
n'entre au profil).

Écarts voulus à la source :

* **Aucun `unsafe`** (17 occurrences dans 5 fichiers de la source ; `#![forbid(unsafe_code)]` du
  crate) : arène réécrite (`runtime/arena.rs`) — textes possédés, messages produits et scripts
  inclus rangés dans des chaînes de cellules `OnceCell` qui ne rendent que des références
  partagées liées à l'arène, vidée seulement par `&mut self` ; allocations par `try_alloc_*` de
  `bumpalo` sous la limite de mémoire ; contexte qui **emprunte** l'arène (`&'x Arena`) au lieu
  d'allonger des durées de vie (`extend` et ses trois appels retirés) ; message vide statique ;
  script inclus remis en `Arc` et gardé par l'arène ; code compilé **toujours vérifié**
  (`bytecode/verify.rs`) après la compilation.
* **Aucun arrêt du processus** : `unwrap`, `unreachable!`, `panic!` et `debug_assert!` de la
  source remplacés par des erreurs de compilation (`InvalidArguments`, `UnterminatedBlock`) ou
  par la valeur que l'appelant garantit ; noms et nombres de jetons non UTF-8 lus sans arrêt.
* **Profil d'extensions** (plan §5, décision V2) : liste permise (`Profile::lyxal`), toute autre
  extension refusée à la compilation (`Capability '…' is not supported`) et par `ihave`.
* **Bornes** (plan §6, décision V3) : réglages fixés par la façade (`CompileLimits`,
  `RunLimits`) au lieu des méthodes `with_*` ; **échéance** de temps ajoutée (`Deadline`),
  contrôlée toutes les 256 instructions, après chaque lecture du message, à chaque reprise et
  avant de rendre un résultat ; texte lu par `body` et `extracttext` plafonné (`max_body_bytes`)
  et texte décodé imputé à la limite de mémoire ; en-têtes protégés (`Received`,
  `Authentication-Results`, `DKIM-Signature`, `Return-Path`, `Auto-Submitted`, `ARC-*`), aussi
  dans l'entité de `replace :mime`, réduite à ses en-têtes `Content-*`.
* **`keep` explicite** rangé à part de la garde implicite : `redirect`, `fileinto` et `discard`
  ne l'annulent plus (RFC 5228, §2.10.2 et §4.4 ; la source le perdait).
* **Expressions régulières** (décision V9) : `regex` (temps linéaire) au lieu de `fancy-regex` ;
  référence arrière ou assertion de contexte refusée à la compilation (motif constant) ou sans
  correspondance (motif calculé).
* **Sous-adressage** coupé par domaine (`ExecutionParams::subaddress`) : `:detail` ne trouve
  rien et `:user` rend toute la partie locale.
* **Identifiants vus** (`duplicate`, `vacation`) rendus en clair à l'appelant, qui les range sous
  leur empreinte (`lyxal_crypto`) : le crate ne dépend d'aucune primitive cryptographique.
* **Corrections de conformité** (sous-lot 10e, relevées par la suite Pigeonhole sur les
  extensions du profil) : étiquette collée au mot précédent et fins de ligne `CRLF` des chaînes
  (`lexer/tokenizer.rs`, `lexer/word.rs`), comparateur inconnu refusé et `vacation-seconds` qui
  implique `vacation` (`action_require.rs`), redirection en double sans second envoi
  (`runtime/actions/action_redirect.rs`), `removeflag` ordonné (`action_flags.rs`),
  `hasflag :count` sur des drapeaux distincts (`test_hasflag.rs`), motif à barre oblique finale
  (`runtime/tests/glob.rs`), `extracttext` seulement dans `foreverypart` et avec `variables` et
  `foreverypart` requis (`grammar/instruction.rs`, RFC 5703 §7) ; chaque fichier modifié le note
  dans son en-tête. Le compilateur s'arrête toujours à la première erreur (Pigeonhole les compte
  toutes : écart accepté par le CTO).
* **Extension d'essai** `vnd.dovecot.testsuite` (fonctionnalité `sieve-testsuite`, jamais
  compilée par un hôte) : commandes `test*` du compilateur de Stalwart gardées (listes de chaînes
  acceptées, arrêt sur un argument inconnu remplacé par une erreur), interprétées par le banc
  écrit pour Lyxal.

Dépendances de la source non reprises : `fancy-regex` (remplacé par `regex`) et `serde`.
Reprises : `bumpalo`, `ahash`, `smallvec`, `hashbrown` et `mail-builder` (message de la réponse
d'absence, `Message-ID`), nouvelles pour le crate ; `memchr`, `encodify` et `hashify`, déjà ses
dépendances.

## 11. Syntaxe ManageSieve : portage de Stalwart `managesieve` (sous-lot 10d)

Source : `crates/managesieve/` de Stalwart au commit figé `3adead9`, 17 fichiers `.rs` (2 008
lignes, 1 999 après le tri) sous `AGPL-3.0-only OR LicenseRef-SEL` ; **une partie propriétaire**
retirée par le tri (`src/op/putscript.rs`, extrait `SPDX-Snippet` de 9 lignes sous
`LicenseRef-SEL` seule : quota de scripts par organisation) et jamais lue pour le portage
(rapport du tri : `crates/lyxal_mail/SOURCES.md` §2.1 et §2.3). Sont portés, dans
`src/managesieve/` : la liste des commandes et leurs noms (`src/core/mod.rs` → `mod.rs`), les
codes de réponse et l'écriture d'une réponse (`ResponseCode`, `StatusResponse::serialize` →
`response.rs`), les lignes des capacités (`src/op/capability.rs`), les lignes de `LISTSCRIPTS`
et le littéral de `GETSCRIPT` (`src/op/{listscripts,getscript}.rs`). Chaque fichier porté garde
la mention `SPDX-FileCopyrightText: 2020 Stalwart Labs LLC`, déclare
`SPDX-License-Identifier: AGPL-3.0-only` et porte une ligne « Modifié pour Lyxal OS ».
`src/core/{client,session}.rs` et les autres fichiers de `src/op/` (session, authentification,
opérations sur le magasin de Stalwart) ont servi de **modèle** à `lyxal_mail::managesieve`, sans
ligne reprise (voir `crates/lyxal_mail/SOURCES.md` §3.9).

Écarts voulus à la source :

* **Récepteur propre au protocole** (`receiver.rs`, écrit pour Lyxal) : Stalwart réemployait le
  récepteur d'IMAP (`imap_proto::receiver`, avec étiquettes désactivées). Bornes du plan
  (§4.6) : ligne de 8 Kio hors littéraux, commande entière de 4 Kio avant l'authentification,
  4 arguments ; littéral annoncé à la session après l'authentification (gardé après réservation
  de sa mémoire, ou lu sans être gardé : `NO (QUOTA/MAXSIZE)`) ; **littéral synchronisant `{n}`
  refusé** (`BYE` ; la RFC 5804 §4 n'en permet pas au client, Stalwart répondait « OK Ready for
  literal ») ; arguments dans des tampons effacés, `Debug` masqué ; même résultat quel que soit
  le découpage (essais, cible de fuzzing `managesieve_request`).
* **Réponses** : chaîne du serveur écrite en littéral `{n}` dès qu'elle ne peut pas être entre
  guillemets (Stalwart l'écrivait toujours entre guillemets, même avec CR ou LF) ; codes
  `REFERRAL`, `SASL` et `TRANSITION-NEEDED` non portés ; code `TAG` avec sa chaîne ; capacités
  sans `NOTIFY` (question Q6), sans mécanisme à jeton (`OAUTHBEARER`, `XOAUTH2` de Stalwart), sans
  numéro de version dans `IMPLEMENTATION`, `SASL ""` avant TLS, `OWNER` après
  l'authentification seulement.
* **`AUTHENTICATE`** réservé à `PLAIN` par la session (`lyxal_mail::managesieve`).

Crates internes de Stalwart remplacés : `imap_proto::receiver` (par `receiver.rs`), `trc` (réponse
d'erreur tirée du journal) par `ReceiveFailure` à texte fixe et la traduction des erreurs du
courrier dans `lyxal_mail::managesieve`. Aucune dépendance nouvelle.

Sûreté de la source, relevée avant le portage : aucun `unsafe` ; aucun `unwrap` dans les parties
portées.

## 12. Rapports reçus : portage de Stalwart `smtp-report` (sous-lot 7a)

Source : `crates/smtp-report/` de Stalwart au commit figé `3adead9`, sous
`AGPL-3.0-only OR LicenseRef-SEL` (option AGPL retenue) ; aucune partie sous `LicenseRef-SEL`
seule dans ce crate. Sont portés, dans `src/report/` : les types et la lecture XML des rapports
DMARC agrégés (`src/dmarc/{mod,parse}.rs` → `dmarc.rs`), les types et la lecture JSON des
rapports TLS (`src/tlsrpt/{mod,parse}.rs` → `tlsrpt.rs`), l'erreur et le choix des parties d'un
message (`src/lib.rs`, `parse_rfc5322` → `mod.rs`). Chaque fichier porté garde la mention
`SPDX-FileCopyrightText: 2020 Stalwart Labs LLC`, déclare `SPDX-License-Identifier:
AGPL-3.0-only` et porte une ligne « Modifié pour Lyxal OS ». `gzip.rs` et les essais
(`tests.rs`) sont écrits pour Lyxal.

Écarts voulus à la source :

* **Lecture seule** : l'écriture et l'envoi des rapports (`generate.rs`, `ReportEnvelope`) et
  les rapports ARF (`src/arf/`) ne sont pas portés ; l'écriture arrive au sous-lot 7c.
* **Bornes du plan du lot 7 (§6.4)**, absentes de la source : 4 parties candidates, partie de
  10 Mio décodée, document de 50 Mio décompressé et rapport 1:200, une seule entrée d'archive
  ZIP lue, 100 000 lignes DMARC, 1 000 politiques TLS et 1 000 détails d'échec par politique,
  imbrication de 32 (XML et JSON), texte de 1 024 octets, échéance de 10 s ; une valeur trop
  longue ou trop profonde refuse le document (la source la lisait).
* **Types** : `Policy` et `Alignment` de `mail-auth` remplacés par des types Lyxal ; `serde`
  retiré des types DMARC ; extensions, `version`, `generator`, `np`, `testing`,
  `discovery_method`, `fo` non gardés ; `pct` (RFC 7489) lu ; dates TLS en secondes Unix ;
  `policy-string`, `receiving-mx-helo`, `additional-information`, `failure-reason-code` non
  gardés.
* **Décompression** : `flate2` et `zip` remplacés par `gzip.rs` (RFC 1952, un membre, CRC-32 et
  taille vérifiés) et par le lecteur ZIP et le décompresseur DEFLATE de `crate::extract`
  (`miniz_oxide`).

Dépendances nouvelles du crate, toutes déjà dans l'arbre : `quick-xml` 0.42 (comme
`lyxal_parsing`), `serde` et `serde_json` (dépendances du workspace).

Sûreté de la source, relevée avant le portage : aucun `unsafe` ; aucun `unwrap` dans les parties
portées.

## 13. MTA-STS : modèle (sous-lot 7b)

`src/tls_policy.rs` est écrit pour Lyxal OS depuis la RFC 8461 (§3.1, §3.2, §3.3, §4.1), sur le
modèle de Mox (`mtasts/mtasts.go`, MIT) : aucune ligne de Mox ni de Stalwart n'est recopiée.
Écarts voulus au modèle :

* `max_age` au-delà de 31 557 600 s refuse la politique (Mox la borne) ;
* 32 motifs `mx` au plus et fichier de 64 Kio au plus (bornes de Lyxal) ;
* `mode` et `version` sensibles à la casse, comme la grammaire de la RFC ; LF seul accepté en
  fin de ligne (la RFC demande CRLF, des serveurs servent LF) ;
* un champ autre que `mx` répété : la première valeur est gardée.

Aucune dépendance nouvelle.

## 14. Rapports émis : écrits pour Lyxal (sous-lot 7c)

`src/report/write.rs` (documents XML DMARC et JSON TLS-RPT, message du rapport), l'écriture gzip
de `src/report/gzip.rs` et `tls_policy::discover_tlsrpt` sont écrits pour Lyxal OS depuis les
RFC 7489 (annexe C, §7.2), 8460 (§3, §4, §5) et 1952 : aucune ligne de Stalwart `smtp-report`
(dont l'écriture dépend de `flate2` et du reste de son serveur) n'est recopiée. Le DEFLATE est
celui de `miniz_oxide`, déjà utilisé par `extract` (sous-lot 9c). Aucune dépendance nouvelle.

## 15. Conformité du lot 7 : cas de Mox

`tests/mox_conformance.rs` transpose les cas des essais de Mox (commit figé `b32f0de`, MIT,
« Copyright 2021 Mechiel Lukkien », avis `LICENSES/MIT-Mox.txt`) qui portent sur une syntaxe de
ce crate : TXT `_mta-sts` et politiques MTA-STS (`mtasts/parse_test.go`, `mtasts_test.go`), TXT
`_smtp._tls` et rapports TLS SMTP (`tlsrpt/parse_test.go`), rapports DMARC agrégés
(`dmarcrpt/parse_test.go`). Les valeurs d'essai sont reprises, le code d'essai est écrit pour
Lyxal (Rust) ; le fichier porte l'origine et la licence. Les rapports réels de Mox lus par ces
cas sont copiés sans changement (§3). Les corrections de `src/tls_policy.rs` qui en découlent
sont écrites pour Lyxal depuis les RFC 8461 §3.1 et 8460 §3 (grammaires des enregistrements) et
la RFC 3986 (URI) : aucune ligne de Mox. Cas sans équivalent dans ce crate (lecture HTTPS des
politiques, DNS de DANE) : `lyxal_mail/tests/it/mox.rs` (`lyxal_mail/SOURCES.md` §3.12).

## 16. Anti-spam : portage de Stalwart `spam-filter` (sous-lot 11a)

`src/spam/` porte les analyses de Stalwart `spam-filter` (commit `3adead9`, copie triée, §2) et
le sous-ensemble du moteur d'expressions de `common` qu'emploient ses règles (option AGPL de la
double licence ; chaque fichier porte l'origine et ses écarts). Le jeu de règles et les listes
de `stalwartlabs/spam-filter` v3.0.8 sont **copiés sans modification** dans `src/spam/data/` et
embarqués dans le binaire (décision J2) ; la liste des domaines jetables vient de
`disposable-email-domains` (branche `gh-pages`, commit figé `2a4b519`). Les sources sont récupérées
dans `.sources/` par `scripts/sources/fetch_sources.sh spamfilter disposable st0155` (commits
vérifiés) ; seules les copies figées sont versées.

Écarts au fonctionnement de Stalwart, tous décidés au plan du lot 11 (§15) :

* **aucun `unsafe`**, aucune lecture réseau : les requêtes DNS (listes DNSBL, MX et adresse d'un
  domaine, nom guéri d'un homographe) deviennent des **questions bornées** remises à l'appelant
  (`Analysis::questions`, 512 au plus, 50 par sorte de liste), dont les réponses reviennent par
  `finish` (décision J27) ; une réponse hors de `127.0.0.0/8` est refusée et notée
  (`Tags::refused_dnsbl`) ; les listes DNSBL sont **désactivées par défaut** (décision J4) ;
* redirections des liens raccourcis **non suivies** (`resolve_redirect`, `http_get_header` non
  portés, décision J3) ;
* moteur d'expressions **fermé** (décision J25) : variables du filtre seulement, fonctions
  synchrones de la liste du profil Lyxal, `key_exists` lu dans les listes embarquées, `hash`
  (MD5, SHA-1, SHA-2 hors de `lyxal_crypto`), `matches`, captures, constantes nommées,
  variables système et fonctions asynchrones non reprises ; profondeur et longueur bornées ;
  programme compilé et optimiseur de sélection (`guard.rs`) remplacés par une évaluation directe ;
* règles écartées à la lecture faute de liste ou de service (`STWT_BLOCKED_DOMAIN`,
  `STWT_MSBL_EBL_EMAIL`, `STWT_PHISHED_OPEN`, `STWT_PHISHED_TANK`, `STWT_SURBL_HASHBL_DOMAIN` :
  empreintes et listes en ligne, décision J28) ; listes absentes lues comme vides ; liste des
  messageries gratuites (`stwt_free_domains`) vide par défaut et remplaçable par l'appelant ;
  `url_rewriters.txt`, `surbl-hashbl.txt` et `http_lists.toml` non embarqués ;
* une **seule passe** des règles (pas d'IA : `BeforeAi` et `AfterAi` confondus) ; avis d'un
  modèle de langage (`src/analysis/ai/`, propriétaire), DKIM2, ASN,
  pays, pyzor, mode d'apprentissage et score par destinataire **non portés** ;
* types de `mail-auth` (SPF, DKIM, ARC, DMARC, nom inverse) remplacés par ceux de
  `spam::input`, remplis par l'appelant ; domaines locaux tenus pour domaines de confiance
  (décision J26) ; date de réception remise par l'appelant ; piège à spam remis en indicateur ;
* **échéance** (`SpamInput::deadline`, vérifiée entre deux étapes et avant chaque règle,
  `Tags::timed_out`) et comparaison des destinataires deux à deux **bornée aux 100 premiers**
  (`MAX_SIMILAR_RECIPIENTS` : 20 000 destinataires coûtaient 26,7 s, 64 ms après la borne,
  décision J29) ; l'attente du DNS entre les deux temps n'entame pas l'échéance (temps
  restant gardé par `Analysis::new` et repris par `Analysis::finish`) ;
* corrections relevées à la relecture : adresse du client SMTP vérifiée par les listes DNS
  avant les adresses lues dans le message (budget commun de vérifications) ; domaine de
  l'auteur comparé à celui de l'enveloppe (`FROMTLD_EQ_ENV_FROMTLD`, `FORGED_SENDER`), à
  celui d'EHLO seulement pour un retour vide ; dimensions d'image bornées à 100 000 pixels,
  sans débordement d'entier.

Corpus : 18 des 25 fichiers de `tests/resources/smtp/antispam/` de Stalwart 0.15.5 (commit
`9aecfc1`) sont copiés et rejoués par `src/spam/tests/corpus.rs` (235 cas) ; quatre
(`classifier.ham`, `.spam` et `.test`, `classifier_features.test`) le sont par `src/spam/tests/classifier.rs` ; les trois autres
portent sur le découpage du HTML (`classifier_html`, API interne de Stalwart), le modèle de
langage (`llm.test`) et pyzor (`pyzor.test`), non portés.

**Classifieur** (sous-lot 11d), `src/spam/classifier/`, porté du commit `3adead9` (option AGPL ;
aucune partie `LicenseRef-SEL`) : `tokens.rs` de `spam-filter/src/modules/classifier.rs`
(`spam_collect_tokens`, `TokenBuilder`) et `nlp/src/tokenizers/stream.rs` ; `features.rs` de
`nlp/src/classifier/feature.rs` (`FhFeatureBuilder`) ; `ftrl.rs` de
`nlp/src/classifier/{ftrl,train,model,mod}.rs` ; mots vides de `nlp`. Écarts : empreinte `xxh3`
remplacée par une fonction à clé de l'appelant (décision J16) ; table simple seulement (ni
`Ccfh`, ni SGD, ni Adam) ; `rkyv` remplacé par un format écrit pour Lyxal, vérifié à la lecture ;
bigrammes à la place des dictionnaires chinois et japonais ; numéro d'AS non repris ; 10 000
jetons au plus.
Les 16 écarts restants sont listés un à un dans ce fichier d'essai (`DEVIATIONS`) avec leur
raison : liste jetable figée plus récente que celle de Stalwart (`domain.com` y figure,
`custom.disposable.org` fictif n'y figure pas), redirections non suivies et homographes guéris
(J3, J27), listes d'empreintes écartées (J28), pyzor non porté.

## 17. Syntaxe JMAP : écrite pour Lyxal (sous-lots 12b et 12c)

`src/jmap/` est écrit pour Lyxal OS d'après les RFC 8621, 9425, 9661 et 4865 (cœur : `lyxal_jmap`). Aucun fichier de Stalwart `jmap-proto` n'a été ouvert ni porté, les fichiers
`LicenseRef-SEL` (§2) pas davantage, et la bibliothèque `jmap-tools` de Stalwart n'est pas reprise.
Les essais rejouent les exemples de ces RFC ; l'algorithme de la RFC 8621 §4.1.4, un extrait de
code de la RFC, n'est transposé que dans les essais.

Le module se sert de deux éléments déjà dans le crate : les drapeaux d'IMAP (`imap::flag`, §6) et la
lecture MIME (`mime`, §3). Aucune dépendance nouvelle.
