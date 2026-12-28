# `lyxal_calendar` — agendas et CalDAV

**État : modèle de données et règles réalisés (sous-lot 16a), en SurrealQL.** Aucun hôte ne l'installe
encore : le crate Rust et le CalDAV sont les sous-lots suivants de
[`implementation_plan.md`](implementation_plan.md).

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
| `calendar_view` | ce qu'une personne en voit : adresse, nom, description, couleur, ordre, transparence, propriétés DAV inconnues |
| `calendar_object` | événement, tâche ou note : nom, UID, sorte, numéro, taille, bornes de temps |
| `calendar_body` | texte iCalendar chiffré par `lyxal_crypto` et sa clé scellée ; la base ne lit ni titre ni lieu |
| `calendar_tombstone` | objets supprimés, pour la synchronisation |
| `calendar_settings` | limites de l'installation et des organisations |

* **Numéros.** Chaque écriture d'un objet avance d'un le numéro (`seq`) de son agenda, que l'objet
  reçoit : il ordonne la synchronisation et fait l'ETag avec l'époque. Une époque nouvelle
  (`fn::calendar_sync_reset`, après une restauration de la base) périme ETag et jetons d'avant.
* **Garde.** Numéro suivant, limites, compteurs et pierres tombales sont tenus par un événement de la
  base, dans la transaction de l'écriture, d'où qu'elle vienne.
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
| `calendar.access` | membres | ses propres agendas ; utilisable par un mot de passe d'application |
| `calendar.manage` | administrateurs de l'organisation | limites, liste des agendas (compteurs, jamais un nom ni un contenu), transfert de l'agenda d'une personne partie ; celui d'une personne présente est refusé |
| `calendar.installation.manage` | administrateurs de la plateforme | limites de l'installation |
| `calendar.worker` | compte de service | maintenance |

## Fonctions publiques

| Fonction | Rôle |
| :--- | :--- |
| `fn::calendar_home_open` | agendas de la personne ; crée « Agenda » si elle n'en a aucun |
| `fn::calendar_collection_create`, `_get`, `_update`, `_delete` | un agenda |
| `fn::calendar_collection_list`, `_transfer` | administration |
| `fn::calendar_object_put`, `_delete`, `_move` | écritures d'un objet |
| `fn::calendar_object_get_many`, `_list` | lectures par noms ; par page, avec une période facultative |
| `fn::calendar_changes` | changements depuis un numéro |
| `fn::calendar_settings_get`, `_set` | limites |
| `fn::calendar_purge`, `fn::calendar_sync_reset` | maintenance |

Événements, sans nom, UID ni adresse : `calendar.collection.created`, `.updated`, `.deleted`,
`calendar.object.changed`.

Mesures (10 000 objets dans l'agenda, base en mémoire) : écriture 16 ms, suppression 10 ms,
déplacement 13 ms, changements récents 11 ms, 200 objets lus avec leur texte 0,17 s, page de 1 000
objets 0,42 s, un mois récent 40 ms.

## Licence

Le crate Rust déclarera `license = "AGPL-3.0-only"` dans son propre `Cargo.toml` (décision P2), et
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
| 17 — Tâches, partage, disponibilités | `VTODO`, `VJOURNAL`, partage, délégation, `free-busy-query`, alarmes et rappels |
| 18 — Planification | iTIP / iMIP : invitations internes et par e-mail, réponses, contre-propositions |
| 20 — JMAP agendas et contacts | JSCalendar, méthodes JMAP |
| 21, 22 — Durcissement, essais réels, clôture | Conformité, essais sur appareils réels, audit |

Prérequis : lots 1 (mots de passe d'application, réalisé), 3 (hôte), 14 et 15 (`lyxal_dav`) ;
le lot 18 exige le courrier (lots 5 et 6). Les lots 16 et 17 ne dépendent pas du courrier
(décision P9).

## Dépendances prévues

| Vers | Usage |
| :--- | :--- |
| `lyxal_dav` | XML DAV, iCalendar, récurrences bornées, fuseaux |
| `lyxal_mail` | Invitations par e-mail : envoi par son contrat public de dépôt ; réception en s'abonnant à `mail.message.received` (pièce `text/calendar`) |
| `lyxal_core`, `lyxal_error`, `lyxal_surreal` | Entrées validées par le Core (§5.7.8), erreurs `CALENDAR_*`, wrappers `store.call_fn` |
| `lyxal_crypto` | Empreintes (ETag) ; chiffrement au repos (niveau A) |
| `lyxal_auth` | Identités, organisations, permissions `calendar.*`, mots de passe d'application |
| `lyxal_scheduler` | Purge du journal de synchronisation, rappels |
| `lyxal_event`, `lyxal_runtime` | Événements `calendar.*`, module, workers, sondes de santé |
| `lyxal_storage` | Pièces jointes gérées, plus tard |

`lyxal_mail` ne connaît pas les agendas : aucun cycle. `lyxal_notification` consomme
`calendar.alarm.due` sans lien Cargo.

## Documents

* [`RECHERCHE_SOURCES.md`](RECHERCHE_SOURCES.md) — étude des sources (normes, serveurs, bibliothèques, clients).
* [`SOURCES.md`](SOURCES.md) — provenance : sources figées, tri du code propriétaire, éléments portés.
* [`ROADMAP.md`](ROADMAP.md) — lots à venir, essais réels à faire.
