# `lyxal_dav` — formats des agendas et des contacts, puis socle WebDAV

**État : formats livrés (lot 14) — iCalendar, fuseaux, récurrences, vCard, XML borné — grammaire et
moteur de WebDAV (lot 15) — cartes en JSContact (sous-lot 20e) — événements en JSCalendar
(sous-lot 20f).** L'hôte `lyxal-groupware` les sert
([README](../../apps/lyxal-groupware/README.md), §4 duodecies). À venir :
[`ROADMAP.md`](ROADMAP.md).

Crate **Rust pur, sans base de données, sans réseau, sans horloge et sans logique métier**. Il ne
range rien et ne décide d'aucun droit : les données et les règles sont dans
[`lyxal_calendar`](../lyxal_calendar/README.md) et
[`lyxal_contacts`](../lyxal_contacts/README.md). Un crate à part permet à `lyxal_contacts` de s'en
servir sans dépendre des agendas, et de tout essayer sans base.

## Ce qu'il fait

| Module | Contenu |
| :--- | :--- |
| `text` | `Source` : texte reçu, à l'octet près, et position de chaque ligne. `Edit` : remplacer, insérer ou retirer une ligne, changer un paramètre ; les autres lignes gardent leurs octets. `Param` (RFC 6868), `ContentLine` (ligne contrôlée, aucun saut de ligne injecté) |
| `ical` | `parse_calendar` (dépôt : UTF-8 exigé) et `parse_calendar_import` (octets invalides remplacés et signalés) ; `Calendar::apply` (éditions, puis relecture) ; `check_resource` (RFC 4791 §4.1) ; `split_by_uid` (un objet par `UID`, avec ses fuseaux, écrit à la demande) ; `CalendarFile` (fichier à importer, découpé sans être interprété : un élément illisible n'empêche pas de lire les autres) ; `CalendarProjection` ; `CalendarMerge` (l'inverse : des objets en un fichier, chaque fuseau écrit une fois, deux fuseaux différents du même nom gardés distincts) ; `write_calendar` pour les seuls textes créés par le serveur |
| `tz` | `ZoneResolver` : fuseau que nomme un `TZID` — base IANA embarquée, noms dérivés, noms de Windows, `VTIMEZONE` du fichier (`CustomZone`), numéro d'Exchange, décalage écrit dans le nom (`UTC-04:00`), enfin fuseau de l'agenda, signalé. `time_zone_component` : `VTIMEZONE` d'un texte créé par le serveur |
| `recur` | `expand` : occurrences d'une fenêtre, exceptions appliquées. `overlaps` : recouvrement selon la RFC 4791 §9.9. `expand_alarms`. `series_bounds` : première et dernière date possibles, rangées avec l'objet |
| `itip` | Invitations (RFC 5546, RFC 6638), sans base ni réseau. `Scheduling::changes` compare deux versions d'un événement et rend les messages à envoyer, les dates touchées pour chaque invité (`Changes::rescheduled`) et le texte à ranger ; `Scheduling::receive` applique un message reçu, sans effet s'il est rejoué ou dépassé ; `Scheduling::proposal` compose une contre-proposition ou son refus (`COUNTER`, `DECLINECOUNTER`) ; `Scheduling::keep_answers` reprend dans un texte reçu les réponses rangées. L'appelant vérifie l'expéditeur |
| `vcard` | `parse_vcards` (2.1, 3.0, 4.0 ; une carte ou plusieurs) et `parse_vcards_import` (jeu de caractères de chaque ligne) ; `CardFile` (fichier à importer, une carte à la fois) ; `Vcard::render` : la carte en 3.0 ou en 4.0 ; `Vcard::apply` ; `ContactProjection` : nom affiché, organisation, adresses, membres d'un groupe ; `write_vcard` pour les seules cartes créées par le serveur |
| `jscontact` | JSContact 1.0 ↔ vCard (RFC 9553, 9554, 9555). `CardView::read` : l'objet complet d'une carte, 2.1, 3.0 ou 4.0 ; `public_object` : sans `vCardProps`, `vCardParams` ni `vCardName` ; `edits` : les seules lignes à changer pour que le texte dise l'objet modifié ; `public_edits` : de même, depuis l'objet qu'un client a tiré de `public_object` ; `apply_patch` : `PatchObject`, tout ou rien ; `write_card` : carte 4.0 neuve ; `CardPhotos` : images sorties de l'objet et remises, par `blobId` |
| `jscalendar` | JSCalendar 2.0 ↔ iCalendar (`draft-ietf-calext-jscalendarbis-25`, `draft-ietf-calext-jscalendar-icalendar-33`). `EventView::read` : un `Event` par `UID`, série et exceptions comprises (`recurrenceOverrides`), ou une exception reçue sans sa série ; `public_object` : sans `iCalendar`, à aucun niveau ; `fixed_dates` : pourquoi l'objet ne dit pas toutes les dates de la série ; `edits` : les seules lignes à changer, exceptions comprises ; `write_event` : agenda neuf d'un seul événement. Date par date : `occurrences` (celles d'une fenêtre, désignées par `RecurrenceKey`), `occurrences_at` (l'événement entier d'une date), `with_occurrences` (la série dont des dates changent, à remettre à `edits`), `exceptions`, `add_instance` et `remove_instance` (dates sans leur série), `restrict` (ce qu'autrui voit d'un événement privé), `set_instants` (`utcStart`, `utcEnd`), `is_valid` (valeur d'une propriété), `has_icalendar` |
| `json` | Commun aux conversions JSON : `JsonLimits`, `ConvertError` (nom de propriété pour `invalidProperties`, jamais dans un `Debug`), `Blobs` (photos et clés rangées ailleurs ; `NoBlobs` les garde en `data:`) |
| `xml` | `XmlReader` : éléments, attributs et texte d'un document, noms comparés par espace ; `read_value` garde un élément entier (`XmlValue`), `skip_element` le passe. `XmlWriter::document` et `XmlWriter::fragment`. `XmlLimits` : 1 Mio, 32 niveaux, 20 000 éléments, 64 attributs par élément et 50 000 en tout, 64 espaces de noms, 256 Kio de texte par élément |
| `webdav` | `DavHeaders` (`Depth`, `Destination`, `If`, `If-Match`, `If-None-Match`, `If-Schedule-Tag-Match`, `Overwrite`, `Prefer`, `Schedule-Reply`) ; `ResourcePath` ; `parse_propfind`, `parse_proppatch`, `parse_mkcol`, `parse_mkcalendar`, `parse_report` ; `Multistatus`, réponse `207` écrite par morceaux ; `DavCondition`, corps d'un refus, conditions de CalDAV comprises. `DavLimits` : 256 propriétés, 5 000 adresses, 4 niveaux d'expansion |
| `webdav` : moteur | `DavMethod::read` lit une requête (`DavCall`), `DavEngine::answer` l'exécute sur un `DavStore` et rend un `DavReply` ; `DavListing` écrit une réponse `207`, ou l'export d'un agenda (`GET` à son adresse), au fur et à mesure ; `DavMemory` réserve chaque page avant sa lecture. `PROPFIND`, `PROPPATCH`, `MKCOL`, `MKCALENDAR`, `GET`, `HEAD`, `PUT`, `POST` (disponibilités, sur la boîte de départ), `DELETE`, `COPY`, `MOVE`, `REPORT` (synchronisation, `expand-property`, principals, lectures groupées, `calendar-query`, `free-busy-query`) |
| `webdav` : agendas | `CalendarQuery` et `CalendarFilter` (RFC 4791 §7.8 et §9.7), `CalendarData` (partie du texte, `expand`, `limit-recurrence-set`) ; `valid_availability` : heures de travail (RFC 7953). Le moteur juge et rend les textes ; le magasin ne fait qu'écarter d'après `CalendarScope` (sorte, période) |
| `Budget` | Travail et occurrences permis à **une requête**, partagés par tous ses objets |
| `Limits` | Bornes appliquées pendant la lecture : `default()` pour un objet (1 Mio), `import()` pour un fichier d'import (32 Mio) |
| `Diagnostic` | Anomalies acceptées : sorte et ligne, jamais le contenu |

Exemple : un invité accepte, une seule ligne change.

```rust
let calendar = parse_calendar(body, &Limits::default())?.value;
let line = attendee.line().ok_or(...)?;
let edits = vec![Edit::set_param(line, Param::new("PARTSTAT", "ACCEPTED"))];
let updated = calendar.apply(edits, &Limits::default())?.value;
store(updated.source().as_str());
```

Exemple : les occurrences d'un mois.

```rust
let zones = ZoneResolver::for_calendar(&calendar, &Zone::iana("Europe/Paris").ok_or(...)?);
let mut budget = Budget::default(); // un par requête
let found = expand(&calendar, &Window { start: Some(from), end: to }, &zones, &mut budget);
if !found.complete { /* le dire à l'appelant : des occurrences manquent */ }
```

Exemple : la carte dans la version que demande le téléphone.

```rust
let card = &parse_vcards(stored, &Limits::default())?.value[0];
let body = card.render(VcardVersion::V3); // le texte rangé s'il est déjà en 3.0
```

Exemple : une carte renommée en JSON ; les lignes que le nom ne touche pas gardent leurs octets.

```rust
let view = CardView::read(card, &ReadOptions::default())?.value;
let mut wanted = view.object().clone();
apply_patch(&mut wanted, &patch)?; // {"name/full": "Zoé Martin"}
let text = view.card().apply(view.edits(&wanted)?, &Limits::default())?.value;
```

## Règles à connaître

* **Refusé** : borne dépassée, pas de `VCALENDAR`, blocs mal fermés, aucun composant, octets qui ne
  sont pas de l'UTF-8 (dépôt). **Accepté et signalé** : tout le reste (ligne sans `:`, `LF` seul,
  date illisible, `UID` absent, `METHOD`…). Une valeur illisible est gardée telle quelle
  (`Value::Raw`). C'est l'appelant qui refuse un objet sans `UID`, par `check_resource`.
* Un repli placé au milieu d'un caractère (vieux logiciels, RFC 5545 §3.1) est déplacé juste après
  ce caractère et signalé (`FoldInsideCharacter`), au dépôt comme à l'import. C'est le seul cas où
  un texte accepté au dépôt n'est pas gardé à l'octet près : l'appelant ne doit alors pas rendre un
  `ETag` au logiciel qui dépose (RFC 4791 §5.3.4).
* **Une vieille série se calcule depuis la fenêtre**, sans parcourir les années passées ; seule une
  règle avec `COUNT` est comptée depuis son début.
* **Rien de coupé en silence** : budget épuisé, plus de 3 000 occurrences ou de quatre règles,
  `Expansion::complete` est faux, `overlaps` répond `Unknown`, la série est dite sans fin.
* **Heures** : une heure sautée au printemps est lue avec le décalage d'avant (02:30 devient 03:30) ;
  une heure double, à l'automne, est la première. `DURATION:P1D` garde l'heure d'horloge, `DTEND`
  fixe un temps écoulé.
* Une journée entière ou une heure sans fuseau dépend du fuseau de l'agenda pour `expand` et
  `overlaps`, jamais pour `series_bounds`, qui couvre toute la Terre. Un index bâti sur les bornes
  reste donc juste quand la personne change de fuseau.
* **Non pris en charge**, et signalé : les calendriers non grégoriens (`RSCALE=CHINESE`…), dont
  seule la première date est rendue ; les règles et les fuseaux propres hors des années 1900 à 2200.
* Une fenêtre se compare à la fraction de seconde près : un événement sans durée à 10:00:00 n'est pas
  dans une fenêtre qui commence à 10:00:00,5.
* `TRIGGER:P`, qu'écrit Outlook, est lu comme une durée nulle et signalé : l'alarme n'est pas perdue.
* Une adresse web d'une carte est lue sans ses échappements (`http\://` de Google) ; le texte reçu ne
  change pas.
* **Une carte convertie n'est jamais rangée** : le texte reçu reste la référence. Ce qui n'a pas
  d'équivalent dans l'autre version est copié tel quel ; seuls un guillemet et un saut de ligne dans
  un *paramètre* se perdent vers la 3.0, qui ne sait pas les écrire. Une carte 2.1 ne se modifie
  pas : elle se convertit d'abord.
* **Tout texte produit depuis du JSON est relu** : s'il ne redit pas l'objet voulu, l'écriture est refusée
  (`Unwritable`, avec le nom de la propriété), jamais rendue avec une perte. L'objet est comparé à la carte
  lue, défauts compris : une valeur illisible ailleurs ne bloque pas un changement de nom.
* Le patch d'un client s'applique à `object()`, l'objet complet, jamais à `public_object()` : ce que le client
  n'a pas vu serait effacé.
* **`CardView::public_edits`** garde ce que le client n'a pas pu voir : lignes sans équivalent, et paramètres des
  éléments laissés sous leur clé. Si ces paramètres ne peuvent plus s'écrire avec ce qu'il a changé, ceux des seuls
  éléments inchangés sont gardés, puis aucun.
* **Images** (`CardPhotos`) : le `blobId` est l'empreinte BLAKE3 des octets et l'identifiant de la fiche ; image
  remplacée, il ne désigne plus rien. Type reconnu aux premiers octets (JPEG, PNG, GIF, WebP, HEIC, AVIF), jamais cru
  sur parole ; 768 Kio au plus. Un contenu d'un autre type reste en `data:`.
* `CardView::edits` porte sur `CardView::card()`, et non sur la carte donnée : une carte 2.1 y est déjà en 4.0.
* Une ligne que JSContact ne sait pas dire est dans `vCardProps`, signalée (`UnconvertedProperty`). Un
  paramètre ou un groupe contraire à la norme n'est pas dit.
* **Limite : trois pertes sans refus**, quand une modification réécrit la ligne qui les porte : un `PROP-ID`
  invalide, un paramètre de `FN` que JSContact ne sait pas dire, un paramètre hors norme. Tant que la ligne
  n'est pas touchée, la carte d'origine les garde à l'octet près ; seule la ligne réécrite les perd.
* **Un `EventObject` dit les mêmes occurrences que `recur`, ou `fixed_dates()` dit pourquoi non** : plusieurs
  `RRULE`, `EXRULE`, règle ou date illisible, date qui ne désigne pas une seule occurrence (`ExtraRules`) ;
  `RANGE=THISANDFUTURE` ; série dont le fuseau n'a pas de nom IANA, alors dite en `Etc/UTC` (`UnknownZone`). Un
  événement sans répétition n'est jamais figé.
* Une ligne ou un composant sans équivalent JSCalendar est dans `iCalendar`, en forme jCal. Un `JSPROP` ne
  donne jamais l'identité, les dates, l'état ni l'invitation d'un événement : ces propriétés ont leurs lignes.
* **Ce que `EventView::edits` écrit** : les lignes des propriétés changées, dans la série et dans chaque exception
  qui les dit ; un fuseau est ajouté ou retiré avec les dates qui le nomment. `iCalendar` absent de l'objet voulu
  est repris de l'objet lu : un client qui ne l'a pas reçu n'efface rien. `SEQUENCE`, `DTSTAMP` et les droits d'un
  invité sont l'affaire de l'appelant.
* **Dates figées** : tout s'écrit sauf les dates, la règle et les exceptions (`recurrenceRule`, `start`…, refus nommé).
  Un événement sans répétition dont le fuseau est inconnu se déplace, en fuseau IANA ou en `Etc/UTC`.
* Un jour entier voulu sans `duration` est écrit `DURATION:P0D` : JSCalendar dit alors une durée nulle, iCalendar
  dirait un jour. `until` dans une heure sautée au printemps est refusé, sauf quand la dernière date reste sûrement la même.
* **Limite** : déplacer le début d'une série en changeant aussi les clés de `recurrenceOverrides` écrit les
  exceptions à neuf, depuis le JSON. Leurs lignes inconnues y sont, sous leur forme jCal ; pas leur mise en forme.
* Un paramètre qui contient un caractère de contrôle n'est pas réécrit : il se perd si sa ligne change.
* Une occurrence gardée à une heure sautée au printemps et une autre retirée au même instant (2 h 30 et 3 h 30) :
  l'iCalendar ne les distingue pas, un logiciel d'agenda peut les retirer toutes les deux.
* `privacy` d'une série est la plus restrictive du maître et de ses exceptions, comme pour le partage.
* Une exception dont le `RECURRENCE-ID` est illisible n'a pas d'occurrence pour `recur` ; elle est quand même
  rendue, comme un objet à elle seule ou, si la série se répète, dans son `iCalendar`.
* Retirer une propriété simple (`kind`, `prodId`…) ou un anniversaire de mariage retire aussi les lignes qui la
  répètent : l'une d'elles prendrait sa place.
* `JsonLimits` borne un objet déjà lu. L'appelant lit le JSON reçu avec la borne d'imbrication de `serde_json`
  (128), sans l'enlever.
* Une photo est gardée en base64, ni décodée, ni contrôlée : son type est celui qu'elle annonce.
* `MemberRef::Uid` est sans `urn:uuid:`, alors que `ContactProjection::uid` est tel qu'écrit :
  l'appelant compare les deux sans ce préfixe.
* **Le XML ne va rien chercher** : `DOCTYPE` et toute entité hors des cinq de la norme sont refusés,
  comme tout autre encodage que l'UTF-8. Aucune tolérance : un document mal formé est refusé en
  entier, avec une raison et une ligne.
* `XmlReader` rend les espaces tels quels, entre les balises aussi : `webdav` les écarte, et refuse un
  autre texte à cet endroit.
* **Un en-tête de condition illisible est refusé**, jamais ignoré : l'ignorer ferait écrire sans la
  condition demandée. `\"abc\"`, qu'écrit Evolution, est lu.
* Une requête WebDAV suit la norme : élément inconnu ignoré, ordre libre ; élément obligatoire absent,
  répété ou contradictoire refusé.
* `PROPFIND` sans `Depth` vaut `infinity` (RFC 4918 §9.1). `sync-level` absent est lu dans `Depth`
  (RFC 6578, annexe A) ; la valeur `infinity` est lue comme `infinite`.
* **Une ressource invisible répond comme une absente**, octet pour octet, avec toute méthode, dans `If`,
  `Destination` et une lecture groupée.
* **Une écriture ne remplace que ce que le client a lu** : le moteur juge les conditions, le magasin
  recontrôle l'état jugé dans sa transaction.
* `PUT` ne rend un `ETag` que si le texte rangé est le texte reçu.
* Une adresse dont la forme écrite (`%XX`) dépasse 4 Kio est refusée dès la lecture.
* Une `Multistatus` qui échoue ne se termine pas : l'appelant coupe la connexion.
* `XmlWriter` retire d'un texte les caractères interdits en XML 1.0 : un seul rendrait la réponse
  illisible. Il écrit `CR` en `&#13;`, pour garder les fins de ligne d'un agenda.
* `STATUS:CANCELLED` et `ACKNOWLEDGED` sont laissés à l'appelant. L'horloge n'est jamais lue.
* Aucun `Debug` ni aucune erreur n'écrit un titre, un nom, une adresse ou un `UID`.
* Les lectures de plus de 64 Kio s'exécutent hors de la boucle asynchrone.
* **Mémoire** : l'arbre d'un import courant occupe environ 6 fois son texte. Un import hostile de
  8 Mio (deux millions de propriétés vides) atteint 380 Mio avant les bornes : l'appelant limite le
  nombre d'imports simultanés.

## Pour les lots 15 à 19

| Sujet | Ce que l'appelant doit savoir |
| :--- | :--- |
| Mémoire d'une requête | `DavLimits::memory_for(taille du corps)`, 20 Mio au plus, à réserver **avant la lecture**, en plus du corps |
| Magasin | `DavStore` et ses types disent tout ce qu'il doit tenir. Pages bornées par `max_bytes`, une ressource au moins ; `expected` recontrôlé dans la transaction ; jeton de synchronisation qui garde la borne haute de sa première page. `tests/support/memory_store.rs` en est un complet, à prendre pour modèle et pour les essais |
| Lecture du XML | `read_value` reçoit le `XmlStart` que `next` vient de rendre. L'appelant n'apprend qu'une propriété lui est inconnue qu'après son nom. `XmlValue` se range en texte par `XmlWriter::fragment`, `xml:lang` hérité compris |
| Requête lourde | un seul `Budget` par requête, partagé par tous les objets, fuseaux compris. Épuisé : `number-of-matches-within-limits`, jamais une réponse courte sans le dire |
| Index de la base | `SeriesBounds` n'est jamais trop étroite. « Sans fin » se range comme une date lointaine, pour rester dans l'index. `uid` est exact, sans normalisation. Toute projection se recalcule depuis le texte |
| Occurrences | non rangées une à une : le calcul par fenêtre est assez rapide (relevés). `Occurrence::recurrence_id` est la date d'origine |
| Partage | `CLASS` d'une série : la plus restrictive du maître et des exceptions, valeur inconnue = `PRIVATE`. Une série est transparente si toutes ses occurrences écrites le sont |
| Événement modifié | `Calendar::apply` et `Vcard::apply` rendent l'objet relu ; une ligne en plusieurs éditions contradictoires est refusée (`EditOverlap`) |
| Import | `CalendarFile::scan` puis `object(i)`, `CardFile::scan` puis `card(i)` : chaque élément lu seul, avec les bornes d'un objet ; `METHOD` retiré ; un élément par composant sans `UID` |

Les classes d'erreur n'ont pas de code Lyxal : chaque appelant les traduit.

| Classe | Code | Réponse HTTP |
| :--- | :--- | :--- |
| `TooLarge` (taille) | `CALENDAR_OBJECT_TOO_LARGE` | `403`, `max-resource-size` |
| `TooLarge` (autre), `Malformed`, `NotCalendar` | `CALENDAR_INVALID_PARAMETERS` | `403`, `valid-calendar-data` |
| `ResourceError` | `CALENDAR_INVALID_PARAMETERS`, `CALENDAR_COMPONENT_NOT_SUPPORTED` | `403`, `valid-calendar-object-resource`, `supported-calendar-component` |
| `NotVcard` | `CONTACTS_INVALID_PARAMETERS` | `403`, `valid-address-data` |
| `DavRequestError` : `Xml`, `Grammar`, `Header`, `TooLarge` (hors adresses) | `GROUPWARE_DAV_BAD_REQUEST` | `400` |
| `DavRequestError::OtherServer` | aucun | `502` |
| `Report::Unknown` | aucun | `403`, `supported-report` |
| budget épuisé, plus de 5 000 adresses | `GROUPWARE_DAV_TOO_LARGE` | `403`, `number-of-matches-within-limits` |

## Choix du moteur WebDAV

Le contrat d'un magasin est écrit dans `src/webdav/engine/store.rs`. Choix qui ne se lisent pas dans
le code :

| Choix | Raison |
| :--- | :--- |
| Le moteur juge les conditions sur un état lu ; le magasin recontrôle cet état **dans la transaction** d'écriture ; trois essais, puis `412` | les contrôler seulement avant laisserait deux téléphones s'écraser l'un l'autre |
| Le magasin rend un niveau de droits déjà décidé ; une ressource invisible se comporte comme une ressource absente, y compris dans `If` | une condition dirait sinon si l'agenda d'un autre existe |
| Un `ETag` sans guillemets est refusé en `400` (sabre/dav : `412`) | jamais d'écriture sur une version non lue |
| Une adresse avec `?`, `#`, `..`, `//` ou `%2F` n'est jamais résolue | `404` dans une lecture groupée, `400` dans `Destination` et `If` |
| `PROPFIND` sans `Depth` vaut `infinity` (RFC 4918 §9.1), donc `403` hors d'un agenda ou d'un carnet, où il vaut `1` | à revoir si un logiciel réel l'omet |
| Ressource absente : `404` avant ses conditions ; `PUT` sur une collection : `405` ; `HEAD` d'une collection : `200` ; rapport non offert : `403` et `supported-report` | RFC 9110 §13.2.1 ; refuser `HEAD` casse des logiciels |
| `ACL` toujours refusé en `403` ; toute propriété de `DAV:` sauf `displayname` est protégée | le partage passe par les fonctions publiques |
| 256 propriétés et 32 Kio de noms par requête | un nom inconnu est réécrit pour chaque membre : 1 Mio de noms sur 10 000 objets ferait 10 Gio |
| Page de 256 Kio lue du magasin, morceaux de 64 Kio, réservés avant lecture ; réponse que la connexion ne demande plus : abandonnée après 60 s | aucune liste entière en mémoire |
| Un critère de recherche inconnu refuse la requête (`403`, `supported-filter`) au lieu d'être ignoré | l'ignorer rendrait des objets en trop, ou aucun |
| Un seul `Budget` par réponse. Épuisé pendant une recherche, l'objet est gardé ; pendant une expansion, il porte `507` | rien ne manque en silence |
| Expansion : dates en UTC, sans `VTIMEZONE`, 366 jours et 3 000 occurrences par objet au plus | RFC 4791 §9.6.5 |
| `sync-collection` ne regarde pas `Depth` si `sync-level` est écrit (RFC 6578 §3.2 : `0` exigé) | Thunderbird envoie `Depth: 1` avec `sync-level` |
| `MKCALENDAR` d'un autre type (`subscribed` d'Apple) : `403`, `valid-resourcetype` | un abonnement deviendrait un agenda vide |
| `no-uid-conflict` : `409`, les autres conditions `403` | RFC 4791 §1.3 permet les deux ; `409` dit que le logiciel peut corriger |
| `calendar-query` ne regarde pas `Depth` | des logiciels envoient `0`, qui ne chercherait nulle part (sabre/dav fait de même) |
| `POST` sur la boîte de départ : une question à la fois, 32 Mio de textes lus et 4 Mio de réponse au plus, au-delà `5.1` pour ceux qui restent | jamais « libre » sans avoir tout lu ; `X-CALENDARSERVER-MASK-UID` d'Apple non pris |
| `free-busy-query` : un an au plus, réponse entière ou refus (`number-of-matches-within-limits`) | une réponse partielle ferait croire libre un temps occupé |
| `calendar-data` n'est pas listé par `propname` | ce n'est pas une propriété (RFC 4791 §9.6) |
| Aucun profil Apple (`.mobileconfig`) | non signé, l'appareil l'affiche comme non vérifié ; signature CMS absente de `lyxal_crypto` |

## Essais

| Essai | Commande |
| :--- | :--- |
| Normes, cas connus, cas de sabre/vobject, bornes, propriétés tirées au sort | `cargo test -p lyxal_dav` |
| Corpus CalDAVTester (hors dépôt) | `scripts/sources/fetch_sources.sh caldavtester`, puis `cargo test -p lyxal_dav --test ical_corpus --test vcard_corpus -- --ignored --nocapture` |
| Corpus XML (hors dépôt) | `LYXAL_DAV_CORPUS=<répertoire> cargo test -p lyxal_dav --test xml_corpus -- --ignored --nocapture` |
| Requêtes WebDAV de CalDAVTester (hors dépôt) | `LYXAL_DAV_CORPUS=$PWD/.sources/caldavtester/Resource cargo test -p lyxal_dav --test webdav_corpus -- --ignored --nocapture` |
| Oracle `python-dateutil` (hors dépôt) | voir l'en-tête de `tests/oracle/recur_dateutil.py` |
| Mesures | `cargo test -p lyxal_dav --release --test ical_measures --test recur_measures --test vcard_measures --test jscontact_measures --test jscalendar_measures --test xml_measures --test webdav_measures -- --ignored --nocapture` |
| Fuzzing : `ical_parse`, `ical_roundtrip`, `ical_edit`, `ical_merge`, `itip`, `recur_expand`, `tz_custom`, `vcard_parse`, `vcard_convert`, `jscontact_read`, `jscontact_write`, `jscalendar_read`, `jscalendar_write`, `jscalendar_occurrence`, `xml_read`, `webdav_request`, `webdav_engine`, `import_file` | `cargo +nightly-2026-10-20 fuzz run <cible>` depuis ce dossier ; avec `-- -dict=fuzz/ical.dict` pour les cibles d'agenda ; graines dans `tests/fixtures/` |

### Relevés de décembre 2026

**Normes et propriétés**

* Tous les exemples de règles de la RFC 5545 §3.8.5.3, date par date ; seul écart, la règle toutes
  les trois heures, dont la fin est fausse dans la norme (erratum 3883).
* 1 100 000 séries tirées au sort : une fenêtre rend toujours ce que donne la série entière, tout est
  dans les bornes, deux moitiés font le tout.
* Chaque fuseau de la base IANA écrit en `VTIMEZONE`, relu et comparé de 1995 à 2050.
* 512 cartes tirées au sort par essai : un aller et retour entre versions ne perd rien.

* Cartes en JSContact, 30 décembre 2026 : exemples de la RFC 9555, corpus du dépôt, du fuzzing et de
  CalDAVTester, 100 000 cartes et objets tirés au sort par essai : sans modification, le texte ne change pas ;
  une carte neuve dit le même objet, sauf si une ligne n'a pas d'équivalent JSON (`UnconvertedProperty`) ;
  changer le seul nom réussit toujours et ne touche que ses lignes.
* Agendas en JSCalendar, 30 décembre 2026 : exemples du brouillon -33, corpus du dépôt, du fuzzing et de
  CalDAVTester, 1,5 million d'agendas tirés au sort par essai : hors dates figées, l'objet réécrit en
  iCalendar neuf a les mêmes occurrences, débuts et fins, que le texte lu. Changer le seul titre réussit toujours et
  ne touche que ses lignes ; donner à un événement les propriétés d'un autre, série comprise, réussit ou est refusé
  avec le nom d'une propriété, et les dates du texte produit sont celles de l'objet voulu.

**Comparaison avec d'autres logiciels**

* `sabre/vobject` (`tests/vobject.rs`, en CI) : 93 règles, 18 séries avec exceptions, présence dans une
  fenêtre, alarmes, fuseaux, cartes. Quatre défauts d'ici corrigés. Les écarts gardés sont écrits
  dans l'essai, avec leur raison : heure sautée au printemps rendue à 03:00, et non retirée ;
  `BYYEARDAY=-366` les années bissextiles seulement ; `BYWEEKNO=-20`, faux d'une semaine chez sabre ;
  `BYYEARDAY` et `BYWEEKNO` d'une règle quotidienne appliqués et signalés ; règle illisible réduite à
  son début et signalée, et non refusée.
* `python-dateutil` 4.0.0 : 108 222 règles tirées au sort ; 2 163 écarts (2 %), de quatre sortes, tous
  du côté de `dateutil` : `BYWEEKNO` sans jour (il rend la semaine entière, la norme le jour du
  début), jours avec et sans rang mêlés (`MO,1TU` : il ne rend rien), `BYSETPOS` d'une première
  semaine entamée, dernière semaine d'une année finissant en janvier ou première commençant en
  décembre. Un calcul jour par jour écrit d'après la norme seule (`tests/oracle/recur_direct.py`,
  89 493 règles d'un jour ou plus) est d'accord partout. Environ 12 000 autres règles n'ont pas été
  comparées : trop lentes pour `dateutil`, ou refusées par lui.
* expat, sur 1 221 fichiers XML de CalDAVTester et 3 078 de la suite du W3C (`xmlts20130923`) : les
  seuls documents qu'il lit et que ce lecteur refuse ont un `DOCTYPE` (988) ou un autre encodage que
  l'UTF-8 (39). Les 18 qu'il refuse et qui sont lus ici emploient des caractères de nom permis depuis
  la 5ᵉ édition de la norme.

**Fichiers**

* CalDAVTester, agendas : 1 975 fichiers, 1 970 lus et rendus à l'octet près ; 5 refusés, tous à raison
  (2 ne sont pas de l'UTF-8, 2 agendas vides, 1 sans `VCALENDAR`). 1 936 ressources développées sur
  cent ans avec le budget d'une seule requête ; 162 séries sans fin s'arrêtent à 3 000 occurrences et
  le disent.
* CalDAVTester, cartes : 162 fichiers, 171 cartes lues et converties dans les deux versions, avec la
  même projection ; 1 fichier refusé à raison (`END` d'un autre nom).
* 51 fichiers des suites d'essais ouvertes portant la signature d'un logiciel (agenda et contacts
  d'Apple pour la plupart, puis Evolution, Mozilla, Google Agenda, eM Client) : tous lus.
* **Non vérifié** : aucun export récent d'iCloud, de Google, d'Outlook, d'un téléphone Android ou de
  Thunderbird n'a été lu. Pour Outlook et Android, aucun fichier entier n'a été trouvé, même public :
  seuls des fichiers écrits ici à leur image le sont. À faire avec les moyens P11 (`ROADMAP.md`).

* CalDAVTester, requêtes WebDAV : 522 requêtes de onze sortes, 507 lues, 15 refusées. Onze ont une
  grammaire fausse, que CalDAVTester fait lui aussi refuser (`400`, `4xx` ou, une fois, `500`) ; une
  a 5 001 adresses ; deux lectures groupées n'ont aucune adresse et une synchronisation demande
  `sync-level` 0 : la norme les interdit, CalDAVTester attend une autre raison de refus.

**Fuzzing en CI** (`scripts/ci/groupware_fuzz.sh lyxal_dav`) : toutes les cibles, 30 s chacune sur une
demande qui touche le crate, 600 s chaque semaine ; une entrée de plus de 5 s est un échec.

**Fuzzing** (un processus à la fois, 2 Gio de mémoire au plus, contrôles de débordement et
d'adresses actifs, textes de 8 Kio au plus) : quinze minutes par cible, aucun défaut au dernier
passage, aucune entrée de plus d'une seconde. L'heure complète par cible reste à faire au lot 21.

| Cible | Essais | Cible | Essais |
| :--- | -: | :--- | -: |
| `ical_parse` | 1,7 million | `tz_custom` | 1,3 million |
| `ical_roundtrip` | 3,7 millions | `vcard_parse` | 1,6 million |
| `ical_edit` | 3 millions | `vcard_convert` | 0,7 million |
| `recur_expand` | 0,6 million | `xml_read` | 8,9 millions |
| `webdav_request` | 11,7 millions | `webdav_engine` | 2,8 millions |
| `ical_merge` (six minutes) | 1,2 million | `jscontact_read`, `jscontact_write` (machine chargée) | 45 000 et 132 000 |
| `jscalendar_occurrence` (dix minutes, machine chargée) | 0,25 million | | |
| `jscalendar_read` (dix minutes) | 0,6 million | `jscalendar_write` (dix minutes, machine chargée) | 0,15 million |

Dix minutes de plus le 31 décembre 2026 sur les quatre cibles JSON, machine chargée, dictionnaire compris : 0,40 et 0,23
million d'essais pour `jscalendar_read` et `_write`, 58 000 et 47 000 pour `jscontact_read` et `_write`, aucun défaut.
`jscontact_read` met dix minutes à relire son ancien corpus : elle est partie des seules graines du dépôt.

Le hasard ne forme pas les nombres au bout de ce que lit le crate : un premier passage de 2,1 millions
d'essais n'avait pas vu l'arrêt provoqué par `BYSETPOS=-9223372036854775808`, trouvé à la relecture.
Un fichier de nombres extrêmes est maintenant parmi les graines, avec un dictionnaire. Ils ont aussitôt
montré une requête hostile de 0,4 s, corrigée. Ils avaient un seul grand nombre par durée, et aucun
nom à `/` ou `~` : une durée de 2³² − 1 heures et une minute, et un nom échappé, sont passés à travers. Fichier,
dictionnaire et modèles aléatoires les ont maintenant, et une cible relit ce qu'elle a écrit sous un tel nom. Le modèle a aussitôt montré qu'une propriété
de premier niveau à `/` ne s'écrivait pas dans une fiche, et le corpus relu, que des images vues en 4.0 seulement
n'avaient pas d'identifiant : corrigés.

**Mesures** (version optimisée, 4 cœurs partagés avec d'autres travaux ; 95ᵉ centile, le plus haut
de trois passages)

| Mesure | Relevé | Objectif |
| :--- | -: | -: |
| Événement de 1,3 Kio, lu et projeté | 21 µs | 100 µs |
| Fichier de 865 Kio lu | 7,3 ms | 20 ms |
| Import de 10 000 événements (17 Mio), lu et découpé | 0,23 s | 2 s |
| Une ligne éditée dans 10 Kio, relecture comprise | 71 µs | 50 µs, **non tenu** |
| Un mois d'une série hebdomadaire | 10 µs | 50 µs |
| Un mois d'une série quotidienne de 30 ans | 24 µs (0,36 ms avec `COUNT`) | 100 µs |
| 650 objets sur un mois | 3,3 ms | 50 ms |
| Règle hostile, arrêtée par le budget | 78 ms | 100 ms |
| Un an, `VTIMEZONE` propre | 57 µs | 100 µs |
| Carte de 1 Kio lue ; lue et convertie | 26 µs ; 53 µs | 50 µs pour la lecture |
| Carte avec photo de 500 Kio lue ; lue et convertie | 2,8 ms ; 4 ms | 5 ms |
| Import de 10 000 cartes (9,2 Mio) | 0,29 s | — |
| Carte de 1 Kio lue en JSContact (médiane 0,11 ms) | 0,15 ms | 0,1 ms, **non tenu** |
| Même carte renommée ; créée depuis son objet | 0,37 ms ; 0,48 ms | — |
| Pire carte trouvée (1 Mio au plus) lue ; renommée ou créée | 87 ms ; 0,37 s | 0,25 s, **non tenu** pour l'écriture |
| Événement courant lu en JSCalendar (médiane 14 µs) | 36 µs | 100 µs |
| Série de 500 exceptions (281 Kio) lue en JSCalendar | 12 ms | 20 ms |
| Titre changé d'un événement courant (médiane 55 à 106 µs) ; créé depuis son objet | 0,16 ms ; 0,44 ms | 100 µs, **non tenu** au 95ᵉ centile |
| Titre changé d'une série de 500 exceptions qui le partagent, 501 lignes (médiane 17 à 26 ms) | 27 ms | 20 ms, **non tenu** au 95ᵉ centile |
| Un mois lu date par date dans une série de 500 exceptions | 0,4 ms | — |
| Une date de cette série lue ; renommée | 0,6 ms ; 12 ms | — |
| Pire écriture JSCalendar trouvée (série de 281 Kio créée depuis son objet) | 50 ms | — |
| `REPORT` de 5 000 adresses (376 Kio) lu | 2 ms | 20 ms |
| Réponse de 5 000 ressources écrite | 3 ms | — |
| Pires documents XML : lus ; gardés en arbre | 13 ms ; 23 ms | — |
| `PROPFIND` de 35 propriétés lu | 17 µs | — |
| `207` de 5 000 ressources écrit, deux propriétés chacune | 8 ms | — |
| Collection de 10 000 objets : `PROPFIND` ; `sync-collection` (3,8 et 1,9 Mio) | 0,12 s ; 0,86 s, magasin d'essai compris | — |
| Même collection, lecture groupée de 5 000 objets de 1 Kio (6,2 Mio) | 55 ms | — |
| Même collection, recherche d'un mois : 10 000 textes lus, 1 000 séries trouvées ; développées (8,2 Mio) | 0,13 s ; 0,16 s | — |
| Mémoire réservée par chacune de ces réponses ; plus long morceau | 1,6 Mio ; 65 Kio | jamais la réponse entière |
| Pire requête `PROPPATCH` trouvée | 22 ms, 13 Mio | 20 Mio |
| Mémoire d'un arbre d'agenda ou de `REPORT` | 6 à 9 fois le texte | 10 fois |
| Mémoire d'un arbre XML hostile | 43 fois, 13 Mio au plus | 10 fois, **non tenu** |

## Licence

Le crate déclare `license = "AGPL-3.0-only"` dans son propre `Cargo.toml` (décision P2), et
non la licence `MIT OR Apache-2.0` du workspace : son code est porté de crates de Stalwart
(`dav-proto`, `dav/common`, `dav/principal`, `calcard` dans sa version du dépôt Stalwart),
publiés sous `AGPL-3.0-only OR LicenseRef-SEL` — option AGPL retenue ; le code de RustiCal
(`AGPL-3.0-or-later`) s'y combine ; les cas d'essai repris de sabre/dav et de
sabre/vobject (BSD-3-Clause) ont leurs textes dans `LICENSES/`. Les parties de Stalwart sous `LicenseRef-SEL` seule (propriétaire) ne sont
jamais utilisées (décision F5). La table des noms de fuseaux de Windows contient des données du
CLDR d'Unicode (licence `Unicode-3.0`, texte dans `LICENSES/`). Chaque élément porté est inscrit dans [`SOURCES.md`](SOURCES.md).

## Lots à venir

| Lot | Apport à ce crate |
| :- | :--- |
| 21 — Durcissement | Fuzzing d'une heure par cible |


## Dépendances

`lyxal_crypto`, pour la seule empreinte BLAKE3 des clés d'éléments. Externes, toutes déjà dans l'arbre : `memchr`, `hashify`, `jiff` (avec sa
base IANA embarquée), `encoding_rs`, `quick-xml`,
`serde_json`, `thiserror` (et `proptest` pour les
essais).

Consommateurs : `lyxal_calendar`, `lyxal_contacts` et `apps/lyxal-groupware` (hôte dédié, décision P3).
`lyxal-server` ne le lie pas.

## Documents

* [`SOURCES.md`](SOURCES.md) — provenance : sources figées, tri du code propriétaire, éléments portés.
* [`ROADMAP.md`](ROADMAP.md) — lots à venir, essais réels à faire.
* Étude des sources : [`crates/lyxal_calendar/RECHERCHE_SOURCES.md`](../lyxal_calendar/RECHERCHE_SOURCES.md).
