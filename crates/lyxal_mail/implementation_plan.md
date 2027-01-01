# Lot 12 — JMAP pour le courrier : plan détaillé

> **Validé par le CTO le 2026-12-29 (délégation)**, décisions J1 à J16 telles que recommandées ; J16 : l'anti-spam (11d à 11f) est fusionné, 12a peut commencer. J10 : mise en commun d'un code existant, aucune primitive cryptographique. Aucune extension cryptographique n'est validée ici.
>
> **Origine.** Étude en lecture seule : rien n'a été compilé, exécuté ni modifié dans le dépôt.
> Base lue : `pr348`, commit `3cf40cea0`. Chemins relatifs à la racine du dépôt.
>
> **Marques.** « **à vérifier** » : non constaté. « **(estim.)** » : estimation. Sans marque, un fait sur l'existant vient du fichier cité ; un fait de norme vient de la section citée.
> Abréviations : `lm` = `crates/lyxal_mail`, `lmp` = `crates/lyxal_mail_proto`, `hôte` = `apps/lyxal-groupware`.

---

## 1. Ce que le lot apporte

JMAP est l'accès moderne au courrier : du JSON sur HTTPS, plusieurs demandes par aller-retour. Aujourd'hui le courrier se lit par IMAP et POP3 et part par SMTP. Après ce lot :

* un logiciel JMAP lit, cherche, range, écrit et envoie avec **une seule adresse et un seul mot de passe d'application** ;
* il se resynchronise en ne recevant **que ce qui a changé**, et affiche les conversations ;
* il est **prévenu tout de suite** d'un message, application ouverte (EventSource, WebSocket) ou fermée (push) ;
* la personne peut **différer un envoi** et **l'annuler**, régler sa **réponse d'absence** sans écrire de script, gérer ses signatures ;
* le **futur webmail** a son interface (`docs/14-roadmap/ROADMAP_NOYAU.md:66-67` : il suit JMAP, sur son propre plan).

IMAP, POP3 et JMAP voient les mêmes messages : aucune copie, aucune conversion.

## 2. Périmètre

Le programme prévoit : « Cœur JMAP, courrier, dépôt, identités, fils, push, WebSocket, blobs, quotas, Sieve », RFC 8620, 8621, **8887** (`implementation_plan.md:292`).

### 2.1 Dans le lot

| Norme | Contenu |
| :--- | :--- |
| RFC 8620 | session, API, références, `get`/`changes`/`set`/`copy`/`query`/`queryChanges`, blobs, EventSource, PushSubscription |
| RFC 8621 | Mailbox, Thread, Email, SearchSnippet, Identity, EmailSubmission, VacationResponse |
| RFC 8887 | JMAP sur WebSocket |
| RFC 9425 | Quota (lecture) |
| RFC 9661 | SieveScript |
| RFC 9749 | VAPID, pour que le push vers un navigateur fonctionne |

RFC 9425, 9661 et 9749 ne sont pas nommées dans le programme : seuls « quotas », « Sieve » et « push » le sont (décision J13).

### 2.2 Repoussé

| Sujet | Raison |
| :--- | :--- |
| Agendas, contacts | lot 20 (`implementation_plan.md:301`) ; le cœur est écrit pour les accueillir (§6) |
| Fichiers JMAP | hors périmètre (`implementation_plan.md:376`) |
| Partage de boîtes (RFC 9670), comptes délégués | le modèle n'a qu'un titulaire par boîte ; à traiter avec les dossiers partagés |
| Avis de lecture MDN (RFC 9007) | utile au webmail ; `mdnBlobIds` rendu vide |
| `Blob/upload`, `Blob/get`, `Blob/lookup` (RFC 9404) | extension facultative ; `Blob/copy` et les routes HTTP suffisent |
| OpenPGP | lot 12 bis, optionnel (`implementation_plan.md:293`) |
| S/MIME | besoin cryptographique propre |
| `Authorization: Bearer`, CORS, WebSocket depuis un navigateur | avec le webmail (décision J3) |
| Libellés (un message dans plusieurs dossiers) | modèle arrêté « un message, un dossier » (`lm/ROADMAP.md:435`) ; les libellés sont des mots-clés |
| WebSocket sur HTTP/2 (CONNECT étendu) | RFC 8887 §4.2 permet HTTP/1.1 ; à reprendre si un client l'exige |

---

## 3. Existant réutilisé, et ce qui manque

### 3.1 Réutilisé

| Besoin | Existant vérifié |
| :--- | :--- |
| Identifiant et fil d'un message | `mail_message.email_id` (`lm/schema/07_mail_message.surql:113-118`, gardé par un déplacement) ; `thread` (`:130-135`, jamais fusionné) |
| Numéro de modification | `mail_account.modseq` (`lm/schema/03_mail_account.surql:85-89`) ; `modseq`, `create_modseq` ; index `(account, modseq)` (`07_…:306`) |
| Effacements | `mail_tombstone` et ses index (`08_mail_tombstone.surql`) ; plancher rendu en `MAIL_CHANGES_TOO_OLD` |
| Lire ce qui a changé | `fn::mail_message_changes` (`lm/functions/mail_message.surql:265`) |
| Agir sur les messages | `flags_set` 335, `move` 387, `copy` 441, `expunge` 493 (500 au plus), `fn::mail_thread_get` 546 |
| Dossiers | `create`, `get`, `list`, `update` 115, `delete` 240, `fn::mail_mailbox_scope` 276 (`mail_mailbox.surql`) ; abonnements : `fn::mail_subscription_set` (`mail_subscription.surql:47`) |
| Recherche | `fn::mail_message_search` (`mail_search.surql:53`), `fn::mail_search_text_resolve` (`:377`), `SearchIndex` (`lm/src/search/mod.rs`) : **un dossier à la fois** |
| Lire un message chiffré, même en partie | `MailContent::open` / `read` (`lm/src/content.rs`) ; position des parties (`lyxal_mail_proto::mime::PartPosition`) |
| Ranger un message | `MailIngest::deliver` (`lm/src/ingest.rs:217`) |
| File d'envoi | `queue_submission` (`lm/src/submission/queue.rs:34`), `fn::mail_submission_begin` 152, `commit` 327, `get` 393, `cancel` 421 ; `prepare_message` (`lm/src/submission/message.rs:122`, retire `Bcc`) ; `fn::mail_sender_check` |
| Absence | nom de script `vacation` déjà réservé au lot 12 (`mail_sieve.surql:23-31`) ; `lm/ROADMAP.md:94` |
| Scripts Sieve | `fn::mail_sieve_script_*` ; compilateur `lyxal_mail_proto::sieve` |
| Réveil en temps réel | `ChangeHub`, `ImapChangesWorker` : **une** requête `LIVE SELECT id, modseq FROM mail_account` par nœud (`lm/src/imap/idle.rs:46`), repli par relecture ; son en-tête annonce JMAP |
| Authentification | `AppProtocol::Jmap` existe déjà (`crates/lyxal_auth/src/services/app_password.rs:64,72,86`) ; `AppLogins`, `UserSession` (`hôte/src/login.rs`) |
| Écoute HTTPS | `hôte/src/net/https.rs` (choix du site par nom), corps bornés de `hôte/src/dav/body.rs` ; `lyxal_host::http::serve_connection` garde déjà les « upgrades » HTTP/1.1 (`crates/lyxal_host/src/http.rs:229`) |
| Limites | `AccountLimits` (`lm/src/net/account.rs:71,105`), `MemoryBudget` (`lm/src/net/memory.rs`) |
| Fichiers | `StorageService::put` 165, `open` 307, `delete` 408 (`crates/lyxal_storage/src/service.rs`) |
| Push | `lyxal_crypto::webpush_encrypt` (`crates/lyxal_crypto/src/webpush.rs:44`), `EcdsaP256SigningKey::sign_es256` ; `lyxal_outbound`, `Destination::UserChosen` (`src/destination.rs:169`) |
| Découverte DNS | `fn::mail__dns_dav_records` (`mail_dns.surql:87`), modèle pour `_jmap._tcp` |

### 3.2 Manques

1. **Rien ne dit si un message est « nouveau » depuis un état donné.** Un déplacement crée une fiche au même `email_id` (`create_modseq` neuf) : il paraîtrait créé.
2. **Pas d'index sur `email_id`** (`07_…:302-309`) ; la pierre tombale ne porte ni `email_id` ni fil.
3. **La vue par date est par dossier** (`mail_message_date`, remplacée depuis par deux champs de `mail_message`, voir « Lot court ») ; décision déjà renvoyée au lot 12 (`lm/ROADMAP.md:243`).
4. **`unseen` n'est pas `unreadEmails`** : il compte tout message sans `$seen` (`mail_guard.surql:323,347,357`), brouillons et `\Deleted` compris ; RFC 8621 §2 exclut les brouillons, §4.1.1 interdit de compter les `\Deleted`. **Aucun compteur de fils.**
5. Pas de recherche sur tout un compte.
6. Pas d'identité, de téléversement, d'abonnement push ni d'envoi différé. `mail_submission` n'a ni message source, ni fil, ni identité, ni date d'envoi, ni index par compte ; ses fiches sont purgées après 14 jours.
7. **Pas d'aperçu**, et il ne peut pas être en clair en base : ni corps ni aperçu (`07_…:16`, `lm/src/models/message.rs:23`).
8. `SessionIssued` ne rend pas le mot de passe d'application utilisé (`crates/lyxal_auth/src/models/access.rs:297-322`), alors que `auth_session.app_password` le connaît (`crates/lyxal_auth/schema/`, champ `app_password`). Nécessaire au §9.3.
9. `MailProtocol` n'a pas de valeur JMAP ; `app_logins` ne s'ouvre pas pour `[jmap]` (`hôte/src/login.rs:58-64`).
10. `lyxal_storage` refuse l'envoi **reprenable** dans un bucket chiffré (`functions/storage_object.surql:147`) : téléversement en un seul envoi.

---

## 4. Modèle de synchronisation (cœur du lot)

### 4.1 Identifiants

| Objet JMAP | Identifiant |
| :--- | :--- |
| Compte | clé de `mail_account` |
| Mailbox | clé de `mail_mailbox` |
| Email | `email_id` |
| Thread | `thread` |
| EmailSubmission | clé de `mail_submission` (`s` + UUID, `mail_submission.surql:238`) |
| Identity, SieveScript, PushSubscription | clé de leur fiche |
| VacationResponse | `singleton` (RFC 8621 §8) |

Toutes ces clés tiennent dans l'alphabet JMAP (lettres, chiffres, `-`, `_`, 255 au plus ; RFC 8620 §1.2), **à vérifier** pour les comptes et les dossiers. Un identifiant d'un autre compte répond comme un identifiant absent.

### 4.2 Un message `\Deleted` n'existe pas pour JMAP

RFC 8621 §4.1.1 : il ne doit être ni visible, ni compté. Donc : drapeau posé par IMAP → l'Email est **détruit** ; drapeau retiré avant `EXPUNGE` → l'Email **réapparaît**, vu comme créé.

### 4.3 Champs ajoutés

* `mail_message.visible_modseq` : numéro à partir duquel cet Email est visible sans interruption (inscription, copie, ou retrait de `\Deleted`). **Recopié par un déplacement.**
* `mail_tombstone.email_id`, `.thread`, `.visible_modseq` : recopiés du message.
* Index `mail_message (account, email_id)`.
* `mail_account.states` : dernier numéro par type (`mailbox`, `email`, `thread`, `delivery`, `submission`, `identity`, `vacation`, `sieve`, `quota`), écrit dans la **même** mise à jour du compte que `modseq` (`mail_guard.surql`, `fn::mail_counters_apply`). Les types sans rapport avec les messages prennent aussi leur numéro dans `modseq` : un seul compteur. (Noms de champ à confirmer.)

### 4.4 États et changements

`state` = numéro du type, en texte opaque avec un préfixe de version. RFC 8620 §5.1 exige qu'il change si les données changent.

| Méthode | Règle |
| :--- | :--- |
| `Email/changes` | fiches et tombales au numéro > `since`. Visible : **créé** si `visible_modseq > since`, sinon **modifié**. Devenu `\Deleted`, ou tombale sans autre fiche visible : **détruit**. Tombale d'un déplacement : absorbée par la fiche nouvelle |
| `Thread/changes` | fils touchés par une apparition ou une disparition : **créé** si tous ses messages visibles sont nés depuis, **détruit** s'il n'en reste aucun, sinon **modifié** |
| `Mailbox/changes` | `modseq` du dossier (propriétés) contre `highest_modseq` (contenu) ; si seuls les compteurs ont changé, `updatedProperties` est rempli (RFC 8621 §2.2) |
| `Identity`, `EmailSubmission`, `Quota` | numéro sur la fiche ; tombales de sorte nouvelle (`identity`, `submission`) |

* Un numéro n'est **jamais coupé** entre deux pages (déjà vrai de `fn::mail_message_changes`) ; sinon un client perdrait des changements. Si un seul numéro dépasse `maxChanges`, la réponse est `cannotCalculateChanges`.
* Un Email créé puis détruit depuis `since` peut rester dans `destroyed` (RFC 8620 §5.2).
* État plus ancien que le plancher : `cannotCalculateChanges`. 30 jours gardés, conforme au conseil de RFC 8620 §5.2. Le réglage `tombstone_retention_days` admet 7 jours (`01_mail_settings.surql`) : documenter l'écart.

### 4.5 `queryChanges`

RFC 8620 §5.6 permet de renvoyer dans `removed` **et** `added` tout ce qui a *pu* changer. Le calcul est exact et bon marché quand le tri ne dépend que de valeurs fixes.

| Requête | `canCalculateChanges` |
| :--- | :--- |
| Tri `receivedAt`, sans filtre ou avec `inMailbox` seul, `collapseThreads` faux | **vrai** |
| Autre filtre ou tri, texte, `collapseThreads` vrai | **faux** : le client relance la requête |

Élargissement décidé au 12h selon ce que les vrais clients demandent (décision J5).

### 4.6 Parcours par date de tout le compte

Requête sans dossier, triée par date : la plus courante des vues « tous les messages ». Trois voies :

1. fusionner les vues par dossier : coût proportionnel au nombre de dossiers (jusqu'à 10 000) ;
2. un index `(account, received_at)` : le dépôt a mesuré que `LIMIT` n'arrête un parcours que si la plage est dans `FROM` ;
3. **recommandé** : `mail_message_date` porte aussi une ligne de compte, clé `<compte>_<instant>_<email_id>`, tenue par les mêmes gardes. Coût : une écriture de plus par message, **à mesurer** sur la remise.

### 4.7 Compteurs

* `mail_mailbox` : ajouter `visible_total` et `unread` (ni `$seen`, ni `$draft`, ni `\Deleted`) ; IMAP garde `total` et `unseen`.
* `totalThreads`, `unreadThreads` : table `mail_thread`, une fiche par fil avec ses comptes par dossier et ses non-lus (corbeille à part, règle de RFC 8621 §2) ; compteurs de fils du dossier mis à jour quand un compte passe de 0 à 1 ou l'inverse. Le compte est déjà écrit à chaque changement de message : pas de point de conflit nouveau. **À mesurer.** Solution de repli : calcul à la lecture, avec cache par état.

### 4.8 Aperçu (`preview`)

RFC 8621 §4.2 le classe parmi les propriétés rapides. **Recommandation** : calculé à la lecture (premiers 4 Kio de la partie texte, par plage chiffrée), gardé dans un cache mémoire borné par nœud, avec l'identifiant du contenu pour clé (un contenu ne change pas). Si l'objectif du §14 n'est pas tenu, ranger un aperçu **scellé**, jamais en clair (décision J7).

---

## 5. Méthodes JMAP, une par une

Légende : **E** existe et sert ; **M** à modifier ; **N** nouvelle.

### 5.1 Cœur

| Méthode | Données et règle |
| :--- | :--- |
| Session | comptes de la personne, capacités, limites, `state` ; construite depuis `fn::mail_account_list` (`mail_account.surql:89`) et **N** `fn::mail_jmap_session` |
| `Core/echo` | rend les arguments (RFC 8620 §4) |
| Références `#x`, identifiants de création | `lmp::jmap`, en Rust ; portée : la requête |
| `Blob/copy` | un seul compte par personne en pratique : contrôle des deux comptes ; copie refusée si l'un n'est pas à l'appelant |

### 5.2 Dossiers et fils

| Méthode | Données et règle |
| :--- | :--- |
| `Mailbox/get` | **M** `fn::mail_mailbox_list` : compteurs nouveaux, `isSubscribed` (de `mail_subscription`), `myRights` (titulaire : tout, sauf renommer ou supprimer les dossiers à rôle) |
| `Mailbox/changes` | **N** `fn::mail_mailbox_changes` |
| `Mailbox/query`, `queryChanges` | tri et filtre en Rust sur la liste du compte, `sortAsTree`, `filterAsTree` ; `queryChanges` : `cannotCalculateChanges` |
| `Mailbox/set` | **E** create, update, delete, subscription. Sans `onDestroyRemoveEmails`, un dossier non vide répond `mailboxHasEmail` ; avec, ses messages sont **effacés** (un message n'a qu'un dossier) ; environ 6 ms par message aujourd'hui (`lm/ROADMAP.md:245-251`), donc borné à un nombre de messages par appel, refus explicite au-delà (code au 12e). `mailboxHasChild` si enfants |
| `Thread/get` | **M** `fn::mail_thread_get` : jusqu'à 500 fils par appel, messages visibles, triés par date |
| `Thread/changes` | **N** `fn::mail_thread_changes` |

### 5.3 Messages

| Méthode | Données et règle |
| :--- | :--- |
| `Email/get` | **N** `fn::mail_email_get` (par `email_id`, 500 au plus, champs demandés seulement). Métadonnées et `bodyStructure` depuis la fiche, **sans ouvrir le fichier** ; en-têtes bruts, corps, aperçu : `MailContent::read` par plage. `textBody` / `htmlBody` / `attachments` : algorithme de RFC 8621 §4.1.4. `maxBodyValueBytes` coupe sur un caractère entier |
| `Email/changes` | **N** `fn::mail_email_changes` (§4.4) |
| `Email/query` | **N** `fn::mail_email_query`. Filtres de §4.4.1 traduits en programme de `mail_search`. Tris : `receivedAt` d'abord ; `sentAt`, `size`, `from`, `to`, `subject`, `hasKeyword` par le tri borné de l'IMAP ; `allInThreadHaveKeyword`, `someInThreadHaveKeyword` non annoncés. `collapseThreads` : page lue en sautant les fils déjà vus. `calculateTotal` : exact ; au-delà d'une borne de parcours, erreur explicite de méthode, jamais un total faux (code **à trancher au 12d**, RFC 8620 §5.5) |
| `Email/queryChanges` | §4.5 |
| `Email/set` créer | message écrit par `mail-builder` (déjà dépendance de `lmp`), rangé par `MailIngest` ; contraintes de §4.6 contrôlées dans `lmp::jmap` ; `blobNotFound`, `tooManyKeywords` |
| `Email/set` modifier | mots-clés : `fn::mail_message_flags_set` ; `mailboxIds` : `fn::mail_message_move`. Exactement un dossier, sinon `tooManyMailboxes`. Les gestes anti-spam (`fn::mail_spam_gesture`) jouent comme en IMAP. **Atomicité par objet** exigée (§5.3 de 8620) : **N** `fn::mail_email_update` réunit les deux dans une transaction |
| `Email/set` détruire | **M** `fn::mail_message_expunge` par `email_id` |
| `Email/copy` | entre deux comptes distincts seulement (§4.7) ; deux comptes de la même personne ; contenu relu et rangé de nouveau, la clé dépendant du compte (**à vérifier**) |
| `Email/import` | `MailIngest::deliver` depuis un blob ; lecture par `parse_deposit` ; `invalidEmail` ; doublons permis |
| `Email/parse` | en mémoire réservée, rien d'écrit |
| `SearchSnippet/get` | texte relu, 255 octets au plus, `<mark>`, HTML échappé (§5) ; budget de lecture par appel |

Texte cherché dans tout le compte : **N** `fn::mail_search_account_resolve` (même session système après contrôle du titulaire que la recherche d'IMAP). Un contenu pas encore indexé est vérifié en lisant le message, dans des bornes, comme en IMAP ; au-delà, l'erreur est explicite : jamais un résultat incomplet présenté comme complet.

### 5.4 Envoi, absence, scripts, quota

| Méthode | Données et règle |
| :--- | :--- |
| `Identity/get`, `changes`, `set` | **N** table `mail_identity` ; §8.1 |
| `EmailSubmission/get`, `changes`, `query`, `queryChanges`, `set` | §8 |
| `VacationResponse/get`, `set` | §8.4 |
| `SieveScript/get`, `query`, `set`, `validate` (RFC 9661) | **M** `fn::mail_sieve_script_*` par identifiant ; texte par blob ; le script d'absence n'y figure pas (J11) |
| `Quota/get`, `changes`, `query`, `queryChanges` (RFC 9425) | **E** `fn::mail_quota_get` : portée `account` seule ; les portées d'organisation sont réservées aux administrateurs (§8) |
| `PushSubscription/get`, `set` | §9.3 |

---

## 6. Place du code et dépendances

| Place | Contenu | Interdit |
| :--- | :--- | :--- |
| `lyxal_mail_proto::jmap` | types, JSON borné, pointeurs, références, erreurs, capacités, trames RFC 8887, découpage du corps, construction d'un message | base, réseau, horloge |
| `lyxal_mail::jmap` | exécution des méthodes, états, blobs, push ; registre `JmapService` par capacité | HTTP |
| `hôte/src/jmap` | routes, authentification, EventSource, WebSocket, section `[jmap]` | règle métier |

* **Lot 20.** Agendas et contacts ne doivent pas dépendre de `lyxal_mail` pour le cœur. Le registre est donc écrit sans rien du courrier, dans un sous-module à part. **À décider au lot 20** : l'extraire en crate s'il sert à trois modules ; ne pas créer ce crate maintenant.
* **Licence.** Les trois places sont AGPL-3.0-only ; aucun paquet permissif ne les lie (`scripts/ci/check_agpl_isolation.py`).
* **Origine.** Structure et comportements suivis sur Stalwart `jmap-proto` et `jmap` ; `lmp/SOURCES.md` et `lm/SOURCES.md` tenus à chaque PR. Fichiers et extraits `LicenseRef-SEL` **non lus et non portés** : dans `jmap`, `api/acl.rs`, `api/mod.rs`, `blob/download.rs`, `email/copy.rs`, `file/mod.rs`, `principal/{get,query}.rs`, `registry/*` (`lm/SOURCES.md:113-171`) ; dans `jmap-proto`, un extrait de `error/request.rs` (`lmp/SOURCES.md:38`). Le téléchargement de blob et `Email/copy` sont donc **écrits depuis les RFC**.
* **Dépendances.** `axum` 0.7.9 (fonction `ws`) tire `tokio-tungstenite` 0.24, alors que l'arbre a déjà 0.28 par `surrealdb`. Recommandation : `tokio-tungstenite` 0.28 en direct dans l'hôte, poignée de main faite sur l'« upgrade » d'hyper. Son usage de `sha1` est indirect ; `check_crypto_dependencies.py` ne vise que les dépendances directes. Licence **à vérifier**. Le `jmap-tools` de Stalwart n'est pas repris.

---

## 7. HTTP, blobs, droits et bornes

### 7.1 Routes de l'hôte

| Route | Rôle |
| :--- | :--- |
| `GET /.well-known/jmap` | session (RFC 8620 §2.2) ; redirection ou réponse directe |
| `POST /jmap/api` | requête JMAP |
| `POST /jmap/upload/{accountId}` | téléversement |
| `GET /jmap/download/{accountId}/{blobId}/{name}` | téléchargement |
| `GET /jmap/events` | EventSource |
| `GET /jmap/ws` | WebSocket |

Même écoute HTTPS que DAV, nom d'hôte propre possible (décision J4) ; `Role::Sites` de `net/https.rs` gagne `jmap`. **Attention** : une réponse que personne ne lit est abandonnée après 60 s (`STALLED`, `https.rs:59`) et une écriture bloquée après 30 s (`WRITE_IDLE`, `:55`) ; EventSource et WebSocket doivent envoyer un signe de vie plus fréquent et n'être comptés arrêtés que s'ils ont des octets en attente.

SRV `_jmap._tcp` déclaré à `lyxal_infra` par `fn::mail_dns_*`, seulement si `[jmap]` est actif.

### 7.2 Blobs

Trois sortes, identifiant opaque, compte **toujours** recontrôlé :

* **message entier** : désigne l'Email ;
* **partie d'un message** : Email et numéro de partie ; lecture par plage, décodage base64 ou quoted-printable en flux. Partie d'un message joint encodé (position absente) : relecture bornée en mémoire ;
* **téléversement** : table `mail_upload`, fichier dans le bucket chiffré du courrier.

**Envoi** : corps lu en flux vers `StorageService::put`, jamais entier en mémoire ; taille bornée avant et pendant la lecture. Un client peut perdre sa connexion : l'envoi est à refaire (pas de reprise en bucket chiffré).
**Durée** (RFC 8620 §6) : un téléversement non utilisé vit 1 h au moins, 24 h par défaut ; visible de celui qui l'a envoyé seulement ; quota propre, distinct de la boîte ; au-delà, le plus ancien de plus d'une heure part d'abord ; jamais effacé pendant l'appel qui l'utilise.
**Téléchargement** : en flux, déchiffrement par segment, connexion coupée au premier segment faux (règle 11 du §11.3) ; `Content-Disposition: attachment`, `X-Content-Type-Options: nosniff`, CSP `sandbox`, `Cache-Control: private, immutable` (§6.2).

### 7.3 Droits et isolation

* Mot de passe d'application de protocole `jmap`, permission `mail.mailbox.access` ; `mail.send` en plus pour `EmailSubmission/set`. Mauvais mot de passe et mauvais protocole : même refus.
* Tout est lu et écrit **au nom de la personne** (`UserSession::client`), donc sous les permissions des tables. Seules exceptions, déjà en usage en IMAP : lectures de masse par la session système **après un** contrôle du titulaire (`MailboxGrant`, `lm/src/grant.rs:36`). JMAP demande l'équivalent pour un compte : **N** `AccountGrant`.
* `accountId` d'autrui : `accountNotFound`, réponse identique qu'il existe ou non. Essais croisés sur **chaque** méthode, blob, état et canal de push, entre deux personnes et entre deux organisations.
* Un administrateur d'organisation ne lit pas le courrier (décision M11).
* Longue connexion (EventSource, WebSocket) : droits recontrôlés au renouvellement du jeton ; connexion fermée si le mot de passe est révoqué.

### 7.4 Bornes proposées

| Limite | Valeur | Repère |
| :--- | :--- | :--- |
| `maxSizeRequest` | 10 Mo | minimum conseillé, §2 |
| `maxCallsInRequest` | 16 | idem |
| `maxObjectsInGet` / `InSet` | 500 / 500 | idem ; égal au lot de `expunge` |
| `maxConcurrentRequests` | 4 par compte, commun à HTTP et WebSocket | §2 ; RFC 8887 §4.3 |
| `maxConcurrentUpload` | 4 | §2 |
| `maxSizeUpload` | 50 Mo, au plus `max_message_bytes` | §2 |
| Réponse JSON | plafonnée, mémoire réservée sur `MemoryBudget` ; `requestTooLarge` au-delà | |
| Profondeur JSON, résultats d'une référence | 32 ; 5 000 identifiants | |
| Requêtes | 600 / min / compte, comme DAV | |
| EventSource + WebSocket | 10 par compte, plafond par nœud ; file de sortie bornée, client trop lent déconnecté | |
| Durée d'une méthode | 30 s | |

Les méthodes d'une requête s'exécutent **dans l'ordre**, une à la fois (§3.10). Mémoire indisponible : `503` avant lecture du corps, comme DAV.

---

## 8. Envoi (`EmailSubmission`)

### 8.1 Identités

`mail_identity` : compte, adresse (fixe, RFC 8621 §6), nom, `replyTo`, `bcc`, deux signatures bornées, numéro de modification. Une identité par adresse autorisée est créée au premier usage. Une adresse n'est acceptée que si `fn::mail_sender_allowed` l'admet, contrôle **refait à chaque envoi** : une adresse retirée ne peut plus servir. HTML d'une signature rendu tel quel : l'afficheur doit l'assainir.

### 8.2 Parcours d'un envoi

1. Lire l'Email, l'identité, l'enveloppe (sinon tirée de `Sender`/`From` et de `To`, `Cc`, `Bcc`, §7).
2. Contrôler : `From` conforme à l'identité (§9.4), droit d'expéditeur, nombre de destinataires, taille, quota d'envoi.
3. Passer **les mêmes** contrôles que les ports 587 et 465 — antivirus, `prepare_message` (retrait de `Bcc`), DKIM, limites. Ils sont aujourd'hui dans la session SMTP (`lm/src/smtp/session/submission.rs:509`) : les **extraire** en une fonction commune, sans copie.
4. Déposer par `queue_submission` ; la clé d'idempotence est tirée du compte et de l'identifiant de l'envoi.
5. `onSuccessUpdateEmail`, `onSuccessDestroyEmail` : `Email/set` implicite rendu dans la réponse. Si cette suite échoue, l'envoi reste acquis et l'erreur est visible.

`deliveryStatus` : `scheduled`, `running` → `queued` ; `delivered` → `yes` ; `relayed` → `unknown` (relais extérieur, §7) ; `failed`, `expired`, `bounced`, `canceled` → `no`. `dsnBlobIds` désigne l'avis reçu si on peut le retrouver (**à vérifier**), sinon vide.
Détruire un EmailSubmission **n'arrête pas** l'envoi (§7).

### 8.3 Différé et annulation

* `mail_submission.send_at` ; premier essai à cette date ; expiration et avis de retard comptés à partir d'elle (l'avis part aujourd'hui de la mise en file, `mail_queue.surql:405`) ; fichier gardé jusque-là. `maxDelayedSend` : 30 jours proposés ; demandé par `HOLDFOR` / `HOLDUNTIL` (FUTURERELEASE, RFC 4865 : noms des paramètres relevés dans RFC 8621 ; détail **à vérifier** dans RFC 4865).
* `undoStatus` : `pending` tant que **tout** est en attente ; `canceled` après annulation ; `final` dès le premier essai. `fn::mail_submission_cancel` n'arrête que les destinataires en attente : **M**, annulation **tout ou rien**, sinon `cannotUnsend`.
* Délai d'annulation : réglage d'organisation, 0 par défaut ; un logiciel demande lui-même quelques secondes.
* Droit d'expéditeur, compte actif et organisation active **recontrôlés au moment du départ**.

### 8.4 Réponse d'absence

Un script `vacation` engendré depuis les champs de `VacationResponse`, compilé et exécuté par le moteur du lot 10 : une seule implantation des règles anti-boucle. Un seul script peut être actif par compte (index unique, `21_mail_sieve_script.surql`) : activer l'absence désactiverait les filtres de la personne. **Recommandation** : l'absence a son propre emplacement, exécuté **en plus** du script actif, avant la garde finale. RFC 9661 §4 n'impose de l'exposer comme script que s'il vit parmi ceux de la personne : ici, il n'apparaît pas dans `SieveScript` (décision J11).

### 8.5 Conservation

Fiches d'envoi purgées après 14 jours : `EmailSubmission/get` ne montre que l'historique récent ; une tombale est posée à la purge. Documenté.

---

## 9. Notifications

### 9.1 Source commune

`ChangeHub` sort de `imap` vers `lm/src/changes`, sert IMAP et JMAP. La requête `LIVE` lit aussi `states` : le nœud sait **quel type** a changé sans rien relire. Repli existant par relecture si `LIVE` tombe. Regroupement : au plus un `StateChange` par compte et par seconde. `EmailDelivery` ne change que pour un message **reçu**.

### 9.2 EventSource et WebSocket

* **EventSource** (§7.3 de 8620) : `types`, `closeafter`, `ping` (borné de 30 à 300 s) ; l'identifiant d'événement est l'ensemble des états : à la reconnexion (`Last-Event-ID`), un `StateChange` part tout de suite si quelque chose a changé.
* **WebSocket** (RFC 8887) : sous-protocole `jmap`, texte seulement, mêmes limites et même exécuteur que `POST` ; plusieurs requêtes en vol, réponse reliée par `requestId` ; `WebSocketPushEnable` avec `pushState` ; clôtures 1003, 1007, 1008 ; arrêt de l'hôte annoncé par une clôture normale du protocole WebSocket (code **à fixer** au 12h, RFC 8887 n'en impose pas). En-tête `Origin` refusé tant qu'aucun navigateur n'est autorisé.

### 9.3 PushSubscription

Table `mail_push_subscription` (session système et propriétaire). Règles de RFC 8620 §7.2 :

* **liée aux identifiants** : au mot de passe d'application. Révoqué → abonnement détruit. Un champ de référence `ON DELETE CASCADE` ne suffit pas si le mot de passe est révoqué sans être supprimé : abonnement à l'événement `auth.app_password.revoked` (`crates/lyxal_auth/events/auth_events.surql:387`), **et** contrôle avant chaque envoi ;
* `url` et `keys` jamais rendus ; `url` scellée en base, car elle suffit à écrire au téléphone de la personne ;
* **vérification** avant tout autre envoi ; code tiré par `OsRng` ;
* expiration bornée entre 48 h et 30 jours, 7 jours par défaut ;
* chiffrement RFC 8291 dès que `keys` est fourni ; **recommandation : exiger `keys`** ;
* 20 abonnements par compte ; créations et vérifications limitées par heure (§8.6).

**SSRF** : `lyxal_outbound` en `UserChosen` : HTTPS, adresse résolue, vérifiée et épinglée, réseaux internes refusés, aucune redirection. Recommandation : liste d'hôtes de services push connus, élargie par l'exploitant (décision J9) ; une liste proche existe déjà dans `crates/lyxal_notification/src/provider/push.rs:81`.
**Envoi** : `LyxalWorker` supervisé `lyxal_mail:mail.jmap_push`, un seul par base sous bail, réservation à génération, un message en attente par abonnement (le plus récent remplace), `TTL`, recul après `429` et `5xx`, abonnement supprimé après `404` ou `410`. Contenu : des états, **jamais** de sujet ni d'adresse.
**VAPID** (RFC 9749) : clé P-256 du nœud logique, générée par `lyxal_crypto` et rangée dans `lyxal_secrets` ; composition du jeton : celle de `lyxal_notification` (`push.rs:425`) n'est pas appelable d'ici (sens des dépendances) ; décision J10.

---

## 10. SurrealQL

### 10.1 Tables

| Table | Rôle |
| :--- | :--- |
| `34_mail_thread` | comptes d'un fil par dossier (§4.7) |
| `35_mail_identity` | identités |
| `36_mail_upload` | téléversements |
| `37_mail_push_subscription` | abonnements push |

Modifiées : `mail_message`, `mail_tombstone`, `mail_message_date`, `mail_mailbox`, `mail_account`, `mail_submission` (`email_id`, `thread`, `identity`, `send_at`, `modseq`, index `(account, modseq)` et `(account, send_at)`), `mail_sieve_script`, `mail_settings`. Migration unique `0001_initial.surql` réécrite (régime §0).

### 10.2 Fonctions nouvelles

Toutes en `($params: object)`, retour `fn::result_ok` / `fn::error_result`, `COMMENT`, moins de 300 lignes, entrées par `fn::validation_fields_execute`.

| Fonction | Rôle |
| :--- | :--- |
| `fn::mail_jmap_session` | comptes, droits, limites et états de l'appelant |
| `fn::mail_jmap_states` | états courants d'un compte |
| `fn::mail_account_scope` | un contrôle du titulaire pour un compte (modèle `fn::mail_mailbox_scope`) |
| `fn::mail_mailbox_changes` | §4.4 |
| `fn::mail_email_get`, `_changes`, `_query`, `_query_changes` | §5.3 |
| `fn::mail_email_update` | mots-clés et dossier, une transaction par message |
| `fn::mail_thread_changes` | §4.4 |
| `fn::mail_search_account_resolve` | texte sur le compte, session système |
| `fn::mail_identity_list`, `_changes`, `_create`, `_update`, `_delete` | §8.1 |
| `fn::mail_submission_list`, `_changes` | §5.4 |
| `fn::mail_vacation_get`, `_set` | §8.4 |
| `fn::mail_upload_begin`, `_commit`, `_open`, `_purge` | §7.2 |
| `fn::mail_push_subscription_create`, `_list`, `_update`, `_verify`, `_delete` | §9.3 |
| `fn::mail_push_claim`, `_record`, `fn::mail_push_revoke` | worker, session système |

Modifiées : `fn::mail_message_create`, `_move`, `_copy`, `_flags_set`, `_expunge`, `fn::mail_counters_apply` (`mail_guard.surql:230`), `fn::mail_message_date_page`, `fn::mail_thread_get`, `fn::mail_mailbox_list`, `fn::mail_submission_begin`, `_cancel`, `_get`, `fn::mail_sieve_script_*`, `fn::mail_dns_*`.

Validation par `lyxal_core` : chaînes, longueurs, énumérations, tableaux d'entiers (primitives déjà appelées dans `mail_search.surql` et `mail_sieve.surql`), `fn::validation_url`, `fn::validation_identifier`.

### 10.3 Erreurs

Thème `error/jmap/` : `MAIL_EMAIL_NOT_FOUND`, `MAIL_IDENTITY_NOT_FOUND`, `MAIL_IDENTITY_ADDRESS_FORBIDDEN`, `MAIL_UPLOAD_NOT_FOUND`, `MAIL_UPLOAD_QUOTA_EXCEEDED`, `MAIL_PUSH_LIMIT_REACHED`, `MAIL_PUSH_VERIFICATION_INVALID`, `MAIL_QUERY_CHANGES_UNSUPPORTED`, `MAIL_SEND_AT_INVALID`, `MAIL_SUBMISSION_NOT_CANCELABLE`. Réutilisées : `MAIL_CHANGES_TOO_OLD`, `MAIL_WRITE_FORBIDDEN`, `MAIL_SEARCH_LIMIT`. Une table unique en Rust traduit chaque code en erreur JMAP ; un code inconnu donne `serverFail`, journalisé.

---

## 11. Possibilités SurrealDB évaluées

« Non retenue » par raisonnement sauf mention. **Aucun essai n'a été fait pour ce plan** ; ceux marqués ⏱ sont à faire sur le binaire 3.3.4 au début du 12a.

| Possibilité | Choix |
| :--- | :--- |
| **Tables de relation** (`->`, `<-`) | **non retenues** : un message a un dossier et un fil ; un lien indexé suffit, et le modèle existant n'en a pas. À réexaminer pour le partage (repoussé) |
| **Recherche plein texte** | **utilisée** : index `mail_search_terms` (`20_mail_search_doc.surql:164`), étendu à tout un compte. `search::score` non retenu : jetons opaques, et JMAP trie par date |
| **Similarité (`HNSW`)** | **non retenue** : aucune méthode ne la demande ; un vecteur en clair révélerait le contenu |
| **`LIVE SELECT`** | **utilisée** : la requête unique par nœud, étendue à `states`. Une requête par client : non retenue (coût par connexion) |
| **`CHANGEFEED`, `SHOW CHANGES`** | **non retenu** : il journalise des fiches entières par table ; il ne distingue pas un déplacement d'un effacement, ne se filtre pas par compte ni par droits (**à vérifier** ⏱) ; les numéros et tombales existent |
| **Séquences (`DEFINE SEQUENCE`)** | **non retenues** : le numéro doit avancer dans la transaction du changement et par compte ; une séquence peut laisser des trous et n'est pas liée à la validation (**à vérifier** ⏱) |
| **Compteurs** | **utilisés** : `modseq`, `states`, compteurs du dossier et du fil |
| **Vues (`AS SELECT`)** | **non retenues** pour les compteurs : 2,3 % d'échecs par conflit avec 20 écrivains, déjà mesuré (`lm/README.md:3090`) ; pas de regroupement à deux niveaux pour les fils |
| **Champs `VALUE`** | **utilisés** : `updated_at`, comme les autres tables |
| **Champs `COMPUTED`** | **non retenus** pour l'état ou `unread` : à trier ou à lire en masse (indexation d'un champ calculé **à vérifier** ⏱) |
| **Index uniques** | **utilisés** : identité (compte, adresse) ; `(account, email_id)` unique si le déplacement le permet dans sa transaction ⏱, sinon simple |
| **Index composés** | **utilisés** : (compte, modseq) pour envois et identités ; (compte, créé le) pour les téléversements |
| **Index `COUNT`** | **non retenu** : compteurs tenus, exacts et déjà lus avec la fiche ; `calculateTotal` filtré ne s'y prête pas |
| **`DEFINE EVENT`** | **utilisés** : gardes et compteurs existants étendus aux nouvelles tables ; événements métier par `fn::event_publish` seulement |
| **Permissions par table** | **utilisées** : règle allégée du titulaire (~13 µs par fiche contre 360 µs par `fn::mail_can`, `08_mail_tombstone.surql`) |
| **Permissions par champ** | **utilisées** pour l'adresse et les clés de `mail_push_subscription` (jamais lisibles) |
| **`DEFINE ACCESS`** | **réutilisé** : l'accès de `lyxal_auth` ; aucun nouveau |
| **Transactions** | **utilisées** : une par objet pour `Email/set` ; jamais une pour toute la requête (RFC 8620 §5.3 n'exige l'atomicité que par objet) |
| **Objets imbriqués** | **utilisés** : `states`, comptes par dossier de `mail_thread`, adresses `replyTo` et `bcc` d'une identité |
| **`FLEXIBLE`** | **non retenu** : formes connues ; un champ libre laisserait passer des données non contrôlées |

---

## 12. Besoins signalés (aucune implémentation sans validation)

* **Core** : normalisation Unicode NFC des noms de dossier (RFC 8621 §2) ; aucune primitive dans `lyxal_core` ; besoin déjà signalé (`lm/ROADMAP.md:301`). D'ici là, faite en Rust avec `unicode-normalization`, déjà dépendance de `lyxal_mail`.
* **Crypto** : aucune primitive nouvelle identifiée. Seule la **mise en commun** du jeton VAPID est à trancher (J10).
* **`lyxal_auth`** : `SessionIssued` rend l'identifiant du mot de passe d'application.
* **`lyxal_storage`** : rien d'obligatoire ; l'envoi reprenable en bucket chiffré reste absent.
* **`lyxal_infra`** : rien ; contrat public existant.

---

## 13. Découpage

Une PR par sous-lot, dans cet ordre. Lignes : code, SurrealQL et essais **(estim.)**, à réviser après le 12a. Pour mémoire, la source Stalwart équivalente fait environ 42 000 lignes (`implementation_plan.md:134`).

| PR | Contenu | Livré et vérifiable | Lignes (estim.) | Taille |
| :--- | :--- | :--- | ---: | :--- |
| **12a** Socle de synchronisation | §4 : champs, index, tombales, vue de compte, fils, compteurs, `*_changes`, `fn::mail_account_scope` | IMAP inchangé, `changes` prouvés par essais SurrealQL et modèle aléatoire ; coût sur la remise mesuré | 4 000 | L |
| **12b** Types et syntaxe | `lyxal_mail_proto::jmap`, fuzzing | exemples des RFC relus | 5 000 | L |
| **12c** Serveur en lecture | `[jmap]`, session, API, `Core/echo`, `Mailbox`, `Thread`, `Email` en `get` et `changes`, `Email/parse`, téléchargement, `Quota`, SRV | un client **lit et synchronise** une boîte | 6 000 | XL |
| **12d** Recherche | `Mailbox/query`, `Email/query`, `queryChanges`, `SearchSnippet` | listes, recherche | 4 000 | L |
| **12e** Écriture | téléversement, `Mailbox/set`, `Email/set`, `import`, `copy`, `Blob/copy` | ranger, écrire un brouillon | 5 000 | L |
| **12f** Envoi | tronc commun du dépôt, `Identity`, `EmailSubmission`, différé, annulation | envoyer, annuler | 4 500 | L |
| **12g** Absence et Sieve | `VacationResponse`, `SieveScript` | régler son absence | 2 000 | M |
| **12h** Temps réel | `ChangeHub` commun, EventSource, WebSocket | être prévenu, application ouverte | 3 000 | M |
| **12i** Push | `PushSubscription`, worker, VAPID, révocation | être prévenu, application fermée | 3 000 | M |
| **12j** Conformité et mesures | suites, clients, charge, corrections, documentation | rapport de conformité | 2 000 | M |

Total ≈ 38 500 lignes (estim.). Dépendances : 12a et 12b peuvent avancer en parallèle ; 12c exige les deux ; 12d et 12e suivent 12c ; 12f suit 12e ; 12g suit 12c ; 12h suit 12c ; 12i suit 12h. **Première valeur utile à 12f** : lire, ranger, envoyer.

**Conflits de fichiers** : 12a touche `mail_guard.surql`, `mail_message.surql` et `0001_initial.surql`, que les sous-lots anti-spam restants (11d à 11f) touchent aussi : ne pas les mener ensemble.

---

## 14. Essais, fuzzing, mesures

**Normes.** Exemples de RFC 8620, 8621, 8887 rejoués ; structure de §4.1.4 (parties A à K) transposée ; chaque erreur nommée du §5 provoquée au moins une fois.

**Modèle aléatoire** (le plus important). Suites d'opérations IMAP, JMAP et remises mêlées ; un client simulé n'applique que les `changes` ; son état final doit être **identique** à une lecture complète, pour Email, Thread, Mailbox, `queryChanges` et compteurs, à toute taille de page.

**Suites extérieures** (hors du dépôt, comme `imaptest`) :

* `jmapio/jmap-test-suite` : Node, RFC 8620 et 8621, connexion Basic, boîte vide, deux comptes ; licence **non trouvée, à vérifier** ;
* `fastmail/JMAP-TestSuite` : Perl, licence MIT-0, extensions comprises et WebSocket par `JMAP::Tester::WebSocket`.

Les tests de Stalwart ne sont pas dans l'arbre local : **à vérifier** s'ils apportent des cas en plus.

**Clients indépendants.** `jmap-client` (Rust, Apache-2.0 ou MIT, 0.4.5) en essai automatique — même auteur que Stalwart, donc peu indépendant ; `jmaplib` (Python, licence à vérifier) ; un logiciel réel à la main (candidats et état JMAP **à vérifier**). Client réel et push réel : essais réels du lot 22 (`lm/ROADMAP.md:501`).

**Isolation.** Tableau « chaque méthode × (propriétaire, autre personne, autre organisation, administrateur, mot de passe d'un autre protocole, révoqué) ».

**Pannes.** Coupure pendant un téléversement ; arrêt entre dépôt et réponse (pas de double envoi) ; `LIVE` perdue ; mot de passe révoqué avec une connexion ouverte ; deux clients qui modifient le même message (`ifInState`) ; conflits rejoués.

**Fuzzing.** Cibles neuves : requête JSON, pointeurs et références, filtre vers programme de recherche, identifiants de blob, trames WebSocket, `PatchObject`, message construit puis relu.

**Mesures** (machine de référence des lots précédents, boîte de 100 000 messages). Objectifs proposés, **aucun n'est vérifié** :

Repères connus : lire un message de 10 Kio ou poser un drapeau prend 52 ms p95 en IMAP, de bout en bout ; effacer, environ 6 ms par message (`lm/ROADMAP.md:245-262`). L'aperçu à froid de 50 messages suppose donc des lectures en parallèle et sera sans doute l'objectif le plus difficile.

| Mesure | Objectif p95 |
| :--- | ---: |
| Session | 50 ms |
| `Email/query` 50 + `Email/get` métadonnées, un dossier | 100 ms |
| la même, avec aperçu, cache froid / chaud | 300 / 120 ms |
| la même, tout le compte | 120 ms |
| `Email/changes`, 100 changements | 60 ms |
| `Mailbox/get`, 100 dossiers | 50 ms |
| `Email/set`, 100 mots-clés | 1 s |
| Réception → `StateChange` | 1,5 s |
| Coût du 12a sur la remise | moins de 5 % |
| 1 000 EventSource inactifs | mémoire par connexion à relever |

---

## 15. Risques

| Risque | Parade |
| :--- | :--- |
| **États faux** : un client perd un message sans le savoir | modèle aléatoire dès le 12a ; en cas de doute, `cannotCalculateChanges` |
| **Le 12a ralentit la remise** (trois écritures de plus) | mesuré avant de continuer ; replis de §4.6 et §4.7 |
| Aperçu lent (fichier chiffré à ouvrir par message) | cache, puis aperçu scellé |
| `\Deleted` d'IMAP disparaît de JMAP | exigé par la norme ; à dire dans la documentation |
| Effacement d'un grand dossier trop long pour une requête HTTP | borne par appel, le logiciel recommence ; alléger les gardes reste une décision ouverte du lot 8 |
| Double envoi | clé d'idempotence ; file existante |
| Contournement des contrôles SMTP par JMAP | une seule fonction commune (12f) ; mêmes essais sur les deux voies |
| SSRF et relais d'attaque par le push | §9.3 |
| HTML hostile servi depuis notre domaine | téléchargement forcé, CSP `sandbox` ; nom d'hôte distinct du futur webmail |
| Connexions longues qui épuisent le nœud | plafonds, clients lents coupés |
| Volume : dix PR | utilisable dès 12f |
| Cœur trop lié au courrier pour le lot 20 | registre neutre (§6) |

---

## 16. Décisions à prendre

| N° | Question | Recommandation |
| :--- | :--- | :--- |
| **J1** | Un message dans plusieurs dossiers ? | **Non** : `maxMailboxesPerEmail` = 1, permis par la norme ; libellés = mots-clés |
| **J2** | Messages `\Deleted` | **Masqués**, détruits pour JMAP : exigé par RFC 8621 §4.1.1 |
| **J3** | Connexion | **Basic avec mot de passe d'application** maintenant ; `Bearer` et CORS avec le webmail. RFC 8620 §8.2 déconseille Basic, sauf mot de passe propre à l'application : c'est notre cas |
| **J4** | Écoute | **Même écoute HTTPS que DAV**, section `[jmap]` propre, nom d'hôte distinct possible |
| **J5** | Portée de `queryChanges` | tri par date, sans filtre ou `inMailbox` ; élargir au 12j selon les clients |
| **J6** | Vue de compte et fils | **ligne de compte dans `mail_message_date`** et **table `mail_thread`**, sous réserve de la mesure du 12a |
| **J7** | Aperçu | **calculé et gardé en mémoire** ; scellé en base seulement si l'objectif est manqué ; jamais en clair |
| **J8** | Téléversements | 24 h, 50 Mo par fichier (et au plus `max_message_bytes` : un fichier plus grand ne partirait jamais), 1 Gio et 1 000 fichiers par compte, hors quota de la boîte |
| **J9** | Adresses de push | **liste d'hôtes connus**, élargie par l'exploitant ; `keys` **obligatoire**. Conséquence : un service push auto-hébergé doit être ajouté. L'obligation de `keys` est plus stricte que la norme |
| **J10** | Jeton VAPID | le **composer une seule fois** : déplacer la composition dans `lyxal_outbound` (authentification sans état, comme ses autres jetons), appelée aussi par `lyxal_notification` ; aucune primitive nouvelle |
| **J11** | Absence et script actif | **emplacement séparé** : l'absence ne coupe pas les filtres |
| **J12** | Envoi différé | oui, **30 jours au plus** ; délai d'annulation réglable, 0 par défaut |
| **J13** | RFC 9425, 9661, 9749 | **oui** : elles rendent réels « quotas », « Sieve » et « push » du programme |
| **J14** | Mots-clés | limite actuelle 128 caractères ; RFC 8621 §4.1.1 permet 255 : **passer à 255** au 12a |
| **J15** | WebSocket | **oui, au 12h**, avec `tokio-tungstenite` 0.28 en direct dans l'hôte |
| **J16** | Ordre avec l'anti-spam | **12a après 11f**, ou 11f gelé pendant 12a |

## 17. Suite

Après accord, chaque sous-lot a son plan court (signatures exactes, essais SurrealDB ⏱, codes d'erreur) avant tout code, selon §3 de `.agents/AGENTS.md`. Points « à vérifier » à lever d'abord : essais SurrealDB du §11, coût du 12a, licences de `jmap-test-suite`, `jmaplib` et `tokio-tungstenite`, RFC 4865.

---

# Sous-lot 12b — types et syntaxe JMAP (`lyxal_mail_proto::jmap`)

> **Validé par le CTO le 2026-12-30 (délégation).** Précisions : `queryChanges` élargi au 12j (J5) ; la taille décodée de chaque partie est rangée avec la structure du message au 12a, pour qu'`Email/get` n'ouvre pas le fichier ; mots-clés portés à 255 caractères au 12a, ici compris (J14).

## B1. Objet

Tout ce que JMAP demande de lire et d'écrire **sans base, réseau ni horloge** : l'exécution des méthodes (12c à 12j) n'a plus qu'à lire des valeurs déjà contrôlées et à remplir des réponses. Deux sous-modules :

* `jmap::core` (RFC 8620, 8887, 9749) ne sait rien du courrier : le lot 20 s'en servira ;
* `jmap::mail` (RFC 8621, 9425, 9661) s'appuie sur `core` et sur `mime`.

Écrit pour Lyxal OS d'après les RFC ; aucun code de Stalwart repris, `jmap-tools` non repris. Aucune dépendance nouvelle : `serde`, `serde_json`, `mail-parser`, `mail-builder`, `time`, `base64` sont déjà celles du paquet.

## B2. Contrat Rust public

| Module | Contenu |
| :--- | :--- |
| `core::json` | `parse_json`, `JsonLimits`, `JsonError` : valeur JSON sous bornes, membres en double refusés (I-JSON) |
| `core::types` | `Id`, `IdRef` (`#création`), `UtcDate`, `Date` |
| `core::fields` | `Fields` : lecture typée des arguments et des objets, propriétés fausses réunies |
| `core::request` | `Request`, `Invocation`, `Response`, `CreatedIds`, `CoreLimits` |
| `core::pointer` | `Pointer` (RFC 6901, et `*` de RFC 8620 §3.7), `resolve_references` |
| `core::error` | `RequestError`, `MethodError`, `SetError` |
| `core::method` | arguments et réponses communs : `get`, `changes`, `set`, `copy`, `query`, `queryChanges`, `Blob/copy` |
| `core::patch` | `PatchObject` |
| `core::filter` | `Filter<C>` en ordre postfixe |
| `core::session` | `Session`, `Account`, capacités du cœur, de WebSocket et de VAPID |
| `core::push` | `StateChange`, `PushVerification`, `PushSubscription`, paramètres d'EventSource |
| `core::websocket` | trames RFC 8887 |
| `mail::method` | `MailMethod` : nom, type et capacité de chaque méthode du plan |
| `mail::{mailbox, thread, identity, submission, vacation, sieve, quota, snippet}` | objets, arguments propres, filtres et tris |
| `mail::email` | arguments d'`Email/*`, propriétés demandées, modification |
| `mail::{header, address}` | propriétés `header:…`, formes lues et écrites, adresses |
| `mail::body` | découpage `textBody` / `htmlBody` / `attachments` (§4.1.4), valeurs de corps |
| `mail::search` | filtre d'`Email/query` → programme postfixe de critères, tris |
| `mail::draft`, `mail::build` | création d'un Email contrôlée (§4.6), message écrit par `mail-builder` |
| `mail::blob` | identifiants de blob des trois sortes |

## B3. Bornes

| Borne | Valeur |
| :--- | :--- |
| Corps d'une requête, appels, objets par appel | `CoreLimits` : 10 000 000 octets, 16, 500 |
| JSON | 32 niveaux, 200 000 valeurs |
| Référence de résultat | 5 000 éléments, 20 000 valeurs parcourues, 512 Kio, 32 niveaux ; 8 références par appel ; pointeur de 32 segments |
| Filtre | 1 000 nœuds une fois traduit, borne du programme de `fn::mail_message_search` ; 32 critères de texte |
| Mot-clé, identifiant | 255 caractères |
| Message construit | 1 000 parties, 20 niveaux (`MimeLimits`) ; taille donnée par l'appelant |

## B4. Essais

Exemples des RFC 8620, 8621, 8887, 9425 et 9661 rejoués ; algorithme de §4.1.4 transposé et comparé sur l'exemple de la RFC et sur des arbres tirés au hasard ; chaque erreur ; message construit puis relu par `mime::parse`. Cinq cibles de fuzzing : `jmap_request`, `jmap_reference`, `jmap_patch`, `jmap_filter`, `jmap_message`.

## B5. Possibilités SurrealDB évaluées

**Sans objet** : ce sous-lot n'écrit ni table, ni fonction, ni requête ; il ne connaît pas la base. Les choix du lot sont au §11 et reviennent aux sous-lots 12a et 12c à 12j.

---

# Sous-lot 12a — socle de synchronisation (SurrealQL, enveloppes Rust)

> **Validé par le CTO le 2026-12-30 (délégation)**, décisions A-1 à A-6 comprises. Écrit et mesuré ; rien de ce qui suit n'appartient au 12c ni aux suivants.

## A1. Champs et table

| Table | Ajout |
| :--- | :--- |
| `mail_account` | `states` : objet fermé `{ mailbox, email, thread, delivery }`, écrit dans la même mise à jour que `modseq` |
| `mail_mailbox` | `visible_total`, `unread`, `total_threads`, `unread_threads`, `counters_modseq`, `create_modseq` |
| `mail_message` | `visible_modseq` (`VALUE` : absent si `\Deleted`) ; index unique `(account, email_id)` ; mots-clés de 255 caractères ; `decoded_size` des parties de la structure, rangé seulement s'il diffère de `size` |
| `mail_tombstone` | `email_id`, `thread` |
| `mail_message_date` | vue de compte : `mailbox` et `uid` absents, clé `<compte>_<5·10^17 − date en µs>_<email_id>` |
| `34_mail_thread` (nouvelle) | clé `<compte>_<fil>` ; `boxes: [{ mailbox, total, unread }]`, `modseq`, `modseq_before`, `create_modseq` ; index `(account, modseq)` |

Un fil vide garde sa fiche, qui sert de tombale ; elle part avec la dernière tombale de ses messages. Le module n'a pas de dossier `migrations/` : les schémas déclaratifs sont modifiés en place.

## A2. Fonctions publiques (`functions/mail_jmap.surql`)

| Fonction | Paramètres → données |
| :--- | :--- |
| `fn::mail_account_scope` | `{ account?, language? }` → `{ account, tenant }` |
| `fn::mail_jmap_states` | `{ account?, language? }` → `{ mailbox, email, thread, delivery }` |
| `fn::mail_email_changes`, `fn::mail_thread_changes` | `{ account?, since, base?, limit? (500, de 1 à 5 000), language? }` → `{ created, updated, destroyed, state, base, more }` |
| `fn::mail_mailbox_changes` | mêmes paramètres → même réponse et `counters_only` |

`account` absent : celui de la session. Droit : titulaire et compte de service ; administrateur `MAIL_PERMISSION_DENIED`, toute autre personne `MAIL_ACCOUNT_NOT_FOUND`.

**`base`.** Un état rendu au milieu d'une synchronisation en plusieurs pages désigne deux numéros : jusqu'où tout est rendu (`state`) et d'où le client est parti (`base`). Sans `base`, un objet créé avant la coupure puis modifié après serait annoncé « modifié » à un client qui ne l'a jamais reçu. L'état JMAP opaque du 12c portera les deux.

## A3. Fonctions internes

* `functions/mail_jmap.surql` : `fn::mail_changes_account`, `fn::mail_changes_open`, `fn::mail_changes_page`.
* `functions/mail_sync.surql` : `fn::mail_message_apply` (effets d'un message, sortis de `fn::mail_counters_apply`), `fn::mail_thread_key`, `fn::mail_thread_unread`, `fn::mail_thread_shift`, `fn::mail_threads_trash_apply`, `fn::mail_account_date_key`, `fn::mail_account_date_page`.
* Modifiées : `fn::mail_write_refusal`, `fn::mail_counters_apply`, `fn::mail_message_create`, `_move`, `_flags_set`, `fn::mail_delivery_inscribe` (sans `email_id`), `fn::mail_subscription_set`, `fn::mail_tombstone_purge`, `fn::mail_account_purge_step`, et les bornes de mots-clés de `mail_quarantine` et `mail_search`.

Primitives du Core : `fn::validation_fields_execute`, `fn::validation_record`, `fn::validation_integer`, `fn::validation_language_code`. Aucun besoin de Core ni de cryptographie.

## A4. Erreurs

Un code nouveau, `MAIL_CHANGES_UNAVAILABLE` (thème `messages`) : état inconnu du compte, ou un seul numéro porte plus de `limit` changements. `MAIL_CHANGES_TOO_OLD` réutilisé sous le plancher. Tous deux donneront `cannotCalculateChanges`. Le thème `error/jmap/` naîtra avec ses codes, au 12c.

## A5. Rust

`models::{AccountScopeParams, AccountScope, JmapStates, SyncPoint, JmapChangesParams, JmapChanges, MailboxChanges}` ; `MailStore::{account_scope, jmap_states, email_changes, thread_changes, mailbox_changes}` ; `AccountGrant` (modèle de `MailboxGrant`) ; `BodyPart::decoded_size` dans `lyxal_mail_proto`.

## A6. Possibilités SurrealDB évaluées : essais faits sur le binaire 3.3.4

| Possibilité | Résultat de l'essai | Choix |
| :--- | :--- | :--- |
| Index unique `(account, email_id)` | `DELETE` puis `CREATE` de la même clé dans une transaction : accepté ; vrai doublon : refusé | **utilisé**, unique |
| Objet imbriqué typé (`states`) | `SET states.x`, `object::extend` corrects ; clé inconnue refusée | **utilisé** |
| Champ `COMPUTED` indexé | refusé : « Computed fields cannot be indexed » | non retenu |
| Champ `VALUE` | `visible_modseq` tenu à chaque écriture, `\Deleted` posé ou retiré | **utilisé** |
| `DEFINE SEQUENCE` | trou après une transaction annulée | non retenue |
| `CHANGEFEED`, `SHOW CHANGES` | commande de premier niveau seulement, refusée dans une fonction ; `WHERE` refusé, donc aucun filtre par compte ou par droits ; un déplacement donne une suppression et une fiche entière | non retenu |
| Plage d'identifiants dans `FROM` | 50 fiches parmi 100 000 : 0,5 à 1 ms | **utilisée** (vue de compte) |
| `ORDER BY id DESC LIMIT` sur une plage | **fiches fausses** (défaut de 3.3.4) | évité : clé de date inversée, lue en ordre croissant |
| `account = $a AND modseq > $s ORDER BY modseq LIMIT n` | 0,8 ms ; avec une borne haute en plus : 250 ms | **utilisé**, borne haute appliquée après lecture |
| `email_id IN $liste` | 250 à 300 ms, contre 50 µs par recherche unitaire | évité |
| Fermetures dans une fonction appelée par message | chaque appel recopie toutes les variables | évitées sur le chemin de la remise |
| Relations, plein texte, similarité, `LIVE`, vues, index `COUNT`, `DEFINE ACCESS`, `FLEXIBLE` | — | raisons du §11 inchangées ; `LIVE` servira au 12h |

## A7. Mesures et choix (J6)

Avant et après intercalés au hasard sur le même serveur ; intervalle à 95 % par rééchantillonnage apparié ; machine partagée. Médiane, par message.

| Mesure | Avant | Après | Écart |
| :--- | ---: | ---: | ---: |
| Remise entière, côté base (400) | 56,0 ms | 56,6 ms | +0,9 % [−1,1 ; +3,3] |
| Inscription seule, lot de 1 (400) | 25,9 ms | 27,0 ms | +4,4 % [+3,1 ; +5,7] |
| Inscription seule, lot de 32 (90) | 16,3 ms | 17,2 ms | +5,7 % [+3,6 ; +8,3] |
| `$seen` par lot de 100 (40) | 2,65 ms | 2,99 ms | +12,6 % |
| Autre drapeau par lot de 100 (40) | 2,53 ms | 2,67 ms | +5,7 % |
| Déplacement par lot de 100 (40) | 13,4 ms | 17,1 ms | +27 % |
| `\Deleted` posé, lot de 32 (24) | 2,62 ms | 5,69 ms | +117 % |
| Effacement d'un message déjà `\Deleted`, lot de 32 (24) | 7,71 ms | 8,09 ms | +5 % |
| Suppression d'un dossier de 512 messages d'un même fil (3) | 8,4 ms | 12,2 ms | +46 % |

L'objectif (moins de 5 % sur la remise) est tenu sur la remise entière ; il ne l'est pas sur la seule transaction d'inscription des lots de 32, dont la médiane dépasse 5 %. Retirer la vue par date ne gagne rien de mesurable (−0,2 %) ; retirer la table des fils gagnait 2 à 3 % de l'inscription avant son allègement. **Les deux sont gardées** : les replis de §4.6 (fusion de tous les dossiers) et de §4.7 (calcul à la lecture) reportent le travail sur chaque ouverture de boîte, en proportion du nombre de dossiers ou de fils (non mesuré).

Lectures, compte de 5 000 messages et 100 dossiers, p95 côté base : `Email/changes` de 100 changements 13 ms (objectif 60 ms, à revoir de bout en bout au 12c), 500 créations 101 ms, `Thread/changes` 5 ms, `Mailbox/changes` 7 ms, liste des 100 dossiers 7 ms, états 3 ms, 50 messages de la vue de compte 2 ms.

## A8. Décisions (validées)

| N° | Décision |
| :--- | :--- |
| **A-1** | Un `email_id` **par inscription** : une remise Sieve dans plusieurs dossiers donnait le même à toutes ses copies, contraire à J1 et à l'index unique. **Effet visible en IMAP** : `EMAILID` diffère entre ces copies, comme déjà après `COPY` ; `THREADID` reste commun |
| **A-2** | `mail_tombstone.visible_modseq` (§4.3) **non ajouté** : il n'aurait servi qu'à taire un Email créé puis détruit entre deux états, ce que RFC 8620 §5.2 n'exige pas |
| **A-3** | `states` limité aux quatre types du 12a ; les autres viennent avec leurs objets |
| **A-4** | Changement de rôle `trash` : `unread_threads` recalculé pour les fils partagés avec ce dossier, dans la même transaction |
| **A-5** | Un abonnement est une propriété du dossier (`isSubscribed`) : il fait avancer son `modseq` |
| **A-6** | Vue par date et table des fils gardées (A7), coût du déplacement et de l'effacement accepté : à réduire avec les effacements par lot de la feuille de route |

## A9. Essais

`tests/jmap_synchronisation.test.surql` (états, pages, `base`, corbeille, purge, gardes, isolement) et le modèle aléatoire `tests/it/jmap_sync.rs` (`LYXAL_JMAP_SEED`, `LYXAL_JMAP_STEPS`) : écritures tirées au hasard, clients à plusieurs tailles de page qui n'appliquent que les réponses, état final comparé à une lecture complète.

---

# Sous-lot 12c — serveur JMAP en lecture

> **Validé par le CTO le 2026-12-30 (délégation).** Suit les décisions J1 à J16 et A-1 à A-6.

## C1. Objet

Un logiciel se connecte, lit et tient à jour une boîte : session, `Core/echo`, `Mailbox/get` et `/changes`, `Thread/get` et `/changes`, `Email/get`, `/changes` et `/parse`, `Quota/get`, `/changes`, `/query` et `/queryChanges`, téléchargement, SRV `_jmap._tcp`. Aucune écriture : toute autre méthode répond `unknownMethod`, le compte est annoncé `isReadOnly`. La recherche (`*/query`) vient au 12d.

## C2. SurrealQL

| Fonction | Paramètres → données |
| :--- | :--- |
| **M** `fn::mail_account_scope` (`mail_jmap.surql`) | mêmes paramètres → `{ account, tenant, name, max_message_bytes }` : elle tient lieu de `fn::mail_jmap_session` du §10.2. **Seul appel au nom de la personne** par requête HTTP : il construit `AccountGrant` ; compte absent, interdit ou désactivé : session sans compte |
| **N** `fn::mail_jmap_mailboxes` (`mail_jmap.surql`) | `{ account, language? }` → `{ mailboxes: [{ id, name, parent, role, sort_order, total, unread, total_threads, unread_threads, subscribed }], state }` |
| **N** `fn::mail_email_get` (`mail_jmap.surql`) | `{ account, ids? (500 au plus ; absent : tous), parts? (envelope, structure, content), language? }` → `{ emails, missing, more, state }` ; un message `\Deleted` est absent ; `content` : place et protection du fichier chiffré, pour lire les octets sans second appel par message |
| **M** `fn::mail_thread_get` (`mail_message.surql`) | `{ account?, threads? (500 au plus ; absent : tous), max_emails? (10 000 par défaut), language? }` → `{ threads: [{ id, emails }], missing, more, total, state }` : messages visibles, par date. L'ancienne forme (un fil, identifiants de fiches) n'avait aucun appelant |
| **N** interne `fn::mail__dns_jmap_records`, **M** `fn::mail__dns_config`, `fn::mail__dns_records` | `jmap: { host }` → SRV `_jmap._tcp.<domaine>` `0 1 443 <hôte>`, exclusif |

L'état (`state`) est lu dans la même transaction que les objets. Réutilisées telles quelles : `fn::mail_email_changes`, `fn::mail_thread_changes`, `fn::mail_mailbox_changes`, `fn::mail_quota_get`. Aucune table, aucun index, aucune lecture d'un autre module.

Core : `fn::validation_fields_execute`, `_record`, `_array_length`, `_array_unique`, `_required_string`, `_enum`, `_dns_name`, `_language_code`. Aucun besoin de Core ni de cryptographie.

## C3. Rust

| Place | Contenu |
| :--- | :--- |
| `lyxal_mail_proto::jmap::mail::{preview, decode}` | aperçu de 256 caractères au plus d'un début de texte ou de HTML ; partie décodée au fil de la lecture |
| `lyxal_mail::jmap::service` | registre `JmapService` par capacité et exécution d'une requête (ordre, références, délai, mémoire) ; rien du courrier (lot 20) |
| `lyxal_mail::jmap` | `MailJmap` : dossiers, fils, messages, quota, analyse, blobs, états, cache d'aperçus ; table unique des erreurs |
| `hôte/src/web` | sorti de `hôte/src/dav` pour les deux : connexion Basic, limites du compte, corps lu en mémoire réservée, réponse longue suivie et abandonnée, mesures et journal |
| `hôte/src/jmap` | routes, erreurs, téléchargement ; section `[jmap]` dans `config.rs` |

**État** d'`Email`, `Thread` et `Mailbox` : `1.<state>.<base>`, ou `1.<state>` quand ils sont égaux. **État** de `Quota` : `1.<volume>`, suivi de `.<limite>` si elle existe, qui suffit à calculer les changements. État illisible : `cannotCalculateChanges`.

**Isolation.** L'`accountId` est comparé au compte du contrôle ; tout autre répond `accountNotFound`, sans interroger la base. Un identifiant d'autrui est `notFound` ; un téléchargement refusé est un `404` sans détail, identique pour « absent » et « interdit ».

## C4. Réglages et bornes

Section `[jmap]` : `enabled` (faux), `bind`, `host`, `proxy_networks`, `requests_per_minute_per_account` (600), `concurrent_requests_per_account` (4), `max_response_bytes` (32 Mio). Même écoute que `[dav]` et `[mta_sts]` si l'adresse est commune ; même nom permis que `[dav]` : les adresses `/jmap/` et `/.well-known/jmap` les séparent.

| Borne | Valeur |
| :--- | :--- |
| Requête | `CoreLimits` ; mémoire du corps et de son arbre réservée avant lecture, sinon `503` |
| Requête lue, réponses et octets tenus par une méthode | `max_response_bytes` (16 à 256 Mio) ensemble, réservés sur le budget du nœud ; au-delà `requestTooLarge`, budget épuisé `serverUnavailable` |
| `/changes` sans `maxChanges` | 500 ; 5 000 si un seul numéro en porte davantage |
| `Email/get` | base lue par 50 messages |
| Durée d'une méthode | 30 s, puis `serverUnavailable` |
| Lectures de fichiers en parallèle, par méthode | 8 |
| Aperçu | 4 Kio lus (16 Kio pour du HTML), 256 caractères ; cache de 8 Mio par nœud, clé : identifiant du contenu |
| Téléchargement d'une partie d'un message joint encodé, `Email/parse` | message entier en mémoire réservée, dans la même borne |

## C5. Erreurs

Aucun code `MAIL_*` nouveau : un objet absent est rendu dans `notFound`, un état inutilisable par les codes du 12a. Le thème `error/jmap/` naîtra avec le premier code propre à JMAP (12e). Hôte : `GROUPWARE_JMAP_BAD_REQUEST`, `_UNAUTHORIZED`, `_RATE_LIMITED`, `_TOO_LARGE`, `_UNAVAILABLE`, comme `GROUPWARE_DAV_*`.

Table de `lyxal_mail::jmap::error` : `MAIL_CHANGES_UNAVAILABLE`, `MAIL_CHANGES_TOO_OLD` → `cannotCalculateChanges` ; `MAIL_ACCOUNT_NOT_FOUND`, `MAIL_PERMISSION_DENIED` → `accountNotFound` ; `MAIL_INVALID_PARAMETERS` → `invalidArguments` ; panne passagère, `MAIL_CONTENT_UNAVAILABLE` → `serverUnavailable` ; le reste → `serverFail`, journalisé avec son seul code.

## C6. Possibilités SurrealDB évaluées

| Possibilité | Choix |
| :--- | :--- |
| Index composé unique `(account, email_id)`, `(account, thread)` | **utilisés**, une recherche par identifiant (A6 : `IN` coûte 250 à 300 ms) |
| Transaction implicite d'une fonction | **utilisée** : objets et état lus ensemble |
| Objets imbriqués (`envelope`, `structure`, `states`) | **utilisés**, rendus seulement à la demande |
| Relations | non retenues : un message n'a qu'un dossier et qu'un fil, tous deux indexés |
| Plein texte, similarité | sans objet avant le 12d |
| `LIVE SELECT` | au 12h ; le cache d'aperçus n'en a pas besoin, un contenu ne change pas |
| `CHANGEFEED`, séquences, vues, champs `COMPUTED`, index `COUNT` | sans objet : rien n'est écrit (A6) |
| Événements, permissions, `DEFINE ACCESS` | inchangés |
| `FLEXIBLE` | sans objet |

## C7. Décisions hors plan (validées par le CTO le 2026-12-30, délégation)

| N° | Décision |
| :--- | :--- |
| **C-1** | `fn::mail_jmap_mailboxes` plutôt que `fn::mail_mailbox_list` élargie : IMAP n'a besoin ni de l'état ni de l'abonnement, JMAP ni des mots-clés |
| **C-2** | Thème `error/jmap/` repoussé (C5) |
| **C-3** | `ids: null` : tous les objets s'ils sont 500 au plus, sinon `requestTooLarge` |
| **C-4** | `uploadUrl` et `eventSourceUrl`, obligatoires dans une session, annoncent leur adresse future, qui répond `404` jusqu'aux 12f et 12h |
| **C-5** | La partie commune de DAV sort dans `hôte/src/web` : aucune copie, aucun changement de comportement de DAV |
| **C-6** | `fn::mail_account_scope` complétée plutôt qu'une `fn::mail_jmap_session` de plus : un seul contrôle, une seule fonction |
| **C-7** | `name` du compte et `username` : adresse principale du compte ; `username` vide si la personne n'a pas de compte ; aucune n'est journalisée |
| **C-8** | Aucun droit d'écriture dans `myRights` tant que rien ne s'écrit : le compte est `isReadOnly` |
| **C-9** | Trop de requêtes à la fois : `429` et `Retry-After`, avec l'erreur `limit` `maxConcurrentRequests` de la RFC 8620 |

## C8. Essais et mesures

`tests/jmap_synchronisation.test.surql` complété (mêmes messages d'essai) ; tests unitaires de `lyxal_mail::jmap` ; `apps/lyxal-groupware/tests/it/jmap.rs` en HTTPS réel : lecture et synchronisation complètes, chaque méthode sous autre personne, autre organisation, administrateur, autre protocole et mot de passe révoqué, limites, mémoire, segment altéré, arrêt. Mesures du §14 qui portent sur ces méthodes.

**Résultat** (30 décembre 2026, tableau dans le `README.md`, « JMAP en lecture ») : deux objectifs sur six tenus (métadonnées, aperçu en cache), quatre manqués (session, aperçu à froid, `Email/changes`, `Mailbox/get`), sur 5 000 messages et non 100 000.

**Décidé** : une connexion sans compte dans `lyxal_host` pour ouvrir les sessions des personnes, à faire en premier au 12d. Une connexion de personne qui échoue reste alors sans droits, au lieu de garder ceux du système. Le SDK rejoue la connexion du compte système à chaque session clonée, environ 24 ms par requête JMAP ou DAV.

---

# Sous-lot 12d — recherche JMAP

> **Validé par le CTO le 2026-12-30 (délégation).** Suit les décisions J1 à J16, A-1 à A-6 et C-1 à C-9.

## D1. Objet

`Mailbox/query`, `Email/query`, `Email/queryChanges`, `SearchSnippet/get`, et `Mailbox/queryChanges` qui répond toujours `cannotCalculateChanges`. `emailQuerySortOptions` annonce les sept tris du §5.3. `Email/queryChanges` s'en tient au §4.5 : l'élargir attend ce que demandent les vrais clients (J5, 12j).

Préalable, dans son propre commit : la connexion sans compte de C8 (`lyxal_host::persons`).

## D2. SurrealQL

| Fonction | Paramètres → données |
| :--- | :--- |
| **N** `fn::mail_email_query` (`mail_query.surql`) | `{ account, criteria?, mailbox?, after?, messages?, texts?, limit?, keys?, language? }` → `{ rows: [{ uid, id, thread, received_at, keys? }], matched?, unindexed, next?, state }` : une fenêtre de messages visibles, du plus récent au plus ancien, ou les messages nommés (`messages`, 1 000 au plus). `matched` absent : tous les messages de la fenêtre conviennent. Les totaux viennent de `fn::mail_jmap_mailboxes` |
| **N** `fn::mail_email_query_changes` (`mail_query.surql`) | `{ account, since, mailbox?, max_changes?, language? }` → `{ removed, added: [{ id, rank }], total, state }` |
| **N** `fn::mail_search_account_resolve` (`mail_search.surql`) | `{ account, leaves, text_version, max_keys? (10 000), language? }` → `{ found: [[clé de message]], unindexed: [clé de message], more, total }` ; au-delà de `max_keys`, seul le nombre est rendu, pour que la mémoire soit prise avant la seconde lecture ; session système seulement, comme `fn::mail_search_text_resolve` |
| **M** `fn::mail_search_check` | liste des feuilles permises en paramètre : IMAP garde exactement les siennes |
| **M** `fn::mail_search_leaf_valid`, `fn::mail_search_match` | feuilles de plus : `mailbox`, `mailbox_other`, `attachment`, `thread_some`, `thread_all`. Celles d'IMAP ne changent pas |
| **N** internes | `fn::mail_query_page`, `fn::mail_query_rows` et `fn::mail_query_named` (lignes d'une fenêtre, ou nommées), `fn::mail_query_program`, `fn::mail_query_threads` (fils qui conviennent à une feuille de fil), `fn::mail_query_ranks` (rang des ajouts), `fn::mail_query_texts_check` |

`uid` est ici la clé de la fiche `mail_message`, propre à tout le compte : `fn::mail_search_match` compare des ensembles et n'a pas à savoir ce que vaut un `uid`.

Core réutilisé : `fn::validation_fields_execute`, `_record`, `_integer`, `_boolean`, `_required_string`, `_regex`, `_enum`, `_array_length`, `_array_of_strings`, `_array_unique`, `_max_serialized_length`, `_language_code`. Aucun besoin de Core ni de cryptographie. Aucune table, aucun champ, aucun index de plus.

## D3. Rust

| Place | Contenu |
| :--- | :--- |
| `lyxal_mail_proto::jmap::mail::highlight` | passage d'un texte où sont les mots cherchés, en HTML échappé, `<mark>` compris dans les 255 octets |
| `lyxal_mail::jmap::filter` | filtre traduit en critères de la base et de l'index, constantes repliées, dossier commun pris comme source |
| `lyxal_mail::jmap::query` | `Mailbox/query`, `Email/query`, `Email/queryChanges` : choix du chemin, page, ancre, fils réunis, total, tris |
| `lyxal_mail::jmap::text` | feuilles de texte (index), contenus pas encore indexés, `SearchSnippet/get` |
| `lyxal_mail::search` | `SearchIndex::resolve_account`, sur la preuve `AccountGrant` |
| hôte | l'index du nœud est remis à `MailJmap` ; aucune section de configuration |

**Chemins d'`Email/query`**, du moins cher au plus cher :

1. tri par réception décroissante, sans texte : fenêtres de la vue par date (compte ou dossier), arrêtées dès que la page demandée est pleine. Fenêtre de la taille de la page d'abord, puis quatre fois plus grande à chaque pas ;
2. total, position comptée depuis la fin, autre tri ou réception croissante : toutes les fenêtres, puis tri en Rust. Le total d'un dossier ou du compte sans autre critère vient des compteurs, fils réunis compris pour un dossier ;
3. texte : les messages que l'index trouve, et ceux qu'il ne connaît pas encore, sont évalués par lots ; les autres messages ne sont parcourus que si le filtre peut convenir sans aucun texte (`OR`, `NOT`).

**Ordre.** Sans tri demandé : réception décroissante. À égalité : réception décroissante, puis la clé de la vue. `subject`, `from`, `to` : comme `SORT` d'IMAP (sujet de base, nom affiché, `i;ascii-casemap`). `sentAt` absent : réception.

**Texte.** Un mot est cherché comme en IMAP : par sa racine dans `text` et `body`, par son début dans `from`, `to`, `cc`, `bcc`, `subject` (moins de trois caractères : partie de mot, en base). Un contenu pas encore indexé est lu et vérifié ; jamais un résultat incomplet présenté comme complet.

**`Email/queryChanges`.** `added` : messages devenus visibles, ou entrés dans le dossier, depuis l'état. `removed` : effacés, sortis du dossier, passés `\Deleted`, et tout ajout qui avait pu être déjà là. `upToId` est accepté sans effet : le serveur peut l'ignorer (RFC 8620 §5.6).

**Isolation.** `AccountGrant` seul ; chaque lecture filtre par le compte contrôlé. Un dossier inconnu ou d'autrui donne une liste vide, sans distinction ; un message d'autrui est `notFound` dans `SearchSnippet/get`.

## D4. Bornes et erreurs

| Borne | Valeur | Au-delà |
| :--- | :--- | :--- |
| Résultats par page | 500 (`limit` rendu) | page coupée |
| Messages parcourus par requête | 200 000 | `unsupportedFilter` (`unsupportedSort` si seul le tri oblige à tout lire) |
| Fenêtre | 5 000 messages ; 1 000 avec une feuille de fil | |
| Messages trouvés par une feuille de texte | 50 000 | `unsupportedFilter` |
| Contenus pas encore indexés à lire | 2 000 messages, 256 Mio, comme IMAP | `unsupportedFilter` |
| Mots d'une feuille de texte | 32 | `unsupportedFilter` |
| Mémoire | tout ce qui est tenu est pris sur `Meter` avant de l'être | `requestTooLarge`, `serverUnavailable` |
| Changements d'`Email/queryChanges` | 5 000 lignes lues, 1 000 ajouts | `cannotCalculateChanges` |
| `SearchSnippet/get` | 256 Kio lus par message, 16 Mio par appel | `preview` à `null` |
| Durée | `METHOD_TIMEOUT` | `serverUnavailable` |

Trois codes `MAIL_*` dans le thème `error/jmap/`, qui naît ici (C-2) : `MAIL_QUERY_CHANGES_UNSUPPORTED` → `cannotCalculateChanges`, `MAIL_QUERY_CHANGES_TOO_MANY` → `tooManyChanges`, `MAIL_QUERY_CURSOR_INVALID` → `serverFail` (faute du serveur). `MAIL_SEARCH_LIMIT` → `unsupportedFilter`.

## D5. Possibilités SurrealDB évaluées

Essais sur le binaire 3.3.4 (RocksDB, 50 000 messages, 20 000 fils), machine partagée.

| Possibilité | Choix |
| :--- | :--- |
| Plage d'identifiants dans `FROM` et `LIMIT` (vue par date) | **utilisée** : 50 messages en 0,5 à 0,9 ms, à toute profondeur par curseur ; `START 40000` coûte 13 ms |
| Lien `message.{ … }` depuis la vue | **utilisé** : 5 000 messages complets en 71 ms, contre 100 à 150 ms par liste d'identifiants |
| Champs `thread` et `email_id` recopiés dans la vue | non retenus : 5 000 lignes en 10 à 15 ms au lieu de 56, mais une écriture plus lourde à chaque remise et à chaque `\Deleted` |
| Un fil à la fois par l'index `(account, thread)` | **utilisé** : 200 fils en 12 à 22 ms ; `thread IN $fils` : 490 à 670 ms |
| Ensembles et `IN` pour joindre lignes et résultats | non retenus : 1 667 parmi 5 000 en 240 ms, `<set>` compris. La base rend les clés trouvées, Rust joint |
| Opérations d'ensembles hachées (`array::complement`) | **utilisées** (`fn::mail_search_match`, comme IMAP) |
| `count()` sur une plage | pour les rangs de `queryChanges` seulement : 50 000 lignes en 80 à 145 ms. Les totaux viennent des compteurs |
| Plein texte (`FULLTEXT`, `@@`) | **utilisé** : l'index à jetons opaques du lot 9. `search::score` et `search::highlight` sans objet : l'index ne contient aucun mot lisible |
| Similarité (`HNSW`) | sans objet : JMAP cherche des mots |
| Relations, `CHANGEFEED`, séquences, vues, `COMPUTED`, événements, permissions, `DEFINE ACCESS`, `FLEXIBLE` | sans objet ou inchangés : rien n'est écrit |
| `LIVE SELECT` | au 12h |
| Index `COUNT` | non retenu : les compteurs des dossiers existent et suivent `\Deleted` |

## D6. Décisions hors plan (validées par le CTO le 2026-12-30, délégation)

| N° | Décision |
| :--- | :--- |
| **D-1** | Borne de parcours dépassée : `unsupportedFilter` ou `unsupportedSort` (question laissée ouverte au §5.3). Jamais un total faux ni une liste tronquée |
| **D-2** | Une suite de mots entre guillemets trouve les messages qui ont **tous ces mots**, pas forcément côte à côte : l'index n'a pas les positions, et relire chaque message serait trop cher |
| **D-3** | `inMailbox` inconnu : liste vide plutôt qu'une erreur (la RFC n'en prévoit pas) |
| **D-4** | `queryState` est l'état `Email` du compte : il change à tout changement de message, `queryChanges` répond alors sans rien |
| **D-5** | Sans index (clé applicative ou stockage chiffré absents) : `text`, `body` et les en-têtes hors enveloppe répondent `unsupportedFilter` ; les champs de l'enveloppe restent cherchés en base |
| **D-6** | `sortAsTree` : à égalité de rang, les dossiers se rangent par nom puis identifiant |
| **D-7** | Une propriété de filtre inconnue répond `invalidArguments`, comme au 12b, et non `unsupportedFilter` |

## D7. Essais et mesures

`tests/jmap_requetes.test.surql` (chaque fonction, bornes, isolement) ; modèle aléatoire de `queryChanges` (`tests/it/jmap_sync.rs`) : le client n'applique que `removed` et `added`, sa liste est comparée à une requête neuve ; recherches d'IMAP (`imap.test.surql`, `recherche_*.test.surql`, `imap_index`) inchangées ; `apps/lyxal-groupware/tests/it/jmap_search.rs` et `jmap.rs` en HTTPS réel, sous autre personne, administrateur et autre organisation. Mesures du §14, et de nouveau celles du 12c.

**Résultat** (30 décembre 2026, 5 000 messages et non 100 000 ; tableaux dans le `README.md`) : `Email/query` tient ses deux objectifs. Celles du 12c, sessions ouvertes sur la connexion sans compte : cinq objectifs sur six tenus ; l'aperçu à froid manque encore le sien (450 ms au lieu de 300).

---

# Sous-lot 12e — écriture JMAP (`lyxal_mail::jmap`)

> Rédigé avant le code, mis à jour avec lui ; décisions hors plan en E6.

## E1. Objet

Téléversement (`POST /jmap/upload/{accountId}/`), `Mailbox/set`, `Email/set`, `Email/import`, `Email/copy`, `Blob/copy`. Le compte annoncé n'est plus en lecture seule ; `myRights` et `mayCreateTopLevelMailbox` disent ce que le titulaire peut faire. Pas d'envoi (12f) ni de temps réel (12h, 12i). `C-4` est levée pour `uploadUrl`.

## E2. SurrealQL

**Table `mail_upload`** (`schema/36_mail_upload.surql`) : `tenant`, `account` (cascade), `key` (unique), `object`, `state` (`pending`, `stored`), `size`, `media_type`, `kept_until`, `expires_at`, `created_at`. Clé : UUID v7, écrite `U<clé>` par JMAP. Lue et écrite par la session système seule. Index : `key` (unique), `account`, `expires_at`.

**Téléversements** (`functions/mail_upload.surql`), sous la session système, après `AccountGrant` :

| Fonction | Contrat |
| :--- | :--- |
| `fn::mail_upload_begin` | `{ account, size (absente : inconnue), media_type }` → `{ upload, key, bucket_name, max_size, tenant }`. Compte actif, 50 Mo par fichier (et au plus `max_message_bytes` : un fichier plus grand ne partirait jamais), 1 Gio et 1 000 fichiers par compte (les plus anciens non protégés partent d'abord, avec leur fichier), et quota de la boîte : ce qui n'y tiendrait pas est refusé tout de suite |
| `fn::mail_upload_commit` | `{ account, upload, object }` → `{ id, size, media_type }`. Fichier disponible, à sa clé, dans le bucket chiffré `lyxal-mail` de l'organisation ; taille réelle relue et bornes revérifiées |
| `fn::mail_upload_release` | `{ account, upload }` : écriture abandonnée, fiche et fichier retirés ensemble |
| `fn::mail_upload_open` | `{ account, uploads (500 au plus) }` → `{ uploads: [{ id, size, media_type, file }], missing }` : ceux du compte seulement ; protégés une heure de plus |
| `fn::mail_upload_purge` | `{ limit }` : échus retirés avec leur fichier ; tâche `mail.maintenance`. `fn::mail_account_purge_step` retire ceux d'un compte supprimé |

**Écriture** (`functions/mail_jmap_write.surql`), sous la session système, après `AccountGrant`. Chaque fonction exige `account`, y rattache elle-même chaque dossier et chaque message (un objet d'autrui répond comme un inconnu), compare `if_state` à l'état courant, appelle les fonctions déjà utilisées par IMAP **dans la même transaction**, et rend `old_state` et `new_state`. Un échec après une première écriture lève (`THROW`) le code de l'erreur : rien n'est gardé.

| Fonction | Contrat |
| :--- | :--- |
| `fn::mail_email_create` | `{ account, if_state, message (fn::mail_message_create) }` → `{ email_id, thread, size, old_state, new_state }` |
| `fn::mail_email_update` | `{ account, if_state, emails (50 au plus), mailbox, add, remove, replace }` → `{ updated, missing, … }` : mots-clés et dossier en une transaction, par `fn::mail_message_move` et `fn::mail_message_flags_set`, gestes anti-spam compris |
| `fn::mail_email_destroy` | `{ account, if_state, emails (50 au plus) }` → `{ destroyed, missing, … }`, par `fn::mail_message_expunge` |
| `fn::mail_jmap_mailbox_create` | `{ account, if_state, name, parent, role, sort_order, subscribed }` → `{ mailbox, … }` |
| `fn::mail_jmap_mailbox_update` | `{ account, if_state, updates: [{ mailbox, name, parent, role, sort_order, clear, subscribed }] }` → `{ mailboxes, … }` : tout ou rien ; à plusieurs, noms et rôles sont libérés d'abord (deux dossiers échangent leurs noms) |
| `fn::mail_jmap_mailbox_destroy` | `{ account, if_state, mailbox, remove_messages }` → `{ destroyed, … }` : au-delà de 100 messages, en efface 100 et rend `destroyed: false`, à rappeler |

Interne : `fn::mail_jmap_write_open($account, $if_state, $type)` (compte actif, état comparé), `fn::mail_jmap_result($result)` (données d'une fonction, ou `THROW` de son code), `fn::mail_jmap_messages($account, $emails)` (fiches des messages visibles du compte), `fn::mail_upload_room`.

Core réutilisé : `fn::validation_fields_execute`, `fn::validation_record`, `_integer`, `_boolean`, `_enum`, `_required_string`, `_mime_type`, `_array_length`, `_array_of_strings`, `_array_unique`, `_language_code`. Les règles d'un dossier et d'un message restent dans leurs fonctions. Aucun besoin de Core ni de cryptographie.

## E3. Rust

| Module | Rôle |
| :--- | :--- |
| `lyxal_mail::jmap::service` | contexte d'un appel (`Call`) : mémoire, identifiants créés (`#id`), réponse implicite, « une écriture a pu avoir lieu » |
| `lyxal_mail::jmap::set` | état d'un `/set` (`ifInState`, `oldState`, `newState`), échéance, traduction des refus en `SetError` : la seule table |
| `lyxal_mail::jmap::mailbox_set` | `Mailbox/set` |
| `lyxal_mail::jmap::email_set` | `Email/set` |
| `lyxal_mail::jmap::compose` | message écrit ou lu puis rangé : création, `Email/import`, `Email/copy` |
| `lyxal_mail::jmap::upload` | téléversement, `Blob/copy`, lecture d'un téléversement |
| `lyxal_mail::ingest` | `MailIngest::store_content`, `index`, `store_upload` : contenu, fichier chiffré et index, communs à `APPEND` et à JMAP |
| hôte | route de téléversement en flux, limiteur `maxConcurrentUpload`, réponses d'erreur |

Types SurrealQL : `EmailCreateParams` / `EmailCreatedRow`, `EmailUpdateParams` / `EmailUpdated`, `EmailDestroyParams` / `EmailDestroyed`, `JmapMailboxCreateParams`, `JmapMailboxUpdateParams`, `JmapMailboxDestroyParams` et leurs résultats, `UploadBeginParams` / `UploadReservation`, `UploadCommitParams` / `UploadStored`, `UploadReleaseParams`, `UploadOpenParams` / `UploadRows`.

**Ordre d'un `/set`** : créations, modifications, suppressions. Dossiers : un objet qui dépend d'un autre du même appel (parent créé, enfant à supprimer d'abord, nom pris) est repris quand l'autre a changé.

**Isolement** : `AccountGrant` seul. Un contenu n'est lu que s'il est un téléversement du compte ou celui d'un de ses messages. `Email/copy` et `Blob/copy` contrôlent aussi le compte d'origine, au nom de la personne ; compte d'autrui ou inconnu : `fromAccountNotFound`.

## E4. Bornes et erreurs

| Borne | Valeur | Au-delà |
| :--- | :--- | :--- |
| Fichier téléversé | `maxSizeUpload` 50 Mo, contrôlé sur `Content-Length` puis pendant la lecture | `413`, `maxSizeUpload` |
| Téléversements en cours | `maxConcurrentUpload` 4 par compte, à part des requêtes | `429`, `maxConcurrentUpload` |
| Réception | 30 s sans octet, 10 min en tout | `408` |
| Volume en attente | 1 Gio et 1 000 fichiers par compte, 24 h, une heure de protection | `507` |
| Objets par `/set` | 500 (12b) | `requestTooLarge` |
| Durée | 20 s : plus aucun objet commencé, les restants sont refusés en `rateLimit` ; 30 s : méthode arrêtée | `serverPartialFail` |
| Message écrit | `max_message_bytes` ; mémoire réservée d'abord, au plus quatre fois cette taille par appel, dans la classe des dépôts | `tooLarge`, `serverUnavailable` |
| Dossier supprimé avec ses messages | vidé par 100 jusqu'à l'échéance | `rateLimit`, à rappeler |

Codes nouveaux, thème `error/jmap/` : `MAIL_STATE_MISMATCH` → `stateMismatch` ; thème `error/contenus/` : `MAIL_UPLOAD_NOT_FOUND` → `blobNotFound`, `MAIL_UPLOAD_STATE_INVALID` → `serverFail`, `MAIL_UPLOAD_QUOTA_EXCEEDED` → `507` ou `overQuota`.

Une écriture dont l'issue est inconnue, ou une panne après une écriture, répond `serverPartialFail` : le client relit. Jamais un succès partiel annoncé comme entier.

## E5. Possibilités SurrealDB évaluées

| Possibilité | Choix |
| :--- | :--- |
| Transaction d'une fonction et `THROW` | **utilisés** : état comparé, déplacement et mots-clés ensemble, ou rien |
| Index unique `(account, email_id)` | **utilisé**, un identifiant à la fois (`IN` parcourt la collection) |
| `REFERENCE ON DELETE CASCADE` | **utilisé** : `account` et `tenant` de `mail_upload` ; le fichier reste retiré par `fn::storage_object_delete`, jamais par cascade |
| Permissions de table | **utilisées** : `mail_upload` fermée à toute session d'utilisateur |
| Index `expires_at` | **utilisé** : purge sans parcourir la table |
| Compteurs tenus par événement pour le volume en attente | non retenus : 1 000 fiches au plus par compte, sommées par l'index `account` |
| Séquences | non retenues : les numéros de modification viennent du compteur du compte, dans la transaction |
| Vues, `COMPUTED`, `CHANGEFEED`, relations, plein texte, `HNSW`, `FLEXIBLE`, `DEFINE ACCESS` | sans objet |
| `LIVE SELECT` | au 12h |

## E6. Décisions hors plan (validées par le CTO le 2026-12-30, délégation)

| N° | Décision |
| :--- | :--- |
| **E-1** | `ifInState` est comparé dans la transaction de la **première** écriture. Les objets suivants du même appel ont chacun la leur : un autre logiciel peut passer entre deux, comme s'il avait écrit juste après l'appel |
| **E-2** | Si une écriture étrangère passe entre deux objets, `oldState` est `null` : le client ne peut pas sauter à `newState` sans relire les changements |
| **E-3** | Création rejouée après une coupure : `ifInState` la refuse (`stateMismatch`). Sans lui, un doublon est possible, comme avec `APPEND`. Seul un conflit de transaction, donc annulé, est rejoué par le serveur ; jamais une issue inconnue |
| **E-4** | Objets non commencés à l'échéance : `rateLimit` (« peut réussir plus tard », RFC 8620 §5.3) plutôt qu'un échec de tout l'appel |
| **E-5** | Modifications identiques réunies par 50 (« tout marquer comme lu ») ; si le groupe est refusé, chacune est refaite seule et reçoit sa propre réponse |
| **E-6** | Une personne n'a qu'un compte de courrier par organisation, et sa session n'agit que dans une organisation : `Email/copy` et `Blob/copy` entre deux comptes sont écrits et essayés, mais ne serviront vraiment qu'aux comptes partagés |
| **E-7** | Un dossier à rôle garde son nom et son parent, et ne se supprime pas ; son rôle, son rang et son abonnement se changent, sauf le rôle de la boîte de réception |
| **E-8** | Le type annoncé d'un téléversement est gardé et rendu, jamais donné au stockage : la liste des types refusés de `lyxal_storage` vise les documents, pas le courrier |
| **E-9** | Un message écrit sans `Message-ID` ou sans `Date` les reçoit ; la partie droite du `Message-ID` est le domaine de l'adresse du compte |
| **E-10** | `$deleted` est refusé en écriture (`invalidProperties`) : un message `\Deleted` n'existe pas pour JMAP (12a) ; le poser serait une suppression déguisée |
| **E-11** | Plusieurs dossiers dans `mailboxIds` : `tooManyMailboxes` (RFC 8621 §4.6), jamais un choix silencieux |
| **E-12** | Un dossier plein est vidé par lots de 100 : sur RocksDB, une suppression coûte plus de 20 ms dès que la base a beaucoup de tables (voir E7) |

## E7. Essais et mesures

`tests/jmap_ecriture.test.surql` et `tests/televersements.test.surql` (chaque fonction, bornes, isolement, annulation) ; modèle aléatoire étendu aux écritures JMAP (`tests/it/jmap_sync.rs`), `oldState` et `newState` compris ; `apps/lyxal-groupware/tests/it/jmap_write.rs` en HTTPS réel, sous autre personne, administrateur et autre organisation, coupure pendant un téléversement comprise. Mesures : brouillon créé, 100 messages rangés, message importé, 25 Mio téléversés, messages supprimés.

**Résultat** (30 décembre 2026, tableau dans le `README.md`) : créer, importer et téléverser sont rapides ; ranger ou supprimer 100 messages prend de 9 à 18 s dans la base complète de l'hôte. La cause n'est pas l'écriture JMAP : le coût de chaque `DELETE` dépend du nombre de tables et du moteur de disque, en IMAP aussi. Base de 166 tables : 20 à 28 ms sur RocksDB, en 3.3.4 comme en 3.3.5 ; environ 3 ms sur SurrealKV et en mémoire (`ROADMAP.md`, « Suppressions lentes de SurrealDB »).

---

# Lot court — un seul retrait par message déplacé ou effacé (validé par le CTO le 2026-12-30, délégation)

> **Validé par le CTO le 2026-12-30 (délégation).** Trois conditions à prouver : isolement des lectures, pire cas de `fn::mail_query_ranks`, réservation et purges sans ralentissement. Résultats et écarts au plan proposé en M11.

## M1. Constat

Déplacer un message retire trois fiches : le message, sa fiche dans la vue par date du dossier, sa fiche dans la vue par date du compte. Chaque `DELETE` relit le catalogue de la base entière. Essais sur le binaire 3.3.4 : même coût en boucle, par liste, par plage ou un par un, avec ou sans cache agrandi (`SURREAL_TRANSACTION_CACHE_SIZE`) ; un `UPDATE` ou un `CREATE` ne le paie pas. **Il n'y a qu'un remède : retirer moins de fiches.**

Mesure avant (`bench_mail_module.py --moves`, base complète de l'hôte `lyxal-groupware`, 145 tables, 2 000 messages, médiane de 3, machine chargée) :

| 100 messages | RocksDB 3.3.4 | SurrealKV 3.3.4 |
| :--- | ---: | ---: |
| Déplacer | 8,1 s | 2,3 s |
| Effacer (JMAP, sans `\Deleted`) | 9,7 s | 1,4 s |
| Poser `\Deleted` (IMAP) | 1,1 s | 0,8 s |
| Effacer les `\Deleted` (`EXPUNGE`) | 6,7 s | 1,3 s |
| Un `DELETE` nu | 32 ms | 4 ms |

Le module et ses dépendances comptent déjà 122 tables : même coût. Les bancs ne le montraient pas parce qu'ils tournent en mémoire.

## M2. Proposition

**La table `mail_message_date` disparaît.** Le message porte lui-même ses deux clés de vue, chacune sous un index d'un seul champ :

| Champ de `mail_message` | Valeur | Index |
| :--- | :--- | :--- |
| `mailbox_order` (texte) | `<dossier>_<5·10^17 − date en µs>_<2·10^10 − UID>` : croissante du plus récent au plus ancien | simple |
| `account_order` (texte, absent si `\Deleted`) | `<compte>_<5·10^17 − date en µs>_<email_id>` : même ordre | simple |

Les deux sont calculés par `VALUE` : aucun appelant ne les écrit, et ils ne peuvent pas différer du message. Une entrée d'index se retire sans relire le catalogue.

* **Déplacement** : 1 fiche retirée au lieu de 3, 1 créée au lieu de 3.
* **`\Deleted` posé ou retiré** : aucune fiche retirée ni créée.
* **Effacement** : 1 fiche retirée au lieu de 3 (de 2 si le message était `\Deleted`).
* **Lectures** : `FROM mail_message WITH INDEX mail_message_mailbox_order WHERE mailbox_order > $a AND mailbox_order < $b … LIMIT n`, sans `ORDER BY`. Écrite ainsi, et ainsi seulement, la lecture suit l'index dans son ordre et `LIMIT` l'arrête (vérifié en mémoire, sur RocksDB et sur SurrealKV). Les fenêtres dimensionnées sur la densité et les dates extrêmes des dossiers (`received_min`, `received_max`) disparaissent donc.
* `email_id` n'a plus de valeur par défaut : la clé du compte en dépend, il est donné à la création.

## M3. Mesure du prototype

Même base, 20 000 messages répartis sur près de quatre ans, médiane de 3 (écritures) ou de 7 à 9 (lectures). Écritures :

| 100 messages | RocksDB avant | après | SurrealKV avant | après |
| :--- | ---: | ---: | ---: | ---: |
| Déplacer | 9,4 s | **3,0 s** | 2,6 s | **1,9 s** |
| Effacer | 7,7 s | **3,0 s** | 1,6 s | **0,9 s** |
| Poser `\Deleted` | 3,5 s | **0,6 s** | 1,0 s | **0,5 s** |
| Effacer les `\Deleted` | 4,9 s | **3,2 s** | 1,4 s | **0,8 s** |
| Inscrire (messages par seconde) | 107 | 120 | 132 | 138 |

Lectures (RocksDB, membre ; session système entre parenthèses) :

| Lecture | Avant | Après |
| :--- | ---: | ---: |
| 50 messages d'un dossier, au début | 21 ms (59) | 10 ms (35) |
| 50 messages d'un dossier, au milieu | 20 ms (64) | 10 ms (38) |
| 50 messages du compte, au début | 412 ms (95) | 11 ms (38) |
| 5 000 messages d'un dossier | 739 ms (243) | 248 ms (133) |
| 5 000 messages du compte | 720 ms (144) | 256 ms (147) |
| Compter 20 000 messages (rang de `queryChanges`) | 350 ms (79) | 828 ms (244) |

Seul le comptage est plus lent. `fn::mail_query_ranks` ne compte que les messages plus récents que chaque ajout ; pour un message qui vient d'arriver, c'est presque rien. Pire cas mesuré et borné en M11.

## M4. Rien n'est perdu

| Garantie | Effet |
| :--- | :--- |
| UID, identifiant du message (P1) | inchangés : nouvelle fiche dans le dossier cible, nouvel UID |
| MODSEQ, QRESYNC | inchangés : une pierre tombale par départ, même numéro que la nouvelle fiche |
| États et changements JMAP | inchangés : `visible_modseq`, `email_id` et tombales comme aujourd'hui |
| Compteurs, fils, quota | inchangés : mêmes écritures dans la même transaction |
| Événements, anti-spam | inchangés : `mail.message.received` à la remise seulement, `fn::mail_spam_gesture` au déplacement |
| Droits | même règle de lecture : elle est déjà écrite à l'identique sur les deux tables |

## M5. Le reste, étudié et non retenu

| Piste | Raison |
| :--- | :--- |
| Mettre à jour sur place la fiche de la vue du compte (ta proposition) | possible, mais laisse la fiche de la vue du dossier, dont la clé change : 2 retraits au lieu de 1, et une table de plus à tenir |
| Vider les fiches des vues et les retirer plus tard | trous à écarter dans chaque page et chaque comptage ; le travail est seulement repoussé |
| Garder la fiche du message au lieu de la retirer (0 retrait) | son identifiant contient dossier et UID ; une fiche « partie » serait à écarter de toutes les lectures, et un seul oubli ferait réapparaître un message effacé |
| Fiche du message transformée en pierre tombale | même risque ; la tombale est lue par d'autres index et gardée 30 jours |
| Pierre tombale en moins | c'est une création (moins de 1 ms) ; la retirer casserait QRESYNC et `Email/changes` |

**Limite qui reste** : environ 30 ms par message sur RocksDB, dont 20 à 30 pour le dernier `DELETE`. Ranger 100 messages prend 3 s, pas moins, tant que le moteur est RocksDB.

## M6. Purges de fond

La maintenance retirait 200 pierres tombales par transaction (`MAINTENANCE_BATCH` de l'hôte), 2,5 à 6 s sur RocksDB ; elle en retire 100 (`MAIL_MAINTENANCE_BATCH`), 50 lots au plus par passage. Même lot pour `fn::mail_queue_purge` et `fn::mail_account_purge_step`. La réservation de la file d'envoi ne retire plus aucune seconde vide : la maintenance le fait déjà.

## M7. Fonctions et fichiers

* Retirés : `09_mail_message_date.surql`, sa ligne du manifeste, `received_min` et `received_max` de `mail_mailbox`, `fn::mail_account_date_key`, `fn::mail_account_date_page`, les écritures de la vue dans `fn::mail_message_apply`.
* Modifiées : `fn::mail_message_apply`, `fn::mail_message_date_page`, `fn::mail_message_date_key_text`, `fn::mail_query_page`, `_rows`, `_ranks`, `fn::mail_tombstone_purge`, `fn::mail_account_purge_step`, `fn::mail_queue_claim`, `fn::mail_queue_due_read`. Interne nouvelle : `fn::mail_account_date_key_text`. **Aucune fonction publique nouvelle ; un seul contrat resserré, `fn::mail_email_query_changes` (borne, M11) ; aucun code d'erreur, aucun code Rust d'exécution** hormis la taille des lots de maintenance.
* Core : aucune primitive nouvelle. Cryptographie : rien.
* Banc : `bench_mail_module.py --moves` installe tous les modules lus dans `apps/lyxal-groupware/build.rs` et accepte `--engine surrealkv` (déjà ajouté, c'est l'outil de mesure).

## M8. Possibilités SurrealDB évaluées

| Possibilité | Choix |
| :--- | :--- |
| **Champ `VALUE` et index d'un seul champ** | **utilisés** : bornes haute et basse suivies par l'index, dans l'ordre de lecture |
| **Index composé (dossier, date)** | **non retenu**, mesuré : une seule des deux bornes est suivie, une page ancienne relit tout ce qui est plus récent |
| **Champ `COMPUTED`** | **non retenu** : non rangé, donc pas d'index |
| **Table de vue (`AS SELECT`)** | **non retenue** : une fiche de plus à retirer par message, ce que le lot supprime |
| **Index `COUNT`** | **non retenu** : compte une condition fixe, pas une plage |
| **Tables de relation** | **non retenues** : une arête retirée est aussi une fiche retirée |
| **`REFERENCE`** | inchangé : c'est sa vérification qui coûte ; retirer toutes les références de la base ne supprime pas le parcours (base d'essai sans aucune référence : même coût) |
| **`CHANGEFEED`** à la place des tombales | **non retenu** : fiches entières, sans filtre par compte ni par droit |
| **`LIVE`, séquences, plein texte, `HNSW`, `FLEXIBLE`** | sans objet |
| **Événements, transactions** | inchangés |

## M9. Essais

Les essais des vues par date, de la recherche JMAP et de la synchronisation gardent leurs résultats attendus ; ceux qui lisent `mail_message_date` lisent les deux champs. Ajouts : clé du compte absente sous `\Deleted` et rendue à son retrait ; pages et curseurs avec dates égales, dates très groupées et longs vides ; isolement entre comptes ; modèle aléatoire `jmap_sync.rs`. Mesures refaites sur les deux moteurs, avec le pire cas de `fn::mail_query_ranks`.

## M10. Moteur du serveur de production

**Pour SurrealKV** (mesures de ce lot, base complète de l'hôte) : retirer une fiche coûte 4 à 10 ms contre 20 à 33 ms ; déplacer et effacer vont de 3,5 à 7 fois plus vite aujourd'hui, de 1,6 à 4 fois après ce lot ; les lectures par fenêtre sont équivalentes.

**Contre SurrealKV** (`RECHERCHE_SOURCES.md`, 1 000 000 de messages) : une lecture en ordre décroissant ralentit tant que les écritures récentes ne sont pas rangées dans ses fichiers : première page en 143 ms contre 1,6 ms sur RocksDB, retour à 1,3 ms après un redémarrage. Depuis ce lot, les pages par date se lisent en ordre croissant de clé : ce reproche ne les touche plus. Les autres lectures décroissantes restent à recenser.

**Avis** : ne pas choisir sur ce lot seul. Ce lot utile aux deux moteurs d'abord ; puis un essai sur la machine de production ou équivalente, avec les deux moteurs : première page pendant une remise continue, plusieurs écrivains, coupure brutale et reprise, sauvegarde, place sur disque après plusieurs jours.

## M11. Résultats

Machine chargée (4 cœurs partagés) ; environ 25 ms d'aller-retour et d'authentification compris dans chaque lecture.

**Écritures**, base de l'hôte, 100 messages, 2 000 en boîte, médiane de 5 :

| | RocksDB avant | après | SurrealKV avant | après |
| :--- | ---: | ---: | ---: | ---: |
| Déplacer | 5,5 s | **3,4 s** | 2,2 s | **1,5 s** |
| Effacer | 4,6 s | **2,2 s** | 1,3 s | **0,8 s** |
| Poser `\Deleted` | 1,6 s | **0,6 s** | 0,8 s | **0,5 s** |
| Effacer les `\Deleted` | 2,8 s | **2,1 s** | 1,2 s | **0,7 s** |

**Lectures** par la session système, RocksDB, 20 000 puis 100 000 messages : page de 50 en 52 à 59 ms puis 39 à 46 ms, au début comme au milieu ; page de 5 000 en 117 à 139 ms puis 145 à 156 ms. Le coût ne dépend plus de la taille de la boîte.

**Condition 1, isolement.** Chaque fiche lue est aussi filtrée par `account` (et `mailbox`), en plus des bornes. Essais (`plages.test.surql`) : comptes et dossiers aux clés voisines (`z`, `z0`, `z_1`, `zz`, `z_4999…`), bornes 1970 et 9999, dossier ou curseur d'autrui, clés non modifiables par le titulaire ; 300 messages aux dates mêlées, pages égales au tri complet.

**Condition 2, `queryChanges`.** Au plus 20 000 messages lus ; au-delà, `cannotCalculateChanges`. Session système :

| Rangs demandés | RocksDB, 100 000 messages | SurrealKV, 20 000 messages |
| :--- | ---: | ---: |
| 1 message ancien (rang 19 989), compte / dossier | 518 / 528 ms | 482 / 580 ms |
| 1 000 messages au hasard parmi les 19 990 premiers, compte / dossier | 1,7 / **2,3 s** | 1,6 / 1,3 s |
| le plus ancien de 100 000 : `cannotCalculateChanges`, compte / dossier | 457 / 427 ms | sans objet |

Le pire cas vient des 1 000 lectures, une par message apparu, non des 20 000 messages comptés.

**Condition 3, file d'envoi.** 20 destinataires réservés, derrière 0, 100, 900 et 3 000 secondes vides : 44, 44, 45 et 48 ms sur RocksDB, 41, 42, 46 et 46 ms sur SurrealKV. **Défaut plus ancien trouvé et corrigé** : derrière 3 000 secondes vides (possible après une panne), l'ancienne réservation ne rendait aucun destinataire, même en en retirant 10 par appel. La lecture part maintenant de la première seconde non vide, trouvée par l'index `mail_queue_recipient_due`.

**Purge des pierres tombales**, lot de 100 : 1,0 s sur RocksDB (99 par seconde), 0,3 s sur SurrealKV (327 par seconde). Un passage toutes les 10 minutes en retire 5 000 au plus, soit 720 000 par jour pour l'installation : 51 s de travail par passage sur RocksDB. Une installation qui efface ou déplace plus de messages que cela, jour après jour, prendrait du retard.

**Drapeau seul.** Octets écrits au journal de RocksDB pour `\Seen` : 231 avec les deux index comme sans ; aucune entrée réécrite. `\Deleted` : 307 au lieu de 178, l'entrée du compte étant retirée. **Deux drapeaux simultanés** (SurrealKV, 60 paires) : dans un même dossier, 60 conflits avant et 60 après ; dans deux dossiers, 23 avant et 31 après. C'est le conflit déjà existant sur la fiche du compte, rejoué par Rust.

## M12. Deux défauts du 12e corrigés avec le lot

* **Message qui tient, refusé `tooLarge`.** La mémoire demandée suivait une estimation (6,5 fois le texte), la réserve la limite d'organisation (4 fois) : à 64 Kio, un texte de 50 Kio à lignes courtes était refusé ; à 1 Kio, tout l'était. `Draft::build` écrit maintenant dans un tampon pris en une fois et arrêté à `max_bytes` ; il est réservé la plus petite de l'estimation et de la limite, deux fois (message, puis structure relue), 128 Kio de tampon et 2 Kio par partie. Pic mesuré (allocateur compteur) toujours sous la réserve, sauf 300 parties d'un octet à 64 Kio (355 Kio pour 262) : c'est ce cas qui a fait ajouter les 2 Kio par partie. Essai : 1 Kio, 64 Kio (texte, pièce jointe) et 50 Mio (texte de 6 Mo).
* **Bornes de téléversement dépassées par deux réservations simultanées.** `fn::mail_upload_begin` écrit d'abord la fiche `mail_upload_account` du compte (`schema/37_mail_upload_account.surql`, `last_upload`) : l'une des deux est en conflit, rejouée par `CONFLICT_REPLAY`, et voit la place prise. Fiche distincte de `mail_account` : aucun conflit avec une remise ; retirée avec le compte (`REFERENCE ON DELETE CASCADE`). Essai : deux réservations à 999 fichiers, puis pour les derniers octets, une seule passe ; quatre à la fois avec de la place, toutes passent.

SurrealDB : `REFERENCE` et conflit de transaction utilisés ; compteurs de place dans cette fiche non retenus (ils pourraient s'écarter des fichiers réels, et la lecture d'au plus 1 000 fiches suffit).

# Sous-lot 12f — identités et envoi JMAP

> **Validé par le CTO le 2026-12-30 (délégation)**, décisions F-1 à F-9 comprises. Écarts au plan général (§8, §10, §11) en F7.

## F1. Objet

`Identity/get`, `/changes`, `/set` ; `EmailSubmission/get`, `/changes`, `/query`, `/set` (`/queryChanges` répond `cannotCalculateChanges`) ; envoi différé et annulation ; `Email/set` implicite après un envoi. La capacité `urn:ietf:params:jmap:submission` est annoncée à qui a la permission `mail.send`, avec `maxDelayedSend` et `submissionExtensions` (`FUTURERELEASE`, `SIZE`, `DSN`, `REQUIRETLS`).

Hors du sous-lot : réponse d'absence (12g), temps réel (12h), différé aux ports 587 et 465, lien vers les avis reçus (`dsnBlobIds` et `mdnBlobIds` restent vides, F7).

## F2. Un envoi, pas à pas

1. **Lire** l'Email et l'identité, tous deux du compte contrôlé (`AccountGrant`) ; absent ou d'autrui : même refus, `invalidProperties`.
2. **Enveloppe** : celle du client, sinon tirée du message (`Envelope::from_email`, 12b). Adresse de retour tirée du message mais autre que celle de l'identité : remplacée par celle de l'identité (RFC 8621 §7). Adresse donnée par le client : permise par `fn::mail_sender_allowed`, sinon `forbiddenMailFrom`.
3. **Contrôler le message** par le tronc commun avec les ports 587 et 465 : un seul `From`, adresses permises, antivirus, `Bcc` retiré, `Date` et `Message-ID` ajoutés s'ils manquent. En plus (RFC 8621 §9.6) : `From` doit contenir l'adresse de l'identité, sinon `forbiddenFrom`.
4. **Déposer** par `MailIngest::queue_submission`, au nom de la personne : droits, limites et compteurs d'envoi restent ceux d'un dépôt SMTP. Le message en file est une copie : effacer l'Email ensuite ne change rien (§7).
5. **Répondre**, puis faire en une fois l'`Email/set` implicite. S'il échoue, l'envoi reste acquis et sa réponse montre l'échec.

`TLS-Required: No` est lu dans le message comme au port 587. Paramètres admis — retour : `HOLDFOR`, `HOLDUNTIL`, `RET`, `ENVID`, `SMTPUTF8`, `BODY`, `SIZE`, `REQUIRETLS` ; destinataire : `NOTIFY`, `ORCPT`. Tout autre : `invalidProperties` (`envelope`), jamais ignoré.

**Issue inconnue.** Si la connexion à la base tombe pendant la mise en file, l'envoi, dont l'identifiant est déjà connu, est relu : en file, il est annoncé ; `pending`, il est abandonné ; illisible, la réponse est `serverPartialFail`. Jamais un second envoi fait par le serveur.

## F3. Différé, annulation, départ

* **Différé** : 30 jours au plus (J12), par `HOLDFOR` ou `HOLDUNTIL`, un seul des deux. `sendAt` est la date demandée ; sans demande, c'est la date de création, même si un délai d'annulation s'applique (§7). Expiration et avis de retard se comptent depuis `sendAt`, et non depuis la mise en file. Un avis de non-remise porte `Arrival-Date` et `Future-Release-Request` (RFC 4865 §5.1.2).
* **Quota du différé** (RFC 4865 §6) : 100 envois en attente par compte ; au-delà, `overQuota`.
* **Délai d'annulation** : réglage d'organisation `send_undo_seconds`, 0 par défaut, 120 au plus, pour les envois JMAP seulement. Il retarde le premier essai.
* **`undoStatus` et annulation** : une seule condition, `fn::mail_submission_undo` — envoi en file et pas encore préparé (`prepared_at` absent). Elle vaut `pending` jusqu'à la préparation, qui précède toute connexion et ne revient jamais en arrière, puis `final` ; `canceled` si l'envoi a été annulé.
* **Annulation tout ou rien** : tous les destinataires passent à `canceled`, même réservés par le worker ; il l'apprend à la préparation (`MAIL_SUBMISSION_STATE_INVALID`) et n'envoie rien. Sinon rien n'est écrit : `MAIL_SUBMISSION_NOT_CANCELABLE`, `cannotUnsend`. Annulation et préparation écrivent la même fiche d'envoi : une seule des deux passe.
* **Au départ d'un différé**, `fn::mail_queue_prepare` contrôle de nouveau compte actif, organisation active, identité non détruite et droit d'expéditeur. Droit perdu, compte suspendu compris : échec définitif `5.7.1` pour tous, avec l'avis habituel à la personne. La signature DKIM est faite à ce moment, donc avec la clé du jour.

## F4. SurrealQL

### Tables

| Table | Contenu |
| :--- | :--- |
| `35_mail_identity` (nouvelle) | clé `i<UUID v7 en hexadécimal>` : c'est l'identifiant JMAP ; `tenant`, `account` (cascade), `owner`, `address` (fixe), `name`, `reply_to`, `bcc`, `text_signature`, `html_signature`, `automatic`, `modseq`, `create_modseq`, `destroyed_at` ; index `(account, modseq)`. Lue par le titulaire, écrite par la session système seule |
| `38_mail_submission_state` (nouvelle) | une fiche par compte, clé = celle du compte : compteurs `identity` et `submission`, planchers des changements perdus ; `tenant` et `owner` recopiés du compte : le titulaire la lit |
| `mail_submission` | en plus : `email_id`, `thread`, `sender_identity`, `send_at`, `hold` (demande d'origine, pour l'avis ; absente si la date est déjà passée), `parameters` (paramètres de `MAIL FROM`), `prepared_at`, `canceled_at`, `modseq`, `create_modseq`, `destroyed_at` ; tous absents hors JMAP. Index `(account, modseq)`, `(account, send_at)` |
| `mail_settings` | en plus : `send_undo_seconds` |

**Pourquoi un compteur à part.** L'issue de chaque destinataire change `deliveryStatus`. Avec le numéro du compte (`mail_account.modseq`), chaque résultat du worker entrerait en conflit avec les remises et les drapeaux de la boîte, et réveillerait les clients IMAP pour rien. Seuls les envois JMAP touchent ce compteur ; ceux des ports 587 et 465 ne paient rien.

**Pourquoi pas de pierre tombale.** Un `DELETE` coûte de 4 à 30 ms (lot court). Un envoi ou une identité détruits sont marqués (`destroyed_at`, nouveau numéro), donc rendus dans `destroyed`, puis retirés une seule fois, 30 jours après, avec le plancher avancé. L'historique visible reste de 14 jours après la fin de l'envoi (§8.5).

**Identités automatiques.** Une identité (`automatic`, `mayDelete: false`) est créée par la garde de `mail_address` pour l'adresse du compte et pour chaque alias qui le nomme dans `senders`, et marquée détruite quand ce droit disparaît, avec celles que la personne a créées pour cette adresse. `Identity/get` n'écrit donc jamais. La personne peut en créer d'autres, 50 au plus par compte, y compris plusieurs pour une même adresse (RFC 8621 §6). `*@domaine` est refusé.

### Fonctions

Session système après `AccountGrant` pour toutes les nouvelles ; chacune filtre par `account`.

| Fonction | Contrat |
| :--- | :--- |
| `fn::mail_identity_list` (nouvelle) | `{ account, identities (500 au plus ; absent : toutes) }` → `{ identities, missing, state }` |
| `fn::mail_identity_changes` (nouvelle) | `{ account, since, limit }` → `{ created, updated, destroyed, state, more }` |
| `fn::mail_identity_create`, `_update`, `_delete` (nouvelles) | `{ account, if_state, … }` → `{ identity, old_state, new_state }` ; adresse contrôlée par `fn::mail_sender_allowed` |
| `fn::mail_jmap_submission_list` (nouvelle) | `{ account, submissions (500 au plus ; absent : toutes, jusqu'à limit) }` → `{ submissions: [{ …, undo, recipient_count }], missing, state }` ; sans destinataires, pour que la mémoire soit réservée avant de les lire |
| `fn::mail_jmap_submission_recipients` (nouvelle) | `{ account, submissions }`, 5 000 destinataires au plus par appel → `{ submissions: [{ id, recipients }] }` |
| `fn::mail_jmap_submission_changes` (nouvelle) | comme les identités |
| `fn::mail_jmap_submission_query` (nouvelle) | `{ account }` → `{ submissions: [{ id, email_id, thread, sender_identity, send_at, undo }], state }` : critères et clés de tri ; filtre (`AND`, `OR`, `NOT`) et tri faits en Rust comme pour `Mailbox/query` ; 10 000 envois au plus, au-delà `MAIL_SEARCH_LIMIT` |
| `fn::mail_jmap_submission_delete` (nouvelle) | `{ account, if_state, submission }` : l'historique disparaît, l'envoi continue (§7) |
| `fn::mail_submission_begin` | accepte `jmap: { email_id, sender_identity, parameters, hold: { request, seconds ou until } }`, pour l'origine `submission` ; vérifie que message et identité sont du compte de la session |
| `fn::mail_submission_commit` | accepte `if_state` ; premier essai à `send_at`, ou après le délai d'annulation ; rend `old_state`, `new_state` |
| `fn::mail_submission_cancel` | `{ submission, account, if_state }` → `{ canceled, old_state, new_state }`, tout ou rien (rupture : jamais une annulation partielle) ; déjà annulé : `canceled: 0`. Contrat public des modules : aucun autre module du dépôt ne l'appelle |
| `fn::mail_queue_prepare`, `fn::mail_queue_fail_item`, `fn::mail_queue_purge` | droit recontrôlé au départ d'un différé (`stopped` : échec déjà écrit, avis dû) ; retard compté depuis `send_at` ; envois JMAP marqués puis retirés |
| `fn::mail_delivery_begin`, `_commit` | `notice: true` (avis du serveur) : admis aussi dans un compte suspendu, sinon l'avis d'un différé refusé serait perdu |
| `fn::mail_jmap_states`, `fn::mail_settings_set` | `identity` et `submission` ; `send_undo_seconds` |
| `fn::mail_account_scope`, `fn::mail_submission_get` | `may_send` (permission `mail.send`, relue à chaque requête) ; `hold` (demande d'origine) |

Internes : `fn::mail_submission_state_key`, `_state_next`, `fn::mail_jmap_type_state`, `fn::mail_sending_changes`, `fn::mail_identity_sync($previous, $next)` (garde des adresses), `_write`, `_find`, `_view`, `_address_check`, `_fields`, `fn::mail_submission_undo($row)`, `fn::mail_submission_jmap`, `fn::mail_submission_departure($row)`, `fn::mail_jmap_submission_find`.

**`lyxal_core`** : `fn::validation_fields_execute`, `_record`, `_email`, `_integer`, `_boolean`, `_enum`, `_max_length`, `_array_length`, `_array_unique`, `_datetime`, `_language_code`, `fn::sanitize_trim`, `fn::sanitize_lowercase`. Aucun manque connu. **Cryptographie** : aucun besoin.

**Erreurs** (`error/envoi/`, `error/jmap/`) : `MAIL_IDENTITY_NOT_FOUND`, `MAIL_IDENTITY_LIMIT_REACHED`, `MAIL_IDENTITY_PROTECTED` (identité automatique), `MAIL_SEND_AT_INVALID`, `MAIL_SEND_DELAYED_LIMIT_EXCEEDED`, `MAIL_SUBMISSION_NOT_CANCELABLE`. Réutilisées : `MAIL_SENDER_FORBIDDEN`, `MAIL_SEND_LIMIT_EXCEEDED`, `MAIL_SUBMISSION_TOO_MANY_RECIPIENTS`, `MAIL_MESSAGE_TOO_LARGE`, `MAIL_STATE_MISMATCH`, `MAIL_CHANGES_TOO_OLD`.

## F5. Rust

| Module | Rôle |
| :--- | :--- |
| `lyxal_mail::submission::submit` (nouveau) | tronc commun extrait de `smtp/session/submission.rs` : `Checked::read(message)` contrôle l'en-tête (ou `MessageRefusal`), `Checked::prepare(Outgoing)` rend la demande et la copie à mettre en file ; `MailIngest::enqueue` la dépose et dit, en cas d'échec, si elle a pu partir. Aucun code SMTP ni JMAP dedans |
| `smtp::session::submission` | traduit `MessageRefusal` en réponses SMTP : mêmes codes et mêmes textes qu'aujourd'hui |
| `lyxal_mail::jmap::identity` | `Identity/*` |
| `lyxal_mail::jmap::submission` | `EmailSubmission/*`, enveloppe et paramètres, `deliveryStatus`, `Email/set` implicite par `jmap::email_set` |
| `jmap::set`, `jmap::error` | traduction des codes nouveaux |
| `outbound` | écritures de la file rejouées sur conflit (F6), une à une par compte |
| hôte | `MailParts` (antivirus et nom du serveur en plus) ; capacité et permission `mail.send` ; même antivirus, budget et mesures que les ports 587 et 465 |

Paramètres et résultats : `IdentityListParams` / `IdentityRows`, `IdentityCreateParams`, `IdentityUpdateParams`, `IdentityDeleteParams` / `IdentityWritten`, `JmapSubmissionListParams` / `JmapSubmissions`, `JmapSubmissionKeys`, `JmapSubmissionDeleteParams`, `JmapDeposit` (dans `SubmissionBeginParams`), changements dans `JmapChanges`.

`deliveryStatus` : en attente ou en cours → `queued` ; remis dans une boîte de l'installation → `yes` ; relayé → `unknown` ; refusé, expiré, rejeté après coup ou annulé → `no`. `smtpReply` vient du dernier résultat, sur une ligne, bornée à 1 000 octets ; sans essai, une réponse composée au format du §7.

**Bornes** : `maxRecipients` et `maxSize` de l'organisation rendus dans le refus ; mémoire réservée avant la lecture du message (taille connue de la base), puis deux fois cette taille pour la copie préparée ; durée et échéance du 12e ; 500 objets par `/set`. Signatures : 64 Kio chacune ; `replyTo` et `bcc` : 50 adresses.

**Journaux et mesures** : nombre d'envois, différés, annulations, refus par raison. Jamais d'adresse, de sujet ni de réponse SMTP.

## F6. Possibilités SurrealDB évaluées

| Possibilité | Choix |
| :--- | :--- |
| Transaction d'une fonction et `THROW` | **utilisés** : annulation tout ou rien ; état comparé et mise en file ensemble |
| Événements (`DEFINE EVENT`) | **utilisés** : identités automatiques tenues par la garde des adresses ; numéro de l'envoi avancé par l'événement des destinataires |
| Index composé `(account, modseq)` | **utilisé** : changements, une seule borne suivie, ce qui suffit ici |
| Index `(account, send_at)` | **utilisé** pour compter les différés en attente d'un compte (quota de 100) ; la requête, elle, lit tous les envois (14 jours, 10 000 au plus) et trie en Rust |
| Champ `COMPUTED` | **non retenu** pour `undoStatus` : il dépend des destinataires, donc d'une autre table, relue à chaque accès à la fiche |
| `REFERENCE ON DELETE CASCADE` | **utilisé** : `account` et `tenant` ; l'Email est gardé en texte, car l'envoi doit lui survivre |
| Tables de relation | **non retenues** : envoi, message et identité sont liés un à un ; une arête de plus serait un `DELETE` de plus |
| Séquences (`DEFINE SEQUENCE`) | **non retenues** : un numéro tiré par une transaction annulée ferait un trou, et une transaction lente publierait un numéro déjà dépassé ; un compteur par compte dans la transaction n'a pas ce défaut |
| `CHANGEFEED` | **non retenu** : fiches entières, sans filtre par compte ni par droit, durée fixe |
| `LIVE SELECT` | au 12h |
| Objets imbriqués, `FLEXIBLE` | **utilisés** : `reply_to`, `bcc`, et `parameters` (souple : la forme est celle du client), jamais cherchés |
| Plein texte, `HNSW`, vues `AS SELECT`, index `COUNT`, `DEFINE ACCESS` | sans objet |

Vérifié sur le binaire 3.3.4 : annulation et préparation lancées ensemble 40 fois, une seule des deux passe à chaque fois, et `undoStatus` dit la même chose que l'issue. 100 résultats d'un même compte écrits en un lot (le cas du worker) : 0,7 s, aucun conflit ; écrits par 100 appels simultanés, presque tous entrent en conflit.

**Résultats du worker.** Il écrit un résultat par message envoyé : plusieurs envois simultanés d'un compte avancent donc le même compteur. Un conflit perdait le résultat, et le message pouvait repartir après un arrêt du nœud. `outbound::WRITE_REPLAY` rejoue la transaction, annulée et sans effet, pendant une vingtaine de secondes ; `AccountTurns` fait passer une à une les écritures d'un même compte sur le nœud. Le rejeu reste utile entre nœuds et contre la personne qui écrit en même temps.

## F7. Décisions à prendre

| N° | Question | Recommandation |
| :--- | :--- | :--- |
| **F-1** | Identités automatiques écrites par la garde des adresses, au lieu du « premier usage » (§8.1) | **oui** : une lecture n'écrit jamais, et l'état change quand un alias est donné ou retiré |
| **F-2** | Index unique (compte, adresse) sur les identités | **non** : la RFC 8621 §6 permet plusieurs identités pour une adresse |
| **F-3** | Compteur d'état propre aux envois et identités | **oui**, voir F4 |
| **F-4** | Clé d'idempotence tirée du compte et de l'envoi (§8.2) | **abandonnée** : l'identifiant de l'envoi est connu avant la mise en file, il suffit de le relire. Un client qui rejoue lui-même son appel se protège par `ifInState` |
| **F-5** | Montrer dans `EmailSubmission` les envois des ports 587 et 465 | **non** : ils n'ont ni Email ni identité, deux propriétés obligatoires |
| **F-6** | Renvoyer un message reçu, tel quel, à une autre adresse (§9.6) | **non** : `From` serait celui d'un tiers. Refus `forbiddenFrom` ; les redirections Sieve et le transfert d'alias couvrent le besoin |
| **F-7** | `dsnBlobIds` | **vide** pour l'instant : l'avis est bien dans la boîte de la personne, mais rien ne le relie à l'envoi. Le lien demanderait un champ écrit à la remise ; à décider au 12j selon les clients |
| **F-8** | `send_undo_seconds`, 0 à 120 | **oui**, 0 par défaut |
| **F-9** | 100 envois différés par compte | **oui** |

## F8. Essais et mesures

* **SurrealQL** : `tests/jmap_envoi.test.surql`, `tests/identites.test.surql` — chaque fonction, bornes, refus ; compte d'autrui, autre organisation, administrateur ; alias donné puis retiré ; annulation avant, pendant et après une réservation ; différé dont le droit a été retiré.
* **Rust** : dépôt SMTP inchangé (essais existants des ports 587 et 465 sans modification) ; modèle aléatoire étendu aux envois et identités ; `apps/lyxal-groupware/tests/it/jmap_submission.rs` en HTTPS réel : brouillon envoyé et rangé dans « Envoyés » par `onSuccessUpdateEmail`, `Bcc` absent du message remis, différé, annulation, coupure pendant la mise en file, réception par une seconde boîte.
* **Mesures** : envoi d'un message de 10 Kio et de 25 Mio, annulation, `EmailSubmission/get` de 500 envois, 50 résultats simultanés pour un compte, sur RocksDB et SurrealKV.

Résultats (`jmap_submission_measures`, 30 décembre 2026, serveur SurrealDB 3.3.4 sur la même machine, essais compilés sans optimisation, machine partagée ; médianes) :

| Mesure | RocksDB | SurrealKV |
| :--- | ---: | ---: |
| Envoi d'un message de 10 Kio | 142 ms | 123 ms |
| Envoi d'un message de 25 Mio | 6,1 s | 5,5 s |
| Annulation | 34 ms | 28 ms |
| 50 envois simultanés d'un compte, jusqu'au dernier résultat écrit | 4,8 s | 3,9 s |
| — sans une écriture à la fois par compte | 13,0 à 15,6 s | 14,6 s |
| — 50 envois d'un module, sans numéro d'état | 4,6 s | 3,7 s |
| `EmailSubmission/get`, 500 envois | 277 ms | 296 ms |
| `EmailSubmission/query`, 500 envois | 28 ms | 36 ms |

## F9. Précisions du CTO à la validation

1. `undoStatus: "pending"` et la réussite de l'annulation reposent sur la même fonction (F3).
2. Au départ d'un différé : identité détruite, adresse retirée et compte suspendu sont refusés avec avis, sans attente sans fin.
3. Coupure entre la mise en file et `onSuccessUpdateEmail` : l'envoi est lisible par `EmailSubmission/get`, il est unique, et le brouillon est intact.
4. `Bcc` : absent du message remis, gardé dans la copie « Envoyés » de la personne.
5. Permission `mail.send` retirée en cours de session : `forbiddenToSend`.
6. Essais de veille IMAP : ordre et arrivée dans la suite, durées dans un banc à part.

---

# Sous-lot 12g — réponse d'absence et scripts Sieve par JMAP

> **État : validé et réalisé (délégation, 2026-12-31).** G-1 à G-8 selon les recommandations, précisions du §G10. Écarts validés : adresse de retour `rp=` en expéditeur d'enveloppe sur la route locale ; `${…}` interprété seulement avec `variables` ou `encoded-character` ; en-têtes ASCII ; adresse principale en premier ; ni cache ni `version` de l'absence.

## G1. Objet

`VacationResponse/get` et `/set` (RFC 8621 §8) ; `SieveScript/get`, `/set`, `/query` et `/validate` (RFC 9661). Les deux RFC ne définissent ni `/changes` ni `/queryChanges` pour ces types : ces noms répondent `unknownMethod`.

Une personne règle son absence sans toucher à ses filtres, et gère les mêmes scripts que ceux de ManageSieve.

## G2. L'absence et les filtres de la personne

L'absence a sa propre fiche (décision J11). **Aucune de ses écritures ne lit ni ne modifie `mail_sieve_script`**, et aucune écriture d'un script ne modifie l'absence. Activer l'une laisse l'autre comme elle est. L'absence n'apparaît donc pas dans `SieveScript` ; RFC 9661 §4 ne l'exige que si elle est rangée parmi les scripts.

À la réception, pour un compte :

1. le script actif de la personne s'exécute, comme aujourd'hui ;
2. l'absence s'exécute ensuite, dans une exécution à part, si elle est active et si le message est gardé ;
3. la réponse est mise en file, puis le message est inscrit.

L'absence ne range, n'efface et ne redirige rien. Son échec (texte illisible, borne) est compté, et le message est remis normalement. Seule une base injoignable refuse la remise pour un temps, comme pour les filtres.

**Quand l'absence se tait** :

| Cas | Raison |
| :--- | :--- |
| Le script actif a déjà traité une réponse `vacation` pour ce message, envoyée ou non (déjà répondu à cette personne) | jamais deux réponses : le script de la personne, plus précis, l'emporte |
| Le script refuse, écarte ou redirige sans garder de copie | RFC 8621 §8 : la réponse suit une remise dans la boîte |
| Message rangé seulement dans « Junk » ou « Corbeille », jugé indésirable ou retenu en quarantaine | ne pas confirmer l'adresse à un expéditeur indésirable |
| Règles déjà appliquées par le moteur du lot 10 : expéditeur vide ou automatique, liste, `Auto-Submitted`, adresse de la personne absente de `To` et `Cc`, boucle | RFC 3834 et 5230, une seule implantation |

La période entre deux réponses à une même personne est de 7 jours (valeur de la RFC 5230), relevée au minimum de l'organisation (`sieve_vacation_min_seconds`). L'identifiant « déjà répondu » porte le numéro de l'absence, qui avance quand on la remet en service. Corriger une faute dans le texte ne renvoie donc pas de réponse à tout le monde ; partir une seconde fois, si.

## G3. Texte envoyé

Rust engendre à la remise un script d'une seule action (`vacation :days 7 :handle … :mime`), à partir de la fiche, et le compile avec le moteur du lot 10. Le texte de la personne y entre comme une chaîne échappée, jamais comme du code. Le script n'est rangé nulle part : la fiche est la seule source. Il n'est pas gardé compilé : la réponse est rare (une par correspondant et par période) et la compiler coûte moins d'une milliseconde.

* `subject` nul : « Auto: » suivi du sujet reçu, comme aujourd'hui pour un script sans `:subject`.
* `textBody` seul : réponse en texte. `htmlBody` seul : HTML et texte tiré du HTML. Les deux : `multipart/alternative`.
* Aucun des deux : « Je suis absent pour le moment et répondrai à mon retour. / I am currently away and will reply when I return. »
* Expéditeur : adresse principale du compte ; enveloppe vide ; pas de copie dans « Envoyés ».

Le compilateur de l'absence a ses propres bornes, car celles des scripts limitent une chaîne à 4 096 octets.

## G4. SurrealQL

### Tables

* **`mail_vacation`** (nouvelle), une fiche par compte, à la clé du compte : `account`, `tenant`, `owner`, `enabled`, `from_date`, `to_date`, `subject`, `text_body`, `html_body`, `episode` (numéro de l'absence), `updated_at`. Lue par le titulaire et le service de remise, **jamais par l'administrateur**. Écrite par le titulaire, compte actif. Effacée avec le compte. Une garde tient `episode`.
* **`mail_submission_state`** devient **`mail_object_state`** : elle porte déjà les numéros des identités et des envois ; elle reçoit `vacation` et `sieve`. Renommage répercuté dans tout le module, aucun autre module ne la lit.
* **`mail_sieve_script`** : un événement avance le numéro `sieve` quand un nom, un texte ou le script actif change, **quel que soit l'auteur** : une écriture par ManageSieve change donc l'état JMAP. Un script noté cassé par la remise ne le change pas.

### Fonctions

| Fonction | Contrat |
| :--- | :--- |
| `fn::mail_vacation_get` (nouvelle) | `{ account }` → `{ vacation (valeurs par défaut sans fiche), state }` |
| `fn::mail_vacation_set` (nouvelle) | `{ account, if_state, enabled, from_date, to_date, subject, text_body, html_body }` : fiche entière, une transaction → `{ old_state, new_state }` |
| `fn::mail_vacation_prepare` (nouvelle) | `{ account }` → absence en cours, adresses du compte, dossiers « Junk » et « Corbeille » ; compte de service et session système |
| `fn::mail_jmap_sieve_list` (nouvelle) | `{ account, scripts (absent : tous) }` → `{ scripts: [{ id, name, version, active, size }], missing, state }`, sans le texte |
| `fn::mail_jmap_sieve_create`, `_update`, `_delete` (nouvelles) | `{ account, if_state, … }` → `{ script, version, old_state, new_state }` ; `_update` change le nom, le texte, ou les deux ensemble |
| `fn::mail_jmap_sieve_activate` (nouvelle) | `{ account, if_state, deactivate, script }` → `{ active, previous, old_state, new_state }`, une transaction ; désactivation d'abord |
| `fn::mail_recipient_resolve` | rend le booléen `vacation` à côté de `sieve` : absence active et heure dans ses dates |
| `fn::mail_account_scope` | rend aussi `sieve: { max_scripts, max_script_bytes, max_redirects }`, annoncés dans la session |
| `fn::mail_sieve_script_put`, `_rename` | l'erreur `MAIL_SIEVE_SCRIPT_EXISTS` rend l'identifiant du script existant, exigé par `existingId` |
| `fn::mail_sieve_name_check` | refuse aussi U+2028 et U+2029 (RFC 9661 §2.1 et RFC 5804) ; n'interdit plus le nom `vacation` (G-5) |
| `fn::mail_jmap_states` | `vacation` et `sieve` |

Les fonctions `fn::mail_jmap_sieve_*` ouvrent l'écriture par `fn::mail_jmap_write_open`, puis appellent les fonctions de ManageSieve : mêmes limites, même garde, une seule implantation.

Internes : `fn::mail_vacation_key`, `fn::mail_vacation_view`, `fn::mail_vacation_due` (dates), `fn::mail_vacation_episode`, `fn::mail_vacation_current`, `fn::mail_text_size_check`, `fn::mail_account_addresses` (adresses du compte, commune aux scripts), `fn::mail_jmap_sieve_find`, `_open`, `_done`, `fn::mail_vacation_refusal` (garde).

**`lyxal_core`** : `fn::validation_fields_execute`, `_record`, `_boolean`, `_integer`, `_datetime`, `_max_length`, `_regex`, `_array_length`, `_array_unique`, `_language_code`. Aucun manque connu. **Cryptographie** : aucun besoin.

## G5. Rust

* `lyxal_mail::jmap::vacation` et `lyxal_mail::jmap::sieve` : méthodes, sur les types déjà écrits au 12b.
* `lyxal_mail::sieve::absence` : script engendré, règle « l'absence se tait ».
* `lyxal_mail::delivery::filters` : un compte est filtré s'il a un script **ou** une absence. La clé d'idempotence de la réponse a son propre nom, distinct du rang des actions du script.
* `lyxal_mail_proto` : `blobId` d'un script, `S<version>_<script>`. La version en fait un contenu immuable : un ancien `blobId` répond comme un inconnu. Le texte se télécharge et se redonne à `/set` ou `/validate`.
* Capacités `vacationresponse` et `sieve`, annoncées seulement si le nœud exécute les filtres (`[sieve] enabled`) : ne jamais accepter une absence que personne n'enverrait. La `sieveExtensions` annoncée est celle du compilateur du lot 10.

`SieveScript/set` : chaque objet a sa transaction, `ifInState` contrôlé d'abord. Si **tous** ont réussi, l'activation suit ; le script arrêté et le script activé figurent dans la réponse (`isActive`). Un script reste actif quand son texte est remplacé. Compilation hors de la boucle asynchrone, comme dans ManageSieve ; le refus `invalidSieve` donne la ligne.

## G6. Droits, bornes, erreurs

**Droits** : ceux des scripts, `mail.mailbox.access` et titulaire du compte, par `AccountGrant`. Chaque lecture et chaque écriture compare le compte. Script d'autrui et script inconnu : même réponse, `blobId` compris. Aucun texte, sujet ni nom de script dans le journal, les mesures ou les événements.

| Borne | Valeur |
| :--- | :--- |
| Sujet | 255 caractères, une ligne |
| `textBody`, `htmlBody` | 32 Kio et 64 Kio ; au-delà, `tooLarge` |
| Dates | début avant la fin |
| Scripts | limites de l'organisation, inchangées |
| Texte d'un script lu depuis un `blobId` | taille contrôlée avant la lecture, mémoire réservée sur `Meter` |
| Exécution de l'absence | bornes de `[sieve]` ; 6 Mio réservés à part, seulement si une réponse est possible |
| Réponses envoyées | limites d'envoi du compte, comme les réponses d'un script |

**Erreurs** : aucun code nouveau.

| Code | Réponse JMAP |
| :--- | :--- |
| `MAIL_SIEVE_NAME_INVALID` | `invalidProperties` (`name`) |
| `MAIL_SIEVE_SCRIPT_EXISTS` | `alreadyExists` et `existingId` |
| `MAIL_SIEVE_SCRIPT_TOO_LARGE` | `tooLarge` |
| `MAIL_SIEVE_SCRIPT_LIMIT`, `MAIL_SIEVE_SPACE_EXCEEDED` | `overQuota` |
| `MAIL_SIEVE_SCRIPT_ACTIVE` | `sieveIsActive` |
| `MAIL_SIEVE_SCRIPT_INVALID` (activation d'un script cassé) | `notUpdated`, `invalidSieve` : jamais ignoré en silence |
| `MAIL_STATE_MISMATCH` | `stateMismatch` |
| Création ou destruction de l'absence | `singleton` |

Un `onSuccessActivateScript` inconnu est ignoré, comme l'exige la RFC ; la réponse ne montre alors aucun script activé.

## G7. Possibilités SurrealDB évaluées

Vérifié sur le binaire 3.3.4 par `tests/absence.test.surql` et `tests/jmap_filtres.test.surql`. Constat : dans le `VALUE` d'un champ, `$before` est l'ancienne valeur du champ, pas la fiche.

| Possibilité | Choix |
| :--- | :--- |
| Fiche à la clé du compte | **utilisée** : lue par clé à chaque résolution de destinataire, sans index |
| Champs de l'absence dans `mail_account` | **non retenus** : chaque écriture avancerait la fiche lue par la requête `LIVE` d'IMAP, et l'administrateur lit cette fiche |
| Événements (`DEFINE EVENT`) | **utilisés** : garde de l'absence, numéro d'état des scripts quel que soit l'auteur |
| Transaction et `THROW` | **utilisés** : état comparé et écriture ensemble ; script arrêté et script activé ensemble |
| Champ `COMPUTED` « absence en cours » | **non retenu** : il dépend de l'heure ; la condition est écrite une fois, dans la résolution |
| Index sur les dates, tâche qui allume et éteint l'absence | **non retenus** : rien à parcourir, l'heure est comparée à la remise |
| Permissions par champ | **non retenues** pour l'absence : toute la fiche a les mêmes lecteurs |
| `REFERENCE ON DELETE CASCADE` | **utilisé** : `account`, `tenant` |
| Tables de relation, séquences | **non retenues** : un seul objet par compte ; numéro tiré dans la transaction, comme au 12f |
| `CHANGEFEED` | **non retenu** : aucun `/changes` pour ces types |
| `LIVE SELECT` | au 12h, sur `mail_object_state` |
| Plein texte, `HNSW`, vues, index `COUNT`, `DEFINE ACCESS`, `FLEXIBLE` | sans objet |

## G8. Décisions prises

| N° | Question | Décision |
| :--- | :--- | :--- |
| **G-1** | Le script de la personne répond aussi (`vacation`) | **une seule réponse, celle du script** ; l'absence répond aux messages dont le script ne s'occupe pas |
| **G-2** | L'absence répond-elle à un message que le script n'a pas gardé, ou rangé seulement dans « Junk » ou « Corbeille » ? | **non** |
| **G-3** | Nouvelle réponse à une même personne quand le texte change | **non** ; **oui** quand l'absence est remise en service |
| **G-4** | Nœud sans filtres (`[sieve] enabled = false`) | **ne pas annoncer** les deux capacités |
| **G-5** | Nom de script `vacation`, réservé au lot 10 pour ce lot | **le libérer** : l'absence n'est pas un script, le nom est courant et rien ne l'interdit dans RFC 5804 |
| **G-6** | Texte par défaut | **français puis anglais**, une phrase chacun ; `lyxal_mail` ne dépend pas de `lyxal_i18n` |
| **G-7** | `mail_submission_state` renommée `mail_object_state` | **oui** : une seule table de numéros |
| **G-8** | Montrer l'absence à l'administrateur | **non** ; un administrateur qui doit la régler pour un absent est un besoin à part, à écrire dans `ROADMAP.md` |

## G9. Essais et mesures

* **SurrealQL** : chaque fonction ; isolement (autre compte, autre organisation, administrateur) ; écriture refusée par les permissions ; dates ; numéro d'état avancé par ManageSieve comme par JMAP.
* **Absence et filtres** : un script actif reste actif et son texte est identique avant et après activation, modification et arrêt de l'absence ; l'inverse aussi. Essai aléatoire : suites d'écritures par JMAP et ManageSieve, un seul script actif au plus, absence jamais changée par un script.
* **Réception** : une réponse par personne et par absence ; remise rejouée et remises simultanées sans double réponse ; script qui répond, refuse, écarte, redirige ; « Junk », quarantaine ; liste ; expéditeur vide ; script cassé, absence quand même envoyée ; texte hostile (guillemets, `.` seul sur une ligne, fausse fin de MIME, `\r\n` dans le sujet).
* **RFC 9661** : exemples de la RFC rejoués ; activation et désactivation dans le même appel ; activation annulée quand un objet échoue ; `existingId` ; `blobId` périmé ou d'autrui.
* **Serveur** : JMAP sur HTTPS, absence réglée puis réponse reçue par un faux MX.
* **Mesures** : résolution d'un destinataire et remise, avec et sans absence (objectif : pas plus de 1 ms de plus sans absence, 20 ms avec réponse déjà faite).
* **Fuzzing** : fiche d'absence quelconque → script toujours compilé, une seule action, réponse relue par le lecteur MIME.

Taille : environ 2 000 lignes, essais compris.

## G10. Précisions de la validation

1. **Dates.** Comparées à l'heure du serveur, en UTC, à la résolution du destinataire : début inclus, fin exclue (`from_date <= time::now() < to_date`). Une borne absente ne limite rien. La condition est écrite une seule fois (`fn::mail_vacation_due`), les deux bornes sont essayées.
2. **Résolution.** `fn::mail_recipient_resolve` est mesurée avant et après. Une absence illisible, ou dont la lecture échoue pour une autre raison qu'une base injoignable, est comptée ; le message est remis.
3. **Route locale.** L'absence répond aussi entre organisations de l'installation, comme au port 25. La réponse part vers l'expéditeur d'enveloppe (RFC 3834 §4), donc vers l'adresse `rp=` d'un envoi local, et arrive dans la boîte de son auteur. Aucune absence pour un message **arrivé** à une adresse de retour ou de rapport, pour un avis ou un rapport (`multipart/report`), ni pour un message venu de la personne elle-même : enveloppe, `From` et `Sender` sont comparés à ses adresses et à ses alias, sous-adresse retirée.
4. **Compte désactivé, droit retiré.** Règle d'un script `vacation` aujourd'hui, appliquée telle quelle à l'absence :
   * compte désactivé ou en suppression : le destinataire est refusé (`MAIL_RECIPIENT_DISABLED`), rien n'est remis ni exécuté ; désactivé entre la résolution et la réponse, `fn::mail_submission_begin` refuse la réponse ;
   * permission `mail.send` retirée : la réponse part quand même. Elle est déposée par le service de remise, qui contrôle que l'expéditeur est une adresse active du compte, pas les permissions de la personne. Retirer `mail.send` empêche d'écrire, pas de prévenir de son absence. Pour l'empêcher, désactiver le compte.
5. **Texte vers l'extérieur.** `htmlBody` part tel quel : ni ressource, ni lien, ni image ajoutés. Les en-têtes sont écrits en ASCII (RFC 2047), sans retour à la ligne venu du message reçu ni de la fiche. Le message est borné après encodage.
6. **Nom `vacation`.** Libéré partout : fonctions, erreurs, README et essais du lot 10.
7. **Administrateur.** Besoin noté dans `ROADMAP.md`.

---

# Sous-lot 12h — temps réel : EventSource et WebSocket

> **État : validé et réalisé (délégation, 2026-12-31).** H-1 à H-5 selon les recommandations, `Quota` ajouté, précisions et écarts au §H10. Suit J1 à J16. Le découpage validé met EventSource et WebSocket au 12h et `PushSubscription` au 12i. Les deux plans sont écrits ensemble, car ils partagent la même source de changements ; chacun reste une PR.

## H1. Objet

Un logiciel ouvert apprend aussitôt que quelque chose a changé, puis demande les changements par les méthodes existantes. Il ne reçoit que des **numéros d'état**, jamais un sujet, une adresse ni un identifiant de message.

| Reçoit | Contenu |
| :--- | :--- |
| `GET /jmap/eventsource/?types=&closeafter=&ping=` | flux `text/event-stream` (RFC 8620 §7.3) |
| `GET /jmap/ws/` | WebSocket, sous-protocole `jmap` (RFC 8887) : mêmes requêtes que `POST /jmap/api`, et notifications |

**Types annoncés** : `Mailbox`, `Email`, `Thread`, `EmailDelivery`, `Identity`, `EmailSubmission`, `VacationResponse`, `SieveScript`, `Quota`. Le dernier est **obligatoire** (RFC 9425 §6) ; il manquait au §9. Chaque valeur est celle que rend `Foo/get` au même moment.

## H2. Source des changements

`ChangeHub` sort de `imap` vers `lm/src/changes` et sert IMAP et JMAP. Le worker `lyxal_mail:mail.changes` remplace `lyxal_mail:mail.imap_changes`. Il tient **deux requêtes `LIVE` par nœud, une par table**, sur la connexion fixe de la session système :

```surql
LIVE SELECT id, modseq, states, used_bytes, quota_bytes FROM mail_account;
LIVE SELECT id, account, identity, submission, vacation, sieve FROM mail_object_state;
```

* **Aucune requête par connexion**, ni `LIVE` ni lecture : la notification porte déjà les numéros.
* **Filtrage par compte** : une connexion s'abonne au seul compte prouvé par son `AccountGrant`. Le hub ne lui remet rien d'un autre.
* **Rien ne grossit** : le hub garde pour chaque abonné le plus haut numéro de chaque type, pas une file.
* **Compte supprimé** : la notification `DELETE` ferme ses connexions.
* **IMAP** ne change pas : même signal, mêmes réveils. `mail_object_state` ne le réveille jamais.

**Repli si `LIVE` tombe.** Chaque requête est contrôlée et rouverte à part, comme aujourd'hui. Tant qu'une manque, et une fois après sa réouverture, **le worker** relit les états des seuls comptes abonnés, par lots de 500, toutes les 30 s (`fn::mail_change_states`). Les connexions n'ont rien à faire. Sonde « dégradé » après une minute. Si ni `LIVE` ni relecture ne réussit pendant 5 minutes, le nœud ferme ses connexions de notification : le client se reconnecte, au lieu d'attendre sans le savoir.

## H3. Une connexion, pas à pas

1. Mot de passe d'application, protocole `jmap`, `mail.mailbox.access` : porte commune (`Door`), refus identiques.
2. Une place dans les bornes (H5), puis une réserve de 16 Kio sur `MemoryBudget`. Sinon `429` ou `503` avec `Retry-After`.
3. `AccountGrant::check`, **abonnement au hub, puis** lecture des états : un changement entre les deux n'est pas perdu.
4. Le client a donné `Last-Event-ID` ou `pushState` : s'il diffère des états lus, ou s'il est illisible, un `StateChange` part aussitôt. Sinon, l'événement `id:` seul donne au client l'identifiant à rendre (H8, H-3).
5. À chaque changement voulu : attente de 100 ms pour regrouper une remise, puis au plus un `StateChange` par seconde. `closeafter=state` ferme après le premier.
6. Signe de vie : `ping` demandé, borné de 30 à 300 s ; avec `ping=0`, une ligne de commentaire toutes les 60 s, qui n'est pas un événement et révèle un client parti.

**Identifiant d'événement** (`id:`, `pushState`) : les numéros de tous les types, dans un ordre fixe. On compare « différent », pas « plus grand » : un identifiant d'un autre compte ou inventé donne au pire un `StateChange` de trop.

**Droits contrôlés pendant la connexion.** Toutes les 30 s, décalées au hasard, la connexion refait `fn::mail_account_scope` **au nom de la personne**, et avant chaque requête WebSocket. Mot de passe révoqué, session expirée, personne désactivée, droit retiré, organisation quittée : la connexion se ferme dans les 30 s. Des droits changés mais encore suffisants font renouveler le jeton une fois. Une base injoignable ne ferme rien : nouvel essai, puis fermeture après 5 minutes.

**Fin** : EventSource finit sa réponse ; WebSocket envoie `1008` (droit perdu), `1001` (arrêt du nœud), `1003` (trame binaire), `1009` (message trop grand), `1013` (mémoire du nœud épuisée). Une réponse HTTP/2 qui finit ne ferme pas les autres.

**Arrêt propre.** Sans soin, un flux qui ne finit jamais bloquerait l'arrêt de l'écoute. Chaque connexion écoute donc le jeton d'arrêt du nœud. Une connexion passée en WebSocket quitte `hyper` : elle garde sa place dans les limites par réseau et reste suivie par le worker de l'écoute jusqu'à sa fin.

**Client lent** : écriture bloquée 30 s, connexion coupée. Aucune file de sortie : un seul état en attente, le plus récent.

## H4. WebSocket

* Poignée de main HTTP/1.1 (`Upgrade`). RFC 8887 §4.2 admet aussi HTTP/2 (RFC 8441) : non fait, un client ouvre alors une connexion HTTP/1.1.
* Le sous-protocole `jmap` est exigé, sinon `400`. En-tête `Origin` présent : `403` (J3). Aucune compression négociée.
* Mêmes méthodes, mêmes bornes et même exécuteur que `POST`. Les 4 requêtes simultanées et les 600 par minute se comptent **avec** celles de `POST` (RFC 8887 §4.3.2). Au-delà : `RequestError` `limit`, la connexion reste.
* **Mémoire.** `tokio-tungstenite` range un message entier avant de le rendre, hors de notre budget, et réserve 128 Kio par connexion par défaut. Le flux est donc enveloppé : chaque lecture est d'abord réservée sur `MemoryBudget`, et les tampons de départ descendent à 8 Kio. Message borné à `maxSizeRequest`.
* Dépendance `tokio-tungstenite` 0.28 (licence MIT) dans l'hôte seul (J15), sans connexion sortante ni TLS.

## H5. Bornes

Section `[jmap]` ; par nœud.

| Réglage | Défaut | Bornes |
| :--- | ---: | :--- |
| `streams_per_account` | 10 | 1 à 100 |
| `streams_per_person` (toutes organisations) | 20 | 1 à 200 |
| `streams_per_node` | 2 000 | 1 à 50 000 |
| Ouvertures par minute et par compte | celles des requêtes, 600 | — |

EventSource et WebSocket partagent ces places. Elles sont comptées à part des requêtes : HTTP/2 en porte 16 par connexion, donc compter les connexions ne suffit pas. Le plafond du nœud répond `503`, ceux d'un compte et d'une personne `429`.

## H6. SurrealQL et Rust

| Fonction | Contrat |
| :--- | :--- |
| `fn::mail_change_states` (**nouvelle**, publique) | `{ accounts : 1 à 500 }` → `{ accounts: [{ account, modseq, states, used_bytes, quota_bytes, identity, submission, vacation, sieve }] }`. Session système seule. Un compte absent n'est pas rendu |
| `fn::mail_account_scope` (modifiée) | rend aussi `quota_bytes`, limite effective (compte, sinon réglages) : un réglage d'organisation changé est vu au contrôle suivant |

Aucune table, aucun champ, aucun événement nouveau. Validation par `fn::validation_fields_execute`, `fn::validation_array_of_records`, `fn::validation_array_length`. Aucune erreur nouvelle : `MAIL_INVALID_PARAMETERS`, `MAIL_PERMISSION_DENIED`.

* `lm/src/changes/{mod,hub,worker}.rs` ; `lm/src/jmap/push/{states,stream}.rs` : états, identifiant, regroupement, contrôle des droits, **sans HTTP**.
* `apps/lyxal-groupware/src/jmap/{event_source,websocket}.rs` ; places dans `src/web`.
* `lyxal_mail_proto::jmap` : `EmailDelivery` et `Quota` parmi les types ; le reste est fait au 12b.
* Mesures sans donnée personnelle : connexions ouvertes par sorte, refus par borne, fins par cause, `StateChange` envoyés, relectures de repli, retard entre la notification et l'envoi.

**`lyxal_core`** : aucun manque. **`lyxal_crypto`** : aucun besoin. **`lyxal_auth`** : aucun changement.

## H7. Possibilités SurrealDB évaluées

Essais sur le binaire 3.3.4, 1 000 comptes, machine partagée. Durée d'une écriture d'un compte, vue du client :

| Requêtes `LIVE` ouvertes sur la table | Mémoire, p50 / p95 | RocksDB, p50 / p95 |
| :--- | ---: | ---: |
| aucune | 0,21 / 0,30 ms | 0,71 / 1,27 ms |
| 1 | 0,40 / 0,76 ms | 0,91 / 3,38 ms |
| 100, filtrées par compte | 1,57 / 2,17 ms | 1,93 / 6,07 ms |
| 1 000, filtrées par compte | 10,8 / 20,7 ms | 15,4 / 24,0 ms |

| Possibilité | Choix |
| :--- | :--- |
| `LIVE SELECT` | **utilisée**, une par table et par nœud. Une par connexion : **non retenue**, chaque écriture de tous les comptes paierait 10 à 15 ms de plus à 1 000 connexions |
| Forme des notifications | projection de champs et d'objets imbriqués rendue ; suppression d'une fiche signalée ; transaction annulée : aucune notification ; deux écritures d'une transaction : deux notifications, d'où le regroupement |
| `CHANGEFEED`, `SHOW CHANGES` | non retenu : refusé dans une fonction, sans filtre par compte (essai A6) |
| Lecture par liste d'identifiants | **utilisée** pour le repli : 500 comptes en 6,7 ms p50 (mémoire), 8,1 ms (RocksDB) |
| `DEFINE EVENT` vers une table de notifications | non retenu : une écriture de plus par remise, à purger, pour ce que `LIVE` donne déjà |
| Permissions, `DEFINE ACCESS` | **réutilisées** : contrôle au nom de la personne ; `LIVE` sous la session système, qui ne porte que des numéros |
| Transactions | sans objet : aucune écriture |
| Relations, plein texte, similarité, séquences, vues, champs calculés, index nouveaux, objets imbriqués nouveaux, `FLEXIBLE` | sans objet : aucune table ni recherche nouvelle |

## H8. Décisions à prendre

| N° | Question | Recommandation |
| :--- | :--- | :--- |
| **H-1** | Retard d'une fermeture quand le droit disparaît | **30 s**, comme la veille IMAP. Coût : 33 contrôles par seconde pour 1 000 connexions, à mesurer. Pendant ce délai, seuls des numéros peuvent partir |
| **H-2** | `Quota` change à chaque remise ; un client abonné à tout le reçoit donc aussi | **oui**, la RFC l'impose ; le regroupement en fait un seul message |
| **H-3** | À l'ouverture sans `Last-Event-ID` | envoyer **`id:` seul**, sans événement. Permis par le format EventSource, absent de RFC 8620. Sans lui, une coupure avant le premier changement n'est pas rattrapée. Envoyer un `StateChange` complet ferait boucler `closeafter=state` |
| **H-4** | WebSocket sur HTTP/2 | **non** |
| **H-5** | Renommer le worker `mail.imap_changes` en `mail.changes` | **oui** : un seul worker pour les deux protocoles (régime §0) |

## H9. Essais et mesures

* **Source** : changement de chacun des neuf types vu une fois ; même valeur que `Foo/get` ; écriture par IMAP, SMTP, ManageSieve et JMAP.
* **Aucune perte** : modèle aléatoire, écritures pendant l'ouverture, coupure de `LIVE`, reconnexion par identifiant ; l'état final connu du client est celui de la base.
* **Isolement** : autre personne, autre organisation, administrateur, compte de service, mot de passe d'un autre protocole ; aucun numéro d'un autre compte.
* **Fin** : révocation, permission retirée, personne désactivée, compte supprimé, session expirée, sur les deux protocoles ; droits changés mais suffisants : la connexion reste.
* **Pannes** : une `LIVE` coupée, les deux, base arrêtée puis revenue, worker arrêté.
* **Bornes** : 11ᵉ connexion d'un compte, places rendues à chaque sorte de fin, client qui ne lit plus, message fragmenté trop grand, mémoire épuisée.
* **Arrêt** : 1 000 connexions ouvertes, nœud arrêté dans son délai de drainage.
* **RFC** : exemples de RFC 8620 §7 et de RFC 8887 §4.4. **Fuzzing** : identifiant d'événement, suite de trames WebSocket.

**Mesures avec 1 000 connexions**, à travers TLS et l'hôte, base RocksDB : 1 000 comptes à une connexion, puis 100 comptes à dix ; EventSource, puis WebSocket.

| Mesure | Objectif |
| :--- | ---: |
| Écriture → `StateChange` reçu, p95, à 50 écritures par seconde | 500 ms |
| Mémoire résidente par connexion | 100 Kio |
| Processeur au repos, contrôles des droits compris | 5 % d'un cœur |
| Écriture d'un compte, avec et sans les 1 000 connexions | aucun écart mesurable |
| Ouverture des 1 000 connexions | relevée |

Taille : environ 3 000 lignes, essais compris.

## H10. Précisions de la validation et écarts

**Précisions, faites :**

1. Contrôles de 1 000 connexions au-delà de 5 % d'un cœur : regrouper les connexions d'un même mot de passe sur un contrôle, sans allonger les 30 s. **Nœud : 3,8 %, objectif tenu.** Regroupés quand même, parce que la base en paie davantage : 62 % d'un cœur pour 1 000 mots de passe, 19 % pour 100 mots de passe de 10 connexions (17 % sans connexion). Seize contrôles à la fois au plus.
2. Réouverture simultanée des 1 000 connexions mesurée ; `Retry-After` tiré au hasard ; les autres écoutes gardent leur service (mesures ci-dessous).
3. `Origin` refusé : J3 ne dit pas par quel chemin l'écran de Lyxal recevra ces notifications. Écrit au README, question en décision dans `lm/ROADMAP.md`, sans code.
4. Place et mémoire tenues par des valeurs rendues à leur libération : fin normale, abandon ou `panic` (essai `a_place_is_returned_even_after_a_panic`).
5. Les deux requêtes `LIVE` coupées par la base : veille IMAP et notifications continuent, essayé par l'hôte réel (`cut_live_queries_do_not_change_imap_idle`).

**Écarts au plan :**

* **64 Kio réservés par connexion**, et non 16 : c'est le grain du budget du nœud.
* **`tungstenite`** sert aux en-têtes de trame, aux codes de fermeture et à la clé d'ouverture ; lecture et écriture des trames sont écrites ici. `tokio-tungstenite` garde pour toute la connexion la place du plus grand message reçu, hors du budget : l'envelopper ne suffisait pas. Il reste le client des essais, et `tungstenite` l'oracle de 3 000 suites de trames tirées au hasard.
* `fn::mail_change_states` rend deux listes, `accounts` et `objects`, à la place d'une seule jointe ; `fn::mail_account_scope` rend `default_quota_bytes`, le compte portant déjà sa propre limite.
* `retry:` d'EventSource tiré au hasard, et 16 ouvertures à la fois par nœud, pour la précision 2.
* **Une ouverture dure 20 s au plus**, puis `503` : une base muette ne garde pas la place des autres.
* **Aucune session de base gardée par une connexion.** Trouvé par la mesure : SurrealDB refuse la 256e session ouverte sur une même connexion, et toutes les sessions des personnes sortent d'une seule. Les notifications n'en gardent plus ; **IMAP en garde une par connexion** : réglé par le lot « sessions des personnes ».
* Un message déposé par la personne ne change pas `EmailDelivery` : seule une réception le fait.

**Mesures** (README de `lyxal_mail`, « temps réel JMAP ») : tous les objectifs sont tenus par EventSource (p95 139 ms pour 500, 3,8 % d'un cœur pour 5, 89 Kio pour 100). Vague de 1 000 : toutes ouvertes en 66 à 133 s, une connexion IMAP neuve en 0,5 à 0,7 s au p95 pendant ce temps. WebSocket : p95 138 ms.

---

# Lot court — sessions des personnes

> **État : validé par le CTO (délégation, 2026-12-31).**

**Objet.** SurrealDB 3.3.4 accepte 256 sessions par connexion WebSocket, celle d'origine comprise ; toutes les personnes d'un nœud passaient par une seule. L'hôte doit tenir ce plafond lui-même.

1. **`lyxal_host::persons`** : plusieurs connexions sans compte, ouvertes au besoin, chacune prouvée sans droits. Une session va sur la connexion la moins chargée ; `[database] person_sessions` (200 par défaut, 255 au plus) par connexion, `person_connections` (32 par défaut) connexions au plus. `PersonSessions::open` rend une `PersonSession` qui porte sa place, rendue à sa libération (fin, abandon, `panic`) ; le store qui la reçoit garde cette place (`SurrealPool::holding`).
2. **Connexion perdue.** Coupée, le SDK la rouvre et y rejoue ses sessions. Muette, elle ne reçoit plus de session neuve ; après trois sondes de suite en échec (worker `person_sessions`, toutes les 10 s), une connexion neuve qui répond la remplace, et ses sessions sont dites perdues : leur porteur en rouvre une. Base entière en panne : la remplaçante n'aboutit pas, rien n'est jeté.
3. **Plafond.** `PersonSessionError::Full`, rendu tout de suite : `LoginRefusal::Full`, `NO [LIMIT]` en IMAP, `-ERR [SYS/TEMP]` en POP3, `NO (TRYLATER)` en ManageSieve, `454 4.7.0` au dépôt, `503` et `Retry-After` en DAV et JMAP (`GROUPWARE_PERSON_SESSIONS_FULL`) comme dans `lyxal-server` (`SERVER_PERSON_SESSIONS_FULL`), chacun avec son texte et sa mesure.
4. **Sonde** `person_sessions` de `/health` : « dégradé » à 80 % des places, ou pendant 5 minutes après un refus. 80 % laisse un cinquième des places pour agir avant le premier refus.
5. **Autres places** : connexions système (stores, `LIVE`) comptées sur l'hôte réel ; fil de notifications de `lyxal-server`, qui garde une session par flux, compris dans le point 1.

**Essais** : par l'hôte réel, base 3.3.4 à sa limite par défaut : 600 sessions IMAP à la fois, puis DAV et JMAP ; une connexion sur trois perdue ; 1 000 ouvertures et fermetures sans fuite ; mémoire et latence par session avant et après.

**Possibilités SurrealDB évaluées** : aucune table ni fonction nouvelle. Relever la limite du serveur (`SURREAL_WEBSOCKET_MAX_ATTACHED_SESSIONS`) : non retenu, un réglage oublié refuse toutes les personnes. Sessions HTTP (`/rpc`, 16 384 pour tout le serveur) : non retenues, limite commune aux nœuds.

---

# Sous-lot 12i — notifications application fermée (`PushSubscription`)

> **État : réalisé.** I-1 à I-5 selon les recommandations, réservation sans chef, précisions au §I10 ; écarts au §I11.

## I1. Objet

`PushSubscription/get` et `/set` (RFC 8620 §7.2), envoi des `StateChange` à l'adresse du service push de l'appareil, chiffrés (RFC 8291), signés VAPID (RFC 9749).

**Contenu envoyé** : `{ "@type": "StateChange", "changed": { "<compte>": { "Email": "1.42" } } }`, chiffré. Jamais de sujet, d'adresse ni de nom. Le service push voit seulement l'heure et la taille.

## I2. Un abonnement, pas à pas

1. **Création** : `url`, `keys`, `deviceClientId`, `types`, `expires`. Clés **exigées** (J9), sinon `invalidProperties`. Adresse `https://` d'un service connu ou ajouté par l'exploitant (`[jmap] push_hosts`), sinon `invalidProperties`.
2. **Vérification** : un `PushVerification` part aussitôt, avec un code de 32 octets tiré par `OsRng`. **Un seul envoi, jamais refait** : RFC 8620 interdit toute autre requête avant la preuve. L'envoi est noté avant d'être fait ; un arrêt entre les deux le perd et le client recrée son abonnement.
3. **Preuve** : le client rend le code ; un code faux donne `invalidProperties`. Un abonnement non vérifié est détruit après 24 h.
4. **Envoi** : dès qu'un type voulu diffère des derniers numéros envoyés, 10 s au moins entre deux envois.
5. **Fin** : expiration, `404` ou `410` du service, destruction par le client, mot de passe d'application révoqué, expiré ou supprimé. La fiche est effacée, donc aussi l'adresse et les clés.

**Expiration** : 7 jours par défaut et au plus 30, jamais après celle du mot de passe. Une demande plus lointaine est ramenée ; la valeur retenue est rendue.

**Lié au mot de passe d'application** (RFC 8620 §7.2) : `get` et `set` ne voient que les abonnements créés avec le même mot de passe. Celui d'un autre mot de passe de la même personne répond comme un absent.

## I3. Envoi

* **Qui** : `LyxalWorker` `lyxal_mail:mail.jmap_push` sur chaque nœud, réveillé par le hub du 12h. Il ne garde en mémoire que la liste des comptes qui ont un abonnement vérifié.
* **Un seul envoi** : réservation de chaque abonnement en base, sous bail de 2 minutes et génération. Pas de chef élu, contrairement au §9.3 : la réservation suffit, comme pour la file d'envoi.
* **Rien n'est perdu** : ce qui est comparé est l'état, pas un événement. Un balayage par minute compare les numéros envoyés à ceux des comptes ; il couvre `LIVE` coupée, arrêt et redémarrage.
* **Transport** : `lyxal_outbound`, destination `UserChosen` avec la liste d'hôtes : résolution contrôlée et épinglée à chaque envoi, réseaux internes refusés, aucune redirection, 10 s, réponse bornée, un essai. 16 envois à la fois par nœud, 4 par hôte.
* **Requête** : `Content-Type: application/json`, `Content-Encoding: aes128gcm`, `TTL` d'un jour, `Urgency: normal` si `EmailDelivery` change, `low` sinon.
* **Échecs** : `429` et `Retry-After` respectés, `5xx` et réseau repris de 1 minute à 6 heures ; `404` et `410` détruisent ; dix échecs définitifs de suite (`400`, `403`, adresse interdite) détruisent aussi. Numéros envoyés notés **après** la réponse seulement ; un doublon est sans effet.

## I4. Secrets

| Secret | Rangement |
| :--- | :--- |
| Adresse et clés de l'appareil | une enveloppe `enc:v2` par abonnement, `CryptoEngine::seal`, `SecretContext::with_tenant(organisation, "lyxal_mail", "mail_push_subscription", <clé>, "target")`, clé applicative de l'hôte ; aucune lecture par les tables |
| Clé VAPID P-256, une par installation | créée par `EcdsaP256SigningKey::generate`, rangée dans `lyxal_secrets` (`mail/jmap/vapid`, installation) |

Clé VAPID remplacée : les abonnements liés à l'ancienne sont détruits (RFC 9749 §5) ; la clé publique change dans la session, donc `sessionState` aussi, et le client recrée.

`lyxal_crypto` suffit : `webpush_encrypt`, `sign_es256`, `generate`, `CryptoEngine`. **Aucune primitive nouvelle.**

## I5. SurrealQL

**Table `mail_push_subscription`** : `account`, `tenant`, `owner`, `app_password` (`record<auth_app_password>`, `ON DELETE CASCADE`), `device_client_id`, `types`, `target` (scellé), `vapid_key`, `code`, `verification_sent_at`, `verified_at`, `expires_at`, `sent` (numéros par type), `last_sent_at`, `due_at`, `claimed_until`, `generation`, `failures`, `created_at`. Index : `(app_password)`, `(account)`, `(due_at)`, `(expires_at)`. Lecture et écriture par la session système seule.

| Fonction nouvelle | Contrat |
| :--- | :--- |
| `fn::mail_push_subscription_list` | `{ account, app_password }` → abonnements, sans adresse, clés ni code non vérifié |
| `fn::mail_push_subscription_create` | fiche scellée → `{ id, expires }` ; 20 par compte, 20 créations par heure et par compte |
| `fn::mail_push_subscription_update` | `{ account, app_password, id, code?, expires?, types? }` → `{ expires }` |
| `fn::mail_push_subscription_delete` | `{ account, app_password, id }` |
| `fn::mail_push_claim` | `{ accounts?, limit }` → réservés, avec leurs numéros du moment ; mot de passe revérifié, sinon détruit |
| `fn::mail_push_record` | `{ id, generation, outcome, sent?, retry_after? }` ; génération dépassée : refusé |
| `fn::mail_push_revoke` | `{ app_password }` → nombre détruit |

Purge des expirés et des non vérifiés par `mail.maintenance`. **Erreurs** (`error/jmap/`) : `MAIL_PUSH_LIMIT_REACHED`, `MAIL_PUSH_RATE_LIMITED`, `MAIL_PUSH_NOT_FOUND`, `MAIL_PUSH_VERIFICATION_INVALID`, `MAIL_PUSH_STALE_CLAIM`.

**Core** : `fn::validation_fields_execute`, `_record`, `_datetime`, `_enum`, `_integer_range`, `_array_of_strings`. Aucun manque.

## I6. Autres modules (à valider ici)

| Module | Changement |
| :--- | :--- |
| `lyxal_auth` | **`fn::auth_app_password_permitted({ app_password, permission, protocol })`** → `{ permitted, expires_at }`, session système : mot de passe, personne, organisation et permission encore valides. Rien ne le dit aujourd'hui sans ouvrir une session ; `fn::auth_members_permitted` ne connaît pas le mot de passe |
| `lyxal_outbound` | `auth::vapid` (RFC 8292) et liste des services push connus, venus de `lyxal_notification` (J10) |
| `lyxal_notification` | appelle `lyxal_outbound` pour les deux ; comportement inchangé |

**Événement** : `lyxal_mail` s'abonne à `auth.app_password.revoked` et détruit aussitôt (`fn::mail_push_revoke`), en plus du contrôle avant chaque envoi. Handler rejouable, premier du module.

**Réglages** `[jmap]` : `push` (faux par défaut), `push_contact` (exigé quand `push` est vrai : adresse `mailto:` ou `https:` du jeton VAPID), `push_hosts`. Sans `push`, ni la capacité ni les méthodes ne sont servies.

## I7. Possibilités SurrealDB évaluées

Essais sur le binaire 3.3.4, 10 000 abonnements.

| Possibilité | Choix |
| :--- | :--- |
| Index `(due_at)` et `ORDER BY … LIMIT` | **utilisé** : 100 échus sur 300 en 0,8 ms p50 |
| `due_at <= time::now()` sur un champ facultatif | **piège vérifié** : `NONE` est plus petit que toute date, et l'index rend les fiches **sans** échéance. Une borne basse est écrite et essayée |
| Réservation concurrente | quatre clients, 300 échus : 300 réservés, 300 distincts, 6 transactions en conflit à rejouer |
| Balayage par lien (`account.states.email`) | **utilisé** pour le contrôle d'une minute : 44 ms (mémoire), 62 ms (RocksDB) pour les 10 000 |
| `DEFINE EVENT` sur `mail_account` pour marquer l'échéance | non retenu : chaque remise écrirait aussi ses abonnements |
| `LIVE SELECT` sur la nouvelle table | non retenue : le nœud qui crée connaît l'abonnement ; les autres le voient au balayage |
| `REFERENCE ON DELETE CASCADE` | **utilisée** : compte et mot de passe supprimés |
| Permissions par table | **utilisées** : session système seule |
| Transactions | **utilisées** : réservation et compte des créations |
| Objets imbriqués | **utilisés** : `sent` |
| Relations, plein texte, similarité, `CHANGEFEED`, séquences, vues, champs calculés, `FLEXIBLE` | non retenus : un lien indexé suffit, ni recherche ni agrégat, formes connues |

## I8. Décisions à prendre

| N° | Question | Recommandation |
| :--- | :--- | :--- |
| **I-1** | Un chef par base, ou réservation seule | **réservation seule** |
| **I-2** | Fonction nouvelle dans `lyxal_auth` | **oui** : sans elle, il faudrait lire ses tables |
| **I-3** | `push` coupé par défaut | **oui** : il fait sortir des requêtes vers Google, Mozilla, Apple ou Microsoft |
| **I-4** | 10 s entre deux envois à un appareil | **oui** ; le premier part tout de suite |
| **I-5** | Durée maximale | **30 jours** (la RFC demande 48 h au moins et conseille 7 jours) |

## I9. Essais et mesures

* **RFC 8620 §7.2** : exemple rejoué ; `url` ou `keys` demandés → `forbidden` ; immuables ; code faux ; aucun envoi avant la preuve, compté au faux service.
* **SSRF** : adresse interne, nom qui y mène, nom qui change après la création, redirection, port, identifiants dans l'adresse.
* **Isolement** : autre mot de passe, autre personne, autre organisation, administrateur, sur les quatre fonctions.
* **Fin** : révocation (événement arrêté compris), expiration, personne désactivée ; adresse absente de la base, des journaux et des mesures.
* **Envoi** : `429`, `5xx`, `410`, délai ; deux nœuds ; arrêt après réservation ; `LIVE` coupée ; corps déchiffré et relu, sans aucune donnée du message.
* **Mesures** : remise → requête reçue par le faux service, p95 ≤ 2 s ; 1 000 abonnements prévenus d'un coup ; coût d'une remise pour un compte sans abonnement : aucun.

Taille : environ 3 000 lignes, essais compris. Service push réel : lot 22.

## I10. Précisions de la validation

1. `fn::auth_app_password_permitted` : session système seule ; aucune donnée de la personne rendue ; même code pour un mot de passe absent, expiré ou révoqué.
2. L'adresse d'un appareil n'est jamais dans un journal, une mesure ni une erreur, hôte compris quand il est ajouté par l'exploitant.
3. La destruction après dix échecs demande des refus du service **pour cet abonnement**. Un `403` général (clé VAPID refusée pour tous) est une panne du nœud : aucun abonnement effacé, envois suspendus, sonde « dégradé ». Le classement se fait par clé VAPID et par service, sur l'ensemble des abonnements, avant de compter un échec à l'un d'eux.

## I11. Écarts au plan

| Prévu | Fait |
| :--- | :--- |
| `verification_sent_at`, `last_sent_at` | absents : la création est la note de l'envoi du code ; `due_at` veut dire « aucun envoi avant » |
| Index `(due_at)` | absent : la réservation part des comptes ; le balayage lit tous les abonnements vérifiés |
| `failures` | deux compteurs : `attempts` (tout échec, allonge l'attente) et `refusals` (refus pour cet abonnement, détruit au dixième) |
| `vapid_key` | et `vapid_version`, pour qu'un nœud en retard relise sa clé au lieu de détruire |
| Quatre fonctions du logiciel, trois du worker | et `mail_push_sweep`, `mail_push_purge` ; table `mail_push_account` pour les créations par heure |
| `fn::auth_app_password_permitted` d'un mot de passe | par lots de 500, employée aussi par le temps réel (12h) |
| Issue d'un envoi : accepté, repris, refusé, clos | et `unknown` : refus dont rien ne dit s'il vise cet abonnement, repris sans être compté |
| Réservation dès qu'une place se libère | quand 16 places sur 32 sont libres, un compte par place : une réservation coûte presque autant pour un envoi que pour seize |
| Personne désactivée : abonnement détruit | par le contrôle du mot de passe ; un compte de courrier désactivé garde les siens, sans envoi |

---

# Sous-lot 12j — conformité, mesures, corrections, documentation (validé par le CTO le 2027-01-01, délégation)

> **Validé par le CTO le 2027-01-01 (délégation)**, décisions Z-1 à Z-4 telles que recommandées. Précisions :
>
> * Z-1 : jamais un résultat incomplet (règle du 12d) ; `cannotCalculateChanges` dès que la base ne peut pas répondre juste. Un essai compare, sur des écritures tirées au sort, la liste reconstruite par le client avec un `Email/query` neuf.
> * Z-3 : pour les deux hôtes, prouvé avec une directive précise (`hyper_util=trace`, `reqwest=trace`).
> * Suites : versions figées au README de `scripts/conformance/`, lancées dans un dossier temporaire, sans accès à un secret.
> * Mesures : un passage faussé par la charge est écarté et dit.
>
> Étude faite sur les sources publiques des suites et des logiciels, lues le 2027-01-01.

## Z1. Objet

Dernier sous-lot du lot 12. Prouver que le serveur répond comme la norme et comme les vrais logiciels l'attendent, mesurer à grande échelle, corriger, puis rendre le README seul porteur de ce qui doit rester. Ni table, ni migration, ni primitive cryptographique.

## Z2. Suites publiques

| Suite | Contenu | Licence | Emploi |
| :--- | :--- | :--- | :--- |
| `fastmail/JMAP-TestSuite` `52161b5` | Perl ; cœur, courrier, envoi, absence, quota, contacts, comptes étrangers, WebSocket | MIT-0 (`COPYING` lu) | jouée : adaptateur écrit par nous, qui distribue des comptes vides créés d'avance |
| `jmapio/jmap-test-suite` `0f2c117` | Node, environ 300 essais des RFC 8620 et 8621 | **aucune trouvée** | jouée, rien de recopié ; ses essais push passent par le service public `smee.io` : **non joués**, couverts par notre faux service |
| Stalwart `8ce6bd7` | les essais JMAP ne sont pas aux chemins connus de la version publiée | AGPL-3.0 | lu pour ses réponses, jamais lancé |

* **Serveur** : essai ignoré `jmaptest_server` de l'hôte, sur le modèle d'`imaptest_server` : hôte complet, TLS, base neuve, comptes vides et mots de passe d'application affichés au lancement.
* **Script** : `scripts/conformance/jmap.sh`, commits figés, travail dans `.sources/` (ignoré par Git), hors CI comme `imaptest`. Aucun compte à créer, aucun service extérieur pendant les essais.
* **À installer, hors du système et du dépôt** : modules Perl du `cpanfile` (Moose, `JMAP::Tester`, 50 environ) et TypeScript (npm). Chaque paquet est regardé avant.
* **RFC** : tableau des erreurs et des exemples des RFC 8620, 8621, 8887, 9425, 9661 et 9749 contre nos essais ; un essai pour chaque case vide.

Chaque échec est corrigé, ou inscrit au README avec sa raison. Écarts déjà connus : un message dans un seul dossier (J1), pas de `Bearer` ni de CORS (J3), `Blob/*` de la RFC 9404 et MDN absents (§2.2), agendas au 20h, partage de comptes absent.

## Z3. Logiciels

| Logiciel | Ce que montre son code | Emploi |
| :--- | :--- | :--- |
| **aerc** `e1e2c42` (Go) | Basic, EventSource, `*/changes` par références, **`Email/queryChanges` par dossier ouvert** | **lancé pour de vrai** dans un pseudo-terminal |
| **meli** `04c9ce5` (Rust) | Basic, `Email/query`, `/changes` ; `queryChanges` écrit mais sans appel trouvé | **lancé** s'il se construit sous 2 Go de disque, sinon suites rejouées |
| **jmapc** `e1b65ab` (Python), **jmap-client** `54f0fce` (Rust) | bibliothèques, toutes les méthodes du courrier | petits programmes, lancés ; jamais ajoutées au workspace |
| **Bulwark** `9b731bb` | navigateur ; `Email/query`, `SearchSnippet`, filtres de fil, envoi, scripts, push ; pas de `queryChanges` | cœur TypeScript essayé sous Node si possible, sinon suites rejouées. Dans un navigateur, il a besoin de CORS : non servi (J3) |
| **Twake Mail** `809e997` | `Email/query` et `SearchSnippet/get` par référence, `collapseThreads` ; pas de `queryChanges` | suites rejouées |
| **Group-Office** `f42e54e` | client de son **propre** serveur, sur son dialecte | **écarté** : ne se connecte pas à un autre serveur |
| **Mailtemps** | code fermé, téléphone | **écarté ici** : essais réels du lot 22 |

Suites rejouées dans `apps/lyxal-groupware/tests/it/jmap_software.rs`, sur le modèle du 16d : requêtes écrites par nous d'après le comportement lu, sans code recopié.

## Z4. Décisions

| N° | Question | Recommandation |
| :--- | :--- | :--- |
| **Z-1** (J5) | `Email/queryChanges` plus large ? | **oui, un peu.** Seul aerc l'appelle. Ses dossiers ordinaires sont déjà servis ; ses vues filtrées et « tous les messages » (`inMailboxOtherThan`) ne le sont pas, et il ne les tient alors plus à jour en direct. Ajouter les filtres qui ne dépendent que du message : dossiers, dates, taille, pièce jointe, mots-clés, et leurs `AND` / `OR` / `NOT`. Restent refusés : texte et en-têtes (un index refait changerait des messages sans les modifier), mots-clés de fil, `collapseThreads`, tout autre tri que `receivedAt` |
| **Z-2** (F-7) | `dsnBlobIds` | **rester vide**, écart déclaré : aucun des logiciels lus ne s'en sert, hors la déclaration de son type ; l'avis est dans la boîte. Le lien coûterait un champ et une écriture à chaque avis |
| **Z-3** | Journal `debug` | **un plafond dans `lyxal_host`**, voir Z6 |
| **Z-4** | Suites en CI | **non** : elles téléchargent leurs sources ; avec `imaptest`, au lot 21 |

**Z-1, comment.** En Rust, sans fonction nouvelle : `fn::mail_email_changes` donne les messages touchés ; la requête est refaite par le moteur d'`Email/query`, arrêtée au plus ancien touché. `removed` : tous les touchés et les détruits ; `added` : les touchés présents dans le résultat, avec leur rang. Les deux lectures doivent porter le même état, sinon une reprise, puis `cannotCalculateChanges`. Mêmes bornes qu'aujourd'hui : 1 000 apparus, 20 000 messages devant. Preuve : le modèle aléatoire de `jmap_sync.rs`, avec ces filtres.

## Z5. Mesures

Binaire optimisé, base RocksDB, machine dite calme ou non ; tout passage faussé est écarté et dit.

| Mesure | Objectif p95 |
| :--- | ---: |
| Boîte de **100 000 messages** : requêtes du §14 (session, page de 50 avec et sans aperçu, tout le compte, 100 changements, 100 mots-clés) | ceux du §14 |
| La même : tri par sujet, texte présent partout, mot-clé de fil rare, total de fils, ancre lointaine | relevé ; réponse ou refus nommé avant 30 s, mémoire sous la borne |
| `queryChanges` filtré (Z-1) contre la requête relancée | pas plus lent qu'elle |
| **1 000 personnes connectées** qui lisent, avec des remises en même temps | `Email/query` + `get` : 500 ms ; aucune erreur |
| EventSource : 1 000 au repos, nœud et base | 5 % d'un cœur pour le nœud |
| Remise, SMTP, IMAP, tri, POP3 : bancs `measures`, `smtp_load`, `imap_load`, `keys_load` | pas plus de 10 % de perte sur les chiffres du README, à conditions égales |
| `imaptest` : scripts, `stress`, `stress-sort` | aucun échec neuf |

Un objectif manqué est corrigé si la cause est simple, sinon écrit au README et dans la feuille de route avec sa cause.

## Z6. Journal au niveau `debug`

Un plafond suffit, à deux conditions.

1. **Pas une directive ajoutée au filtre réglé** : une directive plus précise (`hyper_util::client=trace`) l'emporterait. Une couche à part dans `lyxal_host::telemetry`, qu'aucun réglage ne lève.
2. **Pas `hyper_util` seule** : `reqwest` écrit aussi l'hôte (`starting new connection`). L'essai capture tout au niveau `trace` pendant un envoi vers un hôte au nom reconnaissable, et échoue si ce nom paraît ; toute autre bibliothèque trouvée ainsi entre dans la liste.

Conséquence : `lyxal-server` en profite aussi ; on perd le détail des connexions sortantes au niveau `debug`.

## Z7. Nettoyage

* README de `lyxal_mail` : section « Lot 12 : décisions du CTO et bilan », comme aux lots 7, 9 et 10 (décisions J à Z encore valables, écarts à la norme, conformité, mesures).
* Renvois vers ce plan (code, schémas, essais, textes) retirés ou dirigés vers le README ; contrôle par recherche.
* ROADMAP : 12j, `queryChanges` et `dsnBlobIds` retirés ; restent partage, CORS et `Bearer`, aperçu à froid, suites en CI.
* La suppression de ce fichier est **préparée, pas faite** : un commit à part, à prendre par le lot qui suit la fusion.

## Z8. Possibilités SurrealDB évaluées

| Possibilité | Avis |
| :--- | :--- |
| Relations, index vectoriels, séquences, vues calculées, champs souples | sans objet : aucune donnée nouvelle |
| Recherche plein texte | non retenue pour Z-1 : les filtres à texte restent refusés |
| `CHANGEFEED`, `SHOW CHANGES` | non retenue pour Z-1 : les numéros de modification donnent déjà les messages touchés, filtrés par compte |
| `LIVE SELECT` | inchangée (12h) ; éprouvée par les mesures EventSource |
| Index | aucun neuf ; `EXPLAIN` des requêtes les plus coûteuses relu sur 100 000 messages |
| Transactions | Z-1 lit en deux appels ; l'égalité des états remplace une transaction commune |

## Z9. Vérifications

* [ ] Deux suites jouées ; chaque échec corrigé ou déclaré.
* [ ] Tableau des RFC rempli ; cases vides essayées.
* [ ] aerc, jmapc et jmap-client lancés ; meli et Bulwark lancés ou rejoués ; Twake rejoué.
* [ ] `queryChanges` élargi, éprouvé par le modèle aléatoire.
* [ ] Mesures du Z5 au README, conditions comprises.
* [ ] Aucun nom d'hôte sortant au journal, niveau `trace` compris.
* [ ] `fmt`, clippy, suites de `lyxal_mail`, `lyxal_mail_proto`, `lyxal_jmap`, `lyxal_host`, `lyxal-server` et `lyxal-groupware`, essais SurrealQL, `scripts/ci/check_*.py`.
* [ ] README complet sans ce plan ; commit de suppression prêt.

Ordre : journal ; suites ; logiciels ; `queryChanges` ; mesures ; documentation. Taille : environ 2 000 lignes, essais compris.
