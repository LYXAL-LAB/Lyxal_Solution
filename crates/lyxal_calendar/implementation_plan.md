# Lot 18 — Invitations

**Validé par le CTO le 2026-12-29 (délégation).** Règles d'ensemble :
[`PLAN_AGENDAS_CONTACTS.md`](../../docs/14-roadmap/PLAN_AGENDAS_CONTACTS.md) §12. Ce plan détaille les
sous-lots 18a, 18b1 à 18b3, 18c et 18d ; le dernier y sera détaillé, fonctions SurrealQL nommées, avant son écriture.

| Sous-lot | Contenu | État |
| :-: | :--- | :-: |
| 18a | Moteur des invitations dans `lyxal_dav`, sans base ni réseau | fusionné |
| 18b1 | Invitations entre collègues, boîtes d'arrivée et de départ, adresses d'une personne | fusionné |
| 18b2 | Disponibilités des collègues par `POST` | réalisé |
| 18b3 | `Schedule-Tag`, heures de travail, agenda par défaut choisi | réalisé |
| 18c | Invitations envoyées par courrier | réalisé, validé par le CTO le 2026-12-30 (délégation) |
| 18d | Invitations et réponses reçues par courrier | validé par le CTO le 2026-12-30 (délégation) |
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

## 18c — Invitations envoyées par courrier

**Validé par le CTO le 2026-12-30 (délégation).**

### Déroulement

1. Comme au 18b1, une écriture compare deux versions. Un destinataire que l'organisation ne connaît pas
   reçoit maintenant un message : il est rangé dans `calendar_message`, **dans la transaction de
   l'événement**, sans `recipient` mais avec l'auteur, l'objet et une empreinte de l'invité.
   `SCHEDULE-STATUS` vaut `1.1`.
2. Le worker `lyxal_calendar:calendar.scheduling` compose le courrier (texte, iCalendar, pièce) et le
   dépose par `MailIngest::queue_submission`, origine `module`, **au nom de l'organisateur** :
   `lyxal_mail` contrôle son compte, son droit `mail.send` et son adresse. Le message passe à `sent`.
3. `lyxal_mail` signe, envoie, réessaie. S'il échoue, `mail.submission.failed` ou `.bounced` nous parvient
   par `lyxal_event` ; le message passe à `failed`.
4. Le worker recopie l'échec sur la ligne de l'invité, sans changer le `Schedule-Tag`, puis le message
   passe à `refused`.

Une réponse (`REPLY`) à un organisateur extérieur suit le même chemin.

### Règles

* **Qui reçoit** : toute adresse qui n'est à personne ici, un courrier par destinataire, `To` = lui seul.
  Une autre organisation de la même installation est servie de même.
* **Rien ne part deux fois** : la clé d'idempotence du dépôt vient de l'identifiant du message. Arrêt entre
  le dépôt et sa note : le message est repris, `lyxal_mail` rend l'envoi déjà en file.
* **Quand écrire** : à chaque changement visible de l'invité. `significant` (18a) choisit l'objet du
  courrier, « Nouvelle date » ou « Mise à jour », et non l'envoi : un changement de lieu doit se savoir.
* **`SCHEDULE-STATUS`** (RFC 6638 §3.2.9) :

  | Code | Quand |
  | :-: | :--- |
  | `1.1` | message rangé pour l'envoi. « Envoyé, remise inconnue » : la définition que la RFC donne pour iMIP |
  | `3.7` | adresse refusée comme invalide |
  | `3.8` | organisateur sans compte de courrier actif, sans `mail.send`, ou adresse qui n'est pas à lui |
  | `5.1` | essais épuisés, ou message trop gros |
  | `5.2` | refusé par le serveur du destinataire, ou retour de non-remise |

  Jamais `1.2` (remis) : le serveur distant accepte sans dire que l'invité l'a reçu, et `1.2` pour une
  adresse de l'installation dirait qui est hébergé ici. Pas de `1.0` non plus : il faudrait réécrire la
  réunion une fois par invité pour dire que tout va bien, et chaque logiciel la relirait.
* **Échec dépassé** : une nouvelle invitation au même invité détache la précédente ; son échec tardif ne
  remplace pas l'état de la nouvelle.
* **Objet supprimé** : rien à noter ; l'échec reste dans `calendar_message` et dans l'événement
  `calendar.schedule.failed`.
* **`Schedule-Reply: F`** (RFC 6638 §8.1) sur `DELETE` : l'invité supprime sans répondre. L'en-tête n'était
  pas lu au 18b1 ; il l'est maintenant, vers un collègue comme vers l'extérieur. Il n'empêche pas les
  annulations d'un organisateur. `SCHEDULE-AGENT=CLIENT` ou `NONE` : rien, comme au 18a.
* **Bornes** : 200 messages par écriture et 1 000 par personne et par jour, collègues compris (18b1) ;
  messages et destinataires du jour du compte de courrier de l'organisateur ; taille de `lyxal_mail`.
  Une limite du jour atteinte est réessayée, puis abandonnée en `5.1`.

### Le courrier

`multipart/mixed` : une partie `multipart/alternative` (texte simple, puis `text/calendar;
method=…; charset=UTF-8`), et pour `REQUEST` et `CANCEL` la pièce `invite.ics` (`application/ics`), que
lisent les logiciels qui ne regardent pas l'alternative ; Stalwart fait de même. Ni HTML ni image.
`Auto-Submitted: auto-generated` évite une réponse d'absence. `Message-ID` et `Date` sont mis par le
worker d'envoi.

* Titre, lieu, description et noms sont des textes d'utilisateur : dans un en-tête, caractères de contrôle
  retirés et mots encodés (RFC 2047) ; ailleurs, dans un corps en Base64.
* Une adresse d'invité ne paraît que dans `To` (la sienne) et dans l'iCalendar.
* Textes par `lyxal_i18n`, espace `calendar`, français et anglais ; langue de l'organisateur, sinon de
  l'organisation, sinon de l'installation. Celle de l'invité n'est pas connue.
* Dates dans le fuseau de l'événement, écrit à côté ; date seule pour une journée entière ; dix dates au
  plus.

### Extension du contrat de `lyxal_mail`

`fn::mail_submission_begin`, origine `module`, accepte `identity` et `tenant` ensemble : l'envoi part au
nom de cette personne, sous les règles d'un dépôt qu'elle ferait elle-même (compte actif, `mail.send`,
`fn::mail_sender_allowed`), et compte dans ses limites du jour, pas dans celle des modules. Réservé à la
session système et au compte de service `mail.worker` : un relais `mail.relay` ne peut pas emprunter une
adresse. `idempotency_key` devient permise, facultative, pour toute origine `module` ;
elle est propre à l'organisation et au compte qui envoie. `lyxal_mail` ne sait
rien des agendas.

### Fonctions SurrealQL

| Fonction | Module | Rôle |
| :--- | :--- | :--- |
| `fn::calendar_message_sent` | `lyxal_calendar` | Message déposé : `pending` → `sent`, sous bail |
| `fn::calendar_message_outcome` | `lyxal_calendar` | Échec rapporté par `lyxal_mail` ; rejouable |
| `fn::calendar_status_open` | `lyxal_calendar` | Réunions dont un échec est à noter, avec leur texte chiffré |
| `fn::calendar_status_apply` | `lyxal_calendar` | Écrit la réunion et solde les messages, ensemble |
| `fn::calendar_write_check` (interne) | `lyxal_calendar` | Contrôle d'un objet écrit par le worker, commun avec `fn::calendar_schedule_apply` |
| `fn::calendar_status_check`, `fn::calendar_message_locale` (internes) | `lyxal_calendar` | Contrôle d'un `SCHEDULE-STATUS` ; langue d'un courrier |
| `fn::calendar_message_settle` (interne) | `lyxal_calendar` | État d'un message abandonné : `failed` s'il reste une réunion où le noter, sinon `refused` |
| `fn::auth_locale_candidates` | `lyxal_auth` | Langues voulues : celle de la personne, puis de l'organisation |
| `fn::mail_module_person` (interne) | `lyxal_mail` | Compte et droit de la personne au nom de qui un module envoie |

Étendues : `fn::calendar_message_check`, `_messages_refusal`, `_messages_insert`, `_message_claim`,
`_message_fail`, `fn::calendar_object_put`, `_delete` ; `fn::mail_submission_begin`, `_origin`, `_refusal`,
`fn::mail_send_counters`.

`calendar_message` : `recipient` devient facultatif ; champs `author`, `object`, `guest`, `status` ; états
`sent` et `failed`. Une seule table garde une seule file, un seul bail, une seule purge et un seul
rescellement. Le texte chiffré d'un courrier commence par une ligne : sorte de message et adresse.

Événement nouveau : `calendar.schedule.failed` (identifiants, méthode, code). Abonnements :
`mail.submission.failed` et `.bounced`, hôte `lyxal_groupware`. Aucun code d'erreur nouveau.

Dépendances nouvelles : manifeste, `lyxal_i18n` ; Cargo, `lyxal_mail`, `lyxal_i18n`, `lyxal_event` et
`lyxal_crypto` (BLAKE3). `lyxal-groupware` installe `lyxal_i18n`.

### Fonctions Core et cryptographie

Core : `fn::validation_*`, rien à ajouter. Cryptographie : BLAKE3 existant de `lyxal_crypto` pour
l'empreinte de l'invité (liée à l'objet) et la clé d'idempotence ; textes par `SealedTexts`. Aucune
primitive nouvelle.

### Possibilités SurrealDB évaluées

| Possibilité | Décision |
| :--- | :--- |
| Transactions | événement et messages ensemble ; état de l'invité et message soldé ensemble |
| Événements (`DEFINE EVENT`) | échec publié avec le changement d'état |
| Index | la file (`state`, `due_at`) sert aussi aux échecs à noter ; (`object`, `guest`) pour détacher |
| Relations, références | lien simple : un message a un objet au plus, et lui survit |
| Permissions, accès | courrier lu et écrit par la session système seule |
| `LIVE` | non : `lyxal_event` garde un échec même si l'hôte est arrêté, `LIVE` le perdrait |
| `CHANGEFEED`, séquences, vues, champs calculés, plein texte, champs souples | sans objet |

### Preuves

`tests/courrier.test.surql` ; `lyxal_mail` : `tests/envoi.test.surql`, `tests/it/queue.rs` ;
`lyxal_dav` : drapeau de première invitation, `Schedule-Reply` ; composition du courrier relue par
`mail-parser` ; `lyxal-groupware`, d'une réunion enregistrée par CalDAV jusqu'au message reçu par un
serveur SMTP d'essai, refus et échec compris (`tests/it/imip.rs`).

## 18d — Invitations, réponses et annulations reçues par courrier

**Validé par le CTO le 2026-12-30 (délégation).**

### Déroulement

1. `lyxal_mail` inscrit un message et publie `mail.message.received`, comme aujourd'hui : la remise ne
   change pas et n'attend rien. Le handler `calendar.mail_received` lit l'événement après elle.
2. Il s'arrête sur l'événement seul si le courrier est indésirable, retenu ou sans `DMARC pass`. Sinon il lit
   la fiche du message : une seule adresse `From`, dossier autre que « Indésirables » et « Corbeille », une
   partie `text/calendar` à traiter. **Un courrier sans agenda n'est jamais ouvert.**
3. Il lit cette partie seule (plage du contenu), la décode, contrôle le texte hors de la boucle asynchrone et
   le range chiffré dans `calendar_message`, la file du 18b1, par `fn::calendar_mail_receive`, qui juge le
   destinataire, l'`UID` et le correspondant.
4. Le worker `calendar.scheduling` l'applique par `Scheduling::receive` (18a), comme le message d'un
   collègue : organisateur, invité, `SEQUENCE` et dates y sont jugés. Le message est ensuite dans la boîte
   d'arrivée CalDAV.

### Qui peut agir

* **Expéditeur vérifié** : `reception.dmarc = "pass"` et une seule adresse `From`. `none`, `fail`,
  `temperror` ou la dérogation ARC ne suffisent pas. `Sender` et `Reply-To` ne comptent pas.
* `REPLY` : l'expéditeur est l'invité qui répond, le destinataire est l'organisateur, l'`UID` est dans un de
  ses agendas. `REQUEST`, `CANCEL` : l'expéditeur est l'organisateur.
* `REQUEST` d'un `UID` déjà dans l'agenda : mise à jour, appliquée si l'organisateur est le même. `UID`
  nouveau : seulement d'un **correspondant connu**.
* **Connu** veut dire : l'adresse est sur une fiche des carnets que la personne voit (les siens, ou partagés
  avec elle et non masqués), ou elle est celle d'un collègue qui a un agenda. C'est ce que la personne ou son organisation a
  inscrit elle-même. Non retenu : « déjà reçu un courrier de lui », qu'un inconnu obtient seul ; « déjà
  écrit à lui » (`mail_spam_reputation`, sorte `sent_to`), empreinte sous une clé interne à l'anti-spam,
  absente si l'anti-spam est coupé ; expéditeurs approuvés, réglage de filtrage qui vise aussi des domaines
  entiers.
* **Provisoire** (AG20) : la réponse que le courrier prête à la personne est ignorée, à l'ajout comme à chaque
  mise à jour. Une réunion nouvelle est donc `NEEDS-ACTION` ; ensuite sa propre réponse est gardée tant que les
  dates ne changent pas, et redemandée sinon. Le créneau est `BUSY-TENTATIVE` pour ses collègues, et son logiciel lui demande de répondre.
  Rien n'est répondu à sa place.
* Une personne ne reçoit pas d'elle-même une invitation ou une annulation : sa copie ne remplace pas
  l'original.
* **Refus** : rien ne change dans l'agenda, le message reste dans la boîte aux lettres, l'expéditeur n'en sait
  rien. Le journal porte l'identifiant du message et la raison.
* Autre organisation de la même installation : même chemin, mêmes contrôles.
* Courrier libéré de quarantaine : il garde son verdict et n'agit pas ; la personne ouvre la pièce elle-même.
* Boîte sans personne, personne sans `calendar.access` ou partie : rien.

### Autres méthodes

| Méthode | Sort | Pourquoi |
| :--- | :--- | :--- |
| `COUNTER`, `DECLINECOUNTER` | 18e | une contre-proposition se montre et se décide |
| `ADD` | ignorée | rare, dépend de l'ordre d'arrivée ; la mise à jour entière suivante la rattrape |
| `REFRESH` | ignorée | y répondre renverrait la réunion sans que l'organisateur le veuille |
| `PUBLISH` | ignorée | n'invite personne ; s'ajoute par le logiciel |

### Courrier hostile

* Parties lues dans la structure déjà rangée (1 000 parties et 20 niveaux au plus, bornes de la remise), sans
  entrer dans un message joint. Une partie doit annoncer sa méthode (RFC 6047 §2.4), en UTF-8 ou ASCII.
* Plusieurs parties : celle du corps l'emporte sur les pièces jointes ; deux du même rang, rien.
* 1,5 Mio encodé et 1 Mio décodé au plus, contrôlés avant la lecture et après le décodage ; lecture sous
  `Limits` et `Budget` de `lyxal_dav` (profondeur, composants, occurrences).
* `METHOD` différente de celle du MIME, plusieurs `VCALENDAR`, `UID` absent, plus de 200 participants : rien
  n'est rangé.
* 1 000 messages reçus par courrier, par personne et par jour UTC ; au-delà, ignorés et notés.

### Deux fois le même

L'identifiant de `calendar_message` est l'empreinte BLAKE3 du compte et de l'`email_id` : un événement livré
deux fois, ou un message que Sieve range dans deux dossiers, ne donne qu'une ligne. Un courrier renvoyé
donne une ligne nouvelle, que le moteur juge sans effet.

### Restes corrigés

* `fn::calendar_status_open` réserve ce qu'il rend : `due_at` est repoussé (10 s, doublé jusqu'à une heure).
  Un échec impossible à noter passe derrière les autres au lieu de bloquer la file.
* Étape de maintenance `settings` : les réglages `calendar_inbox` d'une personne partie sont datés
  (`departed_at`), puis effacés après le délai, qu'elle ait ou non un agenda ; l'étape `departed` ne s'en
  occupe plus.

### Fonctions SurrealQL

| Fonction | Module | Rôle |
| :--- | :--- | :--- |
| `fn::calendar_mail_receive` | `lyxal_calendar` | Juge un courrier et le met dans la file : `{ outcome }` = `queued`, `duplicate`, `unknown`, `own`, `no_calendar` ou `limit` |
| `fn::calendar_correspondent_known` (interne) | `lyxal_calendar` | L'adresse est-elle celle d'un correspondant connu |
| `fn::calendar_retry_delay` (interne) | `lyxal_calendar` | Recul d'un essai, commun à la file et aux échecs à noter |
| `fn::contacts_known` | `lyxal_contacts` | L'adresse est-elle dans un carnet que la personne voit |
| `fn::contacts_visible_books`, `fn::contacts_book_words` (internes) | `lyxal_contacts` | Carnets qu'une personne voit, et texte cherché dans l'index : communs avec `fn::contacts_complete` |

Étendues : `fn::calendar_message_claim` (rend `by_mail`), `fn::calendar_schedule_open` (rejuge
« connu » : l'événement a pu être supprimé entre-temps), `fn::calendar_status_open`, `fn::calendar_message_fail`,
`fn::calendar_message_settle`, `fn::calendar_purge`. Appelées : `fn::mail_account_get`, `fn::mail_message_get`,
`fn::mail_mailbox_get`, `fn::mail_content_open`, `fn::auth_members_permitted`.

Champs : `calendar_message.by_mail`, `calendar_message_day.received`, `calendar_inbox.departed_at`. Aucun
code d'erreur nouveau. Abonnement : `mail.message.received`, hôte `lyxal_groupware`.

`lyxal_calendar` dépend maintenant de `lyxal_contacts` (manifeste seulement ; pas de cycle).
`lyxal_mail` : une fonction Rust publique, `mime::decode_transfer`, sur le décodeur existant d'IMAP.

### Limites connues

* Un message déplacé avant sa lecture change d'identifiant : il n'agit pas.
* Une invitation envoyée par un service au nom d'un autre (`From` différent de l'organisateur) n'agit pas.
* DMARC vérifie un domaine : la partie locale est garantie par ce domaine.

### Fonctions Core et cryptographie

Core : `fn::validation_*`, rien à ajouter. Cryptographie : BLAKE3 et `SealedTexts` existants, aucune
primitive nouvelle.

### Possibilités SurrealDB évaluées

| Possibilité | Décision |
| :--- | :--- |
| Transactions | message rangé et compté ensemble ; objet et remise ensemble (18b1) |
| Plein texte | utilisé : l'index de complétion des carnets réduit la recherche, l'égalité exacte décide ; un index de plus sur chaque adresse serait écrit à chaque fiche |
| Index | la file (`state`, `due_at`) sert telle quelle ; (`collection`, `uid`) pour l'`UID` |
| Événements (`DEFINE EVENT`) | `calendar.schedule.received`, déjà publié à l'application |
| Permissions, accès | session système de l'hôte seule, au nom de la personne |
| `LIVE` | non : `lyxal_event` garde un courrier reçu pendant un arrêt du worker |
| Relations, `CHANGEFEED`, séquences, vues, champs calculés, vecteurs, champs souples | sans objet |

### Preuves

`tests/recus.test.surql`, essais de `src/schedule/incoming.rs` (courriers hostiles) ; `lyxal_contacts` : `tests/completion.test.surql` ;
`lyxal-groupware`, du message reçu en SMTP jusqu'à l'agenda lu en CalDAV, avec un DNS d'essai qui publie SPF et DMARC (`tests/it/imip_received.rs`) : invitation, mise à jour, annulation,
réponse, rejeu, chaque refus, et deux organisations de l'installation.

## 18e — Conformité, contre-propositions, logiciels simulés

**À valider par le CTO.**

### Ce que font les logiciels (sources publiques)

| Logiciel | Contre-proposition | Source |
| :--- | :--- | :--- |
| Outlook, Exchange | propose un début et une fin, rien d'autre ; `COUNTER` d'un seul événement et d'un seul `ATTENDEE`, **sans `ORGANIZER`**, avec `X-MS-OLK-ORIGINALSTART` et `X-MS-OLK-ORIGINALEND` ; acceptée, l'organisateur déplace la réunion ; ne sait pas envoyer `DECLINECOUNTER` | [MS-STANOICAL] §2.2.118, 2.2.122, 2.2.123 ; [MS-OXCICAL] |
| Thunderbird | affiche le `COUNTER` reçu par courrier, compare `SEQUENCE`, respecte `X-MICROSOFT-DISALLOW-COUNTER` ; refuser envoie `DECLINECOUNTER`, accepter modifie l'événement | `calendar/base/modules/utils/calItipUtils.sys.mjs` |
| Google Agenda | « Proposer une autre heure », avec Exchange aussi ; forme du message **non établie** (aucun exemple brut public trouvé) | annonce Google Workspace, juillet 2018 |
| Apple Calendrier | **non établi** : aucune documentation ni source trouvée | — |

Stalwart, sabre et CalDAVTester ne traitent pas `COUNTER`.

### Contre-propositions

1. **Reçue**, par courrier (mêmes contrôles qu'au 18d) ou d'un collègue : `Scheduling::receive` vérifie que le
   titulaire organise la réunion, que l'expéditeur y est invité, qu'il n'y a qu'un événement, daté, et que
   `SEQUENCE` n'est pas dépassée. Rend `Applied::Proposed { instance }`. **Rien n'est écrit dans la réunion**, ni
   la date ni la réponse de l'invité.
2. **Montrée** : le message `COUNTER` appliqué est dans la boîte d'arrivée CalDAV de l'organisateur, et
   `calendar.schedule.received` le signale avec sa méthode (sans donnée personnelle). Une nouvelle proposition du même invité pour la
   même occurrence remplace la précédente.
3. **Acceptée** : l'organisateur modifie sa réunion ; la mise à jour part à tous (18a). Nouvelle date,
   annulation ou suppression : les propositions de la réunion sont retirées de sa boîte.
4. **Refusée** : `POST` d'un iCalendar `METHOD:DECLINECOUNTER` sur la boîte de départ ; le refus part à l'invité,
   collègue ou par courrier, et la proposition est retirée. L'effacer de la boîte d'arrivée la retire sans
   prévenir.
5. **Envoyée** : `POST` d'un `METHOD:COUNTER` sur la boîte de départ d'un invité. Refusée si l'organisateur
   l'interdit (`X-MICROSOFT-DISALLOW-COUNTER:TRUE`).

Le texte envoyé est toujours recomposé depuis la copie rangée : d'une demande, on ne prend que `UID`,
`RECURRENCE-ID`, les dates, `LOCATION`, `COMMENT`, le `PARTSTAT` de l'auteur ou, pour un refus, l'invité visé. `DECLINECOUNTER` reçu : visible
dans la boîte d'arrivée, sans autre effet.

### Moteur (`lyxal_dav::itip`)

* `Method::Counter`, `Method::DeclineCounter` ; `Applied::Proposed` ; `Scheduling::propose(stored, asked)` et
  `Scheduling::decline(stored, asked)` rendent `Proposal { message, instance }` ; `ItipError::Forbidden`.
* Corrigé par la revue : `REPLY` sans `ORGANIZER` accepté (**toutes les réponses d'Outlook étaient refusées**) ;
  `SCHEDULE-STATUS` écrit à la réponse (`REQUEST-STATUS`, sinon `2.0` ; RFC 6638 §4.2) ; `COMMENT` de l'invité
  transmis dans sa réponse ; `SCHEDULE-FORCE-SEND` inconnu ignoré et noté `2.3` (§7.2).

### Protocole

`POST` sur la boîte de départ : la RFC 6638 n'y prévoit que les disponibilités. Un `METHOD` `COUNTER` ou
`DECLINECOUNTER` y est une **extension Lyxal**, pour son interface ; réponse `schedule-response`, un
destinataire, `1.2` ou `1.1`. Refus : `valid-scheduling-message` (400), `valid-organizer` (403, au nom d'un
autre), 404 (réunion inconnue). Aucun logiciel du commerce ne s'en sert : Thunderbird et Outlook écrivent par
courrier, chemin 1.

### Fonctions SurrealQL (`functions/calendar_proposal.surql`)

| Fonction | Rôle |
| :--- | :--- |
| `fn::calendar_proposal_open` | Réunion d'un `UID` dans les agendas de la personne, avec son texte chiffré, ses adresses et le fuseau |
| `fn::calendar_proposal_send` | Met en file une contre-proposition ou un refus, sans écrire la réunion ; un refus retire la proposition |
| `fn::calendar_proposals_close` (interne) | Retire de la boîte d'arrivée les propositions d'une réunion, toutes ou celles d'un auteur pour une occurrence |

Étendues : `fn::calendar_message_check`, `fn::calendar_schedule_apply` (`proposal`), `fn::calendar_object_put`
(`reschedules`), `fn::calendar_object_delete`, `fn::calendar_mail_receive`. `calendar_message` : méthodes
`COUNTER` et `DECLINECOUNTER`, `object` posé aussi pour une proposition reçue, champ nouveau `instance` (date
d'origine de l'occurrence).

Codes d'erreur : aucun nouveau (`CALENDAR_OBJECT_NOT_FOUND`, `CALENDAR_CHANGED`, `CALENDAR_MESSAGE_LIMIT`,
`CALENDAR_PERMISSION_DENIED`, `CALENDAR_INVALID_PARAMETERS`). Événement : aucun nouveau. Bornes : une proposition compte dans les 1 000 messages par personne et par
jour, envoyés comme reçus ; 1 Mio par demande ; une proposition ouverte par invité et par occurrence.

### Nos courriers jugés indésirables

Mesuré avec les règles embarquées, invitation signée : 4,5 = `FROM_INVALID` 2 + `ENV_FROM_INVALID` 2 +
`MIME_MA_MISSING_HTML` 1 + deux fois 0,1 − 0,7 (DKIM et DMARC). Les deux premières viennent des domaines
`.test` de l'essai, absents de la liste des suffixes publics : à prouver avec un domaine réel. Le reste vient
de notre forme, corrigée :

* partie `text/html` de même contenu que le texte ;
* réponse, contre-proposition et refus : `multipart/alternative` seul, sans `multipart/mixed` d'une seule partie ;
* textes en `quoted-printable` au lieu de Base64 ; objet et nom écrits en clair quand ils sont en ASCII.

Ni règle, ni poids, ni seuil changés ; aucune exception.

### Fonctions Core et cryptographie

Core : `fn::validation_*`, rien à ajouter. Cryptographie : aucune primitive nouvelle.

### Possibilités SurrealDB évaluées

| Possibilité | Décision |
| :--- | :--- |
| Table à part pour les propositions | non : le message appliqué est la proposition, déjà chiffré, purgé, rescellé et montré par la boîte d'arrivée |
| Transactions | proposition rangée et précédente retirée ensemble ; refus mis en file et proposition retirée ensemble |
| Index | (`object`, `guest`) sert aussi à retrouver les propositions d'une réunion |
| Références (`REFERENCE ON DELETE`) | non sur `object` : un courrier d'annulation survit à la réunion ; retrait explicite |
| Événements (`DEFINE EVENT`) | `calendar.schedule.received` porte déjà la méthode |
| `LIVE`, `CHANGEFEED`, relations, séquences, vues, champs calculés, plein texte, vecteurs, champs souples | sans objet |

### Décisions hors plan

* Le `PARTSTAT` d'un `COUNTER` n'est pas appliqué : une contre-proposition ne change rien seule. Un invité qui
  « refuse et propose » dans Outlook reste donc « sans réponse » jusqu'à la décision.
* `POST` d'une contre-proposition : extension Lyxal (ci-dessus).
* Exigences de la RFC 6638 non prises : voir la revue du `README.md`.

### Preuves

`crates/lyxal_dav/tests/itip.rs` ; `tests/propositions.test.surql` ; à travers l'hôte, `tests/it/imip_software.rs`
(formes d'Outlook, Gmail, Apple et Thunderbird, dans les deux sens), `tests/it/proposals.rs` ; score anti-spam de nos
courriers, essai permanent ; fuzzing de `itip`.
