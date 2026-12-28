# Plan du lot 16 — agendas CalDAV (`lyxal_calendar`)

Plan d'ensemble et mesures : [`PLAN_AGENDAS_CONTACTS.md`](../../docs/14-roadmap/PLAN_AGENDAS_CONTACTS.md)
(AG1 à AG20). Ce plan ne redit que ce qui le précise ou s'en écarte (§8).

**Résultat** : une personne ajoute son compte sur ses appareils et y retrouve ses agendas. Pas de
partage ni de disponibilités (lot 17), pas d'invitations (lot 18).

| Sous-lot | Contenu | État |
| :-: | :--- | :-: |
| **16a** | modèle de données et règles en SurrealQL ; deux fonctions du Core | fait |
| **AG14** | rotation de la clé « fichiers » : tous ses utilisateurs consultés avant destruction (registre `secrets_key_user` de `lyxal_secrets`) ; en 16b, `lyxal_calendar` se déclare dans son seed, rescelle `calendar_body.sealed_key` puis libère l'ancienne clé (`FileKeys::retired`, `reseal`, `release`), une heure au moins après le retrait | fait |
| **16b** | crate Rust : `CalendarStore`, chiffrement, projections, `DavStore` ; service inscrit dans `lyxal-groupware` | fait |
| **16c** | CalDAV : `MKCALENDAR`, `calendar-query`, `calendar-multiget`, `free-busy` refusé, filtres, expansion | fait |
| **16d** | propriétés Apple et par personne, cas des logiciels (§4 du plan d'ensemble) rejoués | fait |
| **16e** | maintenance planifiée, export, restauration essayée, `caldav-server-tester`, mesures ; CalDAVTester renvoyé au lot 21 (Python 2) | fait |

---

## 1. Fonctions Core

**Réutilisées** : `fn::validation_fields_execute` (toutes les fonctions du module, appelées par requête
HTTP), `_record`, `_enum`, `_integer`, `_boolean`, `_datetime`, `_max_length`, `_array_length`,
`_language_code`, `_timezone`, `_display_name` ; `fn::sanitize_*` pour le nom affiché.

**Nouvelles** (AG19, validées avec les décisions du plan d'ensemble, délégation) :

* `fn::validation_color($value)` : `#RRGGBB` ou `#RRGGBBAA`, rendu en majuscules.
* `fn::validation_path_segment($value, $max_bytes)` : un segment d'adresse décodé, 1 à `$max_bytes`
  octets, sans `/`, sans caractère de contrôle, ni `.` ni `..` ; rendu tel quel.

## 2. Tables

| Table | Contenu |
| :--- | :--- |
| `calendar_settings` | limites de l'installation et des organisations |
| `calendar_collection` | organisation, propriétaire, composants acceptés, fuseau, `epoch`, `seq`, `floor`, compteurs, état |
| `calendar_view` | ce qu'une personne voit d'un agenda : **segment d'adresse**, nom, description, couleur, ordre, transparence, propriétés DAV inconnues. Unique (personne, organisation, segment) et (personne, agenda) |
| `calendar_object` | agenda, nom, `uid`, composant, `seq`, taille, bornes, récurrence |
| `calendar_body` | même clé que l'objet : texte chiffré, clé scellée |
| `calendar_tombstone` | agenda, nom, `seq` |

* **Le segment d'adresse est dans la vue**, pas dans l'agenda (écart E1) : un agenda partagé apparaîtra
  dans l'accueil de chacun sous une adresse libre chez lui (17b). À la suppression, les vues partent
  tout de suite : l'agenda est invisible et son adresse réutilisable ; le reste est effacé par étapes.
* **Bornes toujours présentes** : objet sans fin, `ends_at` au 31 décembre 9999 ; tâche sans date, de
  l'an 1 à 9999 (règle R13). Un seul `SELECT` par fenêtre, deux index.
* **Droits** : lecture par fiche, règle allégée du courrier (propriétaire de l'agenda, session active,
  permission) ; écriture par `fn::calendar_can`. `calendar.manage` ne lit jamais un contenu.
* **Personne supprimée** : `owner` retiré par la base, ou membre parti : date notée par la maintenance ; agenda gardé 30 jours,
  transférable (AG13), puis effacé.

## 3. Écriture

La garde de `calendar_object` tient tout dans la transaction de l'écriture, d'où qu'elle vienne :
numéro suivant exigé, compteurs, limites, pierre tombale posée ou retirée. La fonction publique rend
l'erreur lisible avant elle.

`expected` : chaque écriture reçoit les états sur lesquels le moteur a jugé (`{ calendar, name, absent,
seq, epoch, modified_at }`) et les relit d'abord ; un seul écart rend `CALENDAR_CHANGED` sans rien
écrire. Deux écritures simultanées d'un agenda se heurtent sur sa ligne et l'une est rejouée
(`ConflictReplay`), donc rejugée.

## 4. Fonctions (`($params: object)`, `fn::result_ok` / `fn::error_result`)

| Fonction | Rôle |
| :--- | :--- |
| `calendar_settings_get`, `_set` | limites |
| `calendar_home_open` | agendas de la personne ; crée « Agenda » si elle n'en a aucun |
| `calendar_collection_create`, `_get`, `_update`, `_delete` | agenda et vue, ensemble : une `PROPPATCH` est tout ou rien |
| `calendar_collection_list`, `_transfer` | `calendar.manage` : identifiants et compteurs, sans nom |
| `calendar_object_put`, `_delete`, `_move` | écritures |
| `calendar_object_get_many`, `_list` | lectures par noms ; par page, avec une période facultative |
| `calendar_changes` | changements depuis un numéro, borne haute gardée |
| `calendar_purge` | compte de service : une étape bornée de maintenance |
| `calendar_sync_reset` | après une restauration : nouvel `epoch` partout |

Internes : `calendar_can`, `calendar_settings_effective`, `calendar_resolve`, `calendar_expected_refusal`,
`calendar_write_refusal`, `calendar_counters_apply`.

Types Rust au 16b : un `XxxParams` et un `XxxResult` par fonction, appel par `store.call_fn`.

## 5. Erreurs (`error/<thème>/`, fr et en)

`CALENDAR_INVALID_PARAMETERS`, `_PERMISSION_DENIED`, `_WRITE_FORBIDDEN`, `_NOT_FOUND`,
`_OBJECT_NOT_FOUND`, `_KEY_EXISTS`, `_NAME_EXISTS`, `_UID_CONFLICT`, `_CHANGED`,
`_COMPONENT_NOT_SUPPORTED`, `_OBJECT_TOO_LARGE`, `_OBJECT_LIMIT`, `_COLLECTION_LIMIT`,
`_QUOTA_EXCEEDED`, `_SYNC_TOKEN_EXPIRED`, `_OWNER_PRESENT`. Les autres du plan d'ensemble arrivent avec leur usage.

## 6. Événements

`calendar.collection.created`, `.updated`, `.deleted` ; `calendar.object.changed`. Identifiants,
organisation, sorte et numéro ; ni nom, ni `UID`, ni segment d'adresse.

## 7. Possibilités SurrealDB évaluées

Tableau et mesures du plan d'ensemble (§7), inchangés. **Utilisés ici** : transactions, index composés
et uniques, `DEFINE EVENT` (gardes, compteurs, pierres tombales, publication), permissions par table et
par champ, `REFERENCE … ON DELETE CASCADE` et `UNSET`, champ `VALUE`. **Non retenus ici** : relations
(aucun lien à attributs avant le partage, 17b), plein texte (titres chiffrés), `CHANGEFEED`,
`SEQUENCE`, `LIVE`, vues calculées, vecteurs.

## 8. Écarts au plan d'ensemble — validés par le CTO le 2026-12-28 (délégation)

| N° | Écart | Raison |
| :- | :--- | :--- |
| **E1** | segment d'adresse dans `calendar_view` | §2 |
| **E2** | ni `schedule_tag`, ni transparence, statut et confidentialité sur l'objet, ni `calendar_access` au 16a | aucun lecteur avant les lots 17 et 18 ; en pré-production, un champ s'ajoute quand il sert |
| **E3** | alarmes par défaut rangées avec les propriétés DAV de la vue, sans champ propre | le serveur ne les lit pas |
| **E4** | volume compté par module : 1 Gio d'agendas, 1 Gio de contacts | les deux modules ne se connaissent pas |
| **E5** | `CALENDAR_CHANGED` remplace `_ETAG_MISMATCH` | l'état recontrôlé n'est pas toujours un `ETag` |
| **E6** | un agenda est créé à la première ouverture | un appareil sans agenda ne propose pas d'écrire |
| **E7** | propriétaire non recopié sur l'objet : le droit de lecture passe par l'agenda | un transfert écrit une ligne au lieu de 20 000 ; 11 ms pour 10 changements parmi 10 000 objets |
| **E8** | transfert refusé tant que le propriétaire est membre (`CALENDAR_OWNER_PRESENT`) | un administrateur ne doit pas pouvoir lire l'agenda d'un collègue en le prenant |
| **E9** | permission `calendar.installation.manage` pour les limites de l'installation | modèle du courrier |

**Relevé au 16a, pour le 16b** : une page de 1 000 objets relit les droits de tout l'agenda (0,42 s à
10 000 objets) ; le `CalendarStore` contrôle le droit une fois puis lit par la session de l'hôte, comme
le courrier. La base juge la forme d'un fuseau, pas son existence : le crate la vérifie.

## 9. Essais

SurrealQL : chaque fonction, cas nominaux, refus, identités (propriétaire, autre membre, autre
organisation, administrateur, compte de service), écritures directes, cascade. Rust (16b et suite) :
synchronisation tirée au sort comparée à une copie complète, écritures simultanées, logiciels du §4.

## 10. Checklist §13

* [x] Responsabilité, dépendances : `lyxal_calendar` → `lyxal_dav`, noyau ; aucun cycle.
* [x] Core vérifié ; deux fonctions ajoutées (AG19). Aucun besoin cryptographique nouveau.
* [x] Codes préfixés, événements sans donnée personnelle, une migration à l'état cible (aucune : schémas).
* [x] Validation du CTO : 2026-12-28 (délégation).
