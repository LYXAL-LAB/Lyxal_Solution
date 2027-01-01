# Lot 18 — Invitations : corrections

Le lot 18 est fusionné et décrit par le [`README.md`](README.md). Reste ici ce que livre cette branche.

## Corrections : propositions qui reviennent, ou retirées à tort

**Validé par le CTO le 2026-12-30 (délégation).**

* **Une proposition refusée ou effacée revenait** quand `mail.message.received` était relivré, ou que Sieve avait
  rangé le courrier dans deux dossiers : seule la ligne de `calendar_message`, supprimée, disait qu'on l'avait vu.
  Table nouvelle `calendar_message_receipt` : même identifiant, organisation et date seulement, écrite dans la
  transaction du message. Purgée au même âge (30 jours), après les messages ; effacée avec l'organisation ; lue
  et écrite par la session système seule ; aucun texte, donc rien à resceller. Elle vaut pour toutes les méthodes.
* **Changer une date retirait les propositions des autres dates.** `Changes::rescheduled` (`lyxal_dav`) nomme, pour
  chaque invité, les occurrences touchées ; `settles` les porte jusqu'à `fn::calendar_proposals_close`.

| Décision | Choix |
| :--- | :--- |
| Vider la ligne de `calendar_message` au lieu d'un reçu | non : une ligne sans texte contredit ses contrôles, et chaque lecture devrait l'écarter |
| Proposition pour la réunion entière, une seule occurrence change | reste ouverte |
| Occurrence décrite à part sans changer d'heure (lieu, titre) | ses propositions restent |
| Début, durée, fuseau ou règle de la série, `RANGE=THISANDFUTURE`, invité ôté de la série, plus de 100 occurrences à la fois | toute la réunion : toutes les propositions de l'invité |

Fonctions touchées : `fn::calendar_mail_receive` (reçu), `fn::calendar_proposals_close`,
`fn::calendar_settle_check`, `fn::calendar_object_put` (`settles`), `fn::calendar_purge` (reçus).

# Lot 20 — Agendas et contacts : abonnement `.ics`, import, rappels, JMAP

Plan détaillé, étude en lecture seule du 2026-12-30. **Validé par le CTO le 2026-12-30 (délégation)**, décisions D1 à D16
telles que recommandées (§10). D8 : seulement après une mesure qui montre que la règle ordinaire est trop lente.

* Base lue : `pr348` (`886ed4154`), plus le lot 12 en cours (`de5849c26`, 12a à 12c). `cal` = `crates/lyxal_calendar`,
  `con` = `crates/lyxal_contacts`, `dav` = `crates/lyxal_dav`, `ml` = `crates/lyxal_mail`,
  `mp` = `crates/lyxal_mail_proto`, `gw` = `apps/lyxal-groupware`.
* « (estim.) » : estimation. « À vérifier » : non constaté. « Mesuré » : essayé le jour même sur
  `surreal` 3.3.4 en mémoire, ou écrit dans un README du dépôt.
* Cadre : `docs/14-roadmap/PLAN_AGENDAS_CONTACTS.md` (AG1 à AG16) et `implementation_plan.md` l. 301.

## 1. Ce que le lot apporte, et dans quel ordre

### 1.1 Pour une personne

1. **« Je veux voir mon agenda Lyxal dans un autre logiciel. »** Elle crée une adresse secrète, la colle
   ailleurs, et la coupe quand elle veut.
2. **« J'arrive avec mes anciens agendas et contacts. »** Elle remet un fichier `.ics` ou `.vcf` ; tout
   arrive dans l'agenda choisi, sans doublon et **sans qu'aucun invité ne reçoive de message**.
3. **« Prévenez-moi, même si mon téléphone n'est pas réglé. »** Elle allume les rappels d'un agenda ;
   ils arrivent par les canaux qu'elle a choisis dans les notifications.
4. **« Mon futur webmail montre courrier, agendas et contacts ensemble. »** C'est JMAP : une seule
   connexion, un seul état, les mêmes données que CalDAV et CardDAV.

### 1.2 Ce que les logiciels réels utilisent
| Constat | Preuve |
| :--- | :--- |
| iPhone, macOS, DAVx5, Thunderbird, Outlook (CalDav Synchronizer), eM Client, Evolution, KDE passent par CalDAV et CardDAV, **déjà servis** | plan d'ensemble §4 |
| Aucun logiciel courant trouvé qui exige JMAP pour les agendas ou les contacts | recherche web du 2026-12-30 ; absence de preuve, pas preuve d'absence |
| Stalwart juge le support des clients « encore émergent » ; Mailtemi et OpenCloud en développement | billet `stalw.art/blog/jmap-collaboration/` (non daté) |
| `jmaplib` (Python) couvre agendas et contacts, testé par ses auteurs contre Fastmail, Stalwart, Cyrus | page du paquet (à vérifier à l'usage) |

| Norme | État relevé le 2026-12-30 |
| :--- | :--- |
| JMAP pour les contacts | **RFC 9610, publiée** ; JSContact RFC 9553, conversion vCard RFC 9555 : publiées |
| JMAP pour les agendas | **brouillon -36** (2 déc. 2026), en file d'édition RFC : approuvé, non publié |
| JSCalendar 2.0 (`jscalendarbis`) | **brouillon -25**, attend l'accord du directeur de zone ; remplace la RFC 8984, **incompatible** (`recurrenceRule` au singulier, `organizerCalendarAddress`) |
| Conversion iCalendar ↔ JSCalendar | **brouillon -33** (24 déc. 2026), même état |
| JMAP pour les tâches | brouillon -07, simple document de travail |
| Partage JMAP (Principals) | RFC 9670, publiée |

Le programme cite la RFC 8984 : **il faut viser JSCalendar 2.0**, sur lequel JMAP Calendars -36 s'appuie.

### 1.3 Ordre proposé
* **D'abord** (utile tout de suite, sans le lot 12) : adresse `.ics`, import, rappels.
* **Ensuite** : contacts JMAP (RFC publiée, petits), puis agendas JMAP, avec le webmail pour premier client.
* **Repoussé hors du lot** : tâches JMAP (brouillon jeune ; les tâches restent servies par CalDAV),
  abonnement à un agenda extérieur (la feuille de route de `cal` le met après le programme),
  `Principal/set`, agenda des anniversaires (cycle contacts → agendas).

## 2. Existant réutilisable et place du noyau JMAP

### 2.1 Ce qui existe
| Besoin | Existant |
| :--- | :--- |
| Lire et éditer un texte ligne par ligne | `dav/src/ical/{parse,write,merge}.rs`, `dav/src/vcard/{parse,convert}.rs`, `Vcard::apply` |
| Découper un fichier par UID | `split_by_uid`, `dav/src/ical/split.rs:40` ; rendu par morceau l. 168 |
| Lire un vieux `.vcf` (2.1, jeux de caractères) | `parse_vcards_import`, `dav/src/vcard/parse.rs:33` |
| Trouver les alarmes d'une fenêtre | `expand_alarms`, `dav/src/recur/alarms.rs:64` (répétitions comprises, 3 000 au plus, `complete` ; acquittées et annulées rendues : à l'appelant de trier) |
| Savoir qu'un objet a une alarme | `has_alarm`, `dav/src/ical/projection.rs:41` |
| Masquer en « Occupé » | `cal/src/privacy.rs` |
| Ranger un objet sans prévenir personne | `fn::calendar_object_put` : `messages` facultatif, `scheduling` faux par défaut (`cal/functions/calendar_object.surql:45`) |
| `SCHEDULE-AGENT` déjà lu | `dav/src/itip/view.rs:354` |
| Changements d'un agenda, d'un carnet | `fn::calendar_changes`, `fn::contacts_changes` |
| Invitations d'une écriture | `cal/src/schedule/outgoing.rs`, moteur `dav/src/itip/` |
| Complétion et recherche de contacts | index plein texte `contacts_card_search` |
| Appel d'une adresse choisie par une personne | `Destination::UserChosen`, `crates/lyxal_outbound/src/destination.rs:169` |
| Consommateur d'événement à secret scellé | `crates/lyxal_notification/src/consumer.rs:36` (abonnements), l. 446 et suivantes (remise) |
| Écoute HTTPS, connexion, limites | `gw/src/dav/`, `gw/src/login.rs` ; JMAP : `gw/src/jmap/` (lot 12) |

**Manques constatés**

* `calendar_tombstone` et `contacts_tombstone` ne gardent que le **nom**, pas l'identifiant de l'objet :
  JMAP ne pourrait pas dire quel objet a disparu.
* Rien ne distingue « créé » de « modifié » depuis un numéro.
* Un UID est unique **par agenda** (et par carnet), alors que JMAP le veut unique **par compte**.
* `Limits` de `lyxal_dav` borne un texte à 1 Mio et 2 000 composants (`dav/src/limits.rs:38-42`) : un
  fichier d'import demande ses propres bornes.

### 2.2 Où mettre le noyau JMAP

Aujourd'hui : syntaxe dans `mp/src/jmap/core/` (≈ 4 600 lignes, aucun type du courrier), registre dans
`ml/src/jmap/service.rs` (569 lignes : `JmapService`, `JmapScope`, `Meter`, `JmapServer`). Ce registre ne
tient au courrier que par `MemoryReservation` (`ml/src/net/memory.rs`).

`lyxal_contacts` ne dépend pas de `lyxal_mail` et ne doit pas en dépendre. Trois possibilités :

| Voie | Pour | Contre |
| :--- | :--- | :--- |
| **A. Crate commun `lyxal_jmap`** | propriétaire unique, aucun cycle, sert à trois modules | déplace du code que le lot 12 modifie |
| B. Rester dans `lyxal_mail`, les contacts en dépendent | aucun déplacement | couplage contacts → courrier interdit par §5.2 ; la syntaxe du courrier entre dans les contacts |
| C. Les méthodes d'agendas et de contacts dans l'hôte | aucun crate | logique de module dans l'hôte, interdit |

**Recommandé : A.** `crates/lyxal_jmap` reçoit `core/`, le registre et la réserve de mémoire.

```text
lyxal_surreal   lyxal_crypto
        ▲          ▲
        └─ lyxal_jmap ─┐            (aucun module, aucune table, aucun code d'erreur)
              ▲        │
   lyxal_mail_proto    │      lyxal_dav (conversions JSCalendar, JSContact)
              ▲        │         ▲
          lyxal_mail ──┤   lyxal_contacts ── lyxal_jmap
              ▲        │         
        lyxal_calendar ┘      hôte lyxal-groupware : inscrit les trois services
```

* **Aucun cycle** : `lyxal_jmap` ne connaît que `lyxal_surreal` et `lyxal_crypto` (`blake3_hex`).
* **Licence** : ce noyau est écrit pour Lyxal d'après les RFC (`mp/SOURCES.md` §17), donc une licence
  permissive serait possible. Le garder **AGPL-3.0-only** est plus simple ; seul l'hôte AGPL s'en sert.
  `check_agpl_isolation.py` reste vert dans les deux cas (à vérifier à l'extraction).
* **Coordination** : extraction en un seul commit mécanique, entre deux sous-lots du lot 12, faite par
  l'agent du lot 12 ou après sa pause. Les fuzz `jmap_*` suivent.
* **Changements du registre** : un service peut ouvrir **plusieurs comptes** (ceux qui m'ont partagé
  quelque chose) ; aujourd'hui `open` n'en rend qu'un et deux services de même identifiant s'écrasent.
  Le compte d'une personne est commun aux trois services : les capacités y sont fusionnées.
* La porte JMAP exige la seule permission du courrier : elle doit accepter `calendar.access` **ou**
  `contacts.access`, chaque service vérifiant la sienne.

## 3. Contrats

### 3.1 Règles communes
* Signature `fn::<module>_<nom>($params: object)`, entrées par `fn::validation_fields_execute(…, "reject")`,
  retour `fn::result_ok` / `fn::error_result`, `COMMENT`, écriture principale vérifiée.
* `language` partout ; `person` réservé à la session système, comme aujourd'hui.
* « Propriétaire » : propriétaire de l'agenda, ou niveau `manage`.
* Schémas réécrits en place (régime pré-production), appelants mis à jour dans le même changement.

### 3.2 Tables et champs nouveaux
| Table | Contenu | Clés |
| :--- | :--- | :--- |
| `calendar_feed` | `tenant`, `collection`, `created_by`, `label` (1 à 64), `digest`, `level` (`busy`, `details`), `expires_at`, `revoked_at`, `last_read_on` (jour), `created_at` | `digest` unique ; `collection` |
| `calendar_alarm` | `tenant`, `collection`, `object`, `due_at`, `locked_until`, `generation`, `attempts` ; même clé que l'objet | `due_at` ; `collection` |
| `calendar_import` / `contacts_import` | `tenant`, `identity`, cible, `state` (`running`, `done`, `interrupted`, `failed`), compteurs, `issues` (100 au plus : rang et code), `options`, `heartbeat_at`, dates | `(identity, created_at)` |
| `calendar_notice` (20j) | avis JMAP « un autre a changé cet événement » : `identity`, `object`, `kind`, `by`, texte chiffré, `seq`, date | `(identity, seq)` |

| Champ | Table | Rôle |
| :--- | :--- | :--- |
| `reminders` (`none`, `on`) | `calendar_view` | rappels voulus par cette personne pour cet agenda, `none` par défaut |
| `object` / `card`, `create_seq` | tombales des deux modules | dire quel objet a disparu, et s'il était connu du client |
| `create_seq` | `calendar_object`, `contacts_card` | numéro d'arrivée **dans l'agenda actuel** : créé ou modifié |
| `draft` | `calendar_object` | événement JMAP non encore envoyé (`isDraft`) |
| `feed_level` (`none`, `busy`, `details`) | `calendar_settings` | ce que l'organisation accepte de laisser sortir |
| `reminders_allowed` | `calendar_settings` | rappels permis dans l'organisation |

Toutes ces tables : `SELECT` au seul propriétaire de la ligne (ou `NONE`), écritures gardées par les
fonctions et événements de garde, comme les tables actuelles. `digest` jamais rendu.

### 3.3 Adresse d'abonnement (`lyxal_calendar`)
| Fonction | Paramètres → données | Droit |
| :--- | :--- | :--- |
| `fn::calendar_feed_create` | `{ calendar, label, level, digest, expires_at?, person }` → `{ feed, label, level, expires_at }` | session système au nom d'un propriétaire (le jeton est tiré en Rust) |
| `fn::calendar_feed_list` | `{ calendar }` → `{ items: [{ feed, label, level, expires_at, last_read_on, created_at }] }` | propriétaire |
| `fn::calendar_feed_revoke` | `{ feed }` → `{ revoked: true }` | propriétaire, ou `calendar.manage` de l'organisation |
| `fn::calendar_feed_open` | `{ digest }` → `{ feed, calendar, person, name, level, epoch, seq }` | session système |
| `fn::calendar_feed_audit` | `{ tenant, limit, after }` → adresses actives (agenda, niveau, date ; **sans titre d'événement ni adresse**) | `calendar.manage` |

Erreurs nouvelles : `CALENDAR_FEED_NOT_FOUND` (inconnue, échue, révoquée, agenda supprimé ou niveau
désormais interdit : **une seule réponse**), `CALENDAR_FEED_LIMIT` (10 par agenda),
`CALENDAR_FEED_LEVEL_FORBIDDEN`.

### 3.4 Rappels (`lyxal_calendar`)
| Fonction | Paramètres → données | Droit |
| :--- | :--- | :--- |
| `fn::calendar_reminders_set` | `{ calendar, enabled }` → `{ calendar, enabled }` | toute personne qui lit les titres de l'agenda |
| `fn::calendar_alarm_claim` | `{ limit ≤ 100, lease }` → `{ items: [{ object, calendar, generation, due_at, content, sealed_key, people: [{ identity, level }] }] }` | session système |
| `fn::calendar_alarm_commit` | `{ object, generation, next_due?, fired: [{ identity, occurrence, trigger, … , secret }] }` → `{ published }` | session système ; publie les événements **et** avance l'échéance dans la même transaction |
| `fn::calendar_alarm_fail` | `{ object, generation, code }` → `{ attempts, next_try }` | session système |

`fn::calendar_object_put` reçoit de plus `alarm_at` facultatif : l'échéance s'écrit avec l'objet, dans la
même transaction ; absent, la ligne disparaît. Erreurs : `CALENDAR_REMINDERS_DISABLED`,
`CALENDAR_ALARM_STALE` (génération dépassée).

### 3.5 Import
| Fonction | Paramètres → données | Droit |
| :--- | :--- | :--- |
| `fn::calendar_object_put_many` | `{ calendar, items (1 à 100, comme `_put` sans `messages`), on_duplicate: "skip" \| "replace", person }` → `{ created, replaced, unchanged, skipped, refused: [{ index, code }] }` | session système au nom d'une personne qui écrit |
| `fn::contacts_card_put_many` | idem avec `book` | idem |
| `fn::calendar_import_open`, `_progress`, `_close`, `_get` et `fn::contacts_import_*` | suivi : compteurs, rangs et codes, jamais de contenu | système ; `_get` : l'auteur |

`refused` par élément, le reste du lot est gardé ; limite d'agenda ou quota atteint : arrêt net, dit
dans le rapport. Erreurs : `*_IMPORT_NOT_FOUND`, `*_IMPORT_BUSY` (un seul en cours par personne),
`*_IMPORT_TOO_LARGE`, `*_IMPORT_UNREADABLE`.

### 3.6 Synchronisation JMAP
| Fonction | Paramètres → données |
| :--- | :--- |
| `fn::calendar_account_state` | `{ owner, person }` → `[{ calendar, epoch, seq, floor }]` des agendas visibles de ce compte |
| `fn::calendar_account_changes` | `{ owner, since: [{ calendar, epoch, seq }], limit ≤ 500, person }` → `{ created, updated, destroyed, state, more }` (identifiants) |
| `fn::calendar_event_get_many` | `{ objects (1 à 500), content, max_bytes, person }` → comme `_object_get_many`, par identifiant |
| `fn::calendar_event_list` | `{ owner, calendars?, from?, until?, uid?, after, limit, person }` → fiches (identifiants et projections) |
| `fn::contacts_account_state`, `_account_changes`, `fn::contacts_contact_get_many`, `_contact_list` | mêmes formes ; `_list` avec `text`, `name`, `email` sur l'index existant |
| `fn::calendar_notice_list`, `_dismiss` (20j) | avis de changement faits par autrui |

Écritures : les fonctions actuelles (`_object_put`, `_delete`, `_move`, `_collection_*`, `_card_*`,
`_book_*`, `_access_*`). **Aucune règle d'écriture nouvelle pour JMAP**, sauf `CALENDAR_UID_EXISTS`
({ object }) quand `unique_uid: true` est demandé par la voie JMAP.

**État d'un compte sans écriture nouvelle.** Les numéros sont par agenda. Un compteur par personne
serait une ligne chaude écrite à chaque enregistrement. Proposé : l'état JMAP est un texte opaque qui
porte, pour chaque agenda, une clé courte et son numéro (environ 12 octets par agenda ; 3 agendas : une
cinquantaine de caractères, 100 agendas : 1,6 Kio (estim.)). Règles :

* agenda absent de l'état → ses objets sont « créés » ;
* agenda disparu, époque changée ou numéro sous `floor` → `cannotCalculateChanges` ;
* objet passé d'un agenda à l'autre du même compte → « modifié » (même identifiant, d'où le champ
  `object` des tombales) ; vers un autre compte → « supprimé » ici, « créé » là-bas ;
* pages : la borne haute est gardée dans l'état intermédiaire, comme au lot 12.

### 3.7 Rust
| Où | Quoi |
| :--- | :--- |
| `dav/src/jscontact/`, `dav/src/jscalendar/` | conversions pures : `card_to_json`, `card_patch`, `event_to_json`, `event_patch` ; budget et bornes ; erreurs sans donnée |
| `cal/src/feed.rs` | `CalendarFeeds { create, open, render }` : jeton, empreinte, texte rendu |
| `cal/src/import.rs`, `con/src/import.rs` | lecture hors boucle asynchrone, lots de 100, suivi |
| `cal/src/reminder.rs` | `CalendarReminderWorker` : `LyxalWorker` `lyxal_calendar:calendar.reminders` |
| `cal/src/jmap/`, `con/src/jmap/` | `CalendarJmap`, `ContactsJmap` : `impl JmapService` |
| `gw/src/feed.rs`, `gw/src/import.rs` | routes ; `gw/src/services.rs` inscrit les services |
| `crates/lyxal_notification/src/consumer.rs` | consommateur de `calendar.alarm.due` |

Chaque appel SurrealQL garde son enveloppe d'une ligne avec `XxxParams` et `XxxResult` nommés.

**Routes** (hôte `lyxal-groupware`, `lyxal-server` ne liant aucun crate AGPL) :

| Route | Identité |
| :--- | :--- |
| `GET`, `HEAD /feeds/<jeton>.ics` | aucune : l'adresse est le secret |
| `POST /api/v1/calendars/<agenda>/feeds` → `{ url }` rendue une fois | session d'utilisateur |
| `POST /api/v1/calendars/<agenda>/import`, `POST /api/v1/contacts/<carnet>/import` → `202 { import }` | mot de passe d'application, puis session |
| `GET /api/v1/imports/<id>` | idem |

L'écoute n'accepte aujourd'hui que l'authentification Basic. **Créer une adresse publique ne doit pas être permis à
un simple mot de passe d'application** : l'adresse survivrait à sa révocation. L'accès par jeton de
session (`Bearer`) est donc un préalable du 20a ; `lyxal_auth` sait vérifier une session, l'hôte ne
l'accepte pas encore (taille à vérifier).

### 3.8 Événements
| Événement | Contenu |
| :--- | :--- |
| `calendar.alarm.due` | `alarm_id`, `identity`, `tenant`, `calendar_id`, `object_id`, `occurrence`, `trigger_at`, `starts_at`, `all_day`, `timezone`, `expires_at`, `secret` (`enc:v2` : titre, lieu) |
| `calendar.feed.created`, `.revoked` | `feed_id`, `collection_id`, `tenant`, `level`, `actor` |
| `calendar.import.finished`, `contacts.import.finished` | identifiants et compteurs |

Pendant un import, `calendar.object.changed` part toujours, un par objet : le `ChangeHub` et les sessions
en direct doivent regrouper (à mesurer). `lyxal_calendar` ne nomme jamais `lyxal_notification`.

## 4. Conversions : ne rien perdre
**Règle : le texte iCalendar ou vCard rangé reste la seule vérité** (AG2). JSON est calculé à la lecture ;
une écriture JMAP devient des **éditions ciblées** des lignes touchées. Une ligne que le JSON ne sait pas
dire n'est donc jamais réécrite, même si le client l'ignore.

### 4.1 Ce qui n'a pas d'équivalent direct
| iCalendar → JSCalendar | Traitement |
| :--- | :--- |
| `X-…`, `VALARM` inhabituels, sous-composants inconnus | propriété `iCalendar` (`properties`, `components`, format jCal), rendue **seulement si demandée** (brouillon -36 §5.7) |
| paramètres inconnus d'une ligne convertie | `iCalendar.convertedProperties` |
| `VTIMEZONE` de nom non IANA (Outlook) | zone résolue par `ZoneResolver` ; bloc d'origine gardé dans le texte ; sans nom IANA trouvé : dates en `Etc/UTC`, figées si l'événement se répète (§15.3) |
| `RDATE` de type `PERIOD` | occurrence rendue dans `recurrenceOverrides`, avec sa durée |
| plusieurs `RRULE`, `EXRULE` | première règle dans `recurrenceRule`, les autres dans `iCalendar.properties` ; dates figées, le reste modifiable (§15.3) |
| `RANGE=THISANDFUTURE` | exception rendue pour sa seule date ; dates figées, le reste modifiable (§15.3) |
| `VTODO`, `VJOURNAL` | absents de `CalendarEvent`, comptés nulle part ; toujours servis par CalDAV |
| texte illisible | l'événement est rendu avec ses seules dates connues de la base, en lecture seule |

| JSCalendar → iCalendar | Traitement |
| :--- | :--- |
| propriété JSON sans équivalent | ligne `JSPROP;JSPTR=…`, identifiants d'éléments en `JSID` |
| dates entières | `showWithoutTime` ↔ `VALUE=DATE` |
| `utcStart`, `utcEnd` | traduits à l'écriture, jamais rangés |
| participants | `ATTENDEE` édité ligne par ligne, paramètres inconnus gardés |

| vCard ↔ JSContact (RFC 9555) | Traitement |
| :--- | :--- |
| propriétés et paramètres inconnus | `vCardProps`, `vCardParams` |
| propriété JSON inconnue | `JSPROP` ; identité d'élément : `PROP-ID` |
| cartes 3.0, groupes Apple (`item1.X-ABLabel`) | étiquette lue comme `label` ; lignes gardées |
| photo | `blobId` ; demande le téléversement (12e) pour l'écriture |
| cartes 2.1 | converties par `Vcard::render` avant toute édition, déjà le cas |

### 4.2 Identifiants d'éléments : pas de SHA-1

Le plan d'ensemble (§11.3) signalait un besoin de SHA-1 pour les UUID de version 5. Lecture faite :
le brouillon de conversion -33 §2.1.4 dit que ces méthodes **ne sont pas obligatoires** ; il demande
seulement des clés valides et de préférence stables. La RFC 9555 prend `PROP-ID`.

Proposé : `JSID` ou `PROP-ID` s'il existe ; sinon une clé tirée de la valeur de la ligne (adresse d'un
participant, `UID` d'une alarme…) par `lyxal_crypto::blake3`, tronquée à 16 caractères, avec un rang en
cas d'égalité. Même texte, mêmes clés. **Aucune extension de `lyxal_crypto`.** Ces clés ne sont pas
écrites dans le texte tant que le client ne modifie pas l'élément.

### 4.3 Preuve demandée
* `texte → JSON → édition vide → texte` : **identique à l'octet** sur tout le corpus de `lyxal_dav`.
* Modifier un titre : seules `SUMMARY`, `SEQUENCE`, `DTSTAMP`, `LAST-MODIFIED` changent.
* `JSON → texte → JSON` égal sur les exemples des normes.
* Fuzz des quatre conversions.

**Porter Stalwart ou écrire ?** `calcard/src/jscalendar` compte environ 11 500 lignes et `jscontact` 8 100, sur son
propre modèle d'objets, avec reconstruction complète du texte et `sha1`. Notre modèle est l'édition par
ligne. Recommandé : **écrire**, en reprenant ses tableaux de correspondance et ses essais (option
AGPL-3.0-only de sa double licence, `SOURCES.md` à jour). Taille : 4 000 à 5 500 lignes (estim.).

## 5. Les quatre services

### 5.1 Adresse `.ics` secrète
* **Jeton** : 32 octets d'`OsRng`, base64url (43 caractères). La base ne garde que l'empreinte BLAKE3 :
  256 bits de hasard rendent une clé HMAC inutile, et une rotation de clé ne casse aucune adresse.
* **Montrée une seule fois.** Perdue : on en crée une autre et on coupe l'ancienne.
* **Ce qui sort**

| Niveau | Contenu |
| :--- | :--- |
| `busy` (par défaut) | « Occupé », dates, récurrence ; événements transparents et annulés omis |
| `details` | titre, dates, lieu, description, statut ; **jamais** participants, organisateur, pièces jointes, alarmes, catégories, lignes `X-…` |

  Un événement `PRIVATE` ou `CONFIDENTIAL` reste « Occupé » dans les deux niveaux. L'interface prévient
  qu'une description peut contenir un lien de visioconférence. Tâches et notes : jamais. L'`UID` rendu
  est une valeur dérivée (empreinte de l'adresse et de l'UID) : l'UID réel sert à répondre à une invitation.
* **Fenêtre** : ce qui touche les 90 derniers jours et les 400 prochains ; série entière si elle touche la
  fenêtre ; 5 000 objets et 10 Mio au plus, la fin la plus lointaine coupée et comptée dans les mesures.
* **Fraîcheur** : `ETag` tiré de (`epoch`, `seq`, niveau, jour). Rien n'a changé : `304` sans lire un seul
  texte. `REFRESH-INTERVAL` d'une heure ; `Cache-Control: private, no-cache`, `Referrer-Policy: no-referrer`,
  `X-Robots-Tag: noindex`.
* **Débit** : par adresse 30 lectures entières et 600 demandes par heure (`429` et `Retry-After`) ; par
  réseau, un compteur d'échecs qui freine les essais au hasard. Limites par nœud.
* **Mauvaise adresse** : `404` identique dans tous les cas ; **jeton jamais journalisé** (le journal
  écrit `/feeds/…`), ni dans les erreurs, les mesures ou les événements.
* **Coupure** : immédiate à la révocation, au transfert de l'agenda, au départ du propriétaire, à sa
  suppression, ou quand l'organisation resserre `feed_level`. Aucun cache de contenu : seule la lecture en
  cours se termine.
* Un agenda extérieur en abonnement : **non prévu ici** (§10, D5).

### 5.2 Import `.ics` et `.vcf`
| Borne | Valeur proposée |
| :--- | :--- |
| Fichier | 20 Mio, lu en flux dans une mémoire réservée ; aucune archive ZIP |
| Éléments | 10 000 par fichier, et les limites de l'agenda ou du carnet |
| Un élément | limite de l'organisation (1 Mio) ; au-delà, refusé seul |
| Lots | 100 éléments par transaction |
| En même temps | un par personne, deux par nœud |

* Lecture par `parse_calendar` et `parse_vcards_import` avec des `Limits` propres à l'import, hors de la
  boucle asynchrone ; `split_by_uid` fait un objet par UID, série et exceptions ensemble.
* **Déroulé** : `202`, puis travail dans un worker supervisé du nœud (`LyxalWorker`, `JoinSet`), fichier en
  mémoire seulement, **jamais rangé**. Hôte arrêté : le suivi passe à `interrupted` et la personne remet
  le fichier ; ce qui est déjà là est reconnu. Simple, et aucun fichier personnel ne traîne.
* **Aucune invitation, jamais.** Trois protections :
  1. l'import n'a pas de paramètre `messages` ;
  2. `METHOD` est retiré ; un fichier `CANCEL` ou `REPLY` est refusé avec une explication ;
  3. `SCHEDULE-AGENT=NONE` est posé sur `ORGANIZER` et chaque `ATTENDEE` : une modification **plus tard**
     n'écrit pas non plus aux invités. Sans elle, corriger une vieille réunion importée préviendrait
     tout le monde.
* **Doublons**

| Cas | Par défaut | Au choix |
| :--- | :--- | :--- |
| même UID dans l'agenda visé, même texte | inchangé | — |
| même UID, texte différent | gardé tel quel, compté | remplacer |
| même UID dans un autre agenda de la personne | ignoré, compté | importer si ce n'est pas une réunion |
| pas d'UID | UID tiré du contenu (`blake3`) : remettre le fichier ne double rien | — |
| fiche sans UID commun, mais même nom **et** même e-mail | importée et signalée | ignorer |

* **Alarmes gardées**, mais les rappels Lyxal restent éteints tant que la personne ne les allume pas ;
  une alarme passée ne sonne jamais.
* **Rapport** : compteurs et 100 rangs au plus avec leur code. Jamais de titre ni de nom, ni en base, ni au journal.
* L'événement et la fiche d'un fichier ne sont jamais ouverts : aucune adresse distante (`PHOTO`,
  `ATTACH`, `URL`) n'est appelée.

### 5.3 Rappels

```text
écriture d'un objet ──► calendar_alarm.due_at (même transaction)
worker (bail court) ──► lit le texte, choisit les occurrences et les personnes
fn::calendar_alarm_commit ──► calendar.alarm.due + échéance suivante (même transaction)
lyxal_event ──► lyxal_notification (autre hôte, sans lien Cargo) ──► canaux et heures calmes de la personne
```

* **Éteints par défaut, agenda par agenda, pour chaque personne** : le téléphone sonne déjà, et un double
  rappel fait couper les deux. Chez un agenda partagé, chacun choisit pour soi, et reçoit seulement ce
  que son niveau lui laisse voir.
* **Pourquoi un worker et pas `lyxal_scheduler`** : une planification par événement ferait des dizaines
  de milliers de lignes ; une tâche à la minute donnerait jusqu'à 60 s de retard. Le worker se réveille à
  la prochaine échéance connue, 30 s au plus tard, et plusieurs nœuds se partagent par bail et génération.
* **Titre et lieu** : scellés dans `secret`, comme les messages de `lyxal_auth` ; jamais en clair dans
  `event_outbox`. Suppose la même clé applicative sur les deux hôtes (à vérifier). Le consommateur les descelle pour
  le contexte de l'événement, puis les rescelle dans `notification_run`.
* **Une seule fois par personne** : `idempotency_key = alarme, occurrence, instant, identité`.
* **Écartés** : occurrence annulée, invitation refusée, alarme `ACKNOWLEDGED`, événement déjà terminé,
  retard de plus de 24 h. Reprise après un arrêt : un seul rappel par événement.
* **`ACTION:EMAIL`** : traité comme les autres quand les rappels sont allumés, vers la personne
  seulement ; les `ATTENDEE` de l'alarme sont **ignorés** (sinon n'importe quel fichier importé ferait
  écrire à des tiers).
* **Bornes** : 60 rappels par heure et 300 par jour et par personne ; répétitions limitées à 5 par alarme ;
  alarmes plus fréquentes que toutes les 5 minutes regroupées. À l'heure pile, les envois sont étalés sur
  les 30 secondes **précédentes** (brouillon -36 §9.3.3).
* **Langue et heure** : phrases dans `lyxal_i18n` ; heure écrite dans le fuseau de la personne.
* Parcours `calendar_reminder` fourni par `lyxal_notification` (seed) : fil dans l'application et push ;
  e-mail au choix.

### 5.4 JMAP
**Comptes.** Un compte par personne, commun au courrier, aux agendas et aux contacts ; plus un compte par
personne qui m'a partagé quelque chose de non masqué (`isPersonal: false`). Mélanger les agendas partagés
au mien casserait la règle d'unicité : une réunion à laquelle mon collègue et moi sommes invités a le
même UID chez nous deux. Agendas de l'organisation sans propriétaire présent : compte de l'organisation.

**Contacts (RFC 9610)** : `AddressBook/get, changes, set`, `ContactCard/get, changes, query, queryChanges,
set, copy`. `maxAddressBooksPerCard` = 1. Filtres `text`, `name`, `email`, `uid`, `inAddressBook`, `kind`,
dates, sur la base ; `phone`, `address`, `note`… sont chiffrés : lecture bornée des textes, puis
`unsupportedFilter` au-delà. Annuaire de l'organisation : non exposé en V1.

**Agendas (brouillon -36)** : `Calendar/get, changes, set`, `CalendarEvent/get, changes, query,
queryChanges, set, copy`, `ParticipantIdentity/get, changes, set`, `CalendarEventNotification/*`, puis
`CalendarAlert`.

| Point du brouillon | Traitement proposé |
| :--- | :--- |
| occurrences développées (`expandRecurrences`) | identifiant composé (objet et occurrence), jamais rangé ni vu dans `changes` ; 1 an de fenêtre et 3 000 occurrences au plus |
| UID unique par compte | exigé à l'écriture JMAP (`alreadyExists` avec `existingId`) ; un doublon venu de CalDAV reste visible, les deux objets sont rendus. **Écart déclaré** : l'interdire casserait `COPY` et les imports |
| `sendSchedulingMessages`, faux par défaut | faux : rangé sans prévenir ; vrai : même moteur iTIP que CalDAV. L'objet garde la dernière version **envoyée**, sinon le prochain enregistrement CalDAV comparerait à une version jamais reçue |
| réponse à une invitation | REPLY par le même chemin ; Stalwart a corrigé un oubli ici (CHANGELOG l. 74) : cas d'essai |
| supprimer un agenda | aucun message aux invités, comme le brouillon l'exige ; refus `calendarHasEvent` si non vide sans `onDestroyRemoveEvents` |
| `privacy: "secret"` | invisible aux autres : aujourd'hui toute classe autre que `PUBLIC`, `CONFIDENTIAL` comprise, donne « Occupé » (`cal/src/privacy.rs:73`) ; faire de même en JMAP serait un écart : à trancher au 20h |
| événement masqué (`Occupé`) | même règle que `privacy::show_free` (CalDAV, adresses `.ics`) : une date que le propriétaire a refusée est rendue `freeBusyStatus: "free"`, puisque sa réponse n'est plus montrée |
| niveau `freebusy` | agenda absent de JMAP en V1 ; `getAvailability` au 20j |
| `hideAttendees` | refusé en écriture en V1 (`invalidProperties`) ; le filtrage touche les requêtes, les avis et les invitations |
| alertes `email` | le serveur DOIT écrire à la personne : allumer les rappels de l'agenda lors de l'écriture JMAP d'une telle alerte, ou la refuser (§10, D11) |
| `shareWith` | `null` tant que RFC 9670 n'est pas servie (20j) |

**Capacité annoncée seulement quand tout le nécessaire est là**, et derrière un réglage de l'hôte
`[jmap] calendars`, faux par défaut tant que les brouillons ne sont pas des RFC.

**Même état que CalDAV** : mêmes fonctions d'écriture, donc mêmes numéros, mêmes pierres tombales, mêmes
quotas. Stalwart a dû corriger une tombale oubliée et des objets JMAP vides vus en CalDAV (CHANGELOG
l. 717, 888) : deux cas d'essai.

## 6. Sécurité, isolation, vie privée
| Risque | Parade |
| :--- | :--- |
| Adresse `.ics` transmise ou indexée | niveau « Occupé » par défaut, `noindex`, date du dernier usage, coupure immédiate, liste pour l'administrateur |
| Deviner une adresse | 256 bits, `404` unique, frein par réseau |
| Adresse créée par un mot de passe volé | session d'utilisateur exigée ; événement `calendar.feed.created` |
| Un délégué publie l'agenda d'un autre | réservé au propriétaire et au niveau `manage` |
| Fichier piégé (récurrence infinie, un million de lignes) | `Limits`, `Budget`, 20 Mio, échéance, tâche bloquante en mémoire réservée, fuzz existants |
| Import qui écrit à des tiers | les trois protections du §5.2, `ATTENDEE` d'alarme ignorés |
| Rappel qui dévoile un événement privé | chaque personne passe par `calendar_level` et `privacy.rs` ; titre scellé |
| Rappel après retrait d'un partage | droits relus à la réservation **et** dans la transaction de publication |
| Requête JMAP coûteuse | bornes du lot 12 (10 Mo, 16 appels, 500 objets, 30 s, `Meter`) et de la fenêtre développée |
| Confusion entre comptes JMAP | identifiant de compte résolu en base à chaque appel ; jamais cru |
| Fuite entre organisations | `tenant` dans chaque lecture ; essais croisés de deux organisations sur chaque fonction |
| Clé de tri ou de recherche en clair | aucune nouvelle donnée en clair : titres et lieux restent chiffrés |

* **Recherche dans les titres d'événements** : les textes sont chiffrés. V1 : lecture bornée de la fenêtre
  demandée (sans dates : 2 000 objets récents, puis `unsupportedFilter`). Un index à jetons opaques comme
  celui du courrier (lot 9) est possible plus tard.
* **Données de tiers** : un fichier importé peut contenir des personnes sans lien avec l'organisation ;
  elles suivent les règles des fiches (chiffrement, effacement, départ).
* **Conservation** : suivis d'import 30 jours, adresses coupées 90 jours, avis JMAP 90 jours ;
  par la maintenance existante.
* **Journal et mesures** : compteurs par issue ; ni titre, nom, adresse, UID, jeton ou IP.

## 7. Possibilités SurrealDB évaluées

Essais « mesuré » : `surreal` 3.3.4 `memory`, machine chargée, une exécution par essai : ordres de grandeur.

| Possibilité | Décision proposée |
| :--- | :--- |
| Relations `TYPE RELATION` | **utilisée** par l'existant (`calendar_access`, `contacts_access`), pour trouver les comptes partagés. Non retenue pour `calendar_feed` : une adresse n'a pas de personne à l'autre bout |
| Plein texte, vecteurs `HNSW` | plein texte **utilisé** pour les contacts (`contacts_card_search`), non retenu pour les événements : il faudrait des titres en clair. Vecteurs non retenus : aucune recherche par ressemblance |
| `LIVE SELECT` | **utilisée** par le `ChangeHub` du lot 12 pour le push JMAP (une requête par nœud). Non retenue pour les rappels : c'est l'heure qui déclenche, pas une écriture |
| `CHANGEFEED`, `SHOW CHANGES` | non retenue : aucun filtre par personne, durée de garde propre à la table, et les tombales existent déjà. Non mesurée |
| Séquences | non retenue : elles laissent des trous et ne suivent pas la transaction ; le numéro par agenda est gardé sous garde |
| Compteur par personne | non retenue : ligne chaude à chaque écriture ; l'état composé (§3.6) l'évite. Lire et condenser l'état de 100 agendas : **0,5 ms** (mesuré) |
| Vues `AS SELECT` | non retenue : 2,3 % de conflits à 20 écrivains (mesure antérieure du dépôt) |
| Champs `VALUE`, `COMPUTED` | non retenue pour l'échéance : elle vient du texte chiffré, donc de Rust. `VALUE` pour les dates de mise à jour, comme l'existant |
| Index simple | **utilisée** : `calendar_alarm.due_at` ; 100 échéances triées parmi 20 000 : **1,4 à 2,3 ms**, avec `IndexScan` ; réservées et repoussées : **4,9 ms** (mesuré) |
| Index unique | **utilisée** : `calendar_feed.digest` ; une adresse parmi 10 000 : **0,4 ms** (mesuré) |
| Index unique (propriétaire, UID) | non retenue : fonctionne (mesuré : le second est refusé, sans propriétaire pas de contrainte), mais refuserait un `COPY` CalDAV permis |
| Index composé | **utilisée** : `(collection, seq)`, `(identity, created_at)` |
| Index `COUNT` | à mesurer au 20g pour `total` de `query` ; sinon `calculateTotal` borné |
| `DEFINE EVENT` | **utilisée** : gardes et `fn::event_publish` avec `THROW` en cas d'échec |
| Permissions par table et par champ | **utilisée** : `digest` et texte fermés ; la lecture par le propriétaire reste possible |
| `DEFINE ACCESS` | non retenue pour l'adresse `.ics` : une session par lecture anonyme coûterait plus et donnerait une identité inutile |
| Transactions | **utilisée** : lots de 100, échéance avec l'objet, rappel avec sa publication |
| Objets imbriqués | **utilisée** : `issues` et `options` d'un import (100 au plus). Table séparée pour les échéances : il faut les trier |
| `FLEXIBLE` | non retenue : aucune donnée libre nouvelle ; les restes JSON vont dans le texte |

Rappels de coût du dépôt à respecter : une seule projection par page (une fonction par ligne coûte cinq
fois plus), clés d'index dans des variables simples, égalité par clé plutôt que `IN`.

## 8. Fonctions `lyxal_core` et besoins signalés
**Réutilisées** : `fn::validation_fields_execute`, `_boolean`, `_integer`, `_datetime`, `_enum`,
`_path_segment`, `_required_string`, `_array_length`, `_array_of_strings`, `_array_unique`,
`_language_code`, `_record` ; nettoyage du libellé par les primitives `sanitize` (nom exact au 20a).

| Besoin | Situation | Proposition |
| :--- | :--- | :--- |
| Lots de 100 éléments | les fermetures recopient le lot à chaque contrôle | utiliser `fn::validation_checks_report`, réservé aux fonctions du worker **sur décision du CTO** (D8) |
| Empreinte de forme fixe (64 caractères hexadécimaux) | validateur dédié non cherché à fond | à vérifier ; sinon longueur et jeu de caractères par l'existant |

| Besoin cryptographique | Situation |
| :--- | :--- |
| SHA-1, UUID de version 5 | **plus nécessaire** (§4.2) |
| Jeton, empreinte, secret d'un rappel | couverts : `OsRng`, `blake3`, `CryptoEngine::seal` avec contexte lié à l'événement |
| Scellement groupé des clés à l'import | `FileKeys::seal_many` n'existe pas ; 2,5 ms par clé, soit 25 s pour 10 000. Ce n'est pas une primitive mais un appel groupé de `lyxal_secrets`. À mesurer d'abord : des scellements en parallèle suffisent peut-être |

Le chiffrement des notifications push JMAP (Web Push) relève du 12i, déjà couvert.

## 9. Découpage, essais et mesures

### 9.1 Sous-lots
| Sous-lot | Contenu | Dépend de | Taille |
| :--- | :--- | :--- | :--- |
| **20a** | adresse `.ics` : table, fonctions, rendu, route, jeton de session sur l'hôte | rien du lot 12 | M |
| **20b** | import `.ics` et `.vcf` : lots, doublons, suivi, routes | rien du lot 12 | M |
| **20c** | rappels : échéances, worker, `calendar.alarm.due`, consommateur et parcours dans `lyxal_notification` | rien du lot 12 | L |
| **20d** | **fait** : crate `lyxal_jmap` : déplacement, plusieurs comptes par service, porte par permission | une pause du lot 12 | S |
| **20e** | conversions JSContact dans `lyxal_dav` | rien | M |
| **20f** | conversions JSCalendar 2.0 dans `lyxal_dav`, corpus, fuzz | rien (brouillons figés -25, -33) | L |
| **20g** | socle de synchronisation (tombales, `create_seq`, état) et contacts JMAP | 20d, 20e ; photos : 12e | L |
| **20h** (étapes : §17.1) | agendas JMAP en lecture : `Calendar`, `CalendarEvent`, requêtes et occurrences | 20f, 20g ; outils de requête : 12d | L |
| **20i** | agendas JMAP en écriture : éditions ciblées, invitations, réponses, `copy` | 20h | L |
| **20j** | push (`CalendarAlert`), avis de changement, `ParticipantIdentity`, partage et disponibilités (RFC 9670), réglage ouvert | 20c, 20i, 12h, 12i | L |

* **Peuvent partir maintenant : 20a, 20b, 20c, 20e, 20f**, et la partie SurrealQL du 20g (utile seule, elle
  ne touche aucun fichier du lot 12).
* 20a et 20b touchent les mêmes fichiers de `lyxal-groupware` (configuration, routes) : l'un après l'autre.
* On peut s'arrêter après 20c (valeur pour tous), après 20g (contacts), après 20i (webmail complet
  hors push et partage).
* Le coût de connexion par requête relevé au lot 12 (24 ms) doit être réglé au 12d avant de mesurer 20g.

### 9.2 Essais
| Domaine | Essais |
| :--- | :--- |
| SurrealQL | `tests/*.test.surql` : chaque fonction, chaque code, propriétaire, délégué, lecteur, étranger, autre organisation, écriture interdite |
| Adresse `.ics` | niveaux ligne par ligne, privé jamais visible, révocation, transfert, `304`, débit, jeton absent du journal ; import dans de vrais logiciels au lot 22 |
| Import | fichiers de `lyxal_dav`, remise deux fois sans doublon, arrêt au milieu, **aucune ligne dans `calendar_message`**, puis modification sans message ; exports réels au lot 22 |
| Rappels | heure d'été, série, occurrence annulée, deux nœuds, arrêt de 2 h, partage retiré, heures calmes |
| Conversions | §4.3, exemples des normes, cas du CHANGELOG de Stalwart |
| JMAP | chaque méthode, état après chaque coupure de page, écriture CalDAV vue en JMAP et l'inverse, 10 000 objets ; `jmaplib` comme client d'essai (à vérifier) |
| CI | tests du module, isolation AGPL, dépendances cryptographiques, erreurs déclarées |

### 9.3 Objectifs chiffrés

Référence du dépôt : enregistrer 68 ms, lire 19 ms, mois de 280 objets 0,27 s, export de 10 000 objets 9,7 s.

| Mesure | Objectif |
| :--- | :--- |
| Adresse `.ics`, rien de changé (`304`) | ≤ 10 ms p95 — **non prouvé** (16 à 24 ms relevées sans optimisation, machine chargée), à remesurer au 20j en version optimisée |
| Adresse `.ics`, 500 objets dans la fenêtre | ≤ 800 ms p95 |
| Import de 1 000 événements | ≤ 20 s |
| Import de 10 000 fiches | ≤ 3 min, mémoire ≤ 100 Mio |
| Enregistrement avec une alarme | + 3 ms au plus |
| Rappel : de l'échéance à l'événement publié | ≤ 5 s p95, 1 000 à la même minute — **non prouvé**, à mesurer au 20j en version optimisée (§12.6) |
| Conversion d'un événement ordinaire | ≤ 100 µs ; série de 500 exceptions ≤ 20 ms |
| `ContactCard/get` de 500 fiches | ≤ 700 ms p95 |
| `CalendarEvent/query` et `get` d'un mois (280 objets) | ≤ 400 ms p95 |
| `changes` sans changement, 50 carnets ou agendas, RocksDB | ≤ 25 ms p95 (objectif révisé, §16.8) |
| `CalendarEvent/set` d'un titre | ≤ 1,5 fois l'écriture CalDAV mesurée au même moment (objectif révisé, §17.9) |

Ces objectifs sont des cibles proposées, non des mesures.

## 10. Décisions (validées par le CTO le 2026-12-30, délégation)
| N° | Question | Recommandation | Alternative |
| :--- | :--- | :--- | :--- |
| **D1** | Quoi d'abord ? | `.ics`, import, rappels, puis contacts JMAP, puis agendas JMAP | suivre la fin du lot 12 et commencer par JMAP |
| **D2** | Noyau JMAP | crate commun `lyxal_jmap`, déplacé pendant une pause du lot 12 | rester dans `lyxal_mail`, contacts dépendant du courrier |
| **D3** | Version de JSCalendar | 2.0 (brouillon -25) et JMAP Calendars -36, réglage éteint tant que ce ne sont pas des RFC ; contacts ouverts | attendre les RFC avant de coder 20h ; ou RFC 8984, incompatible avec -36 |
| **D4** | Conversions | écrites dans `lyxal_dav` en éditions ciblées, tableaux repris de Stalwart ; clés sans SHA-1 | porter `calcard` entier, avec SHA-1 à faire entrer dans `lyxal_crypto` |
| **D5** | Abonnement à un agenda extérieur | hors du lot, comme la feuille de route | sous-lot de plus : `lyxal_outbound` en destination choisie, agenda en lecture seule, relu toutes les heures |
| **D6** | Ce que l'organisation laisse sortir en `.ics` | « Occupé » par défaut, détails ouverts par l'administrateur | détails permis d'emblée (plus commode, plus de fuites) |
| **D7** | Adresse perdue | montrée une fois, on en refait une | la garder scellée et la réafficher, comme les webhooks de `lyxal_connect` |
| **D8** | Contrôle des lots d'import | `fn::validation_checks_report` pour les deux fonctions `_put_many` | règle ordinaire, plus lente (à mesurer) |
| **D9** | Réunions importées | `SCHEDULE-AGENT=NONE` : plus jamais de message, même après une modification | ne rien poser : l'organisateur reprend la main, au risque d'écrire à d'anciens invités |
| **D10** | Rappels | éteints par défaut, par agenda et par personne ; titre et lieu scellés dans l'événement | allumés par défaut ; ou message sans titre |
| **D11** | Alarmes `EMAIL` | envoyées à la personne seule, si ses rappels sont allumés ; une alerte `email` posée par JMAP les allume pour cet agenda, et la réponse le dit | refuser ces alertes en JMAP (écart à la norme) |
| **D12** | UID en double dans un compte | refusés à l'écriture JMAP, tolérés depuis CalDAV, écart déclaré | unicité par personne partout : casse `COPY` et certains imports |
| **D13** | État JMAP | composé des numéros de chaque agenda, aucune écriture de plus | compteur par personne : état court, ligne chaude |
| **D14** | Agendas partagés en JMAP | un compte par personne qui partage | tout dans mon compte : UID en double fréquents |
| **D15** | Partage et disponibilités (RFC 9670) | au 20j, après l'écriture | dans un lot propre après le webmail |
| **D16** | Créer une adresse `.ics` | session d'utilisateur exigée, donc `Bearer` sur l'hôte dès 20a | attendre le webmail pour ouvrir la création ; ou la permettre au mot de passe d'application |

### Points incertains
* Les trois brouillons peuvent encore bouger ; JSCalendar 2.0 et la conversion n'ont pas l'accord final.
* Aucun logiciel tiers d'agendas JMAP trouvé pour les essais réels : la preuve viendra du webmail et d'une
  bibliothèque cliente.
* `Bearer` sur l'hôte : prévu avec le webmail par le lot 12 ; taille non étudiée.
* Clé applicative commune aux deux hôtes, pour le secret d'un rappel : à vérifier.
* Durées de rappel : calculées, pas mesurées.
* Grand import : un `calendar.object.changed` par objet écrit (1 000 pour 1 000), sans abonné aujourd'hui, donc aucune
  livraison. L'effet sur les sessions en direct reste à mesurer avec elles (20d et suivants).
* Le lot 20 dépend des lots 12, 18 et 19 dans le programme ; 20a à 20c, 20e et 20f s'en affranchissent (D1).

## 11. Sous-lot 20b : contrats à la réalisation

Précise les §3.5 et §5.2. Les points de ce §11 qui s'écartent des §1 à §10 ou les complètent sont rassemblés au
§11.5.

### 11.1 Déroulement

```text
POST …/import ─► connexion, place dans le nœud, droit d'écrire, corps lu en mémoire réservée
             ─► fn::*_import_open ─► 202 { import } ─► file du worker lyxal_calendar:calendar.import
worker : découpage du texte ─► par lot de 100 éléments (ou 4 Mio) :
   lecture et contrôle hors boucle ─► fn::*_import_plan (déjà là ? ailleurs ?) ─► comparaison des textes déchiffrés
   ─► scellement en parallèle ─► fn::*_put_many ─► fn::*_import_progress
             ─► fn::*_import_progress, une dernière fois : done, failed (code) ou interrupted
```

* **Un élément illisible ne fait pas échouer le fichier.** `lyxal_dav` découpe d'abord le texte, sans l'interpréter,
  (`ical::CalendarFile`, `vcard::CardFile`) ; chaque élément est ensuite lu seul avec les bornes d'un objet.
  Lire tout le fichier d'un coup aurait refusé 10 000 événements pour un seul mal fermé, et occupé plusieurs
  centaines de mégaoctets. `split_by_uid` choisit toujours les fuseaux de chaque objet.
* **Rang** : place de l'élément dans le fichier, à partir de 1 ; une série et ses exceptions comptent pour un.

### 11.2 Fonctions SurrealQL (`functions/calendar_import.surql`, `functions/contacts_import.surql`)

| Fonction | Paramètres → données | Droit |
| :--- | :--- | :--- |
| `fn::calendar_import_open` | `{ calendar, size, options: { on_duplicate, elsewhere }, person }` → `{ import }` | système, au nom d'une personne qui écrit |
| `fn::calendar_import_plan` | `{ calendar, options, items: [{ uid, size, meeting }] (1 à 100), person }` → `{ items: [{ action, object, content, sealed_key }] }` ; `action` : `create`, `replace`, `skip`, `elsewhere`, `meeting` ; le texte n'est rendu que si la taille est la même | idem |
| `fn::calendar_object_put_many` | `{ calendar, options, items (1 à 100), person }` → `{ outcomes }` : par élément, `create`, `replace`, `skip`, `elsewhere` ou le code de son refus | idem |
| `fn::calendar_import_progress` | `{ import, total, counts, issues, state, error }` (totaux depuis le début, donc rejouable ; un état autre que `running` est définitif) → `{ import }` | système |
| `fn::calendar_import_get` | `{ import }` → suivi | l'auteur |
| `fn::contacts_import_open`, `_plan`, `_progress`, `_get`, `fn::contacts_card_put_many` | mêmes formes ; `book`, option `similar` (`import`, `skip`) à la place d'`elsewhere` ; `outcomes: [{ outcome, similar }]` | idem |
| internes : `fn::calendar_import_options_check`, `_counts_check`, `_issue_check`, `_item_check`, `_target`, `_decide`, `_write` ; `fn::contacts_import_*` de mêmes noms, `fn::contacts_card_store`, `fn::contacts_card_similar` et `fn::contacts_person_check` | contrôle des entrées, droit de la personne relu à chaque lot, décision par élément (une seule fois, pour `_plan` et `_put_many`), écriture | — |

`fn::calendar_purge` et `fn::contacts_purge` gagnent l'étape `imports` : suivi sans battement depuis 2 minutes
passé à `interrupted`, suivis de plus de 30 jours effacés.

### 11.3 Codes

`CALENDAR_IMPORT_NOT_FOUND` (404), `_BUSY` (409), `_TOO_LARGE` (413), `_UNREADABLE` (422) ; de plus, au rapport :
`_METHOD` (fichier de réponse ou d'annulation), `_ITEM_INVALID` (élément illisible), `_MEETING` (réunion gérée ici,
non remplacée), `_ATTENDEES` (trop d'invités pour y poser `SCHEDULE-AGENT`). `CONTACTS_IMPORT_*` : de même sans `_METHOD` ni `_MEETING`, avec `_SIMILAR` (fiche semblable).

### 11.4 Possibilités SurrealDB évaluées pour le 20b

| Possibilité | Décision |
| :--- | :--- |
| Transactions | **utilisée** : un lot de 100 par appel ; une erreur de la base annule le lot entier, un refus ne touche que son élément |
| Index unique | **utilisée** : `running_for` (personne d'un import en cours, `NONE` sinon) ; deux ouvertures simultanées, une seule passe |
| Index composé | **utilisée** : `(state, heartbeat_at)` et `created_at` pour le nettoyage ; `(book, display_name)` sur les fiches, pour trouver une fiche semblable |
| Objets imbriqués | **utilisée** : `options`, `counts`, `issues` |
| `DEFINE EVENT` | **utilisée** : `*.import.finished` au passage hors de `running` |
| Permissions | **utilisée** : `SELECT` au seul auteur, dans son organisation |
| `LIVE SELECT` | non retenue : la personne relit le suivi, une requête par relecture |
| Références | **utilisée** : le suivi part avec la personne et l'organisation |
| Relations, plein texte, vecteurs, `CHANGEFEED`, séquences, vues, `COMPUTED`, `FLEXIBLE`, `DEFINE ACCESS` | sans objet ici |

### 11.5 Décisions hors plan — validées par le CTO le 2026-12-30 (délégation)

| Décision | Raison |
| :--- | :--- |
| `unchanged` est compté par Rust et absent de `_put_many` ; fonction de plus `_import_plan` | la base ne voit que des textes chiffrés : elle ne peut pas comparer |
| Découpage du texte avant lecture (`CalendarFile`, `CardFile`) au lieu de lire tout le fichier avec `Limits::import` | §11.1 ; ces bornes ne servent plus qu'à la taille et au nombre de composants du fichier, `split_by_uid` reste |
| Le nom de l'objet est tiré de son identifiant par la base, et non donné par élément | aucun conflit de nom possible |
| Réunion gérée ici (elle a un `Schedule-Tag`) jamais remplacée par un import | ses invités ont été prévenus par Lyxal ; la remplacer les laisserait avec une version périmée |
| `METHOD` `ADD`, `REFRESH`, `COUNTER` et `DECLINECOUNTER` refusés aussi | ce sont des messages, pas des agendas |
| « Un import par personne » : un pour les agendas et un pour les carnets | aucun module ne lit la table de l'autre |
| Panne de la base ou du coffre-fort : `interrupted`, comme un arrêt ; droit perdu, limite ou quota atteints : `failed` avec le code | remettre le fichier suffit dans le premier cas seulement |
| Adresse : `GET /api/v1/imports/<id>` où l'identifiant nomme sa table (`calendar_import:…`, `contacts_import:…`) | une seule route pour les deux modules, sans table commune |
| Options par l'adresse : `duplicates=skip\|replace`, `elsewhere=skip\|import`, `similar=import\|skip` | le corps est le fichier |
| Silence de 2 minutes, et non 5, avant de dire un import interrompu | un lot dure moins de 10 s ; la personne attend moins pour recommencer |
| Contrôle ordinaire (`fn::validation_fields_execute`) gardé pour les lots, D8 non retenue pour l'instant | mesuré : 250 à 300 ms par lot de 100, contre 91 à 134 ms par la forme directe, sur 0,95 à 1,68 s d'écriture. Les objectifs sont tenus de peu sans elle, hôte non optimisé et machine chargée : 1 000 événements en 17,7 s (20), 10 000 fiches en 174 s (180), 12 à 15 Mio de plus (100) |
| Adresse électronique de plus de 320 caractères laissée dans le texte de la fiche, hors des champs de recherche | refuser la fiche perdrait un contact |
| Élément dont l'`UID` est déjà dans le lot traité au lot suivant | la même règle « déjà là » décide pour lui |
| `UID` absent tiré de l'empreinte BLAKE3 du texte (`lyxal_crypto`) | le même fichier remis n'ajoute rien |
| Type de contenu exigé (`text/calendar` ; `text/vcard`, `text/x-vcard`, `text/directory`) | un autre site ne peut pas faire envoyer un fichier par le navigateur d'une personne connectée |
| Droit d'écrire contrôlé avant de lire le corps, puis à l'ouverture et à chaque lot | 20 Mio ne sont pas reçus pour rien ; un partage retiré arrête l'import |
| Troisième import sur un nœud : `429` avec `Retry-After: 30` ; fichier à recevoir en 2 minutes (`408`) | la personne recommence ; une place n'est pas tenue par un client lent |
| Un seul worker `lyxal_calendar:calendar.import` pour les deux modules | la limite de deux imports est celle du nœud |
| Refus de l'hôte `GROUPWARE_API_FORBIDDEN`, `_NOT_FOUND`, `_MEDIA_TYPE`, `_TIMEOUT` ; les autres sont ceux de DAV (`GROUPWARE_DAV_*`), au contrat `{ ok, data, error }` | même connexion et mêmes limites que DAV |

## 12. Sous-lot 20c : contrats à la réalisation

Précise les §3.4, §3.7, §3.8 et §5.3. Les points qui s'en écartent ou les complètent sont rassemblés au §12.6.

### 12.1 Déroulement

```text
écriture d'un objet (CalDAV, import, invitation) : « il a une alarme » ─► calendar_alarm à examiner tout de suite
worker lyxal_calendar:calendar.reminders (un par nœud) : fn::calendar_alarm_claim
   ├─ personne n'a allumé les rappels de l'agenda ─► la ligne s'endort, aucun texte n'est ouvert
   └─ sinon ─► texte déchiffré, alarmes choisies hors boucle, titre et lieu scellés par personne
        ─► fn::calendar_alarm_commit, par personnes entières : droits relus, calendar.alarm.due publié, bail prolongé
        ─► fn::calendar_alarm_page : 500 personnes suivantes, jusqu'à la dernière ; alors prochain examen noté
lyxal_event ─► lyxal_notification (lyxal-server) ─► parcours calendar_reminder
```

* **L'écriture ne calcule rien** : elle ne note que la présence d'une alarme. Le worker calcule, avec le fuseau de
  l'agenda, que l'écriture ne lit pas (un événement d'une journée sonnerait une à deux heures trop tard en UTC).
* **`since`** : ce qui sonnait avant est traité. Un examen prend les alarmes de `[since, maintenant + 30 s[`, au
  plus 24 h en arrière ; la conclusion avance `since` jusqu'au prochain examen, car rien ne sonne d'ici là. Une
  écriture le ramène à l'instant présent s'il est plus loin : une alarme due n'est ni perdue ni répétée.
* **`due_at`** : prochain examen, et fin du bail pendant un examen. Il est fixé jusqu'à 29 s avant l'alarme, au
  hasard, pour étaler les envois d'une heure pile.
* **`generation`** : change à chaque réservation et à chaque écriture de l'objet ; une conclusion périmée est
  refusée (`CALENDAR_ALARM_STALE`) sans rien publier. Elle part de l'heure en microsecondes : une ligne effacée puis
  recréée (alarme retirée et remise) ne reprend jamais une génération qu'un examen en cours détient.
* **`served` et `pass_at`** : dernière personne servie, dans l'ordre des identifiants, et instant de l'examen, écrits
  dans la transaction qui publie. Après un arrêt, un autre nœud refait l'examen à cet instant (mêmes alarmes, même
  suite) et reprend à la personne suivante : personne n'est servi deux fois ni oublié. Une écriture de l'objet ou un
  changement de fuseau reprend du début ; un rappel identique garde alors son `alarm_id`, par lequel
  `lyxal_notification` ne le montre qu'une fois.

### 12.2 Tables et champs

| Table ou champ | Contenu |
| :--- | :--- |
| `calendar_alarm` (même clé que l'objet) | `tenant`, `collection`, `object`, `since`, `due_at` (an 9999 : endormie), `generation`, `attempts`, `served`, `pass_at` ; index `due_at` et `collection` ; aucune lecture ni écriture hors du worker |
| `calendar_reminder_count` (`[personne, "AAAA-MM-JJ", heure]`, UTC) | `identity`, `sent`, `created_at` : bornes de 60 par heure et 300 par jour |
| `calendar_object.alarm` | l'objet a une alarme ; l'événement de garde de la table tient `calendar_alarm` à jour (écriture, déplacement, suppression) |
| `calendar_view.reminders` (`none`, `on`) | choix de la personne, `none` par défaut |
| `calendar_settings.reminders_allowed` | rappels permis dans l'organisation, oui sans réglage |

### 12.3 Fonctions (`functions/calendar_reminder.surql`)

| Fonction | Paramètres → données | Droit |
| :--- | :--- | :--- |
| `fn::calendar_reminders_set` | `{ calendar, enabled }` → `{ calendar, enabled }` ; allumer réveille les lignes endormies de l'agenda, sans rien rattraper | lire les titres de l'agenda |
| `fn::calendar_alarm_claim` | `{ limit (1 à 100), lease_seconds (10 à 600) }` → `{ items: [{ object, calendar, tenant, generation, since, content, sealed_key, timezone, addresses, people: [{ identity, level }], more, pass_at }], waiting, next_at }` ; `people` : première page (500 vues) ; `more` : dernière vue lue, s'il peut en rester ; `pass_at` : examen à reprendre ; `waiting` : lignes vues, endormies comprises | `calendar.worker` |
| `fn::calendar_alarm_page` | `{ object, generation, served, limit (1 à 500) }` → `{ people, more }` : la page suivante ; vide si personne n'y a le droit | `calendar.worker` |
| `fn::calendar_alarm_commit` | `{ object, generation, until, next_at, served, pass_at, lease_seconds, fired: [{ event_id, identity, private, alarm_id, occurrence, trigger_at, starts_at, all_day, timezone, expires_at, secret }] (0 à 100) }` → `{ published, limited, dropped }` ; sans `until`, la ligne n'avance pas : bail prolongé à génération égale, `served` et `pass_at` gardés ; sans `next_at`, elle disparaît | `calendar.worker` |
| `fn::calendar_alarm_fail` | `{ object, generation }` → `{ attempts, next_try }` ; 10 s, 20 s… une heure au plus ; le motif est au journal | `calendar.worker` |
| internes | `fn::calendar_alarm_follow` (garde de l'objet), `fn::calendar_alarm_wake` (garde de la vue et de l'agenda : rappels allumés, fuseau changé), `fn::calendar_alarm_readers` (une page de personnes), `fn::calendar_alarm_among` (les personnes d'une conclusion, lues par l'index), `fn::calendar_alarm_people` (leurs droits), `fn::calendar_alarm_allowed`, `fn::calendar_alarm_item`, `fn::calendar_alarm_fired_check`, `fn::calendar_alarm_publish`, `fn::calendar_reminder_take` (bornes par personne) | — |

`fn::calendar_object_put`, `fn::calendar_import_item_check` et `fn::calendar_write_check` reçoivent `alarm` (faux par
défaut) à la place d'`alarm_at`. `fn::calendar_settings_set` règle `reminders_allowed`. `fn::calendar_collection_get`
rend `reminders`. `fn::calendar_purge` gagne l'étape `reminders` : comptes de plus de deux jours.

`lyxal_notification` : `fn::notification_member_contact` (`{ tenant, identity }` → `{ contact: { subscriber_id,
identity, email, locale, timezone } }`, `contact` absent pour qui n'est pas membre actif ; droit `notification.worker`), parcours et gabarits `calendar_reminder`, abonnement
`notification_calendar_alarm`, handler `notification.calendar_reminders`.

### 12.4 Codes et bornes

`CALENDAR_REMINDERS_DISABLED` (l'organisation ne permet pas les rappels), `CALENDAR_ALARM_STALE`.

| Borne | Valeur |
| :--- | :--- |
| Rappels par personne | 60 par heure, 300 par jour (UTC) ; au-delà, écartés et comptés |
| Personnes d'un agenda | toutes, par pages de 500 vues ; 100 rappels scellés en mémoire au plus par examen |
| Par examen d'un objet | un rappel par occurrence, 5 occurrences au plus, une fenêtre de 30 s au moins |
| Répétitions d'une alarme | 5 après la première |
| Alarmes d'une même occurrence | 5 minutes d'écart au moins ; plus proche de la précédente, une alarme est sautée |
| `VALARM` hostiles | 3 000 déclenchements par calcul et le budget de `lyxal_dav` ; calcul incomplet : nouvel examen un jour plus tard au plus |
| Titre et lieu | 200 caractères chacun |
| Retard | 24 h |

### 12.5 Possibilités SurrealDB évaluées pour le 20c

| Possibilité | Décision |
| :--- | :--- |
| Index | **utilisé** : simple sur `due_at` (seules les lignes échues sont lues ; les endormies sont en l'an 9999), et sur `collection` |
| `DEFINE EVENT` | **utilisé** : la garde de l'objet tient `calendar_alarm`, quel que soit le chemin de l'écriture ; aucune session de personne n'y touche |
| Transactions | **utilisées** : publication et avance de la ligne ensemble ; deux nœuds qui réservent la même ligne se heurtent, l'un est rejoué |
| Références | **utilisées** : la ligne part avec l'objet, l'agenda et l'organisation ; les comptes avec la personne |
| Identifiants composés | **utilisés** : comptes par heure, lus par plage pour le jour |
| Permissions | **utilisées** : tables du worker seulement |
| `LIVE SELECT` | non retenue : elle dit qu'une ligne change, pas qu'une heure arrive |
| `COMPUTED`, vues | non retenus : la prochaine alarme demande le texte déchiffré |
| `CHANGEFEED`, séquences, relations, plein texte, vecteurs, `FLEXIBLE`, `DEFINE ACCESS` | sans objet ici |

### 12.6 Décisions hors plan — validées par le CTO le 2026-12-30 (délégation)

| Décision | Raison |
| :--- | :--- |
| `alarm` (oui ou non) à la place d'`alarm_at` ; le worker calcule la première échéance | §12.1 ; et l'enregistrement ne paie aucun calcul |
| `due_at` sert aussi de fin de bail, `since` s'ajoute, `locked_until` disparaît | un seul index ; une modification ne perd ni ne répète une alarme en cours |
| Réveil du worker : à la prochaine échéance, 5 s au plus tard (§5.3 : 30 s) | une alarme ajoutée pour dans dix secondes n'attend pas ; une lecture d'index par nœud |
| Ligne endormie quand personne n'a allumé les rappels de l'agenda | éteints par défaut : sinon chaque alarme de l'organisation ferait déchiffrer un texte pour rien |
| Rappels allumés mais personne ne peut les recevoir (partage retiré, membre parti, organisation qui les interdit) : nouvel examen une heure plus tard, sans ouvrir le texte | le droit peut revenir ; un rappel de cette heure-là peut alors manquer |
| **Le titre et le lieu ne paraissent que dans l'e-mail.** Le fil et le push disent « Rappel de votre agenda », avec la date et l'heure | `lyxal_notification` refuse tout secret dans ces deux canaux (décisions F3 et G4) : le fil range son texte en clair, et FCM le transmet lisible à Google. D10 dit « scellés dans l'événement » mais pas ce que ces canaux montrent. Montrer le titre demande une décision, puis un changement de `lyxal_notification` |
| E-mail éteint par défaut dans le parcours, allumé par la personne dans ses préférences ; ordre fil, e-mail, push | « e-mail au choix » ; une étape attend la précédente, et le push peut attendre son service |
| Adresse et langue lues dans `lyxal_auth` par `lyxal_notification`, absentes de l'événement | aucune donnée personnelle dans l'événement |
| Lecteur d'un agenda partagé : aucun rappel pour un événement privé | il le voit « Occupé », sans alarme |
| Alarmes ignorées : `ACTION` inconnue ou absente de la norme (`NONE`), `PROXIMITY` | RFC 5545 §3.8.6.1 ; une alarme de lieu porte une date factice (RFC 9074 §8) |
| `ACKNOWLEDGED` : une alarme est acquittée si cette date n'est pas antérieure au déclenchement | RFC 9074 §6 : la série continue de sonner aux dates suivantes |
| « Répéter plus tard » : rien à faire de plus, une alarme de sommeil est une alarme à date fixe | RFC 9074 §7 ; aucun bouton n'est ajouté, le plan n'en demande pas |
| Événement terminé : écarté seulement si l'alarme devait sonner avant sa fin ; tâche : écartée si elle est faite ou annulée | une alarme voulue à l'échéance d'une tâche, ou après un événement, doit sonner |
| « Un seul rappel par événement » après un arrêt : un par occurrence, le plus récent | deux dates d'une série sont deux rendez-vous |
| Un rappel expire à la fin de l'événement, une heure après l'alarme au plus tôt et 24 h au plus tard | retenu par des heures calmes, il ne part pas après coup |
| Heure lue dans le fuseau de la personne, sinon dans celui de l'événement ; une journée entière garde sa date | aucune règle au plan |
| Mille rappels à la même minute : 24 s mesurées en version d'essai, sur une machine partagée ; environ 3,5 s calculées d'après les durées de la base optimisée (10 ms par conclusion, 25 ms par lot de 40) | objectif de 5 s (§9.3) **non prouvé** : la mesure en version optimisée est reportée au lot 20j |
| Examen repris au même instant après un arrêt, plutôt qu'un `event_id` dérivé | un examen refait plus tard choisirait d'autres alarmes : en double pour les uns, perdues pour les autres |
| Personne qui allume ses rappels pendant un examen déjà passé au-delà d'elle : pas ce rappel-là | elle a les suivants ; sinon il faudrait relire tout l'agenda |
| Invitation refusée : jugée sur les adresses du propriétaire de l'agenda, pour tous ses lecteurs | la réunion n'a plus lieu dans cet agenda |

## 13. Sous-lot 20a : contrats à la réalisation

Précise les §3.2, §3.3, §3.7, §3.8 et §5.1. Les points qui s'en écartent ou les complètent sont au §13.7.

### 13.1 Déroulement

```text
POST /api/v1/calendars/<agenda>/feeds   Authorization: Bearer <jeton de session interactive>
  lyxal_auth vérifie le jeton (signature, révocation, version des droits) ─► session de la personne : l'agenda est-il
  à elle, ou partagé au niveau manage ? ─► 32 octets d'OsRng ─► fn::calendar_feed_create reçoit l'empreinte ─► { url }

GET /feeds/<43 caractères>.ics
  débit du réseau ─► forme de l'adresse ─► débit de l'adresse ─► fn::calendar_feed_open : droits relus
   ├─ même ETag ─► 304, aucun texte lu
   └─ sinon ─► fn::calendar_feed_window (objets de la fenêtre) ─► par pages : fn::calendar_feed_texts (droits relus),
        déchiffrer, réduire, écrire ─► 200 une fois tout écrit, donc jamais un fichier tronqué
```

### 13.2 Table `calendar_feed`

| Champ | Contenu |
| :--- | :--- |
| `tenant`, `collection`, `created_by` | références, effacement en cascade |
| `label` | 1 à 64 caractères ; lu par qui partage l'agenda, jamais par l'administrateur |
| `digest` | BLAKE3 du jeton, 64 chiffres hexadécimaux, unique ; illisible de toute session de personne |
| `level` | `busy` ou `details` |
| `expires_at` | facultatif |
| `revoked_at` | posé une fois, jamais retiré |
| `last_read_on` | jour UTC de la dernière lecture, écrit une fois par jour |
| `created_at` | création |

Tout est figé à la création, sauf `revoked_at` et `last_read_on`. Aucune session de personne ne crée ni n'efface une
ligne. `calendar_settings.feed_level` : `none`, `busy` (sans réglage) ou `details` ; celui d'une organisation est
plafonné par celui de l'installation, s'il y en a un.

### 13.3 Fonctions (`functions/calendar_feed.surql`)

| Fonction | Paramètres → données | Droit |
| :--- | :--- | :--- |
| `fn::calendar_feed_create` | `{ calendar, label, level, digest, expires_at?, person }` → `{ feed, label, level, expires_at }` | session système, au nom d'une personne propriétaire ou au niveau `manage` |
| `fn::calendar_feed_list` | `{ calendar }` → `{ items: [{ feed, label, level, expires_at, last_read_on, created_at }] }` ; en cours seulement | propriétaire ou `manage` |
| `fn::calendar_feed_revoke` | `{ feed }` → `{ revoked: true }` ; rejouable | propriétaire, `manage`, ou `calendar.manage` |
| `fn::calendar_feed_audit` | `{ tenant, limit (50), after }` → `{ items: [{ feed, collection, owner, created_by, level, expires_at, last_read_on, created_at }], after }` | `calendar.manage` |
| `fn::calendar_feed_open` | `{ digest }` → `{ feed, tenant, level, name, epoch, seq, day }` ; note le jour de lecture | session système |
| `fn::calendar_feed_window` | `{ feed, limit (1 à 5 000) }` → `{ objects, addresses (du propriétaire), more }`, du plus tôt au plus tard | session système |
| `fn::calendar_feed_texts` | `{ feed, objects (1 à 200), max_bytes }` → `{ items: [{ object, content, sealed_key }], taken }` | session système |
| internes | `fn::calendar_feed_live` (l'adresse vaut-elle encore ?), `fn::calendar_feed_level_allows`, `fn::calendar_feed_cut` (garde de l'agenda) | — |

`fn::calendar_feed_live` est le contrôle unique, refait à l'ouverture, à la fenêtre et à **chaque page** : ni révoquée
ni échue ; agenda actif ; organisation active ; propriétaire et créateur membres actifs avec `calendar.access` ;
créateur toujours propriétaire ou au niveau `manage` ; niveau encore permis. `fn::calendar_purge` gagne l'étape
`feeds` : adresses coupées ou échues depuis 90 jours.

### 13.4 Codes et routes

`CALENDAR_FEED_NOT_FOUND` (404), `CALENDAR_FEED_LIMIT` (409), `CALENDAR_FEED_LEVEL_FORBIDDEN` (403).

| Route | Réponses |
| :--- | :--- |
| `POST /api/v1/calendars/<agenda>/feeds`, `{ label, level, expires_at? }` | `201 { ok, data: { feed, url, label, level, expires_at }, error }` ; `401` avec `WWW-Authenticate: Bearer`, y compris pour un mot de passe d'application ; `403`, `404`, `409`, `415`, `429` |
| `GET`, `HEAD /feeds/<jeton>.ics` | `200`, `304`, `404` (une seule réponse), `429`, `503` ; autre méthode : `405` |

Sur l'hôte, `Bearer` ne sert qu'à cette création. `lyxal_auth` gagne `SessionVerifier` (extrait d'`AccessService`,
qui s'en sert) ; seule une session `interactive` d'une personne dans une organisation est admise.

### 13.5 Bornes

| Borne | Valeur |
| :--- | :--- |
| Adresses en cours par agenda | 10 |
| Fenêtre | 90 jours passés, 400 à venir, depuis minuit UTC |
| Objets, texte rendu | 5 000 et 10 Mio ; au-delà, ce qui commence le plus tard manque, et c'est compté |
| Page de textes | 200 objets et 2 Mio |
| Par adresse et par nœud | 600 demandes et 30 lectures entières par heure, 2 à la fois |
| Par réseau et par nœud (adresse, `/26`, `/21` ; IPv6 `/64`, `/48`, `/32`) | 300, 900 et 2 700 échecs par heure |
| Corps de la création | 4 Kio |

**Mémoire** : réservée avant d'être prise, sur le budget du nœud : le texte rendu à sa capacité réelle, la page
chiffrée et déchiffrée, et 20 fois le plus grand texte de la page pour les arbres du seul objet en cours (celui lu,
celui réduit, celui relu à la réunion). Un objet est lu, réduit, écrit et oublié avant le suivant ; rien d'autre
n'est gardé que le nom des fuseaux, compté aussi.

### 13.6 Possibilités SurrealDB évaluées pour le 20a

| Possibilité | Décision |
| :--- | :--- |
| Index unique | **utilisé** : `digest` ; une lecture trouve l'adresse sans parcours |
| Index composé | **utilisé** : `calendar_object_ends` (agenda, fin) pour la fenêtre ; `collection` et `tenant` pour les adresses |
| `DEFINE EVENT` | **utilisé** : événements ; coupure au transfert et à la suppression, d'où que vienne l'écriture |
| Permissions par champ | **utilisées** : `digest` illisible, `label` caché à l'administrateur, `last_read_on` écrit par l'hôte seul |
| Références | **utilisées** : l'adresse part avec l'agenda, la personne et l'organisation |
| `COMPUTED` | non retenu pour « encore valable ? » : la réponse dépend de rôles et de réglages d'autres modules, relus par fonction |
| Relations `TYPE RELATION` | non retenue : une adresse n'a personne à l'autre bout (§7) |
| `DEFINE ACCESS` | non retenue : une session par lecture anonyme donnerait une identité inutile (§7) |
| `CHANGEFEED`, `LIVE SELECT` | non retenus : `epoch` et `seq` de l'agenda disent déjà s'il a changé |
| Séquences, vues, plein texte, vecteurs, `FLEXIBLE` | sans objet ici |

### 13.7 Décisions hors plan — validées par le CTO le 2026-12-30 (délégation)

| Décision | Raison |
| :--- | :--- |
| Le créateur aussi doit garder ses droits : une adresse créée au niveau `manage` cesse quand ce partage est retiré | sinon elle survivrait au partage |
| Un droit rendu (adhésion, partage, niveau de l'organisation) rend l'adresse ; révocation, transfert et suppression de l'agenda sont définitifs | rien n'est écrit quand un droit change ailleurs ; une lecture le constate |
| Nom de l'agenda rendu au niveau `details` seulement, « Occupé » sinon | un nom d'agenda peut en dire long |
| Niveau `busy`, série : si elle occupe, ses exceptions annulées ou libres restent, marquées comme telles ; sinon seules les exceptions qui occupent restent | sans elles, la date annulée réapparaîtrait à son heure d'origine |
| Niveau `busy` : une invitation refusée par le propriétaire n'occupe pas | même règle que ses disponibilités (`lyxal_dav`) |
| Une date refusée d'une série qui occupe est écrite `TRANSP:TRANSPARENT`, aux deux niveaux | la réponse de la personne n'est pas montrée : sans cela, la date paraîtrait occupée |
| État de l'organisation lu par `fn::auth_organization_get`, dont les entrées passent par `fn::validation_fields_execute` | contrat public (§5.1) ; appelée à chaque page |
| Réponse écrite entière en mémoire avant le premier octet | une panne rend `503` : un fichier coupé effacerait des événements chez l'abonné |
| Adresse d'un nœud à l'autre : débits comptés par nœud, en mémoire | §5.1 ; aucune écriture en base par lecture |
| `HEAD` sans `Content-Length` | la longueur demanderait d'écrire tout le fichier |
| Dix adresses, 200 partages, agendas d'une personne : comptés après avoir pris le tour (`calendar_turn`) | des créations simultanées écrivent la même ligne : une seule est validée, les autres sont rejouées et recomptent |
| Aucune route HTTP pour lister et révoquer : fonctions SurrealQL sous la session de la personne | le plan n'en prévoit pas ; l'interface les appelle comme les autres fonctions |

## 14. Sous-lot 20e : JSContact ↔ vCard, validé par le CTO le 2026-12-30 (délégation)

Précise le §4 pour les contacts, et pose les règles communes que le 20f
reprend. Normes : RFC 9553 (JSContact 1.0), 9554 (ajouts à vCard), 9555 (conversion). Tout est dans `lyxal_dav` :
Rust pur, sans base, sans réseau, sans horloge. Aucun appelant avant le 20g ; `lyxal_contacts` ne change pas.

### 14.1 Déroulement

```text
Lecture    texte rangé ─► parse_vcards ─► CardView : objet JSContact complet
                                           + pour chaque élément, la ligne d'où il vient
Écriture   objet complet, où l'appelant a posé le patch du client = objet voulu
           ─► comparaison avec l'objet lu, élément par élément
           ─► éditions des seules lignes touchées ─► texte nouveau
           ─► relecture : même objet que celui voulu ? sinon refus, rien n'est rendu
Création   objet voulu ─► carte 4.0 neuve ─► même relecture
```

* **La relecture est la garantie** : une écriture réussit seulement si le texte produit redit exactement l'objet
  voulu. Une valeur que le texte ne sait pas porter est donc refusée avec le nom de sa propriété, jamais perdue en
  silence. Coût : une lecture de plus par écriture.
* Le patch du client s'applique à l'objet **complet**, même si le client n'a reçu qu'une vue réduite : ce qu'il n'a
  pas vu ne peut pas être effacé par mégarde.
* **La relecture compare à l'objet lu, pas à un idéal** : une bizarrerie déjà présente (valeur illisible, `JSPROP`
  cassé, doublon) se relit comme avant et ne bloque pas l'écriture d'une autre propriété.
* **Traduction orpheline** : quand la modification retire ou remplace ce qu'une traduction déjà présente
  traduisait, cette traduction part avec lui (décision du 2026-12-30). Écrite par le client sans son objet, elle est
  refusée.
* Rien de changé : aucune édition, texte identique à l'octet.

### 14.2 Interface Rust

```rust
// lyxal_dav::json : commun aux deux formats
pub struct JsonLimits { /* §14.6 */ }
pub trait Blobs {                      // photos et pièces jointes ; NoBlobs garde des adresses data:
    fn id(&self, content: &[u8], media_type: Option<&str>) -> Option<String>;
    fn content(&self, id: &str) -> Option<Blob>;
}
pub enum ConvertError {                // Debug et Display sans nom de propriété ni valeur
    Format(DavFormatError),
    TooLarge { limit: JsonLimit },
    Invalid(Rejected),                 // type, valeur ou identifiant contraire à la norme
    Unwritable(Rejected),              // juste, mais que le texte ne sait pas porter
    UnknownBlob(Rejected),
}
impl Rejected { pub fn property(&self) -> &str }   // nom de premier niveau, pour invalidProperties de JMAP

// lyxal_dav::jscontact
pub struct ReadOptions<'a> { pub fallback_uid: Option<&'a str>, pub blobs: &'a dyn Blobs, pub limits: &'a JsonLimits }
impl CardView {
    pub fn read(card: &Vcard, options: &ReadOptions) -> Result<Parsed<Self>, ConvertError>;
    pub fn object(&self) -> &Map<String, Value>;                          // complet
    pub fn public_object(&self) -> Map<String, Value>;                    // sans vCardProps, vCardParams, vCardName
    pub fn edits(&self, wanted: &Map<String, Value>) -> Result<Vec<Edit>, ConvertError>;
}
pub fn write_card(wanted: &Map<String, Value>, options: &WriteOptions) -> Result<String, ConvertError>;
pub fn apply_patch(object: &mut Map<String, Value>, patch: &Map<String, Value>) -> Result<(), ConvertError>;
```

* `apply_patch` suit le `PatchObject` des deux normes : tout ou rien, deux chemins dont l'un contient l'autre
  refusés, parents exigés, pas d'ajout dans un tableau.
* Une carte 2.1 passe d'abord par `Vcard::render` en 4.0, comme aujourd'hui (§4.1) : sa première modification réécrit
  tout le texte. C'est la seule exception à l'édition ciblée.
* Une carte 3.0 reste en 3.0 : les lignes neuves passent par les équivalences de `vcard::convert` (`RELATED` ↔
  `X-ABRELATEDNAMES`, `ANNIVERSARY` ↔ `X-ABDATE`…), réutilisées et non recopiées. Une carte créée en JSON est en 4.0.

### 14.3 Correspondances

| JSContact | vCard |
| :--- | :--- |
| `uid`, `kind`, `created`, `updated`, `prodId`, `language` | `UID`, `KIND`, `CREATED`, `REV`, `PRODID`, `LANGUAGE` |
| `name` : `full`, `components`, `isOrdered`, `defaultSeparator`, `sortAs`, `phonetic*` | `FN`, `N` (sept places de la RFC 9554), paramètres `JSCOMPS`, `SORT-AS`, `PHONETIC`, `SCRIPT` |
| `nicknames`, `organizations`, `titles` | `NICKNAME`, `ORG`, `TITLE` et `ROLE` |
| `speakToAs` | `GRAMGENDER`, `PRONOUNS` |
| `emails`, `phones`, `onlineServices` | `EMAIL`, `TEL`, `SOCIALPROFILE` et `IMPP` |
| `preferredLanguages` | `LANG` |
| `calendars`, `schedulingAddresses` | `CALURI` et `FBURL`, `CALADRURI` |
| `addresses` (composants, `full`, `coordinates`, `timeZone`, `countryCode`) | `ADR` (18 places), `LABEL`, `GEO`, `TZ`, `CC` ; `GEO` et `TZ` rattachés par le groupe |
| `cryptoKeys`, `directories`, `links`, `media` | `KEY`, `SOURCE` et `ORG-DIRECTORY`, `URL` et `CONTACT-URI`, `PHOTO`, `LOGO` et `SOUND` |
| `anniversaries`, `personalInfo` | `BDAY`, `DEATHDATE`, `ANNIVERSARY` et leurs lieux ; `EXPERTISE`, `HOBBY`, `INTEREST` |
| `notes`, `keywords`, `members`, `relatedTo` | `NOTE`, `CATEGORIES`, `MEMBER`, `RELATED` |
| `localizations` | la même propriété, avec `ALTID` et `LANGUAGE` |
| `label`, `contexts`, `pref` | `X-ABLABEL` du même groupe, `TYPE`, `PREF` |

`FN` sans `full` : calculé des composants et marqué `DERIVED=TRUE` ; recalculé quand les composants changent, tant que
cette marque est là. Un `FN` écrit par une personne n'est jamais recalculé.

### 14.4 Ce qui se perd, et comment c'est gardé

**vCard → JSContact.** Le texte garde tout ; il s'agit de ce que le JSON ne dit pas en clair.

| Élément | Dans le JSON |
| :--- | :--- |
| Propriété sans équivalent (`X-…`, `XML`, `GENDER`, `CLIENTPIDMAP`, `FN` en trop), valeur illisible | `vCardProps`, forme jCard |
| Heure seule, date d'un seul mois ou d'un seul jour, fuseau en décalage avec minutes, lieu en adresse autre que `geo:` | `vCardProps` ; jamais une date devinée |
| Paramètre sans équivalent (`ALTID`, `PID`, `TYPE` inconnu, `PREF` d'une catégorie), nom de groupe utile | `vCardParams` de l'élément |
| `IMPP` lu comme service en ligne | `vCardName: "impp"` |
| `VERSION`, ordre des lignes, casse, replis, encodage | non dit, le texte seul le sait |
| Paramètre ou groupe contraire à la norme, `PROP-ID` invalide, paramètres d'un `FN` | non dit ; gardé tant que sa ligne n'est pas réécrite |
| Seconde ligne de même langue, traduction identique à l'original | `vCardProps` |
| Étiquette d'Apple `_$!<Mobile>!$_` | `label: "Mobile"` ; la ligne garde sa forme |

**JSContact → vCard.**

| Élément | Dans le texte |
| :--- | :--- |
| Propriété inconnue ou d'un éditeur, sur la carte ou sur un élément | `JSPROP;JSPTR="…"`, JSON compact |
| Clé d'un élément | `PROP-ID` |
| Traduction (`localizations`) que `LANGUAGE` ne sait pas dire | `JSPROP` pour ce patch entier |
| Propriété inconnue **dans un tableau** (composant d'un nom, unité d'une organisation) | **refusée** : la RFC 9555 interdit à `JSPTR` d'entrer dans un tableau |
| Ordre des clés, valeur par défaut écrite, objet vide au lieu d'absent, `@type` facultatif | non gardé, sans effet sur le sens : l'égalité de la relecture en fait abstraction |
| Ligne ajoutée à `vCardProps` alors que son nom a un équivalent JSON (`TEL`…) | **refusée** : une seule façon de dire une chose |

**Hors de notre portée** : un téléphone qui renvoie une carte par CardDAV peut effacer `PROP-ID`, `JSPROP` ou une
ligne inconnue de lui. Lyxal garde ce qu'il renvoie ; l'effet est une clé qui change, ou une propriété JSON perdue.

### 14.5 Clés des éléments

1. `PROP-ID` s'il est un identifiant valide et unique dans la carte pour cette propriété ;
2. sinon 16 caractères tirés de `lyxal_crypto::blake3` sur le nom et la valeur, avec un rang en cas d'égalité ;
3. **une propriété qui ne vient qu'une fois** prend une clé tirée de son seul nom : elle ne change pas quand un
   téléphone corrige la valeur. Ce sont `BDAY`, `DEATHDATE` et `ANNIVERSARY`.

La clé est écrite en `PROP-ID` dès que l'élément est créé ou modifié en JSON, et reste ensuite. Tant qu'elle ne l'est
pas, corriger un numéro sur un téléphone change sa clé : un client JMAP y voit un élément retiré et un autre ajouté.
Jamais un simple rang : après une insertion, un patch viserait le mauvais numéro. `lyxal_dav` prend pour cela une
dépendance vers `lyxal_crypto` (couche inférieure, licence permissive, primitive existante) et vers `serde_json`.

`UID` absent du texte : `fallback_uid` donné par l'appelant ; sinon une valeur stable tirée du texte. Il est écrit à
la première modification.

### 14.6 Bornes

| Borne | Valeur | Effet |
| :--- | :--- | :--- |
| Texte lu ou produit | `Limits` : 1 Mio, 5 000 propriétés, 200 000 valeurs | `TooLarge` |
| Imbrication du JSON reçu | 32 niveaux, contrôlée **avant** toute fonction récursive | `TooLarge` |
| Nœuds du JSON reçu ou rendu | 200 000 | `TooLarge` |
| Texte et clés du JSON reçu ; rendu | 1 Mio ; 8 Mio | `TooLarge` |
| Chemins d'un patch ; longueur d'un chemin | 5 000 ; 1 Kio | `TooLarge`, `Invalid` |
| Lignes `JSPROP` | 1 000 par carte ; toutes les autres erreurs de `JSPROP` : ensemble non appliqué, diagnostic | lecture jamais bloquée |
| Contenus remis par `Blobs` | comptés dans le texte produit | `TooLarge` |

Comparaison par table de clés, jamais tableau contre tableau : travail proportionnel à la taille.

### 14.7 Possibilités SurrealDB évaluées pour le 20e et le 20f

Ces deux sous-lots n'ajoutent ni table, ni champ, ni requête : rien n'a donc été mesuré sur SurrealDB. Les questions
de rangement et de recherche sont celles du 20g et du 20h.

| Possibilité | Décision |
| :--- | :--- |
| Ranger le JSON (objet imbriqué, `FLEXIBLE`) à côté du texte | non retenu : deux vérités à tenir ensemble, et le texte est chiffré au repos, un JSON en base ne le serait pas |
| Champ `COMPUTED` ou fonction SurrealQL qui convertit | non retenu : la base ne voit que des octets chiffrés ; analyse d'un format, donc Rust (§10 des standards) |
| `UPDATE … PATCH` de SurrealDB | non retenu : c'est JSON Patch (RFC 6902), pas le `PatchObject` ; et l'écriture vise des lignes de texte |
| Plein texte, similarité, index | non retenus ici : la projection actuelle sert déjà la recherche |
| Relations, références | sans objet : `relatedTo` et `members` nomment des UID qui peuvent ne pas exister |
| `CHANGEFEED`, `LIVE SELECT`, séquences, vues, événements, permissions, transactions | sans objet : aucune donnée écrite |

### 14.8 Essais demandés

| Essai | Preuve |
| :--- | :--- |
| Corpus (`tests/fixtures`, corpus de fuzz des cartes, CalDAVTester s'il est présent) | texte → JSON → édition vide : **même texte à l'octet** ; texte → JSON → carte neuve → JSON : même objet ; tout écart est un échec, pas une exception à noter |
| Modèle aléatoire, texte | mêmes deux propriétés sur des cartes 2.1, 3.0 et 4.0 tirées au sort |
| Modèle aléatoire, JSON | objets JSContact valides tirés au sort : JSON → texte → JSON égal ; patch au sort : seules les lignes des éléments visés changent |
| Exemples de la RFC 9555, un par un | valeurs de la norme, dans les deux sens ; écarts voulus listés |
| **Changer le seul nom** | sur tout le corpus et le modèle aléatoire, réussit toujours, quelles que soient les bizarreries du reste de la carte |
| Refus | chaque borne, chaque cas « refusée » du §14.4, patchs invalides : rien d'appliqué |
| Comparaison avec Stalwart `jscontact` | comportements relus ; écarts expliqués dans `SOURCES.md` |
| Fuzz `jscontact_read` (texte) et `jscontact_write` (JSON et patch sur un texte) | aucun arrêt, relecture tenue, `-timeout=5` ; graines du corpus |
| `panic` | mêmes interdictions Clippy que le reste du crate ; fuzz avec contrôles d'arithmétique |
| Mesures | carte ordinaire ≤ 100 µs ; pire carte de 1 Mio ≤ 250 ms, en version optimisée ; « non prouvé » si la machine ne permet pas de le dire |

### 14.9 Porter ou écrire

**Écrire**, comme au §4.3. Stalwart (`calcard/src/jscontact`) reconstruit la carte entière à chaque écriture, donne
à chaque élément son rang pour clé, et ne relit pas ce qu'il produit : trois choix contraires aux nôtres. Ses tableaux de
correspondance servent de contrôle. Taille estimée : 700 lignes communes et 1 900 pour les contacts, hors essais.

### 14.10 Décisions validées par le CTO le 2026-12-30 (délégation)

| Décision | Raison |
| :--- | :--- |
| Relecture obligatoire de tout texte produit, refus si l'objet diffère | aucune perte silencieuse, même par une erreur de notre code |
| Clé tirée du seul nom pour une propriété unique ; `PROP-ID` écrit seulement sur un élément créé ou modifié | clés stables sans réécrire les cartes à la lecture |
| Dépendance de `lyxal_dav` vers `lyxal_crypto` et `serde_json` | §4.2 déjà validé pour BLAKE3 ; aucune primitive nouvelle ; compilation du crate et de son fuzz plus longue |
| Propriété inconnue dans un tableau refusée | la norme n'offre aucune place |
| `vCardProps` rendu par `object()`, absent de `public_object()` ; le 20g choisira ce que voit le client | une conversion ne décide pas d'une politique de JMAP |
| Étiquettes d'Apple rendues sans leur habillage | un écran montre « Mobile », pas `_$!<Mobile>!$_` |

## 15. Sous-lot 20f : JSCalendar 2.0 ↔ iCalendar, validé par le CTO le 2026-12-30 (délégation)

Même déroulement, même relecture, mêmes erreurs, mêmes `Blobs` qu'au §14.
Normes : `draft-ietf-calext-jscalendarbis-25` et `draft-ietf-calext-jscalendar-icalendar-33`, figées. Ce sont des
brouillons : un écart de la version publiée sera un changement de ce module, pas des données, puisque le texte
iCalendar reste seul rangé.

### 15.1 Interface Rust

```rust
// lyxal_dav::jscalendar
pub struct EventView;                  // un UID : la série et ses exceptions
impl EventView {
    pub fn read(calendar: &Calendar, zones: &ZoneResolver, budget: &mut Budget, options: &ReadOptions)
        -> Result<Parsed<Self>, ConvertError>;
    pub fn objects(&self) -> &[EventObject];          // un seul, sauf exceptions reçues sans leur série
    pub fn edits(&self, object: usize, wanted: &Map<String, Value>, budget: &mut Budget)
        -> Result<Vec<Edit>, ConvertError>;
}
impl EventObject {
    pub fn object(&self) -> &Map<String, Value>;      // complet, propriété iCalendar comprise
    pub fn public_object(&self) -> Map<String, Value>;
    pub fn fixed_dates(&self) -> Option<FixedDates>;  // ExtraRules, ThisAndFuture, UnknownZone (§15.3)
}
pub fn write_event(wanted: &Map<String, Value>, options: &WriteOptions, budget: &mut Budget)
    -> Result<String, ConvertError>;
```

* `Event` seulement : ni `Group` rendu (JMAP rend des événements), ni `Task` (type seulement réservé par la version 2.0).
  `prodId` et `method` du `VCALENDAR` sont lus sur l'événement.
* Une valeur de `version` autre que `"2.0"` est refusée : la 1.0 n'est pas compatible.
* **Pas d'horloge ni de règle d'invitation** : `updated`, `sequence`, `utcStart`, `utcEnd` et la portée d'une écriture
  par un invité sont l'affaire du 20i, qui les pose dans l'objet voulu avant d'appeler `edits`.
* Les dates d'une série restent calculées par `recur` sur le **texte**, jamais sur le JSON.

### 15.2 Correspondances

| JSCalendar | iCalendar |
| :--- | :--- |
| `uid`, `sequence`, `created`, `updated`, `title` et `locale` | `UID`, `SEQUENCE`, `CREATED`, `DTSTAMP` et `LAST-MODIFIED`, `SUMMARY` et `LANGUAGE` |
| `start`, `timeZone`, `duration`, `endTimeZone`, `showWithoutTime` | `DTSTART`, `TZID`, `DURATION` ou `DTEND`, `VALUE=DATE` ou `SHOW-WITHOUT-TIME` |
| `description`, `descriptionContentType` | `DESCRIPTION`, `STYLED-DESCRIPTION` |
| `recurrenceRule` | `RRULE` (une seule) |
| `recurrenceOverrides` | `EXDATE`, `RDATE`, `VEVENT` à `RECURRENCE-ID` |
| `recurrenceId`, `recurrenceIdTimeZone` | `RECURRENCE-ID` d'une exception reçue sans sa série |
| `status`, `freeBusyStatus`, `priority`, `privacy`, `color`, `keywords`, `categories` | `STATUS`, `TRANSP`, `PRIORITY`, `CLASS`, `COLOR`, `CATEGORIES`, `CONCEPT` |
| `locations`, `mainLocationId`, `virtualLocations` | `LOCATION`, `GEO`, `VLOCATION`, `CONFERENCE` |
| `links` | `ATTACH`, `IMAGE`, `URL`, `LINK`, choisis dans l'ordre du brouillon (§3.4) |
| `organizerCalendarAddress`, `sentBy`, `participants` | `ORGANIZER`, `SENT-BY`, `ATTENDEE`, composant `PARTICIPANT`, un seul participant par adresse |
| `alerts` | `VALARM` `DISPLAY` ou `EMAIL`, `TRIGGER`, `ACKNOWLEDGED`, `RELATED-TO` |
| `relatedTo` | `RELATED-TO` |

**Écrire une date.** Forme choisie une fois pour tout l'événement : jour entier si `showWithoutTime` est vrai, sans
fuseau et sans aucune heure ; sinon heure locale avec `TZID`, `Etc/UTC` en `Z`, ou heure flottante. Une forme encore
juste est gardée : un titre changé ne fait pas passer `DTEND` à `DURATION`. Un `TZID` nouveau ajoute son `VTIMEZONE`
par `tz::time_zone_component`.

**Exceptions d'une série.** C'est le point délicat ; règle unique : on compare des **occurrences entières**.

1. l'occurrence voulue = série voulue, décalée à sa date, plus son patch ;
2. l'occurrence actuelle = ce que dit aujourd'hui son `VEVENT` ;
3. les différences deviennent des éditions de ce `VEVENT`.

Changer le titre de la série change donc aussi le `VEVENT` d'une exception qui en hérite, et pas celui qui a son
propre titre : c'est le sens d'un patch. Une exception nouvelle part d'une **copie** du `VEVENT` de la série (lignes
`X-…` et alarmes comprises), sans ses règles de répétition. `excluded` retire le `VEVENT` et écrit `EXDATE` ; une date
hors de la règle demande un `RDATE`, ce que `recur` vérifie dans son budget.

### 15.3 Ce qui se perd, et comment c'est gardé

**iCalendar → JSCalendar.** Le texte garde tout.

| Élément | Dans le JSON |
| :--- | :--- |
| Propriété sans équivalent (`X-…`, `COMMENT`, `CONTACT`, `RESOURCES`, `REQUEST-STATUS`, `STRUCTURED-DATA`…) | `iCalendar.properties`, forme jCal |
| Sous-composant sans équivalent (`VSTATUS`, `VRESOURCE`, inconnus) | `iCalendar.components` |
| Paramètre inconnu, `DTEND` au lieu de `DURATION`, `RDATE` de type période | `iCalendar.convertedProperties` |
| `ATTACH`, `REPEAT`, `DESCRIPTION`, `UID` d'une alarme, `ACTION:AUDIO` | `iCalendar` de l'alarme |
| `VTODO`, `VJOURNAL`, `VFREEBUSY`, `VAVAILABILITY` du même fichier | non dits ; toujours servis par CalDAV |
| `CLASS`, `ORGANIZER`, adresse d'un participant qui diffèrent d'une exception à l'autre | interdits de patch par la norme : `privacy` de toute la série prend le plus restrictif, les autres viennent de la série ; textes gardés |
| Plusieurs `RRULE`, `EXRULE` | la première règle dans `recurrenceRule`, les autres dans `iCalendar.properties` ; **dates figées** |
| `RANGE=THISANDFUTURE` | exception rendue pour sa seule date, paramètre gardé ; **dates figées** |
| Fuseau sans nom IANA ni équivalent trouvé | dates en `Etc/UTC`, `TZID` gardé dans `convertedProperties` ; **dates figées si l'événement se répète** |
| Date ajoutée en UTC à une série sans fuseau ; date sans heure (`EXDATE`, `RECURRENCE-ID`) d'un jour à plusieurs occurrences ; règle ou date illisible | ligne gardée dans `iCalendar.properties` ; **dates figées** |
| Date ajoutée dans un autre fuseau, ou durée en jours d'un fuseau inconnu, à cheval sur un changement d'heure | `duration` en heures écoulées (`PT25H`) |
| `VTIMEZONE` | non converti ; gardé dans le texte |

**Dates figées** : `fixed_dates()` le dit. Titre, lieu, participants et alarmes restent modifiables ; une écriture qui
touche `start`, `duration`, un fuseau ou la répétition est refusée, car le JSON ne montre pas toute la série. Dérouler ces séries dans `recurrenceOverrides` demanderait de couper une série
sans fin, et une coupe non dite serait une erreur. Les occurrences exactes viendront des requêtes du 20h.

**Fuseau inconnu, événement sans répétition** : ses instants sont exacts en `Etc/UTC`, donc rien n'est figé. Une
écriture qui pose `start` avec un `timeZone` IANA ou `Etc/UTC` est acceptée et remplace le `TZID` ; le `VTIMEZONE` que
plus rien ne nomme est retiré. C'est le cas courant des invitations d'Outlook à fuseau « personnalisé ».

**Un fuseau est reconnu avant d'être dit inconnu**, dans l'ordre de `tz::ZoneResolver` : nom IANA ; nom IANA dans un
préfixe (`/mozilla.org/…/Europe/Berlin`), `TZID-ALIAS-OF` ou `X-LIC-LOCATION` ; nom Windows (table CLDR), précédé ou
non de son décalage ; numéro d'Exchange. Aucune comparaison des règles du `VTIMEZONE` à celles des fuseaux IANA
n'existe dans `tz` : un bloc aux règles justes sous un nom privé reste sans nom IANA, et suit les règles ci-dessus.

**JSCalendar → iCalendar.**

| Élément | Dans le texte |
| :--- | :--- |
| Propriété inconnue ou d'un éditeur, sur l'événement ou un élément | `JSPROP;JSPTR="…"` dans le composant concerné |
| Clé d'un lien, lieu, participant, alarme | paramètre ou propriété `JSID` |
| Propriétés de `Participant` ou `Location` au-delà d'une ligne | composants `PARTICIPANT`, `VLOCATION` |
| Alarme sans action connue, déclencheur inconnu | `JSPROP`, si l'alarme reste écrivable ; sinon refusée |
| Propriété inconnue dans un tableau, patch interdit d'une exception, `privacy` propre à une exception | **refusés** |
| `JSPROP` qui viserait une propriété déjà écrite | ignoré à la lecture, comme le veut le brouillon ; jamais produit |
| `METHOD`, `ATTENDEE`, `RRULE`… glissés dans `iCalendar.properties` | **refusés** : ces lignes ont leur propriété JSON, et contourneraient les contrôles d'invitation |

Clés : `JSID`, sinon l'`UID` d'une alarme ou d'un composant s'il est un identifiant valide, sinon une valeur tirée de
l'adresse seule pour un participant, du nom seul pour une propriété unique (`LOCATION`), du nom et de la valeur sinon.
Un participant garde ainsi la même clé dans la série et dans ses exceptions, ce dont les patchs ont besoin.

### 15.4 Bornes propres aux agendas

| Borne | Valeur |
| :--- | :--- |
| Texte lu ou produit | `Limits` : 1 Mio, 2 000 composants, profondeur 8 |
| JSON reçu, rendu | 32 niveaux, 200 000 nœuds, 1 Mio ; rendu 8 Mio |
| Exceptions rendues ou écrites | 2 000, sous la borne des composants |
| Patch d'une exception | le plus court des deux : ligne par ligne, ou la collection entière ; 1 000 exceptions sans invités ne répètent donc pas 1 000 fois la liste |
| Travail (comparaisons, dates, fuseaux) | `Budget` de la requête ; épuisé : lecture `TooLarge`, écriture refusée, jamais un résultat partiel |

### 15.5 Essais demandés

Ceux du §14.8, sur les agendas : `tests/fixtures/ical`, corpus de fuzz existants (`ical_*`, `itip`, `recur_expand`,
`tz_custom`), CalDAVTester s'il est présent, exemples du brouillon -33. En plus :

| Essai | Preuve |
| :--- | :--- |
| **Changer le seul titre** | sur tout le corpus et le modèle aléatoire, réussit toujours, quelles que soient les bizarreries du reste du texte |
| Modifier un titre | seules `SUMMARY` et les lignes que l'appelant a voulues (`SEQUENCE`, `DTSTAMP`, `LAST-MODIFIED`) changent |
| Séries | titre de la série avec exceptions qui en héritent ou non ; exception créée, modifiée, exclue, rendue ; `RDATE` et `EXDATE` à plusieurs valeurs ; heure d'été |
| **Mêmes dates** | sur le corpus et le modèle aléatoire, `recur` donne les mêmes occurrences avant et après texte → JSON → événement neuf, hors dates figées |
| Dates figées | chaque cause : titre accepté, date refusée |
| Fuseau inconnu sans répétition | `start` déplacé en fuseau IANA et en `Etc/UTC` : `TZID` et `VTIMEZONE` inutile remplacés, instants justes |
| Invitations | une ligne d'invitation glissée dans `iCalendar` ou `JSPROP` est refusée |
| Fuzz `jscalendar_read` et `jscalendar_write` | mêmes exigences, `-timeout=5` ; budget réduit pour atteindre ses bords |
| Mesures | événement ordinaire ≤ 100 µs, série de 500 exceptions ≤ 20 ms (§9.3), en version optimisée |

### 15.6 Livraison et décisions validées par le CTO les 2026-12-30 et 2026-12-31 (délégation)

Taille estimée : 3 200 lignes hors essais. **En deux étapes poussées et relisibles** : 20f-1, lecture (texte → JSON),
écrite ; 20f-2, écriture (éditions, création, exceptions), écrite. `README.md`, `ROADMAP.md` et `SOURCES.md` de `lyxal_dav` suivent.

| Décision | Raison |
| :--- | :--- |
| Séries à plusieurs règles, `THISANDFUTURE` et fuseaux sans nom IANA : « dates figées » plutôt que déroulées ; un événement sans répétition n'est jamais figé | §15.3, reporté au §4.1 |
| Exceptions comparées par occurrence entière, copie du `VEVENT` de la série pour en créer une | seule façon de garder les lignes inconnues et le sens d'un patch |
| Lignes ayant un équivalent refusées dans `iCalendar.properties` | sécurité des invitations |
| `Task` et `Group` hors du lot | `Task` n'est que réservé par le brouillon -25, et JMAP rend des événements ; les tâches restent servies par CalDAV |
| **À la réalisation du 20f-2** (validé le 2026-12-31) : une exception neuve est rendue depuis l'objet complet de son occurrence, lignes inconnues et alarmes comprises, au lieu d'une copie du `VEVENT` | même texte utile, un seul chemin de rendu |
| **Idem** (validé le 2026-12-31) : `iCalendar` absent de l'objet voulu est repris de l'objet lu | le client ne le voit pas : son absence ne dit pas « effacer » |
| **Idem** (validé le 2026-12-31) : jour entier sans `duration` écrit `DURATION:P0D` ; `until` dans une heure sautée refusé s'il change la dernière date | l'iCalendar dirait une autre durée, ou une autre fin |
| UUID version 5 des brouillons non produits ; ceux reçus en `JSID` gardés | §4.2 : facultatifs, et SHA-1 absent de `lyxal_crypto` |

Aucun code d'erreur, événement, fonction `lyxal_core` ni primitive de `lyxal_crypto` nouveau dans ces deux sous-lots :
la validation de forme du JSON est celle d'un protocole, comme celle du XML de WebDAV ; les modules traduisent
`ConvertError` en leurs codes au 20g et au 20i.

## 16. Sous-lot 20g : synchronisation JMAP et contacts JMAP — **validé par le CTO le 2026-12-31 (délégation) ; fait et validé**

Contacts : RFC 9610, relue pour ce plan. Agendas : ce sous-lot prépare leur synchronisation en base ; leurs méthodes
restent au 20h et au 20i (§17). Partage (`shareWith`, RFC 9670) et push : 20j.

### 16.1 Ce que cela apporte, et dans quel ordre

Le webmail et tout logiciel JMAP lisent, cherchent, créent et modifient les contacts, sur les mêmes fiches que
CardDAV : mêmes numéros, mêmes quotas, mêmes droits.

| Étape | Contenu | Attend | Taille |
| :--- | :--- | :--- | :--- |
| **20g-1** | socle en base des deux modules : suppressions par identifiant, numéro d'arrivée, états de compte, changements, lectures par identifiant | rien | M |
| **20g-2a** | ce que les deux étapes suivantes ont sans `lyxal_jmap` : fonctions du §16.4, `public_edits`, photos, recherche | 20g-1 | M |
| **20d** | **fait** : crate `lyxal_jmap` (§2.2) | une pause du lot 12 | S |
| **20g-2** | contacts en lecture : `AddressBook/get`, `/changes`, `ContactCard/get`, `/changes`, `/query`, `/queryChanges`, photos à télécharger | 20g-1, 20d | M |
| **20g-3** | contacts en écriture : `AddressBook/set`, `ContactCard/set`, `/copy`, photos téléversées | 20g-2 | M |

**Tout est fait** (réalisation et mesures : 20g-2 au §16.11, 20g-3 au §16.12). Une étiquette et un rapport par étape.

### 16.2 Le défaut à corriger d'abord : suppressions perdues

Une pierre tombale est rangée par **nom** et retirée quand le nom renaît. Pour CardDAV et CalDAV, c'est juste. Pour
JMAP, supprimer la fiche `a.vcf` puis en créer une autre sous `a.vcf` ferait disparaître la suppression : le client
garderait pour toujours une fiche qui n'existe plus. Le champ `object` / `card` prévu au §3.2 ne suffit donc pas.

| Table | Changement |
| :--- | :--- |
| `contacts_tombstone`, `calendar_tombstone` | `name` devient facultatif : effacé, et non la ligne, quand le nom renaît ; `card` / `object` : ce qui a quitté le carnet ou l'agenda, absent pour un simple renommage ; `create_seq` : numéro qu'il y avait à son arrivée. Une ligne sans nom ni objet est retirée |
| `contacts_card`, `calendar_object` | `create_seq` : numéro d'arrivée dans le carnet ou l'agenda **actuel**, posé par la garde |
| Index | `(book, name)` reste unique : essayé sur 3.3.4, plusieurs lignes sans nom y tiennent et deux mêmes noms sont refusés ; `(card)` nouveau |

Un objet qui part et revient laisse ses pierres tombales : c'est elles qui disent si le client le connaissait.
`fn::contacts_changes` et `fn::calendar_changes` ne rendent que les lignes qui ont un nom : **rien ne change pour DAV**.

Mesuré avant le changement (`surreal` 3.3.4, vrai schéma, carnet et agenda de 10 000, 30 écritures, médiane) : une
suppression 45 à 49 ms et la reprise d'un nom 38 à 46 ms sur RocksDB, contre 27 à 32 ms pour une autre écriture ;
18 à 26 ms sur SurrealKV. Après, avant et après rejoués en alternance sur la même machine chargée (contacts, RocksDB,
deux passages au plus calme) : reprise d'un nom 26 ms contre 32 à 35 ; suppression 27 contre 29 à 31 ; création,
modification, renommage et déplacement à 2 ms près. SurrealKV : aucun écart visible au-delà du bruit. La purge coûte comme
avant 7 ms par ligne sur RocksDB, 2 à 3 sur SurrealKV. La garde ne cherche plus de ligne à effacer là d'où part l'objet : un nom porté n'en a pas.

**Précision du CTO** : ces lignes sans nom suivent la même purge et la même borne `floor` que les autres ; une fiche reprise
dix fois sous le même nom ne laisse donc que des lignes bornées par la purge.

### 16.3 État et changements

**Contacts et événements.** L'état est composé (§3.6), sans aucune écriture de plus. Pour chaque carnet visible :
12 caractères tirés de `lyxal_crypto::blake3` sur son identifiant et son époque, puis son numéro. Un carnet dont
l'époque change devient donc inconnu, sans règle à part. En cours de pages, l'état garde aussi le numéro de départ
(`base`, comme au 12a), sans quoi un objet créé avant une coupure et modifié après serait dit « modifié » à un client
qui ne l'a jamais reçu. Environ 20 caractères par carnet, 1 Kio pour 50.

| Constat depuis l'état | Réponse |
| :--- | :--- |
| carnet connu du client, plus visible, d'une autre époque, ou état sous `floor` (sauf si rien n'en a été reçu) | `cannotCalculateChanges` |
| carnet absent de l'état | ses fiches sont « créées » |
| fiche présente, `create_seq` au plus égal à `base` | « modifiée » |
| fiche présente, arrivée depuis, avec une pierre tombale `create_seq` ≤ `base` < `seq` dans un carnet connu du compte | « modifiée » : elle a seulement changé de place. Sans `base` < `seq`, une fiche sortie du compte avant l'état du client puis revenue serait dite « modifiée » à qui ne l'a plus |
| fiche présente, sinon | « créée » |
| pierre tombale d'une fiche encore présente dans un carnet visible du compte | rien : la fiche est dite de l'autre côté |
| objet qui n'est pas, ou plus, un événement (agendas) | jamais dit ; un événement qui devient une tâche ou une note laisse une pierre tombale sans nom, et repart d'un numéro d'arrivée neuf : « supprimé », puis « modifié » ou « créé » s'il redevient un événement |
| pierre tombale, sinon | « supprimée » si l'une des pierres tombales de la fiche dans le compte dit que le client l'avait (`create_seq` ≤ numéro reçu, `seq` > `base`), rien sinon. Toutes, et non la seule de cette page : une fiche déplacée entre deux pages puis supprimée serait oubliée |

**Carnets et agendas.** Leur état est la liste de leurs identifiants avec 8 caractères tirés de ce que la personne en
voit (nom, description, rang, abonnement, droits). `AddressBook/changes` compare deux listes : exact même quand un partage
est donné, retiré ou change de niveau, ce qu'aucun numéro ne dirait. 50 carnets : 1,5 Kio.

### 16.4 Fonctions SurrealQL

20g-1, dans les deux modules (mêmes formes, `calendar` et `object` au lieu de `book` et `card`), pour la session
système au nom de `person`, ou la personne elle-même :

| Fonction | Contrat |
| :--- | :--- |
| `fn::contacts_account_list`, `fn::calendar_account_list` | `{ person? }` → `[{ owner (NONE : carnet de l'organisation, propriétaire parti), name (son nom affiché, session système seule), books: [{ id, book, name, details, sort_order, subscribed, default, level, epoch, seq, floor, card_count }] }]`, `details` : empreinte de la description, et pour un agenda de ses alarmes par défaut, que `fn::<module>_account_details` rend à la demande ; partages jamais ouverts et ôtés de chez soi compris ; le compte de la personne d'abord, même vide. `<MODULE>_NAMES_UNAVAILABLE` si `lyxal_auth` ne rend pas les noms. Seul appel de contrôle d'une requête |
| `fn::contacts_account_changes`, `fn::calendar_account_changes` | `{ books: [{ id, since, base }] (1 000 au plus), initial: [id], limit (500, au plus 5 000), person? }` → `{ created, updated, destroyed, reached: [{ id, seq }], more }`. Le droit de lire chaque carnet est relu. `reached` : carnets qui ont avancé. `<MODULE>_NOT_FOUND` : un carnet n'est plus lisible ; `<MODULE>_SYNC_TOKEN_EXPIRED` : sous `floor` ou numéro inconnu |
| `fn::contacts_card_find`, `fn::calendar_object_find` | `{ cards (1 à 500), content, max_bytes, person? }` → `{ books: [{ id, level, epoch }], items: [{ id, book, card, content, sealed_key, too_long }] }` ; introuvable et interdit : même réponse, `id` seul. Agendas : `addresses` du propriétaire dans `books`, pour le masquage de l'hôte. Tient lieu de `_contact_get_many` du §3.6 |

**Fonction nouvelle de `lyxal_auth`** (décision 6, contrat fixé avant de coder). Aucune ne convient :
`fn::auth_organization_directory` cherche par mots et rend aussi l'adresse, `fn::auth_identity_get` rend tout.

`fn::auth_member_names({ organization, identities (1 à 200) })` → `[{ identity, name }]`, dans l'ordre demandé.
Session système seulement (`AUTH_PERMISSION_DENIED` sinon). `name` : prénom et nom, comme l'annuaire ; vide si la personne
n'en a pas. Une personne inconnue, partie, suspendue ou d'une autre organisation est simplement absente : rien ne les distingue.

20g-2 et 20g-3, `lyxal_contacts` seulement :

| Fonction | Contrat |
| :--- | :--- |
| **N** `fn::contacts_card_scan` | `{ books, uid?, after?, limit (5 000), person? }` → fiches légères pour filtrer et trier : identifiant, carnet, UID, sorte, noms, organisation, adresses, membres, dates, taille |
| **M** `fn::contacts_card_put` | `to_book` facultatif : écrit et déplace dans la même transaction ; `unique_uid` : `CONTACTS_UID_EXISTS` `{ card }` si un autre carnet du même propriétaire a cet UID (D12) |
| **M** `fn::contacts_book_create`, `_update` | `sort_order`, `subscribed` (carnet partagé seulement : c'est `hidden` à l'envers) ; un partage jamais ouvert reçoit sa vue |
| **M** `fn::contacts_book_delete` | `if_empty` : `CONTACTS_BOOK_NOT_EMPTY` |
| **N** `fn::contacts_book_default_set` | `{ book }` : date `default_at` de sa vue ; le carnet par défaut est celui de la date la plus récente, sinon le plus ancien. Une seule ligne écrite, donc aucun moment avec deux carnets par défaut |

Champs nouveaux : `contacts_view.sort_order`, `default_at` ; `contacts_card.given`, `surname`, `card_created`,
`card_updated` (dates de la fiche, demandées par les tris obligatoires de la norme) ; `contacts_card.kind` prend les six
sortes de JSContact. **En clair, rien de plus sensible que le nom affiché, qui l'est déjà.**

Core : `fn::validation_fields_execute` et les primitives déjà employées par ces modules. Aucun besoin de Core ni de
cryptographie. Codes nouveaux, avec leurs définitions : `CONTACTS_UID_EXISTS`, `CONTACTS_BOOK_NOT_EMPTY`. Événements : aucun
nouveau, les écritures publient ceux d'aujourd'hui.

### 16.5 Rust

| Où | Quoi |
| :--- | :--- |
| `lyxal_contacts::jmap` | `ContactsJmap` : `JmapService` ; comptes, états, lecture, recherche, écriture, photos ; une table d'erreurs |
| `lyxal_dav::jscontact` | `CardView::public_edits` (fait ; remplace le `restore` prévu) : écrit l'objet d'un client en gardant ce qu'il n'a pas pu voir (`vCardProps`, et `vCardParams` d'un élément de même clé). Remettre puis écrire en deux appels ne suffisait pas : des paramètres remis peuvent rendre l'écriture impossible, et il faut alors réessayer avec moins ; aujourd'hui, renvoyer `emails` en entier effacerait ces paramètres |
| `lyxal_jmap` (20d) | un service ouvre plusieurs comptes ; un contenu (`blobId`) est demandé au service qui le connaît |
| hôte | inscrit le service ; la porte accepte `mail.mailbox.access` ou `contacts.access` |

Paramètres et résultats nommés pour chaque fonction ; lectures par la session système au nom de la personne,
**écritures par la session de la personne**, comme CardDAV.

**Comptes.** Le compte personnel est commun aux services (§5.4) : identifiant du compte de courrier s'il existe, sinon
celui de l'identité, choisi par le registre et non par les contacts, qui ne connaissent pas le courrier. Recevoir
une boîte plus tard change donc cet identifiant : le client recharge tout, une fois. Un compte de plus par personne qui
partage un carnet, nommé par son nom affiché, lu par une fonction publique de `lyxal_auth` à trouver ou à
demander (§16.10, point 6).

**Écrire une fiche.** Lire le texte, `CardView::read`, appliquer le patch, `public_edits`, relire, sceller,
`fn::contacts_card_put` avec l'état lu. Si la fiche a changé entre-temps, reprendre depuis la lecture, trois fois au
plus : le patch d'un client ne vise que ce qu'il change. Nom de ressource d'une fiche neuve : son UUID et `.vcf`.
`updated` est posé par le serveur si le client ne le donne pas, et rendu.

**Photos.** Une photo du texte est rendue par un `blobId` qui porte la fiche et l'empreinte BLAKE3 de l'image, sans `uri` ;
rien n'est rangé en double. Le téléchargement relit la fiche avec les droits du moment ; photo remplacée : `404`. À
l'écriture, `blobId` désigne une photo du même compte ou un fichier téléversé. Type reconnu par les premiers octets
(JPEG, PNG, GIF, WebP, HEIC, AVIF) ; tout autre est refusé, comme la norme l'exige.

### 16.6 Méthodes

| Méthode | Traitement |
| :--- | :--- |
| `AddressBook/set` | création dans son propre compte ; `mayDelete` au seul propriétaire ; `isSubscribed: false` refusé (`forbidden`) sur son propre carnet ; `shareWith` refusé (`invalidProperties`) ; `addressBookHasContents` |
| `ContactCard/get` | `public_object()` avec `id` et `addressBookIds` (un seul, `maxAddressBooksPerCard: 1`) ; jamais `vCardProps` |
| `ContactCard/query` | tris `created`, `updated` (exigés), `name/given`, `name/surname` ; `name/surname2` : `unsupportedSort` |
| `ContactCard/queryChanges` | `cannotCalculateChanges`, sauf état inchangé ; `canCalculateChanges: false` |
| `ContactCard/set` | patch, déplacement, photo ; UID déjà pris dans le compte : `alreadyExists` avec `existingId` |
| `ContactCard/copy` | entre deux comptes, `onSuccessDestroyOriginal` compris |

**Recherche.** `inAddressBook`, `uid`, `kind`, `hasMember`, dates, et ce qui est en clair, sont jugés sans ouvrir de
texte. `phone`, `address`, `note`, `nickname`, `onlineService`, `name/surname2`, `organization` au-delà de la première,
`email` (son étiquette) et `text` demandent le texte. Il n'est ouvert que pour les fiches que le reste du filtre laisse
passer et dont la partie en clair ne répond pas déjà oui. Au-delà de la borne : `unsupportedFilter`, jamais une liste
incomplète présentée comme complète.

| Borne | Valeur | Au-delà |
| :--- | :--- | :--- |
| Objets par `/get`, `/set` | 500 | `requestTooLarge` |
| Fiches parcourues par `/query` | 50 000 | `unsupportedFilter` |
| Textes ouverts par `/query` | 5 000 et 32 Mio | `unsupportedFilter` |
| Fiche écrite | 1 Mio, photo comprise | `tooLarge` |
| Mémoire, durée | `Meter` et 30 s du lot 12 | `requestTooLarge`, `serverUnavailable` |

### 16.7 Isolement et vie privée

* Compte et droits relus à chaque requête ; un identifiant d'autrui répond comme un inconnu ; chaque fonction filtre
  par organisation **et** par personne, la session système ignorant les permissions des tables.
* Ni nom, ni adresse, ni UID, ni terme cherché dans un journal, une mesure ou une erreur.
* Un mot de passe d'application sans `contacts.access` ne voit pas la capacité ; sans `mail.mailbox.access`, pas le courrier.

### 16.8 Possibilités SurrealDB évaluées

**Refait sur le vrai schéma** (20g-1 ; 50 carnets, deux de 10 000 ; médianes en ms, machine chargée ; contacts puis agendas) :

| Lecture | RocksDB | SurrealKV |
| :--- | :--- | :--- |
| comptes de la personne | 14 à 19 ; 28 | 11 à 22 ; 13 |
| changements, rien de neuf, 50 carnets | 20 à 23 ; 29 | 17 à 27 ; 20 |
| le même, 2 carnets | 7 à 8 | non mesuré |
| page de 500, client en retard | 168 à 172 ; 215 | 108 ; 83 |
| page de 5 000, compte neuf | 206 à 238 ; 286 | 252 ; 182 |
| 500 suppressions | 210 à 240 ; 237 | 98 ; 84 |
| 500 par identifiant, sans texte puis avec | 57 et 70 ; 87 et 104 | 66 et 101 ; 61 et 75 |

Dans une fermeture, `LIMIT` ne borne pas la lecture d'un index sur 3.3.4 : 135 ms pour 501 lignes d'un carnet de 10 000, contre 8 hors
fermeture, même par une fonction appelée. La page lit donc entiers les carnets qui y tiennent à coup sûr, et hors
fermeture le premier qui déborde.

**Constat du 20g-2a** : `ORDER BY … LIMIT` relit tout l'index, même hors d'une fermeture ; sans `ORDER BY` et avec
`WITH INDEX` sur `(book, seq)`, la lecture est bornée et les numéros sortent dans l'ordre (mémoire, RocksDB,
SurrealKV). RocksDB, médianes en ms : page de 500 en retard 140 au lieu de 168 à 172, première page de 500 d'un compte
neuf 33 au lieu de 108. `fn::contacts_card_scan`, carnet de 10 000, session système : page de 500 en 21, de 5 000 en
120 ; 20 060 fiches en 650 ; un `UID` en 11. Par la session de la personne, 20 000 fiches prennent 10 s (permissions
jugées ligne à ligne) : la recherche lit par la session système. 5 000 textes d'1 Kio lus en JSContact : 0,45 s.

**Changements sans rien de neuf, 50 carnets** : 20 à 22 ms contre 15 visés, 7 à 8 pour 2 carnets. Le temps est
dans l'interprète, pas dans les lectures : contrôle des 50 marques par `lyxal_core` 7 à 10, droits et carnets 5, session
2, comparaison des états le reste. Seul l'abandon du contrôle des marques gagnerait assez, et §5.7.8 l'exclut. **Accepté par le
CTO le 2026-12-31 (délégation)** : le contrôle par `lyxal_core` reste, l'objectif devient 25 ms sur RocksDB pour 50 carnets.

**Listes et changements de CardDAV et CalDAV** (`_card_list`, `_object_list` sans période, `_changes`) : `ORDER BY … LIMIT`
relisait tout ce qui suit le curseur ; l'index imposé, sans `ORDER BY`, borne la lecture et rend le même ordre. 10 000 fiches,
médianes en ms, avant → après :

| Lecture, au nom de la personne | Contacts, RocksDB | Contacts, SurrealKV | Agendas, RocksDB | Agendas, SurrealKV |
| :--- | :--- | :--- | :--- | :--- |
| Liste, première page de 1 000 | 399 → 109 | 427 → 112 | 403 → 99 | 356 → 103 |
| Liste, première page de 100 | 403 → 53 | 410 → 52 | 357 → 53 | 362 → 47 |
| Première synchronisation, 1 000 | 442 → 139 | 446 → 142 | 407 → 123 | 401 → 139 |
| 9 000 changements de retard, 1 000 | 378 → 232 | 380 → 193 | 352 → 178 | 346 → 200 |
| 10 changements de retard, ou aucun | 8 à 11 | 8 à 9 | 10 à 13 | 7 à 12 |

`fn::calendar_object_list` avec une période garde `ORDER BY name` : l'index des fins ne rend pas les noms dans l'ordre.

Premiers essais, sur `surreal` 3.3.4, RocksDB, tables réduites à ces champs, un carnet de 10 000 fiches parmi 20 000, quatre
passages, machine chargée : ordres de grandeur, à refaire sur le vrai schéma.

| Possibilité | Décision proposée |
| :--- | :--- |
| Index `COUNT` pour `total` (question du §7) | non retenu : `card_count` existe déjà, tenu par la garde ; compter 10 000 fiches par l'index `(book, seq)` prend de toute façon 4 à 8 ms |
| Index composé `(book, seq)` | **utilisé** : 5 000 fiches légères en 38 à 57 ms ; filtrer 10 000 fiches sur un champ sans index, 50 à 78 ms. Pas d'index sur les noms |
| Lecture par identifiant | **utilisée** : 500 fiches en 9 à 13 ms, une par une |
| Index unique `(book, uid)` | **utilisé** : un UID cherché dans 50 carnets, 2 à 6 ms. Un index unique par personne refuserait un `COPY` CardDAV permis (§7) |
| Lien `card.book` depuis la pierre tombale | **utilisé** : 500 suppressions et leur place actuelle en 3 à 7 ms, contre 7 à 15 ms par sous-requête |
| États des carnets | lus à la demande : 50 carnets en 0,3 ms ; aucun compteur par personne |
| Relations | **utilisées**, inchangées (`contacts_access`, `calendar_access`) |
| Plein texte | gardé pour la complétion ; non retenu pour `/query` : les fiches sans adresse n'y sont pas, et les textes sont chiffrés |
| Vecteurs `HNSW` | sans objet : recherche de mots |
| `LIVE SELECT` | au 20j, avec le push |
| `CHANGEFEED`, `SHOW CHANGES` | non retenu : commande de premier niveau, aucun filtre par personne (essais du 12a) |
| Séquences, vues, `COMPUTED` | non retenues : §7, et un champ `COMPUTED` ne s'indexe pas (essai du 12a) |
| `DEFINE EVENT`, permissions, transactions | **utilisés** : la garde pose `create_seq` et les pierres tombales dans l'écriture ; champs nouveaux sous les permissions de leur table |
| `DEFINE ACCESS`, `FLEXIBLE`, objets imbriqués | sans objet : aucune donnée libre nouvelle |

### 16.9 Essais et mesures

| Domaine | Essais |
| :--- | :--- |
| SurrealQL | chaque fonction, chaque code, propriétaire, lecteur, écrivain, étranger, autre organisation ; **nom supprimé puis repris**, aller et retour entre carnets, purge des pierres tombales ; essais DAV existants inchangés. Nouveaux fichiers répétés 30 fois |
| Modèle aléatoire | écritures CardDAV et JMAP mêlées, clients à plusieurs tailles de page qui n'appliquent que les réponses, état final comparé à une lecture entière ; graine affichée |
| Conversion | `public_edits` sur le corpus et le modèle du 20e : renvoyer tel quel l'objet public, entier ou élément par élément, ne change pas le texte |
| JMAP en HTTPS | chaque méthode, bornes, photo, fiche modifiée pendant l'écriture, partage retiré entre deux requêtes, personne sans boîte de courrier |

| Mesure, version optimisée | Objectif |
| :--- | :--- |
| `ContactCard/get` de 500 fiches | ≤ 700 ms p95 (§9.3) |
| `ContactCard/changes` sans changement, 50 carnets, RocksDB | ≤ 50 ms p95 |
| `ContactCard/query` sur 10 000 fiches, sans texte à ouvrir | ≤ 450 ms p95 |
| `ContactCard/set` d'un nom | ≤ 1,5 fois la même écriture en CardDAV, mesurée au même moment |
| Enregistrement CardDAV | + 2 ms au plus (`create_seq`, pierre tombale) |

### 16.10 Décisions à prendre

| N° | Question | Recommandation | Autre voie |
| :--- | :--- | :--- | :--- |
| **1** | Pierre tombale sans nom quand le nom renaît (§16.2) | oui | table de suppressions à part pour JMAP : deux vérités à tenir |
| **2** | Ce que voit un client de ce que JSContact ne sait pas dire | rien ; c'est gardé, et remis à l'écriture | montrer `vCardProps` : le client peut l'effacer sans le vouloir |
| **3** | Prénom, nom de famille et dates de fiche en clair | oui : trier sans ouvrir 10 000 textes | laissés chiffrés ; tri par nom refusé |
| **4** | Recherche au-delà de 5 000 textes à ouvrir | refusée (`unsupportedFilter`) ; index à jetons opaques, comme le courrier, si le besoin se montre | cet index dès maintenant : un sous-lot de plus |
| **5** | Photo pour une personne sans boîte de courrier | `data:` dans la fiche seulement : le téléversement appartient à `lyxal_mail` | téléversement neutre, hors de `lyxal_mail` : à voir au webmail |
| **6** | Nom d'une personne qui partage un carnet | fonction publique de `lyxal_auth` limitée au nom, pour l'hôte, si aucune ne convient | `fn::auth_identity_get`, qui rend aussi identifiants et adresses : plus que nécessaire |
| **7** | `ContactCard/queryChanges` | jamais calculé : le client refait sa recherche | calcul pour les seuls filtres par carnet |

**Les sept recommandations sont validées (2026-12-31), avec ces précisions :**

* **1** : purge et `floor` communs (§16.2), coût mesuré avant et après.
* **4** (20g-2) : le refus se dit au client dans un texte clair, et une mesure compte ces refus, sans le terme cherché : elle
  dira si l'index à jetons devient utile.
* **6** : `fn::auth_member_names`, contrat au §16.4.
* Chaque fonction nouvelle filtre par organisation **et** par personne, avec un essai « autre organisation ».
* `_account_changes` : pages coupées pendant création, modification, suppression, reprise du nom et déplacement, toujours
  comparées à une lecture entière.
* Une écriture qui compte puis crée prend le tour (`contacts_turn`, `calendar_turn`). Le 20g-1 n'en ajoute aucune.
* Les essais CardDAV et CalDAV existants ne changent pas.

* **Validé le 2026-12-31 (délégation), fait au 20g-3** : en JMAP, écrire par identifiant dans un carnet partagé masqué ou
  jamais ouvert est permis si le niveau le permet ; `fn::contacts_book_open` crée la vue. CardDAV ne change pas.
* Reportées à leur premier appelant (20g-2 et suivants ; aucun au 20d) : les méthodes Rust de `_book_default_set`, `to_book`, `unique_uid`, `if_empty` et `_object_find`.
* Un carnet neuf dont la première page s'arrête sous `floor` fait tout relire une fois (`_SYNC_TOKEN_EXPIRED`) ; un identifiant
  arrivé puis parti pendant une suite de pages peut être dit supprimé sans avoir été dit créé (RFC 8620 §5.2 : permis).

**Validé par le CTO le 2027-01-01 (délégation) :**

* objectifs p95 de 50 ms pour `/changes` et de 450 ms pour `/query` (RocksDB, 10 000 fiches, 50 carnets) ; les droits restent
  relus à chaque requête, aucun compte n'est gardé en mémoire ;
* notifications des contacts et des agendas au 20j, par une source propre en `LIVE SELECT`, sans étape intermédiaire ;
* le téléversement reste au courrier ; sans boîte, photo en `data:` dans la fiche ;
* `shareWith` : `null` tant que le partage (17b) n'existe pas, `invalidProperties` pour toute autre valeur écrite. C'est la règle
  de la RFC 9610 §2, et c'est cohérent avec `mayShare` faux ;
* le poids `clear_bytes` est rangé dans la fiche et part avec le 20g-3 : le dépassement mesuré sans lui (7 %) porte sur une route
  éteinte par défaut.

Points incertains : aucun logiciel tiers de contacts JMAP n'est encore choisi
pour les essais réels ; un UID écrit au même instant dans deux carnets du compte peut passer deux fois, cas déjà toléré
depuis CardDAV (D12).

### 16.11 Réalisation du 20g-2 (lecture)

`lyxal_contacts::jmap`, inscrit par l'hôte derrière `[jmap] contacts`, éteint par défaut. Choix faits en l'écrivant :

* condition de filtre inconnue : `invalidArguments`, comme le courrier ; `unsupportedFilter` reste pour les bornes ;
* une personne qui n'a jamais ouvert ses contacts a un compte vide : lire par JMAP ne crée pas de carnet ;
* push : `EventSource` et WebSocket ne suivent que le courrier, sans lui ils répondent `404` ; les contacts, au 20j.

Mesures en version optimisée, `surreal` 3.3.4 sur RocksDB, 10 000 fiches, 50 carnets, machine partagée peu chargée :

| Mesure | Médiane | p95 | Objectif |
| :--- | :--- | :--- | :--- |
| `ContactCard/get`, 500 fiches | 185 ms | 198 ms | ≤ 700 ms, tenu |
| `ContactCard/changes`, rien de neuf | 32 ms | 40 ms | ≤ 50 ms, tenu |
| `ContactCard/changes`, page neuve de 500 | 68 ms | 73 ms | — |
| `AddressBook/get`, 50 carnets | 34 ms | 39 ms | — |
| `ContactCard/query`, toutes, triées | 397 ms | 431 ms | ≤ 450 ms, tenu |
| `ContactCard/query`, par nom | 371 ms | 394 ms | ≤ 450 ms, tenu |
| `ContactCard/query`, 1 030 textes ouverts | 1,0 s | 1,0 s | — |

* Quand d'autres programmes occupent les quatre cœurs, ces temps doublent environ (recherche : 0,8 s au p95).
* Par JMAP s'ajoute à la fonction des changements l'ouverture des comptes, 33 ms en médiane à
  elle seule, refaite à chaque requête pour relire les droits.
* Recherche : deux pages de 5 000 fiches, environ 165 ms chacune. `fn::contacts_card_scan` lit désormais hors d'une fermeture le plus
  gros carnet qui tient dans la page, et projette en lisant : 15 à 35 % de moins par page, mesuré sur la même base.

### 16.12 Réalisation du 20g-3 (écriture)

Un objet par transaction ; `ifInState` comparé dans celle de la première écriture ; fiche relue et patch refait si elle a changé,
trois fois au plus ; issue inconnue jamais rejouée ni annoncée comme un succès. Choix faits en l'écrivant :

* une écriture étrangère passée entre deux objets rend `oldState` `null` : le client relit les changements ;
* la première écriture d'une personne ouvre ses contacts, carnet par défaut compris ; lire ne crée toujours rien ;
* `lyxal_jmap` traduit `fromAccountId` comme `accountId`, et classe l'issue de chaque écriture (`Call::write`) ;
* `clear_bytes`, poids en clair d'une fiche, est calculé par le schéma à chaque écriture, d'où qu'elle vienne : personne ne peut le
  fournir. Une fiche sans poids arrête la page en erreur.

Mesures en version optimisée, `surreal` 3.3.4 sur RocksDB, 10 000 fiches, 50 carnets. Recherche triée, médiane / p95 :

| Forme | Toutes, triées | Par nom | Machine |
| :--- | :--- | :--- | :--- |
| avant la réservation à la taille réelle | 392 / 432 ms | 364 / 414 ms | peu chargée |
| page pesée à la lecture | 448 / 482 ms | 449 / 466 ms | peu chargée |
| `clear_bytes` rangé, forme presque identique à la finale | 376 / 389 ms | 362 / 376 ms | peu chargée |
| `clear_bytes` rangé, forme finale, meilleur des six passages | 452 / 480 ms | 432 / 441 ms | partagée, charge de 4 à 7 pour quatre cœurs |

**L'objectif de 450 ms n'est pas prouvé pour la forme finale** : ses autres passages donnent de 530 à 730 ms au p95, la même base
mesurée sans `clear_bytes` au même moment 590 et 990 ms. Laissé « non prouvé » par le CTO le 2027-01-01 (délégation), à
remesurer sur une machine au repos.

Écritures, même passage, médiane / p95 :

| Écriture | CardDAV | JMAP | Rapport des médianes |
| :--- | :--- | :--- | :--- |
| fiche changée | 52 / 72 ms | 84 / 105 ms | 1,6 |
| fiche neuve | 57 / 79 ms | 102 / 131 ms | 1,8 |

**L'objectif de 1,5 n'est pas tenu ; écart accepté par le CTO le 2027-01-01 (délégation)**, les droits étant relus à chaque
requête. L'ouverture des comptes, refaite à chaque requête pour relire les droits, compte pour 29 ms ;
sans elle, les rapports seraient de 1,1 et 1,3. Une requête qui écrit plusieurs fiches ne la paie qu'une fois.

`ContactCard/changes` sans rien de neuf : 26 / 38 ms, tenu ; sur machine chargée, jusqu'à 65 ms au p95.

## 17. Sous-lot 20h : agendas en JMAP — **plan validé par le CTO le 2026-12-31 (délégation)**, décisions au §17.10

`draft-ietf-jmap-calendars-36`, relu en entier pour ce plan (§1 à §7), et ses règles de vie privée. Comportements comparés à
Stalwart (`crates/jmap/src/calendar_event`, `calendar`, et son CHANGELOG) ; rien n'en est recopié.

Le §9.1 séparait la lecture (20h) et l'écriture (20i). Presque toute la difficulté est ailleurs : en base et dans les
conversions, sans JMAP. Le découpage suit donc ce qui attend `lyxal_jmap`, et le 20i devient la dernière étape. Le push, les avis,
`ParticipantIdentity`, le partage et les disponibilités restent au 20j ; `[jmap] calendars` reste éteint d'ici là (D3).

### 17.1 Ce que cela apporte, et dans quel ordre

Le webmail lit, cherche, crée et modifie les événements et chaque date d'une série, sur les mêmes objets que CalDAV : mêmes
numéros, mêmes quotas, mêmes invitations.

**Sans attendre `lyxal_jmap` :**

| Étape | Contenu | Attend | Taille |
| :--- | :--- | :--- | :--- |
| **20h-1** | base : ce que JMAP voit d'un objet (§17.2), `fn::calendar_object_scan`, écritures par identifiant, réglages d'agenda par personne | rien | L |
| **20h-2** | `lyxal_dav` : occurrences d'une série en JSCalendar, lues et modifiées une par une | rien | M |
| **20h-3** | `lyxal_calendar` : recherche avec ou sans développement des séries (`CalendarSearch`), masquage JMAP pour autrui | 20h-1, 20h-2 | M |
| **20h-4** | `lyxal_calendar` : écriture d'un événement (`EventWriter`) : patch, occurrence, dernière version envoyée, valeurs personnelles | 20h-1, 20h-2 | L |

**Après la création de `lyxal_jmap` (20d) :**

| Étape | Contenu | Attend | Taille |
| :--- | :--- | :--- | :--- |
| **20h-5** | lecture : `Calendar/get`, `/changes`, `CalendarEvent/get`, `/changes`, `/query`, `/queryChanges` ; avant de servir `/query`, `CalendarSearch` réserve ce qu'elle garde (fiches légères entières aujourd'hui) et `fn::calendar_object_scan` borne sa page en octets, comme les contacts (`Room`, `max_bytes`) | 20d, 20g-2 (états, comptes), 20h-3 | M |
| **20i** | écriture : `Calendar/set`, `CalendarEvent/set`, `/copy` | 20h-4, 20h-5, 20g-3 | M |

Une étiquette et un rapport par étape. 20h-1 et 20h-2 peuvent partir dans un ordre quelconque.

### 17.2 Trois défauts à corriger d'abord

Le socle du 20g annonce **un objet, un identifiant, le même pour tous**. C'est faux dans trois cas.

**1. Dates reçues sans leur série.** Invitée à deux dates d'une réunion hebdomadaire, une personne a un seul objet iCalendar, avec
deux `VEVENT` à `RECURRENCE-ID`. JMAP y voit **deux** événements de même `uid`. Quand la série entière arrive, le brouillon
(§5.5) exige que `/changes` dise ces deux-là supprimés et la série créée. Stalwart n'en rend qu'un, d'après le premier
`VEVENT` : l'autre date ne se voit pas.

**2. Événements secrets.** `privacy: "secret"` (`CLASS:CONFIDENTIAL`) : pour autrui, l'événement **n'existe pas** ; aucune
réponse, `/changes` comprise, ne doit le nommer. La base ne connaît pas la classe : elle est dans le texte chiffré.

**3. Valeurs personnelles.** `keywords`, `color`, `freeBusyStatus`, `alerts`, `useDefaultAlerts` sont propres à chaque
personne (§5.4 du brouillon), et leur changement ne regarde qu'elle. Notre texte est commun.

| Table | Changement |
| :--- | :--- |
| `calendar_object` | `privacy` (`public`, `private`, `secret`), lue par l'hôte dans le texte, le plus restrictif de la série ; `instances : option<array<object>>` `[{ key, create_seq }]`, dates reçues sans leur série, absent sinon ; `exact` : deux dates, début et fin de son unique occurrence si elle a un fuseau, ou une liste vide remise par l'hôte (`starts_at` et `ends_at` sont élargis de deux heures, un fuseau pouvant changer) ; absent sinon ; `event_created`, `event_updated` (tris conseillés, comme les fiches) |
| `calendar_tombstone` | `instance` : la date partie ; `secret` : ligne que seul le propriétaire voit |
| `calendar_personal` (nouvelle) | `{ tenant, identity, object, collection, seq, size, content, sealed_key }`, un par personne et par objet : ses valeurs, scellées, en JSON ; supprimée avec l'objet ou l'agenda, avec la personne, quand elle ne lit plus l'agenda, ou quand l'événement devient secret |
| `calendar_inbox` | `personal_seq` : dernier numéro des valeurs personnelles de cette personne ; `personal_size` : leur volume |
| `calendar_view` | `visible`, `timezone` (sinon celui du propriétaire), `availability` (`all`, `attending`, `none`) qui **remplace** `transparent` |
| `calendar_announced` (nouvelle) | dernière version envoyée aux invités quand elle n'est plus la version rangée (§17.5) : `{ tenant, object, collection, content, sealed_key }`, un au plus par objet, sous la même clé ; sans texte : jamais annoncée. Une table à part de `calendar_body` : les lectures n'en paient rien, et le rescellement la parcourt comme les autres |
| `calendar_object` | `announced : option<int>` : taille de cette version (0 : jamais annoncée ; absent : tout est annoncé) ; `draft` : brouillon demandé par son auteur (`isDraft`) |

**Règle unique**, tenue par la garde de l'objet : quand ce que JMAP voit change de nature (une date part ou arrive, la série remplace
ses dates, l'événement devient secret ou cesse de l'être), l'ancienne forme laisse une pierre tombale sans nom et la nouvelle
repart d'un numéro d'arrivée neuf. C'est le mécanisme du 20g-1 pour un événement qui devient une tâche. D'où, sans autre calcul :

| Changement | Propriétaire | Autres lecteurs |
| :--- | :--- | :--- |
| public → secret | « modifié » | « supprimé » |
| secret modifié, puis supprimé | « modifié », « supprimé » | rien |
| secret → public | « modifié » | « créé » |
| une date reçue de plus, sans la série | cette date « créée », les autres « modifiées » | idem |
| dates remplacées par la série | dates « supprimées », série « créée » | idem |

Le classement est celui du 20g-1 : connu par une pierre tombale et présent, « modifié » ; présent et arrivé depuis, « créé » ;
connu et absent pour cette personne, « supprimé ». Une ligne `secret` n'est lue que pour le propriétaire.

DAV ne lit que les lignes qui ont un nom : **rien ne change pour CalDAV**, et un événement ordinaire n'écrit rien de plus.

**Agendas de tâches** (`VTODO` seul, comme en crée un téléphone) : jamais rendus, JMAP ne connaissant que les événements.

**Toujours calculés, jamais supposés.** `privacy`, `instances` et `exact` sont **obligatoires** dans chaque fonction qui écrit un texte :
un appelant qui en oublie un est refusé (`CALENDAR_INVALID_PARAMETERS`), rien ne vaut « public » par défaut. L'hôte les calcule
en un seul endroit, `CalendarText`, que prennent toutes les voies : CalDAV, `COPY`, import, iMIP, réponses et contre-propositions, échecs
d'envoi, JMAP ; `MOVE` ne touche pas au texte et garde ceux de la fiche. Une classe inconnue ou illisible vaut `private` (RFC 5545 §3.8.1.3).

### 17.3 Identifiants et état

| Objet JMAP | Identifiant |
| :--- | :--- |
| événement ou série | la clé de la fiche, déjà conforme (lettres et chiffres) |
| date reçue sans sa série | `<clé>_20250305T090000` : sa date d'origine, à l'heure de la série ; `baseEventId` nul |
| occurrence développée | même forme, `baseEventId` = la série ; jamais dans `/changes` |

Un seul format, lisible par `/get` et `/set` sans rien ranger ; la fiche dit lequel des deux derniers c'est. Une série dont la
règle change garde le même identifiant pour une date d'origine qui existe encore ; une autre répond `notFound`.
La date est celle qu'écrit le texte, à son heure locale, quel que soit le fuseau ; deux occurrences à
la même heure lors du retour à l'heure d'hiver ont donc le même, limite du format lui-même : la première est rendue.

**État des événements** : celui du §16.3, plus le numéro `personal_seq` de la personne ; un objet dont seules ses valeurs ont
changé est « modifié » pour elle seule. **État des agendas** : liste d'identifiants et d'empreintes du §16.3, sur les propriétés du
§17.6. **`queryState`** : état des événements et version des fuseaux.

### 17.4 Fonctions SurrealQL

Session système au nom de `person`, ou la personne elle-même ; écritures par la personne, sauf celles qui portent des messages, comme
CalDAV. Chaque fonction filtre par organisation **et** par personne.

| Fonction | Contrat |
| :--- | :--- |
| **N** `fn::calendar_object_scan` | `{ calendars (1 000), from?, until?, uid?, after?, limit (5 000), person? }` → `{ items: [{ id, collection, uid, starts_at, ends_at, recurring, exact, instances, privacy, event_created, event_updated, size }], next }`. Événements seulement ; un secret n'est rendu qu'au propriétaire |
| **M** `fn::calendar_account_list` | `color`, `timezone`, `visible`, `availability`, `details` ; agendas sans `VEVENT` ôtés ; `personal_seq` du compte |
| **M** `fn::calendar_account_changes` | `personal: { since }` ; `created`, `updated`, `destroyed` deviennent `[{ id, instance }]` ; les lignes `secret` au seul propriétaire. Une page se coupe entre deux objets ; un objet qui dépasse seul la page : `CALENDAR_SYNC_TOKEN_EXPIRED` |
| **M** `fn::calendar_object_find` | `privacy`, `instances`, valeurs personnelles de la personne ; un secret d'autrui répond comme un inconnu |
| **M** `fn::calendar_object_put` | `privacy`, `instances`, `exact` obligatoires ; dates de l'événement ; `to_calendar` ; `unique_uid` : `CALENDAR_UID_EXISTS` `{ object }` (D12) si la personne a le droit de voir cet objet, sinon `CALENDAR_ACCESS_DENIED` sans détail, le refus de n'importe quelle écriture ; `invitations` : `held` (écrit sans prévenir : la version envoyée est gardée), `sent` (invités prévenus : elle est effacée), absent (inchangée) ; `draft` |
| `fn::calendar_object_delete` | inchangée : l'hôte lit la version envoyée comme point de départ des annulations |
| **N** `fn::calendar_personal_set` | `{ object, values: { personal, expected (numéro lu), size, content, sealed_key }, person? }` → `{ personal, seq }` ; `CALENDAR_CHANGED` ; droit : lire l'objet, et public s'il est à autrui. Prend le tour (`calendar_turn`) |
| **N** `fn::calendar_collection_open` (interne) | agenda partagé masqué ou jamais ouvert : la vue est créée ou remontrée, comme `fn::contacts_book_open` |
| **M** `fn::calendar_collection_create`, `_update` | `visible`, `availability`, `own_timezone` (celui d'un lecteur ; `timezone` reste celui du propriétaire), `subscribed`, et `id` au lieu de l'adresse |
| **M** `fn::calendar_collection_delete` | `if_empty` : `CALENDAR_NOT_EMPTY` |
| `fn::calendar_inbox_settings_set` | inchangée : c'est déjà le choix de l'agenda par défaut |
| **M** `fn::calendar_key_reseal_list`, `fn::calendar_key_reseal` | valeurs personnelles et versions envoyées comprises |
| **M** `fn::calendar_busy_people`, `_busy_calendars` | `availability: "attending"` : rend la règle, l'hôte ne compte que les réunions acceptées ou provisoires |

**Quota.** Les deux textes nouveaux comptent dans le volume d'une personne (`quota_bytes`), par des compteurs tenus dans la transaction de
l'écriture. La version envoyée compte pour le **propriétaire** de l'agenda, avec la fiche (`total_size`) ; les valeurs personnelles pour
**qui les écrit** (`calendar_inbox.personal_size`), sinon un lecteur rangerait 64 Kio par objet d'autrui sans limite. Rendus à la
suppression de l'objet ou de l'agenda, au retrait du partage et au départ de la personne.

**Valeurs personnelles et droits.** Un partage retiré ou ramené sous la lecture les efface **dans la même transaction** : rendu plus tard,
elles ne reviennent pas. Qui retire un partage ne lit pas forcément les rôles des autres : dans le doute, elles sont effacées, au
risque qu'une personne qui lit encore par un autre rôle reparte de valeurs vides. Un rôle ou une adhésion perdus sont vus par la
maintenance. Personne supprimée : tout part avec elle.

**Rotation des clés.** `lyxal_calendar` est déjà inscrit au registre des utilisateurs de la clé « fichiers »
(`fn::secrets_key_user_declare`), et une clé retirée n'est libérée que quand `fn::calendar_key_reseal_list` ne rend plus rien : les deux
tables nouvelles y entrent, et un essai par table vérifie que la clé n'est pas libérée avant.

`fn::calendar_account_changes` fait déjà 74 lignes : la lecture des lignes et leur classement deviennent deux fonctions
internes. Codes nouveaux avec leurs définitions : `CALENDAR_UID_EXISTS`, `CALENDAR_NOT_EMPTY`. Événements : aucun nouveau ; une
valeur personnelle n'en publie pas avant le 20j.

### 17.5 Rust

**`lyxal_dav::jscalendar` (20h-2)**, trois fonctions sur ce que `edits` sait déjà faire :

```rust
impl EventView<'_> {
    /// Occurrences d'une fenêtre, triées ; `complete` faux si le budget ou la borne les a coupées.
    pub fn occurrences(&self, window: &Window, zones: &ZoneResolver, budget: &mut Budget) -> EventOccurrences;
    /// Occurrences entières à leurs dates d'origine : `start` et `recurrenceId` posés, sans règle ni exceptions.
    pub fn occurrences_at(&self, object: usize, keys: &[RecurrenceKey], zones: &ZoneResolver, budget: &mut Budget)
        -> Result<Vec<Option<Object>>, ConvertError>;
    /// Série dont ces occurrences disent ce qui est voulu, ou ne sont plus (`None`) : à remettre à `edits`.
    pub fn with_occurrences(&self, object: usize, changes: &[(RecurrenceKey, Option<&Object>)], zones: &ZoneResolver,
        budget: &mut Budget) -> Result<Object, ConvertError>;
}
```

Les dates viennent de `recur::expand`, donc du texte : une série à plusieurs règles ou à fuseau inconnu, dont le JSON ne montre pas
toutes les dates (§15.3), est **développée juste**. Une seule limite : modifier une de ses dates n'est possible que si elle est déjà
une exception, et sans la déplacer ; sinon `invalidProperties`, avec la raison.

**`lyxal_calendar`** :

| Où | Quoi |
| :--- | :--- |
| `search` (20h-3) | `CalendarSearch::run(EventSearch { person, calendars, filter, sort, expand, zone })` → `[{ object, instance }]` ; jugement à trois états et bornes de `lyxal_contacts::search` |
| `view` (20h-3) | ce qu'une personne voit d'un événement (§17.7) ; `privacy` reste seul juge de ce que CalDAV montre |
| `event` (20h-4) | `EventWriter` : lire, appliquer le patch, `edits`, relire, invitations, sceller, ranger ; reprise trois fois si l'objet a changé. La boucle est celle de `dav::store`, sortie du fichier de CalDAV et partagée : **une seule voie d'écriture** |
| `personal` (20h-4) | valeurs personnelles : séparées de l'objet voulu avant l'écriture, reposées à la lecture |
| `jmap` (20h-5, 20i) | `CalendarJmap` : `JmapService`, une table d'erreurs, aucune règle propre |

`lyxal_contacts::search` et celle-ci ont en commun les mots cherchés (`words`) et l'arbre à trois états. Les deux modules ne se connaissent
pas ; ces 150 lignes pures passent dans `lyxal_dav` (`query`), que les deux utilisent déjà.

**Valeurs personnelles.** Celles du **propriétaire** restent dans le texte, où ses téléphones les lisent. Celles d'un autre lecteur
sont dans `calendar_personal` ; il ne reçoit jamais celles du propriétaire, seulement les valeurs par défaut, comme l'exige le
brouillon. Au plus 64 mots clés, 32 alertes, 128 occurrences par objet et 64 Kio, bornes voisines de Stalwart.
CalDAV ne change pas : l'alarme qu'un délégué pose par CalDAV reste commune (écart déclaré, aujourd'hui déjà).

**Alarmes par défaut** d'un agenda : une seule vérité, les propriétés CalDAV `default-alarm-vevent-datetime` et `-date` que les
téléphones écrivent déjà dans la vue ; JMAP les lit et les écrit en `Alert`. `useDefaultAlerts` va dans le texte par `JSPROP`
(propriétaire) ou dans `calendar_personal` ; aucune copie d'alarme n'est ajoutée au texte.

**Écrire sans prévenir** (`sendSchedulingMessages: false`, la valeur par défaut) et `isDraft` : même mécanisme. La première écriture
non annoncée d'une réunion garde dans `announced` la version que les invités ont, vide s'ils n'en ont aucune. La prochaine écriture
qui prévient, par JMAP ou par **CalDAV**, compare à elle, envoie ce qui manque et l'efface. Sans cela, un déplacement rangé
sans message ne serait jamais annoncé. Elle n'est effacée que dans la transaction qui met les messages en file : un plafond atteint, un
objet changé ou une panne annulent les deux, et l'écriture suivante repart d'elle. Un courrier refusé **après** la mise en file se dit à
l'organisateur (`SCHEDULE-STATUS`), comme pour toute réunion. `isDraft` est vrai quand `announced` est vide et que l'auteur l'a demandé ; un logiciel CalDAV qui enregistre
un brouillon l'envoie, comme il le ferait d'une réunion neuve.

**Ce que le serveur pose** (§5.9 du brouillon), avant `edits` :

| Propriété | Règle |
| :--- | :--- |
| `uid`, `created`, `version`, `@type` | posés s'ils manquent à la création ; `uid` ne change plus ensuite |
| `updated` | heure du serveur si l'on est l'origine, jamais sinon |
| `sequence` | + 1 si l'on est l'origine et qu'une propriété commune change |
| `utcStart`, `utcEnd` | traduits en `start`, `duration` ; sans fuseau : celui de l'agenda, sinon `Etc/UTC` ; avec `start` ou `duration` : `invalidProperties` |
| `organizerCalendarAddress` | posé quand des participants arrivent : adresse principale du propriétaire |
| `method`, propriétés interdites dans une exception | `invalidProperties` |
| `acknowledged` d'une alerte | jamais une exception nouvelle : va à la série |

`isOrigin` : pas d'organisateur, ou l'une des adresses du propriétaire (`fn::calendar_schedule_context`).

### 17.6 Méthodes et bornes

**Calendar.** `name`, `color`, `sortOrder`, `isVisible`, `timeZone`, `includeInAvailability`, alarmes par défaut : par personne.

| Niveau chez nous | Droits rendus |
| :--- | :--- |
| `freebusy` | agenda absent |
| `read`, `respond` | `mayReadFreeBusy`, `mayReadItems`, `mayUpdatePrivate` |
| `write`, `manage` | en plus `mayWriteAll`, `mayWriteOwn`, `mayRSVP` |
| propriétaire | en plus `mayDelete` ; `mayShare` au 20j |

`Calendar/set` : création chez soi seulement ; `onDestroyRemoveEvents` sinon `calendarHasEvent`, **jamais de message** (CalDAV, lui,
prévient : RFC 6638) ; `onSuccessSetIsDefault` ; désabonnement d'un partage = `hidden`, refusé sur le sien ; `shareWith` :
`invalidProperties` ; nom CSS d'une couleur rangé en `#RRGGBB` et rendu ainsi.

| Méthode | Traitement |
| :--- | :--- |
| `CalendarEvent/get` | les quatre arguments du brouillon ; un texte n'est lu et ouvert qu'une fois pour toutes ses occurrences ; `utcStart`, `utcEnd` et `iCalendar` sur demande seulement ; `recurrenceRule` et `recurrenceOverrides` nuls sur une occurrence |
| `CalendarEvent/changes` | §17.2 et §17.3 |
| `CalendarEvent/query` | tous les filtres ; tris `id`, `uid`, `start`, `created`, `updated` ; `expandRecurrences` avec un seul `FilterCondition` à `before` et `after`, sinon `invalidArguments` ; `canCalculateChanges: false` |
| `CalendarEvent/queryChanges` | `cannotCalculateChanges`, sauf état inchangé |
| `CalendarEvent/set` | suppressions, puis modifications, puis créations, chacune dans sa transaction : remplacer des dates par leur série passe ainsi en un appel. Série et une de ses occurrences dans le même appel : `invalidProperties` pour les deux. Plusieurs occurrences d'une série : une seule écriture. Création d'une date sans sa série dont l'`uid` a déjà un objet de même nature : ajoutée à cet objet |
| `CalendarEvent/copy` | entre deux comptes ; `private` d'autrui : `forbidden`, `secret` : `notFound` ; jamais de message |
| `CalendarEvent/parse` | non servie, capacité non annoncée ; à voir avec le webmail |

Le filtre `after` porte sur la **fin** (strictement après), `before` sur le **début** (strictement avant), dans le fuseau demandé.
Développé, toutes les conditions valent pour la même occurrence ; sinon chacune peut en trouver une autre. Texte sans casse
ni accents, mots tous exigés, phrase entre guillemets.

| Borne | Valeur | Au-delà |
| :--- | :--- | :--- |
| Objets par `/get`, `/set` | 500 | `requestTooLarge` |
| Fenêtre développée (`maxExpandedQueryDuration`) | `P366D` | `expandDurationTooLarge` |
| Occurrences d'une série, d'une requête | 3 000, 20 000 | `cannotCalculateOccurrences`, jamais une liste coupée |
| Fiches parcourues, textes ouverts par `/query` | 50 000 ; 5 000 et 32 Mio | `unsupportedFilter`, texte clair, compté par une mesure |
| `maxCalendarsPerEvent`, `maxParticipantsPerEvent` | 1, 200 | `invalidProperties` |
| `minDateTime`, `maxDateTime` | années 1 et 9999 | `invalidProperties` |
| Événement écrit | 1 Mio | `tooLarge` |
| Mémoire, durée, travail | `Meter`, 30 s, un `Budget` par requête, hors de la boucle asynchrone | `requestTooLarge`, `serverUnavailable` |

**Une borne vaut pour la requête entière** : une seule série mal faite ne peut occuper le nœud (CVE-2025-59045 de Stalwart).

**Quels textes sont ouverts.** Un événement qui a ses dates `exact` est jugé sur elles, tri compris (un fuseau dont la règle change après l'écriture les décale jusqu'à la prochaine). Une série, une journée entière et
une heure sans fuseau demandent leur texte : elles dépendent du fuseau de la question. `uid`, `inCalendar`, `created`, `updated` ne
l'ouvrent jamais ; un filtre de texte l'ouvre toujours, après les autres conditions.

### 17.7 Isolement et vie privée

* **Ce qu'autrui voit**, propriétaire excepté. `private` : la liste du brouillon (§3.4.3 de jscalendarbis : dates, règle,
  fuseau, `freeBusyStatus`, `sequence`, `uid`…) et ses propres valeurs ; sans titre. `freeBusyStatus` suit `privacy::show_time` :
  une date que le propriétaire a refusée est libre. `secret` : rien, nulle part, `existingId` compris.
* La recherche d'autrui porte sur ce qu'il voit : un mot du titre d'un événement privé ne le trouve pas.
* `privacy` autre que `public` refusée dans l'agenda d'autrui ; un événement privé d'autrui ne se modifie, ne se supprime ni ne se
  copie (`forbidden`).
* `hideAttendees` et `mayInviteSelf`, `mayInviteOthers` à vrai : refusés à l'écriture. `hideAttendees` reçu dans un texte est
  **respecté** à la lecture : seuls les organisateurs et soi-même sont rendus à qui n'écrit pas, et cherchés par lui ; `iCalendar`
  n'est alors pas rendu.
* Une écriture JMAP passe par les plafonds d'invitation et d'envoi de CalDAV ; aucune autre adresse de la personne n'est révélée par
  celle qui répond (§9.1 du brouillon).
* `iCalendar` rendu sur demande, refusé à l'écriture : ces lignes contourneraient les contrôles d'invitation.
* Compte et droits relus à chaque requête ; un identifiant d'autrui répond comme un inconnu, occurrence comprise.
* **Ce qui reste visible d'un secret.** Le numéro d'état d'un agenda avance quand un événement secret change : un lecteur sait que « quelque
  chose a bougé », jamais quoi, ni combien, ni quand il a lieu (accepté par le CTO ; dit au `README.md`). Vérifié sur les autres
  canaux : le nombre et le volume des objets ne sont pas rendus aux lecteurs par les fonctions de JMAP, `total` ne compte que ce que la
  personne voit, une page de changements qui n'a qu'un secret est vide, un UID déjà pris par un secret donne le refus ordinaire
  d'écriture, et le quota dit est celui de la personne elle-même. La durée d'une page varie avec ce qu'elle parcourt, secrets
  compris : non masquée, trop bruitée pour en dire plus que le numéro. Par CalDAV, un lecteur voit déjà « Occupé » (décision 3).
* `privacy`, `exact`, les dates des instances et de l'événement sont en clair : ni titre, ni lieu, ni participant, ni mot clé ne l'est.
* Ni titre, ni adresse, ni `uid`, ni terme cherché dans un journal, une mesure, une erreur ou un `Debug`.

### 17.8 Possibilités SurrealDB évaluées

Mesurés sur `surreal` 3.3.4, fonctions et schéma actuels, un agenda de 10 000 objets étalés sur trois ans (une série sans fin sur
vingt) parmi 20 000, session de l'hôte, 20 passages, machine partagée. Médianes en ms :

| Lecture | RocksDB | SurrealKV |
| :--- | :--- | :--- |
| Un mois récent, index des fins | 15 | 14 |
| Un mois récent, index des débuts | 51 | 40 |
| Un mois d'il y a deux ans et demi, index des fins | 54 | 41 |
| Un mois d'il y a deux ans et demi, index des débuts | 13 | 7 |
| Séries par un index `(collection, recurring, starts_at)`, simples sur 40 jours : récent, ancien | 14, 47 | 14, 49 |
| 5 000 fiches légères par numéro | 30 | 26 |
| Un `UID` dans deux agendas | 2 | 2 |
| 280 fiches et textes par identifiant | 64 | 61 |

L'index des fins sert le cas courant ; un mois ancien reste sous 60 ms, loin des 400 visés : un seul chemin suffit.

| Possibilité | Décision proposée |
| :--- | :--- |
| Index `(collection, ends_at)` et `(collection, starts_at)` | **utilisés**, existants : la fenêtre choisit celui des fins. Un index de plus `(collection, recurring, starts_at)` : essayé, non retenu (tableau) |
| Index composé `(collection, seq)` | **utilisé** sans fenêtre et pour les changements, sans `ORDER BY` |
| Index unique `(collection, uid)` | **utilisé** : `uid` cherché et `unique_uid` ; une unicité par personne casserait `COPY` (D12) |
| Index `(identity, seq)` et unique `(object, identity)` sur `calendar_personal` | **nouveaux**, les deux seuls |
| Index `COUNT` | non retenu : `object_count` est déjà tenu ; `total` d'une requête compte ce qui est jugé en Rust |
| Objets imbriqués | **utilisés** pour `instances` : toujours lues avec l'objet, jamais cherchées seules. Une table à part coûterait une lecture à chaque objet pour un cas rare |
| Occurrences rangées en base (une ligne par date) | non retenu : une série sans fin n'en a pas de dernière, et un changement de règle ou de fuseau les récrirait toutes |
| Relations | **utilisées**, inchangées (`calendar_access`) ; de l'objet à la personne, `calendar_personal` porte un texte scellé et un numéro : une table ordinaire, comme les vues |
| Plein texte (`FULLTEXT`) | non retenu : les textes sont chiffrés ; un index à jetons opaques (comme le courrier) si la mesure des refus le demande (décision 6) |
| Vecteurs `HNSW` | sans objet : recherche de mots, et un vecteur du titre en dirait le sens |
| `LIVE SELECT` | au 20j, avec le push |
| `CHANGEFEED`, `SHOW CHANGES` | non retenu : §16.8, aucun filtre par personne |
| Séquences | non retenues : un numéro tiré hors de l'ordre des validations ferait manquer un changement ; compteur dans la même transaction |
| Vues (`AS SELECT`), `COMPUTED`, `VALUE` | non retenus : la base ne lit pas le texte, l'hôte calcule `privacy`, `exact` et `instances` à l'écriture |
| `DEFINE EVENT`, transactions | **utilisés** : pierres tombales et numéros dans la garde |
| Permissions par table et par champ | **utilisées** : `calendar_personal` à sa seule personne, agenda encore lisible ; la session système filtre en plus elle-même |
| `DEFINE ACCESS`, `FLEXIBLE` | sans objet : aucune donnée libre en clair |

### 17.9 Essais et mesures

| Domaine | Essais |
| :--- | :--- |
| SurrealQL | chaque fonction, chaque code, propriétaire, lecteur, écrivain, étranger, **autre organisation** ; chaque ligne du tableau du §17.2, pages coupées pendant les changements ; vue créée par une écriture ; rescellement ; nouveaux fichiers répétés 30 fois |
| Modèle aléatoire | écritures CalDAV et JMAP mêlées, deux personnes, changements de classe, dates sans série puis série ; chaque client n'applique que les réponses, son état final est comparé à une lecture entière ; graine affichée |
| Occurrences | sur le corpus et le modèle du 20f : `occurrences` = `recur::expand` ; chaque `occurrence` égale à ce que dit la série ; une occurrence modifiée ne change qu'elle ; heure d'été, journées entières, `RDATE`, dates figées, série vieille de dix ans |
| Recherche | comparée à un parcours naïf qui ouvre tout, en huit fuseaux, développée ou non ; bornes atteintes une par une |
| Voies d'écriture | un événement `CONFIDENTIAL` par CalDAV, `COPY`, `MOVE`, import, iMIP, réponse, contre-proposition et `EventWriter` : `secret` en base à chaque fois ; paramètre oublié : refus |
| Quotas et droits | version envoyée et valeurs personnelles comptées, rendues à chaque sortie ; partage retiré puis rendu : rien ne revient ; personne supprimée : rien ne reste ; clé retirée gardée tant qu'un des deux textes s'en sert |
| Vie privée | chaque méthode, chaque classe, chaque niveau : aucun octet du titre dans la réponse, les mesures ni le journal |
| Invitations | écrire sans prévenir puis avec, par JMAP et par CalDAV ; la même suite avec un envoi refusé par le plafond, puis repris ; brouillon ; réponse d'un invité, y compris sur une invitation rangée sans planification ; agenda supprimé sans message ; occurrence supprimée : annulation d'elle seule |
| Corrections de Stalwart | une par une : `properties: []`, `isOrigin` demandé seul, pierre tombale d'un déplacement, objet JMAP lu en CalDAV, `ifInState`, série ancienne, journée entière sans `TZID` |
| CalDAV | **essais existants inchangés**, sauf ceux de la propriété `schedule-calendar-transp` s'ils lisent `transparent` en base (le protocole ne change pas) ; je le dirai cas par cas |
| Fuzz | `jscalendar_occurrence` : clé et patch tirés au sort, sans arrêt, `edits` relu |

| Mesure, version optimisée | Objectif |
| :--- | :--- |
| `query` développé et `get` d'un mois (280 objets, 14 séries) | ≤ 400 ms p95 (§9.3) |
| `query` d'une année développée, 3 400 objets | ≤ 800 ms p95 |
| recherche d'un mot sur 5 000 événements | ≤ 3 s p95 — non tenu, limite connue acceptée, à reprendre au lot 21 |
| `changes` sans changement, 50 agendas | ≤ 25 ms p95 sur RocksDB (objectif révisé, §16.8) |
| `set` d'un titre, d'une occurrence | ≤ 1,5 fois l'écriture CalDAV mesurée au même moment (objectif révisé, ci-dessous) |
| Enregistrement CalDAV | + 4 ms au plus |

**Enregistrement, objectif révisé par le CTO le 2026-12-31 (délégation).** L'objectif était + 2 ms. Mesuré en base en mémoire, temps
le plus court de 150 appels : créer 16,8 → 19,9 ms, modifier 16,7 → 19,6 ms. La moitié vient du contrôle de ce que l'hôte a lu du
texte (`facts`) par `fn::validation_fields_execute` ; `fn::validation_checks_report` coûterait moins, mais reste réservé aux
fonctions du worker appelées par lots. Un lot de 100 éléments importés coûte de même environ 3 ms de plus par élément (0,9 → 1,2 s).

**Relevés du 31 décembre 2026** (version optimisée, base embarquée en mémoire ; médiane / p95). L'événement écrit n'est plus relu de la
base : ce que rend l'écriture vient du texte rangé, deux appels de moins (environ 55 ms).

| Écriture | Relevé | Où part le temps (médiane) |
| :--- | :--- | :--- |
| titre d'une série | 106 / 127 ms | base : lire l'événement 29, agenda et adresses 26, ranger 43 ; clé de l'organisation 6 ; déchiffrer, lire, convertir et relire le texte : 1 en tout |
| une date | 107 / 126 ms | les mêmes |
| événement neuf | 81 / 97 ms | base : agenda et adresses 26, ranger 47 ; clé 7 |
| CalDAV seul, au même moment | 85 / 102 ms | base : ranger 54 ; clé 6 ; le reste est celui du moteur de WebDAV |

L'objectif de 100 ms p95 d'un `set` n'était pas tenu. **Décidé le 2027-01-01 (délégation)** : l'objectif d'une écriture est une fois et
demie l'écriture CalDAV mesurée au même moment ; il est tenu (1,25 fois, médiane et p95).
L'ancien relevé d'une date (112 / 208 ms) était faux : l'essai lui donnait le titre de la série, rien n'était écrit.

Recherche dans 3 400 événements, sur une machine chargée : mois développé 209 / 219 ms et année développée 480 / 504 ms, tenus ; un mot
1 829 / 2 280 ms, soit 3,4 s p95 pour 5 000, **non tenu**. La base prend 95 % de ce mot : 1 466 ms pour rendre les textes par sept pages de
500, 278 ms pour le parcours en clair ; déchiffrer prend 19 ms, lire et comparer 53 ms.
**Décidé le 2027-01-01 (délégation)** : limite connue, acceptée ; à reprendre au lot 21, où le temps à gagner est dans la remise des
textes par la base.

### 17.10 Décisions — validées par le CTO le 2026-12-31 (délégation), les dix selon la recommandation

| N° | Question | Retenu | Autre voie, écartée |
| :--- | :--- | :--- | :--- |
| **1** | Dates reçues sans leur série | un événement par date, annoncées exactement (§17.2) | un seul par objet, comme Stalwart : plus simple, mais les autres dates ne se voient pas |
| **2** | Événement `private` dans un agenda que j'ai le droit d'écrire | en JMAP, masqué et non modifiable, comme le brouillon l'exige ; CalDAV inchangé (l'écrivain voit tout) | aligner aussi CalDAV : un délégué perdrait ce qu'il lit aujourd'hui ; ou garder les détails en JMAP : écart à un « DOIT » |
| **3** | `CONFIDENTIAL` pour autrui | en JMAP, n'existe pas ; CalDAV et `.ics` gardent « Occupé » | « Occupé » partout : écart à un « DOIT » |
| **4** | Valeurs personnelles d'un lecteur | table scellée `calendar_personal` ; celles du propriétaire dans le texte | refuser ces écritures aux lecteurs : écart, et `mayUpdatePrivate` faux |
| **5** | Enregistrer sans prévenir | garder la dernière version envoyée | ne rien garder : le changement ne serait jamais annoncé ; ou refuser `false` avec des invités : écart à la valeur par défaut |
| **6** | Recherche de mots au-delà de 5 000 textes | refusée et comptée ; le webmail ajoute une période | index à jetons opaques tout de suite : un sous-lot de plus |
| **7** | `useDefaultAlerts` vu en CalDAV | aucune alarme ajoutée au texte ; le moteur de rappels (20j) la connaît | ajouter les alarmes au texte servi : il ne serait plus celui qui est rangé, ni son `ETag` |
| **8** | `hideAttendees`, `mayInviteSelf`, `mayInviteOthers` | refusés à vrai en V1, `hideAttendees` respecté à la lecture | les servir : invitations d'une personne à la fois et fusion des listes cachées, un sous-lot |
| **9** | `transparent` | remplacé par `availability` à trois valeurs (régime sans dette) | garder le booléen et refuser `attending` |
| **10** | Mots cherchés et jugement à trois états | déplacés de `lyxal_contacts` à `lyxal_dav`, sans changement | recopiés : interdit par le §5.7.6 dans l'esprit |

### 17.11 `lyxal_core`, `lyxal_crypto`, points incertains

`lyxal_core` : `fn::validation_fields_execute` et les primitives déjà employées (enregistrements, entiers, dates, énumérations, fuseau).
Aucun besoin nouveau. `lyxal_crypto` : `SealedTexts` et BLAKE3 déjà en place ; aucune primitive nouvelle.

* `lyxal_jmap` n'existe pas : `CalendarJmap` suit la forme actuelle de `JmapService`, à adapter si le 20d la change.
* Le brouillon n'est pas une RFC : `utcStart`, `CalendarAlert` et les règles de `hideAttendees` ont déjà changé d'une version à
  l'autre. Rien de lui n'est rangé en base, sauf le JSON scellé des valeurs personnelles.
* Une alerte `email` d'un lecteur doit être envoyée par le serveur (§6 du brouillon) : le moteur de rappels ne connaît que celles du
  texte. Rangée dès le 20h-4, elle ne sonnera qu'au 20j ; la capacité ne s'ouvre pas avant.
* Aucun logiciel tiers d'agenda JMAP n'est choisi pour les essais réels.

### 17.12 Détail du 20h-5 (lecture)

Aucune table ni fonction publique nouvelle. `fn::calendar_object_scan` reçoit `max_bytes` et les objets rangent le poids de leurs
champs en clair (`clear_bytes`, comme les contacts), calculé par le schéma.

| Partie | Ce qui est fait |
| :--- | :--- |
| `lyxal_jmap::state` | états d'un compte à plusieurs collections, sortis de `lyxal_contacts` et communs : une seule écriture par état, `/changes` d'une liste de collections compris |
| `search` | rend des réponses légères au lieu des fiches ; chaque chose gardée est d'abord demandée à la mémoire de la requête, à sa taille réelle ; pages de 2 Mio |
| `event::look` | plusieurs dates d'un même texte, lu une seule fois |
| `jmap` | `CalendarJmap` : `Calendar/get`, `/changes`, `CalendarEvent/get`, `/changes`, `/query`, `/queryChanges` |

* **État d'un compte** : numéros des agendas, plus celui des valeurs de la personne dans un compte d'autrui. La marque d'un agenda
  mêle son identifiant, son époque et le droit d'y écrire : gagner ou perdre ce droit change ce que `hideAttendees` cache, et fait
  tout relire. L'état d'une recherche ajoute la version de la base des fuseaux.
* **`/get`** : pages de 500 objets et 4 Mio de textes, converties par groupes de 4 Mio hors de la boucle asynchrone, sous un seul
  budget de calcul par requête (20 millions de pas, 20 000 dates). Budget ou mémoire épuisés : `requestTooLarge`, jamais une liste
  courte. Un texte rangé illisible est rendu dans `notFound` et compté.
* **`/changes`** : une page coupée le dit (`hasMoreChanges`) ; agenda retiré, recréé ou autrement ouvert : `cannotCalculateChanges`.
* **`/query`** : au-delà des bornes de la recherche, une erreur qui dit quoi resserrer, jamais une partie des réponses.
* **`isReadOnly`** : vrai pour tous les comptes tant que le 20i n'écrit pas ; `mayCreateCalendar` faux.

**Plus strict que le §17.7, validé par le CTO le 2027-01-01 (délégation)** : `iCalendar` n'est rendu qu'au propriétaire. Il contient les lignes que JSCalendar ne sait pas dire :
chez autrui, il montrerait des alarmes et réglages du propriétaire que JSCalendar n'a pas su lire, et des adresses que
`hideAttendees` cache. Le brouillon permet de l'omettre (§5.7).

**Pour le 20i** : un collègue qui peut écrire ne voit pas ces lignes. Sa mise à jour ne doit ni les effacer, ni annoncer
qu'elles n'existent pas : elles restent dans le texte à l'octet près, et la réponse du `set` dit dans `updated` ce que le serveur a
changé, jamais `iCalendar: null`. S'il envoie lui-même `iCalendar`, `invalidProperties`. Un essai par règle.

Autre règle du 20i, reprise des contacts : l'`onSuccessSetIsDefault` de `Calendar/set` n'ignore sans rien dire qu'un agenda inconnu,
non permis ou déjà par défaut. Conflit épuisé, manque de temps ou objet changé : la méthode s'arrête par `serverUnavailable`, ou
`serverPartialFail` si quelque chose est déjà écrit. Aucun échec n'est jeté ailleurs.

Objectifs annoncés avant la mesure, sur RocksDB : un mois développé, `query` puis `get`, 400 ms p95 ; une année, 800 ms p95 ;
`changes` sans changement sur 50 agendas, 25 ms p95. La recherche d'un mot n'est pas tenue (§17.9), limite acceptée.

Mesures du 2027-01-01, `mesure_jmap`, version optimisée, serveur SurrealDB 3.3.4 sur RocksDB, 4 processeurs partagés avec d'autres
compilations (charge 5) ; 3 400 événements d'une année dont 14 séries, 50 agendas ; 40 requêtes par ligne, ouverture des comptes
comprise :

| Requête | médiane | p95 | objectif |
| :--- | :--- | :--- | :--- |
| ouverture des comptes seule | 33 ms | 46 ms | — |
| mois développé, `query` et `get` (335 réponses) | 233 ms | 299 ms | 400 ms, tenu |
| le même, lu par un collègue | 335 ms | 388 ms | 400 ms, tenu de peu |
| année développée, `query` seul (500 premières réponses) | 329 ms | 364 ms | 800 ms, tenu |
| `changes` sans changement, 50 agendas | 30 ms | 39 ms | 25 ms, **non tenu** ; accepté par le CTO le 2027-01-01 (délégation), à remesurer sur le vrai serveur |

L'objectif de `changes` oubliait l'ouverture des comptes, refaite à chaque requête pour relire les droits : elle fait tout son temps,
la méthode elle-même ne se voit pas dans la mesure. Même coût que les contacts.
