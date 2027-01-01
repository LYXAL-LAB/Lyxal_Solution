# `lyxal_contacts` — carnets d'adresses, CardDAV et JMAP

**État : servi par `lyxal-groupware` (lot 19).** Carnets, fiches et groupes, CardDAV, complétion d'une
adresse, annuaire de l'organisation, fichiers `.vcf` importés (20b), lecture et écriture par JMAP (20g, éteintes par défaut). Aucun logiciel réel n'a encore été essayé. Suite :
[`ROADMAP.md`](ROADMAP.md) ; cadre :
[`PLAN_AGENDAS_CONTACTS.md`](../../docs/14-roadmap/PLAN_AGENDAS_CONTACTS.md).

## Objet

Module du Noyau Technique (SurrealQL et Rust). La lecture des fiches et le protocole sont dans
[`lyxal_dav`](../lyxal_dav/README.md), l'écoute HTTPS dans `apps/lyxal-groupware`. Il ne dépend ni de
`lyxal_calendar` ni de `lyxal_mail`.

## Modèle de données

| Table | Contenu |
| :--- | :--- |
| `contacts_book` | carnet : organisation, propriétaire, époque, numéro de modification, compteurs |
| `contacts_view` | ce qu'une personne en voit : adresse, nom, description, rang, date de son choix comme carnet par défaut, propriétés DAV inconnues |
| `contacts_card` | fiche : nom de ressource, UID, sorte (les six de JSContact), nom affiché, prénom, nom, organisation, adresses électroniques, membres d'un groupe, dates `CREATED` et `REV`, numéro, taille |
| `contacts_body` | fiche entière, chiffrée par `lyxal_secrets::SealedTexts` |
| `contacts_tombstone` | fiches supprimées, déplacées ou renommées, par nom (CardDAV) et par identifiant (JMAP) |
| `contacts_access` | partages : relation personne, rôle ou organisation → carnet, avec un niveau |
| `contacts_import` | suivi d'un fichier importé : état, comptes, rang et code des 100 premiers éléments signalés ; ni fichier, ni nom ; 30 jours |
| `contacts_turn` | tour de création par personne (carnets) ou par carnet (partages) : des créations simultanées s'y heurtent, donc un plafond compté n'est jamais dépassé |
| `contacts_settings` | limites ; ouverture de l'annuaire par une organisation |

* **En clair** : noms, organisation, adresses électroniques et dates de la fiche, pour compléter, chercher et trier. Téléphone, adresse
  postale, naissance, photo et note ne sont que dans le texte chiffré.
* **Numéros, garde, états attendus, suppression par étapes, époque** : comme les agendas
  ([`lyxal_calendar`](../lyxal_calendar/README.md#modèle-de-données)).
* **Groupes** : la fiche garde les `UID` de ses membres. Un groupe arrive souvent avant eux ; l'index
  unique (carnet, `UID`) les retrouve à la lecture.
* **Limites par défaut** : 1 Mio par fiche, 20 000 fiches par carnet, 50 carnets et 1 Gio par personne ;
  suppressions gardées 90 jours, carnets d'une personne partie 30 jours. Une organisation peut les
  abaisser, jamais dépasser l'installation.

## Droits

| Permission | Pour qui | Effet |
| :--- | :--- | :--- |
| `contacts.access` | membres | ses propres carnets et ceux qu'on partage avec elle ; utilisable par un mot de passe d'application |
| `contacts.manage` | administrateurs de l'organisation | limites, annuaire, liste des carnets (compteurs, jamais un contenu), transfert du carnet d'une personne partie |
| `contacts.installation.manage` | administrateurs de la plateforme | limites de l'installation |
| `contacts.worker` | compte de service | maintenance |

### Partage

Même modèle que les agendas ([`lyxal_calendar`](../lyxal_calendar/README.md#partage)), à trois niveaux :
`read` (lire), `write` (écrire), `manage` (écrire et partager). Rien n'est masqué dans un carnet : qui le
lit en lit tout. Un carnet partagé avec toute l'organisation sert d'annuaire commun.

## Fonctions publiques

| Fonction | Rôle |
| :--- | :--- |
| `fn::contacts_home_open` | carnets de la personne ; crée « Contacts » si elle n'en a aucun |
| `fn::contacts_book_create`, `_get`, `_update`, `_delete` | un carnet ; `sort_order`, `subscribed` (carnet partagé seulement), `if_empty` (`CONTACTS_BOOK_NOT_EMPTY`) |
| `fn::contacts_book_default_set` | carnet par défaut de la personne ; sans choix, le plus ancien |
| `fn::contacts_home_property_set` | propriété du dossier (« ma fiche »), gardée par un seul carnet |
| `fn::contacts_book_list`, `_transfer` | administration |
| `fn::contacts_access_grant`, `_revoke`, `_list` | partages d'un carnet (niveau `manage`) |
| `fn::contacts_shared_list`, `_set` | carnets reçus ; ôter de chez soi ou remontrer |
| `fn::contacts_card_put`, `_delete`, `_move` | écritures d'une fiche ; `_put` peut aussi la déplacer (`to_book`) et refuser un `UID` déjà pris dans un autre carnet du même propriétaire (`unique_uid`, `CONTACTS_UID_EXISTS`) |
| `fn::contacts_card_get_many`, `_list`, `fn::contacts_changes` | lectures par noms, par page, depuis un numéro |
| `fn::contacts_account_list`, `_account_details`, `_account_changes`, `fn::contacts_card_find` | par identifiant, pour JMAP : comptes d'une personne (un par propriétaire de carnets), dont les descriptions (16 Kio au plus chacune) ne sont dites que par leur empreinte et rendues à la demande pour 50 carnets, changements d'un compte page à page, lecture de 500 fiches. `CONTACTS_NAMES_UNAVAILABLE` si `lyxal_auth` ne rend pas les noms |
| `fn::contacts_card_scan` | fiches légères de plusieurs carnets, sans texte, pour filtrer et trier |
| `fn::contacts_complete` | destinataires proposés au fil de la frappe |
| `fn::contacts_known` | une adresse est-elle dans un carnet que la personne voit (invitations reçues par courrier) |
| `fn::contacts_settings_get`, `_set` | limites et annuaire |
| `fn::contacts_import_open`, `_plan`, `_progress` | import d'un fichier : ouverture, ce que devient chaque fiche, avancement (session système) |
| `fn::contacts_card_put_many` | écriture d'un lot de 100 fiches importées (session système, au nom d'une personne) |
| `fn::contacts_import_get` | suivi, pour la personne qui a remis le fichier |
| `fn::contacts_purge`, `fn::contacts_sync_reset` | maintenance |
| `fn::contacts_key_reseal_list`, `fn::contacts_key_reseal` | clés des textes après une rotation de la clé « fichiers » |

**Synchronisation par identifiant (JMAP).** Une fiche garde le numéro de son arrivée dans son carnet (`create_seq`) ;
une pierre tombale dit aussi quel identifiant est parti et ce numéro. Quand le nom est repris, le nom de la pierre
tombale est effacé, pas la ligne : CardDAV n'en voit rien, un client par identifiant apprend encore la
suppression. Les lignes sans nom suivent la même purge et la même borne. `fn::contacts_account_changes`
compare tous les carnets d'un compte : une fiche déplacée de l'un à l'autre est modifiée.

Événements, sans nom, UID ni adresse : `contacts.book.created`, `.updated`, `.deleted`,
`contacts.card.changed`, `contacts.import.finished` (comptes), `contacts.access.granted`, `.revoked`.

### Complétion

* **Débuts de mots** de 2 à 12 lettres, sans accent ni casse, dans le nom, l'organisation et les
  adresses : « elo mar » trouve « Élodie Martin ». Index plein texte de SurrealDB ; la clé du carnet est un
  mot de l'index, sans quoi la recherche lirait les fiches de toutes les organisations.
* **Groupe** : proposé avec ceux de ses membres qui ont une adresse, 500 au plus.
* **Carnets partagés** : compris, même jamais ouverts, sauf ceux que la personne a ôtés de chez elle.
* **Annuaire** : fermé tant que l'organisation ne l'ouvre pas (`fn::contacts_settings_set`, `directory`).
  Nom et adresse électronique des personnes actives de la même organisation, rien d'autre, par
  `fn::auth_organization_directory`. Une personne ne lit pas ses collègues par sa propre session : seul
  l'hôte, en son nom, rend l'annuaire.

### Recherche (`ContactsSearch`)

Filtres et tris de la RFC 9610 §3.3, sans protocole ; `jmap` les traduit. Une fiche est jugée d'abord sur
ce qui est en clair ; son texte n'est ouvert que si lui seul peut répondre.

| Condition | Texte ouvert |
| :--- | :--- |
| carnet, `UID`, dates, nom affiché, prénom, nom | jamais (sauf un nom de 255 caractères ou plus, coupé) |
| sorte | si elle est inconnue de la norme |
| membre d'un groupe | s'il n'est pas désigné par un `UID` |
| organisation | si la fiche en a une, et que ce n'est pas la première |
| adresse électronique | si la fiche en a une, pour chercher dans son étiquette |
| téléphone, adresse postale, note, surnom, compte en ligne, second nom, toute la fiche | toujours, sauf réponse déjà trouvée en clair |

* **Mots** : tous exigés, sans casse ni accents, même au milieu d'un mot ; `"…"` ou `'…'` cherche une expression.
* **Nom** : ni second prénom, ni titre, s'ils ne sont pas dans le nom affiché.
* **Bornes** : 50 000 fiches parcourues, 5 000 textes et 32 Mio ouverts. Au-delà, refus nommé (`SearchLimit`) : jamais une
  liste incomplète. Chaque page de la base s'arrête à
  2 Mio en clair, d'après le poids rangé dans chaque fiche (`clear_bytes`, calculé par le schéma à chaque écriture) ; ce qui en est gardé est réservé à sa taille réelle avant de l'être (`Room`, refus `NoRoom`, `requestTooLarge`
  en JMAP). Un critère de tri répété ne compte qu'une fois. 50 000 fiches ordinaires triées par nom et prénom réservent
  22 Mo. `ContactsSearch::counts` compte recherches, textes ouverts et refus par borne, sans rien de ce qui est
  cherché.
* **Droits** : jugés par la base à chaque page, sous la session de l'hôte, par organisation et par personne.

### JMAP (`jmap::ContactsJmap`)

Service inscrit au registre de [`lyxal_jmap`](../lyxal_jmap/README.md) (RFC 9610), servi si l'hôte a `[jmap] contacts = true`.

| Méthode | Ce qui est propre à ce serveur |
| :--- | :--- |
| `AddressBook/get`, `/changes` | `mayShare` toujours faux et `shareWith` toujours `null` : les partages ne se lisent ni ne s'écrivent encore par JMAP |
| `AddressBook/set` | création et suppression chez soi seulement ; `shareWith` autre que `null` : `invalidProperties` ; `isSubscribed: false` sur son propre carnet : `forbidden` ; carnet non vide : `addressBookHasContents`, sauf `onDestroyRemoveContents`. Carnet par défaut inconnu ou d'un autre : ignoré, comme la RFC l'exige ; non changé pour une autre raison : `serverUnavailable`, ou `serverPartialFail` si un carnet est déjà écrit |
| `ContactCard/get` | un seul carnet par fiche ; ce que JSContact ne sait pas dire n'est pas montré. `ids: null` jusqu'à 500 fiches |
| `ContactCard/set` | un objet par transaction ; un seul carnet, en changer déplace la fiche ; `UID` déjà pris dans le compte : `alreadyExists` ; seules les lignes touchées du texte changent, le reste est gardé |
| `ContactCard/copy` | entre deux comptes, `onSuccessDestroyOriginal` compris |
| `ContactCard/changes` | 500 identifiants par défaut, 5 000 au plus. Carnet supprimé, retiré ou d'une autre époque : `cannotCalculateChanges`, le logiciel relit tout |
| `ContactCard/query` | conditions et bornes de la recherche ci-dessus, 32 textes de 1 024 octets ; tri `name/surname2` refusé |
| `ContactCard/queryChanges` | compte inchangé, sinon `cannotCalculateChanges` |
| photo (`blobId`) | relue dans la fiche avec les droits du moment ; remplacée, elle n'existe plus |

* **Comptes** : un par propriétaire de carnets lus ; celui de la personne est toujours là, vide tant qu'aucune
  écriture ni aucun logiciel CardDAV n'a ouvert ses carnets (lire n'écrit rien). Seul ce compte reçoit de nouveaux carnets
  (`mayCreateAddressBook`) ; un compte partagé où rien ne s'écrit est `isReadOnly`.
* **Droits** : `contacts.access` contrôlé une fois par requête au nom de la personne ; lectures par la session de
  l'hôte en son nom, chaque carnet rejugé par la base. Compte d'un autre, carnet retiré et identifiant inventé ont la même réponse.
* **États** : ils viennent des numéros des carnets et de ce que la personne en voit. `ifInState` est comparé dans la
  transaction de la première écriture. Une écriture étrangère passée entre deux objets rend `oldState` `null` : le client relit.
* **Écritures simultanées** : une fiche changée depuis sa lecture est relue et le patch refait, trois fois au plus. Une issue
  inconnue n'est ni rejouée ni annoncée comme un succès (`serverPartialFail`).
* **Carnet partagé masqué ou jamais ouvert** : une fiche s'y écrit par l'identifiant du carnet, si le niveau le permet ; CardDAV
  le garde introuvable.
* **Photos** : par `blobId` d'une fiche ou d'un contenu téléversé. Le téléversement appartient au courrier : sans boîte, la
  photo s'écrit en `data:` dans la fiche, 1 Mio au plus tout compris.
* **Pas encore de notifications** : un client relit `/changes`.
* **Mémoire** : textes lus par pages de 4 Mio, convertis par groupes dont la place est prise d'avance ;
  `requestTooLarge` au-delà, jamais une réponse incomplète.
* **Mesures** : `contacts.search.*`, `contacts.unreadable` (fiches qui ne se lisent pas en JSContact, rendues inconnues).

### Import d'un fichier `.vcf`

`POST /api/v1/contacts/<carnet>/import` ([hôte](../../apps/lyxal-groupware/README.md#import-de-fichiers-ics-et-vcf-sous-lot-20b)),
aux règles des agendas ([`lyxal_calendar`](../lyxal_calendar/README.md#import-dun-fichier-ics)) : 20 Mio et
10 000 fiches au plus, chaque fiche lue seule, rien de plus quand le fichier est remis, `duplicates=skip` ou
`replace`, lots de 100. De plus :

* **Contact semblable** : même nom affiché et une adresse commune, sous un autre `UID`. Importé et signalé
  (`similar=import`), ou laissé de côté et signalé (`skip`) ; jamais fusionné.
* **Réparations** : celles d'une fiche reçue. Une adresse électronique de plus de 320 caractères reste dans
  la fiche, sans servir à la complétion.

## Crate Rust

| Élément | Rôle |
| :--- | :--- |
| `ContactsStore` | appels typés des fonctions `fn::contacts_*` |
| `ContactsDav` | magasin du moteur de `lyxal_dav` pour une personne |
| `search::ContactsSearch` | recherche d'une personne dans les carnets qu'elle lit, appelée par `ContactCard/query` |
| `ContactsImports` | range un fichier `.vcf` dans un carnet |
| `ContactsMaintenance` | suppressions, carnets des personnes parties, textes rescellés après une rotation |
| `ContactsModule` | module pour `lyxal_runtime` |

* **Adresses** : `/dav/<organisation>/contacts/<identité>/<carnet>/<fiche>`.
* **Fiche reçue** : 1 Mio au plus, une seule par adresse, rendue à l'octet près. Deux réparations plutôt
  qu'une perte : la version 2.1 est convertie en 3.0 ; un `UID` absent ou vide est ajouté. La réponse n'a
  alors pas d'ETag et le logiciel relit. `urn:uuid:X` et `X` sont le même `UID`.
* **Versions** : une fiche est rendue en 3.0, ou en 4.0 si la demande le veut (`Accept`,
  `address-data`). Rangée dans la version demandée, elle est rendue telle quelle.
* **Refus** (`403` et sa condition ; `409` pour `no-uid-conflict`, avec l'adresse de la fiche qui porte
  l'`UID`) : `valid-address-data`, `supported-address-data`, `max-resource-size`.
* **« Ma fiche »** (`me-card` de Contacts d'Apple) : rangée avec le carnet de la fiche désignée, qui doit
  exister ; rendue par le dossier des carnets.
* **Recherche** (`addressbook-query`) : lit et déchiffre toutes les fiches du carnet, hors de la boucle
  asynchrone ; la complétion est la voie rapide.
* **Export** : `GET` à l'adresse d'un carnet rend un fichier `.vcf`.
* **Déplacement et copie** : fiches seulement.

Mesures de bout en bout, chiffrement compris (`tests/it/measures.rs` : 2 000 fiches d'1 Kio, base en
mémoire, médianes) :

| Demande | Durée |
| :--- | -: |
| enregistrer une fiche ; la lire | 71 ms ; 20 ms |
| lire une fiche d'un carnet partagé avec toute l'organisation (200 fiches) | 46 ms |
| complétion, 2 lettres ; 2 mots | 20 ms ; 13 ms |
| première synchronisation ; recherche CardDAV ; export | 0,6 s ; 1,8 s ; 1,9 s |

## Restauration

Comme les agendas ([`lyxal_calendar`](../lyxal_calendar/README.md#restauration)), avec
`fn::contacts_sync_reset({})`. Essai : `a_restored_base_never_lets_an_old_copy_win`.

## Licence

`AGPL-3.0-only` (décision P2), comme les autres crates du courrier, des agendas et des contacts.
Provenance : [`SOURCES.md`](SOURCES.md).
