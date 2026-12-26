# `lyxal_dav` — formats des agendas et des contacts, puis socle WebDAV

**État : sous-lots 14a (texte et iCalendar), 14b (fuseaux et récurrences), 14c (vCard) et 14d (XML
borné) réalisés.** À venir : conformité (14e), socle WebDAV (lot 15) — voir [`ROADMAP.md`](ROADMAP.md).

Crate **Rust pur, sans base de données, sans réseau, sans horloge et sans logique métier**. Il ne
range rien et ne décide d'aucun droit : les données et les règles sont dans
[`lyxal_calendar`](../lyxal_calendar/README.md) et
[`lyxal_contacts`](../lyxal_contacts/README.md). Un crate à part permet à `lyxal_contacts` de s'en
servir sans dépendre des agendas, et de tout essayer sans base.

## Ce qu'il fait

| Module | Contenu |
| :--- | :--- |
| `text` | `Source` : texte reçu, à l'octet près, et position de chaque ligne. `Edit` : remplacer, insérer ou retirer une ligne, changer un paramètre ; les autres lignes gardent leurs octets. `Param` (RFC 6868), `ContentLine` (ligne contrôlée, aucun saut de ligne injecté) |
| `ical` | `parse_calendar` (dépôt : UTF-8 exigé) et `parse_calendar_import` (octets invalides remplacés et signalés) ; `Calendar::apply` (éditions, puis relecture) ; `check_resource` (RFC 4791 §4.1) ; `split_by_uid` (un objet par `UID`, avec ses fuseaux, écrit à la demande) ; `CalendarProjection` ; `write_calendar` pour les seuls textes créés par le serveur |
| `tz` | `ZoneResolver` : fuseau que nomme un `TZID` — base IANA embarquée, noms dérivés, noms de Windows, puis `VTIMEZONE` du fichier (`CustomZone`), enfin fuseau de l'agenda, signalé. `time_zone_component` : `VTIMEZONE` d'un texte créé par le serveur |
| `recur` | `expand` : occurrences d'une fenêtre, exceptions appliquées. `overlaps` : recouvrement selon la RFC 4791 §9.9. `expand_alarms`. `series_bounds` : première et dernière date possibles, rangées avec l'objet |
| `vcard` | `parse_vcards` (2.1, 3.0, 4.0 ; une carte ou plusieurs) et `parse_vcards_import` (jeu de caractères de chaque ligne) ; `Vcard::render` : la carte en 3.0 ou en 4.0 ; `Vcard::apply` ; `ContactProjection` : nom affiché, organisation, adresses, membres d'un groupe ; `write_vcard` pour les seules cartes créées par le serveur |
| `xml` | `XmlReader` : éléments, attributs et texte d'un document, noms comparés par espace ; `read_value` garde un élément entier (`XmlValue`), `skip_element` le passe. `XmlWriter::document` et `XmlWriter::fragment`. `XmlLimits` : 1 Mio, 32 niveaux, 50 000 éléments, 64 attributs, 64 espaces de noms, 256 Kio de texte par élément. Aucune grammaire de WebDAV |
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
* **Une carte convertie n'est jamais rangée** : le texte reçu reste la référence. Ce qui n'a pas
  d'équivalent dans l'autre version est copié tel quel ; seuls un guillemet et un saut de ligne dans
  un *paramètre* se perdent vers la 3.0, qui ne sait pas les écrire. Une carte 2.1 ne se modifie
  pas : elle se convertit d'abord.
* Une photo est gardée en base64, ni décodée, ni contrôlée : son type est celui qu'elle annonce.
* `MemberRef::Uid` est sans `urn:uuid:`, alors que `ContactProjection::uid` est tel qu'écrit :
  l'appelant compare les deux sans ce préfixe.
* **Le XML ne va rien chercher** : `DOCTYPE` et toute entité hors des cinq de la norme sont refusés,
  comme tout autre encodage que l'UTF-8. Aucune tolérance : un document mal formé est refusé en
  entier, avec une raison et une ligne.
* `XmlReader` rend les espaces tels quels, entre les balises aussi : la grammaire (lot 15) les écarte.
* `XmlWriter` retire d'un texte les caractères interdits en XML 1.0 : un seul rendrait la réponse
  illisible. Il écrit `CR` en `&#13;`, pour garder les fins de ligne d'un agenda.
* `STATUS:CANCELLED` et `ACKNOWLEDGED` sont laissés à l'appelant. L'horloge n'est jamais lue.
* Aucun `Debug` ni aucune erreur n'écrit un titre, un nom, une adresse ou un `UID`.
* Les lectures de plus de 64 Kio s'exécutent hors de la boucle asynchrone.
* **Mémoire** : l'arbre d'un import courant occupe environ 6 fois son texte. Un import hostile de
  8 Mio (deux millions de propriétés vides) atteint 380 Mio avant les bornes : l'appelant limite le
  nombre d'imports simultanés.

## Essais

| Essai | Commande |
| :--- | :--- |
| Normes, cas connus, bornes, propriétés tirées au sort | `cargo test -p lyxal_dav` |
| Corpus CalDAVTester (hors dépôt) | `scripts/sources/fetch_sources.sh caldavtester`, puis `cargo test -p lyxal_dav --test ical_corpus --test vcard_corpus -- --ignored --nocapture` |
| Corpus XML (hors dépôt) | `LYXAL_DAV_CORPUS=<répertoire> cargo test -p lyxal_dav --test xml_corpus -- --ignored --nocapture` |
| Oracle `python-dateutil` (hors dépôt) | voir l'en-tête de `tests/oracle/recur_dateutil.py` |
| Mesures | `cargo test -p lyxal_dav --release --test ical_measures --test recur_measures --test vcard_measures --test xml_measures -- --ignored --nocapture` |
| Fuzzing : `ical_parse`, `ical_roundtrip`, `ical_edit`, `recur_expand`, `tz_custom`, `vcard_parse`, `vcard_convert`, `xml_read` | `cargo +nightly-2026-10-20 fuzz run <cible>` depuis ce dossier |

Relevés du 25 décembre 2026 (sous-lot 14a) :

* **Corpus** : 1 975 fichiers, 1 970 lus et rendus à l'octet près ; 5 refusés, tous à raison (2 ne
  sont pas de l'UTF-8, 2 agendas vides, 1 sans `VCALENDAR`). Les dates illisibles signalées sont
  les variables `$now` du banc d'Apple.
* **Fuzzing** : de deux à `recur_expand` et `tz_custom`, deux à trois minutes chacune, aucun défaut du crate.
* **Mesures** (machine partagée, 95ᵉ centile) : objet de 1,3 Kio lu et projeté en 13 µs ; fichier de
  865 Kio lu en 6,4 ms ; import de 10 000 événements (17 Mio) lu et découpé en 0,23 s ; une ligne
  éditée dans 10 Kio en 76 µs, relecture comprise (objectif de 50 µs non tenu).

Relevés du 25 décembre 2026 (sous-lot 14b) :

* **Normes** : tous les exemples de règles de la RFC 5545 §3.8.5.3, date par date ; seul écart, la
  règle toutes les trois heures, dont la fin est fausse dans la norme (erratum 3883).
* **Propriétés** : 1 100 000 séries tirées au sort ; une fenêtre rend toujours ce que donne la série
  entière, tout est dans les bornes, deux moitiés font le tout.
* **Fuseaux** : chaque fuseau de la base IANA écrit en `VTIMEZONE`, relu et comparé de 1995 à 2050.
* **Oracles** : 108 222 règles tirées au sort et comparées à `python-dateutil` 4.0.0 ; 2 163 écarts (2 %), de
  quatre sortes, tous du côté de `dateutil` : `BYWEEKNO` sans jour (il rend la semaine entière, la
  norme le jour du début), jours avec et sans rang mêlés (`MO,1TU` : il ne rend rien), `BYSETPOS`
  d'une première semaine entamée, dernière semaine d'une année finissant en janvier ou première
  commençant en décembre. Un calcul jour par jour écrit d'après la norme seule
  (`tests/oracle/recur_direct.py`, 89 493 règles d'un jour ou plus) est d'accord partout. Environ
  12 000 autres règles n'ont pas été comparées : trop lentes pour `dateutil`, ou refusées par lui.
* **Corpus** : 1 936 ressources développées sur cent ans avec le budget d'une seule requête. 162 séries
  sans fin s'arrêtent à 3 000 occurrences et le disent.
* **Fuzzing** : `recur_expand` et `tz_custom`, deux à trois minutes chacune, aucun défaut.
* **Mesures** (machine partagée, 95ᵉ centile) : un mois d'une série hebdomadaire en 6 à 9 µs, d'une
  quotidienne de 30 ans en 14 à 23 µs (0,3 à 0,4 ms avec `COUNT`) ; 650 objets sur un mois en 3 ms ; un an
  avec un `VTIMEZONE` propre en 45 à 56 µs ; règle hostile arrêtée par le budget en 36 ms.

Relevés du 26 décembre 2026 (sous-lot 14c) :

* **Corpus** : 162 fichiers, 171 cartes lues et converties dans les deux versions, avec la même
  projection ; 1 fichier refusé à raison (`END` d'un autre nom).
* **Propriétés** : 512 cartes tirées au sort par essai ; un aller et retour ne perd rien, une carte
  quelconque se convertit en une carte lisible.
* **Fuzzing** : `vcard_parse` et `vcard_convert`, cent secondes chacune, aucun défaut.
* **Mesures** (machine partagée, 95ᵉ centile) : carte de 1 Kio lue et projetée en 29 µs, lue et
  convertie en 35 µs ; avec une photo de 500 Kio, 2,3 et 3,2 ms ; import de 10 000 cartes (9,2 Mio)
  lu en 0,22 s ; pires cartes de 5 000 lignes, 3 ms au plus.

Relevés du 26 décembre 2026 (sous-lot 14d) :

* **Corpus** : 1 221 fichiers XML de CalDAVTester et 3 078 de la suite de conformité du W3C
  (`xmlts20130923`), comparés à expat. Les seuls documents qu'expat lit et que ce lecteur refuse ont
  un `DOCTYPE` (988) ou un autre encodage que l'UTF-8 (39). Les 18 qu'il lit et qu'expat refuse
  emploient des caractères de nom permis depuis la 5ᵉ édition de la norme. Tout document lu se
  réécrit et se relit à l'identique.
* **Fuzzing** : `xml_read`, deux minutes, 1,9 million de documents, aucun défaut.
* **Mesures** (machine partagée, 95ᵉ centile) : `REPORT` de 5 000 adresses (376 Kio) lu en 2 à 7 ms ;
  réponse de 5 000 ressources écrite en 3 ms ; pires documents de 1 Mio lus en 46 ms, gardés en arbre
  en 62 ms. Arbre : 8 fois le texte pour ce `REPORT`, 20 Mio au plus pour un document hostile.

## Licence

Le crate déclare `license = "AGPL-3.0-only"` dans son propre `Cargo.toml` (décision P2), et
non la licence `MIT OR Apache-2.0` du workspace : son code est porté de crates de Stalwart
(`dav-proto`, `dav/common`, `dav/principal`, `calcard` dans sa version du dépôt Stalwart),
publiés sous `AGPL-3.0-only OR LicenseRef-SEL` — option AGPL retenue ; le code de RustiCal
(`AGPL-3.0-or-later`) s'y combine ; les parties reprises de sabre/dav (BSD-3-Clause) gardent
leurs mentions. Les parties de Stalwart sous `LicenseRef-SEL` seule (propriétaire) ne sont
jamais utilisées (décision F5). La table des noms de fuseaux de Windows contient des données du
CLDR d'Unicode (licence `Unicode-3.0`, texte dans `LICENSES/`). Chaque élément porté est inscrit dans [`SOURCES.md`](SOURCES.md).

## Lots du programme qui le construisent

| Lot | Apport à ce crate |
| :- | :--- |
| 14 — Formats agenda et contact | Création du crate ; iCalendar, vCard, récurrences bornées, fuseaux, XML borné |
| 15 — Socle WebDAV | Propriétés, `PROPFIND` / `REPORT`, principals, droits, synchronisation par jeton, découverte |
| 16, 17, 19 | Compléments demandés par CalDAV, le partage et CardDAV |
| 21 — Durcissement | Fuzzing (XML hostile, fichiers d'agenda hors norme) |

Les lots 14 et 15 ne dépendent pas du courrier : le CTO peut les avancer après le lot 3
(décision P9).

## Dépendances

Aucun crate Lyxal. Externes, toutes déjà dans l'arbre : `memchr`, `hashify`, `jiff` (avec sa
base IANA embarquée), `encoding_rs`, `quick-xml`, `thiserror` (et `proptest` pour les
essais).

Consommateurs à venir : `lyxal_calendar`, `lyxal_contacts`, et `apps/lyxal-groupware` (hôte dédié,
décision P3). Aucun crate existant ne dépend de ce crate, et `lyxal-server` ne le lie pas.

## Documents

* [`SOURCES.md`](SOURCES.md) — provenance : sources figées, tri du code propriétaire, éléments portés.
* [`implementation_plan.md`](implementation_plan.md) — plan du lot 14, supprimé à la fin du lot.
* [`ROADMAP.md`](ROADMAP.md) — lots à venir, essais réels à faire.
* Étude des sources : [`crates/lyxal_calendar/RECHERCHE_SOURCES.md`](../lyxal_calendar/RECHERCHE_SOURCES.md).
