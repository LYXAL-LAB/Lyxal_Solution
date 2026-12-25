# `lyxal_dav` — formats des agendas et des contacts, puis socle WebDAV

**État : sous-lot 14a réalisé** (texte et iCalendar). À venir : fuseaux et récurrences (14b), vCard
(14c), XML (14d), conformité (14e), socle WebDAV (lot 15) — voir [`ROADMAP.md`](ROADMAP.md).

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

## Règles à connaître

* **Refusé** : borne dépassée, pas de `VCALENDAR`, blocs mal fermés, aucun composant, octets qui ne
  sont pas de l'UTF-8 (dépôt). **Accepté et signalé** : tout le reste (ligne sans `:`, `LF` seul,
  date illisible, `UID` absent, `METHOD`…). Une valeur illisible est gardée telle quelle
  (`Value::Raw`). C'est l'appelant qui refuse un objet sans `UID`, par `check_resource`.
* Un repli placé au milieu d'un caractère (vieux logiciels, RFC 5545 §3.1) est déplacé juste après
  ce caractère et signalé (`FoldInsideCharacter`), au dépôt comme à l'import. C'est le seul cas où
  un texte accepté au dépôt n'est pas gardé à l'octet près : l'appelant ne doit alors pas rendre un
  `ETag` au logiciel qui dépose (RFC 4791 §5.3.4).
* Une règle de récurrence est un texte (`Value::Recur`) et un `TZID` un nom, jusqu'au sous-lot 14b.
* Aucun `Debug` ni aucune erreur n'écrit un titre, un nom, une adresse ou un `UID`.
* Les lectures de plus de 64 Kio s'exécutent hors de la boucle asynchrone.
* **Mémoire** : l'arbre d'un import courant occupe environ 6 fois son texte. Un import hostile de
  8 Mio (deux millions de propriétés vides) atteint 380 Mio avant les bornes : l'appelant limite le
  nombre d'imports simultanés.

## Essais

| Essai | Commande |
| :--- | :--- |
| Normes, cas connus, bornes, propriétés tirées au sort | `cargo test -p lyxal_dav` |
| Corpus CalDAVTester (hors dépôt) | `scripts/sources/fetch_sources.sh caldavtester`, puis `cargo test -p lyxal_dav --test ical_corpus -- --ignored --nocapture` |
| Mesures | `cargo test -p lyxal_dav --release --test ical_measures -- --ignored --nocapture` |
| Fuzzing : `ical_parse`, `ical_roundtrip`, `ical_edit` | `cargo +nightly-2026-10-20 fuzz run <cible>` depuis ce dossier |

Relevés du 25 décembre 2026 (sous-lot 14a) :

* **Corpus** : 1 975 fichiers, 1 970 lus et rendus à l'octet près ; 5 refusés, tous à raison (2 ne
  sont pas de l'UTF-8, 2 agendas vides, 1 sans `VCALENDAR`). Les dates illisibles signalées sont
  les variables `$now` du banc d'Apple.
* **Fuzzing** : de deux à trois minutes par cible, aucun défaut du crate.
* **Mesures** (machine partagée, 95ᵉ centile) : objet de 1,3 Kio lu et projeté en 13 µs ; fichier de
  865 Kio lu en 6,4 ms ; import de 10 000 événements (17 Mio) lu et découpé en 0,23 s ; une ligne
  éditée dans 10 Kio en 76 µs, relecture comprise (objectif de 50 µs non tenu).

## Licence

Le crate déclare `license = "AGPL-3.0-only"` dans son propre `Cargo.toml` (décision P2), et
non la licence `MIT OR Apache-2.0` du workspace : son code est porté de crates de Stalwart
(`dav-proto`, `dav/common`, `dav/principal`, `calcard` dans sa version du dépôt Stalwart),
publiés sous `AGPL-3.0-only OR LicenseRef-SEL` — option AGPL retenue ; le code de RustiCal
(`AGPL-3.0-or-later`) s'y combine ; les parties reprises de sabre/dav (BSD-3-Clause) gardent
leurs mentions. Les parties de Stalwart sous `LicenseRef-SEL` seule (propriétaire) ne sont
jamais utilisées (décision F5). Chaque élément porté est inscrit dans [`SOURCES.md`](SOURCES.md).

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

Aucun crate Lyxal. Externes, toutes déjà dans l'arbre : `memchr`, `hashify`, `jiff`, `thiserror`
(et `proptest` pour les essais). `quick-xml` et `encoding_rs` arrivent avec les sous-lots qui s'en
servent.

Consommateurs à venir : `lyxal_calendar`, `lyxal_contacts`, et `apps/lyxal-groupware` (hôte dédié,
décision P3). Aucun crate existant ne dépend de ce crate, et `lyxal-server` ne le lie pas.

## Documents

* [`SOURCES.md`](SOURCES.md) — provenance : sources figées, tri du code propriétaire, éléments portés.
* [`implementation_plan.md`](implementation_plan.md) — plan du lot 14, supprimé à la fin du lot.
* [`ROADMAP.md`](ROADMAP.md) — lots à venir, essais réels à faire.
* Étude des sources : [`crates/lyxal_calendar/RECHERCHE_SOURCES.md`](../lyxal_calendar/RECHERCHE_SOURCES.md).
