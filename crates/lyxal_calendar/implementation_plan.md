# Plan — sous-lot 17b : partage des agendas et des carnets

Validé par le CTO le 2026-12-29 (délégation). Cadre : `docs/14-roadmap/PLAN_AGENDAS_CONTACTS.md` (§8, AG5,
AG9, AG10). Le 17a (tâches et notes), les 17b1, 17b2 et 17b3 sont réalisés. Supprimé à la fin du lot.

## Étapes

| Étape | Contenu |
| :- | :--- |
| 17b1 | Agendas, base : relation `calendar_access`, niveau d'une personne, vues des agendas partagés, fonctions, essais |
| 17b2 | Agendas, Rust : droits rendus par CalDAV, événements privés masqués, essais à deux personnes |
| 17b3 | Carnets : même modèle (`contacts_access` ; niveaux `read`, `write`, `manage`) ; complétion dans les carnets partagés |
| 17b4 | Documents ; mesures. Le partage depuis Calendrier d'Apple (`calendarserver-sharing`, extension sans norme) attend le lot 21 : il s'écrit avec un appareil Apple pour vérifier ses échanges ; d'ici là un partage se règle par les fonctions publiques |

## Modèle

* **`calendar_access`**, `TYPE RELATION IN auth_identity | auth_role | auth_organization OUT calendar_collection` :
  `tenant`, `level`, `name` (proposé au bénéficiaire), `granted_by`, dates. Unique (`in`, `out`), index `out`,
  200 partages par agenda. Le bénéficiaire existe et est de l'organisation de l'agenda : contrôlé par une garde,
  d'où que vienne l'écriture (sans `ENFORCED`, dont le refus n'a pas de code).
* **Niveau d'une personne** (`fn::calendar_level`, interne) : propriétaire, sinon le plus haut de ce qu'elle
  reçoit par elle-même, ses rôles ou l'organisation. Calculé à chaque appel : un retrait vaut tout de suite.
* **Vue** (`calendar_view`) : créée pour le bénéficiaire à l'ouverture de son dossier, adresse tirée au
  sort. Nom, couleur, ordre et alarmes sont les siens. Une vue sans niveau est introuvable (`404`).
* **Retirer de chez soi** : `DELETE` d'un agenda partagé masque la vue du bénéficiaire (`hidden`) ;
  l'agenda du propriétaire n'est jamais touché.

## Qui lit quoi

La base n'ouvre une fiche ou un texte, à la session d'une personne, que si elle est propriétaire ou peut
l'écrire. Les niveaux inférieurs passent par la session de l'hôte, en son nom, qui masque ce qu'il faut :
la base ne peut pas masquer un texte chiffré.

| Niveau | Base, session de la personne | Hôte, en son nom |
| :--- | :--- | :--- |
| `freebusy` | rien | rien au 17b (occupé ou libre : 17c) ; absent du dossier |
| `read`, `respond` | l'agenda (numéro, époque), jamais une fiche | textes ; `PRIVATE` et `CONFIDENTIAL` : « Occupé », dates seules |
| `write`, `manage` | fiches et textes, en écriture | textes entiers |

`respond` a les droits de `read` jusqu'aux invitations (lot 18).

## Fonctions

* **Core réutilisées** : `fn::validation_fields_execute`, `path_segment`, `enum`, `record`, `array_*`. Aucune
  ne manque.
* **Nouvelles, agendas** : `fn::calendar_access_grant({ calendar, grantee, level, name })`, `_revoke`, `_list`
  (propriétaire ou `manage`) ; `fn::calendar_shared_list({})` et `fn::calendar_shared_set({ collection, hidden })`
  (agendas reçus, les ôter de chez soi ou les remontrer). Internes : `fn::calendar_level`, `_best_level`,
  `_level_allows`, `_grantees`, `_shared`, `_access_refusal`, `_grantee_check`. `fn::calendar_can` gagne les
  actions `read`, `write`, `share` et `shared`.
* **Modifiées** : `fn::calendar_resolve` rend aussi `level` ; chaque écriture exige `write` ;
  `timezone` et la suppression restent au propriétaire ; `fn::calendar_project` rend `level` et le propriétaire.
* **`lyxal_auth`** : contrat existant `fn::auth_organization_member_roles`, sans changement (rôles donnés à la
  personne ; un rôle inclus dans un autre se partage à part).
* **Rust** : `AccessGrantParams`, `AccessRevokeParams`, `AccessListParams`, `Access` ; un appel par fonction.
* **Erreurs** : `CALENDAR_ACCESS_DENIED` (agenda visible, niveau trop bas : `403`),
  `CALENDAR_GRANTEE_INVALID`, `CALENDAR_ACCESS_LIMIT`. Carnets : mêmes causes.
* **Événements** : `calendar.access.granted`, `.revoked`, sans nom ni adresse.
* **Cryptographie** : aucun besoin nouveau.

* **Carnets** : `fn::contacts_access_grant({ book, grantee, level, name })`, `_revoke`, `_list`,
  `fn::contacts_shared_list({})`, `fn::contacts_shared_set({ id, hidden })`, mêmes internes ; relation
  `contacts_access` ; `CONTACTS_ACCESS_DENIED`, `CONTACTS_GRANTEE_INVALID`, `CONTACTS_ACCESS_LIMIT` ;
  événements `contacts.access.granted`, `.revoked`.

## Possibilités SurrealDB évaluées

| Possibilité | Choix |
| :--- | :--- |
| Relations | **Utilisées** : mesurées au plan d'ensemble (0,9 contre 0,8 ms ; 20 000 partages), partages effacés avec leurs extrémités, trois sortes de bénéficiaires |
| Permissions par ligne | **Utilisées** : propriétaire jugé d'abord, sans parcours ; le parcours ne coûte qu'aux partages |
| Requête en direct | Prête pour le webmail : un partage retiré n'émet plus rien (essai du plan d'ensemble) |
| Champs calculés | Non : le niveau dépend de qui lit |
| `CHANGEFEED`, séquence, plein texte, vecteurs | Non : rien à y gagner ici |

## À vérifier en écrivant

Fait pour les agendas et les carnets (`tests/partage.test.surql`, `tests/it/sharing.rs`). Carnets : 2, 4 et 5 sans
objet, aucun contact n'est masqué ; la session d'un lecteur ouvre donc les fiches en direct.

1. Volume du propriétaire : `fn::calendar_object_refusal` additionne ses agendas. Appelée au nom d'un
   bénéficiaire, elle n'en verrait qu'une partie ; la garde doit le compter en entier.
2. Jeton de synchronisation : un niveau qui change de `read` à `write` change des textes rendus sans que
   le numéro avance. L'ETag d'un texte masqué doit donc différer de celui du texte entier.
3. `MOVE` et `COPY` entre deux agendas : `write` des deux côtés pour un déplacement ; un événement masqué ne
   se copie pas entier.
4. Recherche par texte ou propriété (`calendar-query`) : jugée sur le texte masqué, sinon elle révèle ce
   qu'il cache.
5. Export d'un agenda partagé : textes masqués.
6. Personne partie, rôle supprimé, agenda transféré : partages retirés ou gardés, essayé cas par cas.

## 17c : occupé ou libre

Validé par le CTO le 2026-12-29 (délégation). Rapport `free-busy-query` (RFC 4791 §7.10) écrit dans
`lyxal_dav` (`webdav/calendar/busy.rs`, `webdav/engine/busy.rs`), offert par les agendas. Aucune fonction,
table ni erreur nouvelle : les objets de la période viennent de `fn::calendar_object_list` et
`fn::calendar_object_get_many`, une page à la fois, et seules les périodes sont gardées.

* **Règles** : `TRANSPARENT` et `CANCELLED` n'occupent pas, `TENTATIVE` est à part, une exception de série
  parle pour elle-même, une période coupée aux bornes, celles qui se touchent réunies.
* **Un an au plus** ; un calcul incomplet est refusé, jamais rendu en partie.
* **Repoussé au 18b** : disponibilités d'un collègue par la boîte de départ et `VAVAILABILITY`, dont les
  adresses (boîtes d'arrivée et de départ) naissent là.
* **Possibilités SurrealDB** : index des fins déjà en place ; vue calculée des périodes écartée, les
  occurrences d'une série se calculent en Rust sur un texte chiffré.
