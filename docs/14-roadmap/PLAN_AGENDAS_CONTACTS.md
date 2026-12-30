# Plan d'ensemble — agendas et contacts (lots 14 à 19)

**État : validé par le CTO le 2026-12-25 (délégation)** (`.agents/AGENTS.md` §3). Lots 14 à 16
réalisés ([`crates/lyxal_calendar`](../../crates/lyxal_calendar/README.md)), le reste à venir. Les décisions
AG1 à AG20 sont au §14 ; les recommandations sont retenues telles quelles. Chaque lot garde
son propre plan détaillé, validé avant son code. Ce que le lot 14 donne aux suivants est dans
[`crates/lyxal_dav/README.md`](../../crates/lyxal_dav/README.md) (« Pour les lots 15 à 19 »).

Références : programme courrier (`implementation_plan.md` à la racine, F1 à F5, P1 à P15, lots 14
à 19) ; [`ROADMAP_NOYAU.md`](ROADMAP_NOYAU.md) (ordre du 25 décembre 2026) ;
[étude des sources](../../crates/lyxal_calendar/RECHERCHE_SOURCES.md).

---

## 1. Résumé en une page

**Ce que les lots 14 à 19 apportent** : un utilisateur ajoute son compte sur son iPhone, son Mac,
son Android, Thunderbird ou Outlook avec son adresse et un mot de passe d'application, et retrouve
partout les mêmes agendas, tâches et contacts. Il partage un agenda avec une personne, un rôle ou
son organisation, voit les disponibilités de ses collègues, invite des personnes internes et
externes et reçoit leurs réponses.

| Lot | Résultat utilisable | Sous-lots | Taille |
| :- | :--- | :-: | :-: |
| **14 — Formats** | bibliothèque : iCalendar, vCard, récurrences, fuseaux, XML borné | 5 | XL (§12, écart Y1) |
| **15 — Socle WebDAV** | le serveur répond, découverte et identité, sans agenda | 4 | L |
| **16 — CalDAV** | événements synchronisés sur tous les logiciels | 5 | XL |
| **19 — CardDAV** | contacts synchronisés | 3 | L |
| **17 — Tâches, partage, disponibilités** | équipe | 4 | L |
| **18 — Planification** | invitations internes, puis par courrier | 5 | XL |

**Ordre recommandé : 14, 15, 16, 19, 17, 18** (AG1) : les contacts ne dépendent que du lot 15 et
servent tout de suite ; la planification est la partie la plus longue et la plus risquée.

**Les cinq choix qui structurent tout** :

1. le **texte reçu est conservé à l'octet près** ; la base ne garde à côté que ce qui sert à
   chercher (AG2) ;
2. le texte est **chiffré au repos** dans SurrealDB, une clé par objet, avec les primitives déjà
   livrées (AG3) ;
3. la **synchronisation** repose sur un numéro de modification par agenda, rangé sur chaque fiche,
   et des pierres tombales ; ni `CHANGEFEED` ni `DEFINE SEQUENCE`, essais à l'appui (AG4) ;
4. les **partages** sont des tables de relation SurrealDB (AG5, arbitrage exigé par
   l'audit des relations) ;
5. les **récurrences** sont développées à la demande, par fenêtre et sous budget, jamais
   rangées occurrence par occurrence (AG6).

---

## 2. Découpage en sous-lots

Tailles du programme : S < 3 000 lignes, M 3 à 6 000, L 6 à 12 000, XL > 12 000 (essais compris).
Ce sont des estimations. Chaque sous-lot est une demande de fusion qui compile et passe ses essais.

| Sous-lot | Objet | Dépend de | Taille |
| :- | :--- | :--- | :-: |
| **14a** | création de `lyxal_dav` ; lignes, paramètres, valeurs ; iCalendar lu et écrit ; texte source conservé | — | L |
| **14b** | fuseaux (IANA, Windows, `VTIMEZONE` propres) ; récurrences par fenêtre, bornes d'une série | 14a | L |
| **14c** | vCard 2.1, 3.0 et 4.0 lus ; 3.0 et 4.0 écrits ; projections d'un contact | 14a | M |
| **14d** | XML borné : lecteur, écrivain, noms, valeurs inconnues conservées | — | S |
| **14e** | conformité (corpus, cas de sabre/vobject), fuzzing, mesures, documents ; reste : exports réels (P11, lot 22) | 14a à 14d | S |
| **15a** (réalisé) | grammaire DAV : `PROPFIND`, `PROPPATCH`, `REPORT`, `MKCOL`, `ACL`, `If`, `Depth`, préconditions ; `207` écrit en flux | 14d | M |
| **15b** | hôte : écoute HTTPS `[dav]`, authentification Basic, cache de session, `/.well-known`, `OPTIONS`, principals, limites | 15a | L |
| **15c** | moteur commun : trait `DavStore`, propriétés, droits rendus, synchronisation, lecture groupée ; magasin d'essai en mémoire | 15a | M |
| **15d** | enregistrements SRV et TXT par `lyxal_infra` ; essais litmus applicables | 15b, 15c | S |
| **16a** | `lyxal_calendar` : schéma, droits, gardes, fonctions, erreurs, événements | 14b | L |
| **16b** | magasin Rust : dépôt, lecture chiffrée, projections, numéros, quotas | 16a, 15c | M |
| **16c** | CalDAV : `MKCALENDAR`, `calendar-query`, `calendar-multiget`, `sync-collection`, filtres, expansion, `COPY`, `MOVE` | 16b | L |
| **16d** | propriétés Apple et vues par personne, cas des logiciels du §4 rejoués | 16c | M |
| **16e** | maintenance, export, sauvegarde, `caldav-server-tester`, mesures ; CalDAVTester au lot 21 | 16d | S |
| **19a** | `lyxal_contacts` : schéma, droits, fonctions, magasin Rust | 14c, 15c, 16b (motifs) | M |
| **19b** | CardDAV : `addressbook-query`, multiget, synchronisation, conversion 3.0 / 4.0, groupes | 19a | M |
| **19c** | complétion et recherche, annuaire de l'organisation en lecture seule, export (import d'un fichier : lot 20) | 19b | M |
| **17a** | `VTODO` et `VJOURNAL`, tâches récurrentes, filtres sans date | 16c | S |
| **17b** | partage (personne, rôle, organisation), vues, masquage des événements privés, délégation ; carnets compris | 16d, 19b | L |
| **17c** | disponibilités : `free-busy-query` d'un agenda, transparence | 17b | S |
| **18a** (réalisé) | moteur iTIP pur : différence de deux versions, messages, application d'un message | 16c | L |
| **18b** (18b1 réalisé : boîtes, invitations internes ; 18b2 réalisé : disponibilités ; 18b3 réalisé : `Schedule-Tag`, heures de travail, agenda par défaut) | boîtes d'arrivée et de départ, invitations internes, `Schedule-Tag`, disponibilités par `POST` (niveau `freebusy` compris), heures de travail (`VAVAILABILITY` : la RFC 7953 les range sur la boîte d'arrivée, qui naît ici) | 17c, 18a | L |
| **18c** (réalisé) | invitations envoyées par courrier (iMIP) | 18b, lot 6 | M |
| **18d** (réalisé) | invitations et réponses reçues par courrier | 18c, lot 5 | M |
| **18e** (réalisé) | conformité RFC 6638, contre-propositions, logiciels réels simulés | 18d | M |

Après 16e, le service d'agendas est complet pour une personne seule ; après 19c, contacts compris ;
après 17c, pour une équipe. On peut s'arrêter à chacun de ces points.

L'adresse d'abonnement `.ics` secrète, l'import d'un fichier et les rappels par `lyxal_notification` (AG16),
d'abord prévus au 17d, sont au lot 20 : ils se règlent depuis l'interface web, et les logiciels d'agenda
importent et rappellent eux-mêmes. Validé par le CTO le 2026-12-29 (délégation).

---

## 3. Frontières

```text
              lyxal_core  lyxal_error  lyxal_surreal  lyxal_crypto  lyxal_event …
                                    ▲
lyxal_dav (Rust pur : formats,      │           lyxal_mail
  XML, protocole DAV)               │            ▲ (iMIP, lot 18 seulement)
      ▲            ▲                │            │
      │            └────────── lyxal_calendar ───┘
lyxal_contacts                      ▲
      ▲                             │
      └──────── apps/lyxal-groupware (HTTP, TLS, sessions, /.well-known) ────────┘
```

| Élément | Porte | Ne fait jamais |
| :--- | :--- | :--- |
| `lyxal_dav` | formats, récurrences, fuseaux, XML, grammaire DAV, moteur générique sur un trait `DavStore`, préconditions | base, `lyxal_core`, réseau, choix d'un droit, code d'erreur Lyxal |
| `lyxal_calendar` | tables et règles des agendas, partage, disponibilités, moteur iTIP, tâches de maintenance | HTTP, TLS, écriture d'un message de courrier sans `lyxal_mail` |
| `lyxal_contacts` | carnets, contacts, complétion, annuaire | dépendre de `lyxal_calendar` |
| `lyxal_mail` | dépôt d'un message (`fn::mail_submission_begin`, `_commit`), événement `mail.message.received`, lecture d'un message | connaître les agendas |
| `lyxal-groupware` | écoute, `Authorization`, session, routage `/dav/…`, `/.well-known/caldav` et `carddav`, limites, réponses d'erreur | règle d'agenda ou de contact |
| `lyxal-server` | rien de nouveau | lier un crate AGPL (P3) |

* **Aucun cycle** : `lyxal_dav` ne dépend d'aucun crate Lyxal ; `lyxal_calendar` dépend de
  `lyxal_dav` et, à partir du lot 18, de `lyxal_mail` ; `lyxal_contacts` dépend de `lyxal_dav`.
  L'agenda des anniversaires (tiré des contacts) créerait un lien contacts → agendas : hors de ces
  lots.
* **iMIP** : `lyxal_calendar` s'abonne à `mail.message.received` et dépose ses invitations par le
  contrat des modules (`origin: "module"`). Le sens inverse n'existe pas.
* **Licences** : les trois crates déclarent `AGPL-3.0-only` ; exceptions nommées déjà préparées en
  commentaire dans `deny.toml` ; `scripts/ci/check_agpl_isolation.py` doit les reconnaître dès leur
  création. Aucun paquet permissif n'en dépend, même pour ses essais.
* **`lyxal_booking`** n'est pas touché (F3).

### 3.1. Adresses

```text
/.well-known/caldav, /.well-known/carddav        → 301 vers /dav/
/dav/                                             racine : current-user-principal
/dav/<organisation>/principals/<identité>/
/dav/<organisation>/calendars/<identité>/<agenda>/<ressource>
/dav/<organisation>/calendars/<identité>/{inbox,outbox}/      (lot 18)
/dav/<organisation>/contacts/<identité>/<carnet>/<ressource>
```

`<organisation>`, `<identité>` et `<agenda>` sont des clés opaques sans `%` ni accent (Apple échoue
sur un `%` dans l'identifiant). Une collection se termine toujours par `/`. Un mot de passe
d'application ouvre une seule organisation : l'adresse d'une autre organisation répond `404`, comme
une adresse inexistante. Un agenda partagé apparaît sous le `calendar-home-set` de la personne qui
le reçoit, avec sa propre vue.

---

## 4. Ce que les logiciels demandent vraiment

Relevé dans leur code public ou leur documentation (§13 pour les adresses et les commits). « NV » :
non vérifié.

### 4.1. Tableau

| | Découverte | Détection d'un changement | Lecture | Écriture | Invitations |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **iPhone, iPad, macOS** | adresse saisie ou profil, `/.well-known`, `current-user-principal`, `calendar-home-set` ; environ 35 propriétés demandées par agenda | `getctag`, `sync-token` | `calendar-query` avec un début **sans fin**, puis multiget | `PUT` avec ETag ; `PROPPATCH` (nom, couleur, ordre) | boîtes d'arrivée et de départ, `calendar-user-address-set` |
| **Android (DAVx5)** | `PROPFIND` sur l'adresse, `/.well-known`, SRV et TXT, puis `/` ; HTTPS exigé | `getctag` puis `sync-token` | `sync-collection` **seulement si** la limite de jours passés est coupée, sinon `calendar-query` ; tâches toujours par `calendar-query` ; multiget par 10, en parallèle | `If-None-Match: *`, `If-Match`, ou `If-Schedule-Tag-Match` si le serveur rend un `Schedule-Tag` | planification du serveur s'il l'annonce |
| **Thunderbird** | SRV et TXT, `/.well-known`, principal | `getctag`, `sync-token` | `sync-collection` puis multiget par 100 ; contacts : `address-data` demandé dans `sync-collection` | `If-None-Match: *` / `If-Match` ; agenda relu après `PUT` ; contacts **sans** `If-Match` | `POST` à la boîte de départ (en-têtes `Originator`, `Recipient`) si `OPTIONS` annonce `calendar-auto-schedule` |
| **Outlook + CalDav Synchronizer** | `/.well-known`, principal, sinon adresse directe | ETag de toute la période ; `sync-collection` en option | `calendar-query` par période puis multiget, **en un seul bloc possible** | `If-Match` / `If-None-Match` ; suit `Location` ; relit l'ETag | envoi par Outlook ou par le serveur, au choix (`SCHEDULE-AGENT=CLIENT`) |
| **eM Client** | adresse CalDAV ou CardDAV, les deux services reliés | NV | NV | NV | NV |
| **Evolution** | `/.well-known`, principal | `getctag`, `sync-token` **ignoré s'il ne contient ni `:` ni `/`** | `sync-collection` ou `calendar-query` ; multiget par 100 | ETag ; `Schedule-Reply: F` | planification du serveur |
| **KDE (KDAV)** | adresse | `getctag`, `sync-token` | trois `calendar-query` (`VEVENT`, `VTODO`, `VJOURNAL`) puis multiget | ETag, `MOVE` | NV |

### 4.2. Règles du serveur qui en découlent

| N° | Règle | Raison et source |
| :-: | :--- | :--- |
| R1 | Propriété inconnue : `404` dans son `propstat`, jamais une erreur de toute la réponse | iOS en demande des dizaines (sabre.io, `clients/ios`) |
| R2 | Statut écrit exactement `HTTP/1.1 200 OK` dans le XML, même en HTTP/2 | Thunderbird compare le texte (`CardDAVDirectory.sys.mjs`) |
| R3 | En-tête `DAV` sur `OPTIONS` **et** sur toutes les réponses `PROPFIND` | clients Apple (sabre.io) ; DAVx5 interroge `OPTIONS` sur le principal |
| R4 | `OPTIONS` répond `200` avec un corps vide, pas `204` | Thunderbird échoue sur `204` (Xandikos `webdav.py`) |
| R5 | Sans identité : `401`, jamais `DAV:unauthenticated` | DAVx5 ne le comprend pas (Radicale `propfind.py`) |
| R6 | Jeton de synchronisation en forme d'URI, avec `:` | Evolution l'ignore sinon (`e-cal-backend-caldav.c`) |
| R7 | Jeton refusé : `403` et `DAV:valid-sync-token` ; jamais un `403` à `<error/>` vide | Thunderbird prend le second pour une limite de débit |
| R8 | Réponse tronquée : `507` sur l'adresse demandée, avec un nouveau jeton (RFC 6578 §3.6) | Thunderbird et DAVx5 continuent ; KDAV ne montre pas de reprise dans son travail de synchronisation |
| R9 | Multiget : une réponse par adresse demandée, `404` pour une absente ; pas de `507` sous 5 000 adresses | Baïkal les omet, Stalwart coupe à 2 000 (`compatibility_hints.py`) ; Outlook peut tout demander d'un coup |
| R10 | Membre créé puis supprimé entre deux jetons : signalé supprimé | RFC 6578 §3.5.2 ; Xandikos et Stalwart l'omettent |
| R11 | `calendar-query` sans résultat : `207` vide | corrigé dans Stalwart (`CHANGELOG`) |
| R12 | Période ouverte d'un seul côté acceptée | iOS |
| R13 | Tâche sans date rendue par une recherche par période | RFC 4791 §9.9 ; oubliée par plusieurs serveurs |
| R14 | ETag rendu après `PUT` seulement si le texte rangé est celui qui a été reçu | RFC 4791 §5.3.4 ; Thunderbird relit, CalDav Synchronizer redemande |
| R15 | `Schedule-Tag` inchangé quand seule une réponse d'invité change | RFC 6638 §3.2.10 ; DAVx5 s'en sert pour ses écritures |
| R16 | Un même `UID` deux fois dans un agenda : `409` et `no-uid-conflict` avec l'adresse existante | Thunderbird sait le lire |
| R17 | Contact rendu en vCard 3 ou 4 selon `Accept` et `address-data` ; 3 par défaut | DAVx5 et Thunderbird choisissent d'après `supported-address-data` ; RFC 6352 : 3 si rien n'est demandé |
| R18 | `VTIMEZONE` sans `STANDARD` ni `DAYLIGHT` jamais rendu par une production du serveur | ical4j (DAVx5) échoue (Xandikos `icalendar.py`) |
| R19 | Espaces en fin de `TZID` et `TZNAME` tolérés | Outlook (Radicale `item/__init__.py`) |
| R20 | Modification sans corps (`PUT` d'un membre existant) : `204` | Evolution refuse `200` (sabre.io) |
| R21 | `principal-property-search` limité à l'organisation, borné, droit propre | Apple et CalDav Synchronizer cherchent collègues et ressources ; sans limite, il livre l'annuaire |
| R22 | `me-card` accepté en `PROPPATCH` et rangé | Contacts de macOS (≤ 10.10) échoue sinon |

### 4.3. Fichiers réels : pièges de format

Réponses dans `lyxal_dav` (`README.md`, « Règles à connaître »). Les plus fréquents : `X-APPLE-*` à conserver ; séries
Apple dont le `DTSTART` ne suit pas la règle ; noms de fuseaux de Windows ; `VTIMEZONE` propre sous
un nom inconnu ; `DTEND` égal à `DTSTART` ; `mailto:` en majuscules ; adresse écrite dans `EMAIL=`
seulement ; dates vCard sans année ; année 1604 d'Apple ; vCard 3 avec propriétés de la 4 ;
QUOTED-PRINTABLE de la 2.1 sans jeu de caractères ; photo en `data:`.

---

## 5. Sources et ce qu'on en tire

Règle : on lit pour les faits et les comportements ; seul Stalwart est porté, dans le cadre du
programme (F2, F4, F5), depuis la copie triée. Les autres serveurs et logiciels servent à connaître
des comportements ; leur code n'est pas repris.

| Source | Licence | Usage |
| :--- | :--- | :--- |
| Stalwart `3adead9` (`calcard`, `dav-proto`, `dav`, `groupware`) | AGPL-3.0 (option retenue) | **porté** : formats (14), XML et moteur (15), CalDAV (16, 17), iTIP (18), CardDAV (19) ; données réécrites en SurrealQL (P4) |
| sabre/dav `be1d58d` | BSD-3-Clause | modèle SQL, essais transposés (P10) |
| RustiCal `0698bb6` | AGPL-3.0 | découpage par traits, essais transposés |
| Radicale, Xandikos, Nextcloud, Baïkal | GPL / AGPL | comportements et écarts connus ; rien de repris |
| DAVx5, dav4jvm, synctools, Thunderbird, KDAV, Evolution, CalDav Synchronizer | GPL, MPL, LGPL, AGPL | demandes réelles des logiciels ; rien de repris |
| CalDAVTester, `caldav-server-tester`, litmus | Apache-2.0, AGPL, GPL-2 | outils lancés de l'extérieur (P10) |

**Ce que Stalwart fait et que nous ne reprenons pas** :

| Comportement | Notre choix |
| :--- | :--- |
| toutes les occurrences calculées et rangées au dépôt, 3 000 au plus depuis le début | développement par fenêtre : une série quotidienne ancienne ne disparaît pas (AG6) |
| texte rendu depuis l'arbre analysé | texte reçu, à l'octet près (AG2) |
| fuseau inconnu remplacé en silence par le fuseau par défaut | `VTIMEZONE` du fichier interprété ; sinon signalé (`lyxal_dav`) |
| `max-attendees` à 20 | 200 (AG11) : 20 empêche une réunion ordinaire de service |

---

## 6. Modèle de données

Proposition ; le schéma exact est dans les plans des lots 16 et 19. Tables `SCHEMAFULL`, toutes
avec `tenant` et les liens `REFERENCE`.

### 6.1. `lyxal_calendar`

| Table | Contenu | Index |
| :--- | :--- | :--- |
| `calendar_collection` | organisation, propriétaire, clé d'adresse, composants acceptés, fuseau, `seq`, `floor`, `epoch`, compteurs (objets, octets), état (`active`, `deleting`) | (propriétaire, clé) unique |
| `calendar_view` | vue d'une personne : nom, couleur, ordre, transparence, alarmes par défaut, propriétés inconnues (`FLEXIBLE`, bornées) | (identité, agenda) unique |
| `calendar_access` **(relation)** | identité, rôle ou organisation → agenda ; niveau `freebusy`, `read`, `respond`, `write`, `manage` | (`in`, `out`) unique ; `out` |
| `calendar_object` | agenda, nom de ressource, `uid`, type, `seq`, ETag, `schedule_tag`, taille, première et dernière occurrence, récurrence, transparence, statut, confidentialité | (agenda, nom) unique ; (agenda, uid) unique ; (agenda, seq) ; (agenda, première) ; (agenda, dernière) |
| `calendar_body` | même identifiant que la fiche : texte chiffré, clé scellée | — |
| `calendar_tombstone` | agenda, nom, `seq` de la suppression | (agenda, seq) ; (agenda, nom) unique ; date |
| `calendar_participant` **(relation, lot 18)** | objet → identité interne : rôle, réponse, statut d'envoi | `out` ; (`in`, `out`) unique |
| `calendar_message` (lot 18) | boîte d'arrivée : message iTIP chiffré | (identité, seq) |
| `calendar_feed` (20) | abonnement : empreinte de l'adresse, agenda, niveau, échéance | empreinte unique |
| `calendar_settings` | réglages de l'installation et des organisations | — |

### 6.2. `lyxal_contacts`

`contacts_book`, `contacts_view`, `contacts_access` (relation), `contacts_card`, `contacts_body`,
`contacts_tombstone`, 
`contacts_settings`. Une carte projette : nom affiché, organisation, adresses électroniques, sorte
(personne, groupe) ; **ni téléphone, ni adresse postale, ni naissance, ni note** hors du texte
chiffré.

### 6.3. Cycle d'une écriture

1. Rust lit le texte dans les bornes, calcule les projections, chiffre.
2. `fn::calendar_object_put` : entrées par `lyxal_core`, droit, précondition d'ETag, composant
   accepté, `UID`, quota ; numéro suivant de l'agenda ; fiche, corps, pierre tombale effacée si le
   nom renaît ; compteurs ; événement. **Une seule transaction.**
3. Rust rend `201` ou `204` avec l'ETag.

Le numéro est pris en modifiant la ligne de l'agenda : deux écritures simultanées dans le même
agenda se suivent, l'une est rejouée. C'est voulu : c'est ce qui garantit qu'un numéro plus petit
n'apparaît jamais après un plus grand (§7, séquences). L'hôte met en file les écritures d'un même
agenda dans le nœud, comme la remise du courrier, pour réduire les rejeux.

### 6.4. ETag et jeton

* **ETag** : `"<epoch>-<seq>"`, opaque, fort, sans empreinte du contenu (une empreinte publique
  laisserait reconnaître deux événements identiques et demanderait un calcul de plus).
* **Jeton** : `urn:lyxal:dav:<agenda>:<epoch>:<seq>`. `getctag` vaut la même chose.
* **`epoch`** est tiré au sort à la création et **changé après une restauration** de la base : sans
  lui, une base revenue en arrière réutiliserait des numéros déjà connus des téléphones, qui
  manqueraient des modifications sans le savoir (§9.4).
* Jeton plus ancien que `floor` (pierres tombales purgées) : synchronisation complète demandée.

---

## 7. Possibilités SurrealDB évaluées

Essais du 25 décembre 2026 sur `surreal` **3.3.4** (binaire de `PATH`), requêtes HTTP locales,
machine de 4 cœurs **partagée avec une autre suite d'essais** : les ordres de grandeur comptent,
pas la dernière milliseconde. Bases en mémoire, RocksDB et SurrealKV ; TiKV non essayé. Scripts
jetables, non versés ; le banc définitif est écrit au lot 16.
Mesures : médiane / p95.

### 7.1. Mesures

| Essai | mémoire | RocksDB | SurrealKV |
| :--- | -: | -: | -: |
| Un mois dans un agenda de 20 000 objets (642 trouvés), deux index combinés d'office | 22 / 31 ms | 26 / 35 ms | 20 / 28 ms |
| Même requête forcée sur l'index « dernière occurrence » ; « première » | 42 ; 127 ms | 46 ; 135 ms | 34 ; 105 ms |
| Un mois dans un agenda de 250 objets | 1,4 / 1,9 ms | 1,9 / 2,7 ms | 1,2 / 2,1 ms |
| Lecture groupée de 100 par `name IN [...]` | **154 / 176 ms** | **171 / 211 ms** | **131 / 146 ms** |
| Même lecture, 100 égalités dans une seule requête (`map`) | 7,9 / 10,7 ms | 10,8 / 23 ms | 6,7 / 9,2 ms |
| 8 clients écrivent dans le même agenda | 502 /s, 894 rejeux pour 800 écritures | 240 /s, 1 730 rejeux | 477 /s, 910 rejeux |
| 8 clients, agendas distincts | 1 195 /s, 0 rejeu | 858 /s, 0 | 1 119 /s, 0 |
| Suppression en cascade d'un agenda de 20 000 objets | 2,7 s | **19,5 s** | 3,0 s |

| Essai complémentaire | mémoire | RocksDB |
| :--- | -: | -: |
| 100 changements depuis un jeton (agenda de 20 000), index (agenda, `seq`) et pierres tombales | 1,7 / 2,3 ms | 1,7 / 2,2 ms |
| Aucun changement | 0,7 / 1,0 ms | 0,9 / 1,3 ms |
| Page de 1 000 d'une première synchronisation | 5,5 / 6,5 ms | 5,3 / 8,4 ms |
| Lecture groupée de 100 ; de 1 000 (fiche puis corps à part) | 7,1 / 11 ; 81 / 113 ms | 10,5 / 15 ; 97 / 113 ms |
| Lecture groupée de 100 par identifiant composé `[agenda, nom]` | 2,5 / 4,0 ms | 2,8 / 3,4 ms |
| Écriture d'un objet (cinq index, corps à part, sans droits ni contrôles ni événement) | 1,4 / 1,8 ms | 2,3 / 5,0 ms |

Texte de 8 Ko, 20 000 objets, en mémoire : liste entière en 250 ms si le texte est dans la fiche,
101 ms s'il est à part ; un mois 19 contre 13 ms ; lecture groupée 10,7 contre 8,4 ms. À 1,5 Ko,
les deux formes se valent. **Le corps est rangé à part.**

### 7.2. Décision par possibilité

| Possibilité | Proposition | Preuve et raison |
| :--- | :--- | :--- |
| **Tables de relation, partages** | **utilisées** (AG5) | même coût qu'un lien (droit sur un agenda : 0,9 contre 0,8 ms ; agendas partagés avec moi : 1,2 ms des deux côtés ; 20 000 partages) ; et en plus : extrémité absente refusée (`ENFORCED`), arêtes supprimées avec l'agenda sans code, trois sortes de bénéficiaires dans une seule table |
| **Tables de relation, participants** | **utilisées pour les identités internes, lot 18** | « événements où je suis invité » : 1,1 ms par relation (0,6 ms en parcours `<-`), 1,1 ms par tableau indexé avec l'organisation en tête, 9,3 ms par tableau indexé seul (l'index n'est pas pris) ; écriture de 20 participants : 2,4 contre 1,2 ms ; la relation porte la réponse et le statut de chacun. Les personnes extérieures restent dans le texte chiffré |
| **Parcours de graphe** | utilisé pour groupes de contacts et droits par rôle | profondeur 1 ou 2, bornée |
| **`CHANGEFEED` / `SHOW CHANGES`** | **non retenu** pour la synchronisation (AG4) | essayé : interdit dans une fonction et en sous-requête, `SINCE` refuse un paramètre, pas de filtre par agenda ; `LIMIT` 100 par défaut et 1 000 au plus ; refusé à une session d'utilisateur (`Not enough permissions`), donc hors de nos droits ; une suppression ne porte que l'identifiant, sauf `INCLUDE ORIGINAL` qui recopie le texte supprimé ; durée réglée par table, pas par organisation |
| **Requêtes en direct (`LIVE`)** | **modèle prévu pour** ; pas d'usage par CalDAV | aucun logiciel CalDAV ne garde de connexion ouverte (WebDAV-Push hors périmètre). Essayé au nom d'un utilisateur : il reçoit ses agendas et ceux partagés par relation, pas les autres ; plus rien après le retrait du partage ; notification en 41 ms. Le futur webmail et JMAP écouteront `calendar_collection.seq` |
| **Séquences (`DEFINE SEQUENCE`)** | **non retenues** (AG4) | essayé : une transaction lente prend 5, une rapide prend 6 et devient visible **avant** ; un téléphone synchronisé à 6 ne verrait jamais 5. Une transaction annulée laisse un trou. Le compteur de l'agenda n'a pas ce défaut (1 200 écritures dont 800 simultanées, 1 200 numéros sans trou) |
| **Vues calculées** (`AS SELECT … GROUP BY`) | non retenues pour les compteurs | exactes après modification et suppression, mais la ligne de l'agenda est déjà réécrite à chaque écriture : le compteur y est gratuit et lu avec le jeton. À reprendre pour les statistiques d'administration |
| **Index `COUNT`** | non retenu | compteurs déjà sur l'agenda |
| **Index composés et uniques** | **utilisés** | le planificateur combine seul les index « première » et « dernière » (`BitmapAnd`) ; un index unique accepte plusieurs `NONE` (essayé) ; `IN` sur le second champ d'un index composé parcourt tout l'agenda : interdit dans ce module |
| **Identifiants composés** `[agenda, nom]` | non retenus pour la fiche (AG7) | lecture groupée trois fois plus rapide, mais `MOVE` et le changement de nom recréeraient la fiche, ses relations et son corps ; et le nom, qui contient souvent une adresse, passerait dans les événements et le journal |
| **Plein texte (`FULLTEXT`)** | **utilisé** pour la complétion des contacts (AG8) | analyseur sans accents ni casse, débuts de mots de 2 à 12 lettres : « elo » trouve « Élodie » ; 3,2 / 8,3 ms sur 20 000 fiches ; un filtre `string::contains` sur un seul carnet de 400 fiches coûte 2,5 / 6,3 ms : le gain vient avec les grands carnets et l'annuaire |
| **Recherche vectorielle (`HNSW`)** | non retenue | aucun usage : pas de similarité dans un agenda ou un carnet |
| **`REFERENCE … ON DELETE CASCADE`** | **utilisé** pour corps, vues, pierres ; **suppression d'un agenda par étapes** | 19,5 s pour 20 000 objets sur RocksDB en une transaction : l'agenda passe à `deleting` (invisible aussitôt), puis une tâche efface 500 objets à la fois |
| **`DEFINE EVENT`** | **utilisé** : gardes, compteurs, pierres tombales, publication par `fn::event_publish` | même forme que `lyxal_mail` |
| **Permissions par table et par champ** | **utilisées** | règle légère par fiche (propriétaire ou agenda accessible) ; `calendar_body` lisible seulement au nom du titulaire ou d'un lecteur, jamais d'un administrateur |
| **`DEFINE ACCESS`** | non retenu | sessions de `lyxal_auth` |
| **Transactions** | **utilisées** | fiche, corps, numéro, compteurs, pierre tombale et événement ensemble |
| **Champs `VALUE`, `COMPUTED`** | utilisés | `updated_at` ; ETag calculé depuis `epoch` et `seq` |
| **`FLEXIBLE`** | utilisé, borné | propriétés DAV inconnues d'une vue (`PROPPATCH`) : 64 au plus, 16 Kio au total |
| **Occurrences rangées une par une** | non retenues (AG6) | série sans fin impossible à ranger ; une modification réécrirait des centaines de lignes |

---

## 8. Droits et partage

* **Connexion** : HTTP Basic avec un mot de passe d'application limité au protocole `dav` (P8).
  Permissions nouvelles, enregistrées avec `app_password: true` : `calendar.access`,
  `contacts.access`. Permissions d'administration : `calendar.manage`, `contacts.manage` (réglages,
  quotas, reprise d'un agenda d'une personne partie ; **jamais la lecture d'un contenu**).
  Compte de service : `calendar.worker`, `contacts.worker`.
* **Contrôle unique** : `fn::calendar_can` et `fn::contacts_can`, appelés une fois par fonction
  publique, sur le modèle de `fn::mail_can`.
* **Niveaux** (AG9) :

| Niveau | Voir occupé / libre | Lire | Répondre pour soi | Écrire | Partager |
| :--- | :-: | :-: | :-: | :-: | :-: |
| `freebusy` | oui | — | — | — | — |
| `read` | oui | oui | — | — | — |
| `respond` | oui | oui | oui | — | — |
| `write` | oui | oui | oui | oui | — |
| `manage` | oui | oui | oui | oui | oui |
| propriétaire | oui | oui | oui | oui | oui, et supprimer |

* Un droit reçu par plusieurs voies (personne, rôle, organisation) : le plus élevé.
* Les droits sont rendus en `current-user-privilege-set` ; un `ACL` envoyé par un logiciel est
  refusé (`403`) : le partage passe par les fonctions publiques et l'extension de partage Apple
  (17b).
* **Événements privés** (AG10) : à un lecteur sans droit d'écriture, `CLASS:PRIVATE` ou
  `CONFIDENTIAL` est rendu comme « Occupé », dates seules.
* **Propriétés par personne** : nom, couleur, ordre et alarmes par défaut sont propres à chacun ;
  un lecteur ne change jamais ceux du propriétaire (défaut corrigé dans Stalwart).
* Agenda invisible : `404`, pas `403`. Écriture filtrée par les permissions :
  `CALENDAR_WRITE_FORBIDDEN`, jamais un succès.

---

## 9. Sécurité, données personnelles, quota, sauvegarde

### 9.1. Chiffrement au repos (niveau A, C7)

Recommandation AG3 : **une `StreamKey` par objet**, scellée par `FileKeys` de `lyxal_secrets`
(usage « fichiers »), texte chiffré par `StreamEncryptor`, rangé en `bytes` dans `calendar_body`.
C'est la règle existante « une clé par fichier », sans extension. Coût connu : 2,5 ms par
scellement, lecture servie par le cache de l'hôte. Le texte ne passe pas par `lyxal_storage` : une
ouverture y demande deux appels par fichier (200 contenus en 7 s, mesure du lot 11), trop pour une
lecture groupée ; et la base reste seule à sauvegarder.

Restent lisibles en base : dates, récurrence, transparence, statut, confidentialité, `UID`, nom de
ressource ; pour un contact : nom, organisation, adresses électroniques (AG8), comme l'enveloppe
d'un message du courrier. Titre, lieu, description, participants extérieurs, téléphones, adresses,
notes : chiffrés seulement.

### 9.2. Événements et journal

| Événement | Contenu |
| :--- | :--- |
| `calendar.collection.created`, `.updated`, `.deleted` | identifiants, organisation |
| `calendar.object.changed` | agenda, objet, `created` / `updated` / `deleted`, `seq` |
| `calendar.access.changed` | agenda, bénéficiaire (identifiant), niveau |
| `calendar.schedule.received`, `.failed` (18) | message, objet, méthode iTIP, raison de l'échec d'un courrier |
| `contacts.book.*`, `contacts.card.changed`, `contacts.access.changed` | idem |

**Jamais** : titre, lieu, adresse, `UID`, nom de ressource (il reprend souvent l'`UID`, parfois une
adresse), adresse IP. Le journal de l'hôte écrit le modèle de la route
(`/dav/{org}/calendars/{id}/{cal}/{res}`), pas l'adresse demandée. Les mesures n'ont ni
organisation ni identité.

### 9.3. Données personnelles

* Les participants et les contacts sont des **tiers** : leurs données ne servent à rien d'autre,
  ne sortent pas vers un autre module et ne sont pas envoyées à un service extérieur.
* Export : `.ics` et `.vcf` par agenda et par carnet, au nom de la personne.
* Effacement : suppression par étapes, corps d'abord (la clé scellée part avec lui) ; pierres
  tombales sans titre, purgées à 90 jours (AG12).
* Personne supprimée : ses agendas suivent le choix de l'administrateur, transfert ou effacement
  (AG13).
* Annuaire : seules les personnes de l'organisation, nom et adresse, si l'organisation l'active.

### 9.4. Sauvegarde

Tout est dans SurrealDB ; il faut la base **et** la clé maîtresse de `lyxal_secrets`, du même
moment. Procédure de restauration : hôte arrêté, base restaurée, `fn::calendar_sync_reset` et
`fn::contacts_sync_reset` (changent `epoch`), hôte démarré ; chaque logiciel refait une
synchronisation complète. Une modification faite après la sauvegarde et déjà partie du téléphone est
perdue ; elle n'est jamais écrasée en silence, car les anciens ETag ne correspondent plus. Essayé
au 16e pour les agendas, sur un export relu dans une base neuve. L'export de SurrealDB se prend
sans les accès (`--accesses false`), dont il masque les clés : la base refuserait de le relire.

**Rotation de la clé « fichiers »** : une ancienne clé n'est détruite que lorsque tous les modules
utilisateurs déclarés (`secrets_key_user`) l'ont libérée (AG14, fait) ; `lyxal_calendar` se déclare,
rescelle ses corps et libère l'ancienne clé en 16b.

### 9.5. Quotas et limites (AG11)

| Limite | Valeur proposée | Où |
| :--- | -: | :--- |
| Taille d'un objet ; d'une carte | 1 Mio ; 1 Mio | annoncée (`max-resource-size`) |
| Objets par agenda ; cartes par carnet | 20 000 ; 20 000 | SurrealQL |
| Agendas ; carnets par personne | 100 ; 50 | SurrealQL |
| Volume par personne, agendas et contacts | 1 Gio | SurrealQL |
| Participants par événement | 200 | annoncée |
| Corps d'une requête XML | 1 Mio | hôte |
| Adresses d'un multiget | 5 000, réponse en flux | hôte |
| Période d'une expansion ou d'une disponibilité | 366 jours | moteur |
| Occurrences par objet ; par requête | 3 000 ; 50 000 cumulées | moteur, budget de calcul en plus |
| Requêtes par compte | 600 par minute, 8 à la fois | hôte |

Dépassement de volume : `507` ; d'un nombre : `403` et la précondition CalDAV correspondante.
L'expansion cumulée est bornée par requête et non par objet : c'est la leçon de CVE-2025-59045 et
du correctif suivant de Stalwart sur les disponibilités.

---

## 10. Hôte HTTP

* **Écoute propre** `[dav]` en HTTPS, supervisée comme celle de la politique MTA-STS, distincte du
  port de santé (AG15). Derrière un répartiteur : en-tête PROXY des réseaux déclarés seulement.
* **HTTPS obligatoire** ; en HTTP clair, `/.well-known` redirige vers HTTPS et toute autre adresse
  répond `403` sans demander le mot de passe.
* **Session** : les logiciels renvoient le mot de passe à chaque requête et un iPhone en envoie des
  dizaines d'affilée. `lyxal_auth` garde déjà en mémoire les mots de passe vérifiés et recontrôle la
  session à chaque usage : une révocation prend effet à la requête suivante (AG17). La connexion
  commune à tous les protocoles est dans l'hôte (`login.rs`).
* **Réponses** `207` écrites en flux, mémoire réservée sur le budget du nœud, délais, compression.
* **Découverte** : SRV `_caldavs._tcp`, `_carddavs._tcp` et TXT `path=/dav/` déclarés à
  `lyxal_infra` par `lyxal_mail`, qui seul connaît les domaines, quand l'hôte
  sert le service ; publication à la main sinon.
* **Méthodes** : `OPTIONS`, `GET`, `HEAD`, `PUT`, `DELETE`, `PROPFIND`, `PROPPATCH`, `REPORT`,
  `MKCALENDAR`, `MKCOL`, `COPY`, `MOVE`, `POST` (boîte de départ). `LOCK` et `UNLOCK` : `405`, et
  la classe 2 n'est pas annoncée (AG18) ; aucun des logiciels lus ne verrouille.
* **Profil Apple** (`.mobileconfig`) : aucun : non signé, l'appareil
  l'afficherait comme non vérifié. À reprendre, signé, si le CTO le veut (besoin cryptographique, §11.3).

---

## 11. Contenu exigé par `AGENTS.md` §3

### 11.1. Fonctions de `lyxal_core`

Vérifié dans `crates/lyxal_core/functions` (490 fonctions).

**Réutilisées** : `fn::validation_fields_execute`, `fn::validation_object_execute`,
`fn::validation_checks_report` (import par lots seulement, sur décision du CTO),
`fn::validation_record`, `_enum`, `_integer`, `_boolean`, `_datetime`, `_time_range`,
`_display_name`, `_email`, `_max_length`, `_max_serialized_length`, `_array_length`,
`_array_of_strings`, `_array_of_records`, `_object_keys`, `_timezone`, `_hexadecimal`,
`_language_code`, `_idempotency_key`, `_optional_string` ; `fn::sanitize_email`,
`fn::sanitize_remove_control_chars`, `fn::sanitize_safe_filename` (export) ;
`fn::utils_engine_*` par le moteur.

**Manquantes, signalées** (AG19) ; les deux premières ajoutées au lot 16 :

| Besoin | État du Core | Proposition |
| :--- | :--- | :--- |
| couleur `#RRGGBB` ou `#RRGGBBAA` | aucune fonction | `fn::validation_color`, utile aussi aux étiquettes et au futur webmail |
| nom d'un membre de collection (un segment d'adresse décodé, 1 à 255 octets, ni `/`, ni caractère de contrôle, ni `.` ou `..`) | `_filename`, `_slug`, `_storage_path` ne conviennent pas : `@`, espaces et accents sont légitimes | `fn::validation_path_segment` |
| fuseau **existant** | `fn::validation_timezone` contrôle la forme `Zone/Ville`, pas l'existence | contrôle en Rust par `jiff` avant l'appel ; rien au Core |

Fonctions dont le nom peut tromper : `fn::sanitize_calendar` arrondit une date ; elle n'a pas de
rapport avec un agenda.

### 11.2. Fonctions SurrealQL nouvelles

Signature `($params: object)`, retour `fn::result_ok` / `fn::error_result`, `COMMENT`, moins de 300
lignes. Types Rust `XxxParams` / `XxxResult`, un `store.call_fn` chacune.

| Lot | Fonctions |
| :- | :--- |
| 16 | `fn::calendar_collection_create`, `_get`, `_list`, `_update`, `_delete`, `_transfer` ; `fn::calendar_view_update` ; `fn::calendar_object_put`, `_get_many`, `_query`, `_delete`, `_move` ; `fn::calendar_changes` ; `fn::calendar_settings_get`, `_set` ; `fn::calendar_purge`, `fn::calendar_sync_reset` (système) |
| 17 | `fn::calendar_access_grant`, `_revoke`, `_list` ; `fn::calendar_busy_candidates` ; `fn::calendar_feed_create`, `_revoke`, `_open` |
| 18 | `fn::calendar_schedule_apply`, `fn::calendar_inbox_list`, `_ack` ; `fn::calendar_participant_set` |
| 19 | `fn::contacts_book_*`, `fn::contacts_card_put`, `_get_many`, `_list`, `_delete`, `_move`, `fn::contacts_changes`, `fn::contacts_complete`, `fn::contacts_settings_*`, `fn::contacts_purge`, `fn::contacts_sync_reset` |

Internes : `fn::calendar_can`, `fn::contacts_can`, règles de lecture par fiche.

### 11.3. Besoins cryptographiques : signalés, non tranchés

| Besoin | Lot | État |
| :--- | :-: | :--- |
| Chiffrement des textes | 16b | **couvert** par `StreamKey` et `FileKeys` (AG3) |
| Clé par agenda et scellement `enc:v2` de petits objets, si le scellement par objet se révèle trop lent à l'import | 16b | demanderait d'ouvrir `lyxal_secrets` à une clé de données par collection ; à décider sur mesure |
| Scellement groupé de clés (`FileKeys::seal_many`) | 16b | `lyxal_secrets`, pas de primitive nouvelle ; utile à l'import |
| HMAC du cache de session, de l'adresse d'abonnement | 15b, 20 | couvert |
| Signature d'un profil Apple (CMS / PKCS#7) | 15d | **absent** de `lyxal_crypto` ; aucun profil en attendant |
| SHA-1 (UUID de version 5) dans la conversion JSCalendar de Stalwart | 20 | **absent**, non repris au lot 14 ; à traiter au lot 20 |
| Signature des invitations (S/MIME) | — | non demandé |

### 11.4. Codes d'erreur (master data, fr et en)

* `CALENDAR_INVALID_PARAMETERS`, `_PERMISSION_DENIED`, `_WRITE_FORBIDDEN`, `_NOT_FOUND`,
  `_OBJECT_NOT_FOUND`, `_KEY_EXISTS`, `_NAME_EXISTS`, `_UID_CONFLICT`, `_ETAG_MISMATCH`,
  `_COMPONENT_NOT_SUPPORTED`, `_OBJECT_TOO_LARGE`, `_OBJECT_LIMIT`, `_COLLECTION_LIMIT`,
  `_QUOTA_EXCEEDED`, `_SYNC_TOKEN_EXPIRED`, `_DELETING`, `_CONTENT_UNAVAILABLE`,
  `_ACCESS_INVALID`, `_ATTENDEE_LIMIT`, `_ORGANIZER_MISMATCH`, `_SCHEDULE_REFUSED`,
  `_FEED_NOT_FOUND`.
* `CONTACTS_*` : mêmes causes pour carnets et cartes.
* `GROUPWARE_DAV_*` : `BAD_REQUEST`, `UNAUTHORIZED`, `RATE_LIMITED`, `TOO_LARGE`, `UNAVAILABLE`.

Vers le client, l'hôte rend le statut HTTP et la précondition normalisée (`no-uid-conflict`,
`valid-calendar-data`, `max-resource-size`…), sans code interne ni détail. `lyxal_dav` n'a pas de
code : des classes, que chaque appelant traduit.

---

## 12. Planification (lot 18) : règles fixées d'avance

* **Interne d'abord** (18b) : un invité de la même organisation reçoit l'événement dans son agenda
  par défaut, statut « à répondre ». Entre organisations de la même installation : par le courrier,
  comme pour un inconnu, pour ne pas révéler qui est hébergé ici.
* **Courrier sortant** (18c) : `multipart/alternative` avec la partie `text/calendar; method=…`
  (Stalwart a dû corriger une partie placée ailleurs) et la pièce `invite.ics`, texte simple traduit par `lyxal_i18n`,
  expéditeur = l'adresse de l'organisateur, contrôlée par `lyxal_mail`.
* **Courrier entrant** (18d) : une `REPLY` n'est appliquée que si l'expéditeur vérifié (DMARC
  réussi) est bien l'invité, si l'`UID` existe dans un agenda de l'organisateur et si `SEQUENCE`
  n'est pas dépassée ; une `REQUEST` ou une `CANCEL` seulement si l'expéditeur est l'organisateur.
  Sinon rien ne change et le message reste dans la boîte.
* **Une invitation reçue d'un inconnu n'est pas ajoutée seule à l'agenda** (AG20) : c'est la voie
  du courrier indésirable d'agenda. Un correspondant connu l'est, en « provisoire ».
* **Contre-proposition** (18e) : montrée à l'organisateur dans sa boîte d'arrivée, jamais appliquée seule.
* `SCHEDULE-AGENT=CLIENT` respecté : Outlook envoie alors lui-même et le serveur se tait.
* Une même invitation traitée deux fois ne change rien (livraison au moins une fois).
* La lecture d'un message se fait dans un handler de `mail.message.received`, qui regarde d'abord
  la structure rangée en base et n'ouvre que les messages portant `text/calendar`.
* Bornes : 200 invités, 1 000 invitations par personne et par jour, une vague regroupée par
  événement.

---

## 13. Non vérifié, écarts, sources lues

### 13.1. Écarts au programme et aux documents

| N° | Écart |
| :-: | :--- |
| Y1 | Le programme donne « M » au lot 14. Les parties utiles de `calcard` font environ 18 000 lignes : c'est un XL, d'où cinq sous-lots |
| Y2 | `crates/lyxal_dav/README.md` place le XML au lot 15. Le lecteur borné passe au 14d (il est indépendant et se teste avec le reste) ; la grammaire DAV reste au 15 |
| Y3 | L'étude proposait un journal des changements ajouté à chaque écriture ; remplacé par un numéro sur la fiche et des pierres tombales : pas de table qui grossit, une ligne par ressource |
| Y4 | L'étude rangeait participants et résumé en clair ; ils sont dans le texte chiffré |
| Y5 | Ordre 19 avant 17 et 18 (AG1), à reporter dans `ROADMAP_NOYAU.md` après validation |

### 13.2. Ce qui n'est pas vérifié

* **Aucun logiciel réel n'a été connecté.** Les comportements viennent de code public et de
  documents ; ceux d'Apple surtout de la documentation de sabre/dav, ancienne. iOS et macOS
  actuels : à enregistrer aux essais réels du lot 15.
* **eM Client** : seulement ses pages d'aide ; ses requêtes, sa synchronisation et ses invitations
  sont inconnues.
* **Outlook** sans greffon ne parle pas CalDAV ; le nouvel Outlook et ses greffons : non étudiés.
* Mesures faites sans droits, contrôles, événements ni chiffrement, sur une machine occupée ; TiKV
  jamais essayé. Le coût réel de `fn::calendar_object_put` sera plus élevé (`fn::mail_can` : 0,4 ms
  environ, `fn::event_publish` et le scellement en plus).
* `LIVE` essayé avec un seul abonné ; la charge de centaines d'abonnés ne l'est pas.
* Aucune compilation : les tailles et les dépendances viennent de la lecture.

### 13.3. Sources lues le 24 et 25 décembre 2026

* RFC consultées : 2426, 2445, 3253, 3744, 4791, 4918, 5397, 5545, 5546, 5689, 5995, 6047, 6321, 6350, 6352,
  6578, 6638, 6764, 6868, 7230, 7265, 7529, 7809, 7953, 7986, 8607, 9073, 9074, 9253, 9651, 9670
  (`rfc-editor.org`).
* Stalwart `3adead9`, RustiCal `0698bb6`, sabre/dav `be1d58d` (registre `SOURCES.md`).
* Lus pour les comportements : DAVx5 `9abee8a`, dav4jvm `7bf393f`, synctools `cb4f75f`, Radicale
  `79de095`, Xandikos `6870372`, documentation de sabre.io `a1027f2`, `sabre-io/vobject` `07b55f4`,
  `python-caldav` `3f75271` (`compatibility_hints.py`), CalDav Synchronizer `c7bb231`, CalDAVTester
  `bed21e5`, KDAV `df42b72`, Evolution Data Server `6d84f59`, Nextcloud `982c59e`, sources de
  Thunderbird (`calendar/providers/caldav`, `addrbook`).
* Pages : `manual.davx5.com/technical_information`, `caldavsynchronizer.org/documentation`,
  aide de Fastmail et d'Infomaniak pour eM Client, documentation 10.0 d'eM Client, schémas Apple
  `com.apple.caldav.account` et `com.apple.carddav.account`.

### 13.4. Risques

| Risque | Effet | Parade |
| :--- | :--- | :--- |
| Comportement réel d'Apple différent des documents | agendas vides ou doublés | enregistrement des requêtes dès le 15d sur appareils réels ; règles R1 à R22 rejouées |
| Récurrences malveillantes | nœud bloqué | fenêtre, budget cumulé par requête, calcul hors de la boucle asynchrone (lot 14) |
| Perte d'une propriété inconnue | données abîmées chez l'utilisateur | texte rendu à l'octet près ; édition ciblée |
| Rotation de clé qui détruit une clé encore utile | agendas illisibles | AG14 avant 16b |
| Restauration de base | modifications manquées | `epoch` |
| Usurpation d'une réponse ou d'une annulation | réunion modifiée par un tiers | §12 |
| Partage trop large ou annuaire exposé | fuite interne | niveaux, masquage, recherche bornée |
| Agenda de service très écrit | rejeux | file par agenda dans le nœud ; mesuré à 240 écritures par seconde sans elle |
| Lot 18 plus long que prévu | retard | service complet sans lui après 17c |
| Écriture groupée par un import | charge | import par lots de 100, tâche supervisée |

---

## 14. Décisions — validées par le CTO le 2026-12-25 (délégation), recommandations telles quelles ; besoins cryptographiques du §11.3 non tranchés

| N° | Question | Recommandation |
| :- | :--- | :--- |
| **AG1** | Ordre des lots | 14, 15, 16, **19**, 17, 18 |
| **AG2** | Texte reçu | conservé et rendu à l'octet près ; toute modification du serveur est une édition ciblée |
| **AG3** | Chiffrement | une `StreamKey` par objet scellée par `FileKeys`, texte dans SurrealDB (pas `lyxal_storage`) |
| **AG4** | Synchronisation | compteur par agenda, numéro sur la fiche, pierres tombales ; ni `CHANGEFEED` ni `SEQUENCE` |
| **AG5** | `TYPE RELATION` pour `calendar_access`, `contacts_access`, puis `calendar_participant` (arbitrage exigé par l'audit des relations) | oui : même vitesse, intégrité tenue par la base. Groupes de contacts : pas de relation, un groupe arrive souvent avant ses membres ; la fiche garde leurs `UID` (lot 19) |
| **AG6** | Occurrences | développées par fenêtre à la lecture ; bornes seules rangées |
| **AG7** | Identifiant des fiches | opaque ; nom de ressource en champ indexé |
| **AG8** | Nom, organisation et adresses électroniques d'un contact lisibles en base pour la complétion en plein texte | oui, comme l'enveloppe du courrier. Autre choix : jetons opaques du lot 9, plus discrets, sans plein texte natif |
| **AG9** | Niveaux de partage | cinq (`freebusy`, `read`, `respond`, `write`, `manage`) vers personne, rôle, organisation |
| **AG10** | Événements privés dans un agenda partagé | « Occupé » pour qui n'écrit pas |
| **AG11** | Limites du §9.5 | telles quelles, réglables par organisation sous le plafond de l'installation |
| **AG12** | Conservation des pierres tombales | 90 jours, puis synchronisation complète demandée |
| **AG13** | Départ d'une personne | ses agendas gardés 30 jours, transfert possible par `calendar.manage` sans lecture |
| **AG14** | Rotation de la clé « fichiers » | registre des utilisateurs de `FileKeys` dans `lyxal_secrets`, sur son propre plan, avant 16b — **fait** (`secrets_key_user`, `fn::secrets_tenant_key_release`) |
| **AG15** | Port | écoute HTTPS propre `[dav]`, 443 en production ; un même nom peut servir la politique MTA-STS |
| **AG16** | Rappels | laissés aux appareils ; envoi par `lyxal_notification` en option au lot 20, par événement et sans dépendance |
| **AG17** | Cache de session | celui de `lyxal_auth`, session recontrôlée à chaque requête ; révocation immédiate |
| **AG18** | Verrous WebDAV | non offerts |
| **AG19** | Extensions du Core | `fn::validation_color` et `fn::validation_path_segment`, sur accord explicite ; sinon `fn::validation_regex` avec un motif unique par module en attendant |
| **AG20** | Invitation d'un inconnu | laissée dans la boîte, jamais ajoutée seule à l'agenda |

### 14.1. Sous-lot 14e : décisions hors plan, **validées par le CTO le 2026-12-26 (délégation)**

| N° | Sujet | Choix fait |
| :- | :--- | :--- |
| **HE1** | Durée vide (`TRIGGER:P` d'Outlook) | lue comme une durée nulle et signalée ; elle faisait perdre l'alarme |
| **HE2** | `TZID` qui nomme un décalage (`UTC-04:00`, `GMT+0530`) | décalage fixe (`ZoneOrigin::Offset`) ; avant, fuseau de l'agenda |
| **HE3** | `VTIMEZONE` avec un numéro d'Exchange | la définition l'emporte sur le numéro, ambigu (2 : Lisbonne ou Sarajevo). Un nom IANA ou de Windows l'emporte toujours sur la définition (FA6) |
| **HE4** | Adresse d'une carte écrite `http\://` (Google) | échappements retirés à la lecture et dans une carte convertie ; texte reçu inchangé |
| **HE5** | Écarts avec sabre/vobject | gardés quand la norme donne raison à `lyxal_dav` ; liste et raisons dans `tests/vobject.rs` |
| **HE6** | Fenêtre dont un bord tombe au milieu d'une seconde | comparée exactement, avant comme après 1970 |
| **HE7** | Budget | une date exclue, ou calculée hors de la fenêtre, coûte cinq unités de plus : une requête hostile tenait un cœur 0,4 s ; tout le corpus tient encore dans un seul budget |
| **HE8** | Fuzzing | quinze minutes par cible au lieu d'une heure ; l'heure complète est au lot 21 |

### 14.2. Lot 19 : complément, **validé par le CTO le 2026-12-29 (délégation)**

| N° | Sujet | Choix fait |
| :- | :--- | :--- |
| **HE9** | « Ma fiche » d'Apple (`me-card`), propriété du dossier rangée avec un carnet | `fn::contacts_home_property_set({ name, value, book })`, résultat `{ changed }` ; Rust `HomePropertyParams`, `HomePropertySet`. Une transaction pour tous les carnets de la personne ; deux réglages simultanés se heurtent et sont rejoués. Entrées par `fn::validation_fields_execute` ; codes existants `CONTACTS_INVALID_PARAMETERS`, `CONTACTS_NOT_FOUND`, `CONTACTS_PERMISSION_DENIED`, `CONTACTS_WRITE_FORBIDDEN` ; aucun besoin nouveau du Core ni de cryptographie. SurrealDB : transaction de la fonction utilisée ; index unique non retenu (la propriété est un élément d'une liste) |

---

## 15. Checklist (§13 des standards)

* [x] Responsabilités et couches fixées (§3) ; aucune dépendance circulaire.
* [x] `lyxal_core` lu : validation, sanitize, security, utils ; manques signalés (§11.1).
* [x] Signatures, retours, `COMMENT`, écriture vérifiée prévus ; bancs `tests/*.test.surql` par lot.
* [x] Possibilités SurrealDB évaluées, essayées sur 3.3.4 (§7).
* [x] Rust : `Params` / `Result`, `store.call_fn`, aucun appel HTTP sortant dans ces lots.
* [x] Codes d'erreur préfixés, master data prévue (§11.4).
* [x] Événements par `fn::event_publish`, sans donnée personnelle ; consommateur de courrier idempotent.
* [x] `lyxal_crypto` seul ; besoins signalés (§11.3).
* [x] Zéro dette : une migration par module, versions `0.y.z`.
* [x] Décisions AG1 à AG20 validées par le CTO le 2026-12-25 (délégation).
