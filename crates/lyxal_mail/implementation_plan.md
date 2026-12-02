# Plan d'implémentation — lot 9 du programme courrier : recherche plein texte, `SORT`, `THREAD`, POP3

**État : validé par le CTO** (`.agents/AGENTS.md` §3) : plan entier, toutes les recommandations
des questions Q1 à Q10 retenues (décisions R1 à R9, dont Q1 : jetons opaques par compte et
extension `HmacKey::seal` / `open` de `lyxal_crypto`, `FileKeys::seal_hmac_key` /
`open_hmac_key` de `lyxal_secrets`). Exécution par sous-lots (§7) : **9a, 9b, 9c, 9d et 9e réalisés** (README,
« État actuel : index plein texte » ; « Tri et fils (sous-lot 9d) » ; « État actuel :
`lyxal_mail::pop3` (sous-lot 9e) »).

**Décisions du CTO après 9a** (questions du rapport de 9a, recommandations retenues) :
1. Mot fréquent hors objectif : en 9b, les documents d'index sont lus sous la session système de
   l'hôte après un seul contrôle `fn::mail_can` du titulaire sur la boîte, et la session garde les
   ensembles trouvés d'une fenêtre à l'autre ; nouvelle mesure en 9f.
2. État de l'index compté à la demande (`fn::mail_search_status`), sans compteur sur
   `mail_account` ; plus de lecture par l'administrateur de l'installation.
3. `fn::mail_search_reindex` réservée au compte de service et à la session système.
4. Objectif de place sur disque fixé en 9f, après une mesure sur de vrais messages.

**9b réalisé** (1er décembre 2026 ; README, « État actuel : index plein texte », « Jetons,
indexation et recherche ») : `HmacKey::seal` / `open` (`lyxal_crypto`, contrat public étendu) et
`FileKeys::seal_hmac_key` / `open_hmac_key` (`lyxal_secrets`) ; `lyxal_mail_proto::text` (termes,
écrit sur le modèle de Stalwart `nlp` sans code repris) ; `lyxal_mail::search` (clés par compte
tirées par `OsRng`, jetons, étape index de la chaîne de remise, indexation au dépôt, worker
`mail.search_index`) ; recherche d'IMAP par l'index avec vérification des contenus pas encore
indexés ; section `[search]` de l'hôte. Décisions du CTO après 9a appliquées : contrôle
`fn::mail_can` du titulaire une fois (`fn::mail_search_scope`, au nom de l'utilisateur) avant
toute lecture, documents lus sous la session système (`fn::mail_search_text_resolve`, refusée à
toute autre identité ; preuve du contrôle exigée par le type Rust `SearchGrant`), ensembles
gardés par la session d'une fenêtre à l'autre (paramètre `texts` de `fn::mail_message_search`,
réécrite en place) ; essais du refus d'un non-titulaire (`recherche.test.surql`,
`tests/it/imap_index.rs`).

Mesures (`bench_mail_module.py --messages 100000 --fulltext-only --engine rocksdb`, machine
virtuelle de 4 cœurs partagée avec d'autres compilations, binaire 3.3.4, médiane / 95e centile
sur 3 répétitions, temps vus par le client, recherche de tout le dossier comme la session IMAP) :

| Mesure | 9a (lecture au nom du membre) | 9b (contrôle du membre, lecture sous la session système, ensembles gardés) |
| :--- | -: | -: |
| **Mot fréquent (50 003 trouvés, la moitié de la boîte)** | 6,6 / 6,7 s | **4,3 / 7,1 s** ; lecture de l'index seule, cache chaud : 1,8 à 1,9 s (objectif 2 s : **non tenu**, à 0,1 s près à chaud) |
| Mot fréquent et `\Seen` (3 fenêtres de 50 000) | 17,9 / 18,3 s | 10,2 / 10,2 s (ensembles lus une fois : 1,9 s ; 3 fenêtres : 8,3 s) |
| Mot fréquent et non `\Seen` (3 fenêtres) | — | 9,5 / 9,7 s |
| `NOT` mot rare (3 fenêtres) | 6,1 / 6,3 s | 6,1 / 6,4 s |
| Mot moyen (2 000 trouvés) | 218 / 256 ms | 176 / 188 ms |
| Mot rare (51 trouvés) | 32 / 34 ms | 71 / 79 ms (objectif 200 ms : tenu ; deux appels au lieu d'un) |
| Deux mots (moyen et rare) | 183 / 204 ms | 120 / 153 ms |
| Petit compte : mot fréquent (4 980) ; mot rare | 416 / 543 ms ; 21 / 23 ms | 247 / 428 ms ; 50 / 54 ms |
| Mot rare avec 1 000 contenus pas encore indexés | 93 / 94 ms | 85 / 128 ms (1 000 rendus à vérifier par la session) |
| Contrôle du titulaire (`fn::mail_search_scope`) | — | 9 à 27 ms |
| Écriture des jetons au chargement (lots de 32) ; d'un message (compte de service) | 4,7 ms par message ; 17,6 / 23,6 ms | 5,3 ms par message ; 24,6 / 75 ms (machine chargée) |
| Réservation de 32 ; de 500 (arriéré de 100 209) | 107 / 116 ms ; 878 / 949 ms | 99 / 117 ms ; 895 / 938 ms |
| Place sur disque après redémarrage et 60 s de repos | 674 Mio | 673 Mio |

Lecture : le contrôle unique et la lecture sous la session système retirent la règle de lecture
évaluée sur chaque document (4,8 s de 9a) ; reste le coût de l'index plein texte lui-même pour
50 000 documents et le passage de leurs listes de messages aux UID (1,8 à 1,9 s à chaud ; le
premier passage, cache froid, monte à 7 s). Garder les ensembles d'une fenêtre à l'autre fait
passer « mot fréquent et `\Seen` » de 17,9 à 10,2 s ; le reste est le parcours de 100 000
messages par fenêtres de 50 000 (2,7 s par fenêtre, comme `NOT` mot rare). Objectif de 2 s non
tenu : propositions dans le rapport (question au CTO).

Possibilités SurrealDB évaluées pour 9b (checklist §13 des standards) :

| Fonction de SurrealDB 3.3.4 | Décision |
| :--- | :--- |
| Recherche plein texte (`FULLTEXT`, analyseur `blank`, `@1,OR@`) | **utilisée** (9a) : seule structure inversée employée par le planificateur (un index sur tableau ne sert pas `CONTAINS`, plan §3.1) ; `search::score`, `search::highlight` **non retenus** (IMAP n'en a pas besoin ; 233 ms pour classer un mot moyen) |
| Analyseurs `snowball`, `ascii`, `lowercase`, `edgengram` | **non retenus** : ils travaillent sur du texte en clair ; découpage, racines et préfixes faits en Rust avant le HMAC (aucun mot lisible en base) |
| Index vectoriels `HNSW` | **non retenus** : aucune recherche par similarité au lot 9 ; des vecteurs d'un texte en divulgueraient le sens |
| Permissions par table (règle allégée de `mail_search_doc`) | **utilisées** pour toute lecture au nom d'un utilisateur ; contournées seulement par la session système de l'hôte après le contrôle du titulaire (décision du CTO : 4,8 s de règle évaluée sur 50 000 fiches) |
| `DEFINE ACCESS` / fonction « au nom du définisseur » | **non disponible** en 3.3.4 (une fonction s'exécute avec les droits de l'appelant) : d'où deux fonctions, contrôle au nom de l'utilisateur puis lecture sous la session système, et la preuve du contrôle tenue en Rust |
| Requêtes en direct (`LIVE SELECT`) sur `mail_search_doc` pour réveiller le worker | **non retenues** : la remise indexe elle-même ; le worker ne sert que le rattrapage et les échecs, relu toutes les 5 s au repos |
| `CHANGEFEED` (contenus à indexer) | **non retenu** : l'état `pending` et l'index `(state, version)` suffisent, avec bail et jeton de réservation ; un flux de changements ne saurait pas qui a réservé |
| Tables de relation (`TYPE RELATION`) document → messages | **non retenues** (9a) : la liste `messages` sur la fiche ramène un trouvé aux UID par une plage d'identifiants, sans `IN` ni parcours de relation |
| Champs calculés, vues (`AS SELECT`), séquences, compteurs | **non retenus** : l'état d'un compte est compté à la demande (décision du CTO après 9a) ; un compteur tenu se heurtait aux remises |
| Transactions | **utilisées** : réservation d'un lot en une écriture ; jetons écrits hors de la transaction de remise (R4) |
| Événements (`DEFINE EVENT`) | **utilisés** (9a) : document créé avec son contenu, liste `messages` tenue par les gardes ; aucun événement publié par l'indexation (I29) |

Points arrêtés plutôt que contournés (questions au CTO dans le rapport) : la destruction d'une
clé « fichiers » retirée suit l'avis du seul nettoyage de `lyxal_storage`, qui ne connaît pas les
clés de recherche scellées par elle ; aucun rescellement des clés de recherche n'est fait au 9b
(voir `ROADMAP.md`).

**9c réalisé** (2 décembre 2026 ; README de `lyxal_mail`, « État actuel : index plein texte »,
« Pièces jointes » ; README de `lyxal_mail_proto`, « Texte des pièces jointes » ; `SOURCES.md`
§8) : `lyxal_mail_proto::extract` porté de Stalwart `text-extract` (117 fichiers, 22 762 lignes,
aucune partie `LicenseRef-SEL` ; 111 fichiers portés), **sans `pdf/crypt`** (PDF chiffré refusé
par `Error::Encrypted`, compté), `flate2` remplacé par `miniz_oxide` (`extract::inflate`), échéance
par appel (`extract_until`) ; `lyxal_mail_proto::text::attachments` remplit le champ `a` (noms de
fichiers, documents lus, parties texte et HTML, messages joints) dans le budget de texte du
message, sous `AttachmentLimits` ; comptes `extracted { read, unread, unreadable }` rangés avec
les jetons ; `TEXT_VERSION` = 2 et réindexation des versions plus basses par le worker au repos ;
HTML de la lecture bornée du lot 8 (`mime::search`) ramené au texte ; section `[search]` de
l'hôte (`attachment_*`) ; six cibles de fuzzing `extract_*`. Aucune fonction SurrealQL, aucun
schéma ni code d'erreur nouveau : `extracted` (9a), `fn::mail_search_reindex` (9a) et son wrapper
Rust (`SearchReindexParams` / `SearchReindexResult`, prévus au §8.3) servent tels quels. Aucun
besoin nouveau de `lyxal_core` ni de `lyxal_crypto` (le déchiffrement PDF reste la question Q5,
non demandé).

Décisions du CTO après 9c (2 décembre 2026) : PDF chiffrés non lus pour l'instant (Q5 :
décision après les essais réels, d'après la mesure `search_pdf_encrypted`) ; pendant la
réindexation vers une version plus haute du découpage, la réponse `NO [LIMIT]` « Index under
construction » d'un compte de plus de 50 000 contenus est acceptée.

Décisions hors plan (option la plus prudente quand le plan laissait le choix) :

1. **Échéance des pièces jointes à 3 s** (`[search] attachment_seconds`, moins que le délai de
   5 s du découpage) : un document lent est coupé, texte rendu jusque-là et message `truncated`,
   au lieu d'un échec de tout le message (corps hors de l'index, trois essais puis `failed`).
2. **Noms de fichiers dans `a` pour toute pièce jointe** (le §4 ne les nommait que pour un PDF
   chiffré), **messages joints lus** (sujet, corps, pièces, de proche en proche), parties texte
   et HTML jointes lues sans `extract`, 64 pièces lues au plus par message.
3. **Réindexation par le worker au repos, sur chaque nœud** (lots de 1 000, contrôle toutes les
   10 minutes ensuite) au lieu d'un appel unique sous le bail d'installation au démarrage d'un
   hôte (§3.6.6) : l'appel est rejouable, et un nœud d'une version plus ancienne pendant une mise
   à jour progressive est rattrapé.
4. **Corpus d'essai écrit pour Lyxal** : les fichiers d'essai de Stalwart (mentions de
   `CREDITS.md`, §3) ne sont pas dans son dépôt au commit figé ; les documents de chaque format,
   les PDF chiffrés et les documents hostiles sont construits en mémoire par les essais. Mentions
   des projets tiers repris par Stalwart copiées (`LICENSES/text-extract-CREDITS.md`, texte
   d'Apache-2.0).
5. **Lecture des contenus pas encore indexés par la session IMAP hors de la boucle asynchrone**
   (`search::message_terms`, `spawn_blocking`) : elle lit maintenant les pièces jointes.
6. **Code mort de la source retiré** (régime zéro dette) : essais de Stalwart et accesseurs qui
   ne servaient qu'à eux, champ « propriétaire » des chaînes PDF (clé de déchiffrement), champs
   `id` et `rotate` d'une page.

Mesures (machine virtuelle de 4 cœurs partagée avec d'autres compilations) : PDF de 4 Mio
(1 200 pages, 3,4 Mio de texte) lu en 160 ms en médiane, 181 ms au pire (objectif ≤ 1 s pour
5 Mio : tenu) ; DOCX du même texte en 8 ms (essai `#[ignore]`
`measure_a_five_mebibyte_pdf_and_docx`, profil optimisé). Essais en profil de développement :
bombe XML de 32 Mio dans un DOCX de moins de 1 Mio arrêtée au budget de 2 Mio ; 64 Mio de zéros
d'un flux PDF arrêtés au budget ; 200 000 niveaux d'imbrication XML et RTF lus sans débordement
de pile ; échéance passée : lecture arrêtée. Fuzzing (60 s par cible, `cargo +nightly-2026-10-20
fuzz run`, contrôles de dépassement actifs) : aucun arrêt — `extract_pdf` 182 092 exécutions,
`extract_rtf` 865 177, `extract_zip` 530 458, `extract_ooxml` 292 321, `extract_odf` 529 843,
`extract_epub` 416 248. Banc `bench_mail_module.py` non relancé : aucune fonction ni aucun schéma
SurrealQL ne change au 9c (même index, mêmes requêtes ; seuls les documents portent plus de
jetons, effet à mesurer sur de vrais messages en 9f).

Possibilités SurrealDB évaluées pour 9c (checklist §13 des standards ; vérifiées sur le binaire
`surreal` 3.3.4 par le banc `tests/recherche.test.surql`, inchangé, et les essais Rust sur base) :

| Fonction de SurrealDB 3.3.4 | Décision |
| :--- | :--- |
| Recherche plein texte (`FULLTEXT`) | **utilisée** sans changement : les jetons du champ `a` vont dans le même document et le même index (`mail_search_terms`) que ceux du corps ; un second index sur un champ `attachment_terms` est **non retenu** (deux lectures par mot de `BODY` au lieu d'une ; `BODY` cherche `b` et `a` dans le même groupe de jetons) |
| Analyseurs (`snowball`, `ascii`…), `search::highlight` | **non retenus** : le texte d'une pièce jointe ne quitte jamais le processus en clair ; racines et découpage en Rust avant le HMAC |
| Objets imbriqués (`extracted { read, unread, unreadable }`) | **utilisés** (schéma du 9a) : compteurs d'une fiche, jamais cherchés ; une table des pièces jointes par contenu est **non retenue** (rien à indexer ni à joindre, une écriture de plus par message) |
| Champ `encrypted` dans `extracted` | **non retenu** : compte d'exploitation du nœud (`search_pdf_encrypted`), sans besoin de requête ; le contrat `extracted` du 9a reste fermé |
| Index vectoriels `HNSW` | **non retenus** : aucune recherche par similarité ; des vecteurs du texte d'un document en divulgueraient le sens |
| `CHANGEFEED`, `LIVE SELECT` (réindexation) | **non retenus** : `fn::mail_search_reindex` lit l'index `(state, version)` par lots ; un flux de changements ne dit pas quels documents sont d'une version plus basse |
| Événements, transactions | **inchangés** : aucune écriture nouvelle ; la réindexation remet des documents à `pending` en une écriture (fonction du 9a) |
| Tables de relation, séquences, vues, champs calculés | **non retenus** : rien à relier ni à compter de plus au 9c |


**9d réalisé** (2 décembre 2026 ; README de `lyxal_mail`, « Tri et fils (sous-lot 9d) » ; README
de `lyxal_mail_proto`, « Syntaxe IMAP » et « Lecture MIME » ; `SOURCES.md` §3) :
`lyxal_mail_proto` : `Command::Sort` / `Thread`, analyseurs `parser::sort` et `parser::thread`
(sur l'analyseur de `SEARCH` : `RETURN`, jeu de caractères exigé, critères et leurs bornes ;
18 critères de tri au plus), réponses `response::sort` (`* SORT`, `(MODSEQ n)`, `* ESEARCH` dans
l'ordre du tri) et `response::thread` (`* THREAD` en arbre, écrit sans récursion), algorithmes
`imap::thread` (`ORDEREDSUBJECT`, `REFERENCES`, `Threader`, `ThreadTree` libéré sans récursion,
budget de pas), clés `mime::SortKeys`, marque de réponse `ParsedMessage::reply`,
`ParsedMessage::sent_offset()` ; capacités `SORT`, `SORT=DISPLAY`, `ESORT`,
`THREAD=ORDEREDSUBJECT`, `THREAD=REFERENCES`. `lyxal_mail` : champs `sort_from`, `sort_to`,
`sort_cc`, `sort_display_from`, `sort_display_to`, `subject_reply`, `sent_offset` de
`mail_message` (`READONLY`), écrits par `fn::mail_message_create` et `fn::mail_delivery_commit`
(réécrites en place), recopiés par `fn::mail_message_copy` et `_move` ; projections `sort` et
`thread` de `fn::mail_message_list` (5 000 au plus, par UID seulement) ; feuilles `sent_before`
et `sent_since` de `fn::mail_message_search` au jour du fuseau de l'en-tête ; date d'`ENVELOPE`
dans ce fuseau ; session `imap::session::sort` ; réglages `imap.sort_max_messages` (200 000) et
`imap.thread_max_messages` (100 000), section `[imap]` de l'hôte. Aucune fonction publique,
aucun code d'erreur, aucun événement nouveau. Aucun besoin nouveau de `lyxal_core` ni de
`lyxal_crypto` : contrôles par `fn::validation_object_execute` (dépôt) et par les primitives
appelées directement avec `fn::validation_checks_report` (remise, décision P4).

Contrôles d'accès : la recherche de `SORT` et `THREAD` est celle de `SEARCH`
(`ImapSession::matching`) ; l'index plein texte n'est lu qu'après le contrôle unique
`fn::mail_search_scope` du titulaire et par le seul chemin `fn::mail_search_text_resolve`
(décisions du CTO après 9a) ; les clés sont lues au nom de l'utilisateur (`fn::mail_can` une
fois par appel, règle allégée par fiche). Bornes : `NO [LIMIT]` au-delà du nombre de messages
trouvés, de la mémoire réservée sur le budget du nœud, du délai de la recherche, ou du budget de
pas du calcul des fils ; jamais de résultat partiel.

Décisions hors plan (validées par le CTO le 2 décembre 2026) :

1. **Analyseurs écrits pour Lyxal sur le modèle de Stalwart** (§5.1 prévoyait un portage) : les
   ~190 lignes de `parser/sort.rs`, `parser/thread.rs` et `protocol/thread.rs` n'apportaient
   rien de plus que la grammaire, et leurs erreurs recopiaient l'entrée ; inscrit dans
   `SOURCES.md` §3 comme modèle.
2. **Champ `subject_reply`** (marque de réponse ou de transfert du sujet), absent de la liste du
   §5.2 : exigé par la RFC 5256 §2.2, étape 6 (réunion des fils par sujet). Sujet de base gardé
   tel que `mail-parser` le donne, vérifié contre la RFC 5256 §2.1 (`(fwd)`, `[…]`, `[fwd: …]`) ;
   il retire aussi les préfixes de réponse d'autres langues.
3. **Pas de fonction `fn::mail_sort_keys_check`** (§8.2) : les clés sont contrôlées dans le
   schéma de `fn::mail_message_create` et dans `fn::mail_delivery_item_check`, comme les autres
   champs de l'enveloppe.
4. **`sent_offset` gardé avec la date seulement** (ignoré sans `sent_at`) ; un décalage d'un jour
   ou plus n'est pas rangé (date lue en UTC).
5. **Clés lues par plage d'UID quand les trouvés sont denses** (la moitié au moins de la plage),
   par liste de 1 000 sinon (le §5.3 disait listes) : une lecture par plage coûte environ deux
   fois et demie moins (banc ci-dessous) ; projections limitées à 5 000 au lieu de 1 000.
6. **`ALL` seul sans parcours** : messages connus de la vue (les effacés entre-temps manquent aux
   projections et sont écartés).
7. **Sujet coupé à 256 caractères** dans les projections, premier `In-Reply-To` seulement
   (borne de mémoire ; au-delà, égalité départagée par la séquence).
8. **Dates de tri à la nanoseconde** (`ARRIVAL`, `DATE`) ; **`ORDEREDSUBJECT`** : messages sans
   sujet réunis en un fil (lecture littérale de la RFC) ; **`* SORT` sans `RETURN` même en
   IMAP4rev2** ; `MODSEQ` dans `* SORT` avec un critère `MODSEQ` (RFC 7162 §3.1.5).
9. **Bornes de réglage** : `sort_max_messages` de 100 à 2 000 000, `thread_max_messages` de 100
   à 1 000 000 ; budget de pas du contrôle des boucles : 1 000 000 + 256 par message.

Réponses du CTO aux questions du 9d (2 décembre 2026, recommandations retenues) : lecture des
clés de tri et des fils par une requête propre plus légère que `fn::mail_message_list`, faite au
sous-lot 9f puis remesurée sur la machine de référence ; `DISPLAYFROM` et `DISPLAYTO` comparés en
minuscules Unicode simples (pas la comparaison `i;unicode-casemap` complète de la RFC 5051)
jusqu'aux essais réels.

Mesures (`bench_mail_module.py --messages 100000 --sort-thread --repeat 3`, moteur en mémoire,
binaire 3.3.4, machine virtuelle de 4 cœurs partagée avec des compilations et des essais ;
médiane / 95e centile ; au nom du membre, comme la session IMAP) :

| Mesure | Résultat |
| :--- | -: |
| Projection `sort` de tout le dossier (100 plages de 1 000) : part de la base de `SORT (DATE) UTF-8 ALL` | 6,3 / 6,6 s |
| Projection `thread` de tout le dossier : part de la base de `THREAD=REFERENCES UTF-8 ALL` | 6,5 / 6,5 s |
| Projections d'un message sur trois (34 listes de 1 000 UID) | `sort` 5,1 / 5,3 s ; `thread` 5,4 / 5,6 s |
| Recherche d'un critère vrai pour tout le dossier (`UNFLAGGED`, fenêtres de 50 000) : première étape d'un `SORT` qui n'est pas `ALL` | 8,9 / 9,0 s |
| Pour comparaison : `ORDER BY sent_at` par SurrealDB, tout le dossier, membre / système | 2,9 / 1,3 s ; avec index `(mailbox, sent_at)` : 2,7 / 1,0 s |
| Tri en Rust de 200 000 messages (essai `#[ignore]` `measure_sort_of_200_000_messages`, profil optimisé) | `DATE` 50 / 84 ms ; `SUBJECT REVERSE SIZE` 119 / 235 ms ; `FROM REVERSE DATE` 118 / 130 ms (clés construites comprises) |
| Fils en Rust de 100 000 messages (`measure_threads_of_100_000_messages`, profil optimisé) | `REFERENCES` 160 / 183 ms, `ORDEREDSUBJECT` 74 / 75 ms ; mémoire comptée 12,5 Mio |

Lecture : objectifs du §9.4 (**`SORT` ≤ 3 s, `THREAD` ≤ 5 s** pour 100 000 messages) **non
tenus** sur cette machine : la lecture des clés coûte environ 63 µs par message par plage
(153 µs par liste), le calcul en Rust moins de 0,2 s. Une lecture directe de la même plage hors
de `fn::mail_message_list` coûte deux fois moins (26 ms au lieu de 55 ms pour 1 000, banc local),
et une table étroite des seules clés (31 ms au nom du système) n'y gagne presque rien : le coût
est celui de la fonction (contrôles, fenêtres) et de la règle de lecture, pas de la taille de la
fiche. Question au CTO dans le rapport.

Possibilités SurrealDB évaluées pour 9d (checklist §13 des standards ; vérifiées sur le binaire
`surreal` 3.3.4 par `tests/tri.test.surql`, le banc ci-dessus et des essais à la main) :

| Fonction de SurrealDB 3.3.4 | Décision |
| :--- | :--- |
| Index composés (`(mailbox, sent_at)`…) et `ORDER BY` | **non retenus** : l'index est bien employé (`IndexScan` au plan) mais le tri du dossier par SurrealDB reste à 2,7 s au nom du membre (règle de lecture sur chaque fiche) pour un seul critère ; neuf critères, `REVERSE` et départage par séquence demanderaient neuf index et un `ORDER BY` par combinaison, sur l'ensemble trouvé par la recherche (index plein texte compris) qu'aucun index ne connaît ; tri en Rust sur les clés lues (moins de 0,2 s) |
| Champs calculés (`COMPUTED`, `VALUE`) pour les clés | **non retenus** : règles de la RFC (première adresse, partie locale, coupe à 64 octets à une limite de caractère) écrites une fois en Rust (`lyxal_mail_proto`) ; un champ `COMPUTED` est recalculé à chaque lecture et « Computed fields cannot be indexed » (vérifié) ; clés rangées à l'inscription, `READONLY` |
| Vues (`DEFINE TABLE … AS SELECT`) ou table étroite des clés | **non retenues** : une écriture de plus par message (remise, copie, déplacement, effacement) pour un gain mesuré faible (table étroite : 31 ms contre 39 ms par 1 000 au nom du système) |
| Tables de relation (`TYPE RELATION`) pour les références des fils | **non retenues** : `THREAD` se calcule sur l'ensemble trouvé de chaque commande, `References` lues par la projection (50 dernières) ; le fil rangé de JMAP (M7) reste distinct |
| Recherche plein texte (`FULLTEXT`) | **utilisée** sans changement : `SORT` et `THREAD` passent par la recherche de `SEARCH` |
| Fonctions `string::slice`, `array::slice` (négatif), `time::unix` | **utilisées** : sujet coupé et 50 dernières références dans les projections ; `SENT*` au jour du fuseau de l'en-tête (`time::unix(sent_at) + sent_offset × 60`) |
| Permissions par table, `READONLY` | **utilisées** : projections au nom de l'utilisateur (refus d'un autre membre, de l'administrateur, d'une autre organisation : `tri.test.surql`) ; clés immuables |
| `LIVE SELECT`, `CHANGEFEED`, séquences, `HNSW`, événements nouveaux | **non retenus** : rien à suivre ni à compter ; aucune donnée publiée par un tri |
| Objets imbriqués (un objet `sort`) | **non retenu** : champs à plat nommés par le plan (§5.2), chacun borné par le schéma |

Essais : `tests/tri.test.surql` (17 assertions : clés rangées et refusées au dépôt et à la
remise, recopiées, immuables, projections, droits, `SENT*`), unitaires et d'intégration (README).
Oracle `imap-codec` : 0 désaccord, `SORT` et `THREAD` hors de sa portée (README de
`lyxal_mail_proto`). `imaptest` (scripts `sort`, `thread`, `esort`, `search-date`,
`fetch-envelope`) : en 9f.

**9e réalisé** (2 décembre 2026 ; README de `lyxal_mail`, « État actuel : `lyxal_mail::pop3`
(sous-lot 9e) » ; README de `lyxal_mail_proto`, « Syntaxe POP3 » ; `SOURCES.md` §9 de
`lyxal_mail_proto` et §3.7 de `lyxal_mail` ; README de l'hôte, §4 sexies) :
`lyxal_mail_proto::pop3` porté de Stalwart `pop3/src/protocol` (4 fichiers, 834 lignes ; copie du
dossier `crates/pop3` sans aucune partie propriétaire, `strip_sel.py --check` revérifié),
**`APOP` non porté** (décision R8) : récepteur de lignes bornées (`Receiver`), commandes,
réponses et codes de la RFC 3206, `CAPA` selon l'état, `UIDL` en `<UIDVALIDITY>.<UID>`, bourrage
des points en flux (`DotStuffer`) et filtre de `TOP` (`TopFilter`, écrit pour Lyxal) ; cible de
fuzzing `pop3_request`. `lyxal_mail::pop3` (session écrite sur le modèle de Stalwart et de la
session IMAP du lot 8 : `Pop3Handler`, `Pop3Services`, `Pop3Config`, traduction des erreurs code
par code, mesures) ; projection **`uid_size`** de `fn::mail_message_list` (réécrite en place) et
son wrapper `MailStore::message_list_sizes` (`MessageSizeRow`, `MessageSizePage`) ; section
`[pop3]` de l'hôte (`max_messages`, `mark_seen`, `max_connections_per_account`), écoutes `pop3`
servies, mesures sous `mail.pop3` ; authentificateur de l'hôte construit aussi pour une écoute
`pop3` seule. Aucune fonction publique, aucun code d'erreur, aucun événement, aucune table
nouvelle. Aucun besoin nouveau de `lyxal_core` (entrées de `fn::mail_message_list` par
`fn::validation_fields_execute`, liste de l'énumération `fields` étendue) ni de `lyxal_crypto`
(TLS par l'hôte, aucune primitive : `APOP` écarté).

Contrôles d'accès : toutes les lectures et écritures au nom de l'utilisateur (`fn::mail_can`
une fois par appel, règle allégée par fiche) ; `tests/pop3.test.surql` (projection lue par le
titulaire et le compte de service, refusée à un autre membre, à l'administrateur, à une autre
organisation ; `\Seen` et effacement refusés à un autre membre). Bornes : photographie de
`pop3.max_messages` messages au plus (les plus anciens au-delà), 13 octets par message réservés
sur le budget du nœud (total tenu à part de la réservation arrondie à 64 Kio), 256 Kio pendant un
envoi ; UID hors bornes ou désordonné, taille négative ou `UIDVALIDITY` hors bornes : refus net
(`-ERR [SYS/TEMP]`, compté), jamais une photographie partielle.

Décisions hors plan (validées par le CTO le 2 décembre 2026) :

1. **Projection `uid_size` distincte** au lieu de la taille ajoutée à la projection `uid` (§8.2) :
   `SELECT` d'IMAP garde des entiers (ni plus lourd ni plus lent, banc ci-dessous) ; mêmes
   bornes (50 000, par UID seulement).
2. **Effacement de `QUIT` en deux écritures par lot** : `\Deleted` posé par
   `fn::mail_message_flags_set`, puis `fn::mail_message_expunge` `{ mailbox, uids }` (qui n'efface
   que les `\Deleted`, plan §6.2) ; aucune fonction modifiée. Un échec entre les deux laisse des
   messages `\Deleted` visibles d'IMAP, rien n'est perdu ; la réponse est `-ERR [SYS/TEMP]`.
3. **`RETR`** : contenu ouvert (droits du titulaire) **avant** de poser `\Seen`, `\Seen` posé
   **avant** d'écrire la réponse (échec : `-ERR`, rien d'envoyé) ; un envoi interrompu ensuite
   laisse `\Seen` (comme `FETCH` d'IMAP). `+OK <n> octets` annonce la taille rangée, avant
   bourrage (Stalwart comptait les octets bourrés, message entier en mémoire).
4. **Message marqué par `DELE`** : refusé par `RETR`, `TOP`, `LIST n`, `UIDL n`, `DELE n` et exclu
   de `STAT` et des listes (RFC 1939 §5 ; Stalwart le servait encore).
5. **Lignes** : `CRLF` exigé (LF seul refusé, plus strict que Stalwart), 512 octets, `AUTH` et
   ligne SASL 1 088 (RFC 5034 §4) ; `PASS` prend tout le reste de la ligne (RFC 1939 §7) ; ligne
   vide ignorée ; trois lignes refusées d'affilée avant l'authentification, dix après, ferment la
   session (comme les `BAD` d'IMAP ; le plan ne bornait que les échecs d'authentification).
6. **Codes de réponse** : identifiants refusés, mot de passe sans permission, échange SASL
   illisible : `-ERR [AUTH]`, comptés pour la fermeture au troisième ; mécanisme inconnu et
   annulation `*` non comptés ; adresse bloquée par `lyxal_auth` : `-ERR [SYS/TEMP]` puis
   fermeture ; compte désactivé ou en suppression : `-ERR [SYS/PERM]` ; plafond du compte :
   `-ERR [IN-USE]` puis fermeture (comme `NO [LIMIT]` puis `* BYE` d'IMAP).
7. **`CAPA`** sans `EXPIRE` ni `IMPLEMENTATION` (aucune promesse de conservation, aucun nom de
   logiciel), avec `AUTH-RESP-CODE` ; bannière sans nom de logiciel ni horodatage ; `UTF8`
   annoncé sans le paramètre `USER`, accepté dans l'état d'autorisation seulement (RFC 6856 §2),
   messages servis tels qu'ils sont rangés avec ou sans `UTF8` (aucune conversion vers ASCII).
8. **Délai** : celui de l'écoute (600 s) avant et après l'authentification, sans délai propre
   avant l'authentification (le plan ne nommait que celui-ci) ; délai et arrêt du nœud : `-ERR`
   puis fermeture, sans effacement.
9. **Réglages** : bornes `max_messages` de 1 000 à 1 000 000, `max_connections_per_account` de
   1 à 1 000 ; échecs d'authentification (3) et essais d'une écriture (5) fixes, non réglables
   (le plan ne nomme que trois réglages) ; boîte coupée à `pop3.max_messages` : journal et
   mesure `mailboxes_truncated`, rien n'est dit au logiciel.

Réponses du CTO aux questions du 9e (2 décembre 2026, recommandations retenues) : objectif
`STAT` ≤ 2 s traité au sous-lot 9f avec la lecture plus légère prévue pour le tri du 9d, puis
remesuré sur la machine de référence ; effacement de `QUIT` en deux écritures par lot gardé
(contrat de `fn::mail_message_expunge` inchangé) ; `CRLF` strict gardé, à confirmer aux essais
avec de vrais logiciels.

Mesures (`bench_mail_module.py --pop3 --messages 50000 --repeat 3`, moteur en mémoire, binaire
3.3.4, machine virtuelle de 4 cœurs partagée avec des compilations ; médiane / 95e centile ; au
nom du membre, comme la session POP3) :

| Mesure | Résultat |
| :--- | -: |
| Photographie de 50 000 messages, projection `uid_size` (une page de 50 000) | 2 055 / 2 138 ms |
| Pour comparaison : liste des UID de `SELECT` d'IMAP, projection `uid` (une page) | 1 553 / 1 766 ms |
| Fiche d'un message relue par `RETR` (projection `flags` d'un UID) | 25 / 30 ms |
| `\Seen` posé par `RETR` (`fn::mail_message_flags_set`, un UID) | 29 / 39 ms |

Lecture : rendre des objets `{ uid, size }` coûte un tiers de plus que des entiers (2,1 s contre
1,6 s) : d'où la projection distincte (décision 1), qui laisse `SELECT` d'IMAP inchangé. La part
de la base de `STAT` sur 50 000 messages (2,1 s, machine chargée par une compilation) dépasse
déjà de peu l'objectif de 2 s du §9.4 (**non tenu** ici) : à remesurer de bout en bout au sous-lot 9f sur la machine de
référence ; piste si l'objectif reste manqué : lecture sous la session système après un seul
contrôle `fn::mail_can` du titulaire, comme l'index plein texte (décision du CTO après 9a),
question posée au CTO.

Objectif du §9.4 (`STAT` d'une boîte de 50 000 messages ≤ 2 s ; `RETR` de 10 Kio p95 ≤ 60 ms) :
à mesurer de bout en bout au sous-lot 9f (photographie, `STAT` et `RETR` d'un message chiffré par
une vraie session).

Possibilités SurrealDB évaluées pour 9e (checklist §13 des standards ; vérifiées sur le binaire
`surreal` 3.3.4 par `tests/pop3.test.surql`, le banc ci-dessus et les essais Rust sur base) :

| Fonction de SurrealDB 3.3.4 | Décision |
| :--- | :--- |
| Lecture par plages d'identifiants (`fn::mail_message_uid_page`) | **utilisée** : la photographie lit `uid` et `size` par la plage `(dossier, UID)` des clés, comme `SELECT` d'IMAP ; seules les fiches de la plage sont parcourues, règle de lecture comprise |
| Projection `uid` étendue de la taille | **non retenue** (projection `uid_size` distincte) : `SELECT VALUE uid` rend des entiers, `SELECT uid, size` des objets ; voir le banc |
| Champ calculé ou vue (`DEFINE TABLE … AS SELECT`) des tailles par dossier | **non retenu** : une écriture de plus à chaque remise, copie, déplacement et effacement, pour une lecture faite une fois par session POP3 |
| `LIVE SELECT` pendant la session | **non retenu** : POP3 travaille sur une photographie (RFC 1939) ; aucun changement n'est annoncé pendant la session |
| Verrou de la boîte (fiche de verrou, transaction longue) | **non retenu** (plan §6.2) : cohabitation avec IMAP, photographie et effacement par UID |
| Transactions | **utilisées** par les fonctions existantes : `\Deleted` et effacement d'un lot de 500 chacun dans sa transaction, rejoués sur conflit (`ConflictReplay`) ; un `QUIT` entier en une transaction est **non retenu** (lots de 500 imposés par les fonctions, transaction de taille non bornée sinon) |
| Permissions par table, `fn::mail_can` | **utilisées** sans changement : projection et écritures au nom de l'utilisateur (`pop3.test.surql`) |
| Événements, `CHANGEFEED`, séquences, `HNSW`, plein texte, tables de relation | **non retenus** : rien à publier (lire et effacer par POP3 passe par les gardes existantes), ni à suivre, ni à chercher |

Essais : `tests/pop3.test.surql` (10 assertions), unitaires et d'intégration (README de
`lyxal_mail`, de `lyxal_mail_proto` et de l'hôte) ; fuzzing `pop3_request` (60 s, `cargo +nightly-2026-10-20 fuzz run` : 436 163 exécutions, aucun arrêt). Dialogues avec
`poplib` et `fetchmail` : en 9f (aucun oracle POP3 indépendant dans le dépôt).

Ce plan sera
supprimé après l'exécution du lot (§0.3, point 4) ; son texte restera dans l'historique Git.

Crates touchés : `lyxal_mail` et `lyxal_mail_proto` (`AGPL-3.0-only`), l'hôte
`apps/lyxal-groupware` (AGPL) ; et, si le CTO retient la question Q1, `lyxal_crypto` et
`lyxal_secrets` (licence permissive, **code Lyxal seulement**, aucun code porté). Aucun paquet
permissif ne dépend d'un paquet AGPL (`scripts/ci/check_agpl_isolation.py`). `lyxal-server` et
`lyxal_booking/` ne sont pas touchés.

Références : programme courrier (`implementation_plan.md` à la racine, lot 9, décisions F1 à F5,
P1 à P15, C5, C7) ; feuilles de route de [`lyxal_mail`](ROADMAP.md) et de
[`lyxal_mail_proto`](../lyxal_mail_proto/ROADMAP.md) ; mesures du lot 0
([`RECHERCHE_SOURCES.md`](RECHERCHE_SOURCES.md), « Mesures SurrealDB ») ; état du lot 8
([`README.md`](README.md), « `lyxal_mail::login` et `lyxal_mail::imap` ») ; Stalwart 1.1.1 au
commit figé `3adead91f3c87e7415b58c9ed8e6ec05a5dda521` (copie triée par
`scripts/sources/strip_sel.py`).

---

## 1. Périmètre

La feuille de route place dans le lot 9 :

| Élément | Lot 9 ? | Source |
| :--- | :-: | :--- |
| Texte des pièces jointes (PDF, Office, OpenDocument, EPUB, RTF, HTML) | oui | Stalwart `text-extract` (porté) |
| Index plein texte, qui remplace la lecture bornée du texte d'IMAP | oui | étude §3 ; Stalwart `store/search` (modèle) |
| `SORT`, `THREAD` (`ORDEREDSUBJECT`, `REFERENCES`), `ESORT` | oui | RFC 5256, 5267, 5957 ; syntaxe de Stalwart `imap-proto` |
| POP3 (ports 110 et 995) | oui (« recherche et POP3 ») | Stalwart `pop3` (porté) |
| ManageSieve | **non** : lot 10, avec Sieve (feuille de route, lot 10) | — |

ManageSieve reste au lot 10 : sans interprète Sieve, un serveur ManageSieve ne pourrait que
ranger des scripts jamais exécutés. Les écoutes `managesieve` gardent leur refus poli.

Hors lot : `CONTEXT=SEARCH` / `CONTEXT=SORT` (mises à jour continues d'un résultat, RFC 5267 §4,
§5 : coût d'état par session sans usage connu des logiciels visés), `PARTIAL` (RFC 9394),
`THREAD=REFS`, `I18NLEVEL`, recherche floue (`FUZZY`, RFC 6203), recherche JMAP et
`SearchSnippet` (lot 12, qui s'appuiera sur cet index), anti-spam (lot 11), chiffrement de
niveau B (lot 12 bis).

---

## 2. Ce qui existe, ce qui manque

### 2.1. Recherche d'IMAP (lot 8)

| Critère | Aujourd'hui | Limite |
| :--- | :--- | :--- |
| Drapeaux, mots-clés, tailles, dates, `MODSEQ`, `EMAILID`, `THREADID`, `UID` | `fn::mail_message_search` en SurrealQL : programme postfixe évalué fenêtre par fenêtre (1 000 à 50 000 messages par appel, 5 000 000 d'évaluations au plus) | coût proportionnel au dossier ; `\Seen` et `\Deleted` seuls lus par index (8e) |
| `FROM`, `TO`, `CC`, `BCC`, `SUBJECT`, `HEADER` d'un champ de l'enveloppe | sous-chaîne sans casse dans l'enveloppe rangée en clair, même parcours | `SEARCH FROM "x"` : 15,1 s sur 100 000 messages de bout en bout (objectif 10 s **non tenu**) |
| `BODY`, `TEXT`, `HEADER` d'un autre champ | programme « relâché » qui rend les candidats, puis lecture par plage du fichier chiffré de chaque candidat et comparaison en Rust (`lyxal_mail_proto::mime::search`) | au-delà de `imap.search_content_max_messages` (2 000) ou `imap.search_content_max_bytes` (256 Mio) candidats : `NO [LIMIT]` sans rien lire ; pièces jointes jamais lues ; HTML cherché balises comprises |
| Bornes générales | `imap.search_max_messages` (500 000), `imap.search_timeout_seconds` (30 s) ; jamais de résultat partiel | — |

`SEARCH BODY "facture"` dans une boîte de réception de 50 000 messages échoue donc aujourd'hui
(`NO [LIMIT]`) : c'est le premier manque du lot.

### 2.2. Ce que le modèle range déjà

* `mail_message` : sujet de base (`base_subject`, RFC 5256 §2.1 selon `mail-parser`),
  `Message-ID`, enveloppe complète en clair (`in_reply_to`, `references`, adresses, sujet),
  date de `Date` ramenée en UTC (`sent_at`), date interne, taille, fil (`thread`, UUID fixé à
  l'inscription, jamais fusionné, décision M7) ; index `(account, thread)`,
  `(account, message_id)`, `(content)`.
* `lyxal_mail_proto::mime` : `ThreadKeys` (Message-ID et ancêtres du plus proche au plus
  lointain), `base_subject`, `SearchableMessage` (texte des parties `text/*`, en-têtes bruts et
  décodés).
* Chaîne de remise : étape **index** posée et vide (`delivery/pipeline.rs`, `IndexStage`),
  entre les filtres et le chiffrement (ordre du niveau B réservé : « antivirus → anti-spam →
  filtres → index → chiffrement »).
* Contenu d'un message : un fichier `.eml` par compte (`mail_content`, décision M14), chiffré
  au repos par `lyxal_storage` (une `StreamKey` par fichier scellée par la clé « fichiers » de
  l'organisation, `lyxal_secrets`). **Rien du corps n'est en clair dans la base** (décision M8).
* Hôte : `[[listeners]]` accepte déjà `protocol = "pop3"` (ports 110 en `starttls`, 995 en
  `implicit`, ALPN `pop3`, délai d'inactivité 600 s, ligne de refus `-ERR`) ; `lyxal_auth`
  connaît le protocole `pop3` des mots de passe d'application (`AppProtocol::Pop3`). La session
  manque : refus poli « service indisponible ».

### 2.3. Ce qui manque

1. Un index plein texte de tout le texte (en-têtes, corps, pièces jointes), partagé par les
   nœuds, qui garde la promesse du chiffrement au repos.
2. L'extraction du texte des pièces jointes.
3. `SORT`, `ESORT`, `SORT=DISPLAY`, `THREAD=ORDEREDSUBJECT`, `THREAD=REFERENCES` (non annoncés :
   32 scripts d'`imaptest` sautés au lot 8, dont ceux de `SORT`, `THREAD` et `ESORT`).
4. La session POP3.
5. Deux écarts relevés par `imaptest` au lot 8 touchent la recherche et le tri par date :
   `SENTBEFORE` / `SENTON` / `SENTSINCE` comparés au jour UTC et date d'`ENVELOPE` réécrite en
   UTC. `SORT DATE` en dépend aussi. Ce plan propose de les corriger ici (§5.2, question Q6).

---

## 3. Recherche plein texte : étude

### 3.1. Ce que SurrealDB 3.3.4 offre (vérifié sur le binaire `surreal` 3.3.4)

* `DEFINE ANALYZER` : découpeurs `blank`, `class`, `camel`, `punct` ; filtres `lowercase`,
  `uppercase`, `ascii` (accents retirés), `snowball(<langue>)` (racinisation), `ngram`,
  `edgengram` (préfixes), `mapper` ; `FUNCTION fn::…` qui prépare le texte avant découpage.
  **Une seule langue par analyseur** : un texte mêlé ou d'une autre langue est mal racinisé.
* `DEFINE INDEX … FIELDS <un champ> FULLTEXT ANALYZER … BM25 [HIGHLIGHTS]` (un index par champ,
  construit avec `CONCURRENTLY` sur une table déjà pleine, sinon échec sur RocksDB : lot 0).
* Opérateurs `@@`, `@n@`, `@n,AND@`, `@n,OR@` ; fonctions `search::score`, `search::highlight`,
  `search::offsets`. Essayé : surlignage juste, `OR` et `AND` justes, racinisation française
  (« factures » trouve « facture »).
* **Index global à la table** : aucune partition par organisation ou par compte. Le plan d'un
  mot combiné à un compte est `FullTextScan` (tous les documents du mot) puis `Filter` sur le
  compte, puis tri (`SortTopKByKey`). Dans une fonction, `LIMIT` n'est pas poussé dans le
  parcours (constat du lot 8) et la permission de la table est évaluée sur chaque ligne lue.
* **Un index ordinaire sur un tableau n'est pas employé par `CONTAINS` ni `CONTAINSALL`**
  (`EXPLAIN` : `TableScan`) : un index inversé « fait main » en tableau de jetons ne marche pas ;
  `FULLTEXT` est la seule structure inversée utilisable.

### 3.2. Mesures (1er décembre 2026)

Machine virtuelle de développement à 4 cœurs partagés, binaire `surreal` 3.3.4, moteur RocksDB
(réglages par défaut), client Python HTTP `/sql` sur la même machine, session ouverte une fois.
Corpus synthétique : 100 000 messages de 250 mots (232 Mio de texte, environ 2,4 Kio par
message ; vocabulaire de 40 000 mots tiré selon une loi de Zipf), 20 comptes dont un « gros »
(49 912 messages) et un « petit » (2 553). Deux variantes dans deux tables de la même base :

* **clair** : champ `body` en clair, analyseur `blank,class,punct` + `lowercase,ascii,
  snowball(french)`, `BM25 HIGHLIGHTS`, index `(acc, at)` ;
* **opaque** : champ `terms` = jetons opaques par compte (§3.5 : HMAC-SHA256 de
  `compte‖mot` sous une clé, tronqué à 80 bits, base32, 16 caractères), analyseur `blank` seul,
  `BM25`, index `(acc, at)` ; la requête cherche le jeton du compte, sans filtre de compte.

Médiane / maximum de 7 répétitions (5 pour « tous »), en millisecondes, temps vu par le client.
Banc écrit hors dépôt pour ce plan (aucun code applicatif) ; il sera repris dans
`scripts/bench/mailbox/` au sous-lot 9a avec le schéma réel.

| Mesure | Clair | Opaque |
| :--- | -: | -: |
| Chargement de 100 000 messages par transactions de 100 (s) | 168 | 311 |
| Insertion d'un message, index en place (médiane / 95e centile) | 4,8 / 6,7 | 5,0 / 17,2 |
| Suppression d'un message | 5,7 | 5,7 |
| Mot fréquent, gros compte, 50 premiers | 3,2 / 6,7 | 3,6 / 3,9 |
| Mot fréquent, gros compte, **50 plus récents** (tri par date) | 743 / 1 013 | 414 / 532 |
| Mot fréquent, **petit** compte, 50 premiers | 25,5 / 32,6 | **2,1 / 2,5** |
| Mot fréquent, petit compte, 50 plus récents | 732 / 772 | **24,4 / 34,0** |
| Mot fréquent, gros compte, **tous** (49 912 trouvés) | 818 / 877 | 424 / 482 |
| Mot fréquent, petit compte, tous (2 553 trouvés) | 45,1 / 46,1 | 23,5 / 30,8 |
| Mot moyen, petit compte, 50 plus récents | 57,7 / 111 | 3,4 / 4,4 |
| Mot rare, gros compte, 50 plus récents | 17,0 / 22,2 | 7,5 / 8,1 |
| Deux mots (moyen et rare), gros compte, tous | 4,9 / 6,3 | 2,4 / 2,7 |
| Surlignage de 20 résultats (`search::highlight`) | 4,5 / 4,7 | — |
| Tri BM25 de 20 résultats d'un mot moyen, gros compte | 233 / 258 | — |
| Place sur disque, 30 000 messages (70 Mio de texte), base d'une seule variante, avant compactage (Mio) | 1 245 | 1 222 |

Place sur disque de la base de 100 000 messages en deux tables (clair et opaque) : 11,4 Gio
avant tout compactage de RocksDB, pour 232 Mio de texte (le lot 0 avait déjà relevé ce
gonflement avant compactage). Pour situer : les mêmes 30 000 messages sans index occupent
145 Mio ; avec un index ordinaire sur un tableau de jetons, 598 Mio — index que `CONTAINS` et
`CONTAINSALL` n'emploient pas (`TableScan`, 468 ms pour un mot fréquent du petit compte, 522 ms
pour deux mots : écarté). La place réelle après compactage reste à mesurer (9a).

Passage d'un ensemble de contenus trouvés aux UID d'un dossier (moteur en mémoire, 100 000
messages, médiane en ms) :

| Méthode | 2 500 contenus | 20 000 contenus |
| :--- | -: | -: |
| `SELECT VALUE uid FROM m WHERE content IN $contenus AND mailbox = $d` (index `(content)` défini) | 85,5 | 376 |
| Liste des messages tenue sur la fiche du contenu, lue par liens (`$contenus.messages`) | 16,0 | 86,2 |
| Même liste, filtrée sur le dossier par le préfixe de l'identifiant du message | 25,0 | 156 |

`IN` sur une liste **n'emploie pas l'index** (`EXPLAIN` : `TableScan` de toute la table) : son
coût suit la table entière, donc toute l'installation. La liste des messages tenue sur la fiche
de recherche (§3.6.4) suit seulement le nombre de trouvés.

Ce que les mesures montrent :

1. **L'index de SurrealDB tient la recherche d'IMAP** : un mot rare ou deux mots se trouvent en
   2 à 8 ms ; tous les résultats d'un mot présent dans la moitié d'un compte de 50 000
   messages, en 0,4 à 0,8 s. C'est loin des 15 s de `SEARCH FROM` et du `NO [LIMIT]` d'aujourd'hui.
2. **Sans partition, un compte paie les messages des autres** : un mot fréquent coûte 25 à
   730 ms dans un petit compte en clair (le parcours lit le mot dans tous les comptes), contre 2 à
   34 ms en jetons par compte. Sur une installation de milliers de comptes, l'écart croît avec
   l'installation entière ; avec des jetons par compte, il ne dépend que du compte.
3. **Le tri par date d'un mot fréquent reste cher dans un gros compte** (0,4 à 0,7 s pour
   50 000 trouvés) : le plan lit tous les trouvés puis trie. Sans gravité pour IMAP (`SEARCH`
   rend tous les UID, `SORT` trie en Rust) ; à reprendre au lot 12 pour `Email/query`.
4. **Écriture** : 5 ms par message avec l'index, dont l'essentiel dans l'index ; le chargement
   opaque est 1,8 fois plus lent (vocabulaire par compte, donc 20 fois plus de termes distincts).
   L'indexation doit donc **sortir de la transaction de remise** (§3.6.4).
5. **BM25 et surlignage** fonctionnent mais coûtent (233 ms pour classer un mot moyen) ; IMAP
   n'en a pas besoin.

Non mesuré : vrais messages (corpus réel, pièces jointes, langues mêlées), plusieurs millions
de messages, serveur SurrealDB distant (`ws://`), lecture sous la session d'un membre (règle de
lecture par fiche : environ 13 µs par fiche lue, soit 0,65 s de plus pour 50 000 trouvés),
compactage. Le sous-lot 9a refait ces mesures avec le schéma réel (§9.4).

### 3.3. Ce que fait Stalwart

Stalwart 1.1.1 (`crates/store/src/search`, 4 364 lignes ; `crates/nlp`) tient **son propre
index** dans son magasin clé-valeur : texte découpé par langue détectée (`whatlang`),
racinisation (`rust-stemmers`), découpage propre du chinois et du japonais, termes réduits à une
empreinte de 64 bits **sans clé**, listes de documents en ensembles compressés (`roaring`) par
bloc de comptes, champs `From`, `To`, `Cc`, `Bcc`, `Subject`, `Body`, `Attachment`, `Headers` ;
documents de 1 Mio de texte au plus. Recherche booléenne (mot ou racine), sans sous-chaîne. Il
peut aussi déléguer à Elasticsearch, Meilisearch, PostgreSQL ou MySQL. Son `THREAD` regroupe par
identifiant de fil (celui de JMAP) et rend chaque fil comme une suite plate d'UID, sans l'arbre
de l'algorithme `REFERENCES` ; son `SORT` refuse `CC`.

Ce qu'en tirer : le découpage par langue et la racinisation (portés, §3.6.1) ; les champs ; la
borne de texte par document ; l'idée d'empreintes de termes — mais **avec une clé**, et rangées
dans un index que SurrealDB sait déjà tenir.

### 3.4. Options

| | A — Texte en clair, index de SurrealDB | **B — Jetons opaques par compte, index de SurrealDB** | C — Index propre (porté de Stalwart), listes chiffrées | D — Tantivy par compte dans `lyxal_storage` |
| :--- | :--- | :--- | :--- | :--- |
| Principe | Le texte extrait est rangé dans une table et indexé par un analyseur `snowball` | Rust découpe, normalise, racinise, puis remplace chaque mot par `HMAC(clé du compte, champ‖mot)` ; SurrealDB indexe ces jetons | Listes de documents par terme, en ensembles compressés, scellées et rangées en base ; moteur de requête en Rust | Un index Tantivy par compte, fichiers chiffrés en flux |
| Ce que la base contient | **Le texte lisible de tout le courrier** et ses positions | Des jetons sans signification, leur fréquence et leurs cooccurrences par compte | Des blocs chiffrés | Rien (fichiers chiffrés) |
| Promesse du chiffrement au repos (niveau A) | **perdue** pour la base et ses sauvegardes | gardée pour le texte ; fuite statistique limitée (§3.7) | gardée | gardée |
| Partition par compte | non (mesures : un compte paie les autres) | **oui** (jeton propre au compte) | oui | oui |
| Plusieurs nœuds sur une base | oui | oui | oui, mais écritures concurrentes d'un même bloc à arbitrer en transactions | non sans verrou par compte : écrivain unique Tantivy |
| Racinisation, langues | une langue par analyseur | en Rust, langue détectée par message | en Rust | en Rust |
| Préfixes | `edgengram` (place ×5) | jetons de préfixes, choisis par champ | à écrire | oui |
| Surlignage, classement | oui | non (fait en Rust sur le message relu, au lot 12) | non | oui |
| Code à écrire | faible | moyen (découpage et jetons en Rust, requêtes simples) | **fort** (4 400 lignes de Stalwart et un format de stockage à tenir) | fort, dépendance lourde, stockage aléatoire sur fichier chiffré |

### 3.5. Choix recommandé : B

**Index plein texte de SurrealDB sur des jetons opaques, propres à chaque compte, calculés en
Rust** (décision R1 proposée). C'est le seul choix qui garde à la fois :

* le chiffrement au repos du texte (aucun mot lisible dans la base ni dans ses sauvegardes) ;
* la partition par compte (le coût d'une recherche ne dépend que du compte) ;
* la base unique partagée par les nœuds, sans nouveau moteur de stockage ;
* un code borné, sans porter les 4 400 lignes de l'index de Stalwart.

### 3.6. Conception

#### 3.6.1. Découpage et normalisation (Rust, `lyxal_mail_proto::text`)

* Découpage en mots par les règles Unicode (`unicode-segmentation`, déjà dans l'arbre) ; chinois,
  japonais et coréen par **bigrammes de caractères** (sans dictionnaire : `jieba` et `lindera`
  de Stalwart pèsent plusieurs dizaines de Mio) ; adresses e-mail : adresse entière, partie
  locale, domaine et chacun de leurs mots.
* Normalisation : forme NFKD, marques diacritiques retirées, minuscules Unicode
  (`unicode-normalization`, déjà employé par `lyxal_mail`) ; mots de 1 à 64 caractères.
* Langue détectée par message (`whatlang`, MIT, **dépendance nouvelle**) ; racine de chaque mot
  par `rust-stemmers` (MIT, déjà dans l'arbre par SurrealDB) pour les 17 langues offertes ;
  repli sans racine. Portage depuis Stalwart `nlp` (`language/{detect,stemmer}.rs`,
  `tokenizers/{word,space}.rs`), inscrit dans `SOURCES.md`.
* Version du découpage (`TEXT_VERSION`, entier) : toute évolution qui change les jetons fait
  réindexer (§3.6.5).

#### 3.6.2. Champs et jetons

Un document par **contenu** (un fichier `.eml` d'un compte ; une copie ou un déplacement ne
réindexe rien). Jeton = `base32(HMAC-SHA256(clé de recherche du compte, champ ‖ 0x00 ‖ terme))`
tronqué à 80 bits (16 caractères ; risque de collision négligeable à l'échelle d'un compte,
environ 10⁻¹² pour un million de termes). Champs :

| Champ | Contenu | Termes | Critères servis |
| :- | :--- | :--- | :--- |
| `s` | sujet décodé | mots **et préfixes** (3 caractères et plus) | `SUBJECT` |
| `f`, `t`, `c`, `k` | `From`, `To`, `Cc`, `Bcc` : noms et adresses | mots et préfixes | `FROM`, `TO`, `CC`, `BCC` |
| `b` | texte des parties `text/*` (HTML ramené au texte par l'extracteur, §4) | mots et racines | `BODY` |
| `a` | texte des pièces jointes (§4) | mots et racines | `BODY` (comme Stalwart) |
| `h` | valeurs des autres en-têtes | mots | `HEADER <nom> <texte>` |
| `n` | noms des en-têtes présents | nom | `HEADER <nom> ""` (présence) |
| `x` | tout mot du message, une fois | mots et racines | `TEXT` |

Préfixes sur les seuls champs courts (sujet, adresses) : environ 50 à 80 jetons de plus par
message, contre 5 fois plus s'ils couvraient le corps (question Q3). Texte indexé borné à
1 Mio par message (corps et pièces jointes, comme Stalwart) ; au-delà, tronqué et noté.

**Sens des critères avec l'index** (rapprochement voulu de Stalwart et de Dovecot avec index, à
écrire dans le `README.md`) : `BODY`, `TEXT` et `HEADER` trouvent un message qui contient **tous
les mots** du texte cherché (ou leur racine), dans n'importe quel ordre ; `SUBJECT`, `FROM`,
`TO`, `CC`, `BCC` trouvent un message dont chaque mot cherché **commence** un mot du champ. La
sous-chaîne exacte de la RFC 9051 §6.4.4 (« dupo » au milieu de « jean.dupont ») n'est plus
garantie (question Q2).

#### 3.6.3. Clé de recherche

Une clé HMAC de 32 octets **par compte** (`HmacKey::generate`, `OsRng`), créée avec le premier
document du compte, **scellée** (`enc:v2`) par la clé « fichiers » de l'organisation
(`lyxal_secrets::FileKeys`) et rangée dans `mail_account.search_key` (lisible par le titulaire,
inutilisable sans la clé maîtresse de l'hôte). Une rotation de la clé « fichiers » ne fait que
**resceller** la clé de recherche (la maintenance de `lyxal_secrets` le fait déjà pour les clés
de fichiers) : aucune réindexation. Un compte supprimé emporte sa clé : ses jetons restants ne
signifient plus rien.

`FileKeys` ne scelle aujourd'hui qu'une `StreamKey`. Il faut lui ajouter le scellement d'une
`HmacKey` (`lyxal_crypto` : `HmacKey::seal` / `HmacKey::open` en `enc:v2`, comme `StreamKey` ;
`lyxal_secrets` : `FileKeys::seal_hmac_key` / `open_hmac_key`). **Extension de `lyxal_crypto` à
valider par le CTO** (§11.3), question Q1 ; repli sans extension en Q1.

Chaque nœud garde les clés ouvertes en mémoire (cache de 60 s, 1 024 comptes, sur le modèle du
cache des clés « fichiers »), `Zeroize` à l'éviction, jamais journalisées.

#### 3.6.4. Écriture de l'index

Table nouvelle `mail_search_doc` (schéma `20_mail_search_doc.surql`), **une fiche par contenu,
créée avec le contenu** (dans la transaction de `fn::mail_content_begin` et de
`fn::mail_delivery_begin`), d'identifiant `mail_search_doc:⟨<clé du contenu>⟩` :

* `tenant`, `account`, `owner` (recopiés, gardés), `content` (`record<mail_content>`,
  `REFERENCE ON DELETE CASCADE`) ;
* `messages` : identifiants des messages qui lisent ce contenu (`mail_message:⟨<clé du
  dossier>_<10^10 + UID>⟩`, qui portent le dossier et l'UID), tenus par les gardes de
  `mail_message` comme le compteur `refs` du contenu ; c'est par eux qu'un jeton trouvé devient
  un UID du dossier, sans `IN` (mesure §3.2) ;
* `state` (`pending`, `indexed`, `skipped`, `failed`), `version` (version du découpage),
  `terms` (chaîne de jetons séparés par des espaces, vide tant que `pending` ; 4 Mio au plus),
  `truncated`, `extracted` (pièces jointes lues, non lues, illisibles : compteurs),
  `attempts`, `lease_until`, `updated_at` ;
* index `mail_search_terms` sur `terms`, `FULLTEXT ANALYZER mail_search_opaque BM25` (analyseur
  `TOKENIZERS blank`, aucun filtre) ; index `(state, version)` pour le worker ;
* lecture par la **règle allégée** commune à `mail_message` (titulaire dans son organisation,
  ou compte de service), et non par `fn::mail_can` par fiche comme `mail_content` (360 µs par
  fiche) ; aucune écriture sauf par les gardes, le compte de service ou la session système.

Écriture des jetons :

1. **À la remise** (sous-lot 9b) : l'étape **index** de la chaîne calcule, une fois par
   message, les termes de chaque champ (le message en clair est déjà en mémoire) ; après
   l'inscription (hors de la transaction de remise, mesure §3.2 point 4), le service de remise
   écrit les jetons des comptes servis par `fn::mail_search_index_write` (lots de 32). Échec :
   la fiche reste `pending`.
2. **Worker d'indexation** `lyxal_mail:mail.search_index` (`LyxalWorker`, criticité
   `Optional`, un par nœud, réservation sous bail par lots de 32 comme la file d'envoi) : contenus
   `pending` ou d'une version ancienne, relus par plage du fichier chiffré, déchiffrés, extraits
   (§4) et indexés. Il sert les dépôts (`APPEND`, contrat public), les contenus des lots 4 à 8
   (rattrapage) et les échecs. Mémoire réservée sur le budget du nœud ; extraction dans
   `spawn_blocking` sous délai.
3. **Suppression** : un contenu retiré emporte sa fiche (`REFERENCE ON DELETE CASCADE`).

À vérifier en 9a : qu'une mise à jour de `messages` seul (copie, déplacement, effacement) ne
fasse pas recalculer l'index de `terms` par SurrealDB (sinon : `messages` dans une table voisine
`mail_search_ref` de même clé).

#### 3.6.5. Lecture

`fn::mail_message_search` reçoit une feuille `{ op: "text", terms: [[jeton, …], …] }` :
conjonction de disjonctions de jetons (un mot = sa forme et sa racine). La fonction :

1. lit les fiches du compte qui portent les jetons (`terms @1,AND@ …`, ou une requête par
   groupe puis intersection), **sous la session de l'utilisateur** (permissions complètes) ;
2. ramène ces fiches aux UID du dossier par leur liste `messages` (préfixe du dossier dans
   l'identifiant, UID lu dans la clé) ;
3. évalue le reste du programme sur ces seuls messages quand la feuille de texte est en
   conjonction de tête (cas courant), sinon comme un ensemble d'UID dans le parcours par
   fenêtres ;
4. rend aussi les UID du dossier dont la fiche n'est **pas encore indexée** (`pending`, version
   ancienne ; lus par l'index `(state, version)`) parmi les candidats : la session les cherche par la lecture bornée du
   lot 8 (repli gardé). Ainsi un message reçu il y a une seconde est trouvé, et la recherche ne
   rend jamais un résultat faux pendant le rattrapage. Au-delà des bornes du repli :
   `NO [LIMIT]` comme aujourd'hui, avec le texte `[UNAVAILABLE]` « index en construction ».

La session Rust calcule les jetons avec la clé du compte ; le texte cherché ne quitte jamais le
processus en clair (ni base, ni journal).

#### 3.6.6. Réindexation

`fn::mail_search_reindex` (`mail.installation.manage` ; compte de service) remet à `pending` les
contenus d'une version inférieure à la courante, par lots ; le worker les reprend. La version
courante est inscrite dans le binaire ; un hôte qui démarre avec une version plus haute le fait
pour toute la base (sous le bail d'installation, une fois). Débit à mesurer en 9b (objectif
§9.4).

### 3.7. Coût pour la confidentialité

Ce que voit quelqu'un qui lit la base ou une sauvegarde **sans** la clé maîtresse de l'hôte :

* comme aujourd'hui : enveloppes, sujets, adresses, dates, tailles, structure MIME (M8) ;
* **en plus** : pour chaque message, un ensemble de jetons opaques et sa taille ; les jetons
  d'un compte sont stables, donc il voit **quels messages d'un même compte partagent des mots**
  et la fréquence de chaque jeton dans le compte. Par analyse de fréquence, il peut deviner les
  mots les plus courants (articles, formules de politesse) ; les mots rares (noms, montants,
  numéros) restent hors de portée sans la clé. Rien n'est comparable d'un compte à l'autre (une
  clé par compte).

Ce qu'il ne voit pas : aucun mot du corps ni des pièces jointes, aucune position, aucun
extrait. Avec la clé maîtresse (vol de l'hôte et de sa configuration), il peut vérifier si un
mot qu'il devine figure dans un message — mais il peut alors aussi déchiffrer les messages : la
recherche n'ajoute rien à ce cas.

Comptes chiffrés de niveau B ou C (à venir) : aucun jeton n'est écrit (fiche en `state =
skipped`), seuls les critères de métadonnées restent servis (contrat déjà réservé par
`protection`).

---

## 4. Texte des pièces jointes

* **Portage** de Stalwart `crates/text-extract` (22 762 lignes : PDF, DOCX, XLSX, PPTX, ODT,
  ODS, ODP, EPUB, RTF, HTML) dans `lyxal_mail_proto::extract`, sans base ni réseau (décision R5
  proposée ; question Q4 sur l'emplacement). Inscrit dans `SOURCES.md` (`AGPL-3.0-only`,
  fichiers d'origine, écarts).
* **Écart obligatoire** : le module `pdf/crypt` de Stalwart importe `aws-lc-rs` et `md5`
  (déchiffrement des PDF protégés : RC4, AES-CBC, MD5, SHA-2), interdits hors de `lyxal_crypto`
  (§11.3, `scripts/ci/check_crypto_dependencies.py`). Il **n'est pas porté** : un PDF chiffré
  est noté « illisible » et seul son nom de fichier est indexé. Beaucoup de PDF portent un
  chiffrement à mot de passe utilisateur vide (droits d'impression) : leur texte serait perdu
  (question Q5).
* `flate2` (avec `zlib-rs`) de Stalwart remplacé par `miniz_oxide` (MIT / Apache-2.0 / Zlib,
  déjà dans l'arbre) pour ne pas ajouter de paquet ; `hashify`, `memchr`, `encoding_rs`,
  `mail-parser` déjà présents.
* Bornes (valeurs par défaut de Stalwart, réglables dans `[search]` de l'hôte) : 64 Mio lus par
  pièce, 64 Mio par partie d'archive, 256 Mio décompressés au total, 10 000 entrées et 10 000
  parties, 4 Mio de texte produit (ramené à 1 Mio indexé par message, §3.6.2), 2²⁰ objets PDF,
  profondeur RTF 256 ; délai de 5 s par message (ajout de Lyxal) ; au-delà, texte tronqué ou pièce notée illisible, jamais d'erreur de
  remise. Fuzzing : une cible par format (`fuzz/`), lancée 60 s à sa création, longuement au
  lot 21.
* Le HTML des parties `text/html` passe par le même extracteur (balises retirées) : corrige
  l'écart du lot 8 (« HTML cherché balises comprises »).

---

## 5. `SORT`, `THREAD`, `ESORT`

### 5.1. Syntaxe (`lyxal_mail_proto::imap`)

Portée de Stalwart `imap-proto` (`parser/sort.rs`, `parser/thread.rs`, `protocol/thread.rs`,
`Sort` et `Comparator` de `protocol/search.rs`), adaptée au récepteur et aux bornes du lot 8 :
`SORT [RETURN (…)] (critères) charset recherche`, `THREAD algorithme charset recherche`,
`UID SORT`, `UID THREAD`. Réponses `* SORT …`, `* ESEARCH` (rev2 ou `RETURN`) et `* THREAD`
**en arbre** (parenthèses imbriquées de la RFC 5256 §4, écrites pour Lyxal : Stalwart n'écrit
que des suites plates). Critères : `ARRIVAL`, `CC`, `DATE`, `FROM`, `SIZE`, `SUBJECT`, `TO`,
`DISPLAYFROM`, `DISPLAYTO` (RFC 5957), `REVERSE`. Oracle `imap-codec` étendu à ces réponses.

### 5.2. Clés de tri rangées

Lire l'enveloppe complète de 100 000 messages pour trier serait lent (même cause que `SEARCH
FROM`). `mail_message` reçoit, calculées à l'inscription par `lyxal_mail_proto` et recopiées par
copie et déplacement (rupture coordonnée du schéma, §0.3) :

| Champ | Valeur (RFC 5256 §3, RFC 5957) |
| :--- | :--- |
| `sort_from`, `sort_to`, `sort_cc` | partie locale (`addr-mailbox`) de la première adresse, en minuscules ASCII (`i;ascii-casemap`), 64 octets au plus |
| `sort_display_from`, `sort_display_to` | nom affiché de la première adresse, sinon l'adresse, minuscules Unicode, 64 octets au plus |
| `sent_offset` | décalage horaire de `Date` en minutes (−1 439 à 1 439) |

`SUBJECT` trie sur `base_subject` (déjà rangé ; contrôlé contre la RFC 5256 §2.1 : `(fwd)` en
fin, `[...]` en tête, point ouvert de la feuille de route de `lyxal_mail_proto`). `DATE` trie sur
`sent_at` et, à défaut, la date interne (RFC 5256 §3). `sent_offset` corrige aussi
`SENTBEFORE` / `SENTON` / `SENTSINCE` (jour dans le fuseau de l'en-tête) et la date
d'`ENVELOPE` (écarts `imaptest` du lot 8 ; question Q6).

### 5.3. Calcul

* `SORT` : recherche (comme `SEARCH`, index plein texte compris), puis lecture de la projection
  nouvelle `sort` de `fn::mail_message_list` (UID, date interne, `sent_at`, taille, sujet de
  base, clés de tri) par listes d'UID de 1 000, tri stable en Rust ; égalité départagée par le
  numéro de séquence (RFC 5256 §3). Bornes : `imap.sort_max_messages` (200 000) ; au-delà
  `NO [LIMIT]`.
* `THREAD=ORDEREDSUBJECT` et `THREAD=REFERENCES` : algorithmes de la RFC 5256 §2.1 et §2.2
  écrits pour Lyxal dans `lyxal_mail_proto::imap::thread` (pur, sans base ; essais sur les
  exemples de la RFC et ceux d'`imaptest`), sur la projection nouvelle `thread` (UID,
  `Message-ID`, `In-Reply-To`, `References` bornés aux 50 derniers, sujet de base, date).
  Indépendant du fil JMAP rangé (`thread`, M7), qui ne fusionne jamais : `THREADID` et `THREAD`
  peuvent donc différer, comme chez Dovecot. Bornes : `imap.thread_max_messages` (100 000),
  mémoire réservée sur le budget du nœud.
* `ESORT` (RFC 5267 §3) : `RETURN (MIN MAX COUNT ALL)` sur un résultat trié (`MIN` et `MAX` :
  premier et dernier dans l'ordre du tri) ; `SAVE` accepté et gardé en `$` (RFC 5182).
* Capacités annoncées après authentification : `SORT`, `SORT=DISPLAY`, `ESORT`,
  `THREAD=ORDEREDSUBJECT`, `THREAD=REFERENCES`.

---

## 6. POP3

### 6.1. Syntaxe (`lyxal_mail_proto::pop3`)

Portée de Stalwart `pop3/src/protocol` (requêtes, réponses, bourrage des points ; environ
800 lignes) : `USER`, `PASS`, `AUTH` (SASL commun, `PLAIN` seul), `STLS`, `CAPA`, `STAT`,
`LIST`, `UIDL`, `RETR`, `TOP`, `DELE`, `RSET`, `NOOP`, `QUIT`, `UTF8` (RFC 6856). **`APOP` non
porté** (MD5 hors de `lyxal_crypto` ; un mot de passe d'application haché ne peut pas servir
`APOP`). Lignes de 512 octets au plus (RFC 2449), fins de ligne `CRLF`, fuzzing
(`pop3_request`).

### 6.2. Session (`lyxal_mail::pop3`, servie par l'hôte)

* Écoutes `protocol = "pop3"` : 110 en `starttls`, 995 en `implicit` (`none` refusé comme pour
  IMAP). Authentification commune du lot 8 (`MailAuthenticator`, mot de passe d'application,
  permission `mail.mailbox.access`, protocole `pop3` du journal de `lyxal_auth`) ; avant TLS :
  `USER`, `PASS`, `AUTH` refusés (`-ERR [SYS/PERM]`), `CAPA` sans `USER` ni `SASL`.
* Boîte = dossier `INBOX` du compte, photographiée à l'ouverture (UID et tailles par la
  projection `uid` étendue de la taille, pages de 50 000 ; 100 000 messages au plus, borne
  `pop3.max_messages`, au-delà les plus anciens seuls). `UIDL` : `<UIDVALIDITY>.<UID>`, stable
  et unique (RFC 1939 §7). `LIST` : taille rangée (`CRLF`, avant bourrage).
* `RETR`, `TOP` : lecture en flux du contenu chiffré (lecture par plage du lot 8), points
  bourrés à la volée, mémoire bornée. `RETR` pose `\Seen` (comme Dovecot ; réglable,
  `pop3.mark_seen`, vrai par défaut).
* `DELE` marque en mémoire ; `QUIT` en état de transaction efface les marqués par
  `fn::mail_message_expunge` (`{ mailbox, uids }`, lots de 500, rejoués sur conflit) ; un
  message déjà effacé ailleurs est ignoré ; échec : `-ERR [SYS/TEMP]` et rien n'est perdu.
  Aucun verrou exclusif de la boîte, alors que la RFC 1939 (§3) en prévoit un à l'ouverture :
  écart voulu, comme Stalwart et le réglage par défaut de Dovecot (`pop3_lock_session = no`),
  pour qu'IMAP et POP3 cohabitent ; la photographie et l'effacement par UID suffisent.
* Limites : celles de l'écoute (§4 du README de l'hôte), 10 connexions par compte et par nœud,
  délai d'inactivité 600 s, trois erreurs d'authentification puis fermeture. Journal et mesures
  sur le modèle d'IMAP, sans adresse, ni compte, ni contenu.
* Section `[pop3]` de l'hôte : `max_messages`, `mark_seen`, `max_connections_per_account`.

---

## 7. Sous-lots

Chaque sous-lot est une PR qui compile, passe ses essais et met à jour `README.md`,
`ROADMAP.md` et `SOURCES.md`.

| Sous-lot | Contenu | Crates | Taille |
| :- | :--- | :--- | :-: |
| **9a — Socle SurrealQL de l'index** | Analyseur `mail_search_opaque`, table `mail_search_doc` créée avec chaque contenu et tenue par les gardes (`messages`), `search_key` de `mail_account` ; fonctions `fn::mail_search_key_get`, `_key_set`, `fn::mail_search_index_write`, `fn::mail_search_pending`, `fn::mail_search_reindex`, `fn::mail_search_status` ; feuille `text` de `fn::mail_message_search` (réécrite en place) ; banc `recherche.test.surql` ; banc de mesure `scripts/bench/mailbox` étendu (`--fulltext-body`, schéma réel, session d'un membre) | `lyxal_mail` | M |
| **9b — Jetons et indexation** | Si Q1 est retenue : `HmacKey::seal` / `open` (`lyxal_crypto`), `FileKeys::seal_hmac_key` / `open_hmac_key` (`lyxal_secrets`), en premier, PR séparée possible ; `lyxal_mail_proto::text` (découpage, normalisation, langue, racines ; porté de Stalwart `nlp`) ; `lyxal_mail::search` (clés de recherche et cache, calcul des jetons, étape **index** de la chaîne de remise, worker `mail.search_index`, rattrapage des contenus existants) ; recherche d'IMAP sur l'index avec repli borné pour les contenus non indexés ; section `[search]` de l'hôte | `lyxal_crypto`, `lyxal_secrets`, `lyxal_mail_proto`, `lyxal_mail`, hôte | L |
| **9c — Texte des pièces jointes** | `lyxal_mail_proto::extract` porté de `text-extract` sans `pdf/crypt`, `miniz_oxide` ; cibles de fuzzing ; branché dans 9b (champ `a`, HTML) ; corpus d'essai (fichiers d'essai de Stalwart sous AGPL, inscrits dans `SOURCES.md`) | `lyxal_mail_proto`, `lyxal_mail` | L |
| **9d — `SORT`, `THREAD`, `ESORT`** | Syntaxe et réponses ; clés de tri et `sent_offset` dans `mail_message` (schéma, gardes, copie, déplacement, remise, dépôt) ; projections `sort` et `thread` ; algorithmes de fil ; session ; correction de `SENT*` et d'`ENVELOPE` | `lyxal_mail_proto`, `lyxal_mail` | M |
| **9e — POP3** | Syntaxe portée ; session ; écoute servie par l'hôte ; essais | `lyxal_mail_proto`, `lyxal_mail`, hôte | M |
| **9f — Conformité, mesures, documentation** | `imaptest` (scripts `sort`, `thread`, `esort`, recherche), essais POP3 avec un client indépendant, mesures de bout en bout (§9.4), `README.md`, `ROADMAP.md`, `SOURCES.md` définitifs, suppression de ce plan | tous | S |

Ordre : 9a → 9b → 9c ; 9d et 9e indépendants, après 9a (9d touche le schéma de `mail_message`).

---

## 8. Contenu exigé par `AGENTS.md` §3

### 8.1. Fonctions de `lyxal_core` réutilisées

* Entrées des fonctions appelées souvent par `fn::validation_fields_execute` (comme au lot 8) :
  `fn::validation_record`, `fn::validation_array_length`, `fn::validation_max_serialized_length`,
  `fn::validation_integer`, `fn::validation_enum`, `fn::validation_language_code`,
  `fn::validation_string_length`, `fn::validation_regex` (jetons : `^[a-z2-7]{16}$`).
* Écritures du worker par lots (`fn::mail_search_index_write`) : primitives appelées
  directement et rapport par `fn::validation_checks_report` (forme réservée aux fonctions du
  worker appelées par lots, **sur décision du CTO** : décision R7 proposée, comme S12 au lot 5).
* Aucun besoin nouveau du Core : découpage, normalisation Unicode et calcul des jetons sont en
  Rust (protocole et cryptographie, §10 des standards). Rappel : le besoin d'une primitive NFC
  signalé au lot 8 reste ouvert.

### 8.2. Fonctions SurrealQL nouvelles ou réécrites (`$params: object`, `fn::result_ok` / `fn::error_result`, `COMMENT`)

| Fonction | Droit | Paramètres → résultat |
| :--- | :--- | :--- |
| `fn::mail_search_key_get` | titulaire, `mail.worker` | `{ account }` → `{ sealed, key_id }` (`NONE` si aucune clé) |
| `fn::mail_search_key_set` | `mail.worker` | `{ account, sealed, key_id }` → `{ sealed, key_id, created }` ; pose seulement si absente (deux nœuds : la première gagne, l'autre relit) |
| `fn::mail_search_index_write` | `mail.worker` | `{ items: [{ content, version, terms, truncated, extracted }] }` (1 à 32) → `{ written, skipped }` ; contenu absent ou déjà à une version plus haute : `skipped` ; écriture vérifiée (`MAIL_WRITE_FORBIDDEN`) |
| `fn::mail_search_pending` | `mail.worker` | `{ limit (1 à 500, 32 par défaut), version, lease_seconds }` → `{ items: [{ content, tenant, account, file, size, protection }] }` (réservation sous bail par `lease_until`, garde de la réservation) |
| `fn::mail_search_failed` | `mail.worker` | `{ items: [{ content, reason }] }` → `{ marked }` (`failed` après trois essais, `skipped` pour une protection autre que `platform`) |
| `fn::mail_search_reindex` | `mail.installation.manage`, `mail.worker` | `{ below_version, account?, limit }` → `{ marked, next }` |
| `fn::mail_search_status` | titulaire, `mail.domain.manage` (compteurs seulement) | `{ account }` → `{ indexed, pending, failed, skipped }` (compteurs tenus par les gardes) |
| `fn::mail_message_search` (réécrite) | titulaire | feuille `{ op: "text", terms: [[jeton…]…] }` en plus ; résultat `{ uids, scanned, next_uid, unindexed }` |
| `fn::mail_message_list` (étendue) | titulaire | projections `sort`, `thread` ; `size` dans la projection `uid` (POP3) |

Fonctions internes nouvelles : `fn::mail_search_contents` (contenus d'un compte qui portent les
jetons), `fn::mail_search_uids` (contenus → UID d'un dossier), `fn::mail_sort_keys_check`.
Gardes : fiche de recherche créée avec le contenu, `messages` et compteurs d'indexation du compte tenus par `fn::mail_counters_apply` ; clés de
tri immuables et recopiées par copie et déplacement ; `mail_search_doc` fermé à l'écriture
directe d'un utilisateur.

### 8.3. Types Rust (`lyxal_mail::models`, `#[derive(SurrealValue)]`, wrappers `store.call_fn`)

`SearchKeyGetParams` / `SearchKeyResult` ; `SearchKeySetParams` / `SearchKeyResult` ;
`SearchIndexWriteParams` (`items: Vec<SearchIndexItem>`) / `SearchIndexWriteResult` ;
`SearchPendingParams` / `SearchPendingResult` (`items: Vec<PendingSearchContent>`) ;
`SearchFailedParams` / `SearchFailedResult` ; `SearchReindexParams` / `SearchReindexResult` ;
`SearchStatusParams` / `SearchStatusResult` ; `SearchNode::Text { terms: Vec<Vec<SearchToken>> }`
(jeton : nouveau type, `Debug` sans valeur) et `MessageSearchResult.unindexed` ;
`MessageSortRow`, `MessageThreadRow` (projections). Côté proto : `text::Tokens`, `text::Field`,
`extract::{Extractor, Limits, Extraction}`, `imap::thread::{Algorithm, ThreadTree}`,
`pop3::{Command, Response}`. Clé : `SearchKey` (`HmacKey` enveloppée, `Debug` masqué
`[REDACTED]`, jamais `Serialize`).

### 8.4. Codes d'erreur nouveaux (master data, `error/messages/` et `error/comptes/`, fr / en)

| Code | Thème | Sens | À réessayer |
| :--- | :--- | :--- | :-: |
| `MAIL_SEARCH_KEY_NOT_FOUND` | comptes | aucune clé de recherche pour ce compte (le worker la crée) | non |
| `MAIL_SEARCH_KEY_EXISTS` | comptes | clé déjà posée (l'appelant relit) | non |
| `MAIL_SEARCH_INDEX_BUSY` | messages | contenu réservé par un autre nœud (bail en cours) | oui |
| `MAIL_SEARCH_VERSION_STALE` | messages | document d'une version plus basse que celle déjà rangée | non |

Codes réutilisés : `MAIL_INVALID_PARAMETERS`, `MAIL_PERMISSION_DENIED`, `MAIL_WRITE_FORBIDDEN`,
`MAIL_SEARCH_LIMIT`, `MAIL_MAILBOX_NOT_FOUND`, `MAIL_ACCOUNT_NOT_FOUND`. Côté IMAP et POP3,
traduction code par code (`imap::errors`, `pop3::errors`) ; code inattendu : `NO [SERVERBUG]` /
`-ERR [SYS/TEMP]` compté.

### 8.5. Besoins signalés au CTO

* **Cryptographie** (§11.3) : scellement d'une `HmacKey` en `enc:v2` dans `lyxal_crypto` et son
  passage par `FileKeys` (Q1). **Aucune** primitive de déchiffrement PDF (RC4, AES-CBC, MD5)
  n'est ajoutée sans décision (Q5).
* **Core** : aucun nouveau.
* **Dépendances nouvelles** : `whatlang` (MIT) ; `miniz_oxide` et `rust-stemmers` passent de
  l'arbre aux dépendances directes de `lyxal_mail_proto`. `cargo deny check licenses` à chaque
  sous-lot.

---

## 9. Essais

### 9.1. Banc SurrealQL (`tests/recherche.test.surql`, `scripts/ci/test_lyxal_modules.py`)

Chaque fonction nouvelle appelée sous : session système, compte de service, titulaire, autre
membre, administrateur, autre organisation. Cas : clé posée une fois (deux appels, deux nœuds
simulés) ; écriture d'un document (jetons valides, invalides, trop longs, 33 éléments, version
plus basse) ; document illisible par un autre membre et par l'administrateur (M11) ; recherche
d'un jeton présent, absent, partagé par deux comptes (jamais l'autre compte) ; conjonction et
disjonction ; texte combiné aux drapeaux, aux dates, aux UID ; `unindexed` juste pendant un
rattrapage ; suppression d'un contenu → document retiré ; copie et déplacement → aucun
document nouveau ; réindexation par version ; compteurs égaux au contenu réel ; écritures
directes refusées par les gardes ; écriture filtrée → `MAIL_WRITE_FORBIDDEN` ; clés de tri
recopiées et immuables ; projections `sort` et `thread`.

### 9.2. Essais Rust

* `lyxal_mail_proto` : découpage (langues latines, cyrillique, grec, arabe, chinois et japonais
  en bigrammes, adresses, mots composés, limites) ; normalisation (accents, ligatures, NFKD) ;
  jetons stables ; extraction (corpus de fichiers par format, fichiers tronqués, bombes de
  décompression, PDF chiffré noté illisible, bornes) ; `SORT` / `THREAD` / `ESORT` (lecture,
  écriture, exemples de la RFC 5256, arbres profonds, boucles de `References`) ; POP3 (chaque
  commande, bourrage des points, lignes trop longues) ; cibles de fuzzing nouvelles.
* `lyxal_mail` : remise → document écrit ; échec de l'écriture → `pending` puis repris par le
  worker ; deux workers sur une base (aucun contenu indexé deux fois au même moment) ; arrêt
  pendant un lot ; rattrapage de 10 000 contenus anciens ; `tests/it/imap_search.rs` étendu
  (chaque critère par l'index, préfixes, racines, pièces jointes, repli pour le non-indexé,
  aucun texte au journal) ; `tests/it/imap_sort.rs` (chaque clé, `REVERSE`, égalités, `ESORT`,
  `SAVE`, `UID`, bornes) ; `tests/it/imap_thread.rs` ; `tests/it/pop3.rs` (dialogues sur une
  vraie socket : TLS implicite et `STLS`, authentification, `UIDL` stable entre deux sessions,
  `RETR` d'un message chiffré de 25 Mio en mémoire bornée, `DELE` puis `QUIT`, `RSET`, effacement
  concurrent par IMAP).
* Hôte : écoutes `pop3` servies, section `[search]` et `[pop3]`, worker d'indexation inscrit,
  essai à deux hôtes étendu (document écrit par un nœud, trouvé par l'autre).

### 9.3. Conformité

* `scripts/conformance/imaptest.sh` (déjà utilisé au lot 8) : scripts `sort`, `thread`,
  `esort` et ceux de la recherche relancés ; cible : aucun échec nouveau hors écarts écrits
  (sens « mots » de `BODY` et `TEXT`, Q2). Charge de 10 clients avec `SEARCH` et `SORT` mêlés.
* POP3 : dialogues avec `poplib` de Python et `fetchmail` (outils extérieurs, hors CI, script
  `scripts/conformance/pop3.sh`).
* Oracle `imap-codec` : réponses `SORT`, `THREAD` relues.

### 9.4. Mesures (essais `#[ignore]` et banc de la base, à refaire sur la machine de référence)

| Mesure | Objectif proposé |
| :--- | :--- |
| `SEARCH BODY "<mot fréquent>"`, boîte de 100 000 messages réels indexés, session d'un membre | p95 ≤ 2 s |
| `SEARCH BODY "<mot rare>"`, même boîte | p95 ≤ 200 ms |
| `SEARCH FROM "x"` (index de préfixes) | p95 ≤ 500 ms (15,1 s aujourd'hui) |
| `SORT (DATE) UTF-8 ALL`, 100 000 messages | ≤ 3 s |
| `THREAD=REFERENCES UTF-8 ALL`, 100 000 messages | ≤ 5 s ; mémoire réservée mesurée |
| Indexation d'un message de 10 Kio à la remise (hors transaction) | p95 ≤ 15 ms ; débit de remise du lot 5 dégradé de 15 % au plus |
| Rattrapage par le worker | ≥ 100 messages de 10 Kio par seconde et par nœud |
| Extraction | PDF de 5 Mio ≤ 1 s ; aucun fichier du corpus de fuzzing au-delà du délai |
| Place de l'index | mesurée après compactage en 9a (avant compactage : environ 17 fois le texte au banc §3.2) ; objectif fixé par le CTO sur cette mesure |
| POP3 : `STAT` d'une boîte de 50 000 messages ; `RETR` de 10 Kio | ≤ 2 s ; p95 ≤ 60 ms |

---

## 10. Risques

| Risque | Effet | Parade |
| :--- | :--- | :--- |
| Sens de `BODY` et `TEXT` changé (mots au lieu de sous-chaînes) | un logiciel qui cherche un fragment de mot ne trouve plus | écrit dans le `README.md` ; préfixes sur les champs courts ; Q2 |
| Fuite statistique des jetons (§3.7) | mots courants devinables par analyse de fréquence d'un compte | clé par compte, aucun texte ; Q1 et choix documenté ; niveaux B et C pour qui en veut plus |
| Place de l'index sur RocksDB (11,4 Gio avant compactage pour 232 Mio de texte et deux index ; 1,2 Gio pour 70 Mio de texte et un index) | disque | mesure après compactage en 9a ; champ `x` et préfixes réglables ; Q3 |
| Écriture de l'index lente (5 ms par message) | débit de remise (objectif C5 déjà non tenu) | hors transaction de remise, worker ; mesure en 9b |
| Index plein texte de SurrealDB encore jeune (échec sans `CONCURRENTLY`, lot 0 ; tri lent) | régression, comportement à l'échelle inconnu | table créée vide ; banc à 1 000 000 de messages en 9a ; repli borné du lot 8 gardé |
| Mise à jour de `messages` d'une fiche (copie, déplacement, effacement) qui ferait recalculer l'index de `terms` | `MOVE` et `EXPUNGE` plus lents (déjà hors objectif au lot 8) | vérifié en 9a avant tout code Rust ; repli : table voisine `mail_search_ref` |
| Portage de 22 800 lignes d'extraction (formats complexes, entrées hostiles) | plantage, déni de service | bornes, `spawn_blocking` sous délai, budget mémoire, fuzzing par format, aucun `panic!` (`catch_unwind` interdit : bornes et `Result`) |
| PDF chiffrés illisibles | texte manquant | Q5 |
| Rattrapage d'une grande installation | charge pendant des heures | worker à débit réglable (`[search] index_rate`), priorité aux messages récents |
| `THREAD` et `THREADID` différents | surprise d'un logiciel | même chose chez Dovecot ; écrit dans le `README.md` |
| POP3 qui efface ce qu'IMAP lit | perte apparente pour l'utilisateur | comportement normal de POP3 ; `UIDL` stable ; aucun effacement sans `QUIT` |

---

## 11. Questions au CTO

**Réponse du CTO : toutes les recommandations sont retenues (Q1 à Q10), décisions R1 à R9 validées.**

| # | Question | Recommandation |
| :-: | :--- | :--- |
| **Q1** | Moteur et protection de l'index : (B) jetons opaques par compte dans l'index de SurrealDB, avec une clé de recherche par compte scellée par la clé « fichiers » — ce qui demande l'extension `HmacKey::seal` / `open` de `lyxal_crypto` et `FileKeys::seal_hmac_key` / `open_hmac_key` de `lyxal_secrets` ; ou (A) texte en clair, plus simple mais qui expose tout le courrier à qui lit la base ; ou (C) index propre porté de Stalwart. | **B avec l'extension.** Repli sans extension : la clé de recherche rangée comme secret ordinaire de `lyxal_mail` dans `lyxal_secrets` (`SecretsClient`, chemin `mail/search/<compte>`), au prix d'une lecture journalisée par compte et par nœud toutes les 60 s. |
| **Q2** | Accepter que `BODY`, `TEXT` et `HEADER` cherchent des **mots** (et racines), et `SUBJECT` / `FROM` / `TO` / `CC` / `BCC` des **débuts de mots**, au lieu de sous-chaînes (RFC 9051 §6.4.4) ? | **Oui**, comme Stalwart et Dovecot avec index. Variante possible : vérifier en plus la sous-chaîne exacte sur l'enveloppe en clair pour les critères d'en-têtes, quand les candidats sont peu nombreux (moins de 5 000). |
| **Q3** | Préfixes : sujet et adresses seulement, ou aussi le corps ? | **Sujet et adresses seulement** (place ×5 pour le corps). |
| **Q4** | Extraction des pièces jointes : module `lyxal_mail_proto::extract`, ou crate AGPL nouveau `lyxal_mail_extract` (22 800 lignes, temps de compilation, fuzzing séparé), à inscrire au §6 d'`AGENTS.md` ? | **Module de `lyxal_mail_proto`** : garde la liste des cinq crates du programme. |
| **Q5** | PDF chiffrés : ne pas lire (nom de fichier seul), ou ajouter à `lyxal_crypto` un déchiffrement PDF (RC4, AES-128/256-CBC, MD5, SHA-2 ; algorithmes anciens, **déchiffrement seulement**) dans un lot ultérieur ? | **Ne pas lire au lot 9** ; compter les PDF chiffrés rencontrés (mesure) et décider après les essais réels. |
| **Q6** | Corriger dans ce lot la date de `Date` (décalage horaire gardé : `sent_offset`) pour `SORT DATE`, `SENT*` et `ENVELOPE` (écarts `imaptest` du lot 8) ? | **Oui**, en 9d (même changement de schéma que les clés de tri). |
| **Q7** | Indexation à la remise hors transaction (document écrit après l'inscription, repli par le worker), ou dans la transaction de remise (cohérence immédiate, débit plus bas) ? | **Hors transaction**, avec le repli borné du lot 8 pour les contenus pas encore indexés. |
| **Q8** | POP3 : `RETR` pose-t-il `\Seen` ? | **Oui par défaut** (`pop3.mark_seen`), comme Dovecot. |
| **Q9** | `CONTEXT=SEARCH`, `CONTEXT=SORT` et `PARTIAL` : hors lot ? | **Hors lot** ; `PARTIAL` à revoir avec le webmail. |
| **Q10** | Contrôle allégé par `fn::validation_checks_report` pour `fn::mail_search_index_write` (fonction du worker appelée par lots, §5.7.8) ? | **Oui** (décision R7), comme `fn::mail_delivery_commit`. |

Décisions proposées (numérotées pour le suivi) : **R1** index de SurrealDB sur jetons opaques
par compte (Q1) ; **R2** clé de recherche par compte scellée par la clé « fichiers » (Q1) ;
**R3** sens « mots » et « débuts de mots » (Q2, Q3) ; **R4** indexation hors transaction avec
worker et repli borné (Q7) ; **R5** extraction portée dans `lyxal_mail_proto` sans
`pdf/crypt` (Q4, Q5) ; **R6** clés de tri et `sent_offset` rangés (Q6) ; **R7** contrôle
allégé des écritures par lots (Q10) ; **R8** POP3 sans `APOP`, `INBOX` seule, `\Seen` posé par
`RETR` (Q8) ; **R9** ManageSieve au lot 10.

---

## 12. Checklist (§13 des standards)

* [x] Responsabilité du module ; Core vérifié (validation, sanitize, security, utils) ; aucun
  besoin nouveau ; entrées par le moteur du Core.
* [x] Dépendances : aucune circulaire ; aucun paquet permissif vers un paquet AGPL
  (l'extension de `lyxal_crypto` / `lyxal_secrets` est du code Lyxal, sans dépendance vers
  `lyxal_mail`).
* [x] SurrealQL : `$params: object`, `fn::result_ok` / `fn::error_result`, `COMMENT`, 300 lignes
  au plus, écriture principale vérifiée, banc prévu.
* [x] Rust : `XxxParams` / `XxxResult`, `store.call_fn`, worker `LyxalWorker`, aucun `panic!`,
  aucun secret exposé (`SearchKey` masquée, texte cherché jamais journalisé).
* [x] Erreurs : quatre codes `MAIL_*` nouveaux en master data.
* [x] Événements : aucun nouveau (lire, chercher, indexer ne publie rien, décision I29).
* [x] Cryptographie : tout par `lyxal_crypto` ; extension signalée (Q1) ; `pdf/crypt` non porté
  (Q5) ; `APOP` non porté.
* [x] Zéro dette : schéma réécrit en place, `mail_message_search` réécrite, ce plan supprimé
  après le lot ; `ROADMAP.md` tenue.
* [x] Provenance : portages inscrits dans `SOURCES.md` (`nlp`, `text-extract`, `imap-proto`
  `sort` / `thread`, `pop3`), aucune partie `LicenseRef-SEL`.
* [x] **Validation explicite du CTO** (plan entier, Q1 à Q10, R1 à R9).
