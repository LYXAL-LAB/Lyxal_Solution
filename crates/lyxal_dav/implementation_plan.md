# Plan d'implémentation — lot 14 : formats agenda et contact (`lyxal_dav`)

**État : validé** (`.agents/AGENTS.md` §3). Décisions FA1 à FA15 (§15) validées par le CTO le 2026-12-25 (délégation).
**Sous-lots 14a à 14d réalisés** ; 14e à venir. Écarts et décisions hors plan : 14a au §17,
validés ; 14b au §18, validés ; 14c au §19 et 14d au §20,
**à valider**. Ce plan sera supprimé après l'exécution du lot (§0.3, point 4).

Crate touché : `lyxal_dav` (créé au 14a, `AGPL-3.0-only`). Fichiers du dépôt touchés : `Cargo.toml`
(membre), `deny.toml` (exception déjà préparée en commentaire), `scripts/sources/fetch_sources.sh`
(corpus, FA13). Aucun autre crate, aucun hôte, aucune base, aucune extension de `lyxal_core` ni de
`lyxal_crypto`.

Références : programme (`implementation_plan.md` à la racine, lot 14, décisions F4, F5, P1, P2,
P5, P10, P14) ; plan d'ensemble des lots 14 à 19
([`PLAN_AGENDAS_CONTACTS.md`](../../docs/14-roadmap/PLAN_AGENDAS_CONTACTS.md), décisions AG*) ;
[`README.md`](README.md), [`ROADMAP.md`](ROADMAP.md), [`SOURCES.md`](SOURCES.md) ; Stalwart
`3adead91f3c87e7415b58c9ed8e6ec05a5dda521`, `crates/calcard` et `crates/dav-proto`.

---

## Résumé en une page

**Ce que le lot apporte** : une bibliothèque Rust qui sait lire et écrire un fichier d'agenda
(`.ics`) et une fiche de contact (`.vcf`), dire quand un événement répété a lieu entre deux dates,
dans le bon fuseau, et lire du XML venu d'Internet sans risque. Rien de visible pour un
utilisateur ; tout le reste en dépend.

**Cinq garanties** :

1. **Rien ne se perd** : le texte reçu n'est jamais réécrit. Le changement d'une réponse d'invité
   touche une ligne, les autres octets restent ceux du téléphone.
2. **Rien ne bloque** : tout est borné — taille, lignes, imbrication, calcul des répétitions. Un
   fichier piégé est refusé ou coupé, jamais une panique.
3. **Une vieille série reste visible** : on calcule la période demandée, pas les 3 000 premières
   dates.
4. **Un fuseau n'est jamais deviné en silence** : trouvé, interprété depuis le fichier, ou signalé.
5. **Le XML ne va rien chercher** : ni `DOCTYPE`, ni entité, ni adresse extérieure.

**Découpage** (une demande de fusion par sous-lot) :

| Sous-lot | Contenu | Dépend de | Taille |
| :- | :--- | :- | :-: |
| **14a — Texte et iCalendar** | création du crate ; lignes, paramètres, valeurs, texte source et édition ciblée ; iCalendar lu et écrit | — | L |
| **14b — Fuseaux et récurrences** | IANA, noms Windows, `VTIMEZONE` propres ; `RRULE`, `RDATE`, `EXDATE`, `RECURRENCE-ID` ; développement par fenêtre ; bornes d'une série | 14a | L |
| **14c — vCard** | 2.1, 3.0, 4.0 lus ; 3.0 et 4.0 écrits ; conversion ; groupes ; projections | 14a | M |
| **14d — XML borné** | lecteur, écrivain, noms, valeurs conservées | — | S |
| **14e — Conformité** | corpus, oracle, fuzzing, mesures, documents | tous | S |

14c et 14d peuvent être menés en parallèle de 14b.

---

## 0. Écarts au programme

| N° | Écart | Raison |
| :-: | :--- | :--- |
| Z1 | Taille XL au lieu de M | parties utiles de `calcard` : environ 18 000 lignes, essais internes compris ; estimation au §10 |
| Z2 | Lecteur XML borné avancé du lot 15 au 14d | indépendant, sensible, à fuzzer tôt (FA2) |
| Z3 | Développement réécrit autour d'une fenêtre | la limite de la source est comptée depuis le début de la série (§5.4) |
| Z4 | `VTIMEZONE` propres interprétés | la source revient au fuseau par défaut sans le dire |
| Z5 | JSCalendar et JSContact non portés | lot 20 ; ils tirent `sha1`, `uuid` et `jmap-tools` |

---

## 1. Périmètre

| Élément | Lot 14 ? | Sous-lot |
| :--- | :-: | :-: |
| `VCALENDAR`, `VEVENT`, `VTODO`, `VJOURNAL`, `VFREEBUSY`, `VTIMEZONE`, `VALARM` (RFC 5545) | oui | 14a |
| `VAVAILABILITY` (7953), `PARTICIPANT`, `VLOCATION`, `VRESOURCE` (9073), alarmes (9074), `REFRESH-INTERVAL`, `COLOR`, `CONFERENCE`, `IMAGE` (7986), relations (9253) | lus et conservés | 14a |
| Accent circonflexe dans les paramètres (6868), pour les deux formats | oui | 14a |
| Composants, propriétés et paramètres inconnus | conservés | 14a |
| Édition ciblée du texte source | oui | 14a |
| Fuseaux IANA, noms de Windows, préfixes connus, `VTIMEZONE` propres | oui | 14b |
| `RRULE` complet, `RDATE` (dates et périodes), `EXDATE`, `RECURRENCE-ID`, `RANGE=THISANDFUTURE` | oui | 14b |
| `EXRULE` (retiré de la norme) | lu, conservé, **signalé** ; appliqué (FA8) | 14b |
| `RSCALE` (7529) grégorien et `SKIP` | grégorien oui ; autres calendriers signalés | 14b |
| `VTIMEZONE` écrit pour une production du serveur | oui | 14b |
| vCard 2.1, 3.0, 4.0 lus ; 3.0 et 4.0 écrits | oui | 14c |
| Lecteur et écrivain XML bornés | oui | 14d |
| Corps `PROPFIND`, `REPORT`, filtres, `207` | **non** | lot 15 |
| Sens d'une invitation (iTIP) | **non** | lot 18 |
| jCal, jCard, xCal, xCard, JSCalendar, JSContact | **non** | lot 20 pour les JS ; aucun logiciel lu ne demande les autres |
| Alarmes : calcul de leur heure | oui, dans la fenêtre | 14b |

---

## 2. Ce qui existe, ce qui manque

* **Existe** : `quick-xml` 0.42 et `jiff` 0.2 avec base de fuseaux embarquée (`lyxal_i18n`,
  `lyxal_scheduler`, `lyxal_notification`) ; `lyxal_mail_proto`, modèle de crate de formats
  (essais, fuzzing, registre des sources, tri par `strip_sel.py`) ; exception de licence et place
  au programme prêtes.
* **`lyxal_parsing`** lit aussi du XML, en flux de lignes pour les catalogues : autre besoin
  (rejet par ligne), autre licence ; non réutilisé. `lyxal_mail_proto` lit des rapports par
  `quick-xml` ; aucun lecteur commun borné n'existe.
* **`lyxal_scheduler`** calcule des dates `cron` : aucun rapport avec `RRULE`.
* **Manque** : tout le contenu du §1.

---

## 3. Sources

### 3.1. Ce qui est porté

Lignes comptées dans la copie triée, essais internes compris. `calcard` interdit `unsafe`
(`forbid`) ; ses 18 000 lignes utiles n'ont aucun extrait `LicenseRef-SEL`.

| Source | Lignes | Destination |
| :--- | -: | :--- |
| `calcard/common` : `tokenizer`, `scan`, `parser`, `decode`, `writer`, `format`, `types`, `iana`, `mod`, `embedded` | ≈ 3 500 | `text/` |
| `calcard/common/timezone.rs` | 1 056 | `tz/` (la table des noms de Windows et les préfixes) |
| `calcard/icalendar` sans `rkyv_*` | 7 064 | `ical/` et, pour `dates.rs` et `timezone.rs`, `recur/` et `tz/` |
| `calcard/datecalc` | 2 742 | `recur/` : moteur repris, avance directe et budget réécrits |
| `calcard/vcard` sans `rkyv_*` | 3 697 | `vcard/` |
| `dav-proto/parser/{tokenizer,value,mod}.rs` | 918 | **modèle** de `xml/` |

`datecalc` porte lui-même des mentions : moteur issu de `bttf` (Unlicense OR MIT), `error.rs`
d'après `rust-rrule`, `rrule.rs` (Apache-2.0 OR MIT). Elles sont gardées dans les fichiers et dans
`LICENSES/`.

### 3.2. Ce qui n'est pas porté

| Partie | Raison |
| :--- | :--- |
| `jscalendar/`, `jscontact/`, `common/jsprop*`, `export.rs` | lot 20 (Z5) |
| `rkyv_*`, `archive.rs` | format de stockage de Stalwart ; nos données sont en SurrealDB (P4) |
| `common/blob.rs` | pièces jointes gérées, hors périmètre |
| `common/tzdb.rs` (numéros stables, 1 242 lignes) | sert au stockage compact ; `jiff` fournit les noms |
| `CalendarExpand` et `expand_dates` | remplacés par la fenêtre (§5.4) |
| `mail-parser`, `simdutf8`, `serde` | employés pour un type de date, une table de jeux de caractères, une validation : remplacés par `jiff`, `encoding_rs` et la bibliothèque standard |

Le code source est écrit en édition Rust 2024 ; le workspace est en 2021 : les conditions
enchaînées (`if let … && let …`) sont réécrites, comme pour `lyxal_mail_proto`.

### 3.3. Écrit pour Lyxal

Positions dans le texte source et édition ciblée ; `Limits` et `Budget` ; développement par
fenêtre, avance directe ; bornes d'une série ; interprétation des `VTIMEZONE` propres ;
`Diagnostic` ; projections ; lecteur XML.

### 3.4. Dépendances

| Crate | Usage | Déjà dans l'arbre |
| :--- | :--- | :-: |
| `jiff` 0.2 (`tzdb-bundle-always`) | dates et fuseaux | oui |
| `quick-xml` 0.42 | XML | oui |
| `memchr`, `hashify`, `encodify`, `smallvec`, `ahash`, `encoding_rs` | lecture | oui |
| `thiserror` | erreurs | oui |
| `proptest` (essais) | propriétés | oui |

**Aucune dépendance nouvelle dans l'arbre.** Aucune cryptographie, aucun réseau, aucun crate Lyxal.

---

## 4. Architecture

```text
crates/lyxal_dav/
├── Cargo.toml            AGPL-3.0-only, edition 2021
├── LICENSES/             MIT-bttf.txt, MIT-rust-rrule.txt, BSD-3-Clause-vobject.txt (essais)
├── src/
│   ├── lib.rs            #![forbid(unsafe_code)]
│   ├── limits.rs         Limits, Budget
│   ├── diagnostic.rs     Diagnostic, DiagnosticKind
│   ├── text/             lignes, paramètres, valeurs, encodages, écriture, Source, Edit
│   ├── ical/             modèle, lecture, écriture, projection
│   ├── tz/               ZoneResolver, IANA, Windows, VTIMEZONE propre, écriture
│   ├── recur/            règle, itérateur, ensemble, fenêtre, bornes, alarmes
│   ├── vcard/            modèle, lecture, écriture, conversion, projection
│   └── xml/              lecteur, écrivain, noms, XmlValue
├── tests/                normes, corpus, propriétés, régressions
└── fuzz/                 cibles du §11.4
```

Tout est synchrone et sans entrée-sortie. Le crate ne lit jamais l'horloge : « maintenant » est un
paramètre. L'appelant exécute les lectures de plus de 64 Kio et les développements hors de la
boucle asynchrone.

### 4.1. Types publics communs

```rust
/// Bornes d'une lecture ; `Limits::default()` = valeurs du §6.
#[derive(Debug, Clone)]
pub struct Limits {
    pub max_input_bytes: usize,
    pub max_line_bytes: usize,
    pub max_lines: usize,
    pub max_components: usize,
    pub max_component_depth: usize,
    pub max_entries_per_component: usize,
    pub max_params_per_entry: usize,
    pub max_values_per_entry: usize,
}

/// Travail de calcul restant, partagé par tous les objets d'une même requête.
#[derive(Debug)]
pub struct Budget { /* unités, occurrences ; privé */ }
impl Budget {
    pub fn new(work_units: u64, occurrences: u32) -> Self;
    pub fn is_exhausted(&self) -> bool;
    pub fn remaining_occurrences(&self) -> u32;
}

/// Anomalie acceptée : jamais une erreur, jamais tue. Sans texte de l'utilisateur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic { pub kind: DiagnosticKind, pub line: u32 }

#[non_exhaustive]
pub enum DiagnosticKind {
    InvalidLine, BareLineFeed, ControlCharacter, InvalidUtf8Replaced, TrailingSpaceInTzid,
    UnknownTimeZone, CustomTimeZone, TimeZoneMismatch, InvalidDateValue, EndBeforeStart,
    StartOutsideRule, MultipleRules, ExRulePresent, UnsupportedScale, OrphanOverride,
    MethodPresent, DuplicateSingleProperty, LegacyVcard,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DavFormatError {
    TooLarge { limit: Limit },          // quelle borne, jamais le contenu
    Malformed { reason: MalformedReason, line: u32 },
    NotCalendar, NotVcard,
    EditOutOfRange,
    Xml(XmlError),
}
```

`Debug` et `Display` des types qui portent du contenu (`Source`, `Entry`, `Projection`) écrivent
longueurs et types, jamais le texte : un titre d'événement ne doit pas finir dans un journal.

### 4.2. Texte source et édition ciblée

```rust
/// Texte reçu, partagé, et position de chaque ligne logique.
pub struct Source { /* Arc<str>, positions */ }

pub struct Edit { /* remplacement, insertion ou retrait d'une ligne logique, ou d'un paramètre */ }

impl Source {
    pub fn as_str(&self) -> &str;
    pub fn apply(&self, edits: Vec<Edit>, limits: &Limits) -> Result<String, DavFormatError>;
}
```

* Chaque `Entry` garde l'intervalle d'octets de sa ligne logique (replis compris).
* `apply` recopie les octets hors des lignes éditées. Les lignes neuves sont repliées à 75 octets,
  jamais au milieu d'un caractère, avec la fin de ligne du fichier (`CRLF`, ou `LF` si le fichier
  n'emploie que cela).
* Une édition qui se chevauche est refusée. Le résultat est relu avant d'être rendu.
* Usages prévus : réponse d'un invité, `SCHEDULE-STATUS`, `SEQUENCE`, `DTSTAMP`, retrait des alarmes
  d'autrui, `UID` d'un import.

---

## 5. iCalendar

### 5.1. Modèle et lecture

```rust
pub struct Calendar { /* composants à plat, liens parent → enfants ; Source */ }
pub struct Component { pub kind: ComponentKind, pub entries: Vec<Entry>, /* enfants, position */ }
pub struct Entry { pub name: Property, pub params: Vec<Param>, pub values: Values, /* position */ }

pub struct Parsed<T> { pub value: T, pub diagnostics: Vec<Diagnostic> }

pub fn parse_calendar(input: &[u8], limits: &Limits) -> Result<Parsed<Calendar>, DavFormatError>;
/// Import : un flux de plusieurs VCALENDAR ou un seul avec beaucoup d'UID.
pub fn split_by_uid(calendar: &Calendar, limits: &Limits) -> Result<Vec<UidGroup>, DavFormatError>;

/// Règles d'un objet CalDAV (RFC 4791 §4.1) : un UID, une sorte de composant.
pub fn check_resource(calendar: &Calendar) -> Result<ResourceKind, ResourceError>;
```

* Composants à plat avec identifiants, comme la source : pas de récursion à la lecture, à
  l'écriture ni à la libération.
* **Tolérance** (FA4). Refusé : borne dépassée, pas de `BEGIN:VCALENDAR`, blocs mal fermés, aucun
  composant utile. Accepté et signalé : ligne sans `:`, `LF` seul, ligne vide, caractère de
  contrôle, date invalide, `UID` absent (le lot 16 le refuse au dépôt), `METHOD` présent.
* **UTF-8** exigé ; marque d'ordre d'octets retirée ; octets invalides : refus pour un dépôt,
  remplacement signalé pour un import. Un vCard 2.1 suit son paramètre `CHARSET`.
* `mailto:` comparé sans casse ; adresse prise dans `EMAIL=` quand la valeur n'en est pas une
  (Exchange, iCloud).
* Écriture (`write_calendar`) réservée aux textes **créés** par le serveur ; un texte reçu passe par
  `Source`.

### 5.2. Projection

Ce que le lot 16 rangera ; aucun texte libre n'y figure (AG8 et §6.1 du plan d'ensemble).

```rust
pub struct CalendarProjection {
    pub uid: String,
    pub kind: ResourceKind,            // Event, Todo, Journal, FreeBusy
    pub bounds: SeriesBounds,          // §5.5
    pub recurring: bool,
    pub transparent: bool,
    pub status: Option<Status>,
    pub class: Classification,
    pub sequence: i32,
    pub has_alarm: bool,
    pub attendee_count: u32,
    pub organizer: Option<Address>,    // pour le lot 18 ; Debug masqué
}
```

### 5.3. Fuseaux

```rust
pub enum Zone { Utc, Floating, Fixed(jiff::tz::Offset), Iana(jiff::tz::TimeZone), Custom(CustomZone) }

pub struct ZoneResolver<'c> { /* VTIMEZONE du fichier, fuseau par défaut */ }
impl ZoneResolver<'_> {
    pub fn for_calendar(calendar: &Calendar, default: &Zone) -> Self;
    pub fn resolve(&self, tzid: &str) -> ZoneMatch;   // zone, provenance, Diagnostic éventuel
}
```

Ordre de résolution d'un `TZID` (espaces de fin retirés pour la comparaison, texte inchangé) :

1. nom IANA, alias compris ;
2. nom IANA après un préfixe connu (`/freeassociation.sourceforge.net/…`, `/mozilla.org/…/`) ou dans
   `X-LIC-LOCATION`, `TZID-ALIAS-OF` ;
3. nom ou numéro de Windows (`W. Europe Standard Time`, `X-MICROSOFT-CDO-TZID`) ;
4. **`VTIMEZONE` du fichier interprété** : `STANDARD` et `DAYLIGHT`, `RRULE`, `RDATE`, `UNTIL`, par
   notre propre moteur de règles, 4 096 changements au plus, calculés pour la fenêtre demandée ;
5. sinon fuseau par défaut de l'agenda, et `UnknownTimeZone`.

* Un `VTIMEZONE` portant un nom IANA mais des règles différentes : la base IANA l'emporte ;
  `TimeZoneMismatch` si le décalage diffère à la date de début de l'événement (FA6).
* Heure inexistante (passage à l'heure d'été) : décalage d'avant le changement ; heure double :
  première. C'est RFC 5545 §3.3.5.
* `VTIMEZONE` écrit seulement dans une production du serveur : décalages réduits à la période utile,
  toujours au moins un `STANDARD` (ical4j échoue sinon), un an avant la première date.
* **Mise à jour de la base** : embarquée avec `jiff`, donc avec le binaire. Les bornes rangées d'une
  série sans fin n'en dépendent pas ; celles d'une série finie peuvent bouger d'une heure : la
  marge du §5.5 l'absorbe.

### 5.4. Récurrences

```rust
pub struct Window { pub start: Option<jiff::Timestamp>, pub end: jiff::Timestamp }

pub struct Occurrence {
    pub component: ComponentId,             // maître ou exception
    pub recurrence_id: Option<InstanceId>,  // date d'origine
    pub start: ZonedMoment,                 // date seule, locale ou dans un fuseau
    pub end: ZonedMoment,
}

pub struct Expansion { pub occurrences: Vec<Occurrence>, pub complete: bool, pub diagnostics: Vec<Diagnostic> }

pub fn expand(calendar: &Calendar, window: &Window, zones: &ZoneResolver<'_>, budget: &mut Budget) -> Expansion;
pub fn overlaps(calendar: &Calendar, window: &Window, zones: &ZoneResolver<'_>, budget: &mut Budget) -> Overlap; // Yes, No, Unknown
pub fn expand_alarms(calendar: &Calendar, window: &Window, zones: &ZoneResolver<'_>, budget: &mut Budget) -> AlarmExpansion;
```

**Pourquoi une fenêtre.** La source compte sa limite (3 000) depuis le début de la série : une
série quotidienne vieille de plus de huit ans n'aurait plus d'occurrence aujourd'hui.

**Avance directe.** L'itérateur porté avance par numéro d'intervalle. Sans `COUNT`, on saute à
l'intervalle qui précède la fenêtre, avec une marge pour la durée, `BYSETPOS` et les semaines à
cheval. Avec `COUNT`, il faut compter depuis le début : coût payé une fois au dépôt, qui range la
dernière occurrence ; à la lecture, sous budget.

**Règles suivies** :

| Cas | Comportement |
| :--- | :--- |
| `DTSTART` hors de la règle | première occurrence quand même, comptée dans `COUNT` ; signalé. RFC 5545 : résultat « non défini » |
| `UNTIL` en date pour un début avec heure, ou l'inverse | jour entier inclus |
| `INTERVAL=0`, `COUNT=0`, valeur hors limites | règle ignorée, début gardé, signalé |
| plusieurs `RRULE` | **union** (la source ne lit que la première), quatre au plus (FA7) |
| `EXDATE` en date seule sur un début avec heure | exclut les occurrences de ce jour local |
| `EXDATE` dans un autre fuseau | comparé en instant |
| `RDATE` avec période | durée propre à cette occurrence |
| exception déplacée hors de la fenêtre, ou dans la fenêtre depuis l'extérieur | bien placée : les exceptions sont lues avant la règle |
| exception sans maître (invité à une seule date) | rendue seule |
| exception dont la date n'existe pas dans la règle | rendue, `OrphanOverride` |
| `RANGE=THISANDFUTURE` | décalage et durée appliqués aux suivantes ; autre valeur de `RANGE` : occurrence seule (la source lit tout `RANGE` comme « et suivantes ») |
| `STATUS:CANCELLED` sur une exception | rendue, à l'appelant de l'écarter |
| journée entière | date sans fuseau ; convertie au fuseau du lecteur pour la fenêtre |
| `DURATION` en jours | jours civils ; en heures : durée exacte (changement d'heure) |
| `DTEND` avant `DTSTART` | durée nulle, signalé |
| ni `DTEND` ni `DURATION` | un jour pour une date, zéro pour une heure |
| `RSCALE` non grégorien | début seul, `UnsupportedScale`, et borne « sans fin » pour ne rien cacher |

**Budget.** Unités de travail (intervalles visités, candidats produits, passages de tri), une
enveloppe par requête et non par objet. Épuisé : `complete = false`, occurrences déjà trouvées
rendues, l'appelant décide. `overlaps` rend alors `Unknown` : une recherche **inclut** l'objet, une
disponibilité répond par une erreur ; aucune n'annonce un résultat complet.

### 5.5. Bornes d'une série

```rust
pub struct SeriesBounds { pub first: jiff::Timestamp, pub last: Option<jiff::Timestamp> } // None : sans fin
pub fn series_bounds(calendar: &Calendar, zones: &ZoneResolver<'_>, budget: &mut Budget) -> SeriesBounds;
```

Servent au filtre grossier de la base : elles peuvent être trop larges, **jamais trop étroites**.
Exceptions et `RDATE` comprises ; `last` = fin de la dernière occurrence. Date seule ou heure
flottante : élargies de 14 heures avant et 12 heures après. Budget épuisé, calendrier non
grégorien : sans fin. Tâche sans date : bornes extrêmes, pour sortir de toute recherche.

---

## 6. Bornes de sécurité

| Borne | Valeur | Source ou raison |
| :--- | -: | :--- |
| Taille d'un objet ou d'une carte | 1 Mio | 512 Kio chez Stalwart ; photos et images des signatures d'agenda |
| Taille d'un import | 32 Mio | découpé ensuite par `UID` |
| Ligne logique dépliée | 1 Mio (photo), 64 Kio hors valeur binaire | |
| Lignes logiques | 50 000 par objet ; 2 000 000 par import | |
| Composants | 2 000 par objet | maître et exceptions |
| Imbrication | 8 | 16 chez Stalwart ; la norme n'en demande que 3 |
| Propriétés par composant ; paramètres par propriété ; valeurs par propriété | 5 000 ; 64 ; 5 000 | |
| Règles : valeurs par `BYxxx` ; `RRULE` par composant | 366 ; 4 | |
| Occurrences par objet et par développement | 3 000 | Stalwart |
| Occurrences par requête | 50 000 | cumul |
| Travail par requête | 2 000 000 unités, à caler à 14b | 10 000 000 par règle chez Stalwart |
| Années acceptées | 1 à 9999 en lecture ; règles développées de 1900 à 2200 | |
| Changements d'un `VTIMEZONE` propre | 4 096 | Stalwart |
| XML : taille ; imbrication ; éléments ; attributs par élément ; texte d'un élément | 1 Mio ; 32 ; 50 000 ; 64 ; 256 Kio | |

* L'analyseur de `calcard` ne porte **aucune borne visible** sur la taille, les lignes ou les
  paramètres (seul le nombre de composants, sur 32 bits) : elles sont ajoutées dans la lecture
  elle-même, pas après.
* Mémoire réservée d'après l'entrée réelle, jamais d'après un nombre annoncé.
* `#![forbid(unsafe_code)]`, aucun `unwrap`, `expect`, `panic!`, ni indexation non contrôlée hors
  des essais ; arithmétique vérifiée sur les dates.
* Aucune adresse contenue dans un fichier n'est suivie (`ATTACH`, `PHOTO`, `URL`, `TZURL`).

**XML.** `DOCTYPE`, déclaration d'entité, entité autre que les cinq prédéfinies et les références
de caractère : refus. Encodage : UTF-8 seulement. Instructions de traitement et commentaires :
ignorés. Fin de document exigée. Aucun accès extérieur possible : `quick-xml` n'en fait pas, et le
crate n'a ni fichier ni réseau.

---

## 7. vCard

```rust
pub enum VcardVersion { V3, V4 }
pub struct Vcard { /* entrées, version lue, Source */ }

pub fn parse_vcards(input: &[u8], limits: &Limits) -> Result<Parsed<Vec<Vcard>>, DavFormatError>;
impl Vcard {
    pub fn render(&self, version: VcardVersion) -> Rendered;      // texte source si la version est la même
    pub fn projection(&self) -> ContactProjection;
}
pub struct ContactProjection {
    pub uid: Option<String>, pub kind: CardKind,                  // Individual, Group, Org, Location
    pub display_name: String, pub organization: Option<String>,
    pub emails: Vec<String>, pub members: Vec<MemberRef>, pub has_photo: bool,
}
```

* **Même version demandée : texte source, à l'octet près.** Conversion seulement si le logiciel
  demande l'autre. Une carte convertie n'est jamais rangée à la place de l'originale.
* Une carte 2.1 est lue (QUOTED-PRINTABLE, `CHARSET`, paramètres sans nom) et rendue en 3.0.
* **Conversion 3 ↔ 4** : `TYPE=PREF` ↔ `PREF=1` ; photo en base64 ↔ `data:` ; `KIND`, `MEMBER` ↔
  `X-ADDRESSBOOKSERVER-KIND`, `-MEMBER` ; dates sans année `--0412` ↔ `1604-04-12` avec
  `X-APPLE-OMIT-YEAR` ; `IMPP`, `RELATED`, `GENDER`, `ANNIVERSARY` ↔ leurs formes `X-`. Ce qui n'a
  pas d'équivalent passe tel quel : une conversion aller et retour ne perd aucune propriété.
* Groupes de lignes d'Apple (`item1.TEL`, `item1.X-ABLabel`) conservés et suivis.
* `FN` absent : construit pour la projection à partir de `N`, `ORG` ou de l'adresse ; le texte n'est
  pas modifié.
* Propriétés de la 4 dans une carte 3 (fréquent) : acceptées.
* Photo : type et taille lus, contenu ni décodé en image ni recompressé.

## 8. XML

```rust
pub struct XmlLimits { /* valeurs du §6 */ }
pub struct XmlReader<'x> { /* espaces de noms résolus */ }
pub enum XmlEvent<'x> { Start(XmlStart<'x>), Text(Cow<'x, str>), End }
pub struct XmlValue { /* fragment conservé : noms, attributs, texte, langue */ }
pub struct XmlWriter<W: std::fmt::Write> { /* préfixes déclarés une fois */ }

impl<'x> XmlReader<'x> {
    pub fn new(input: &'x [u8], limits: XmlLimits) -> Result<Self, XmlError>;
    pub fn next(&mut self) -> Result<Option<XmlEvent<'x>>, XmlError>;
    pub fn skip_element(&mut self) -> Result<(), XmlError>;
    pub fn read_value(&mut self) -> Result<XmlValue, XmlError>;
}
```

* Noms comparés par espace de noms, jamais par préfixe. Espaces connus : `DAV:`, CalDAV, CardDAV,
  Apple (`http://apple.com/ns/ical/`, `http://calendarserver.org/ns/`).
* L'écrivain retire les caractères interdits en XML 1.0 (un titre peut contenir un octet de
  contrôle ; un seul rend toute la réponse illisible au téléphone) et écrit `CR` en `&#13;`, pour
  que `calendar-data` garde ses fins de ligne. Effet de ce second point sur chaque logiciel : à
  observer au lot 15.
* `XmlValue` sert aux propriétés inconnues : même nom, mêmes attributs, même texte ; les préfixes
  peuvent changer.

---

## 9. Contenu exigé par `AGENTS.md` §3

### 9.1. `lyxal_core`

**Aucun appel** : crate sans base, et l'analyse d'un fichier est une capacité système (standards
§10). Dossiers `validations`, `sanitize`, `security` et `utils` lus : aucune fonction ne lit
iCalendar, vCard, `RRULE` ou un `VTIMEZONE` ; `fn::sanitize_calendar` et `fn::sanitize_schedule`
n'ont pas de rapport. Rien n'est dupliqué.

Les projections seront contrôlées au dépôt, aux lots 16 et 19, par `fn::validation_max_length`
(`uid`), `_enum` (sorte, statut), `_datetime` (bornes), `_boolean`, `_integer`, `_display_name`,
`_email`, `_array_length`. **Manques signalés** : couleur et segment d'adresse (AG19). Aucun n'est
nécessaire au lot 14.

### 9.2. Fonctions SurrealQL, `XxxParams` / `XxxResult`

Aucune. Pas de `manifest.toml` non plus : comme `lyxal_mail_proto`, ce n'est pas un module installé.

### 9.3. Codes d'erreur

Aucun code Lyxal : `DavFormatError`, `ResourceError`, `XmlError` et `Diagnostic` sont des classes.
Traduction prévue :

| Classe | Au lot 16 ou 19 | Réponse HTTP |
| :--- | :--- | :--- |
| `TooLarge` (taille) | `CALENDAR_OBJECT_TOO_LARGE` | `403`, `max-resource-size` |
| `TooLarge` (autre), `Malformed`, `NotCalendar` | `CALENDAR_INVALID_PARAMETERS` | `403`, `valid-calendar-data` |
| `ResourceError` | `CALENDAR_INVALID_PARAMETERS`, `_COMPONENT_NOT_SUPPORTED` | `403`, `valid-calendar-object-resource`, `supported-calendar-component` |
| `NotVcard` | `CONTACTS_INVALID_PARAMETERS` | `403`, `valid-address-data` |
| `XmlError` | `GROUPWARE_DAV_BAD_REQUEST` | `400` |
| budget épuisé | `GROUPWARE_DAV_TOO_LARGE` | `403`, `number-of-matches-within-limits` |

### 9.4. Droits, événements, quota, sauvegarde, données personnelles

| Sujet | Lot 14 |
| :--- | :--- |
| Droits et partage | aucun ; `check_resource` et la projection donnent la confidentialité (`CLASS`) que le partage masquera |
| Événements | aucun ; la projection ne contient rien qui puisse y être recopié par erreur, sauf `organizer`, au `Debug` masqué |
| Quota | tailles et nombres rendus ; la règle est au lot 16 |
| Sauvegarde | le texte source suffit : toute projection se recalcule depuis lui (réindexation possible après une correction) |
| Données personnelles | aucune conservée ; ni journal ni mesure dans le crate ; erreurs sans contenu ; corpus d'essai fictif |

### 9.5. Besoins signalés

* **`lyxal_crypto`** : aucun au lot 14. SHA-1 pour JSCalendar : question du lot 20.
* **`lyxal_core`** : aucun.
* **Sources** : trois ajouts figés (FA13).

---

## 10. Sous-lots et estimation

| Sous-lot | Code | Essais | Livré quand |
| :- | -: | -: | :--- |
| 14a | 5 200 | 2 000 | corpus iCalendar relu à l'octet près ; éditions vérifiées |
| 14b | 4 200 | 2 600 | exemples de la RFC exacts ; fenêtre = énumération complète |
| 14c | 3 000 | 1 200 | conversions aller et retour sans perte |
| 14d | 800 | 500 | documents hostiles refusés |
| 14e | 300 | 900 | mesures et fuzzing au `README.md` |
| **Total** | **13 500** | **7 200** | ≈ 20 700 lignes, XL ; estimation par lecture, rien de compilé |

Chaque sous-lot met à jour `README.md`, `ROADMAP.md` et `SOURCES.md`, passe
`scripts/ci/clippy.sh`, `check_agpl_isolation.py`, `check_crypto_dependencies.py` et
`cargo deny check licenses`.

---

## 11. Essais

### 11.1. Normes

* Tous les exemples de `RRULE` de la RFC 5545 §3.8.5.3, date par date ; exemples de la RFC 7529 en
  grégorien ; RFC 5545 §3.6.5 (`VTIMEZONE`) ; RFC 6868 ; exemples de la RFC 6350 et de la 2426.
* Essais de `sabre-io/vobject` transposés (récurrences, exceptions, fuseaux, conversion de cartes ;
  BSD-3-Clause), et essais internes de `calcard` correspondant au code porté.

### 11.2. Fichiers réels et cas connus

Un essai par cas, avec un fichier écrit pour Lyxal :

| Cas | Origine |
| :--- | :--- |
| `X-APPLE-STRUCTURED-LOCATION`, `X-APPLE-TRAVEL-ADVISORY-BEHAVIOR`, alarmes `X-WR-ALARMUID` rendues telles quelles | iOS, macOS |
| `DTSTART` hors de la règle ; année 1604 ; carte de groupe | Apple |
| `TZID:W. Europe Standard Time` avec et sans `VTIMEZONE` ; espaces de fin ; `X-MICROSOFT-*` | Outlook, Exchange |
| `VTIMEZONE` « Customized Time Zone », règles propres | Outlook |
| organisateur sans adresse, ou adresse dans `EMAIL=` | Exchange 2010, iCloud |
| `VTIMEZONE` sans `STANDARD` ; `DTEND` = `DTSTART` ; `RRULE` avec `UNTIL` en date | Google, divers |
| exceptions rangées avant le maître ; `RECURRENCE-ID` dans un autre fuseau | Evolution |
| série quotidienne qui passe l'heure d'été ; série de 1995 lue en 2026 | défaut corrigé de Stalwart ; Z3 |
| `VTODO` avec `DUE` seul, sans date | `python-caldav` |
| vCard 2.1 QUOTED-PRINTABLE sans `CHARSET` ; `PHOTO` en `data:` dans une carte 3 ; propriétés de la 4 en 3 | téléphones anciens, InfCloud, Stalwart |

**Corpus** hors du dépôt : CalDAVTester (1 975 fichiers `.ics` et 162 `.vcf`), lancé à la demande.
**Exports réels** (iCloud, Google, Outlook, Thunderbird) : fournis par le CTO (P11), jamais versés ;
la ligne d'essais réels de `ROADMAP.md` reste ouverte jusque-là.

### 11.3. Propriétés (`proptest`)

1. Lire puis rendre : octets identiques, pour toute entrée acceptée.
2. Éditer une ligne : toutes les autres lignes identiques ; relire rend l'édition.
3. Écrire puis relire une production du serveur : même modèle.
4. `expand` sur une fenêtre = filtre d'une énumération complète, avec et sans avance directe.
5. Toute occurrence trouvée est dans `series_bounds`.
6. Couper une fenêtre en deux : l'union est la fenêtre entière.
7. Carte 3 → 4 → 3 : aucune propriété perdue.
8. Aucune entrée ne provoque de panique ni ne dépasse les bornes.

**Oracle** (hors CI, FA12) : 100 000 règles tirées au sort comparées à `python-dateutil`, écarts
expliqués un par un (il ne suit pas la RFC sur tous les points).

### 11.4. Fuzzing

Cibles : `ical_parse`, `ical_roundtrip`, `ical_edit`, `recur_expand`, `tz_custom`, `vcard_parse`,
`vcard_convert`, `xml_read`. Critères : ni panique, ni fuite de borne, ni lenteur (une seconde au
plus par entrée). Une heure par cible avant la clôture de 14e, graines prises dans les essais.
`cargo-fuzz` est présent sur la machine ; aucune campagne n'a été lancée pour ce plan.

### 11.5. Intégration continue

Essais, `clippy` et propriétés à chaque demande ; aucun appel à Internet. Ajouter le fuzzing des
crates de format à un travail hebdomadaire (aujourd'hui seul `lyxal_crypto` en a un) : FA14.

---

## 12. Objectifs de performance

Mesurés à 14e, en version optimisée, sur la machine des lots précédents ; écarts écrits au
`README.md`. Ce sont des objectifs, pas des mesures.

| Mesure | Objectif (p95) |
| :--- | -: |
| Lecture et projection d'un événement de 2 Kio | ≤ 100 µs |
| Lecture d'un fichier de 1 Mio | ≤ 20 ms |
| Import de 10 000 événements (20 Mio), lecture et découpage | ≤ 2 s |
| Édition d'une ligne dans un texte de 10 Kio | ≤ 50 µs |
| Un mois d'une série hebdomadaire | ≤ 50 µs |
| Un mois d'une série quotidienne commencée 30 ans plus tôt | ≤ 100 µs |
| 650 objets développés sur un mois (candidats mesurés dans un agenda de 20 000, plan d'ensemble §7) | ≤ 50 ms |
| Règle hostile (`SECONDLY`, `BYxxx` contradictoires), arrêt par le budget | ≤ 100 ms |
| `VTIMEZONE` propre, un an | ≤ 100 µs |
| Lecture d'une carte de 1 Kio ; avec photo de 500 Kio | ≤ 50 µs ; ≤ 5 ms |
| Lecture d'un `REPORT` XML de 5 000 adresses | ≤ 20 ms |
| Mémoire de l'arbre | ≤ 10 fois le texte |

---

## 13. Possibilités SurrealDB évaluées

Le lot n'a pas de base. Les essais sur `surreal` 3.3.4 sont au §7 du plan d'ensemble ; ce tableau
dit ce que chaque possibilité **exige des formats**, pour ne pas y revenir au lot 16.

| Possibilité | Décision (plan d'ensemble) | Ce que le lot 14 lui donne |
| :--- | :--- | :--- |
| Index composés | utilisés : deux index de bornes, combinés par le planificateur (22 ms pour un mois sur 20 000 objets) | `SeriesBounds`, jamais trop étroites ; « sans fin » rangé comme une date lointaine, pour rester dans l'index |
| Index uniques | utilisés | `uid` exact, sans normalisation |
| Tables de relation | partages ; participants internes au lot 18 ; groupes de contacts | adresses des participants extraites, sans casse ; `members` des cartes |
| Plein texte | complétion des contacts | nom affiché, organisation, adresses nettoyés |
| `LIVE` | modèle prévu pour | rien |
| `CHANGEFEED` | non retenu, essayé (portée table, pas de filtre, refusé à un utilisateur) | rien |
| Séquences | non retenues, essayées (un numéro plus grand visible avant un plus petit) | rien |
| Vues calculées, index `COUNT` | non retenus pour les compteurs | taille et nombre rendus |
| `HNSW` | non retenu | rien |
| Occurrences rangées une par une | non retenues | développement par fenêtre assez rapide pour s'en passer (§12) ; si l'objectif n'est pas tenu, la question revient au CTO |
| Champs calculés | `VALUE`, ETag | aucun : `RRULE` n'est pas calculable en SurrealQL sans dupliquer le moteur |
| `FLEXIBLE` | propriétés DAV inconnues | `XmlValue` sérialisable en objet borné |
| Objets imbriqués contre tables | texte dans une table à part (liste 2,5 fois plus rapide à 8 Ko) | texte et projection séparés dès la lecture |
| Événements, permissions, transactions, `REFERENCE` | utilisés aux lots 16 et suivants | rien |
| `DEFINE ACCESS` | non retenu | rien |

---

## 14. Risques, références à corriger, non vérifié

### 14.1. Risques

| Risque | Parade |
| :--- | :--- |
| Avance directe fausse sur une règle rare | propriété 4, exemples de la RFC, oracle ; repli sur l'énumération pour les combinaisons non prouvées |
| Budget trop serré : une vraie série coupée | calé à 14b sur le corpus ; coupure signalée, jamais tue |
| Budget trop large : nœud ralenti | enveloppe par requête, calcul hors de la boucle asynchrone |
| `VTIMEZONE` propres mal formés | bornes, puis fuseau par défaut signalé |
| Tolérance trop grande : fichier illisible ailleurs | on rend ce qu'on a reçu ; les productions du serveur sont strictes |
| Tolérance trop faible : un téléphone boucle sur un refus | corpus, exports réels, liste des refus courte (§5.1) |
| Code porté qui diverge de la source | commit figé (P14), registre par fichier |
| Taille du lot | cinq demandes, 14c et 14d en parallèle |

### 14.2. Références à corriger pendant le lot

* `README.md` et `ROADMAP.md` du crate : XML borné au lot 14, état du crate, fonctions livrées.
* `SOURCES.md` §3 : une ligne par fichier porté.
* `.agents/AGENTS.md` §6 : « à créer » retiré ; `ROADMAP_NOYAU.md` : ligne du rang 4.
* `implementation_plan.md` racine : taille du lot 14.
* `deny.toml` : exception décommentée ; `docs/14-roadmap/ROADMAP_NOYAU.md` : ordre si AG1 est validé.

### 14.3. Non vérifié

* Rien n'a été compilé : dépendances, édition 2021, tailles et objectifs viennent de la lecture.
* L'absence de borne dans l'analyseur de `calcard` est un constat de lecture, pas un essai.
* Aucun export réel n'a été lu ; les cas du §11.2 viennent de code, d'essais et de journaux de
  changements publics.
* Comportement actuel d'iOS et de macOS devant une carte convertie ou un `VTIMEZONE` réduit :
  inconnu.
* `python-dateutil` comme oracle : essayé à 14b (relevés au `README.md`).

---

## 15. Décisions — validées par le CTO le 2026-12-25 (délégation), recommandations telles quelles

| N° | Question | Recommandation |
| :- | :--- | :--- |
| **FA1** | Portage de `calcard` ou dépendance à une bibliothèque publiée | portage du sous-ensemble du §3.1 (P5 le prévoit) ; ni JSCalendar, ni JSContact, ni `rkyv` |
| **FA2** | XML borné dès le lot 14 | oui, au 14d ; la grammaire DAV reste au lot 15 |
| **FA3** | Fidélité | texte source gardé, édition ligne à ligne ; jamais de réécriture d'un texte reçu |
| **FA4** | Tolérance | liste courte de refus (§5.1), tout le reste accepté et signalé |
| **FA5** | Fenêtre et budget par requête | oui, avec les valeurs du §6, calées à 14b |
| **FA6** | Fuseau IANA contre `VTIMEZONE` du fichier | IANA l'emporte ; écart signalé |
| **FA7** | Plusieurs `RRULE` | union, quatre au plus |
| **FA8** | `EXRULE` | appliqué : l'ignorer ferait réapparaître des dates supprimées |
| **FA9** | `RSCALE` non grégorien | non développé, début affiché, signalé |
| **FA10** | vCard écrits | 3.0 et 4.0 ; 2.1 lu seulement |
| **FA11** | Taille maximale | 1 Mio par objet et par carte |
| **FA12** | Oracle `python-dateutil`, hors CI et hors dépôt | oui |
| **FA13** | Sources figées ajoutées (P14) : `sabre-io/vobject` `07b55f4` (essais), CalDAVTester `bed21e5` (corpus, non versé), `python-caldav` `3f75271` (liste des écarts, lecture seule) | oui |
| **FA14** | Fuzzing hebdomadaire des crates de format en CI | oui, après 14e |
| **FA15** | Taille du lot portée à XL au programme | oui ; sinon couper le lot en deux (14 a, b, e puis 14 c, d) |

---

## 16. Checklist (§13 des standards)

* [x] Responsabilité : formats et protocole, sans base ; aucune dépendance circulaire.
* [x] `lyxal_core` lu, rien à réutiliser ni à dupliquer (§9.1).
* [x] SurrealQL : sans objet ; possibilités évaluées (§13).
* [x] Rust : aucun `panic!`, `unsafe` interdit, erreurs sans contenu.
* [x] Aucune erreur silencieuse : `Diagnostic`, `complete`, `Unknown`.
* [x] Aucune crate cryptographique, aucun HTTP.
* [x] Zéro dette : rien porté qui ne soit employé aux lots 15 à 19.
* [x] Provenance et licence par fichier.
* [x] Décisions FA1 à FA15 validées par le CTO le 2026-12-25 (délégation).

---

## 17. Sous-lot 14a : décisions hors plan, validées par le CTO le 2026-12-25 (délégation)

| N° | Sujet | Choix fait |
| :- | :--- | :--- |
| **HA1** | Bornes ajoutées à `Limits` | `max_text_line_bytes` (les 64 Kio du §6, hors valeur binaire) et `max_total_values` (paramètres et valeurs de tout le texte : 200 000 par objet, 2 000 000 par import), sans laquelle un texte fait de virgules coûte beaucoup plus que sa taille |
| **HA2** | Import : composants | 200 000 (le §6 n'en donne que pour un objet) |
| **HA3** | Édition | `Calendar::apply` rend l'agenda relu, au lieu de `Source::apply` qui rend un texte : le résultat ne peut pas être oublié sans relecture. Se cumulent sur une ligne : plusieurs paramètres, plusieurs ajouts. Tout autre chevauchement : `EditOverlap` |
| **HA4** | Découpage d'un import | `split_by_uid` ne rend pas d'erreur et n'écrit rien ; `UidGroup::render` écrit un objet à la fois, dans ses bornes : un grand `VTIMEZONE` commun à 10 000 objets n'est jamais recopié 10 000 fois en mémoire. `METHOD` retiré, fuseaux nommés gardés, premier des `VTIMEZONE` contradictoires retenu et signalé, un groupe par composant sans `UID` |
| **HA5** | Types livrés | seulement ce que 14a emploie : `Budget`, `SeriesBounds`, les variantes `NotVcard`, `Xml` et les diagnostics de fuseaux, de règles et de cartes arrivent avec leur sous-lot. Ajoutés : diagnostics `EmptyLine`, `InvalidValue`, `MissingUid`, `ConflictingTimeZones` ; erreurs `EditOverlap`, `Unwritable` |
| **HA6** | Code réécrit plutôt que porté | seule la table des noms est portée ; lecture, valeurs et écriture suivent `calcard` comme modèle : ses jetons ne donnent pas la position des lignes et ne portent pas de bornes. Environ 3 600 lignes au lieu de 5 200, essais internes compris. `smallvec`, `ahash`, `encodify` et `encoding_rs` ne sont pas employés |
| **HA7** | Confidentialité d'une série | la plus restrictive du maître et des exceptions ; valeur inconnue = `PRIVATE` |
| **HA8** | Série transparente | seulement si toutes ses occurrences écrites le sont ; une tâche ou une note l'est toujours |
| **HA9** | Marque d'ordre d'octets | ignorée à la lecture, gardée dans le texte source (rendu à l'octet près) |
| **HA10** | Agenda qui ne contient qu'un `VTIMEZONE` | lu, puis refusé par `check_resource` ; seul un agenda vide est refusé à la lecture |
| **HA11** | Repli placé au milieu d'un caractère (RFC 5545 §3.1) | validée par délégation : le repli est déplacé juste après le caractère, avant toute autre lecture, et signalé une fois (`FoldInsideCharacter`) ; un caractère coupé plusieurs fois garde un seul repli ; tous les autres octets sont inchangés. Ce qui reste invalide est refusé au dépôt, remplacé à l'import |

**Objectifs du §12 mesurés à 14a** : tenus, sauf l'édition d'une ligne dans 10 Kio (76 µs pour 50 µs
visés, relecture comprise).

**Laissé** : à 14b, tout ce qui interprète un `TZID` ou une règle (dont les cas du §11.2 sur les
fuseaux, `DTSTART` hors de la règle, l'heure d'été, les séries anciennes) et `bounds` dans la
projection ; à 14e, les essais transposés de `sabre-io/vobject` et une heure de fuzzing par cible.

---

## 18. Sous-lot 14b : décisions hors plan, validées par le CTO le 2026-12-25 (délégation)

| N° | Sujet | Choix fait |
| :- | :--- | :--- |
| **HB1** | Moteur des règles écrit, non porté | `datecalc` (2 278 lignes) reste le modèle ; un moteur court calcule directement les dates du n-ième intervalle. L'avance directe est donc la même opération que l'énumération, pour toutes les combinaisons sauf `COUNT`, compté depuis le début. Prouvé par la propriété 4 (1 100 000 séries) |
| **HB2** | Budget donné aussi à `resolve` | un `VTIMEZONE` propre est calculé une fois, de 1900 à 2200, sur le budget de la requête, et non fenêtre par fenêtre ; au-delà de 4 096 changements, le fuseau est inconnu |
| **HB3** | Noms préfixés | tout préfixe `/registre/…/Zone/Ville` est accepté, et non une liste ; `(UTC+01:00) nom` aussi |
| **HB4** | `BYWEEKNO` sans `BYDAY` | jour de la semaine du début (RFC 5545 §3.3.10), là où Stalwart et `dateutil` rendent la semaine entière |
| **HB5** | Règles permises mais inhabituelles | parties que la norme interdit ensemble : lues comme des filtres et signalées (`UnusualRule`) ; rang de `BYDAY` hors d'un mois ou d'une année ignoré ; seconde 60 lue 59 ; `SKIP` respecté. Règle horaire d'une date sans heure : ignorée (`InvalidRule`) |
| **HB6** | Règles horaires et plus courtes | avancent en heure d'horloge ; deux heures sautées qui tombent au même instant ne font qu'une occurrence |
| **HB7** | `UNTIL` en UTC d'une série sans fuseau | comparé à l'heure d'horloge : sinon la fin dépendrait du lecteur et sortirait des bornes |
| **HB8** | Fuseau inconnu et bornes | bornes élargies de deux jours, série calculée comme sans fuseau : justes quel que soit le fuseau de l'agenda. Dates avec fuseau : deux heures de marge |
| **HB9** | Identité d'une occurrence | `Occurrence::recurrence_id` est un `ZonedMoment` ; pas de type `InstanceId`. Une heure sautée est rendue normalisée (03:30) ; les autres dates de la série gardent l'heure écrite. Sans fuseau, la date d'origine garde l'heure écrite, pour ne pas dépendre du lecteur |
| **HB10** | Durées | `DTEND` : temps écoulé (RFC 5545 §3.8.5.3) ; `DURATION` : jours d'horloge et heures exactes. Journée entière finissant le jour même : un jour, signalé |
| **HB11** | Diagnostics ajoutés | `MissingStart` (aucune occurrence, recouvrement inconnu, bornes extrêmes), `InvalidRule`, `UnusualRule` |
| **HB12** | Plus de quatre règles | les quatre premières, `complete` faux, série dite sans fin |
| **HB13** | `overlaps` | tables de la RFC 4791 §9.9, y compris `COMPLETED` et `CREATED` d'une tâche et les périodes d'un `VFREEBUSY` |
| **HB14** | Alarmes | date fixe : une seule sonnerie pour la série ; `REPEAT` exige une `DURATION` positive ; 3 000 au plus ; occurrences annulées et alarmes acquittées laissées à l'appelant |
| **HB15** | `VTIMEZONE` écrit | 60 ans pour une série sans fin ; règle annuelle seulement si le moteur la vérifie, dates (`RDATE`) sinon ; toujours un `STANDARD` |
| **HB16** | Exception dont la date est aussi dans `EXDATE` | rendue : l'exception est écrite, elle l'emporte |
| **HB17** | Licence de la table de Windows | données CLDR sous `Unicode-3.0` : texte ajouté à `LICENSES/`, mention au registre |

**Objectifs du §12 mesurés à 14b** : tous tenus (relevés au `README.md`). Budget gardé à 2 000 000
d'unités : une requête hostile l'épuise en 36 ms, tout le corpus y tient sans difficulté.

**Laissé à 14e** : essais transposés de `sabre-io/vobject`, une heure de fuzzing par cible, exports
réels (P11).

## 19. Sous-lot 14c : décisions hors plan, validées par le CTO le 2026-12-26 (délégation)

| N° | Point | Choix fait |
| :- | :--- | :--- |
| **HC1** | Contrat du §7 | `render` rend un texte (`Cow<str>`, emprunté quand rien n'est converti) ; `emails` porte des `Address`, comme `organizer` d'un agenda ; `Address` est à la racine du crate. Ajoutés : `parse_vcards_import`, `Vcard::apply`, `Entry::to_line`, `write_vcard`, `Vcard::label` |
| **HC2** | Diagnostics | ajoutés : `UnknownVersion`, `MissingDisplayName`, `GuessedCharset`, `CharsetConverted` ; `YearlessDateConverted` retiré : la conversion ne perd rien |
| **HC3** | `VERSION` absente ou inconnue | lue comme une 3.0, signalée ; demandée en 3.0, elle est rendue telle que reçue, donc sans `VERSION` |
| **HC4** | Fichier de plusieurs cartes | chaque carte a son texte, de `BEGIN` à `END` ; ce qui est entre deux cartes est signalé et n'appartient à aucune. Une carte seule garde tout le texte |
| **HC5** | Accent circonflexe (RFC 6868) | décodé et écrit en 4.0 seulement : la norme ne complète que la RFC 6350. En 3.0, un guillemet devient une apostrophe et un saut de ligne une espace dans un **paramètre** : seule perte connue d'une conversion |
| **HC6** | QUOTED-PRINTABLE sans `CHARSET` | UTF-8 si les octets en sont, sinon Windows-1252, comme Stalwart ; signalé. Les fichiers en UTF-16 ne sont pas lus |
| **HC7** | Coupures de la 2.1 | base64 sans repli accepté jusqu'à une ligne vide ou une autre propriété ; `=` final suivi d'une ligne avec ou sans repli |
| **HC8** | `AGENT` de la 2.1 | la carte imbriquée est gardée en texte ; ni lue, ni comptée comme un contact |
| **HC9** | Édition | refusée (`Unwritable`) pour une 2.1 ou une carte aux valeurs non repliées : elle se convertit d'abord |
| **HC10** | `FN` ou `N` absent d'une carte convertie | `FN` ajouté depuis le nom de la projection s'il n'est pas vide ; `N:;;;;` ajouté en 3.0, qui l'exige |
| **HC11** | `KIND` | `org` ↔ `X-ABShowAs:COMPANY` (comme sabre) ; les autres sortes ↔ `X-ADDRESSBOOKSERVER-KIND`. Si la carte a déjà les deux formes, aucune n'est touchée |
| **HC12** | `ANNIVERSARY` | en 3.0 : `X-ANNIVERSARY` et `X-ABDATE` avec son libellé, comme sabre. Au retour, une seule ; une seconde date différente reste telle quelle |
| **HC13** | `RELATED` | en texte seulement, et pour quatre relations (époux, enfant, parent, ami) ↔ `X-ABRELATEDNAMES` avec libellé ; les autres libellés d'Apple restent des groupes |
| **HC14** | `GENDER` ↔ `X-GENDER` | seulement si la valeur a la forme de la norme (`M`, `F`, `O`, `N`, `U` ou rien, puis un texte) |
| **HC15** | `IMPP` | inchangé, contre le §7 : la RFC 4770 le définit pour la 3.0 |
| **HC16** | `LABEL` de la 3.0 ↔ paramètre `LABEL` d'`ADR` | seulement si l'étiquette suit son adresse, avec le même groupe et les mêmes `TYPE` |
| **HC17** | `NAME`, `MAILER`, `CLASS`, `AGENT`, `SORT-STRING`, `PREF` autre que 1, dates incomplètes en 3.0 | copiés tels quels, là où sabre les retire : la carte convertie n'est alors pas strictement conforme, mais rien n'est perdu |
| **HC18** | Type des photos | liste réduite aux formats courants ; un type sans nom court s'écrit en entier (`TYPE=image/x-truc`), un type inconnu en `application/octet-stream` |
| **HC19** | Nom affiché | `FN`, sinon civilité, prénom, autres prénoms, nom et suffixe de `N`, sinon organisation, adresse, numéro ; vide s'il n'y a rien |

**Objectifs du §12 mesurés à 14c** : tenus (relevés au `README.md`).

**Laissé à 14e** : exports réels (P11), et l'effet sur un téléphone des propriétés gardées par HC17.

---

## 20. Sous-lot 14d : décisions hors plan, validées par le CTO le 2026-12-26 (délégation)

| Réf. | Sujet | Décision |
| :- | :--- | :--- |
| **HD1** | `read_value` | reçoit le `XmlStart` que `next` vient de rendre : l'appelant n'apprend qu'une propriété est inconnue qu'après avoir lu son nom |
| **HD2** | `XmlStart` | sans durée de vie : les noms sont résolus et les valeurs déjà décodées |
| **HD3** | `XmlValue` | arbre (éléments et textes, dans l'ordre) ; se range en texte par `XmlWriter::fragment`. `xml:lang` d'un parent y est recopié (RFC 4918 §4.3) |
| **HD4** | Espaces de noms | résolus par le crate, pas par `quick-xml` : deux attributs de même nom sous deux préfixes sont reconnus, et le nombre d'espaces est borné |
| **HD5** | Bornes ajoutées | 64 espaces de noms déclarés à la fois, 1 Kio par adresse d'espace, 100 octets par langue : recopiés ou comparés à chaque élément, ils rendraient un petit document coûteux |
| **HD6** | Texte | rendu en un seul morceau entre deux balises, espaces compris ; la grammaire du lot 15 écarte les blancs |
| **HD7** | Contrôles que `quick-xml` ne fait pas | caractères interdits, espace entre deux attributs, `]]>` et `--`, nom d'une instruction de traitement, grammaire de la déclaration XML, seconde marque d'ordre des octets : tous refusés (RFC 4918 §8.2 : corps mal formé, 400) |
| **HD8** | `US-ASCII` annoncé | accepté, car contenu dans l'UTF-8 ; le contenu reste lu en UTF-8 |
| **HD9** | Version `1.1` annoncée | lue comme 1.0 (XML 1.0 §2.8) |
| **HD10** | Erreurs | `XmlError` : raison et ligne. Le lecteur la rend directement, sans variante de `DavFormatError` : personne ne l'emploierait |
| **HD11** | Écrivain | refuse un nom invalide, un attribut répété, une balise en trop ou laissée ouverte. Une adresse d'espace inconnue est déclarée sur l'élément qui l'emploie |

**Objectifs du §12 mesurés à 14d** : `REPORT` de 5 000 adresses tenu (2 à 7 ms pour 20). Mémoire
d'un arbre : 8 fois le texte pour ce `REPORT`. **Objectif de 10 fois non tenu** pour un document
hostile fait d'attributs ou d'éléments vides (21 et 24 fois) : 20 Mio au plus par requête mesurés.
