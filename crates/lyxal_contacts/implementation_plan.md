# Plan — lot 19 : contacts (CardDAV)

Validé par le CTO le 2026-12-28 (délégation). Cadre : `docs/14-roadmap/PLAN_AGENDAS_CONTACTS.md`
(§3, §6.2, §9, §11). Supprimé à la fin du lot.

## Sous-lots

| Lot | Contenu |
| :- | :--- |
| 19a | Module, tables, droits, fonctions, erreurs, événements, tests SurrealQL ; crate Rust : store, chiffrement, maintenance |
| 19b | CardDAV : carnets et fiches par le moteur de `lyxal_dav`, `addressbook-query`, `addressbook-multiget`, `sync-collection`, vCard 3 ou 4 à la lecture, `me-card` ; hébergement par `lyxal-groupware`, découverte |
| 19c | Complétion et recherche, annuaire de l'organisation en lecture seule, import et export, mesures, documents |

## Fonctions

* **Core réutilisées** : `fn::validation_fields_execute` et les primitives (`path_segment`,
  `required_string`, `max_length`, `enum`, `integer`, `bytes`, `record`, `array_*`,
  `starts_with`, `datetime`), `fn::sanitize_remove_control_chars`. Aucune ne manque.
* **Nouvelles** : `fn::contacts_home_open`, `_book_create`, `_get`, `_update`, `_delete`, `_list`,
  `_transfer`, `fn::contacts_card_put`, `_get_many`, `_list`, `_delete`, `_move`,
  `fn::contacts_changes`, `fn::contacts_settings_get`, `_set`, `fn::contacts_purge`,
  `fn::contacts_sync_reset`, `fn::contacts_key_reseal_list`, `_key_reseal` ; 19c :
  `fn::contacts_complete`. Internes : `fn::contacts_can` et les gardes.
* **Rust** : `ContactsStore`, un appel par fonction, `XxxParams` et `XxxResult` dans `models/`.
* **Erreurs** : `CONTACTS_*`, mêmes causes que `CALENDAR_*` sans la sorte de composant.
* **Événements** : `contacts.book.created`, `.updated`, `.deleted`, `contacts.card.changed`, sans
  donnée personnelle.
* **Cryptographie** : flux v1 et clés « fichiers » comme les agendas ; aucun besoin nouveau.

## Possibilités SurrealDB évaluées

| Possibilité | Choix |
| :--- | :--- |
| Relations | Partage : lot 17b (`contacts_access`). Groupes : **écart au plan d'ensemble**, pas de `contacts_member`. Un groupe arrive souvent avant ses membres, et peut en citer qui n'arrivent jamais : une relation ne se pose pas sans l'autre bout. La fiche garde les `UID` ; l'index unique (carnet, `UID`) les résout à la lecture |
| Plein texte (`FULLTEXT`) | Complétion (19c), débuts de mots sans accents |
| Requête en direct | Non retenue : CardDAV relit par jeton |
| `CHANGEFEED` | Non retenu : numéro par carnet, comme les agendas (jeton lisible par une seule personne, purge réglable) |
| Séquence | Non retenue : le numéro doit avancer dans la transaction du carnet |
| Vues et champs calculés | Compteurs tenus par la garde : la limite se juge dans la même écriture |
| Index | Uniques (carnet, nom), (carnet, `UID`) ; (carnet, numéro) |
| Événements, permissions, transactions | Gardes, publication, droit par ligne |
| `REFERENCE ON DELETE` | Suppression d'une organisation, d'une identité et du texte d'une fiche |
