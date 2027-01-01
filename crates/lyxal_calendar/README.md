# `lyxal_calendar` — agendas et CalDAV

**État : modèle de données et règles (sous-lot 16a), magasin WebDAV et maintenance (16b), recherches et
création CalDAV (16c), requêtes des logiciels rejouées (16d), export, restauration et conformité (16e), servis par `lyxal-groupware`, qui annonce
`calendar-access`.** Aucun logiciel d'agenda réel n'a encore été essayé ; partage et temps occupé servis (17) ; invitations entre collègues (18b1), disponibilités (18b2), `Schedule-Tag`, heures de travail et agenda par
défaut (18b3), invitations envoyées (18c) et reçues (18d) par courrier, contre-propositions (18e) servies ; fichiers `.ics` importés (20b) ; adresse `.ics` secrète (20a) ; rappels (20c) ; lecture par JMAP (20h, éteinte par défaut) ; suite : écriture par JMAP
(lot 20) ([`ROADMAP.md`](ROADMAP.md)).

Le programme courrier, agendas et contacts (architecture, 23 lots, décisions F1 à F5 et P1 à P15
du CTO) est décrit par `implementation_plan.md` à la racine du dépôt.

## Objet

Module du Noyau Technique (SurrealQL et Rust) : les **agendas** des identités et des
organisations de Lyxal OS, servis en **CalDAV complet** (décision F1).

| Partie | Contenu |
| :--- | :--- |
| Données et règles (SurrealQL) | Agendas, vues par utilisateur (nom, couleur, niveau d'accès), objets (texte iCalendar reçu conservé tel quel et projections indexées), journal de synchronisation, partages, boîtes de planification ; droits par organisation ; erreurs `CALENDAR_*` |
| CalDAV (Rust) | Agendas, événements, recherche par période, lecture groupée, synchronisation par jeton, propriétés Apple, restitution à l'octet près |
| Tâches, partage, disponibilités | `VTODO`, `VJOURNAL`, partage en lecture et en écriture, délégation, `free-busy-query`, alarmes et rappels |
| Planification | Boîtes `schedule-inbox` / `schedule-outbox`, invitations internes, invitations par e-mail (envoi et réception), réponses, contre-propositions |
| JMAP | JSCalendar et méthodes JMAP des agendas |

Les calendriers d'exceptions de `lyxal_scheduler` (jours fériés) ne sont pas des agendas : les
deux restent séparés. La couche de protocole (XML DAV, iCalendar) est dans
[`lyxal_dav`](../lyxal_dav/README.md). Le HTTP est écouté par l'hôte dédié
`apps/lyxal-groupware` (décision P3), pas par `lyxal-server`. Adresses de la forme
`/dav/<organisation>/…`.

## Modèle de données

| Table | Contenu |
| :--- | :--- |
| `calendar_collection` | agenda : organisation, propriétaire, composants acceptés, fuseau, époque, numéro de modification, compteurs |
| `calendar_view` | ce qu'une personne en voit : adresse, nom, description, couleur, ordre, visibilité, fuseau et disponibilité propres, propriétés DAV inconnues |
| `calendar_object` | événement, tâche ou note : nom, UID, sorte, numéro, taille, bornes de temps, classe de confidentialité, dates sans série |
| `calendar_body` | texte iCalendar chiffré par `lyxal_crypto` et sa clé scellée ; la base ne lit ni titre ni lieu |
| `calendar_announced` | version que les invités ont, chiffrée, quand la réunion a été modifiée sans les prévenir ; compte pour le propriétaire |
| `calendar_personal` | valeurs propres à une personne sur un événement (JMAP), chiffrées ; comptent pour elle, effacées avec son droit de lire |
| `calendar_tombstone` | objets supprimés, déplacés ou renommés, par nom (CalDAV) et par identifiant (JMAP) |
| `calendar_message` | invitation, réponse ou annulation : destinataire (aucun pour un courrier à envoyer, dont l'adresse est dans le texte chiffré), reçu par courrier ou non, sorte, texte chiffré, état de la remise |
| `calendar_inbox` | réglages de la boîte d'arrivée d'une personne : agenda par défaut, heures de travail chiffrées |
| `calendar_message_day` | messages envoyés par une personne en un jour |
| `calendar_message_receipt` | reçu d'un message arrivé par courrier : son identifiant et l'organisation, 30 jours |
| `calendar_import` | suivi d'un fichier importé : état, comptes, rang et code des 100 premiers éléments signalés ; ni fichier, ni titre ; 30 jours |
| `calendar_feed` | adresse `.ics` secrète d'un agenda : empreinte du jeton, niveau, échéance, révocation, jour de dernière lecture ; jamais l'adresse |
| `calendar_alarm` | objets qui ont une alarme : prochain examen, ce qui a déjà sonné, génération ; au worker seul |
| `calendar_reminder_count` | rappels d'une personne par heure, deux jours |
| `calendar_turn` | tour de création par personne (agendas) ou par agenda (partages, adresses) : des créations simultanées s'y heurtent, donc un plafond compté n'est jamais dépassé |
| `calendar_settings` | limites de l'installation et des organisations, disponibilités, rappels et adresses `.ics` permis ou non |

* **Numéros.** Chaque écriture d'un objet avance d'un le numéro (`seq`) de son agenda, que l'objet
  reçoit : il ordonne la synchronisation et fait l'ETag avec l'époque. Une époque nouvelle
  (`fn::calendar_sync_reset`, après une restauration de la base) périme ETag et jetons d'avant.
* **Garde.** Numéro suivant, limites, compteurs et pierres tombales sont tenus par un événement de la
  base, dans la transaction de l'écriture, d'où qu'elle vienne.
* **Synchronisation par identifiant (JMAP).** Un objet garde le numéro de son arrivée dans son agenda (`create_seq`) ;
  une pierre tombale dit aussi quel identifiant est parti et ce numéro. Quand le nom est repris, le nom de la pierre
  tombale est effacé, pas la ligne : CalDAV n'en voit rien, un client par identifiant apprend encore la
  suppression. Les lignes sans nom suivent la même purge et la même borne. `fn::calendar_account_changes`
  compare tous les agendas d'un compte : déplacé de l'un à l'autre, un objet est modifié. Seuls les
  événements y sont : devenu une tâche ou une note, un événement est supprimé pour ce client.
* **Lu dans le texte.** À chaque écriture, l'hôte calcule en un seul endroit (`CalendarText`) la classe (la plus
  restrictive ; inconnue : `private`), les dates reçues sans leur série (1 000 au plus ; au-delà, l'objet est un seul événement) et
  les dates exactes d'un événement simple. La fonction refuse une écriture qui les oublie. Un fuseau dont la
  règle change ne décale ces dates qu'à l'écriture suivante ; les bornes de la recherche, elles, ont une marge.
* **Événement secret** (`CLASS:CONFIDENTIAL`). Pour JMAP il n'existe que chez son propriétaire : secret, il est annoncé
  supprimé aux autres ; rouvert, créé. CalDAV le montre « Occupé ». Le numéro de l'agenda avance quand il change :
  un lecteur sait que quelque chose a bougé, jamais quoi. Un UID pris par un événement qu'une personne ne voit pas lui donne
  le refus d'écriture ordinaire.
* **Mise à jour reçue.** Elle ne change jamais la classe de la copie de l'invité : un secret le reste, quoi que dise l'organisateur.
* **États attendus.** Une écriture reçoit dans `expected` ce que l'appelant a lu et le relit d'abord ; un
  écart rend `CALENDAR_CHANGED` sans rien écrire.
* **Suppression d'un agenda.** Il disparaît et son adresse se libère aussitôt ; ses objets sont effacés
  par étapes (`fn::calendar_purge`).
* **Limites par défaut** : 1 Mio par objet, 20 000 objets par agenda, 100 agendas et 1 Gio par personne ;
  suppressions gardées 90 jours, agendas d'une personne partie 30 jours. Une organisation peut les
  abaisser, jamais dépasser l'installation.

## Droits

| Permission | Pour qui | Effet |
| :--- | :--- | :--- |
| `calendar.access` | membres | ses propres agendas et ceux qu'on partage avec elle ; utilisable par un mot de passe d'application |
| `calendar.manage` | administrateurs de l'organisation | limites, liste des agendas (compteurs, jamais un nom ni un contenu), transfert de l'agenda d'une personne partie ; celui d'une personne présente est refusé |
| `calendar.installation.manage` | administrateurs de la plateforme | limites de l'installation |
| `calendar.worker` | compte de service | maintenance |

### Partage

La relation `calendar_access` donne un niveau sur un agenda à une personne, à un rôle ou à toute
l'organisation ; le meilleur niveau reçu l'emporte.

| Niveau | Effet |
| :--- | :--- |
| `freebusy` | occupé ou libre ; l'agenda n'apparaît pas dans son dossier |
| `read`, `respond` | lire, événements privés masqués (`respond` servira aux invitations) |
| `write` | lire tout, écrire, déplacer |
| `manage` | écrire et partager |

- Chacun garde son nom, sa couleur et son adresse pour un agenda reçu ; le fuseau reste au
  propriétaire. L'effacer l'ôte de chez soi seulement (`fn::calendar_shared_set` le remontre).
- Un événement dont une date au moins n'est pas `CLASS:PUBLIC` est rendu « Occupé », dates seules, à
  qui n'écrit pas (`src/privacy.rs`) ; la recherche, l'export et la copie portent sur ce texte. Seule
  la taille annoncée dans une liste reste celle du texte complet.
- Un lecteur seul reçoit d'autres `ETag` et jetons : si son niveau change, son logiciel relit tout et
  une copie masquée ne peut pas écraser l'événement ; une date que le propriétaire a refusée y est
  écrite libre (`TRANSP:TRANSPARENT`), et celle qu'il n'a pas confirmée provisoire (`STATUS:TENTATIVE`),
  puisque sa réponse n'est plus montrée. **Limite** : si les adresses du propriétaire changent, l'`ETag`
  d'un événement masqué ne change pas ; son lecteur garde l'ancienne copie jusqu'à la modification suivante.
- Les objets écrits par un autre comptent dans la limite du propriétaire.

## Invitations entre collègues

1. **Écriture.** Quand un événement enregistré ou supprimé porte un organisateur, l'hôte compare les
   deux versions par `lyxal_dav::itip` au nom du **propriétaire** de l'agenda, même si un délégué
   écrit. L'événement et les messages sont rangés dans la même transaction.
2. **Remise.** Le worker `lyxal_calendar:calendar.scheduling` applique chaque message à l'agenda du
   destinataire ; l'objet et la remise sont écrits ensemble, un message rejoué ne change rien. Réveil
   immédiat sur le même nœud, 15 s au plus d'un nœud à l'autre. Panne : repris avec recul. Refus
   définitif : noté sur le message et au journal.
3. **Boîte d'arrivée.** Le message y reste jusqu'à ce que le logiciel l'efface, 30 jours au plus.

- **Collègue** : adhésion active, `calendar.access`, et une adresse à lui : vérifiée sur son identité,
  de son compte de courrier, ou alias qui ne mène qu'à lui.
- **État** (`SCHEDULE-STATUS`) : `1.2` pour un collègue, `1.1` pour toute autre adresse, servie par
  courrier. Le texte rangé diffère alors du texte reçu : la réponse n'a pas d'ETag et le logiciel relit.
- **Agenda qui reçoit** : celui où la réunion est déjà, sinon l'agenda par défaut de la personne, sinon
  son premier qui accepte les événements, créé au besoin.
- **Refus** : `unique-scheduling-object-resource` (réunion déjà dans un autre agenda de la personne),
  `same-organizer-in-all-components` (organisateur remplacé), `max-attendees-per-instance`.
- `Schedule-Reply: F` sur `DELETE` : l'invité supprime sans répondre. Les annulations d'un organisateur
  partent toujours.
- Une session de personne ne peut pas ranger de message : seul l'hôte le fait, au nom de la personne,
  droit jugé dans la transaction.
- Déplacer un objet ne prévient personne. Supprimer un agenda à soi annule ou refuse d'abord, une à une, ses
  réunions à venir ou en cours ; celles qui sont passées partent sans message. Si la limite du jour est atteinte
  en route, `507` : l'agenda reste, les réunions déjà traitées sont parties.
- L'organisateur ne répond pas pour un invité nouveau : sa réponse est remise à `NEEDS-ACTION`. `SEQUENCE` ne
  recule jamais, même si un logiciel qui n'a pas relu renvoie l'ancienne.
- `SCHEDULE-AGENT` : confier un invité au logiciel annule ce que le serveur lui avait remis ; le rendre au
  serveur l'invite.
- Bornes : 200 messages par changement, 1 000 par personne et par jour UTC (`507`), effacés compris.
- Boîte de départ : vide ; elle prend les contre-propositions (ci-dessous) et répond aux questions de disponibilités (`POST`, RFC 6638 §5), 200
  personnes et 366 jours au plus. Chaque collègue répond pour tous ses agendas d'événements, sauf ceux
  qu'il a mis hors de ses disponibilités ; ses propres réponses comptent (refusé : libre ; sans réponse
  ou peut-être : `BUSY-TENTATIVE`). Des périodes seulement, jamais un titre. Un agenda qui n'a pas pu
  être lu en entier rend `5.1`, jamais « libre » ; un inconnu et une personne qui ne se laisse pas
  interroger rendent la même réponse (`3.7`).
- `freebusy_open` de `calendar_settings` (oui sans réglage, par installation ou par organisation) : les
  collègues voient quand chacun est occupé. Fermé, il faut un partage, au niveau `freebusy` au moins.

### Contre-propositions (`COUNTER`, `DECLINECOUNTER`)

- **Reçue** d'un collègue ou par courrier, d'un invité de la réunion seulement : elle entre dans la boîte
  d'arrivée de l'organisateur et ne change rien d'autre, ni la date ni la réponse de l'invité. La suivante du
  même invité pour la même occurrence la remplace. Arrivée après un changement de dates, elle est écartée.
- **Acceptée** : l'organisateur change sa réunion, tous en sont prévenus. Une nouvelle date ou une
  annulation retire les propositions de ceux qu'elle concerne : pour les seules occurrences touchées, ou toutes
  si la série entière change (heure, durée, règle, annulation). Supprimer la réunion les retire toutes.
- **Refusée** : `POST` d'un `METHOD:DECLINECOUNTER` sur la boîte de départ ; l'invité le reçoit, la proposition est
  retirée. L'effacer de la boîte d'arrivée la retire sans prévenir. Son courrier, annoncé de nouveau
  ou copié dans un autre dossier, ne la remet pas : son reçu (`calendar_message_receipt`) reste 30 jours.
- **Envoyée** : `POST` d'un `METHOD:COUNTER`, sauf si l'organisateur l'interdit
  (`X-MICROSOFT-DISALLOW-COUNTER:TRUE`). De la demande, on ne prend que l'`UID`, l'occurrence, les dates, le lieu,
  le commentaire et la réponse ; le reste vient de la copie rangée.
- Ce `POST` est une **extension Lyxal** pour nos interfaces : la RFC 6638 n'y prévoit que les disponibilités.
  Outlook et Thunderbird passent par le courrier. `400` demande invalide ou interdite, `403` au nom d'un autre,
  `404` réunion inconnue, `507` limite du jour.

### Par courrier (iMIP, RFC 6047)

- **Qui** : toute adresse qui n'est pas celle d'un collègue. Un membre sans `calendar.access` et une autre
  organisation de l'installation sont servis de même.
- **Envoi** : rangé avec l'événement, dans sa transaction ; le même worker compose le courrier et le
  dépose par `MailIngest::queue_submission`, au nom de l'organisateur ou de l'invité qui répond.
  `lyxal_mail` contrôle son compte, son droit `mail.send` et son adresse, et compte l'envoi dans ses
  limites. Repris après un arrêt, le message retrouve l'envoi déjà en file.
- **Forme** : un courrier par destinataire, `multipart/alternative` (texte, page HTML de même contenu, puis
  `text/calendar; method=…`) ; pour une invitation ou une annulation, la pièce `invite.ics` à côté. Textes en
  `quoted-printable` ; objet et noms en clair s'ils sont en ASCII ordinaire, encodés sinon (RFC 2047) : aucun
  texte ne peut ajouter un en-tête. `Auto-Submitted: auto-generated`. Notre anti-spam leur donne un score
  négatif (`our_mails_are_not_junk`).
- **Langue** : celle de l'auteur, sinon de l'organisation, sinon de l'installation (français, anglais ;
  clés `calendar.mail.*` de `lyxal_i18n`, que l'organisation peut remplacer). Dates dans le fuseau de
  l'événement, dix au plus.
- **Échec** : noté sur la ligne de l'invité, sans changer le `Schedule-Tag`, et publié
  (`calendar.schedule.failed`).

  | `SCHEDULE-STATUS` | Raison |
  | :-: | :--- |
  | `3.7` | adresse refusée comme invalide |
  | `3.8` | auteur sans compte de courrier actif, sans `mail.send`, ou adresse qui n'est pas à lui |
  | `5.1` | essais épuisés, ou message trop gros |
  | `5.2` | refusé par le serveur du destinataire, ou retour de non-remise |

  Jamais `1.2` : un serveur accepte un message sans dire que l'invité l'a reçu.
- Une nouvelle invitation au même invité remplace la précédente, échec compris.
- Un échec qui ne peut pas être noté dans l'événement est repris plus tard, après les autres.

### Reçues par courrier

Le handler `calendar.mail_received` lit `mail.message.received` après la remise, qui n'attend rien. Il ne lit
que la partie `text/calendar`, et la range chiffrée dans la même file que les messages des collègues.

- **Agit** : un message dont l'unique adresse `From` a passé DMARC, ni indésirable, ni retenu en quarantaine
  (même libéré ensuite).
  - `REPLY` : de l'invité, à l'organisateur, pour une réunion de ses agendas ;
  - `COUNTER` : de même ; `DECLINECOUNTER` : de l'organisateur ; montrés, sans effet sur la réunion ;
  - `REQUEST`, `CANCEL` : de l'organisateur. Une réunion nouvelle n'entre que s'il est **connu** : son
    adresse est dans un carnet que la personne voit, ou c'est un collègue ;
  - `SEQUENCE` et `DTSTAMP` plus anciens que ceux de l'agenda : sans effet.
- **Réponse de la personne** : jamais celle que le courrier lui prête. Une réunion nouvelle est `NEEDS-ACTION`,
  créneau provisoire (`BUSY-TENTATIVE`) ; une mise à jour garde sa réponse, ou la redemande si les dates
  changent.
- **N'agit pas** : le message reste dans la boîte aux lettres, rien n'est répondu, la raison est au journal
  avec l'identifiant du message seulement. `ADD`, `REFRESH` et `PUBLISH` sont ignorées.
- Une autre organisation de l'installation est contrôlée de même : son domaine doit signer (DKIM) et publier
  DMARC.
- **Bornes** : une seule partie à lire, 1 Mio, 200 participants, 1 000 messages par personne et par jour UTC.
- **Limites** : un message déplacé avant sa lecture n'agit pas ; ni une invitation dont le `From` n'est pas
  l'organisateur (service qui invite pour un autre).

### `Schedule-Tag`

- Numéro d'une réunion que le propriétaire de l'agenda organise ou à laquelle il est invité. Une
  réponse d'invité appliquée change l'`ETag`, pas lui ; toute autre écriture change les deux.
- `If-Schedule-Tag-Match` : `412` si le tag a changé, recontrôlé dans la transaction de l'écriture. Un
  `PUT` ainsi conditionné garde les réponses arrivées depuis la lecture ; l'`ETag` est alors tu et le
  logiciel relit. Sans cette condition, le texte du logiciel vaut tel quel.

### Réglages de la boîte d'arrivée

Écrits par `PROPPATCH` sur la boîte d'arrivée, ensemble ou pas du tout, par la personne seule.

- **Agenda par défaut** (`schedule-default-calendar-URL`) : à soi, actif, d'événements, sinon `403`
  `valid-schedule-default-calendar-URL`. Adresse vide ou propriété retirée : le premier créé. Un agenda par
  défaut peut être supprimé ou transféré ; le premier le remplace.
- **Heures de travail** (`calendar-availability`, RFC 7953) : 64 Kio au plus, chiffrées comme un
  événement ; illisibles, `valid-calendar-data` et rien ne change. Hors de ces heures, les questions
  posées à la boîte de départ rendent `BUSY-UNAVAILABLE`, sans aucun titre ; `free-busy-query`, qui parle
  d'un seul agenda, n'en dit rien.

### Import d'un fichier `.ics`

`POST /api/v1/calendars/<agenda>/import` ([hôte](../../apps/lyxal-groupware/README.md#import-de-fichiers-ics-et-vcf-sous-lot-20b)) :
20 Mio et 10 000 éléments au plus, par une personne qui écrit dans l'agenda.

* **Rien de perdu en silence.** Le fichier est découpé sans être interprété, puis chaque élément est lu
  seul : un élément refusé ne touche que lui, et le suivi donne son rang et son code. Une série et ses
  exceptions, où qu'elles soient dans le fichier, comptent pour un élément, avec ses fuseaux.
* **Remis, il n'ajoute rien.** Un élément identique est compté `unchanged` ; le même `UID` avec un autre texte
  est gardé (`duplicates=skip`) ou remplacé (`replace`). Un `UID` absent est tiré du texte, donc le même à
  chaque fois.
* **Déjà dans un autre agenda** du propriétaire : laissé là-bas (`elsewhere=skip`), ou importé aussi. Une
  réunion n'est jamais copiée d'un agenda à l'autre.
* **Personne n'est prévenu**, ni à l'import, ni quand la réunion change ou disparaît ensuite : l'organisateur
  et les participants reçoivent `SCHEDULE-AGENT=NONE`. `METHOD:PUBLISH` et `REQUEST` sont ignorés ; un
  fichier de réponse, d'annulation ou de contre-proposition est refusé (`CALENDAR_IMPORT_METHOD`). Une
  réunion que Lyxal gère déjà n'est pas remplacée (`CALENDAR_IMPORT_MEETING`).
* **Lots de 100**, une transaction chacun ; le droit de la personne est relu à chaque lot. Droit perdu,
  limite ou quota atteint : `failed`, et ce qui est rangé reste. Hôte arrêté ou base en panne :
  `interrupted`.

### Adresse `.ics` secrète

Une adresse par laquelle un logiciel extérieur relit un agenda sans mot de passe
([routes](../../apps/lyxal-groupware/README.md#adresses-ics-dagenda-sous-lot-20a)). Qui la connaît lit l'agenda.

* **Rendue une fois**, à sa création : 32 octets d'`OsRng`, dont la base ne garde que l'empreinte. Perdue, elle se
  remplace. Dix en cours par agenda, avec une échéance facultative.
* **Deux niveaux** : `busy` (plages occupées, sans titre ni nom d'agenda) ou `details` (titre, lieu, description).
  L'organisation choisit ce qu'elle permet (`feed_level` : `none`, `busy` sans réglage, `details`). Un événement
  privé n'est jamais qu'« Occupé ». Ni participants, ni alarmes, ni pièces jointes, ni vrai `UID`.
* **Droits relus à chaque lecture**, et à chaque page d'une lecture : agenda et organisation actifs, propriétaire et
  créateur encore membres avec `calendar.access`, créateur toujours propriétaire ou au niveau `manage`. Un droit
  rendu rend l'adresse ; une révocation, un transfert ou la suppression de l'agenda la coupent pour toujours.
* **Fenêtre** : 90 jours passés, 400 à venir, 5 000 objets et 10 Mio. Au-delà, ce qui commence le plus tard manque,
  et l'hôte le compte et le journalise.

### Rappels

Éteints par défaut : une personne les allume agenda par agenda (`fn::calendar_reminders_set`), pour ses
agendas et ceux dont elle lit les titres ; une organisation peut les interdire (`reminders_allowed`). Les
logiciels d'agenda continuent de sonner de leur côté.

* **L'enregistrement note seulement qu'il y a une alarme** (`calendar_alarm`). Le worker
  `lyxal_calendar:calendar.reminders`, un par nœud, ouvre le texte à l'échéance, choisit les alarmes et
  publie `calendar.alarm.due`. Si personne n'a allumé les rappels de l'agenda, aucun texte n'est ouvert.
* **Un rappel part une fois** : publication et avance de la ligne dans la même transaction, bail et
  génération entre les nœuds. Tous les abonnés d'un agenda sont servis, par pages de 500 ; après un arrêt au milieu,
  un autre nœud reprend à la personne suivante. Après un arrêt, les alarmes des dernières 24 h sont rattrapées, une par
  occurrence, si l'événement n'est pas fini.
* **Ne sonnent pas** : occurrence annulée, invitation refusée, tâche faite, alarme acquittée
  (`ACKNOWLEDGED`), alarme de lieu (`PROXIMITY`). Une alarme répétée plus tard par un logiciel est une alarme
  comme une autre. Le lecteur d'un agenda partagé n'a pas les rappels des événements privés.
* **Bornes** : 60 rappels par heure et 300 par jour et par personne, cinq minutes entre deux alarmes d'une
  occurrence, cinq répétitions, 3 000 déclenchements calculés par examen.
* **L'événement ne porte aucun titre en clair** : identifiants, dates, et le titre et le lieu scellés par la
  clé applicative, commune aux deux hôtes ; sans elle, l'hôte ne lance pas le worker. La notification est
  l'affaire de [`lyxal_notification`](../lyxal_notification/README.md#4-événements).

## Fonctions publiques

| Fonction | Rôle |
| :--- | :--- |
| `fn::calendar_home_open` | agendas de la personne ; crée « Agenda » si elle n'en a aucun |
| `fn::calendar_collection_create`, `_get`, `_update`, `_delete` | un agenda |
| `fn::calendar_collection_list`, `_transfer` | administration |
| `fn::calendar_access_grant`, `_revoke`, `_list` | partages d'un agenda (niveau `manage`) |
| `fn::calendar_shared_list`, `_set` | agendas reçus ; ôter de chez soi ou remontrer |
| `fn::calendar_object_put`, `_delete`, `_move` | écritures d'un objet |
| `fn::calendar_object_get_many`, `_list` | lectures par noms ; par page, avec une période facultative |
| `fn::calendar_schedule_context`, `_people` | adresses et fuseau du propriétaire, niveau de la personne ; collègues parmi des adresses |
| `fn::calendar_message_claim`, `_fail`, `fn::calendar_schedule_open`, `_apply` | remise des messages (worker) |
| `fn::calendar_message_sent`, `_outcome` | courrier déposé ; son échec, rapporté par `lyxal_mail` (worker) |
| `fn::calendar_mail_receive` | message d'agenda reçu par courrier, mis dans la file (session système) |
| `fn::calendar_proposal_open`, `_send` | contre-proposition ou refus : réunion visée, mise en file (session système) |
| `fn::calendar_status_open`, `_apply` | événements où noter un échec ; son écriture (worker) |
| `fn::calendar_inbox_list`, `_get`, `_delete` | boîte d'arrivée |
| `fn::calendar_changes` | changements depuis un numéro |
| `fn::calendar_account_list`, `_account_details`, `_account_changes`, `fn::calendar_object_find` | par identifiant, pour JMAP : comptes d'une personne (un par propriétaire d'agendas), dont les descriptions et les alarmes par défaut (80 Kio au plus par agenda) ne sont dites que par leur empreinte et rendues à la demande pour 50 agendas, changements des événements d'un compte page à page, lecture de 500 objets, valeurs personnelles comprises. Celles-ci sont lues une à une jusqu'à la borne d'octets : sur SurrealDB 3.3.4, un `SELECT` dans une fermeture lit toute la ligne, quels que soient les champs demandés ; un lecteur ne passe que par l'hôte, qui masque les événements privés. `CALENDAR_NAMES_UNAVAILABLE` si `lyxal_auth` ne rend pas les noms |
| `fn::calendar_object_scan` | événements légers de plusieurs agendas, par page : dates, classe, dates sans série, sans leur texte |
| `fn::calendar_personal_set` | valeurs d'une personne sur un événement qu'elle lit ; rend leur numéro, attendu à l'écriture suivante |
| `fn::calendar_inbox_settings`, `_set` | agenda par défaut et heures de travail |
| `fn::calendar_busy_people`, `fn::calendar_busy_texts`, `fn::calendar_busy_availability` | temps occupé et heures de travail d'un collègue (session système) |
| `fn::calendar_settings_get`, `_set` | limites |
| `fn::calendar_import_open`, `_plan`, `_progress` | import d'un fichier : ouverture, ce que devient chaque élément, avancement (session système) |
| `fn::calendar_object_put_many` | écriture d'un lot de 100 objets importés (session système, au nom d'une personne) |
| `fn::calendar_import_get` | suivi, pour la personne qui a remis le fichier |
| `fn::calendar_feed_create` | adresse `.ics` d'un agenda (session système, au nom d'une personne) |
| `fn::calendar_feed_list`, `_revoke` | adresses en cours d'un agenda ; en couper une |
| `fn::calendar_feed_audit` | adresses de l'organisation, sans leur nom (`calendar.manage`) |
| `fn::calendar_feed_open`, `_window`, `_texts` | lecture par une adresse : droits, objets de la fenêtre, textes (session système) |
| `fn::calendar_reminders_set` | allumer ou éteindre les rappels d'un agenda pour soi |
| `fn::calendar_alarm_claim`, `_page`, `_commit`, `_fail` | objets dont une alarme sonne : réservation, personnes suivantes, publication, échec (worker) |
| `fn::calendar_purge`, `fn::calendar_sync_reset` | maintenance |
| `fn::calendar_key_reseal_list`, `fn::calendar_key_reseal` | clés des textes après une rotation de la clé « fichiers » |

Les lectures d'objets acceptent `person`, réservé à la session système : l'hôte lit au nom d'une
personne dont il vient de contrôler le droit.

Événements, sans nom, UID ni adresse : `calendar.collection.created`, `.updated`, `.deleted`,
`calendar.object.changed`, `calendar.schedule.received`, `.failed`, `calendar.import.finished` (comptes), `calendar.access.granted`, `.revoked`, `calendar.alarm.due` (titre et lieu scellés).
Abonnements : `mail.submission.failed` et `.bounced`, pour l'hôte `lyxal_groupware`.

Mesures de bout en bout, chiffrement compris (`tests/it/measures.rs` : 10 000 objets d'1 Kio dans
l'agenda, base en mémoire, médianes) :

| Demande | Durée |
| :--- | -: |
| enregistrer un objet ; le lire | 68 ms ; 19 ms |
| synchroniser un changement | 32 ms |
| mois récent, 280 objets avec leur texte ; mois ancien | 0,27 s ; 0,43 s |
| première synchronisation, 10 000 objets | 4,4 s |
| export, 10 000 objets | 9,7 s |
| recherche d'un mois développé (604 réponses) ; d'une année (7 765 réponses, 3 400 objets) | 0,17 s ; 0,50 s |
| recherche d'un mot dans 3 400 événements, tous ouverts | 2,3 s |
| `EventWriter` : événement créé ; titre d'une série ; titre d'une de ses dates | 0,15 s ; 0,17 s ; 0,11 s |
| réunion de 200 personnes : enregistrer ; remettre les 199 invitations, en fond | 2,8 s ; 19 s |

Une page se met en forme par un seul `SELECT` (`fn::calendar_objects_project`) : une fonction ou une
fermeture par ligne coûte cinq fois plus.

## Crate Rust

| Élément | Rôle |
| :--- | :--- |
| `CalendarStore` | appels typés des fonctions `fn::calendar_*` |
| `CalendarDav` | magasin du moteur de `lyxal_dav` pour une personne |
| `sealed_texts` | chiffrement des textes par `lyxal_secrets::SealedTexts` |
| `CalendarSearch` | recherche dans plusieurs agendas, séries développées ou non (JMAP) |
| `jmap::CalendarJmap` | agendas lus en JMAP |
| `EventWriter` | crée, modifie et supprime un événement ou ses dates en JSCalendar (JMAP) |
| `CalendarImports` | range un fichier `.ics` dans un agenda |
| `CalendarFeeds` | crée une adresse `.ics` et écrit ce qu'elle montre |
| `CalendarMaintenance` | suppressions, agendas et réglages des personnes parties, textes rescellés après une rotation puis ancienne clé libérée |
| `CalendarReminderWorker` | alarmes à l'échéance |
| `CalendarScheduleWorker`, `ScheduleSignal` | remise des invitations ; son réveil |
| `InvitationMail` | compose un courrier et le dépose dans la file de `lyxal_mail` |
| `MailOutcomeConsumer`, `MAIL_SUBSCRIPTIONS` | échecs d'envoi, par `lyxal_event` |
| `ReceivedMailConsumer`, `MAIL_RECEIVED_SUBSCRIPTION` | invitations et réponses reçues par courrier, par `lyxal_event` |
| `CalendarModule` | module pour `lyxal_runtime` |

* **Deux sessions.** Chaque opération passe d'abord par la session de la personne, où la base juge son
  droit ; les lectures d'objets qui suivent prennent celle de l'hôte, car la base relit sinon les droits
  de chaque objet. Les écritures restent sous la session de la personne, sauf celle qui
  range des invitations : l'hôte la fait en son nom, et la base juge le droit de la personne.
* **Adresses** : `/dav/<organisation>/calendars/<identité>/<agenda>/<objet>`. ETag et jeton de
  synchronisation : `<époque>-<numéro>`.
* **Texte reçu** : 1 Mio au plus, lu et contrôlé avant tout ; rendu à l'octet près. Seule exception :
  `METHOD`, interdit dans un agenda (RFC 4791 §4.1), est retiré d'une invitation enregistrée telle
  quelle ; la réponse n'a alors pas d'ETag et le logiciel relit.
* **Refus** (`403` et sa condition ; `409` pour `no-uid-conflict`) : `valid-calendar-data`, `valid-calendar-object-resource`,
  `supported-calendar-data`, `supported-calendar-component`, `no-uid-conflict` (avec l'adresse de l'objet
  qui porte cet UID), `max-resource-size`, `max-attendees-per-instance` (200).
* **Une seule voie d'écriture** (`writer`) : CalDAV et `EventWriter` comparent, préviennent, scellent et rangent par le même
  code, repris trois fois si l'objet a changé.
* **Recherche.** Les fiches écartent ce qu'elles peuvent juger ; un texte n'est ouvert que s'il est seul à trancher. 50 000 fiches,
  5 000 textes et 32 Mio au plus : au-delà, un refus nommé (`SearchError`), compté sans le terme cherché, jamais une liste
  incomplète. Un mot ne se cherche que dans ce que la personne voit, ses valeurs personnelles comprises (elles comptent dans les 32 Mio).
  Ce qu'une recherche garde est d'abord demandé à la mémoire de l'appelant, à sa taille réelle.
* **Ce que voit autrui en JMAP** : un événement privé sans son titre ni ses détails, un secret pas du tout ; CalDAV et les
  adresses `.ics` gardent « Occupé ».
* **Valeurs personnelles** (`keywords`, `color`, `freeBusyStatus`, `useDefaultAlerts`, `alerts`) : celles du propriétaire sont dans le texte, celles des autres
  à part, 64 Kio par événement. Les changer n'avance ni `sequence` ni le `updated` que les autres lisent. Celles d'un événement neuf
  sont rangées juste après lui : si elles sont refusées, l'événement reste et sa relecture les dit absentes.
* **Écrire sans prévenir** (JMAP) : la version que les invités ont est gardée ; la prochaine écriture qui prévient, d'où qu'elle
  vienne, annonce tout l'écart. Un envoi refusé par un plafond n'écrit rien et garde cette version. Un brouillon (`isDraft`)
  n'invite personne tant qu'il l'est.
* **Dates sans leur série** : créées une à une sous le même `uid`, elles partagent un objet ; chacune garde les valeurs personnelles qu'on y
  pose, et l'exception de même date les reprend si la série arrive. Une date supprimée efface celles de qui la supprime ; celles
  des autres personnes ne se voient plus, et reviennent si la même date est recréée.
* **Logiciels** : les suites de requêtes de Calendrier (macOS, iOS), DAVx⁵, Thunderbird, CalDav
  Synchronizer, Evolution et KDE, tirées de leur code public ou de la documentation de sabre/dav, sont
  rejouées par `tests/it/clients.rs`.
* **Propriétés Apple** : couleur, ordre et nom sont propres à chaque personne ; alarmes par défaut et
  propriétés inconnues d'un agenda sont gardées et rendues telles quelles. L'attribut
  `symbolic-color` de la couleur n'est pas gardé. Rien ne s'écrit sur le dossier des agendas (`403`).
* **Abonnement** à un agenda publié (`calendarserver:subscribed`) : création refusée, `403` et
  `valid-resourcetype`. L'accepter créerait un agenda vide ; ce que macOS fait du refus reste à voir
  sur un Mac réel.
* **Tâches et notes** (`VTODO`, `VJOURNAL`) : une liste peut n'accepter que l'une des sortes. Une tâche se
  trouve par son échéance, sa durée, ou ses dates de création et de fin ; sans aucune date, elle est de
  toutes les périodes. Une date d'une tâche répétée se termine seule. Une note sans date n'est d'aucune
  période (`tests/it/tasks.rs`).
* **Occupé ou libre** (`free-busy-query`) : les périodes occupées d'un agenda que la personne lit, sans titre
  ni nom, `TENTATIVE` à part ; un événement privé compte, un événement que le propriétaire a refusé non. Même
  règle (`lyxal_dav::webdav::occupies`) que les disponibilités, l'agenda masqué et les adresses `.ics`. Lire celles d'un collègue dont on ne lit pas
  l'agenda passe par la boîte de départ.
* **Recherche** (`calendar-query`) : la base écarte par sorte et par période (`fn::calendar_object_list`),
  avec un index ; les occurrences et les autres critères se jugent sur le texte déchiffré, hors de la
  boucle asynchrone. Une recherche par mot lit donc tous les textes de l'agenda. Les heures sans fuseau
  suivent celui de la demande, sinon celui de l'agenda, sinon UTC.
* **Export** : `GET` à l'adresse d'un agenda rend un fichier `.ics` à son nom, écrit au fur et à mesure.
  La personne l'ouvre dans un navigateur avec un mot de passe d'application. Un agenda qui change
  pendant la lecture donne un fichier qui se lit, sans être l'image d'un instant ; un texte illisible
  coupe la réponse, jamais un fichier incomplet donné pour entier.
* **Déplacement et copie** : objets seulement. Un agenda entier ne se déplace ni ne se copie (`403`).
* **Propriétés** : nom, description, couleur, ordre, fuseau (rangé par son nom IANA ; un `VTIMEZONE` que
  rien n'y rattache est refusé), transparence, composants acceptés (fixés à la création) ; les autres sont
  gardées telles quelles, 64 au plus. Une seule refusée, aucune n'est changée.

### JMAP (`jmap::CalendarJmap`)

`draft-ietf-jmap-calendars-36`, service inscrit au registre de [`lyxal_jmap`](../lyxal_jmap/README.md), servi si l'hôte a `[jmap] calendars = true`. Lecture seule :
tous les comptes sont `isReadOnly`, même là où `myRights` dit ce que la personne peut écrire par CalDAV.

| Méthode | Ce qui est propre à ce serveur |
| :--- | :--- |
| `Calendar/get`, `/changes` | `shareWith` toujours `null`, `mayShare` faux ; alarmes par défaut lues de ce que les téléphones rangent par CalDAV ; un agenda ouvert pour la seule occupation n'apparaît pas |
| `CalendarEvent/get` | un événement, ou une date de série par `<événement>_<date d'origine>` ; un seul agenda par événement ; tâches et notes exclues ; `ids: null` jusqu'à 500 événements |
| `CalendarEvent/changes` | 500 identifiants par défaut, 5 000 au plus. Agenda retiré, d'une autre époque, ou droit d'y écrire changé : `cannotCalculateChanges`, le logiciel relit tout |
| `CalendarEvent/query` | bornes de la recherche ci-dessus, 32 textes de 1 024 octets ; `expandRecurrences` sur 366 jours au plus, avec une seule condition qui a `after` et `before` |
| `CalendarEvent/queryChanges` | compte inchangé, sinon `cannotCalculateChanges` |

* **Comptes** : un par propriétaire d'agendas lus, comme les contacts. Compte d'un autre, agenda retiré, événement secret et
  identifiant inventé ont la même réponse.
* **Événement privé d'un collègue** : ni `/get` ni `/query` ne laissent voir ou deviner son titre, son lieu, ses participants ; un
  événement devenu secret est annoncé supprimé.
* **`iCalendar`** (lignes que JSCalendar ne sait pas dire) : rendu au propriétaire seulement.
* **Bornes** : textes lus par pages de 4 Mio, un seul budget de calcul par requête ; au-delà, `requestTooLarge`, jamais une
  réponse incomplète. Un texte rangé illisible est rendu inconnu et compté.
* **Pas encore de notifications** : un client relit `/changes`.
* **Mesures** : `calendars.search.*`, `calendars.unreadable`, `calendars.unreadable_alarms`.

## Restauration

Il faut la base **et** la clé maîtresse de `lyxal_secrets`, du même moment
([procédures](../lyxal_secrets/PROCEDURES.md)). Hôte arrêté : base restaurée, puis
`fn::calendar_sync_reset({})` par une session système (`surreal sql`), répétée avec `after` tant que `more` est vrai ; hôte
démarré. Chaque logiciel refait une synchronisation complète. Ce qui a été fait après la sauvegarde
est perdu, mais aucune vieille copie n'écrase rien : ses ETag et ses jetons sont refusés
(`a_restored_base_never_lets_an_old_copy_win`, sur une base exportée puis importée).

## Conformité

`scripts/conformance/caldav.sh` lance `caldav-server-tester` 1.8.0 (bibliothèque `caldav` 3.7.0) sur
l'hôte complet. Relevé du 28 décembre 2026, avec 1 500 objets : 113 fonctions complètes. Les autres :

| Fonction | Raison |
| :--- | :--- |
| disponibilités d'un collègue, heures de travail | réalisées depuis (18b2, 18b3), relevé à refaire au lot 21 |
| recherche de personnes | personne n'est trouvé avant l'annuaire du lot 17 |
| couleur donnée par son nom (`blue`) | refusée : seuls `#RRGGBB` et `#RRGGBBAA` sont gardés |
| agenda créé en y accédant | jamais : `MKCALENDAR` |
| critère ou période sans sorte d'objet | la norme (RFC 4791 §9.7) veut une sorte |
| `@` et `%40` : deux adresses distinctes | une seule ici, comme les serveurs que l'outil a relevés |
| `/.well-known/caldav`, `@` dans une adresse donnée par le serveur | non jugés par l'outil ; le premier est essayé par l'hôte |

L'outil dépasse la limite d'un compte (600 requêtes par minute) : le serveur d'essai la relève.
**Non passé** : la suite de requêtes de CalDAVTester, écrite pour Python 2 et pour les comptes du
serveur d'Apple (lot 21). Ses fichiers sont lus par les essais de `lyxal_dav` ; ses cas de planification sont
transposés à travers l'hôte (`apps/lyxal-groupware/tests/it/scheduling.rs`).

### Revue des RFC 6638, 5546 et 6047

Essais : (d) `crates/lyxal_dav/tests`, (c) `tests/it` de ce crate, (h) `apps/lyxal-groupware/tests/it`. **Corrigée** :
par le 18e.

| Exigence (RFC 6638) | État | Essai |
| :--- | :--- | :--- |
| §2.1 à 2.4 boîtes, adresses et propriétés de la personne | tenue | `software_finds_the_boxes` (c) |
| §3.1 organisateur ou invité reconnu par ses adresses | tenue | `only_a_meeting_of_the_owner_concerns_them` (d) |
| §3.2.1 nul ne répond pour un invité | **corrigée** à l'invitation ; ensuite l'organisateur peut noter une réponse reçue autrement (SHOULD) | `an_answer_written_for_a_new_guest_is_forgotten` (d), `the_server_asks_and_the_guest_answers` (h) |
| §3.2.1.1 à 3.2.1.3 créer, changer, supprimer ; tables de `SCHEDULE-AGENT` | tenue ; **corrigée** : passages entre `SERVER`, `CLIENT` et `NONE` | `the_organizer_may_take_over_or_let_go` (d), `a_guest_may_leave_and_software_may_write_itself` (h) |
| §3.2.2.1 refuser ce qu'un invité n'a pas à changer | non prise : gardé chez lui sans prévenir personne, écrasé à la mise à jour suivante ; un refus bloquerait des logiciels qui réécrivent tout | — |
| §3.2.2.2 à 3.2.2.4 réponse, date retirée, copie supprimée, `Schedule-Reply` | tenue | `an_answer_goes_to_the_organizer`, `a_date_removed_by_a_guest_is_declined` (d) |
| §3.2.3.2 supprimer un agenda, c'est supprimer chaque réunion | **corrigée**, sauf réunions passées : personne n'attend leur annulation | `what_is_cancelled_is_cancelled_for_the_guest` (h) |
| §3.2.3.1, 3.2.3.3, 3.2.3.4 `PUT`, `COPY`, `MOVE` | tenue | `a_meeting_has_one_place_and_one_organizer` (c) |
| §3.2.4 conditions de refus | tenue, sauf `allowed-attendee-scheduling-object-change` (ci-dessus) | `a_meeting_has_one_place_and_one_organizer` (c) |
| §3.2.6 un invité ne voit que ses occurrences | tenue | `a_guest_only_gets_the_dates_he_is_invited_to` (d) |
| §3.2.8 dates changées : réponse redemandée | tenue ; **corrigée** : `SEQUENCE` ne recule plus | `a_new_time_asks_everyone_again`, `a_sequence_never_goes_back` (d) |
| §3.2.9, 7.3 `SCHEDULE-STATUS` | tenue ; **corrigée** : noté aussi à la réponse d'un invité | `an_answer_says_how_it_was_received` (d) |
| §3.2.10, 8.2, 8.3 `Schedule-Tag` | tenue | `schedule_tag.rs` (d), `planning.rs` (c) |
| §4.1 invitation remise à l'agenda et à la boîte | tenue | `a_meeting_lives_in_both_calendars` (c) |
| §4.2 réponse appliquée | tenue | `an_answer_changes_only_its_line` (d) |
| §4.2 prévenir les autres invités de chaque réponse (SHOULD) | non prise : 200 invités feraient 40 000 messages ; ils la voient à la mise à jour suivante | — |
| §4.3 refuser la suppression de l'agenda par défaut | non prise : le suivant prend la place ; le refus bloquerait qui range ses agendas | `invitations_arrive_in_the_chosen_calendar` (c) |
| §5 disponibilités par `POST` | tenue | `busy_people.rs` (d) |
| §6 privilèges ; §11 sécurité | tenue | `software_finds_the_boxes` (c), `sharing.rs` (c) |
| §7.1 agent inconnu traité comme `NONE` ; §7.2 `SCHEDULE-FORCE-SEND` | tenue ; **corrigée** : valeur inconnue ignorée et notée `2.3` | `a_forced_message_it_does_not_know_is_ignored_and_said` (d) |
| §9.1 `schedule-calendar-transp` | tenue | `each_person_answers_for_all_their_calendars` (d) |

| RFC 5546, 6047, 7953 | État | Essai |
| :--- | :--- | :--- |
| `REQUEST`, `CANCEL`, `REPLY` ; ordre par `SEQUENCE` puis `DTSTAMP` | tenue ; **corrigée** : réunion annulée puis recréée avec une `SEQUENCE` plus basse acceptée si elle est plus récente | `a_cancellation_marks_the_copy` (d) |
| `REPLY` sans `ORGANIZER`, contraire à la norme mais forme d'Outlook | **corrigée** : acceptée (ces réponses étaient toutes perdues) | `imip_software.rs` (h) |
| `COMMENT` de l'invité dans sa réponse | **corrigée** | `a_comment_goes_with_the_answer` (d) |
| `COUNTER`, `DECLINECOUNTER` | faite au 18e | `proposals.rs` (c, h) |
| `ADD`, `REFRESH`, `PUBLISH` ; réponse d'un délégué ou d'un non-invité | non prises : aucun logiciel étudié n'en a besoin ; une invitation transférée ne donne pas une place | `a_message_from_someone_else_is_refused` (d) |
| RFC 6047 : `method` et `charset`, une partie par courrier, expéditeur vérifié | tenue ; DMARC remplace S/MIME, qu'aucun logiciel étudié n'envoie | `imip.rs`, `imip_received.rs` (h) |
| RFC 7953 §7.2.4 un seul `VAVAILABILITY` | jusqu'à 64 : sans cela les priorités n'ont pas d'objet ; ceux rangés dans les agendas ne sont pas lus | `availability.rs` (d) |

### Logiciels simulés

`apps/lyxal-groupware/tests/it/imip_software.rs` échange, dans les deux sens, des courriers à la forme
d'Exchange et d'Outlook, de Gmail, de Thunderbird et d'Apple, prise dans des sources publiques citées en tête
du fichier. **Non établi**, faute de source : les parties MIME d'un courrier d'Apple, la forme des réponses et
contre-propositions de Google, ce que fait Calendrier d'Apple d'une contre-proposition. Outlook reçoit un
`DECLINECOUNTER` comme une simple publication ([MS-OXCICAL]) : l'invité lit le refus dans le courrier. À voir en
vrai au lot 22.

## Licence

Le crate déclare `license = "AGPL-3.0-only"` dans son propre `Cargo.toml` (décision P2), et
non la licence `MIT OR Apache-2.0` du workspace : son code est porté de Stalwart
(`dav/calendar`, `groupware/calendar`, `groupware/scheduling`, publiés sous
`AGPL-3.0-only OR LicenseRef-SEL` — option AGPL retenue) ; le code de RustiCal
(`AGPL-3.0-or-later`) s'y combine ; les parties reprises de sabre/dav (BSD-3-Clause) gardent
leurs mentions. Les parties de Stalwart sous `LicenseRef-SEL` seule (propriétaire) ne sont
jamais utilisées (décision F5) ; les organisations multiples et leurs quotas sont écrits pour
Lyxal. Chaque élément porté est inscrit dans [`SOURCES.md`](SOURCES.md).

## Lots du programme qui le construisent

| Lot | Apport à ce crate |
| :- | :--- |
| 16 — CalDAV | Création du module : agendas, événements, recherche par période, lecture groupée, propriétés Apple |
| 18 — Planification | iTIP / iMIP : invitations internes et par e-mail, réponses, contre-propositions |
| 20 — JMAP agendas et contacts | Import (20b) et rappels (20c), réalisés, comme l'adresse `.ics` (20a), JSCalendar et le socle de synchronisation (20g-1) ; méthodes JMAP |
| 21, 22 — Durcissement, essais réels, clôture | Conformité, essais sur appareils réels, audit |

Prérequis : lots 1 (mots de passe d'application, réalisé), 3 (hôte), 14 et 15 (`lyxal_dav`) ;
le lot 18 exige le courrier (lots 5 et 6). Les lots 16 et 17 ne dépendent pas du courrier
(décision P9).

## Dépendances prévues

| Vers | Usage |
| :--- | :--- |
| `lyxal_dav` | XML DAV, iCalendar, récurrences bornées, fuseaux |
| `lyxal_mail` | Invitations par courrier : envoi par son contrat public de dépôt ; réception par l'événement `mail.message.received`, puis `MailStore` et `MailContent` |
| `lyxal_contacts` | Correspondants connus : `fn::contacts_known` (manifeste seulement, sans crate Rust) |
| `lyxal_i18n` | Textes et dates des courriers |
| `lyxal_core`, `lyxal_error`, `lyxal_surreal` | Entrées validées par le Core (§5.7.8), erreurs `CALENDAR_*`, wrappers `store.call_fn` |
| `lyxal_crypto` | Chiffrement au repos (niveau A), empreintes |
| `lyxal_secrets` | Clé « fichiers » de chaque organisation |
| `lyxal_auth` | Identités, organisations, permissions `calendar.*`, mots de passe d'application |
| `lyxal_scheduler` | Maintenance, planifiée par l'hôte |
| `lyxal_event`, `lyxal_runtime` | Événements `calendar.*`, module, workers, sondes de santé |
| `lyxal_storage` | Pièces jointes gérées, plus tard |

`lyxal_mail` ne connaît pas les agendas : aucun cycle. `lyxal_notification` consomme
`calendar.alarm.due` sans lien Cargo.

## Documents

* [`RECHERCHE_SOURCES.md`](RECHERCHE_SOURCES.md) — étude des sources (normes, serveurs, bibliothèques, clients).
* [`SOURCES.md`](SOURCES.md) — provenance : sources figées, tri du code propriétaire, éléments portés.
* [`ROADMAP.md`](ROADMAP.md) — lots à venir, essais réels à faire.
