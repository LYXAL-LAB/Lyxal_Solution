# Plan d'implémentation — programme courrier, agendas et contacts, lot 8 (IMAP)

Plan détaillé du lot 8 du programme courrier, agendas et contacts (`implementation_plan.md` à la
racine, §4, §5 ligne « 8. IMAP », décisions **P2** à **P6**, **P8**, **P10** à **P12**, **P15** ;
décisions **M1** à **M19** du lot 4, **S1** à **S20** du lot 5, **E1** à **E32** du lot 6) : les
personnes lisent et rangent enfin leur courrier avec leur logiciel habituel.

> **État : validé par le CTO** (décisions **I1** à **I32** et réponses **Q1** à **Q6** selon les
> recommandations du plan ; Q3 : moyens réels fournis le moment venu, à la fusion de 8c).

| Brique | Ce que c'est, en clair | Où |
| :--- | :--- | :--- |
| Syntaxe IMAP | Lire les commandes d'un logiciel de courrier (Thunderbird, Apple Mail, Outlook…) et écrire les réponses, octet par octet, sans jamais faire confiance à ce qui arrive | `lyxal_mail_proto::imap` (porté de Stalwart `imap-proto`) |
| Session IMAP | La conversation avec un logiciel : connexion, mot de passe d'application, choix d'un dossier, lecture, rangement, veille | `lyxal_mail::imap` |
| Numéros de séquence | IMAP désigne les messages par leur rang dans le dossier ; la base les désigne par leur UID. La session garde la correspondance en mémoire | `lyxal_mail::imap` (mémoire de la session) |
| Lecture des messages | Liste, en-têtes, structure, corps entier ou par morceaux, pièces jointes décodées — le contenu reste chiffré au repos et n'est déchiffré que pour la partie demandée | SurrealQL (métadonnées) ; `lyxal_storage` (octets chiffrés, lecture par plage) |
| Rangement | Drapeaux (lu, important, supprimé…), copie, déplacement, effacement, dépôt d'un message (copie dans « Envoyés », brouillons) | Fonctions `fn::mail_*` existantes, étendues |
| Synchronisation rapide | Un logiciel qui revient ne relit que ce qui a changé depuis sa dernière visite (CONDSTORE, QRESYNC) | Numéros de modification et pierres tombales du lot 4 |
| Veille (IDLE) | Le nouveau courrier apparaît sans que le logiciel ait à redemander | Requête `LIVE SELECT` de la base, une par nœud, répartie en mémoire |
| Recherche | Chercher par expéditeur, sujet, date, drapeaux ; le texte des corps seulement dans des limites étroites, en attendant l'index du lot 9 | SurrealQL (métadonnées) ; Rust (lecture bornée des corps) |
| Dossiers | Créer, renommer, supprimer, s'abonner, rôles (Envoyés, Corbeille…), quota | SurrealQL (tables du lot 4, une table nouvelle pour les abonnements) |
| Hôte | Ports 143 (STARTTLS) et 993 (TLS implicite) déjà ouverts par le lot 3 : leur refus poli est remplacé par le vrai service | `apps/lyxal-groupware` |

**Ce que fait un lot 8 fusionné, concrètement** : un membre d'une organisation configure
Thunderbird, Apple Mail, Outlook ou son téléphone avec son adresse et un mot de passe
d'application (lot 1), sur le port 993 (ou 143 avec STARTTLS) de `lyxal-groupware`. Il voit sa
boîte de réception, ses dossiers « Envoyés », « Brouillons », « Corbeille », « Indésirables »,
« Archives » et les siens ; il lit ses messages (le serveur ne déchiffre que la partie demandée),
les marque lus ou importants, les range, les supprime ; le logiciel range lui-même ses messages
envoyés dans « Envoyés » (dépôt par `APPEND`, l'envoi restant celui du lot 6). Un nouveau
message reçu par SMTP apparaît en une seconde dans le logiciel en veille, sur n'importe quel nœud.
Un téléphone qui revient après une semaine ne relit que les changements. Deux logiciels ouverts
sur la même boîte restent d'accord entre eux. La recherche sur l'expéditeur, le sujet, les dates
et les drapeaux fonctionne sur toute la boîte ; la recherche dans le texte des messages est
limitée aux petits dossiers jusqu'au lot 9. Aucun administrateur ne lit une boîte (M11), aucun
dossier n'est partagé (ACL plus tard, question Q2).

Touche : `crates/lyxal_mail_proto` (syntaxe IMAP portée), `crates/lyxal_mail` (SurrealQL : une
table nouvelle, des champs, des fonctions étendues ; Rust : `imap`, authentification commune aux
protocoles), `apps/lyxal-groupware` (écoutes `imap`, section `[imap]`, hub des notifications),
documents. **Aucune** extension de `lyxal_crypto`, **aucun** code dans `lyxal_auth` (le protocole
`AppProtocol::Imap` et la permission `mail.mailbox.access` utilisable par mot de passe
d'application existent déjà), aucune dépendance nouvelle dans `Cargo.lock` (§17.4).
`lyxal-server` n'est pas touché.

Méthode : constats faits **par lecture** du dépôt au commit `2b24a47b7` (programme ; plan du lot 6
au commit `ff974db3e` ; `crates/lyxal_mail` : `README.md`, `ROADMAP.md`, `SOURCES.md`,
`RECHERCHE_SOURCES.md` (mesures du lot 0), schéma `05_mail_mailbox`, `07_mail_message`,
`08_mail_tombstone`, `03_mail_account`, `01_mail_settings`, en-têtes et `COMMENT` de toutes les
fonctions de `mail_message.surql`, `mail_mailbox.surql`, `mail_content.surql`,
`mail_access.surql`, liste des erreurs, `seeds/mail_auth.surql`, `src/net/{session,memory}.rs`,
`src/content.rs`, `src/ingest.rs`, `src/submission/mod.rs`, liste des appels de `src/store.rs` ;
`crates/lyxal_mail_proto` : `README.md`, `ROADMAP.md`, `SOURCES.md`, `Cargo.toml` ;
`apps/lyxal-groupware` : `README.md`, `ROADMAP.md`, `src/submission.rs`, `src/runtime.rs`,
`config/*.toml` ; `crates/lyxal_auth` : `README.md` §1, §2, §3 ter,
`src/services/app_password.rs` ; `apps/lyxal-server/src/modules/notification_feed.rs` (seul
précédent de `LIVE SELECT`) ; `scripts/sources/{fetch_sources.sh,strip_sel.py}` ; liste des
fonctions de `crates/lyxal_core/functions/` ; `Cargo.lock`, `deny.toml`), des sources figées dans
`.sources/` (copie triée de Stalwart `3adead9`, sans `LicenseRef-SEL`, rapport de tri
`.sources/reports/stalwart_sel.json` ; Mox `b32f0de`). Fichiers lus en détail ou en partie :
Stalwart `crates/imap-proto/` (liste complète des fichiers et de leurs en-têtes SPDX,
`Cargo.toml`, `src/receiver.rs` (limites), `src/protocol/capability.rs`, dépendances internes),
`crates/imap/` (liste et en-têtes, `Cargo.toml`, imports de `op/fetch/*`, `core/view.rs`,
`core/mailbox.rs`, `op/idle.rs`, `op/search.rs`), valeurs par défaut de la section IMAP de
`crates/registry/src/schema/structs_impl.rs` ; Mox `imapserver/server.go` (notes
d'implémentation, liste des capacités, `RENAME` de la boîte de réception, `DELETE` d'un dossier
parent, `\Recent`), liste des fichiers de `imapserver/` et de ses essais, `Dockerfile.imaptest`,
`docker-compose-imaptest.yml`. **Licence d'`imaptest`** vérifiée en ligne le 30 novembre 2026
(fichiers `COPYING` et `COPYING.MIT` du dépôt `dovecot/imaptest`, branche `main`) ; le commit
n'a pas pu être lu (API GitHub non ouverte à cette session) : il sera figé au sous-lot 8e. **Rien
n'a été compilé ni exécuté.** Ce qui n'est pas vérifié est listé au §25.

**Règle de provenance (programme §4.1, P2)** : tout ce qui vient de Stalwart (AGPL) ou de Mox
(MIT) ne va que dans `lyxal_mail_proto` et `lyxal_mail` (`AGPL-3.0-only`) et dans
`apps/lyxal-groupware`, inscrit dans leurs `SOURCES.md`. **Aucune partie `LicenseRef-SEL`** :
tous les fichiers de `crates/imap-proto` (51) et de `crates/imap` (43) portent l'en-tête de double
licence `AGPL-3.0-only OR LicenseRef-SEL` ; aucun n'est sous `LicenseRef-SEL` seule ; `imap-proto`
n'a aucun extrait propriétaire ; `imap` en avait 4 (46 lignes), retirés de la copie triée, dans
`src/op/acl.rs` (1 extrait, 24 lignes), `src/op/append.rs` (1, 6 lignes) et
`src/op/copy_move.rs` (2, 16 lignes) (annexe A.1). Ces extraits ne sont ni lus ni recherchés
ailleurs ; les contrôles de quota de `APPEND`, `COPY` et `MOVE` sont ceux de la SurrealQL de
Lyxal (lot 4). `.sources/` reste hors du dépôt ; le tri est revérifié par `fetch_sources.sh`
avant le premier portage (sous-lot 8a).

## Bilan de réutilisation (`AGENTS.md` §3, §5.7)

**Fonctions `lyxal_core` réutilisées** (toutes présentes dans le dépôt, vérifié par la liste des
définitions de `crates/lyxal_core/functions/`) :

| Besoin | Fonction ou règle du Core |
| :--- | :--- |
| Entrées des fonctions publiques nouvelles et étendues | `fn::validation_fields_execute` (fonctions appelées à chaque commande IMAP : listes, drapeaux, recherche, abonnements) ; `fn::validation_object_execute` et `fn::sanitize_object_execute` (création, renommage et suppression de dossiers). **Aucun** recours à `fn::validation_checks_report` : aucune fonction de ce lot n'est appelée par lots par un worker |
| Noms de dossiers | `fn::sanitize_normalize_unicode` (forme NFC), `fn::sanitize_trim`, `fn::sanitize_remove_control_chars`, `fn::validation_max_length`, `fn::validation_not_blank`, `fn::validation_forbidden_values` (`INBOX` et ses casses réservés hors du dossier de rôle `inbox`) |
| Listes d'UID, bornes, critères | `fn::validation_array_integers`, `fn::validation_array_length`, `fn::validation_array_unique`, `fn::validation_integer_range`, `fn::validation_enum`, `fn::validation_boolean`, `fn::validation_datetime`, `fn::validation_record`, `fn::validation_max_serialized_length` (arbre de critères de recherche, 16 Kio) |
| Mots-clés | Règle existante `fn::mail_keywords_rule` du module (atomes IMAP de 128 caractères), sur les primitives du Core |
| Journal sans donnée personnelle | `fn::security_redact_email`, `fn::security_redact_ip` (messages d'erreur internes ; jamais dans un événement ni dans le journal du nœud) |

**Fonctions métier nouvelles** : 3 fonctions publiques `fn::mail_*` nouvelles, 11 étendues,
3 internes (§16.2, §16.3).

**Fonctions Core éventuellement manquantes** (signalées, **non ajoutées**) : aucune pour ce lot.
La comparaison de sous-chaînes sans tenir compte de la casse de la recherche IMAP
(RFC 9051 §6.4.4 ; « i;unicode-casemap » de la RFC 5051) se fait avec `string::lowercase` de
SurrealDB, sans primitive nouvelle ; si le lot 9 exige une vraie normalisation de casse Unicode
pour la recherche, il la demandera.

**`lyxal_crypto`** : **aucune extension**. TLS côté serveur (`tls_server_config`, lot 2) déjà
branché par l'hôte sur les écoutes `imap` (lot 3, ALPN `imap`). Aucun hachage n'est nécessaire.
La décision P6 (h) (SCRAM-SHA-256) est retirée, faute d'objet (écart X1, question Q6).

## 0. Écarts au plan du programme

| # | Écart | Raison |
| :- | :--- | :--- |
| X1 | **SCRAM-SHA-256 (P6 h) n'est pas fait**, ni au lot 8 ni plus tard tant que les mots de passe d'application restent ce qu'ils sont | SCRAM exige que le serveur garde une clé dérivée du mot de passe par PBKDF2 (RFC 5802, 7677). Les mots de passe d'application sont rangés par leur empreinte HMAC (`lyxal_auth`, §3 ter) : le serveur ne peut pas jouer SCRAM avec eux. Les ranger aussi sous forme SCRAM ajouterait un second secret par mot de passe pour un gain faible : les connexions sont toujours sous TLS (décision I5, question Q6) |
| X2 | **ACL (RFC 4314) et dossiers partagés reportés** | Le modèle du lot 4 lit chaque message par son titulaire (règle par fiche, décision P1 ; administrateur exclu, M11). Partager un dossier change cette règle de lecture, donc son coût mesuré (13 µs par fiche) et la sécurité de toute la boîte : c'est un plan à part, avec JMAP (lot 12) qui a le même besoin (question Q2) |
| X3 | **`SORT` et `THREAD` (RFC 5256) reportés au lot 9** avec la recherche | Ils trient ou regroupent des résultats de recherche ; le sujet de base de `mail-parser` est encore à comparer à la RFC 5256 (`crates/lyxal_mail_proto/ROADMAP.md`) |
| X4 | **`RENAME INBOX` refusé** (`NO [CANNOT]`) au lot 8 | La RFC 9051 demande de déplacer tous les messages de la boîte de réception vers un dossier nouveau, qui peut en compter des centaines de milliers : impossible en une transaction bornée. Aucun logiciel courant ne le fait de lui-même (décision I12, question Q1) |
| X5 | **Code de la syntaxe porté** (et non écrit sur le modèle, comme aux lots 5 et 6) ; **code du serveur écrit pour Lyxal** sur le modèle de Stalwart et de Mox, sauf la lecture des sections de message, portée | La syntaxe de Stalwart (`imap-proto`, 8 771 lignes) ne dépend que de trois petits crates internes faciles à remplacer (§4.1) ; la réécrire coûterait autant pour un risque plus grand. Le serveur de Stalwart (`imap`, 14 327 lignes) repose sur son magasin, ses caches et sa configuration, étrangers à la voie B (P4) (décision I1) |
| X6 | **`LITERAL-`** annoncé au lieu de `LITERAL+` | Un littéral non synchronisé de 50 Mio ne peut pas être refusé avant d'être lu ; `LITERAL-` (RFC 7888) le borne à 4 096 octets, et IMAP4rev2 l'exige de toute façon (décision I4) |

## 1. Périmètre

**Dans le lot 8** :

* `lyxal_mail_proto::imap` : lecture des commandes (lignes, littéraux synchronisés et non
  synchronisés, `IDLE` et `DONE`, réponses de `AUTHENTICATE`), écriture des réponses (états,
  codes, `FETCH`, `LIST`, `STATUS`, `ESEARCH`, `VANISHED`…), ensembles de séquences, critères
  de recherche, noms de dossiers en UTF-7 modifié (§4) ;
* SurrealQL de `lyxal_mail` : abonnements, mots-clés et compte des messages `\Deleted` des
  dossiers, création et renommage par chemin, désignation des messages par UID, projection
  légère des drapeaux, liste des UID d'un dossier, recherche sur les métadonnées (§6, §16) ;
* `lyxal_mail::imap` : session (états, commandes, vue du dossier sélectionné, numéros de
  séquence), lecture des messages et de leurs parties, écritures, synchronisation (`CONDSTORE`,
  `QRESYNC`), veille (`IDLE`), recherche, quota (§5 à §15) ;
* `lyxal_mail::login` : vérification des mots de passe d'application commune au dépôt (lot 6) et
  à IMAP (§5.2) ;
* hôte `lyxal-groupware` : écoutes `imap` servies, section `[imap]`, clé applicative exigée,
  worker du hub des notifications, sonde, mesures, journal (§18).

**Hors lot 8** (lot prévu) : `SEARCH` sur le texte au-delà des limites, `SORT`, `THREAD`,
`ESORT`, POP3 (9) ; `NOTIFY` (RFC 5465), `METADATA` (RFC 5464) et ses annotations, `PREVIEW`
(impossible tant que la décision M8 interdit d'en garder un), `JMAPACCESS` (12) ;
`COMPRESS=DEFLATE` (21, si les essais réels le demandent : Mox l'a désactivé pour des
problèmes d'interopérabilité, annexe A.2) ; configuration automatique des logiciels
(`autoconfig`, `autodiscover`, SRV de la RFC 6186) (13) ; ACL et dossiers partagés (plan à part,
X2) ; `MULTIAPPEND`, `REPLACE`, `UIDONLY`, `UIDBATCHES`, `CATENATE`, `URLAUTH`, `MULTISEARCH`,
`INPROGRESS`, `SAVEDATE` (décisions I3) ; authentification par jeton (`OAUTHBEARER`,
`XOAUTH2`) : à instruire avec un fournisseur OAuth de `lyxal_auth`, hors programme ; dossiers
virtuels `\All` et `\Flagged` (RFC 6154).

## 2. Une session, de bout en bout

```text
Logiciel ──TLS 993 / STARTTLS 143──► lyxal-groupware, écoute `imap` (lot 3 : plafond, limites par réseau, budget, TLS, PROXY)
 1. * OK [CAPABILITY IMAP4rev2 IMAP4rev1 … STARTTLS LOGINDISABLED] (143, avant TLS) | … AUTH=PLAIN SASL-IR (993)
 2. STARTTLS (143)                                 Session::start_tls ; entrée lue d'avance refusée (lot 3)
 3. [ID ("name" "Thunderbird" …)]                  nom du logiciel gardé pour le journal de lyxal_auth
 4. LOGIN | AUTHENTICATE PLAIN                     AppPasswordService (AppProtocol::Imap), permission mail.mailbox.access
                                                    → client SurrealDB au nom de l'utilisateur (comme le dépôt, E14)
 5. ENABLE QRESYNC | IMAP4rev2 | UTF8=ACCEPT
 6. LIST "" "*" RETURN (SPECIAL-USE STATUS (…))    fn::mail_mailbox_list + fn::mail_subscription_list
 7. SELECT INBOX (QRESYNC (v m uids))              fn::mail_mailbox_get ; UID du dossier → ensemble en mémoire (fn::mail_message_list fields "uid")
                                                    ; VANISHED (EARLIER) et FETCH des changements (fn::mail_message_changes)
 8. UID FETCH 1:* (FLAGS) (CHANGEDSINCE m)         fn::mail_message_changes | fn::mail_message_list fields "flags"
 9. UID FETCH 4127 (BODY.PEEK[HEADER.FIELDS (…)] BODYSTRUCTURE)
                                                    enveloppe et structure en base ; en-têtes par lecture d'une plage du fichier chiffré
10. UID FETCH 4127 BODY.PEEK[2]<0.65536>           MailContent::open (plage) : seuls les segments utiles sont déchiffrés
11. UID STORE 4127 +FLAGS (\Seen)                  fn::mail_message_flags_set ({ mailbox, uids })
12. UID MOVE 4127 Archives                         fn::mail_message_move → [COPYUID v 4127 88], VANISHED 4127
13. APPEND Sent (\Seen) {12345}                    MailIngest::deliver (lecture MIME, écriture chiffrée, inscription) → [APPENDUID v u]
14. IDLE … + idling                                hub du nœud (LIVE SELECT sur mail_account) → * 12 EXISTS, * 3 FETCH (FLAGS …)
15. DONE / LOGOUT
```

Le découpage vient de Stalwart (`imap-proto` : récepteur, analyseur par commande, écriture des
réponses ; `imap` : session, vue du dossier sélectionné, opérations) et de Mox (`imapserver` :
une commande à la fois par connexion, aucune écriture sur la connexion pendant qu'un verrou du
compte est tenu, revalidation du dossier sélectionné à chaque commande qui le modifie, annexe
A.2).

## 3. Versions et extensions (décisions **I2** à **I4**)

### 3.1. Versions

**IMAP4rev2 (RFC 9051) et IMAP4rev1 (RFC 3501)**, les deux annoncées, comme Stalwart et Mox. Une
session parle rev1 jusqu'à `ENABLE IMAP4rev2` ; les différences sont tenues par la session
(réponse `ESEARCH` au lieu de `SEARCH`, `LIST` dans la réponse de `SELECT`, noms de dossiers en
UTF-8 ou en UTF-7 modifié, `RECENT` absent, `STATUS DELETED`) (décision **I20**). Beaucoup de logiciels
ne parlent que rev1 (§24) : rev1 n'est pas optionnelle.

### 3.2. Capacités annoncées au lot 8

| Moment | Capacités |
| :--- | :--- |
| Port 143 avant TLS | `IMAP4rev2 IMAP4rev1 STARTTLS LOGINDISABLED LITERAL- ID ENABLE` (aucun `AUTH=` : RFC 9051 §6.2.3) |
| Port 993, ou 143 après TLS, avant authentification | `IMAP4rev2 IMAP4rev1 AUTH=PLAIN SASL-IR LITERAL- ID ENABLE` |
| Après authentification (rappel dans le `OK` de `LOGIN` / `AUTHENTICATE`) | `IMAP4rev2 IMAP4rev1 LITERAL- ID ENABLE IDLE NAMESPACE CHILDREN UNSELECT UIDPLUS MOVE ESEARCH SEARCHRES WITHIN BINARY LIST-EXTENDED LIST-STATUS SPECIAL-USE CREATE-SPECIAL-USE STATUS=SIZE CONDSTORE QRESYNC QUOTA QUOTA=RES-STORAGE APPENDLIMIT=<n> UTF8=ACCEPT OBJECTID` |

| Extension | RFC | Raison | Coût au lot 8 |
| :--- | :--- | :--- | :--- |
| `ENABLE`, `IDLE`, `NAMESPACE`, `UNSELECT`, `UIDPLUS`, `MOVE`, `ESEARCH`, `SEARCHRES`, `BINARY`, `LIST-EXTENDED`, `SPECIAL-USE`, `CHILDREN`, `SASL-IR`, `LITERAL-`, `STATUS=SIZE` | 5161, 2177, 2342, 3691, 4315, 6851, 4731, 5182, 3516, 5258, 6154, 3348, 4959, 7888, 8438 | Toutes comprises dans IMAP4rev2 ; annoncées pour les logiciels rev1 (note d'implémentation de Mox, annexe A.2) | Faites de toute façon pour rev2 |
| `CONDSTORE`, `QRESYNC` | 7162 | Synchronisation rapide des téléphones et de Thunderbird ; le modèle du lot 4 les porte déjà (numéros de modification, pierres tombales, `HIGHESTMODSEQ`) | Sous-lot 8d |
| `LIST-STATUS` | 5819 | Une seule commande pour lister les dossiers et leurs compteurs (compteurs tenus, aucun calcul) | Faible |
| `CREATE-SPECIAL-USE` | 6154 | Un logiciel crée « Envoyés » avec son rôle | Faible (rôle du lot 4) |
| `QUOTA`, `QUOTA=RES-STORAGE` | 9208 | Quota du compte du lot 4, affiché par Thunderbird et Apple Mail | Faible (§14.1) |
| `APPENDLIMIT=<n>` | 7889 | Le logiciel connaît la taille maximale avant d'envoyer | Valeur de l'organisation |
| `UTF8=ACCEPT` | 6855 | Noms de dossiers et en-têtes UTF-8 ; adresses de Lyxal en ASCII (M10), les messages reçus peuvent ne pas l'être | Faible (§4.4) |
| `WITHIN` | 5032 | `OLDER` / `YOUNGER` : critère de date déjà en base | Faible |
| `OBJECTID` | 8474 | `MAILBOXID`, `EMAILID`, `THREADID` : identifiants stables déjà en base (`email_id`, `thread`, clé du dossier), utiles à Apple Mail et au futur JMAP (lot 12) | Faible |
| `ID` | 2971 | Le nom du logiciel alimente le journal des connexions de `lyxal_auth` (`client_name`) ; réponse sans version du serveur | Faible |

### 3.3. Écartées au lot 8 (décision **I3**)

| Extension | RFC | Pourquoi pas maintenant | Quand |
| :--- | :--- | :--- | :--- |
| `ACL`, `RIGHTS=` | 4314 | Dossiers partagés : X2 | Plan à part (Q2) |
| `SORT`, `THREAD=REFERENCES`, `ESORT`, `SORT=DISPLAY` | 5256, 5267, 5957 | X3 | 9 |
| `NOTIFY` | 5465 | Gros (évènements sur d'autres dossiers que le dossier sélectionné) ; `IDLE` et `LIST-STATUS` suffisent aux logiciels courants | 12 ou 21 selon les essais réels |
| `METADATA`, `METADATA-SERVER`, `LIST-METADATA` | 5464, 9590 | Table d'annotations nouvelle sans demande d'un logiciel courant | 12 (JMAP en a l'équivalent) |
| `COMPRESS=DEFLATE` | 4978 | Désactivé par Mox pour interopérabilité ; dépendance de compression à ajouter | 21, si les essais réels le demandent |
| `MULTIAPPEND`, `REPLACE`, `CATENATE` | 3502, 8508, 4469 | Aucun logiciel courant ne s'en sert de façon nécessaire ; `MULTIAPPEND` exige l'atomicité de plusieurs dépôts | 21 |
| `UIDONLY`, `UIDBATCHES` | 9586, brouillon | Récents, peu suivis par les logiciels | 21 |
| `PREVIEW` | 8970 | Décision M8 : aucun aperçu gardé en clair | Avec le niveau B du chiffrement, ou jamais |
| `SAVEDATE` | 8514 | Faisable (`created_at` d'une fiche est la date de rangement, un déplacement crée une fiche), mais aucun index et aucun logiciel courant ne s'en sert | 9, avec la recherche |
| `UNAUTHENTICATE`, `UTF8=ONLY`, `MULTISEARCH`, `INPROGRESS`, `JMAPACCESS` | 8437, 6855, 7377, 9585, 9698 | Sans usage pour les logiciels courants ; `JMAPACCESS` attend JMAP | 12 ou jamais |
| `AUTH=SCRAM-*`, `AUTH=CRAM-MD5` | 5802, 7677, 2195 | X1 ; CRAM-MD5 obsolète | — |
| `AUTH=OAUTHBEARER`, `AUTH=XOAUTH2` | 7628 | Pas de fournisseur OAuth dans `lyxal_auth` | Hors programme |

### 3.4. Littéraux (décision **I4**)

`LITERAL-` : un littéral non synchronisé (`{n+}`) de plus de 4 096 octets est refusé
(`BAD [TOOBIG]`) **avant** d'être lu, et la connexion est fermée (son contenu ne peut pas être
sauté sans être lu : RFC 7888 §4). Les gros littéraux (`APPEND`) sont synchronisés : le serveur
répond `+ Ready` seulement si la taille annoncée tient dans `APPENDLIMIT`, le quota restant et le
budget mémoire, sinon `NO [TOOBIG]` ou `NO [OVERQUOTA]` sans recevoir un octet. Stalwart et Mox
annoncent `LITERAL+` (sans borne) ; Lyxal préfère pouvoir refuser avant de lire.

## 4. Syntaxe (`lyxal_mail_proto::imap`, décision **I1**)

### 4.1. Portage de Stalwart `imap-proto`

Source : `crates/imap-proto/` de la copie triée (`3adead9`), 51 fichiers, 8 771 lignes, aucun
extrait propriétaire. Chaque fichier porté garde sa mention de droit d'auteur et l'expression
`AGPL-3.0-only` (option AGPL retenue de la double licence), avec une ligne « Modifié pour Lyxal
OS » ; inscrit dans `crates/lyxal_mail_proto/SOURCES.md` §3, fichier par fichier.

| Stalwart | Lyxal | Adaptation |
| :--- | :--- | :--- |
| `src/receiver.rs` (940) | `imap/receiver.rs` | Récepteur par octets : étiquette, commande, arguments, chaînes entre guillemets, littéraux `{n}` et `{n+}` ; bornes de Lyxal (§4.3) ; `LITERAL-` (I4) ; signal « littéral synchronisé attendu » remis à la session (pour qu'elle réponde `+` ou refuse) |
| `src/parser/*.rs` (24 fichiers, 3 641) | `imap/parser/` | Analyseurs par commande ; `acl.rs`, `metadata.rs`, `sort.rs`, `thread.rs`, `uidbatches.rs` **non portés** (I3) ; une commande inconnue ou écartée rend `BAD` |
| `src/protocol/*.rs` (25 fichiers, 3 841) | `imap/response/` | Types des commandes et écriture des réponses ; capacités du §3.2 seulement ; `acl.rs`, `metadata.rs`, `thread.rs`, `uidbatches.rs` non portés |
| `src/lib.rs` (349) | `imap/mod.rs` | Codes de réponse (`ALREADYEXISTS`, `NONEXISTENT`, `CANNOT`, `LIMIT`, `OVERQUOTA`, `TOOBIG`, `NOPERM`, `UNAVAILABLE`, `AUTHENTICATIONFAILED`, `PRIVACYREQUIRED`, `EXPUNGEISSUED`, `HASCHILDREN`, `TRYCREATE`, `PARSE`, `BADCHARSET`, `MODIFIED`, `NOMODSEQ`, `CLOSED`, `COPYUID`, `APPENDUID`, `UIDNOTSTICKY`, `UNKNOWN-CTE`…) |
| dépendances internes `trc` (journal de Stalwart), `types` (`Keyword`, `Id`, `Acl`), `utils` (`bitmap`, `ChainedBytes`) | erreurs propres (`ImapParseError`, `thiserror`), type `Keyword` propre (drapeaux système et atomes de 128 octets au plus, comme la règle `fn::mail_keywords_rule`), tampons `bytes` | Aucun crate interne de Stalwart ; `trc` (qui contient des extraits propriétaires) n'est jamais lu |
| dépendances externes `mail-parser`, `encodify` (UTF-7 modifié `utf7::IMAP`), `hashify`, `jiff`, `ahash`, `compact_str`, `smallvec`, `itoa` | `mail-parser`, `encodify`, `hashify` (déjà dans l'arbre), `memchr`, `time`, `bytes` (déjà dépendances du crate ou de l'arbre) | `jiff`, `ahash`, `compact_str`, `smallvec`, `itoa` **non repris** (aucune dépendance nouvelle, §17.4) |

Le crate reste **sans base, sans réseau, sans `tokio`, sans logique métier** : il dit si une
commande est bien formée et écrit une réponse ; il ne décide pas si un dossier existe.

### 4.2. Contenu

| Module | Contenu |
| :--- | :--- |
| `imap::receiver` | `Receiver` : lit des octets, rend `Request { tag, command, tokens }` complets ou « littéral synchronisé de n octets attendu » ; état gardé entre deux lectures ; tampons bornés |
| `imap::parser` | Une fonction par commande ; `SequenceSet` (`1:*`, `$`, listes, plages inversées), `FetchItem` (`FLAGS`, `UID`, `INTERNALDATE`, `RFC822.SIZE`, `ENVELOPE`, `BODY`, `BODYSTRUCTURE`, `BODY[section]<partiel>`, `BODY.PEEK`, `BINARY[…]`, `BINARY.SIZE`, `MODSEQ`, `EMAILID`, `THREADID`, macros `ALL`, `FAST`, `FULL`, `RFC822*`), `SearchKey` (arbre borné), `StoreAction` (`UNCHANGEDSINCE`), `SelectParams` (`CONDSTORE`, `QRESYNC`), `ListParams` (sélection et `RETURN` de LIST-EXTENDED), `StatusItems`, `AppendParams`, `IdParams`, `EnableParams`, `AuthenticateParams` |
| `imap::response` | Écriture des états (`OK`, `NO`, `BAD`, `BYE`) et des codes ; `FETCH` (chaînes entre guillemets ou littéraux selon le contenu, `NIL`, listes), `ENVELOPE` et `BODYSTRUCTURE` depuis des types neutres (adresses, parties) fournis par l'appelant, `LIST`, `STATUS`, `ESEARCH`, `SEARCH` (rev1), `VANISHED`, `EXPUNGE`, `EXISTS`, `FLAGS`, `CAPABILITY`, `ENABLED`, `NAMESPACE`, `QUOTA`, `QUOTAROOT`, `ID`, `+` (continuation) ; écriture **en flux** d'un littéral de grande taille (en-tête `{n}` puis octets fournis par l'appelant) |
| `imap::utf7` | Noms de dossiers en UTF-7 modifié (RFC 3501 §5.1.3) ↔ UTF-8 par `encodify::utf7::IMAP` ; refus d'une forme non canonique |
| `imap::date` | `date-time` et `date` d'IMAP (`"01-Jan-2026 10:00:00 +0100"`) lus et écrits par `time` |
| `sasl` (module commun) | Échange `PLAIN` (RFC 4616 : `authzid` non vide et différent de `authcid` refusé), sorti de `smtp::auth` du lot 6 pour servir aussi `AUTHENTICATE PLAIN` (réponse initiale de SASL-IR ou continuation `+`, annulation `*`) : une seule lecture de `PLAIN` (zéro dette) ; mot de passe en `Zeroizing<Vec<u8>>`, jamais dans un `Debug` |

### 4.3. Bornes de la syntaxe

| Borne | Valeur | Remarque |
| :--- | -: | :--- |
| Ligne de commande (hors littéraux) | `max_line_bytes`, 65 536 par défaut (8 192 à 1 Mio) | La RFC 7162 §4 demande d'accepter de longues lignes (`UID FETCH` d'ensembles de séquences) ; Stalwart borne un argument à 8 000 octets |
| Commande entière, littéraux compris, hors littéral d'`APPEND` | `max_command_bytes`, 1 Mio | Stalwart : 64 Kio avant authentification, 50 Mio ensuite |
| Commande avant authentification | 64 Kio | Comme Stalwart (`MAX_UNAUTHENTICATED_REQUEST_SIZE`) |
| Littéral hors `APPEND` | 64 Kio | Critères de recherche, noms |
| Littéral non synchronisé | 4 096 octets | `LITERAL-` (I4) |
| Littéral d'`APPEND` | `APPENDLIMIT` : taille maximale d'un message de l'organisation (50 Mio par défaut), bornée par `imap.max_append_bytes` | Refus avant lecture |
| Étiquette | 128 octets | Stalwart `TAG_MAX_LEN` |
| Littéraux par commande | 1 000 | |
| Arbre de recherche | 64 niveaux, 1 000 nœuds | Contre l'épuisement de la pile |
| Ensemble de séquences | 10 000 intervalles | Au-delà : `BAD` |

Une erreur de syntaxe rend `BAD` avec un texte fixe, **sans recopier** la commande reçue ; trois
`BAD` consécutifs avant authentification, ou dix après, ferment la connexion (`* BYE`), comme les
erreurs de la session SMTP (lot 5). Une commande qui se termine par un littéral illisible ferme la
connexion (on ne sait plus où reprendre ; note de Mox, annexe A.2).

### 4.4. Noms de dossiers et UTF-8 (décision **I21**)

Les noms sont rangés en base en UTF-8 NFC (`fn::sanitize_normalize_unicode`). Une session rev1
sans `UTF8=ACCEPT` les échange en UTF-7 modifié ; une session `IMAP4rev2` ou `UTF8=ACCEPT` en
UTF-8. Un nom reçu est refusé (`NO [CANNOT]`) s'il contient un caractère de contrôle, `*` ou `%`
(jokers de `LIST`, ambigus), un segment vide (`a//b`), un segment de plus de 255 caractères, ou
s'il dépasse 1 024 octets (schéma du lot 4). `INBOX` est insensible à la casse ; tout autre nom est
gardé tel qu'écrit et comparé exactement. Le délimiteur est `/` (celui du lot 4). Les en-têtes
UTF-8 des messages sont rendus tels quels à une session `UTF8=ACCEPT` ; ailleurs aussi (ce sont
des octets du message, RFC 6855 §5 : le serveur ne réécrit pas un message), comme Mox.

### 4.5. Essais et fuzzing de la syntaxe

* Essais unitaires des fichiers portés (repris s'ils existent dans les fichiers de Stalwart, qui
  ne publie pas de dossier d'essais) ; exemples des RFC 9051 (§8), 7162, 4315, 6851, 4731, 5258
  transcrits ; cas de Mox transposés (`imapserver/*_test.go` : dialogues ramenés à des lectures de
  commandes et des écritures de réponses ; `utf7_test.go`) avec l'avis `LICENSES/MIT-Mox.txt`.
* Propriétés `proptest` : une réponse écrite puis relue par un lecteur d'essai donne la même
  valeur ; un nom UTF-8 → UTF-7 modifié → UTF-8 est inchangé ; aucun découpage d'une commande en
  morceaux de lecture ne change le résultat du récepteur.
* Cibles de fuzzing nouvelles : `imap_receiver` (octets et découpages arbitraires),
  `imap_command` (analyseurs), `imap_sequence_set`, `imap_search`, `imap_utf7`, lancées 60 s à
  leur création, longuement au lot 21.
* **Oracle différentiel** (décision **I27**) : outil hors du workspace `tools/imap_oracle/`, comme
  `tools/dkim_oracle/` au lot 5, qui fait relire nos réponses par `imap-codec` (crates.io,
  `MIT OR Apache-2.0`, analyseur indépendant, côtés client et serveur) ; lancé à la main, résultat
  noté dans le `README.md`. Aucune dépendance nouvelle dans le workspace.

## 5. Authentification et session de l'utilisateur (décisions **I5** à **I7**)

### 5.1. Règles

* **Avant TLS** (port 143) : `LOGINDISABLED`, aucun `AUTH=` ; `LOGIN` et `AUTHENTICATE` →
  `NO [PRIVACYREQUIRED]` ; seuls `STARTTLS`, `CAPABILITY`, `NOOP`, `LOGOUT` et `ID` sont permis.
  Une écoute `imap` en `tls = "none"` est déjà refusée par la configuration de l'hôte (lot 3,
  README de l'hôte §5.1) ; IMAP n'a pas d'`allow_plaintext_auth` (le développement se fait en
  STARTTLS avec le certificat de `development.toml`).
* **`LOGIN user pass`** et **`AUTHENTICATE PLAIN`** (avec ou sans réponse initiale) → service des
  mots de passe d'application de `lyxal_auth` (`AppPasswordService::authenticate`,
  `AppProtocol::Imap`, adresse IP réelle après PROXY, `secure: true`, `client_name` : nom donné
  par `ID` avant l'authentification, 64 caractères au plus, caractères de contrôle retirés).
* **Permission exigée : `mail.mailbox.access`** (existante, utilisable par mot de passe
  d'application). Un mot de passe sans elle (par exemple créé pour l'envoi seul, `mail.send`) →
  `NO [AUTHENTICATIONFAILED]`, sans détail.
* Réponses : succès `OK [CAPABILITY …]` ; faux, révoqué, expiré, sans la permission →
  `NO [AUTHENTICATIONFAILED]` ; adresse bloquée par `lyxal_auth` → `NO [UNAVAILABLE]` puis
  `* BYE` ; base indisponible → `NO [UNAVAILABLE]` ; **troisième échec** dans la session →
  `* BYE` et fermeture (Stalwart : 3) ; déjà authentifié → `BAD`.
* **Aucun bannissement réseau** pour les échecs (décision E14 du lot 6, même raison : un bureau
  partage une adresse) ; `lyxal_auth` bloque l'adresse pour les seuls mots de passe
  d'application.
* **Compte de courrier** : celui de l'identité dans l'organisation du mot de passe
  (`fn::mail_session_account`). Pas de compte, compte `disabled` ou `deleting` →
  `NO [UNAVAILABLE]` (`MAIL_ACCOUNT_*`). Un mot de passe d'application appartient à une
  organisation : il ouvre une boîte.

### 5.2. Code commun aux protocoles (décision **I6**)

Les traits du dépôt authentifié (`lyxal_mail::submission::{SubmissionAuthenticator,
SubmissionUser, AuthAttempt, AuthRefusal}`) deviennent **communs** : module
`lyxal_mail::login` (`MailAuthenticator`, `MailUser`, `LoginAttempt { credentials, client,
protocol, client_name }`, `LoginRefusal`), la permission exigée étant donnée par le protocole
(`mail.send` pour le dépôt, `mail.mailbox.access` pour IMAP ; POP3 et ManageSieve suivront).
Renommage et mise à jour des appelants (`submission`, hôte, essais) **dans le même changement**
(régime zéro dette, §0) ; aucun alias. L'hôte construit un seul authentificateur, partagé par les
écoutes `submission` et `imap`. La clé applicative devient obligatoire dès qu'une écoute
`submission` **ou `imap`** existe (`GROUPWARE_APPLICATION_KEY_MISSING`, sans code nouveau).

### 5.3. Session au nom de l'utilisateur (décision **I7**)

Comme le dépôt (E14) : une connexion réussie reçoit un client SurrealDB **au nom de
l'utilisateur** (clone de la connexion fixe, authentifié par le jeton d'accès), renouvelé par
`AppPasswordService::renew` une minute avant son expiration (jeton de 15 min ; session
`app_password` partagée par toutes les connexions du même mot de passe, 12 h, reprise s'il lui
reste plus de 5 min : `lyxal_auth` §3 ter). Toutes les lectures et écritures de la boîte passent
par ce client : la règle de lecture par fiche (P1) et `fn::mail_can` s'appliquent sans règle
recopiée. Session révoquée ou expirée en cours de route (mot de passe révoqué, membre retiré) →
`* BYE` à la commande suivante ou au réveil de la veille, sans détail.

Coût : l'ouverture d'un tel client a un objectif au lot 6 (20 ms p95) mais n'a pas été mesurée
(`ROADMAP.md`) ; IMAP ouvre bien plus de connexions que le dépôt (Thunderbird en garde plusieurs
par compte, chacune réveillée par la veille). Mesure au sous-lot 8c (§20). Repli si l'objectif
n'est pas tenu : session système et contrôle de la session par la base (`fn::auth_session_check`,
contrat de `lyxal_auth`), le repli déjà prévu au lot 6 ; il demanderait de passer la session en
paramètre à chaque fonction de la boîte (plan d'ajustement soumis au CTO avant tout code).

**Écart à expliquer d'abord** (`ROADMAP.md`, point du lot 4) : une plage de 1 000 UID coûte
environ 0,3 ms de plus par fiche à un membre qu'à la session système, au-delà des 13 µs de la
règle de lecture. Le sous-lot 8b mesure la projection légère (§9.1) sous les deux sessions et
cherche la cause (plan de requête par `EXPLAIN`, coût de la relecture de la session par requête,
champs projetés) avant de décider d'un repli.

## 6. Ce que le modèle du lot 4 porte déjà, et ce qui manque

Le lot 4 a figé tôt ce qu'IMAP exige (« modèle des boîtes à figer tôt ») ; l'inventaire, fait
champ par champ sur le schéma :

| Besoin IMAP | Dans le modèle | Manque, et ce que propose ce plan |
| :--- | :--- | :--- |
| UID strictement croissants, jamais réutilisés | `mail_message.uid`, clé ordonnée `⟨dossier_10^10+UID⟩`, garde | — |
| `UIDVALIDITY` | `mail_mailbox.uid_validity` (compteur du compte, plus grande à la recréation d'un nom, gardée au renommage) | — |
| `UIDNEXT` | `mail_mailbox.uid_next` | — |
| `HIGHESTMODSEQ`, `MODSEQ` par message | `mail_mailbox.highest_modseq` (effacements compris), `mail_message.modseq`, numéro du compte (M6) | — (un numéro par compte est permis : seul compte la croissance dans un dossier ; c'est le choix de Mox) |
| Effacements pour `QRESYNC` / `VANISHED` | `mail_tombstone` (`mailbox`, `uid`, `modseq`, index `(mailbox, modseq)`), conservés 30 jours, plancher `changes_floor` | Repli quand les pierres tombales sont purgées (§11.3) : aucun champ nouveau |
| Changements depuis un numéro | `fn::mail_message_changes` (`account` ou `mailbox`, `since`, pages de 1 000 à 5 000) | — |
| Drapeaux système | booléens `seen`, `answered`, `flagged`, `deleted`, `draft` | — |
| `\Recent` | non stocké (IMAP4rev2) | Jamais posé ; `RECENT 0` en rev1 (décision **I16**) |
| Mots-clés | `mail_message.keywords` (minuscules, triés) | **Mots-clés en usage dans un dossier** pour `FLAGS` et `PERMANENTFLAGS` : champ `mail_mailbox.keywords` tenu par les gardes (§16.1, décision **I11**). **Casse** : les mots-clés sont rangés en minuscules (modèle de Mox) ; un logiciel qui pose `$Label1` lira `$label1` : permis (RFC 9051 : les mots-clés sont insensibles à la casse), à confirmer aux essais réels |
| `INTERNALDATE` | `received_at` | — |
| `RFC822.SIZE` | `size` (taille en clair) | — |
| `ENVELOPE` | `envelope` (date, sujet, adresses avec groupes, `Message-ID`, `In-Reply-To`) | `In-Reply-To` d'`ENVELOPE` est la valeur brute de l'en-tête : rendue reconstruite (`<id>` séparés d'une espace), écart possible avec l'en-tête d'origine (commentaires, plis) : relu dans le fichier si l'écart compte aux essais réels |
| `BODYSTRUCTURE` | `structure` (types, paramètres, disposition, langue, emplacement, `Content-ID`, description, encodage, positions, tailles, lignes) | Empreinte MD5 d'extension : `NIL` (permis). Structure absente (contenu à protection `openpgp` ou `client`, niveaux B et C) : calculée à la lecture depuis le contenu tel qu'il est rangé (§9.3) |
| Sections `BODY[n.HEADER]`, `BODY[n.MIME]`, `BODY[n.TEXT]` | positions `header_offset`, `body_offset`, `end_offset` de chaque partie, dans le fichier en clair | — (lecture d'une plage du fichier chiffré, lot 4) |
| `BINARY.SIZE` | — | Taille décodée calculée à la lecture (décodage en flux, sans garder les octets), gardée dans la mémoire de la session pour la durée de la sélection (§9.4) |
| `EMAILID`, `THREADID`, `MAILBOXID` | `email_id`, `thread`, clé de `mail_mailbox` | — |
| `STATUS MESSAGES`, `UNSEEN`, `SIZE` | compteurs `total`, `unseen`, `size` tenus | — |
| `STATUS DELETED` (IMAP4rev2) | — | **Compteur `deleted_count`** sur `mail_mailbox`, tenu par les gardes comme `unseen` (§16.1, I11) |
| Abonnements | `mail_mailbox.subscribed` (booléen sur le dossier) | Insuffisant : un abonnement survit à la suppression du dossier et peut viser un nom qui n'existe pas (RFC 9051 §6.3.7). **Table `mail_subscription`**, le champ `subscribed` est retiré (réécriture en place, décision **I10**) |
| Rôles SPECIAL-USE | `role` : `inbox`, `drafts`, `sent`, `junk`, `trash`, `archive` | — ; `\All`, `\Flagged`, `\Important` non offerts (dossiers virtuels, hors lot) |
| Hiérarchie | `parent`, `path`, `name` ; parent obligatoire existant | `CREATE a/b/c` crée les parents manquants : **création par chemin** (`fn::mail_mailbox_create` étendue, une transaction) ; `RENAME` vers un chemin : `fn::mail_mailbox_update` étendue (§7) |
| Suppression d'un dossier non vide | `remove_messages`, refus au-delà de 5 000 messages (`MAIL_MAILBOX_TOO_LARGE`) | **Effacement de tous les messages par lots** (`fn::mail_message_expunge` étendue d'un mode `all`), puis suppression (§7.3) |
| Désignation des messages par UID | les fonctions d'écriture prennent des identifiants de fiches | **`{ mailbox, uids }`** en plus de `messages` dans `_flags_set`, `_copy`, `_move`, `_expunge`, `_list` : la session ne calcule jamais une clé de fiche (la forme de la clé reste interne à la base, `fn::mail_message_key`) (décision **I32**) |
| Liste des UID d'un dossier (`SELECT`) | `fn::mail_message_list` par plage d'UID, champs `summary` ou `full` | **Projection `uid`** (UID seuls) et **`flags`** (UID, numéro de modification, drapeaux, mots-clés) : lectures légères (§9.1) |
| Quota | `quota_bytes`, `used_bytes`, `message_count` du compte ; `fn::mail_quota_get` | — (§14.1) |
| ACL | — | Hors lot (X2) |
| Annotations (`METADATA`) | — | Hors lot (I3) |
| Notification des changements | numéro de modification du compte (`mail_account.modseq`), avancé par toute écriture d'un message ou d'un dossier | Rien en base : requête `LIVE SELECT` de l'hôte (§12) |

Tout changement de schéma est une **réécriture en place** des fichiers `schema/*.surql` et de
`migrations/0001_initial.surql` (régime pré-production, §0) ; une base de développement est
recréée. Version `0.1.0` inchangée.

## 7. Dossiers (décisions **I10** à **I12**)

### 7.1. `LIST`, `LSUB`, `STATUS`, `NAMESPACE`

* `LIST` (et ses formes LIST-EXTENDED : `SUBSCRIBED`, `REMOTE` ignoré, `RECURSIVEMATCH`,
  `SPECIAL-USE`, `RETURN (CHILDREN SUBSCRIBED SPECIAL-USE STATUS (…))`) : une lecture
  `fn::mail_mailbox_list` (tous les dossiers du compte, compteurs tenus, 1 000 au plus par
  compte, M18) et une lecture `fn::mail_subscription_list` ; jokers `*` et `%` appliqués en
  mémoire par la session. Attributs : `\HasChildren` / `\HasNoChildren` (toujours), `\Subscribed`,
  `\NonExistent` (abonnement sans dossier), rôle (`\Sent`, `\Drafts`, `\Trash`, `\Junk`,
  `\Archive`) ; jamais `\Noselect` ni `\NoInferiors` (comme Mox). `INBOX` est toujours listée sous
  ce nom.
* `LSUB` (rev1) : depuis les abonnements, avec la règle des parents de la RFC 3501.
* `STATUS` (et `LIST-STATUS`) : `MESSAGES`, `UIDNEXT`, `UIDVALIDITY`, `UNSEEN`, `DELETED`,
  `SIZE`, `HIGHESTMODSEQ`, `RECENT` (0), `APPENDLIMIT`, `MAILBOXID` ; **compteurs lus tels quels**
  (aucun `count()`, lot 0). `STATUS` du dossier sélectionné : valeurs de la base, pas de la vue
  de la session (RFC 9051 §6.3.11 le permet).
* `NAMESPACE` : `(("" "/")) NIL NIL` (espace personnel seulement, X2).

**Coût de `LIST`** : la permission de `mail_mailbox` appelle `fn::mail_can` par fiche (environ
360 µs mesurés au lot 4 pour cette fonction) : 1 000 dossiers coûteraient environ 0,4 s. Mesure
au sous-lot 8b ; si `LIST` de 200 dossiers dépasse 50 ms (p95, membre), `mail_mailbox` reçoit la
règle de lecture allégée de `mail_message` (champ `owner` recopié, même texte, décision P1 du lot
4), dans le même sous-lot.

### 7.2. Abonnements (décision **I10**)

Table nouvelle `mail_subscription` : `mail_subscription:⟨<clé du compte>_<empreinte du chemin
NFC>⟩` (clé de largeur fixe calculée par `fn::security_hash_blake3` de `lyxal_core`, sans usage
de sécurité : unicité seulement), `tenant`, `account`, `owner` (règle de lecture allégée P1),
`path` (1 024 octets au plus, NFC), `created_at` ; index unique `(account, path)`. Règles (RFC 9051 §6.3.7 et 6.3.8) :

* `SUBSCRIBE` d'un nom inexistant : accepté (`\NonExistent` dans `LIST (SUBSCRIBED)`) ;
* `DELETE` d'un dossier : l'abonnement **reste** ; `RENAME` : les abonnements du chemin et de ses
  sous-chemins suivent, dans la même transaction (comme Mox et Dovecot) ;
* création d'un dossier par IMAP ou à la création du compte : abonné (comportement actuel de
  `subscribed` = vrai par défaut, et de Mox) ;
* 2 000 abonnements au plus par compte (`MAIL_SUBSCRIPTION_LIMIT`, nouveau) ;
* JMAP (lot 12) lira `isSubscribed` dans cette table.

Le champ `mail_mailbox.subscribed` et le paramètre `subscribed` de `fn::mail_mailbox_create` et
`_update` sont **retirés** ; leurs appelants (essais SurrealQL et Rust, `models/mailbox.rs`,
`README.md`) sont mis à jour dans le même changement.

### 7.3. `CREATE`, `DELETE`, `RENAME` (décision **I12**)

* **`CREATE a/b/c`** (avec `USE (\Sent)` de CREATE-SPECIAL-USE) : `fn::mail_mailbox_create`
  étendue d'un paramètre `path` (exclusif de `name` + `parent`) : crée les dossiers manquants du
  chemin dans **une** transaction (16 niveaux au plus), le rôle sur le dernier seulement ; un
  chemin qui finit par `/` crée le dossier sans le `/`. Existe déjà → `NO [ALREADYEXISTS]` ; rôle
  déjà pris → `NO [USEATTR]`… (code de la RFC 6154 ; à revérifier) ; limite de dossiers →
  `NO [LIMIT]`.
* **`DELETE`** : dossier parent → `NO [HASCHILDREN]` (comme Mox ; RFC 9051 permet de refuser) ;
  boîte de réception → `NO [CANNOT]` ; dossier sélectionné par cette session : permis, la session
  revient à l'état authentifié. Un dossier non vide est vidé **par lots de 500** par
  `fn::mail_message_expunge({ mailbox, all: true })` (mode nouveau : tous les messages, pas
  seulement les `\Deleted`), puis supprimé par `fn::mail_mailbox_delete` ; ce n'est **pas
  atomique** : une panne laisse un dossier partiellement vidé, que la commande suivante finit de
  vider (aucun message perdu ailleurs, chaque lot est une transaction). Aucune borne de taille
  (le refus `MAIL_MAILBOX_TOO_LARGE` de 5 000 reste pour l'appel direct sans vidage préalable).
* **`RENAME a b/c`** : `fn::mail_mailbox_update` étendue d'un paramètre `path` (crée les parents
  manquants, déplace les sous-dossiers, garde l'UIDVALIDITY, déplace les abonnements, une
  transaction). **`RENAME INBOX x`** : `NO [CANNOT]` (X4, question Q1).
* Un dossier créé, supprimé ou renommé par une autre session est vu par la suivante `LIST`
  (aucune réponse non sollicitée de `LIST` : c'est `NOTIFY`, I3). Le dossier **sélectionné**
  supprimé par une autre session : `* BYE` à la commande suivante (comme Dovecot), le logiciel se
  reconnecte.

## 8. Sélection et numéros de séquence (décision **I8**)

### 8.1. Vue de la session

`SELECT` ou `EXAMINE` charge, sous la session de l'utilisateur :

1. le dossier (`fn::mail_mailbox_get` : UIDVALIDITY, UIDNEXT, `HIGHESTMODSEQ`, compteurs,
   mots-clés) ;
2. la **liste des UID** du dossier, par pages de 50 000 de la projection `uid` de
   `fn::mail_message_list` (§9.1), dans un ensemble compressé **`RoaringBitmap`** (crate
   `roaring`, `MIT OR Apache-2.0`, **déjà dans `Cargo.lock`** par `surrealdb-core` : aucune
   dépendance nouvelle dans l'arbre) : numéro de séquence → UID par `select(n-1)`, UID → numéro
   par `rank(uid)`, en temps logarithmique ; quelques dizaines de Kio pour 100 000 UID contigus
   (contre 400 Kio pour un tableau, 4 Mio pour un million) ;
3. le numéro de modification de référence de la vue (`HIGHESTMODSEQ` lu au même instant).

La liste peut changer pendant le chargement (remise concurrente) : la session relit ensuite les
changements depuis le numéro de référence (§12.3), comme au réveil d'une veille ; aucun message
n'est manqué. Mémoire réservée sur le budget du nœud (classe « lecture », lot 3) à la taille
réelle de l'ensemble ; refus `NO [LIMIT]` si le budget est épuisé ou si le dossier dépasse
`imap.max_selected_messages` (2 000 000 par défaut).

Réponses de `SELECT` : `FLAGS`, `EXISTS`, `OK [UIDVALIDITY]`, `OK [UIDNEXT]`,
`OK [PERMANENTFLAGS (\Seen \Answered \Flagged \Deleted \Draft <mots-clés> \*)]` (`\*` retiré quand
la limite de mots-clés du dossier est atteinte), `OK [HIGHESTMODSEQ]` (si `CONDSTORE` est
activé ou demandé), `OK [MAILBOXID]`, `LIST` (rev2), `RECENT 0` (rev1) ; `OK [UNSEEN n]` (rev1,
« SHOULD ») **n'est pas envoyé** : trouver le premier non lu par son rang coûterait une lecture
de l'index `(mailbox, seen)` et un rang (décision **I16**). `EXAMINE` : lecture seule (aucun
`\Seen` posé par `FETCH BODY[]`).

### 8.2. Mise à jour de la vue et ordre des réponses

La vue suit les règles de la RFC 9051 §7.5.1 (à revérifier) et le modèle de Stalwart
(`core/view.rs`) et de Mox :

* les nouveaux messages (`EXISTS`) et les changements de drapeaux (`FETCH (FLAGS MODSEQ)`) sont
  envoyés à la fin de toute commande, ou pendant la veille ;
* les effacements (`EXPUNGE n`, ou `VANISHED uids` si `QRESYNC` est activé) **ne sont jamais
  envoyés** pendant `FETCH`, `STORE` et `SEARCH` **non UID** (les numéros de séquence du client
  deviendraient faux) : ils attendent la fin d'une commande qui le permet (`NOOP`, `IDLE`,
  `SELECT`, `CHECK`, `EXPUNGE`, toute commande `UID`) ; un `FETCH` non UID qui vise un message
  effacé entre-temps rend ce qui reste et `OK [EXPUNGEISSUED]` (comme Mox) ;
* une commande `UID` sur un UID effacé l'ignore (aucune erreur), comme la RFC le demande ;
* les numéros de séquence ne changent qu'au moment où la session envoie l'`EXPUNGE`
  correspondant (la vue garde les UID effacés jusque-là).

## 9. Lecture des messages (`FETCH`, décision **I15**)

### 9.1. Métadonnées (base)

| Projection de `fn::mail_message_list` | Contenu | Usage |
| :--- | :--- | :--- |
| `uid` (nouvelle) | UID seuls, pages jusqu'à 50 000 | `SELECT` |
| `flags` (nouvelle) | `id`, `uid`, `modseq`, drapeaux, mots-clés | `FETCH (FLAGS)`, `FETCH (UID FLAGS MODSEQ)` : la première synchronisation de Thunderbird et des téléphones |
| `summary` (existante) | + dates, taille, fil, `email_id`, protection | `FETCH FAST`, `INTERNALDATE`, `RFC822.SIZE`, `EMAILID`, `THREADID` |
| `full` (existante) | + enveloppe, structure | `ENVELOPE`, `BODYSTRUCTURE`, `BODY` |

Sélection des messages : par **plage d'UID** (`uid_min`, `uid_max` : lectures par plages
d'identifiants bornées du lot 4) ou par **liste d'UID** (`uids`, 1 à 1 000, nouvelle : lecture
par identifiants calculés dans la base, pour les ensembles épars). La session découpe un
ensemble de séquences en lots de `imap.fetch_batch` messages (500) et écrit les réponses au fur
et à mesure (aucun ensemble de résultats entier en mémoire).

### 9.2. Octets (stockage chiffré)

Toute section qui demande des octets du message passe par `MailContent::open` (lot 4), sous la
session de l'utilisateur, **avec la plage utile** : `lyxal_storage` ne déchiffre que les segments
de 64 Kio qui la couvrent ; un segment altéré interrompt la réponse et ferme la connexion (une
réponse tronquée annoncée complète serait pire ; règle 11 de `lyxal_crypto`).

| Demande | Plage lue |
| :--- | :--- |
| `BODY[]`, `RFC822`, `BINARY[]` | tout le message (en flux) |
| `BODY[]<o.n>` | `[o, o+n)` |
| `BODY[HEADER]`, `RFC822.HEADER`, `BODY[HEADER.FIELDS (…)]`, `BODY[HEADER.FIELDS.NOT (…)]` | en-tête de la racine `[0, body_offset)` ; les champs sont choisis en Rust (lecture des champs repliés, `lyxal_mail::auth::MessageHeaders` du lot 5, déplacé si besoin dans `lyxal_mail_proto` pour servir les deux) |
| `BODY[TEXT]`, `RFC822.TEXT` | `[body_offset, end_offset)` de la racine |
| `BODY[1.2]`, `BODY[1.2.MIME]`, `BODY[3.HEADER]` (message joint) | positions de la partie dans la structure |
| `BINARY[1.2]`, `BINARY.SIZE[1.2]` | corps de la partie, décodé (Base64, quoted-printable) en flux ; encodage inconnu → `NO [UNKNOWN-CTE]` |

Écriture des grands littéraux **en flux** : longueur connue d'avance (taille en base, plage, ou
taille décodée calculée d'abord), puis octets copiés par tampons de 64 Kio réservés sur le budget,
avec contre-pression (un logiciel lent ralentit la lecture du stockage ; il ne remplit pas la
mémoire). Délai d'écriture bloquée : 60 s (lot 3), puis fermeture.

`FETCH BODY[…]` (sans `.PEEK`) sur une session `SELECT` pose `\Seen` (un appel
`fn::mail_message_flags_set` groupé à la fin du lot, `FETCH (FLAGS)` non sollicité ajouté).

### 9.3. `ENVELOPE` et `BODYSTRUCTURE`

Construits depuis `envelope` et `structure` (base), **sans lire le fichier** : c'est ce que le lot
4 a rangé pour cela (M8). Écriture portée de Stalwart `imap/src/op/fetch/structure.rs` (741
lignes) et `section.rs` (405), types adaptés à la structure de `lyxal_mail_proto::mime` au lieu
des métadonnées de Stalwart (`email::message::metadata`) ; `source.rs` (189) sert de modèle à la
lecture des plages. Message sans structure en base (niveaux B et C du chiffrement : rien de tel
au lot 8, mais le contrat ne le suppose pas) : la structure est calculée par
`lyxal_mail_proto::mime::parse` sur le contenu tel qu'il est rangé (le serveur rend la structure
de ce qu'il garde, par exemple un `multipart/encrypted`) ; aucun aperçu, aucun corps lu pour
`ENVELOPE`.

### 9.4. Décodage pour `BINARY`

`BINARY.SIZE` demande la taille décodée : la partie est décodée une fois en flux (compte des
octets, rien de gardé), la taille est gardée dans la mémoire de la session (table bornée à 10 000
entrées, vidée à la sélection suivante). `BINARY[…]` décode en flux après avoir annoncé cette
taille. Une partie à décoder de plus de `imap.max_binary_bytes` (64 Mio) → `NO [LIMIT]`.

## 10. Écritures (décisions **I13**, **I14**, **I24**, **I25**)

### 10.1. `STORE`

`fn::mail_message_flags_set({ mailbox, uids (500 au plus), add | remove | replace,
unchanged_since })`, sous la session de l'utilisateur ; le résultat est étendu des drapeaux et
mots-clés **après** changement (aucune relecture pour la réponse `FETCH` non silencieuse).
`UNCHANGEDSINCE` : les messages changés depuis sont rendus dans `conflicts` (existant) →
`OK [MODIFIED <ensemble>]`. Mot-clé nouveau au-delà de la limite du dossier (I11) ou du message
(50) → `NO [LIMIT]` (`MAIL_KEYWORD_LIMIT`). Un ensemble de plus de 500 messages est découpé en
appels successifs : chaque appel est une transaction ; une erreur arrête la commande, les lots
déjà faits restent (RFC 9051 n'exige pas l'atomicité d'un `STORE` ; les réponses `FETCH` des lots
faits ont été envoyées).

### 10.2. `COPY` et `MOVE`

* `COPY` : `fn::mail_message_copy({ mailbox (source), uids, target })` par lots de 500 ; résultat
  étendu de l'UIDVALIDITY de la cible → `OK [COPYUID v sources cibles]`. La RFC 9051 demande
  qu'un `COPY` en échec laisse la cible inchangée : au-delà d'un lot, les copies déjà faites sont
  **effacées** (`fn::mail_message_expunge({ mailbox: cible, uids })`, compensation) avant
  `NO` ; une panne entre les deux laisse des copies en trop dans la cible (aucune perte). Borne
  `imap.max_copy_messages` (100 000) → `NO [LIMIT]` (décision **I13**). Quota → `NO [OVERQUOTA]`.
* `MOVE` : `fn::mail_message_move` par lots de 500 (chaque lot : une transaction, nouvelle fiche
  et pierre tombale), `OK [COPYUID …]` envoyé **avant** les `EXPUNGE` / `VANISHED` du lot, comme
  la RFC 6851 le montre ; une erreur au milieu laisse les lots faits déplacés, leurs effacements
  annoncés, et rend `NO` (décision **I14** ; conformité d'un déplacement partiel à la RFC 6851 à
  revérifier, §25). Même borne que `COPY`.
* Cible absente → `NO [TRYCREATE]` ; cible = source pour `MOVE` → `NO [CANNOT]`.

### 10.3. `EXPUNGE`, `UID EXPUNGE`, `CLOSE`

`fn::mail_message_expunge({ mailbox })` (messages `\Deleted`, 500 par appel, `more`) ou
`({ mailbox, uids })` (`UID EXPUNGE`, UIDPLUS) ; `CLOSE` efface sans réponse ; `UNSELECT` n'efface
rien. Point ouvert du lot 4 (`ROADMAP.md`) : le coût de la lecture des `\Deleted` par l'index
`(mailbox, deleted)` sur un grand dossier est **mesuré** au sous-lot 8b (objectif §20).

### 10.4. `APPEND` (décision **I25**)

* Taille annoncée contrôlée **avant** la continuation `+` : `APPENDLIMIT` de l'organisation, quota
  restant du compte (`fn::mail_quota_get`), budget mémoire (classe des messages reçus, lot 3) ;
  sinon `NO [TOOBIG]`, `NO [OVERQUOTA]` ou `NO [LIMIT]` sans recevoir le littéral.
* Message reçu en mémoire réservée, puis `MailIngest::deliver` (lot 4 : lecture MIME, écriture
  chiffrée par `lyxal_storage`, `fn::mail_message_create` d'origine `append` sous la session de
  l'utilisateur) avec les drapeaux, mots-clés et la date interne de la commande ; résultat
  `OK [APPENDUID v uid]`. Message illisible (`MAIL_MESSAGE_MALFORMED`) → `NO [PARSE]` ; cible
  absente → `NO [TRYCREATE]`.
* **Aucune analyse antivirus** à l'`APPEND` : le message reste dans la boîte de son titulaire, qui
  l'avait déjà ; les flux vers autrui (réception, lot 5 ; dépôt, lot 6) sont analysés. Aucune
  analyse n'apparaît non plus dans Stalwart `op/append.rs` (copie triée, recherche des mots
  `virus`, `scan`, `spam`, `filter`).
* Classe du budget mémoire : `MemoryClass::SmtpInbound` est renommée `MemoryClass::Inbound`
  (messages reçus : réception SMTP, dépôt, `APPEND`), appelants mis à jour (zéro dette).
* `APPEND` en UTF-8 (`UTF8 (~{n})` de la RFC 6855) : accepté pour une session `UTF8=ACCEPT`.

### 10.5. Conflits d'écriture avec les remises (décision **I24**)

Le numéro de modification est **un par compte** (M6) : chaque `STORE`, `COPY`, `MOVE`,
`EXPUNGE` ou `APPEND` d'une session IMAP se heurte aux remises SMTP du même compte (mesure du lot
4 : un tiers des écritures refusées après trois rejeux, à quatre écrivains simultanés sans l'ordre
par compte). Les remises d'un nœud passent par l'ordre par compte (`AccountQueue`, S11) ; les
écritures d'une session IMAP sont faites **sous la session de l'utilisateur** et n'y passent pas
(point ouvert du lot 4, tranché ici) : elles sont **rejouées** sur conflit de transaction,
5 essais au plus, attente croissante de 15 ms tirée au hasard de ± 50 % (`imap.write_attempts`),
comme `MailIngest`. Mesure au sous-lot 8d : 50 remises par seconde dans un compte pendant qu'une
session IMAP change des drapeaux toutes les 100 ms ; objectif : **aucune** écriture IMAP refusée
après rejeux. Si l'objectif n'est pas tenu, le repli (ordre par compte étendu aux écritures des
sessions, par compte et par nœud seulement) est proposé au CTO avant code.

## 11. Synchronisation rapide (`CONDSTORE`, `QRESYNC`, RFC 7162)

### 11.1. `CONDSTORE`

Activé par `ENABLE CONDSTORE`, `SELECT … (CONDSTORE)`, ou toute commande qui en use (`FETCH
… MODSEQ`, `CHANGEDSINCE`, `UNCHANGEDSINCE`, `SEARCH MODSEQ`). `FETCH … (CHANGEDSINCE m)` :
`fn::mail_message_changes({ mailbox, since: m })` (pages de 1 000 à 5 000, effacements à part),
filtré en mémoire par l'ensemble demandé. `MODSEQ` est toujours celui de la fiche. Aucun message
n'a `NOMODSEQ`.

### 11.2. `QRESYNC`

Activé par `ENABLE QRESYNC` (qui active aussi `CONDSTORE`). Effacements annoncés par
`VANISHED <uids>` au lieu de `EXPUNGE`. `SELECT box (QRESYNC (v m [uids connus [ensemble de
correspondance]]))` :

1. `v` ≠ UIDVALIDITY : rien de plus (le logiciel resynchronise tout) ;
2. sinon `VANISHED (EARLIER)` : UID effacés depuis `m` (pierres tombales du dossier,
   `fn::mail_message_changes`), restreints aux UID connus s'ils sont donnés ;
3. puis `FETCH (UID FLAGS MODSEQ)` des messages changés depuis `m`.

`UID FETCH … (CHANGEDSINCE m VANISHED)` : même calcul, borné à l'ensemble demandé.

### 11.3. Pierres tombales purgées

Les pierres tombales sont gardées 30 jours (réglable, M17) ; au-delà, `fn::mail_message_changes`
rend `MAIL_CHANGES_TOO_OLD` (plancher du compte). La session répond alors **sans erreur** :
`VANISHED (EARLIER)` = UID connus du logiciel (ou `1:<UIDNEXT-1>` s'il n'en donne pas) **moins**
les UID présents (connus par la vue du §8.1), puis les drapeaux de tous les messages demandés
(RFC 7162 permet d'annoncer des UID qui n'ont jamais existé ; à revérifier). Un téléphone resté
éteint deux mois resynchronise donc sans perdre ses messages ni en garder d'effacés.

## 12. Veille (`IDLE`) et notifications (décision **I9**)

### 12.1. Besoin

Une session en veille (ou qui envoie `NOOP`) doit apprendre, en une seconde, qu'un message est
arrivé, a changé ou a été effacé dans son dossier, par **n'importe quel** nœud, n'importe quel
protocole (remise SMTP, autre session IMAP, plus tard JMAP).

### 12.2. Solutions étudiées

| Solution | Pour | Contre |
| :--- | :--- | :--- |
| Interroger la base toutes les n secondes, par session | Simple | 1 000 sessions en veille → 1 000 lectures toutes les n s ; latence = n |
| Événements `lyxal_event` (`mail.message.received`) | Contrat existant | Seulement les remises (pas les drapeaux, déplacements, effacements) ; un seul handler par type d'événement et par processus (`apps/lyxal-groupware/ROADMAP.md`) ; livraison par le chef des événements de l'hôte, latence de l'ordre de la seconde ; ferait publier un événement à chaque changement de drapeau |
| **Requête `LIVE SELECT` sur `mail_account`, une par nœud, répartie en mémoire** | Toute écriture d'un message ou d'un dossier fait avancer `mail_account.modseq` dans la même transaction (garde du lot 4) : un seul signal couvre tout ; une requête par nœud quel que soit le nombre de sessions ; **précédent dans le dépôt** : le fil temps réel de `lyxal_notification` (`FeedHubWorker`, `apps/lyxal-server/src/modules/notification_feed.rs`) | Une notification par écriture de tout compte, vers chaque nœud ; requête à rouvrir après une coupure ; comportement de `LIVE` sur une base en grappe non vérifié (§25) |

**Proposition** : la troisième, sur le modèle exact de `FeedHubWorker`.

### 12.3. Fonctionnement

* **Worker `lyxal_mail:mail.imap_changes`** (`LyxalWorker`, criticité `Optional`, un par nœud
  qui a une écoute `imap`) : tient `LIVE SELECT id, modseq FROM mail_account` sur la **connexion
  fixe** de la session système (règle de `lyxal_surreal` : une requête `LIVE` prend la connexion
  fixe) ; rouvre la requête après une coupure ; toutes les minutes, vérifie qu'elle est toujours
  enregistrée (`INFO FOR TABLE`, comme `FeedHubWorker`). Projection : identifiant et numéro
  seulement (aucune donnée de la boîte ne circule).
* **Hub en mémoire** (`ChangeHub`) : table « compte → sessions abonnées » ; chaque notification
  réveille les seules sessions de ce compte, par un canal borné qui ne garde que le plus haut
  numéro reçu (aucune file qui grossit).
* **Session réveillée** : si le numéro du compte dépasse celui de sa vue, elle relit
  `fn::mail_message_changes({ mailbox, since })` (une lecture, sous sa propre session) et envoie
  `EXISTS`, `FETCH (FLAGS MODSEQ)` et `EXPUNGE` / `VANISHED` (règles du §8.2). Regroupement :
  au plus un réveil toutes les 100 ms par session (`imap.notify_coalesce_ms`), pour qu'une
  rafale de 500 drapeaux posés par un autre logiciel donne une relecture, pas 500.
* **Repli** : requête `LIVE` indisponible (base en panne, refus) : les sessions en veille relisent
  le `HIGHESTMODSEQ` de leur dossier toutes les 30 s (`fn::mail_mailbox_get`), la sonde du module
  passe à « dégradé » au-delà d'une minute sans requête active ; la veille continue, plus lente.
* `NOOP` et `CHECK` relisent toujours les changements (sans attendre de notification) : un
  logiciel sans `IDLE` reste à jour.

### 12.4. Règles de la veille

* `IDLE` permis dans les états authentifié et sélectionné ; `+ idling` ; `DONE` termine. Toute
  autre ligne pendant la veille → `BAD` et fin de la veille.
* Signe de vie : `* OK Still here` toutes les 120 s (`imap.idle_keepalive_seconds`, 0 pour
  aucun) : les équipements réseau qui coupent les connexions muettes ne coupent pas la veille
  (pratique de Dovecot ; à confirmer aux essais réels).
* Durée d'une veille : 30 min (`imap.idle_timeout_seconds`, 1 800 ; RFC 2177 : le logiciel la
  renouvelle avant 29 min), puis `* BYE`.
* Jeton d'accès renouvelé pendant la veille (§5.3) ; session révoquée → `* BYE` au réveil
  suivant ou au renouvellement.
* Une veille compte dans la limite de connexions du compte (§15).

## 13. Recherche (décision **I17**, frontière avec le lot 9)

### 13.1. Ce que `SEARCH` sait faire au lot 8

| Critères | Où | Coût |
| :--- | :--- | :--- |
| Ensembles (`1:5`, `UID 4:*`, `$`), `ALL`, `ANSWERED`, `DELETED`, `DRAFT`, `FLAGGED`, `SEEN` et leurs `UN…`, `KEYWORD`, `UNKEYWORD`, `NEW`/`OLD`/`RECENT` (rev1 : `RECENT` toujours vide), `LARGER`, `SMALLER`, `BEFORE`, `ON`, `SINCE` (date interne), `SENTBEFORE`, `SENTON`, `SENTSINCE` (`Date`), `OLDER`, `YOUNGER` (WITHIN), `MODSEQ` (CONDSTORE), `EMAILID`, `THREADID` (OBJECTID), `NOT`, `OR`, conjonctions | SurrealQL : `fn::mail_message_search` (nouvelle) | Parcours du dossier par plages d'UID bornées ; aucune lecture de fichier |
| `FROM`, `TO`, `CC`, `BCC`, `SUBJECT` | SurrealQL, sur l'enveloppe en base (noms et adresses décodés) | Sous-chaîne sans casse (`string::lowercase`) : coûteuse sur un gros dossier (2,4 à 5,3 s pour 380 000 messages au lot 0) |
| `HEADER Message-ID`, `HEADER In-Reply-To`, `HEADER References` | SurrealQL, enveloppe | Idem |
| `HEADER <autre champ>`, `BODY`, `TEXT` | **Rust** : lecture des fichiers déchiffrés des seuls messages qui ont passé les autres critères, en-tête seul pour `HEADER`, corps décodé (jeux de caractères par `mail-parser`) pour `BODY` et `TEXT` | **Borné** (§13.2) |

Réponses : `ESEARCH` (rev2, ou demandé par `RETURN (MIN MAX COUNT ALL SAVE)`), `SEARCH` (rev1) ;
`SEARCHRES` (`SAVE`, puis `$` dans une commande suivante) ; `CHARSET` : `UTF-8` et `US-ASCII`
seulement, sinon `NO [BADCHARSET (UTF-8 US-ASCII)]`.

### 13.2. Bornes, pour une réponse honnête

Une recherche IMAP ne peut pas rendre un résultat partiel (rien dans la réponse ne le dirait).
Donc :

* métadonnées : au plus `imap.search_max_messages` messages parcourus (500 000), au plus
  `imap.search_timeout_seconds` (30 s) ; au-delà, `NO [LIMIT]` ;
* contenu (`BODY`, `TEXT`, `HEADER` hors enveloppe) : au plus
  `imap.search_content_max_messages` messages à lire (2 000) **et**
  `imap.search_content_max_bytes` octets (256 Mio) après application des autres critères ;
  au-delà, `NO [LIMIT]` (`MAIL_SEARCH_LIMIT`, nouveau), sans rien lire ;
* le texte cherché n'est **jamais** journalisé.

Conséquence assumée : `SEARCH TEXT "facture"` dans une boîte de réception de 50 000 messages est
refusé jusqu'au lot 9 ; Thunderbird cherche alors dans sa copie locale, Apple Mail et les
téléphones affichent « recherche sur le serveur indisponible ». Variante : refuser `BODY` et
`TEXT` en toutes circonstances jusqu'au lot 9 (question Q5).

### 13.3. Ce qui part au lot 9

Index plein texte (texte des corps et des pièces jointes), `SEARCH` sans les bornes du §13.2,
`SORT`, `THREAD`, `ESORT`, `SAVEDATE`, `FUZZY` ; `fn::mail_message_search` est alors réécrite en
place pour s'appuyer sur l'index (zéro dette : aucune seconde fonction).

## 14. Quota, espaces de noms, droits (décisions **I18**, **I19**)

### 14.1. `QUOTA` (RFC 9208)

Une racine par compte, nommée `""` ; ressource `STORAGE` (Kio) = `used_bytes` / `quota_bytes` du
compte (`fn::mail_quota_get`), `MESSAGE` non annoncée (aucune limite de nombre). Compte sans
quota : `GETQUOTAROOT` rend la racine sans ressource (permis). `SETQUOTA` → `NO [NOPERM]` (le
quota se règle par l'administration, lot 4). Le volume de l'organisation dans `lyxal_storage`
n'est pas montré (l'utilisateur n'y peut rien) ; un dépassement de l'organisation rend
`NO [OVERQUOTA]` comme celui du compte.

### 14.2. Espaces de noms et droits

`NAMESPACE` : personnel seulement. `ACL`, `MYRIGHTS`, `GETACL` : non annoncés, `BAD` (commande
inconnue). Dossiers partagés, boîtes de fonction (« contact@ » lue par plusieurs) et délégation :
plan à part (X2, question Q2) ; d'ici là, une boîte partagée se fait par un alias vers plusieurs
comptes (lot 4).

## 15. Limites, délais, mémoire (décisions **I22**, **I23**, **I30**, **I31**)

Section `[imap]` de l'hôte (par nœud, comme `[smtp]`) :

| Réglage | Défaut | Bornes | Modèle |
| :--- | -: | :--- | :--- |
| `max_line_bytes` | 65 536 | 8 192 à 1 048 576 | §4.3 |
| `max_command_bytes` | 1 048 576 | 65 536 à 16 Mio | Stalwart : 50 Mio |
| `max_append_bytes` | 52 428 800 | 1 Mio à 1 Gio | `smtp.max_message_bytes` |
| `max_auth_failures` | 3 | 1 à 10 | Stalwart : 3 |
| `unauthenticated_timeout_seconds` | 60 | 10 à 600 | Stalwart : 60 s |
| `authenticated_timeout_seconds` | 1 800 | 1 800 à 7 200 | RFC 9051 §5.4 : au moins 30 min ; Stalwart : 30 min |
| `idle_timeout_seconds` | 1 800 | 300 à 7 200 | RFC 2177 ; Stalwart : 30 min |
| `idle_keepalive_seconds` | 120 | 0 à 600 | Dovecot |
| `max_connections_per_account` | 20 | 1 à 1 000 | Stalwart : 16 par compte |
| `commands_per_minute_per_account` | 2 000 | 10 à 100 000 | Stalwart : 2 000 par minute ; au-delà, les réponses sont retardées (aucun refus) |
| `max_selected_messages` | 2 000 000 | 1 000 à 10 000 000 | §8.1 |
| `fetch_batch` | 500 | 50 à 5 000 | §9.1 |
| `max_binary_bytes` | 67 108 864 | 1 Mio à 1 Gio | §9.4 |
| `max_copy_messages` | 100 000 | 500 à 10 000 000 | §10.2 |
| `search_max_messages`, `search_timeout_seconds` | 500 000, 30 | — | §13.2 |
| `search_content_max_messages`, `search_content_max_bytes` | 2 000, 268 435 456 | — | §13.2 |
| `notify_coalesce_ms` | 100 | 10 à 5 000 | §12.3 |
| `write_attempts` | 5 | 1 à 10 | §10.5 |

* **Limites par compte, par nœud** : en mémoire comme celles du lot 3 ; sur plusieurs nœuds elles
  s'additionnent (limite connue, documentée ; le lot 21 décide d'un partage). Au-delà de
  `max_connections_per_account` : `NO [LIMIT]` à l'authentification, puis `* BYE`.
* **Mémoire** : réservation de base de la connexion (lot 3, 64 Kio), ensemble des UID (§8.1),
  tampons d'écriture des littéraux (64 Kio, réservés et rendus), `APPEND` (classe des messages
  reçus) ; aucune réponse entière gardée en mémoire. 1 000 sessions en veille sur un nœud tiennent
  dans le budget par défaut (§20).
* **Écriture bloquée** : 60 s (lot 3), puis fermeture.
* **Une commande à la fois** par connexion (comme Mox) : une commande envoyée avant la réponse
  de la précédente est lue après elle ; IMAP le permet, les logiciels ouvrent plusieurs connexions.
* **Aucune donnée personnelle au journal** (décision **I26**) : ni adresse, ni identifiant, ni nom
  de dossier, ni sujet, ni critère de recherche, ni étiquette de commande ; une ligne par session
  (réseau masqué, durée, commandes, octets, issue) et par commande lente (nom de la commande,
  durée, nombre de messages), au niveau `debug` le nom de la commande de chaque requête.

## 16. SurrealQL (`crates/lyxal_mail/`)

Schéma réécrit en place (§0.3), une seule migration, version `0.1.0`. Règles de SurrealDB 3.3.4
tenues (skill `lyxal-surrealdb`) : jamais `LET $event`, `$before`, `$after`, `$value`, `$input`,
`$parent`, `$self`, `$this` ni `$token` ; lectures par plages d'identifiants bornées (P1) ;
écriture principale de chaque fonction vérifiée (`MAIL_WRITE_FORBIDDEN`).

### 16.1. Tables et champs

| Table | Changement |
| :--- | :--- |
| `mail_subscription` (nouvelle) | §7.2 : `tenant`, `account`, `owner`, `path`, `created_at` ; lecture par la règle allégée (P1), écriture par les fonctions et les gardes ; supprimée avec le compte (référence en cascade) |
| `mail_mailbox` | **Retiré** : `subscribed`. **Nouveaux** : `keywords` (`array<string>`, mots-clés posés au moins une fois sur un message du dossier, triés, 1 000 au plus, tenus par les gardes à l'écriture d'un message ; jamais réduits sauf à la purge du dossier : RFC 9051 permet de garder des mots-clés sans message), `deleted_count` (messages `\Deleted`, tenu par les gardes comme `unseen`) ; permission de lecture allégée si la mesure du §7.1 l'exige (`owner`) |
| `mail_settings` | **Nouveau** : `max_keywords_per_mailbox` (1 000, 50 à 10 000 ; organisation plafonnée par l'installation) |

Les gardes (`fn::mail_counters_apply`) tiennent `keywords` et `deleted_count` dans la
transaction de chaque écriture de message, quelle qu'en soit l'origine ; le banc vérifie
« compteurs égaux au contenu réel » pour les deux.

### 16.2. Fonctions publiques nouvelles

| Fonction | Paramètres → résultat | Droit |
| :--- | :--- | :--- |
| `fn::mail_subscription_list` | `{ account (absent : celui de la session), after (curseur : chemin), limit (1 000, 2 000 au plus), language }` → `{ items: [{ path, exists }], next }` (page par chemin ; l'abonnement automatique d'un dossier créé n'est pas borné par `MAIL_SUBSCRIPTION_LIMIT`, la session suit `next`) | titulaire |
| `fn::mail_subscription_set` | `{ path, subscribed, account, language }` → `{ path, subscribed }` ; idempotente ; `MAIL_SUBSCRIPTION_LIMIT` | titulaire |
| `fn::mail_message_search` | `{ mailbox, criteria (arbre borné : 64 niveaux, 1 000 nœuds, 16 Kio sérialisés), uid_min, uid_max, limit (1 000 à 50 000 messages parcourus par appel), language }` → `{ uids: [int], scanned, next_uid (NONE à la fin) }` ; critères du §13.1 sauf ceux du contenu ; parcours par plages d'UID bornées | titulaire |

### 16.3. Fonctions étendues

| Fonction | Extension |
| :--- | :--- |
| `fn::mail_mailbox_create` | `path` (exclusif de `name` + `parent`) : parents manquants créés dans la transaction, 16 niveaux au plus ; abonnement créé ; `subscribed` retiré |
| `fn::mail_mailbox_update` | `path` (renommage et déplacement en un appel, parents créés) ; abonnements du chemin et des sous-chemins déplacés ; `subscribed` retiré |
| `fn::mail_mailbox_get`, `fn::mail_mailbox_list` | rendent `deleted_count`, `keywords` et `keywords_full` (limite du dossier atteinte : `\*` retiré de `PERMANENTFLAGS`) ; plus `subscribed` |
| `fn::mail_message_list` | `fields` : `uid`, `flags` en plus de `summary`, `full` ; `uids` (1 à 1 000) en plus des plages ; `limit` jusqu'à 50 000 pour `uid`, 5 000 pour `flags` |
| `fn::mail_message_flags_set` | `{ mailbox, uids }` en plus de `messages` ; résultat `updated` étendu des drapeaux et mots-clés après changement ; tient `keywords` du dossier (limite `MAIL_KEYWORD_LIMIT`) |
| `fn::mail_message_copy`, `fn::mail_message_move` | `{ mailbox, uids }` en plus de `messages` ; résultat étendu de l'UIDVALIDITY de la cible |
| `fn::mail_message_expunge` | `uids` (en plus de `messages`) ; mode `all: true` (tous les messages du dossier, 500 par appel, `more`) |
| `fn::mail_settings_set`, `fn::mail_settings_get` | `max_keywords_per_mailbox` |

`messages` (identifiants de fiches) reste la forme de JMAP (lot 12) ; `{ mailbox, uids }` celle
d'IMAP : deux usages réels, une seule règle (la fonction ramène `uids` aux fiches par
`fn::mail_message_key`, puis le même code).

**Fonctions internes** (`COMMENT` « Interne ») : `fn::mail_search_match` (évalue un arbre de
critères sur une fiche), `fn::mail_message_uids_resolve` (`{ mailbox, uids }` → fiches lisibles,
UID absents ignorés), `fn::mail_subscription_key`.

Toutes : `$params: object`, entrées par `fn::validation_fields_execute` (fonctions appelées à
chaque commande) ou `fn::validation_object_execute` (dossiers), `fn::result_ok` /
`fn::error_result`, `COMMENT`, écriture principale vérifiée, moins de 300 lignes
(`fn::mail_message_search` découpée : lecture d'une fenêtre, évaluation par
`fn::mail_search_match`).

### 16.4. Erreurs `MAIL_*` nouvelles (`error/<thème>/`)

| Code | Thème | Cas | Réponse IMAP |
| :--- | :--- | :--- | :--- |
| `MAIL_SUBSCRIPTION_LIMIT` | `dossiers` | Plus de 2 000 abonnements | `NO [LIMIT]` |
| `MAIL_SEARCH_LIMIT` | `messages` | Recherche au-delà des bornes du §13.2 (levée par la fonction pour les métadonnées, par la session pour le contenu) | `NO [LIMIT]` |

Master data rejouable (`IF !record::exists(...) THEN (CREATE ...) END;`), français et anglais ;
jamais rendues telles quelles à un logiciel. Total : 61 codes `MAIL_*`. Correspondance des codes
existants vers IMAP (une table dans `lyxal_mail::imap::errors`, essayée code par code) :
`MAIL_MAILBOX_NOT_FOUND` → `NO [NONEXISTENT]` (ou `[TRYCREATE]` pour une cible de
`COPY`/`MOVE`/`APPEND`) ; `MAIL_MAILBOX_EXISTS` → `[ALREADYEXISTS]` ; `MAIL_MAILBOX_HAS_CHILDREN`
→ `[HASCHILDREN]` ; `MAIL_MAILBOX_PROTECTED` → `[CANNOT]` ; `MAIL_MAILBOX_ROLE_TAKEN` →
`[USEATTR]` ; `MAIL_MAILBOX_LIMIT`, `MAIL_KEYWORD_LIMIT`, `MAIL_MAILBOX_UID_EXHAUSTED`,
`MAIL_MESSAGE_BATCH_TOO_LARGE` → `[LIMIT]` ; `MAIL_QUOTA_EXCEEDED` → `[OVERQUOTA]` ;
`MAIL_MESSAGE_TOO_LARGE` → `[TOOBIG]` ; `MAIL_MESSAGE_MALFORMED` → `[PARSE]` ;
`MAIL_PERMISSION_DENIED`, `MAIL_WRITE_FORBIDDEN` → `[NOPERM]` ; `MAIL_CONTENT_UNAVAILABLE`,
`MAIL_ACCOUNT_DISABLED`, `MAIL_ACCOUNT_DELETING`, panne de la base → `[UNAVAILABLE]` ;
`MAIL_CONTENT_CORRUPTED` → fermeture de la connexion au milieu de la réponse (§9.2) ;
`MAIL_CHANGES_TOO_OLD` → repli du §11.3 ; `MAIL_MESSAGE_NOT_FOUND` → ignoré (`UID`) ou
`[EXPUNGEISSUED]` ; `MAIL_INVALID_PARAMETERS` → `BAD` ; tout autre code → `NO [SERVERBUG]` et
compteur d'erreur (aucune erreur silencieuse).

### 16.5. Événements (décision **I29**)

**Aucun événement nouveau** : lire, ranger ou marquer un message n'intéresse aucun autre module
et publierait des données de comportement. Les événements existants sont inchangés
(`mail.message.received` reste publié pour les seules remises SMTP, jamais pour un `APPEND`,
une copie ou un déplacement). La veille passe par `LIVE SELECT` (§12), pas par `lyxal_event`.

### 16.6. Permissions (`seeds/mail_auth.surql`)

**Aucune permission nouvelle** : IMAP exige `mail.mailbox.access` (existante, portée
organisation, utilisable par mot de passe d'application, rôles membre et administrateur). Le
texte de sa description est complété (« … y compris par un logiciel de courrier (IMAP) »), seed
rejouable sans écrasement d'une fiche personnalisée (forme `IF !record::exists`). Un
administrateur d'organisation ne lit toujours aucune boîte (M11).

## 17. Rust (`lyxal_mail`, `lyxal_mail_proto`)

### 17.1. `lyxal_mail_proto`

Modules `imap` et `sasl` du §4 ; cibles de fuzzing ; `SOURCES.md` (fichiers portés de Stalwart,
cas de Mox transposés). Aucune dépendance nouvelle.

### 17.2. `lyxal_mail`

| Élément | Contenu |
| :--- | :--- |
| `models/subscription.rs` | `SubscriptionListParams` / `SubscriptionPage { items: Vec<Subscription { path, exists }> }` ; `SubscriptionSetParams` / `SubscriptionState` |
| `models/message.rs` (étendu) | `MessageListParams { …, fields: MessageFields (Uid, Flags, Summary, Full), uids: Option<Vec<u32>> }` ; `MessageUid`, `MessageFlagsRow` ; `MessageSearchParams { mailbox, criteria: SearchCriteria, uid_min, uid_max, limit }` / `MessageSearchPage { uids, scanned, next_uid }` ; `MessageTarget` (`Messages(Vec<…>)` ou `Uids { mailbox, uids }`) pour `_flags_set`, `_copy`, `_move`, `_expunge` ; résultats étendus |
| `models/mailbox.rs` (étendu) | `deleted_count`, `keywords`, `keywords_full` ; `MailboxCreateParams::path`, `MailboxUpdateParams::path` ; `subscribed` retiré |
| `MailStore` | Un wrapper d'une ligne par fonction nouvelle (`self.call_fn("mail_subscription_list", params).await`) |
| `login` | `MailAuthenticator`, `MailUser`, `LoginAttempt`, `LoginRefusal` (§5.2), remplacent ceux de `submission` |
| `imap::ImapHandler` | `SessionHandler` des écoutes `imap` ; `ImapConfig` (section `[imap]`), `ImapServices { store (session système), content: MailContent, ingest: MailIngest, budget, blocks, authenticator, changes: ChangeHub }` |
| `imap::session` | Machine d'états (non authentifié, authentifié, sélectionné, fin), lecture des commandes par `lyxal_mail_proto::imap::Receiver`, une commande à la fois, délais, limites, renouvellement du jeton |
| `imap::selected` | `SelectedMailbox` : `RoaringBitmap` des UID, numéro de référence, mots-clés, effacements en attente, tailles `BINARY` (§8, §9.4) |
| `imap::fetch` | Lots de métadonnées, sections (porté de Stalwart `op/fetch/{section,structure}.rs`), `ENVELOPE`, `BODYSTRUCTURE`, lecture par plage, décodage `BINARY`, littéraux en flux |
| `imap::mailbox` | `LIST`, `LSUB`, `STATUS`, `CREATE`, `DELETE`, `RENAME`, `SUBSCRIBE`, `UNSUBSCRIBE`, `NAMESPACE` |
| `imap::write` | `STORE`, `COPY`, `MOVE`, `EXPUNGE`, `UID EXPUNGE`, `CLOSE`, `APPEND`, rejeux sur conflit |
| `imap::sync` | `CONDSTORE`, `QRESYNC`, repli du §11.3 |
| `imap::idle` | `IDLE`, `ChangeHub`, `ImapChangesWorker` (`LyxalWorker` `lyxal_mail:mail.imap_changes`, `LIVE SELECT` sur une connexion fixe fournie par l'hôte) |
| `imap::search` | Traduction des critères vers `fn::mail_message_search`, lecture bornée du contenu |
| `imap::errors` | Correspondance `MAIL_*` → réponses IMAP (§16.4) |
| `imap::metrics` | `ImapMetrics` (§18.3) |
| `MailError` | Codes nouveaux ; `is_retryable()` vrai pour les conflits de transaction (déjà) |

Aucun `panic!`, aucun `raw_query()`, aucune tâche hors `LyxalWorker` et `JoinSet` des écoutes ;
la requête `LIVE SELECT` est une chaîne constante (comme `FeedHubWorker`), sans paramètre venu
d'un client.

### 17.3. Ce qui est porté, ce qui est écrit pour Lyxal

| Élément | Nature | Source |
| :--- | :--- | :--- |
| `lyxal_mail_proto::imap::{receiver, parser, response}` | **porté** (types adaptés) | Stalwart `imap-proto` (`3adead9`) |
| `lyxal_mail::imap::fetch` (sections, structure) | **porté** (types adaptés) | Stalwart `imap/src/op/fetch/{section,structure}.rs` |
| Reste de `lyxal_mail::imap` | **modèle** | Stalwart `imap/src/{core,op}` ; Mox `imapserver/{server,fetch,search,list}.go` |
| Essais de dialogue | **porté** (cas transposés) | Mox `imapserver/*_test.go` (MIT) |
| `lyxal_mail::login` | écrit pour Lyxal (renommage du lot 6) | — |

### 17.4. Dépendances

Aucune nouvelle dans `Cargo.lock`. `lyxal_mail_proto` : `encodify` et `hashify` deviennent des
dépendances directes (déjà dans l'arbre par `mail-parser`) ; `bytes` (déjà dans l'arbre).
`lyxal_mail` : `roaring` 0.11 devient une dépendance directe (déjà dans l'arbre par
`surrealdb-core`, `MIT OR Apache-2.0`). `cargo deny check licenses`,
`check_crypto_dependencies.py` et `check_agpl_isolation.py` inchangés.

## 18. Hôte `lyxal-groupware`

### 18.1. Branchement

* Écoutes `protocol = "imap"` : `ImapHandler` au lieu de `UnavailableHandler` (qui reste pour
  `pop3` et `managesieve` jusqu'aux lots 9 et 10).
* Authentification : le `GroupwareAuthenticator` du lot 6 implémente `MailAuthenticator`
  (§5.2) ; construit dès qu'une écoute `submission` ou `imap` existe ; sans clé applicative :
  démarrage refusé (`GROUPWARE_APPLICATION_KEY_MISSING`).
* Worker `lyxal_mail:mail.imap_changes` enregistré quand une écoute `imap` existe, sur la
  connexion fixe de la base (`Database::fixed`).
* `MailContent` et `MailIngest` du nœud (stockage chiffré, budget) remis au handler.
* `development.toml` : écoutes `imap` (1143, STARTTLS) et `imaps` (1993, implicite) déjà
  déclarées, désormais servies ; `production.toml` : exemple 993 décommenté en commentaire
  explicatif.

### 18.2. Configuration

Section `[imap]` du §15, contrôlée au démarrage (`GROUPWARE_CONFIGURATION_INVALID`, réglage
fautif nommé au journal). Rien dans l'environnement hors les listes déjà admises.

### 18.3. Santé, mesures, journal

* Sonde de `lyxal_mail` : « dégradé » si la requête `LIVE` des notifications est inactive depuis
  plus d'une minute (veille par relecture toutes les 30 s), en plus des causes actuelles.
* `/metrics`, sous `mail.imap` : sessions ouvertes, en veille, par état ; authentifications par
  issue (`ok`, `invalid`, `forbidden`, `locked`, `unavailable`) ; commandes par nom et par issue
  (`ok`, `no`, `bad`) ; durée des commandes (`SELECT`, `FETCH`, `STORE`, `SEARCH`, `APPEND`) ;
  octets envoyés et reçus ; messages lus, déposés, déplacés, effacés ; recherches refusées par
  borne ; conflits rejoués et refusés ; notifications reçues, réveils, relectures, reprises de
  la requête `LIVE`, délai entre une écriture et le réveil (mesuré par l'horodatage du numéro de
  modification si disponible, sinon non mesuré). Aucune adresse, aucun compte, aucun dossier.
* Journal : décision I26 (§15).

## 19. Essais

Aucun essai automatique n'appelle un service réel (programme §8) : clients IMAP scriptés sur de
vraies sockets, base embarquée et serveur SurrealDB 3.3.4 (`ws://`) pour les mesures et les essais
à deux nœuds.

**Syntaxe** (`lyxal_mail_proto`, 8a) : §4.5 (unitaires, exemples des RFC, cas de Mox, propriétés,
fuzzing, oracle `imap-codec` à la main).

**SurrealQL** (`crates/lyxal_mail/tests/`, 8b) : `imap.test.surql` (abonnements : nom inexistant,
suppression du dossier gardant l'abonnement, renommage déplaçant les abonnements des
sous-chemins, limite ; création par chemin : parents créés, rôle sur le dernier, chemin existant,
16 niveaux ; renommage par chemin ; `keywords` et `deleted_count` égaux au contenu réel après
chaque écriture, limite du dossier ; projections `uid` et `flags`, `uids` épars et absents ;
`{ mailbox, uids }` des quatre écritures, UID absents ignorés ; `expunge` en mode `all` par lots ;
recherche : chaque critère du §13.1, `NOT`, `OR`, arbre trop profond, plages, `next_uid`,
`MAIL_SEARCH_LIMIT`) ; `dossiers`, `messages`, `droits`, `organisations`, `plages` complétés
(chaque fonction nouvelle et étendue appelée sous le titulaire, un autre membre, un
administrateur, une autre organisation, le compte de service, la session système ; aucune
lecture d'une autre boîte ; écritures filtrées → `MAIL_WRITE_FORBIDDEN`) ; mesure de la
projection `flags` et de `fn::mail_message_search` sur 100 000 messages
(`scripts/bench/mailbox/bench_mail_module.py` étendu, §20).

**Rust** :

* `lyxal_mail::login` (8c) : dépôt du lot 6 inchangé dans ses essais (`apps/lyxal-groupware/tests/
  it/submission.rs`) après le renommage.
* `lyxal_mail::imap` (8c à 8e), dialogues scriptés sur de vraies sockets dans l'hôte
  (`apps/lyxal-groupware/tests/it/imap*.rs`) et essais de module (`crates/lyxal_mail/tests/it/
  imap*.rs`) :
  * connexion : capacités avant et après TLS, `LOGINDISABLED`, `LOGIN` et `AUTHENTICATE` refusés
    en clair, `STARTTLS` avec entrée lue d'avance refusée (lot 3), `LOGIN`, `AUTHENTICATE PLAIN`
    avec et sans réponse initiale, mot de passe faux, révoqué pendant une session (`BYE` à la
    commande suivante), sans `mail.mailbox.access`, troisième échec, compte désactivé, limite de
    connexions par compte, délais ;
  * dossiers : `LIST` (jokers, `RETURN`, `SPECIAL-USE`, `STATUS`, `SUBSCRIBED`, `\NonExistent`),
    `CREATE` avec parents et `USE`, `DELETE` (parent, non vide de 1 200 messages, boîte de
    réception, dossier sélectionné), `RENAME` (sous-dossiers, `INBOX` refusé), noms UTF-8 et
    UTF-7 modifié, noms interdits ;
  * sélection et lecture : `SELECT`/`EXAMINE` (réponses rev1 et rev2), `FETCH` de chaque élément,
    sections partielles, `BINARY` (Base64, quoted-printable, encodage inconnu), `\Seen` posé ou
    non (`PEEK`, `EXAMINE`), message de 25 Mio lu en flux (mémoire bornée), segment chiffré
    altéré (connexion fermée, jamais de réponse complète), `ENVELOPE` et `BODYSTRUCTURE`
    comparés à ceux de Mox sur le corpus `mail-parser` (lot 4) ;
  * écritures : `STORE` (`+FLAGS`, `-FLAGS`, `FLAGS`, `.SILENT`, `UNCHANGEDSINCE` et `MODIFIED`,
    mot-clé au-delà de la limite), `COPY` et `MOVE` (`COPYUID`, plus de 500 messages,
    compensation d'un `COPY` en échec, cible absente `TRYCREATE`), `EXPUNGE`, `UID EXPUNGE`,
    `CLOSE`, `APPEND` (`APPENDUID`, littéral trop gros refusé avant lecture, littéral non
    synchronisé de plus de 4 096 octets, quota) ;
  * vue : un message effacé par une autre session pendant un `FETCH` non UID (`EXPUNGEISSUED`, pas
    d'`EXPUNGE` avant la fin), numéros de séquence exacts après effacements, `SEARCHRES` ;
  * synchronisation (8d) : exemples de la RFC 7162 rejoués, `QRESYNC` après purge des pierres
    tombales (§11.3), `VANISHED (EARLIER)` ;
  * veille (8d) : message remis par SMTP (lot 5) pendant `IDLE` → `EXISTS` en moins d'une seconde ;
    drapeau posé par une seconde session → `FETCH (FLAGS)` ; rafale de 500 drapeaux → une seule
    relecture ; **deux nœuds sur la même base** (remise sur l'un, veille sur l'autre) ; coupure de
    la requête `LIVE` (repli par relecture, sonde « dégradé », reprise) ; jeton renouvelé pendant
    une veille de plus de 15 min (temps simulé) ;
  * conflits (8d) : 50 remises par seconde et changements de drapeaux simultanés dans un compte
    (§10.5) ;
  * recherche (8e) : chaque critère, bornes (`NO [LIMIT]`), `CHARSET` refusé, `ESEARCH` et
    `SEARCH` selon la version ;
  * sécurité : aucune lecture d'une boîte d'un autre membre ou d'une autre organisation par aucun
    chemin (`SELECT` d'un nom forgé, `UID FETCH` d'UID d'un autre dossier) ; littéraux et lignes
    au-delà des bornes ; commande de 100 Mio sans fin de ligne (mémoire bornée, fermeture) ;
    1 000 connexions ouvertes qui ne disent rien (délai avant authentification) ; aucune adresse,
    aucun nom de dossier ni aucun critère dans le journal capturé.
* `lyxal-groupware` : configuration (`[imap]`, bornes, clé applicative exigée avec une écoute
  `imap`), bout en bout du binaire sur les ports 1143 et 1993.

**Conformité** (décision **I27**, 8e) : banc **`imaptest`** (Dovecot ; `MIT`, il lie des
bibliothèques de Dovecot sous `MIT` ou `LGPL-2.1`, vérifié le 30 novembre 2026, annexe A.3),
lancé comme **outil extérieur**, jamais lié à notre code : script
`scripts/conformance/imaptest.sh` (construction depuis les sources à un commit figé dans un
conteneur, sur le modèle de `Dockerfile.imaptest` de Mox ; boîte de départ `imaptest.mbox` du
dépôt d'imaptest ; deux modes : scripts de conformité `test=` filtrés sur les extensions
annoncées, puis charge à 10 clients pendant 5 minutes). **Hors CI au lot 8** (il télécharge ses
sources, et la CI n'appelle pas Internet, P10) : lancé à la main à la fin de 8e, résultats notés
dans le `README.md` ; entrée en CI au lot 21 avec une image préparée (question Q4).

`scripts/ci/ci_local.sh` vert avant chaque demande de fusion ; `cargo deny check licenses` ;
`check_crypto_dependencies.py` ; `check_agpl_isolation.py`.

## 20. Mesures et objectifs

Machine de développement à 4 cœurs partagés (référence des lots 4 à 6 ; à refaire sur la machine
de référence), serveur SurrealDB 3.3.4 en mémoire par `ws://`, pool de 8 connexions ; boîte de
100 000 messages (banc du lot 4, `--fast-load`), boîte de réception de 38 000 messages. Banc
Rust : `crates/lyxal_mail/tests/it/imap_load.rs` (binaire d'essai optimisé, hors CI, comme
`smtp_load.rs`), client scripté.

| Mesure | Objectif |
| :--- | :--- |
| Authentification (`LOGIN` → `OK`), session de l'utilisateur ouverte | p95 ≤ 50 ms (sinon repli du §5.3) |
| `SELECT` d'un dossier de 100 000 messages (liste des UID comprise) | ≤ 1,5 s p95 |
| `UID FETCH 1:* (UID FLAGS MODSEQ)` sur 100 000 messages | ≤ 10 s ; ≤ 5 s sur la machine de référence |
| `UID FETCH` de 50 messages (`ENVELOPE BODYSTRUCTURE INTERNALDATE RFC822.SIZE FLAGS`) | ≤ 150 ms p95 |
| `UID FETCH n BODY.PEEK[]` d'un message de 10 Kio | ≤ 30 ms p95 |
| Message de 25 Mio lu en flux, 50 sessions simultanées | mémoire du nœud sous le budget, aucune croissance après la fin |
| `UID STORE n +FLAGS (\Seen)` | ≤ 30 ms p95 |
| `LIST "" "*" RETURN (STATUS (MESSAGES UNSEEN))`, 200 dossiers | ≤ 100 ms p95 (sinon règle allégée sur `mail_mailbox`, §7.1) |
| Délai entre l'inscription d'un message et `* n EXISTS` en veille | p95 ≤ 1 s (même nœud), ≤ 2 s (autre nœud) |
| 1 000 sessions en veille sur un nœud | mémoire ≤ 25 % du budget par défaut (512 Mio) ; processeur au repos < 5 % d'un cœur |
| `EXPUNGE` de 10 000 messages `\Deleted` dans un dossier de 100 000 | ≤ 30 s (point ouvert du lot 4) |
| `SEARCH UNSEEN` dans 100 000 | ≤ 2 s ; `SEARCH FROM "x"` : ≤ 10 s |
| Conflits (§10.5) | **0** écriture IMAP refusée après rejeux |
| `imaptest`, scripts de conformité filtrés | **0** échec non expliqué ; écarts listés dans `README.md` |
| `imaptest`, charge 10 clients × 5 min | **0** erreur de protocole, **0** incohérence signalée |
| Isolation | **0** lecture d'une autre boîte sur toute la matrice du §19 |

Résultats et date dans `crates/lyxal_mail/README.md` (« Mesures d'IMAP »).

## 21. Découpage en demandes de fusion (décision **I28**)

| PR | Contenu | Touche | Taille estimée |
| :- | :--- | :--- | :-: |
| **8a** | Syntaxe IMAP portée (récepteur, analyseurs, réponses, UTF-7 modifié, dates), module `sasl` commun (lecture de `PLAIN` sortie de `smtp::auth`), essais, fuzzing, `SOURCES.md`, revérification du tri `LicenseRef-SEL` | `lyxal_mail_proto` | L (≈ 10 000 lignes, dont ≈ 7 500 portées) |
| **8b** | SurrealQL (§16) : `mail_subscription`, `keywords`, `deleted_count`, réglage, fonctions étendues et nouvelles, recherche sur les métadonnées, erreurs, banc ; modèles et wrappers Rust ; appelants de `subscribed` mis à jour ; mesures §20 côté base, écart membre / système analysé (§5.3) | `lyxal_mail` | M (≈ 5 000) |
| **8c** | `lyxal_mail::login` (renommage) ; session IMAP : connexion, authentification, dossiers, sélection, `FETCH`, `STORE`, `COPY`, `MOVE`, `EXPUNGE`, `APPEND`, quota, `ID`, `ENABLE`, limites et délais ; hôte (`[imap]`, écoutes servies, clé applicative) ; essais §19 ; capacités **sans** `CONDSTORE`, `QRESYNC`, `IDLE` | `lyxal_mail`, `lyxal-groupware` | L (≈ 9 000) |
| **8d** | `CONDSTORE`, `QRESYNC`, repli après purge ; `IDLE`, worker et hub des notifications, repli par relecture, sonde ; essais à deux nœuds ; rejeux et mesure des conflits | `lyxal_mail`, `lyxal-groupware` | M (≈ 5 000) |
| **8e** | `SEARCH` (`ESEARCH`, `SEARCHRES`, `WITHIN`, bornes, lecture bornée du contenu) ; `imaptest` (script, passage à la main) et corrections ; oracle `imap-codec` ; mesures finales ; documents | `lyxal_mail`, `lyxal-groupware`, `scripts/conformance`, `tools/` | M (≈ 4 500) |

Ordre : 8a et 8b en parallèle ; puis 8c ; puis 8d ; puis 8e. Chaque demande compile, passe la CI
et laisse le dépôt cohérent ; **utilisable seule** : après 8c, Thunderbird lit, range et dépose
(nouveau courrier vu au prochain `NOOP` ou au relevé périodique du logiciel) ; après 8d, il arrive
en une seconde et les téléphones synchronisent vite ; 8e ajoute la recherche et la conformité
mesurée. Taille totale : **XL** (≈ 33 500 lignes, essais compris), conforme au programme (lot XL).

## 22. Documents mis à jour

`crates/lyxal_mail/{README,ROADMAP,SOURCES}.md` (IMAP, abonnements, mesures, points ouverts,
essais réels du lot 8 ; Stalwart `imap` et Mox `imapserver` inscrits au registre ; points du lot 4
tranchés : coût de l'effacement mesuré, dépôt du titulaire hors de l'ordre par compte, écart
membre / système) ; `crates/lyxal_mail_proto/{README,ROADMAP,SOURCES}.md` (syntaxe IMAP portée,
`sasl`) ; `apps/lyxal-groupware/{README,ROADMAP,SOURCES}.md` (écoutes `imap` servies, `[imap]`,
clé applicative, notifications) ; `docs/PRODUCTION-CHECKLIST.md` (ports 143 et 993, certificat,
répartiteur et PROXY, réglages de veille des répartiteurs : délai d'inactivité supérieur à
`idle_keepalive_seconds`) ; `crates/lyxal_auth/README.md` (§3 ter : IMAP vérifie aussi les mots de
passe d'application, `AppProtocol::Imap`) ; `.agents/AGENTS.md` §6 (`lyxal_mail` : IMAP ;
`lyxal_mail_proto` : syntaxe IMAP ; `lyxal-groupware` : IMAP servi) ;
`docs/14-roadmap/ROADMAP_NOYAU.md` ; `implementation_plan.md` racine (lot 8 réalisé ; P6 (h)
retirée si le CTO valide Q6 ; écarts X2 et X3 reportés dans les lignes des lots 9 et 12). Ce plan
est supprimé après la fusion de 8e.

## 23. Risques

| Risque | Ce qu'il faut savoir | Parade |
| :--- | :--- | :--- |
| **Compatibilité des logiciels** | Chaque logiciel a ses habitudes (Outlook et ses dossiers, Apple Mail et ses en-têtes, Thunderbird et ses mots-clés), souvent hors des RFC | Rev1 et rev2 ; Stalwart et Mox comme modèles (déjà éprouvés par ces logiciels) ; `imaptest` ; essais réels (§24) ; écarts notés |
| **Perte ou doublon apparent** | Un numéro de séquence faux fait afficher ou effacer le mauvais message | Règles de la vue (§8.2) portées des deux modèles ; essais de concurrence ; `imaptest` (il vérifie la cohérence entre clients) |
| **Performances des grosses boîtes** | Première synchronisation de 100 000 messages ; coût par fiche sous la session d'un membre | Projections légères, ensemble compressé, lots, mesures et replis (§5.3, §7.1, §20) |
| **Conflits avec les remises** | Numéro de modification unique par compte (M6) | Rejeux, mesure, repli proposé au CTO (§10.5) |
| **Connexions longues** | Des centaines de veilles par nœud, des jetons qui expirent | Hub unique par nœud, renouvellement, limites par compte, signe de vie, mesure §20 |
| **Attaques sur la syntaxe** | Port exposé à Internet ; littéraux énormes, lignes sans fin, arbres de recherche profonds | Bornes du §4.3 avant toute lecture ; `LITERAL-` ; fuzzing ; délais |
| **Mot de passe volé** | Un mot de passe d'application lit toute la boîte | Révocation immédiate (`BYE`), permissions par mot de passe, blocage par adresse dans `lyxal_auth`, journal des connexions (`client_name`, adresse) |
| **Recherche bornée mal comprise** | `NO [LIMIT]` sur `TEXT` jusqu'au lot 9 | Texte de réponse clair, documenté ; question Q5 |
| **`LIVE` sur une base en grappe** | Non vérifié sur SurrealDB distribué | Repli par relecture (§12.3), sonde ; essai à faire avant toute base en grappe |
| **Licence** | Code porté AGPL dans `lyxal_mail_proto` | Déjà AGPL (P2) ; aucune partie `LicenseRef-SEL` ; registre `SOURCES.md` |

## 24. Essais réels (ROADMAP, décisions P11, P12)

**Ils attendent les moyens que seul le CTO peut fournir (P11)** : le domaine d'essai et un
certificat reconnu pour le nom du serveur IMAP (Outlook et iOS refusent un certificat
auto-signé ou demandent une confirmation), le port 993 joignable depuis Internet (le **nouvel
Outlook** pour Windows et Outlook pour mobile passent par les serveurs de Microsoft, qui se
connectent eux-mêmes au serveur IMAP : à revérifier), et les appareils et logiciels réels. Les
lignes existantes de `crates/lyxal_mail/ROADMAP.md` (lot 8) sont détaillées ainsi :

| Préalable | Action | Résultat attendu |
| :--- | :--- | :--- |
| Thunderbird (dernière version, Windows ou Linux), mot de passe d'application | Ajouter le compte (serveurs saisis à la main jusqu'au lot 13), lire, marquer, déplacer, supprimer, vider la corbeille, laisser en veille une nuit | Synchronisation juste ; nouveau courrier en veille en quelques secondes ; aucun message en double ni perdu ; `CONDSTORE` / `QRESYNC` utilisés (journal `debug`) |
| Apple Mail (macOS) et Mail d'iOS | Idem ; brouillons, envoyés (via `APPEND`) ; recherche sur le serveur | Dossiers spéciaux reconnus ; recherche dans l'objet et l'expéditeur ; `NO [LIMIT]` sur le texte rendu proprement |
| Outlook classique (Windows) et nouvel Outlook | Idem ; dossiers créés par Outlook | Dossiers reconnus ou créés avec leur rôle ; `LITERAL-` sans gêne |
| Thunderbird pour Android (ex-K-9), application Gmail en compte IMAP | Idem, avec coupures de réseau | Reprise rapide après une coupure ; veille tenue derrière le réseau mobile (signe de vie) |
| Deux logiciels sur la même boîte | Marquer lu sur l'un, effacer sur l'autre | État égal sur les deux en une seconde |
| Boîte de 100 000 messages importée | Première synchronisation de Thunderbird | Durée relevée ; aucune erreur |
| Répartiteur avec PROXY devant 993 | Connexion par le répartiteur | Adresse réelle du client dans le journal de `lyxal_auth` |

Les journaux de ces sessions (commandes reçues, sans contenu) alimentent les essais de syntaxe
(`crates/lyxal_mail_proto/ROADMAP.md`, ligne « Enregistrer leurs dialogues IMAP »).

## 25. Ce qui n'a pas pu être vérifié

* **Rien n'a été compilé ni exécuté** ; tailles et objectifs sont des estimations.
* Stalwart `imap` : `core/{view,mailbox,session,client}.rs`, `op/{idle,search,copy_move,append,
  select}.rs` lus par leurs imports et leur taille, pas ligne à ligne ; `op/fetch/{section,
  structure}.rs` lus par leurs imports : l'effort d'adaptation de leurs types est estimé.
* Les extraits propriétaires retirés de `op/{acl,append,copy_move}.rs` ne sont pas lus (par
  règle) ; leur objet (quotas par organisation, d'après le programme §3.1) est supposé.
* `imaptest` : licence lue en ligne (`COPYING`, `COPYING.MIT`, branche `main`) ; commit non lu
  (API GitHub fermée à cette session), à figer en 8e ; licence exacte des bibliothèques de
  Dovecot qu'il lie (« MIT ou LGPLv2.1 » selon son `COPYING`) non relue fichier par fichier ;
  contenu de ses scripts de conformité et filtrage par extension non vérifiés.
* `imap-codec` (oracle) : version et licence de mémoire et d'après l'étude du lot 0
  (`RECHERCHE_SOURCES.md` : 1.0.0, `MIT OR Apache-2.0`) ; à revérifier à l'écriture de l'outil.
* SurrealDB 3.3.4 : coût de la projection `flags` et de l'ensemble des UID sous la session d'un
  membre ; cause de l'écart de 0,3 ms par fiche ; comportement de `LIVE SELECT` avec projection
  sur `mail_account` à fort débit d'écriture, sur plusieurs nœuds de `lyxal-groupware`, et sur une
  base en grappe ; coût de `fn::mail_can` par fiche dans `LIST` ; latence d'une notification.
* `roaring` 0.11 : opérations `rank` / `select` et leur coût, d'après la documentation de mémoire.
* Comportements des logiciels cités (Thunderbird, Apple Mail, Outlook, nouvel Outlook passant par
  les serveurs de Microsoft, applications Android) : **de mémoire**, à confirmer aux essais réels.
* Points de norme à relire pendant l'écriture : RFC 9051 §5.4 (délai de 30 min), §7.5.1 (moment
  des `EXPUNGE`), §6.3.4 (`DELETE` d'un dossier parent), §6.3.5 (`RENAME INBOX`), codes
  `HASCHILDREN` et `USEATTR` (RFC 9051, 6154) ; RFC 6851 (déplacement partiel) ; RFC 7162 §4
  (longueur des lignes), §3.2.10 (`VANISHED` d'UID inexistants) ; RFC 7888 §4 (`LITERAL-` et
  refus d'un littéral non synchronisé) ; RFC 6855 §5 (en-têtes UTF-8 vers un client sans
  `UTF8=ACCEPT`). Numéros de RFC relevés dans les commentaires de Mox (`server.go`, vérifiés) :
  9051, 3501, 5161, 7888, 2177, 4959, 3516, 3691, 4315, 4731, 5182, 6851, 6855, 5258, 6154, 5819,
  7677, 5802, 2195, 2971, 7889, 7162, 8438, 9208, 5464, 8514, 5032, 2342, 9590, 3502, 8508, 8970,
  9585, 7377, 5465, 9586, 4978, 3348, 4466. **De mémoire** : 4314, 5256, 5267, 5957, 8474, 5530,
  4469, 7628, 8437, 9698, 5051, 6186, 4616, 5228, et l'état (RFC ou brouillon) de `UIDBATCHES`.

## 26. Décisions soumises au CTO

| N° | Question | Recommandation |
| :- | :--- | :--- |
| **I1** | Porter ou écrire sur le modèle ? | **Porter** la syntaxe de Stalwart `imap-proto` (AGPL, en-têtes gardés, trois dépendances internes remplacées) et la lecture des sections (`op/fetch/{section,structure}.rs`) ; **écrire pour Lyxal** le reste de la session sur le modèle de Stalwart `imap` et de Mox `imapserver` ; cas d'essai de Mox transposés ; tout inscrit dans les `SOURCES.md` (X5) |
| **I2** | Versions | IMAP4rev2 et IMAP4rev1, les deux annoncées (§3.1) |
| **I3** | Extensions | Celles du §3.2 au lot 8 ; celles du §3.3 reportées avec leur lot |
| **I4** | Littéraux | `LITERAL-` (4 096 octets non synchronisés), refus d'un gros littéral avant lecture (X6) |
| **I5** | Authentification | `LOGIN` et `AUTHENTICATE PLAIN` (SASL-IR) après TLS seulement, mots de passe d'application, permission `mail.mailbox.access`, trois échecs, aucun bannissement réseau ; ni SCRAM (X1) ni jeton OAuth |
| **I6** | Code commun | `lyxal_mail::login` remplace les traits du dépôt (renommage sans alias) ; un authentificateur par hôte ; clé applicative exigée avec une écoute `imap` |
| **I7** | Session de l'utilisateur | Client SurrealDB au nom de l'utilisateur par connexion (comme E14), renouvelé ; repli mesuré (§5.3) |
| **I8** | Numéros de séquence | Ensemble compressé `roaring` des UID par session, budget mémoire, plafond de 2 000 000 messages |
| **I9** | Veille et notifications | `LIVE SELECT id, modseq FROM mail_account`, une par nœud, hub en mémoire, réveil regroupé (100 ms), relecture par la session ; repli par relecture toutes les 30 s ; aucun événement `lyxal_event` |
| **I10** | Abonnements | Table `mail_subscription` (survit au dossier, suit le renommage), `subscribed` retiré du dossier |
| **I11** | Mots-clés et `\Deleted` des dossiers | Champs `keywords` (1 000 au plus, réglable) et `deleted_count` tenus par les gardes |
| **I12** | Hiérarchie | Parents créés par `CREATE` et `RENAME` ; `DELETE` d'un parent refusé (`HASCHILDREN`) ; dossier non vide vidé par lots ; `RENAME INBOX` refusé (X4) ; jamais `\Noselect` |
| **I13** | `COPY` de plus de 500 messages | Lots, compensation par effacement des copies en cas d'échec, borne de 100 000 |
| **I14** | `MOVE` de plus de 500 messages | Lots, chaque lot atomique et annoncé ; échec au milieu : lots faits gardés, `NO` |
| **I15** | Lecture | Métadonnées en base (projections `uid`, `flags`, `summary`, `full`) ; octets par plage du fichier chiffré ; `ENVELOPE` et `BODYSTRUCTURE` sans lire le fichier ; `BINARY` décodé en flux ; aucun aperçu |
| **I16** | `\Recent`, `UNSEEN` | Jamais de `\Recent` (`RECENT 0`) ; pas de code `UNSEEN` en rev1 |
| **I17** | Recherche | Métadonnées en SurrealQL sur tout le dossier ; contenu en Rust, borné (2 000 messages, 256 Mio), sinon `NO [LIMIT]` ; `SORT` et `THREAD` au lot 9 (question Q5) |
| **I18** | Quota | Une racine par compte, `STORAGE` seule, `SETQUOTA` refusé |
| **I19** | ACL et partage | Non annoncés ; espace personnel seul ; plan à part (X2, question Q2) |
| **I20** | Annonce de rev1 | Comportements rev1 tenus par la session (`SEARCH`, `RECENT`, UTF-7 modifié, `LSUB`) |
| **I21** | Noms | UTF-8 NFC en base ; UTF-7 modifié pour rev1 ; `*`, `%`, contrôles, segments vides refusés |
| **I22** | Limites | Section `[imap]` du §15, par nœud |
| **I23** | Délais | 60 s avant authentification ; 30 min ensuite et en veille ; signe de vie toutes les 120 s |
| **I24** | Conflits d'écriture | Écritures des sessions rejouées (5 essais) hors de l'ordre par compte ; mesure ; repli proposé si nécessaire |
| **I25** | `APPEND` | Contrôles avant la continuation ; `MailIngest::deliver` ; pas d'antivirus ; classe mémoire `Inbound` (renommage) |
| **I26** | Journal | Aucune adresse, aucun nom de dossier, aucun critère de recherche, aucune étiquette ; réseau masqué |
| **I27** | Conformité | `imaptest` comme outil extérieur (MIT), à la main au lot 8, en CI au lot 21 ; oracle `imap-codec` hors du workspace (question Q4) |
| **I28** | Découpage | Cinq demandes de fusion 8a à 8e (§21) |
| **I29** | Événements | Aucun événement nouveau (§16.5) |
| **I30** | Mémoire | Réponses et lectures en flux, tampons réservés sur le budget, aucune réponse entière en mémoire |
| **I31** | Connexions par compte | 20 par compte et par nœud, veilles comprises |
| **I32** | Désignation des messages | `{ mailbox, uids }` accepté par les fonctions d'écriture et de liste ; la session ne calcule jamais une clé de fiche |

## 27. Questions au CTO

Peu de questions : les autres points sont tranchés par les décisions du §26, que le CTO valide
ou corrige en bloc.

| N° | Question | Recommandation |
| :- | :--- | :--- |
| **Q1** | `RENAME INBOX` : le refuser (`NO [CANNOT]`) au lot 8, comme le propose X4, ou le faire par lots non atomiques ? | **Le refuser.** La RFC le demande, mais aucun logiciel courant ne le fait de lui-même, et un déplacement non atomique de toute la boîte de réception, interrompu, laisserait l'utilisateur avec deux moitiés. À revoir si un essai réel le rencontre |
| **Q2** | Dossiers partagés et ACL (RFC 4314) : quand, et dans quel plan ? | **Plan à part après le lot 12**, commun à IMAP et à JMAP (qui a le même besoin), parce qu'il change la règle de lecture de chaque message (P1) et la règle « l'administrateur ne lit jamais une boîte » (M11) ; d'ici là, les boîtes de fonction passent par les alias vers plusieurs comptes |
| **Q3** | Moyens réels du §24 (P11) : certificat reconnu pour le nom du serveur IMAP, port 993 joignable depuis Internet, Mac, iPhone, poste Windows avec Outlook, téléphone Android ? | **À la fusion de 8c** pour les premiers essais (lecture, rangement), puis à 8d (veille, synchronisation). Sans eux, le lot se ferme sur les essais automatiques et `imaptest`, et la compatibilité réelle reste non mesurée |
| **Q4** | `imaptest` : accepter sa licence (`MIT`, bibliothèques de Dovecot `MIT` ou `LGPL-2.1`) pour un outil extérieur, lancé à la main au lot 8, puis en CI au lot 21 depuis une image préparée (sans appel à Internet pendant la CI) ? | **Oui.** Il n'est jamais lié à notre code ni distribué avec lui ; c'est le banc de conformité de référence (Mox l'emploie). Le commit est figé en 8e et inscrit dans `SOURCES.md` comme outil |
| **Q5** | Recherche dans le texte avant le lot 9 : la permettre dans les bornes du §13.2 (`NO [LIMIT]` au-delà), ou la refuser toujours ? | **La permettre dans les bornes.** Les petits dossiers (envoyés récents, dossiers de projet) se cherchent ; une boîte de réception géante rend un refus clair. La refuser toujours rendrait la recherche des téléphones inutilisable jusqu'au lot 9 |
| **Q6** | Retirer la décision P6 (h) (SCRAM-SHA-256), incompatible avec des mots de passe d'application rangés par HMAC ? | **Oui** (X1). TLS est exigé partout ; SCRAM demanderait un second secret par mot de passe d'application pour un gain faible. À rouvrir seulement si un client exige SCRAM (aucun courant à notre connaissance) |

## Checklist (`.agents/rules/lyxal_standards_and_checklist.md` §13)

* [ ] **Architecture** : syntaxe dans `lyxal_mail_proto` (sans base) ; règles des données en
  SurrealQL de `lyxal_mail` ; session, réseau et notifications en Rust de `lyxal_mail` ;
  branchement dans `lyxal-groupware` ; mots de passe d'application par le service de
  `lyxal_auth`, branché par l'hôte ; aucun cycle (aucune dépendance nouvelle entre crates).
* [ ] **Core** : `validation`, `sanitize`, `security`, `utils` vérifiés (bilan en tête) ; entrées
  par `fn::validation_fields_execute` ou `fn::validation_object_execute` ; aucun validateur
  réécrit ; aucune donnée invalide signalée par `THROW` ; aucune primitive Core demandée.
* [ ] **SurrealQL** : `$params: object`, `fn::result_ok` / `fn::error_result`, `COMMENT`, moins de
  300 lignes, écriture principale vérifiée (`MAIL_WRITE_FORBIDDEN`), chaque fonction appelée par
  le banc sous chaque identité, compteurs égaux au contenu réel.
* [ ] **Rust** : `XxxParams` / `XxxResult`, wrappers `store.call_fn`, aucun `panic!`, aucun
  `raw_query()` métier, aucun secret exposé (`Zeroizing`, `Debug` masqué), workers `LyxalWorker`
  seulement, requête `LIVE` constante.
* [ ] **Erreurs** : 2 codes `MAIL_*` nouveaux en master data ; correspondance complète vers les
  réponses IMAP ; aucune erreur silencieuse (tout code inattendu compté et rendu
  `NO [SERVERBUG]`).
* [ ] **Événements** : aucun nouveau ; `mail.message.received` inchangé.
* [ ] **Cryptographie** : aucune extension ; TLS par `lyxal_crypto` (lot 3) ; lecture chiffrée par
  `lyxal_storage` ; aucune crate cryptographique directe.
* [ ] **Chiffrement des boîtes** : niveau A tenu (aucun octet en clair rangé, lecture par
  segments) ; aucun contrat ne suppose le contenu lisible (structure calculée sur le contenu tel
  qu'il est rangé, aucun aperçu).
* [ ] **Zéro dette** : schéma réécrit en place ; `subscribed` retiré avec ses appelants ;
  renommages (`login`, `MemoryClass::Inbound`, `sasl`) sans alias ; plan supprimé après fusion ;
  `ROADMAP.md` tenue ; versions `0.y.z`.
* [ ] **Provenance** : `SOURCES.md` de `lyxal_mail_proto`, `lyxal_mail` et de l'hôte (Stalwart
  `imap-proto` porté, `imap` modèle et sections portées, Mox modèle et cas d'essai, `imaptest`
  outil) ; aucune partie `LicenseRef-SEL` (tri revérifié en 8a).
* [ ] **Validation CTO** : ce plan, décisions I1 à I32, questions Q1 à Q6.

## Annexe A. Notes de recherche

### A.1. Stalwart, `crates/imap-proto` et `crates/imap` (commit `3adead9`, copie triée)

* **Licences, fichier par fichier** (première ligne `SPDX-License-Identifier`) : les 51 fichiers
  `.rs` d'`imap-proto` et les 43 d'`imap` portent `AGPL-3.0-only OR LicenseRef-SEL`. Aucun fichier
  sous `LicenseRef-SEL` seule. Rapport du tri (`.sources/reports/stalwart_sel.json`) : `imap-proto`
  sans extrait ; `imap` : `src/op/acl.rs` (1 extrait, 24 lignes), `src/op/append.rs` (1, 6),
  `src/op/copy_move.rs` (2, 16), retirés de la copie de travail.
* **Tailles** (lignes brutes, copie triée) : `imap-proto` 8 771, dont `receiver.rs` 940,
  `protocol/mod.rs` 1 048, `parser/mod.rs` 671, `parser/search.rs` 563, `parser/fetch.rs` 540,
  `protocol/fetch.rs` 492, `protocol/list.rs` 366 ; `imap` 14 327, dont `op/copy_move.rs` 943,
  `core/view.rs` 911, `core/mailbox.rs` 880, `op/search.rs` 856, `op/fetch/mod.rs` 848,
  `op/fetch/structure.rs` 741, `op/store.rs` 617, `core/client.rs` 610, `op/list.rs` 543,
  `op/idle.rs` 493, `op/metadata/*` 1 361.
* **Dépendances** : `imap-proto` → `types`, `utils`, `trc` (internes), `mail-parser`, `ahash`,
  `encodify`, `jiff`, `hashify`, `compact_str`, `smallvec`, `itoa`. Usages internes relevés :
  `trc::Result`, `trc::Error`, `trc::Value`, `trc::Key::*`, `trc::ImapEvent::Error`,
  `trc::EventType::{Limit, Store, Security}`, `types::acl::Acl`, `types::keyword::Keyword`,
  `types::id::Id`, `utils::map::bitmap`, `utils::chained_bytes::ChainedBytes`. `imap` → `common`,
  `store`, `email`, `directory`, `registry`, `nlp`, `tokio-rustls`, `parking_lot`, `rand` :
  inutilisable tel quel (voie B, P4).
* **Limites du récepteur** : `MAX_UNAUTHENTICATED_REQUEST_SIZE` 64 Kio ; `ARG_MAX_LEN` 8 000 ;
  `TAG_MAX_LEN` 128 ; `LITERAL_MAX_DIGITS` 15 ; requête de 25 Mio par défaut.
* **Capacités** (`protocol/capability.rs`) : `IMAP4rev2`, `IMAP4rev1`, `ENABLE`, `SASL-IR`,
  `LITERAL+`, `ID`, `UTF8=ACCEPT`, puis après authentification `JMAPACCESS`, `IDLE`,
  `NAMESPACE`, `CHILDREN`, `MULTIAPPEND`, `BINARY`, `UNSELECT`, `ACL`, `RIGHTS=texkn`, `UIDPLUS`,
  `ESEARCH`, `WITHIN`, `SEARCHRES`, `SORT`, `THREAD=REFERENCES`, `LIST-EXTENDED`, `LIST-STATUS`,
  `ESORT`, `SORT=DISPLAY`, `SPECIAL-USE`, `CREATE-SPECIAL-USE`, `MOVE`, `QUOTA`…, `CONDSTORE`,
  `QRESYNC`, `STATUS=SIZE`, `OBJECTID`, `PREVIEW`, `UIDONLY`, `UIDBATCHES`, `METADATA`…
* **Réglages par défaut** (`registry/src/schema/structs_impl.rs`, section IMAP) : authentification
  en clair refusée, 3 échecs d'authentification, 16 connexions simultanées, 2 000 requêtes par
  minute, requête de 50 Mio, 60 s avant authentification, 30 min après, 30 min de veille,
  1 000 000 de messages par commande.

### A.2. Mox, `imapserver` (commit `b32f0de`, MIT)

* 17 665 lignes de Go (essais compris) ; essais par commande (`append_test.go` …
  `uidonly_test.go`), `fuzz_test.go`, `utf7_test.go`.
* Notes d'implémentation (`server.go`, en tête) : une commande à la fois par connexion ; aucune
  écriture sur la connexion pendant qu'un verrou du compte est tenu ; revalider le dossier
  sélectionné à chaque commande qui le modifie ; diffuser les changements après la validation de
  la transaction ; hiérarchie séparée par `/`, pas de `\Noselect` ni `\NoInferiors`, un enfant
  exige son parent, dossiers créés abonnés ; un numéro de modification à chaque changement ou
  effacement.
* `DELETE` d'un dossier parent refusé avec le code `HASCHILDREN` ; `RENAME INBOX` fait (création
  d'un dossier et déplacement des messages dans une transaction de la base de Mox) ; `RECENT`
  toujours 0 ; `FETCH` d'un message effacé : `OK [EXPUNGEISSUED]`.
* Capacités annoncées : 41, dont `AUTH=SCRAM-SHA-256(-PLUS)`, `AUTH=CRAM-MD5`, `NOTIFY`,
  `METADATA`, `REPLACE`, `PREVIEW`, `UIDONLY`, `MULTISEARCH`, `INPROGRESS` ;
  **`COMPRESS=DEFLATE` désactivé** (commentaire : le décompresseur bloque sur les vidages
  partiels, problèmes d'interopérabilité).
* Banc `imaptest` : `Dockerfile.imaptest` (Alpine, sources nocturnes de Dovecot et d'imaptest
  téléchargées et compilées), `docker-compose-imaptest.yml` (`host=mox port=1143 user=… pass=…
  mbox=/imaptest/imaptest.mbox`).

### A.3. `imaptest`

`COPYING` (branche `main`, lu le 30 novembre 2026) : « Everything is MIT licensed (see
COPYING.MIT). Note that imaptest also links to libraries from Dovecot. They're either MIT or
LGPLv2.1 as of 2026. » `COPYING.MIT` : texte de la licence MIT. Usage prévu : outil extérieur
lancé contre le binaire `lyxal-groupware`, jamais lié ni distribué avec le code de Lyxal.

### A.4. Points ouverts des lots précédents repris ici

| Point (`ROADMAP.md`) | Traitement au lot 8 |
| :--- | :--- |
| Coût de l'effacement des `\Deleted` d'un grand dossier (lot 4) | Mesuré en 8b (§20) |
| Plage de 1 000 UID plus chère sous un membre (lot 4) | Analysé en 8b avant le choix du repli (§5.3) |
| Dépôt du titulaire hors de l'ordre par compte (lot 4) | Tranché : rejeux (§10.5, I24) |
| Sujet de base comparé à la RFC 5256 (`lyxal_mail_proto`, lot 4) | Reporté au lot 9 avec `SORT` / `THREAD` (X3) |
| Ouverture d'une session au nom de l'utilisateur non mesurée (lot 6) | Mesurée en 8c (§20) |
| « Enregistrer les dialogues IMAP des logiciels réels » (`lyxal_mail_proto`) | Essais réels du §24 |
