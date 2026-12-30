# Lot 18 — Invitations

**Validé par le CTO le 2026-12-29 (délégation).** Règles d'ensemble :
[`PLAN_AGENDAS_CONTACTS.md`](../../docs/14-roadmap/PLAN_AGENDAS_CONTACTS.md) §12. Ce plan détaille les
sous-lots 18a et 18b1 à 18b3 ; les suivants y seront détaillés, fonctions SurrealQL nommées, avant leur écriture.

| Sous-lot | Contenu | État |
| :-: | :--- | :-: |
| 18a | Moteur des invitations dans `lyxal_dav`, sans base ni réseau | fusionné |
| 18b1 | Invitations entre collègues, boîtes d'arrivée et de départ, adresses d'une personne | fusionné |
| 18b2 | Disponibilités des collègues par `POST` | réalisé |
| 18b3 | `Schedule-Tag`, heures de travail, agenda par défaut choisi | réalisé |
| 18c | Invitations envoyées par courrier | à détailler |
| 18d | Invitations et réponses reçues par courrier | à détailler |
| 18e | Conformité RFC 6638, contre-propositions, logiciels simulés | à détailler |

## 18a — `lyxal_dav::itip`

### Contrat public (Rust)

| Élément | Rôle |
| :--- | :--- |
| `Scheduling { owner, zone, now, limits }` | Titulaire de l'agenda, fuseau, heure, bornes |
| `Scheduling::changes(old, new) -> Changes` | Messages à envoyer, texte à ranger, participants sans adresse |
| `Scheduling::receive(stored, message, sender) -> Applied` | Effet d'un message reçu : à ranger, déjà appliqué, dépassé |
| `Message`, `Method`, `Received`, `MAX_ATTENDEES`, `ItipError` | Types rendus ; `Debug` sans adresse ni texte |
| `Address::new` | Rendue publique : l'appelant donne les adresses du titulaire et l'expéditeur vérifié |

### Règles

1. **Un invité ne reçoit que ses occurrences.** Une occurrence où il n'est pas est retirée (`EXDATE`)
   de la série qu'il reçoit. Les invités qui ont les mêmes occurrences partagent un message.
2. **Annuler, c'est désinviter** : événement supprimé, marqué annulé ou rendu privé donnent le même
   message `CANCEL` ; supprimer ensuite l'événement annulé ne prévient plus personne.
3. **Répondre de nouveau** (RFC 6638 §3.2.8) : une heure, une durée, une occurrence ajoutée remettent
   les réponses à « à répondre », seulement sur le composant touché. Retirer des dates, raccourcir la
   série, changer un titre ne le font pas. `SEQUENCE` avance quand les dates changent.
4. **`significant`** distingue un changement de dates d'un changement de texte : 18c décidera d'un
   courrier selon lui.
5. **Texte réécrit mais équivalent** (ordre des lignes, durée au lieu de fin, UTC au lieu de Paris) :
   aucun message.
6. **L'invité** envoie sa réponse, date par date s'il le faut ; retirer une date de sa copie la
   refuse, supprimer sa copie refuse tout. Ses autres changements restent chez lui, sans refus.
7. **`SCHEDULE-AGENT=CLIENT` ou `NONE`** : le serveur se tait.
8. **Message reçu** : `REQUEST` et `CANCEL` de l'organisateur seul, `REPLY` d'un invité seul. Rappels,
   temps libre et couleur du titulaire gardés ; sa réponse aussi tant que les dates ne changent pas.
   Un message plus ancien que l'objet est écarté, un message rejoué ne change rien.
9. **Ordre des réponses** : l'heure de la dernière réponse appliquée est gardée sur la ligne de
   l'invité (`X-LYXAL-REPLIED`), jamais envoyée.
10. **Messages en retard** : désinviter avance `SEQUENCE`, pour qu'une nouvelle invitation passe ; une
    date annulée garde l'âge de son annulation (`X-LYXAL-REVOKED`) ; une réponse vaut tant que les
    dates n'ont pas changé depuis (`X-LYXAL-DATED`). Ces marques ne sont jamais envoyées.
11. Bornes : 200 invités, 16 Mio de messages par changement.

### Écarts choisis

* sabre ajoute à la liste celui qui répond sans être invité : refusé ici, une invitation transférée
  ne donne pas une place.
* Stalwart refuse à l'invité de modifier titre ou lieu : gardé chez lui, sans bruit.
* Réponse déléguée, `ADD`, `REFRESH`, `PUBLISH`, `COUNTER` : non pris ; contre-propositions en 18e.

### Fonctions Core et cryptographie

Aucune : ni SurrealQL ni primitive. Aucune dépendance nouvelle.

### Possibilités SurrealDB évaluées

Le 18a n'écrit rien en base : relations, plein texte, `LIVE`, `CHANGEFEED`, séquences, vues,
événements, accès et champs souples sont sans objet. À décider au 18b, mesures à l'appui : la boîte
d'arrivée en table ou en événements d'`event_outbox`, et `LIVE` pour prévenir un logiciel connecté.

### Preuves

`tests/itip.rs` (cas de sabre/vobject transposés, écarts commentés, échange complet entre deux
agendas), cible de fuzzing `itip` (texte rendu relisible, message rejoué sans effet).

## 18b1 — Invitations entre collègues

### Déroulement

1. Une personne enregistre ou supprime un événement. Si l'ancien ou le nouveau texte porte un
   organisateur, l'hôte demande à la base les **adresses du propriétaire de l'agenda** et compare les
   deux versions par `Scheduling::changes`.
2. Les destinataires sont cherchés parmi les membres actifs de l'organisation. **L'événement et les
   messages sont écrits dans la même transaction** : ni invitation perdue, ni invitation pour un
   événement refusé. `SCHEDULE-STATUS` vaut `1.2` pour un collègue, `5.2` pour les autres (jusqu'au
   18c, qui leur écrit par courrier).
3. Le worker `lyxal_calendar:calendar.scheduling` réserve les messages dus sous bail, les applique
   par `Scheduling::receive` à l'agenda du destinataire et les marque remis, **dans la même
   transaction que l'objet**. Un message rejoué ne change rien. Conflit : relu et rejugé ; panne :
   repris avec recul ; refus définitif : noté, jamais tu.
4. Une fois appliqué, le message est visible dans la boîte d'arrivée du destinataire, jusqu'à ce que
   son logiciel le supprime ou 30 jours.

Une réponse suit le même chemin vers l'organisateur.

### Règles

* **Adresses d'une personne** : adresses électroniques vérifiées de son identité, adresses de son
  compte de courrier, alias qu'elle peut utiliser comme expéditeur ou qui ne mènent qu'à elle. Une adresse désigne un collègue
  si elle est la sienne, ou un alias qui ne mène qu'à lui.
* Destinataire interne : adhésion active **et** `calendar.access`. Sinon, traité comme extérieur ;
  rien n'est dit de plus à l'organisateur.
* Un délégué qui écrit dans l'agenda d'un autre invite au nom du **propriétaire**.
* Les messages ne s'écrivent que par la session de l'hôte, au nom de la personne, droit jugé dans la
  transaction : une session de personne ne peut pas forger une invitation.
* Agenda qui reçoit : l'objet de même `UID` s'il existe chez le destinataire, sinon son premier agenda
  à lui qui accepte les événements, créé au besoin.
* Même `UID` d'une réunion dans deux agendas d'une personne : refusé
  (`unique-scheduling-object-resource`).
* Déplacer un objet ou supprimer un agenda entier n'envoie rien (comme sabre).
* Bornes : 200 destinataires par changement, 1 000 messages par personne et par jour UTC
  (table `calendar_message_day`, `fn::calendar_message_day` interne).

### Fonctions SurrealQL

| Fonction | Module | Rôle |
| :--- | :--- | :--- |
| `fn::auth_member_addresses` | `lyxal_auth` | Adresses vérifiées d'un membre actif |
| `fn::auth_address_members` | `lyxal_auth` | Membres actifs à qui sont ces adresses |
| `fn::auth_members_permitted` | `lyxal_auth` | Parmi des identités, membres qui ont une permission |
| `fn::mail_person_addresses` | `lyxal_mail` | Adresses qui désignent une personne |
| `fn::mail_address_people` | `lyxal_mail` | Personnes à qui mènent ces adresses |
| `fn::calendar_addresses` (interne) | `lyxal_calendar` | Réunion des deux premières |
| `fn::calendar_schedule_context` | `lyxal_calendar` | Adresses et fuseau du propriétaire d'un agenda |
| `fn::calendar_schedule_people` | `lyxal_calendar` | Destinataires internes parmi des adresses |
| `fn::calendar_messages_insert` (interne) | `lyxal_calendar` | Range les messages d'une écriture |
| `fn::calendar_message_claim` | `lyxal_calendar` | Réserve les messages dus |
| `fn::calendar_schedule_open` | `lyxal_calendar` | Objet de cet `UID`, ou agenda qui le recevra |
| `fn::calendar_schedule_apply` | `lyxal_calendar` | Écrit l'objet et marque le message, ensemble |
| `fn::calendar_message_fail` | `lyxal_calendar` | Reprise plus tard, ou refus définitif |
| `fn::calendar_inbox_list`, `fn::calendar_inbox_get`, `fn::calendar_inbox_delete` | `lyxal_calendar` | Boîte d'arrivée de la personne |

Aides internes de `lyxal_calendar` : `fn::calendar_person_check` (droit de parler pour une personne),
`fn::calendar_message_check` et `fn::calendar_messages_refusal` (contrôle et bornes des messages),
`fn::calendar_uid_elsewhere` (réunion dans un autre agenda), `fn::calendar_object_store` (écriture d'un
objet, commune au client et au worker), `fn::calendar_sealed_check` (texte chiffré et sa clé),
`fn::calendar_inbox_record` (message d'un nom d'adresse).

`fn::calendar_object_put` et `_delete` reçoivent `person` et `messages`, pour la session de l'hôte
seule. Table `calendar_message` (texte scellé comme un objet, rescellé après une rotation), étape
`messages` de `fn::calendar_purge`, événement `calendar.schedule.received` (identifiants seulement).
Erreurs : `CALENDAR_MESSAGE_LIMIT`, `CALENDAR_SCHEDULE_CONFLICT`, `CALENDAR_MESSAGE_NOT_FOUND`.
Dépendance de manifeste nouvelle : `lyxal_mail`.

`calendar.schedule.sent` du programme n'est pas écrit : personne n'en a l'usage.

### Protocole

`calendar-user-address-set`, `calendar-user-type`, `schedule-inbox-URL`, `schedule-outbox-URL` sur la
personne ; collections `inbox` et `outbox` dans son dossier (noms réservés) ; privilèges de la RFC
6638 §6 ; capacité `calendar-auto-schedule` annoncée.

### Fonctions Core et cryptographie

Core : `fn::validation_*` et `fn::sanitize_lowercase`, rien à ajouter. Textes scellés par
`SealedTexts` de `lyxal_secrets`, sans primitive nouvelle.

### Possibilités SurrealDB évaluées

| Possibilité | Décision |
| :--- | :--- |
| Transactions | utilisées : événement et messages ensemble, objet reçu et message ensemble |
| Événements | utilisés : publication de la remise |
| Index | `(state, due_at)` pour la réserve, `(recipient, state)` pour la boîte |
| Permissions, accès | boîte lisible et effaçable par son destinataire ; écriture par l'hôte seul |
| Relations | non : une relation disparaît avec l'un de ses bouts, un message doit survivre à l'événement supprimé (c'est l'annulation) |
| `LIVE SELECT` | non : le worker est réveillé dans le processus, et relit toutes les 15 s pour les messages d'un autre nœud |
| `CHANGEFEED` | non : la boîte est un état courant, pas un historique |
| Plein texte, similarité, séquences, vues, champs calculés, champs souples | sans objet : textes chiffrés, rien à chercher ni à numéroter |

### Preuves

SurrealQL : `tests/invitations.test.surql` (transaction, bornes, forgerie refusée, bail, organisation
voisine, boîte d'autrui). Rust : invitation, réponse, changement, annulation entre deux personnes ;
agenda délégué ; message rejoué ; personne sans agenda ; mesure à 200 invités.

## 18b2 — Disponibilités des collègues

**Validé par le CTO le 2026-12-29 (délégation)**, visibilité par défaut comprise.

### Déroulement

1. Le logiciel envoie à la boîte de départ un `VFREEBUSY` `METHOD:REQUEST` : un organisateur, 1 à 200
   personnes, une période de 366 jours au plus (RFC 6638 §5).
2. `lyxal_dav` contrôle la question et demande au magasin qui se laisse interroger, et par quels
   agendas ; il lit leurs textes par pages, hors de la boucle asynchrone, et n'en rend que des périodes.
3. Réponse `schedule-response` : pour chaque personne `2.0` et ses périodes, `3.7` si elle est inconnue
   ou ne se laisse pas interroger (même réponse), `5.1` si tout n'a pas pu être lu.

### Règles

* L'organisateur est la personne connectée (`valid-organizer` sinon).
* Comptent : les agendas d'événements de la personne, sauf ceux qu'elle a rendus transparents. Pas ceux
  qu'on lui partage.
* Sa réponse à une invitation : refusée ou déléguée, libre ; peut-être ou sans réponse,
  `BUSY-TENTATIVE`. Celui qui invite est occupé.
* **Visibilité (décision)** : dans une organisation, chacun voit quand ses collègues sont occupés, comme
  chez Google et Microsoft. Le réglage `freebusy_open` (installation, organisation) le referme : il faut
  alors un partage, au niveau `freebusy` au moins. Une autre organisation ne voit rien.
* Bornes par question : 32 Mio de textes, 4 Mio de réponse, un budget de calcul. Au-delà, `5.1` pour
  ceux qui restent.

### Contrat

| Élément | Rôle |
| :--- | :--- |
| `DavMethod::Post`, `DavCall::Post` | Méthode, offerte sur la boîte de départ seule |
| `DavStore::busy_people`, `DavStore::busy_texts` | Qui répond et par quels agendas ; page de textes (`BusyPerson`, `BusyCalendar`, `BusyPage`) |
| `DavCondition::ValidSchedulingMessage`, `ValidOrganizer` | Refus de la RFC 6638 §5.2 |
| `fn::calendar_busy_people` | Collègues interrogeables parmi des adresses, leurs adresses et leurs agendas ; session système |
| `fn::calendar_busy_calendars` (interne) | Agendas d'un collègue qui répondent à une personne |
| `fn::calendar_busy_texts` | Page de textes chiffrés d'un agenda sur une période ; session système |
| `calendar_settings.freebusy_open` | Réglage de visibilité, lu par `fn::calendar_settings_effective`, écrit par `fn::calendar_settings_set` |

Aucun code d'erreur nouveau. Core : `fn::validation_*`, rien à ajouter. Cryptographie : aucune
primitive ; textes ouverts par `SealedTexts`.

### Possibilités SurrealDB évaluées

| Possibilité | Décision |
| :--- | :--- |
| Index | `calendar_object_ends` : les années passées ne sont pas relues |
| Relations | `calendar_access` lue quand l'organisation ferme les disponibilités |
| Permissions, accès | textes entiers rendus à la seule session système, contrôlé dans la fonction |
| Vues, champs calculés | non : les périodes viennent de textes chiffrés que la base ne lit pas |
| `LIVE`, `CHANGEFEED`, événements, plein texte, séquences, transactions, champs souples | sans objet : une lecture seule, sur demande |

### Preuves

`lyxal_dav/tests/busy_people.rs` (réponse par personne, réponses aux invitations, texte illisible et
budget épuisé, refus), cible de fuzzing `webdav_engine` étendue, `tests/disponibilites.test.surql`,
`a_colleague_says_when_they_are_busy`. Mesure : 20 collègues de 100 événements, une semaine : 0,57 s.

## 18b3 — `Schedule-Tag`, heures de travail, agenda par défaut

**Validé par le CTO le 2026-12-29 (délégation)**, écarts avec les RFC compris.

### Déroulement

1. **`Schedule-Tag`** (RFC 6638 §3.2.10) : second numéro de version d'une réunion, qui ne bouge pas quand
   une réponse d'invité est appliquée. Un logiciel modifie la réunion avec `If-Schedule-Tag-Match` : les
   réponses arrivées depuis sa lecture ne le bloquent pas, et ne sont pas perdues.
2. **Heures de travail** (RFC 7953) : le logiciel écrit `calendar-availability` sur sa boîte d'arrivée.
   Une question posée à la boîte de départ rend le reste du temps `BUSY-UNAVAILABLE`.
3. **Agenda par défaut** : le logiciel écrit `schedule-default-calendar-URL` sur sa boîte d'arrivée ; les
   nouvelles invitations y arrivent.

### Règles

* `Schedule-Tag` :
  * seuls les objets que le propriétaire de l'agenda organise, ou où il est invité, en ont un. En-tête de
    `GET`, `HEAD`, `PUT`, `COPY`, `MOVE`, et propriété hors `allprop` ;
  * inchangé quand un message n'apporte que des réponses : celle d'un invité chez l'organisateur, celles
    des autres chez un invité. Nouveau dans tous les autres cas ;
  * `If-Schedule-Tag-Match` porte sur l'adresse de la requête ; tag différent ou ressource sans tag :
    `412`. Recontrôlé dans la transaction de l'écriture ;
  * `PUT` ainsi conditionné : la ligne de chaque invité autre que le titulaire reprend la réponse rangée,
    occurrence par occurrence (§3.2.10.1). Si une réponse arrive entre la lecture et l'écriture, la
    comparaison est refaite. Le texte rangé n'étant pas celui reçu, l'`ETag` est tu et le
    `Schedule-Tag` rendu.
* Heures de travail :
  * un `VCALENDAR` d'un à 64 `VAVAILABILITY` et de leurs fuseaux, 64 Kio au plus ; illisible, sans fuseau
    sur une date, ou trop long à calculer : `valid-calendar-data` et rien n'est écrit ;
  * priorités de la RFC 7953 : la plus haute (1) recouvre les autres, une priorité absente est la plus
    basse ; à égalité, `BUSY` l'emporte sur `BUSY-UNAVAILABLE`, puis `BUSY-TENTATIVE` ;
  * un événement l'emporte sur les heures de travail ; un texte illisible ou trop de calcul donne `5.1`,
    jamais « libre » ;
  * rien dans `free-busy-query`, qui parle d'un agenda.
* Agenda par défaut : à soi, actif, d'événements, sinon `403` `valid-schedule-default-calendar-URL`. Un
  `href` vide ou la propriété retirée rendent le choix au serveur : le premier créé. Le choix est rejugé
  à chaque lecture : agenda supprimé ou transféré, le premier le remplace.

### Écarts avec les RFC (décisions)

| Texte | Choix |
| :--- | :--- |
| RFC 6638 §4.3 : refuser la suppression de l'agenda par défaut (`default-calendar-needed`) | acceptée : l'agenda suivant prend la place, et un premier est créé au besoin. Le refus bloquerait qui veut ranger ses agendas |
| RFC 7953 §7.2.4 : un seul `VAVAILABILITY` dans la propriété | jusqu'à 64 : sans cela, les priorités n'auraient pas d'objet. Une exception (congés) s'écrit à côté des heures habituelles |
| RFC 7953 §7.2.4 : des `VAVAILABILITY` rangés dans les agendas | non lus : la propriété suffit |

### Contrat

| Élément | Rôle |
| :--- | :--- |
| `DavHeaders::if_schedule_tag_match`, `DavHeader::IfScheduleTagMatch` | Condition |
| `Object`, `Stored`, `ResourceState` : `schedule_tag` | Tag rendu et recontrôlé |
| `Received::Answers`, `Received::keeps_schedule_tag` | Message qui n'apporte que des réponses |
| `Scheduling::keep_answers` | Reprend dans un texte reçu les réponses rangées |
| `valid_availability`, `DavStore::busy_availability`, `BusyPerson::availability` | Contrôle du texte ; heures d'une personne, lues après réservation de mémoire |
| `DavCondition::ValidScheduleDefaultCalendar` | Refus de la RFC 6638 §4.3.1.2 |
| `calendar_object.schedule_seq` | Numéro du tag ; absent si l'objet n'est pas une réunion |
| table `calendar_inbox` | Réglages de la boîte d'arrivée d'une personne dans une organisation : agenda choisi, heures chiffrées |
| `fn::calendar_inbox_settings` | Réglages de la personne connectée, agenda effectif compris |
| `fn::calendar_inbox_settings_set` | Les écrit ensemble, ou rien |
| `fn::calendar_inbox_default` (interne) | Agenda qui reçoit les invitations d'une personne : le sien choisi, sinon le premier ; lu aussi par `fn::calendar_schedule_open` |
| `fn::calendar_busy_availability` | Heures chiffrées d'une personne ; session système |

Étendues : `fn::calendar_object_put`, `_store`, `_move`, `_refusal`, `fn::calendar_objects_project`,
`fn::calendar_expected_holds`, `fn::calendar_schedule_open`, `_apply`, `fn::calendar_busy_people`,
`fn::calendar_sealed_check`, `fn::calendar_key_reseal_list`, `fn::calendar_key_reseal`, `fn::calendar_purge`
(réglages d'une personne partie, effacés avec ses agendas).

`DavStore::busy_people`, `_texts` et `_availability` reçoivent l'adresse de la boîte de départ : l'hôte
choisit par elle le magasin qui répond. Sans elle, `POST` échouait sur l'hôte (18b2), que seuls les essais
du magasin couvraient. Capacité `calendar-availability` annoncée.

Aucun code d'erreur nouveau. Core : `fn::validation_*`, rien à ajouter. Cryptographie : aucune
primitive ; heures scellées par `SealedTexts`, liées à leur fiche, rescellées avec les autres textes.

### Possibilités SurrealDB évaluées

| Possibilité | Décision |
| :--- | :--- |
| Liens, relations | un lien `record<calendar_collection>` : un seul agenda choisi, rien à parcourir |
| Index | unique sur personne et organisation ; clé de scellement pour le rescellement |
| Événements | la garde de `calendar_object` refuse un `schedule_seq` que la personne forgerait |
| Permissions, accès | sa fiche à la personne seule ; heures des collègues à la seule session système |
| Transactions | tag, version comparée et écriture dans la même fonction |
| Champs calculés, vues | non : l'agenda effectif dépend de la personne et change avec les agendas ; calculé à la lecture |
| Séquences | non : le numéro est celui de l'agenda, déjà compté |
| `LIVE`, `CHANGEFEED`, plein texte, champs souples | sans objet : réglages lus à la demande |

### Preuves

`lyxal_dav` : `tests/schedule_tag.rs`, `tests/availability.rs`, `tests/itip.rs`, cibles de fuzzing
étendues ; `tests/planification.test.surql` ; essais entre deux personnes dans `tests/it/planning.rs`
(réponse et écriture simultanées comprises) ; tag, heures et `POST` par l'hôte
(`the_hosted_calendars_and_contacts_are_served`).
