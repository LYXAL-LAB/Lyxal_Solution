# Plan — sous-lot 17b : partage des agendas et des carnets

Validé par le CTO le 2026-12-29 (délégation). Cadre : `docs/14-roadmap/PLAN_AGENDAS_CONTACTS.md` (§8, AG5,
AG9, AG10). Le 17a (tâches et notes) est réalisé. Supprimé à la fin du lot.

## Étapes

| Étape | Contenu |
| :- | :--- |
| 17b1 | Agendas, base : relation `calendar_access`, niveau d'une personne, vues des agendas partagés, fonctions, essais |
| 17b2 | Agendas, Rust : droits rendus par CalDAV, événements privés masqués, essais à deux personnes |
| 17b3 | Carnets : même modèle (`contacts_access` ; niveaux `read`, `write`, `manage`) ; complétion dans les carnets partagés |
| 17b4 | Partage depuis Calendrier d'Apple (`calendarserver-sharing`) ; documents ; mesures |

## Modèle

* **`calendar_access`**, `TYPE RELATION IN auth_identity | auth_role | auth_organization OUT calendar_collection
  ENFORCED` : `tenant`, `level`, `granted_by`, dates. Unique (`in`, `out`), index `out`. Le bénéficiaire est de
  l'organisation de l'agenda : contrôlé par une garde, d'où que vienne l'écriture.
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
* **Nouvelles, agendas** : `fn::calendar_access_grant({ calendar, grantee, level, expected })`, `_revoke`, `_list`
  (propriétaire ou `manage`) ; internes `fn::calendar_level`, garde des partages. `fn::calendar_can` gagne
  les actions `read` et `write` sur un agenda.
* **Modifiées** : `fn::calendar_resolve` rend aussi `level` ; chaque écriture exige `write` ;
  `timezone` et la suppression restent au propriétaire ; `fn::calendar_project` rend `level` et le propriétaire.
* **`lyxal_auth`, contrat à ajouter** : rôles d'une personne dans une organisation, rôles inclus compris. Les
  agendas ne lisent pas ses tables.
* **Rust** : `AccessGrantParams`, `AccessRevokeParams`, `AccessListParams`, `Access` ; un appel par fonction.
* **Erreurs** : `CALENDAR_ACCESS_DENIED` (agenda visible, niveau trop bas : `403`),
  `CALENDAR_GRANTEE_INVALID`. Carnets : mêmes causes.
* **Événements** : `calendar.access.granted`, `.revoked`, sans nom ni adresse.
* **Cryptographie** : aucun besoin nouveau.

## Possibilités SurrealDB évaluées

| Possibilité | Choix |
| :--- | :--- |
| Relations | **Utilisées** : mesurées au plan d'ensemble (0,9 contre 0,8 ms ; 20 000 partages), extrémités garanties, trois sortes de bénéficiaires |
| Permissions par ligne | **Utilisées** : propriétaire jugé d'abord, sans parcours ; le parcours ne coûte qu'aux partages |
| Requête en direct | Prête pour le webmail : un partage retiré n'émet plus rien (essai du plan d'ensemble) |
| Champs calculés | Non : le niveau dépend de qui lit |
| `CHANGEFEED`, séquence, plein texte, vecteurs | Non : rien à y gagner ici |

## À vérifier en écrivant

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
