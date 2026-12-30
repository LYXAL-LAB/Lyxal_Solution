# Lot 18 — Invitations

Règles d'ensemble : [`PLAN_AGENDAS_CONTACTS.md`](../../docs/14-roadmap/PLAN_AGENDAS_CONTACTS.md) §12. Les sous-lots
18a, 18b et 18c, fusionnés, sont décrits par le [`README.md`](README.md).

| Sous-lot | Contenu | État |
| :-: | :--- | :-: |
| 18d | Invitations et réponses reçues par courrier | validé par le CTO le 2026-12-30 (délégation) |
| 18e | Conformité RFC 6638, contre-propositions, logiciels simulés | réalisé, validé par le CTO le 2026-12-30 (délégation) |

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

Le contrôle porte sur un reçu (`calendar_message_receipt`, voir « Corrections » du 18e), pas sur la ligne, qui
disparaît quand la personne l'efface.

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

**Validé par le CTO le 2026-12-30 (délégation).**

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

* `Method::Counter`, `Method::DeclineCounter` ; `Applied::Proposed` ; `Scheduling::proposal(stored, asked)`, pour
  les deux, rend `Proposal { message, instance }` ; `DavStore::propose` rend `Proposed`.
* Corrigé par la revue : `REPLY` sans `ORGANIZER` accepté (**toutes les réponses d'Outlook étaient refusées**) ;
  `SCHEDULE-STATUS` écrit à la réponse (`REQUEST-STATUS`, sinon `2.0` ; RFC 6638 §4.2) ; `COMMENT` de l'invité
  transmis dans sa réponse ; `SCHEDULE-FORCE-SEND` inconnu ignoré et noté `2.3` (§7.2).
* Corrigé par les cas de CalDAVTester : passages de `SCHEDULE-AGENT` entre `SERVER`, `CLIENT` et `NONE` (table du
  §3.2.1.2 : rien ne partait) ; réponse écrite pour un invité nouveau remise à `NEEDS-ACTION` ; `SEQUENCE` qui ne
  recule plus ; réunion recréée après son annulation ; réunions à venir d'un agenda supprimé annulées ou refusées.

### Protocole

`POST` sur la boîte de départ : la RFC 6638 n'y prévoit que les disponibilités. Un `METHOD` `COUNTER` ou
`DECLINECOUNTER` y est une **extension Lyxal**, pour son interface ; réponse `schedule-response`, un
destinataire, `1.2` ou `1.1`. Refus : `valid-scheduling-message` (400), `valid-organizer` (403, au nom d'un
autre), 404 (réunion inconnue), 507 (limite du jour). Aucun logiciel du commerce ne s'en sert : Thunderbird et Outlook écrivent par
courrier, chemin 1.

### Fonctions SurrealQL (`functions/calendar_proposal.surql`)

| Fonction | Rôle |
| :--- | :--- |
| `fn::calendar_proposal_open` | Réunion d'un `UID` dans les agendas de la personne, avec son texte chiffré, ses adresses et le fuseau |
| `fn::calendar_proposal_send` | Met en file une contre-proposition ou un refus, sans écrire la réunion ; un refus retire la proposition |
| `fn::calendar_uid_open` (interne) | Objet d'un `UID` avec son texte, commune à la réception par courrier |
| `fn::calendar_proposal_check` (interne) | Contrôle de la réunion que vise une proposition reçue |
| `fn::calendar_proposals_close` (interne) | Retire de la boîte d'arrivée les propositions d'une réunion, toutes ou celles d'auteurs pour des occurrences |
| `fn::calendar_settle_check` (interne) | Contrôle des propositions que retire une écriture : adresses et occurrences touchées |

Étendues : `fn::calendar_message_check`, `fn::calendar_schedule_apply` (`proposal`), `fn::calendar_object_put`
(`settles` : retire les propositions), `fn::calendar_object_delete`, `fn::calendar_mail_receive`. `calendar_message` : méthodes
`COUNTER` et `DECLINECOUNTER`, `object` posé aussi pour une proposition reçue, champ nouveau `instance` (date
d'origine de l'occurrence).

Codes d'erreur : aucun nouveau (`CALENDAR_OBJECT_NOT_FOUND`, `CALENDAR_CHANGED`, `CALENDAR_MESSAGE_LIMIT`,
`CALENDAR_PERMISSION_DENIED`, `CALENDAR_INVALID_PARAMETERS`). Événement : aucun nouveau. Bornes : une proposition compte dans les 1 000 messages par personne et par
jour, envoyés comme reçus ; 1 Mio par demande ; une proposition ouverte par invité et par occurrence.

### Nos courriers jugés indésirables

Mesuré avec les règles embarquées, invitation signée : 4,5 = `FROM_INVALID` 2 + `ENV_FROM_INVALID` 2 +
`MIME_MA_MISSING_HTML` 1 + deux fois 0,1 − 0,7 (DKIM et DMARC). Les deux premières viennent des domaines
`.test` de l'essai, absents de la liste des suffixes publics : prouvé, les mêmes courriers en `.fr` ont
un score négatif et `.test` ajoute exactement 4 (`our_mails_are_not_junk`). Le reste vient de notre forme, corrigée :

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
* Agenda supprimé : les réunions passées partent sans message ; au-delà de 1 000 messages du jour, `507` et
  l'agenda reste, une partie des réunions déjà annulée.
* Réunion annulée puis recréée avec une `SEQUENCE` plus basse : acceptée si son `DTSTAMP` est plus récent.
* Autres exigences non prises : revue du `README.md` (réponses non diffusées aux autres invités, changements d'un
  invité gardés chez lui, agenda par défaut supprimable).

### Corrections : propositions qui reviennent, ou retirées à tort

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

### Preuves

`crates/lyxal_dav/tests/itip.rs` ; `tests/propositions.test.surql` ; à travers l'hôte, `tests/it/imip_software.rs`
(formes d'Outlook, Gmail, Apple et Thunderbird, dans les deux sens), `tests/it/proposals.rs`, `tests/it/scheduling.rs` (cas de CalDAVTester) ; score anti-spam de nos
courriers, essai permanent ; fuzzing de `itip`.
