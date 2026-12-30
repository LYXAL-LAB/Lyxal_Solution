# `lyxal_dav` — provenance des sources

Registre de provenance exigé par les décisions F4 et P2 du programme courrier, agendas et
contacts. **Règle : tout élément porté d'un projet extérieur est inscrit ici** — fichier ou
dossier de Lyxal, projet d'origine, commit, licence, chemin d'origine — dans le même changement
que le code. Un élément absent de ce registre ne doit pas exister dans le crate.

## 1. Sources figées (décision C2)

Les sources ne sont pas versées dans le dépôt. `scripts/sources/fetch_sources.sh` les clone dans
`.sources/<nom>/` (dossier ignoré par Git), vérifie le commit reçu et n'exécute rien de ce
qu'il récupère. Changer de commit est un changement comme un autre : plan, registre mis à jour,
validation du CTO (décision P14).

| Nom local | Projet | Adresse | Commit figé | Licence | Usage pour ce crate |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `stalwart` | Stalwart 1.1.1 | <https://github.com/stalwartlabs/stalwart> | `3adead91f3c87e7415b58c9ed8e6ec05a5dda521` | `AGPL-3.0-only OR LicenseRef-SEL` (option AGPL retenue) | Source principale : `crates/dav-proto`, `crates/dav/src/common`, `crates/dav/src/principal`, `crates/calcard` |
| `rustical` | RustiCal 0.19.1 | <https://github.com/lennart-k/rustical> | `0698bb6b89b51207652eb60973a86364c3446ecb` | `AGPL-3.0-or-later` | Complément : `crates/dav`, `crates/xml` |
| `caldavtester` | CalDAVTester | <https://github.com/apple/ccs-caldavtester> | `bed21e5924275552c1561febc8203a9f194cf737` | Apache-2.0 | Corpus d'essai lu à la demande par `tests/ical_corpus.rs`, `tests/vcard_corpus.rs` et `tests/webdav_corpus.rs`, jamais versé (décision FA13) |
| `sabre_dav` | sabre/dav | <https://github.com/sabre-io/dav> | `be1d58d6bce7ca33313b02909f9088c93c35db02` | BSD-3-Clause (`LICENSES/BSD-3-Clause-sabre_dav.txt`) | Cas d'essai (`tests/webdav_*.rs`) et comportements comparés ; aucun code repris |
| `vobject` | sabre/vobject 4 | <https://github.com/sabre-io/vobject> | `07b55f458a4a2b4490766e666c07231d9d717bff` | BSD-3-Clause (`LICENSES/BSD-3-Clause-vobject.txt`) | Comportements attendus de `tests/vobject.rs` (décision FA13) ; aucun code repris |

## 2. Code propriétaire de Stalwart : jamais utilisé (décisions F5 et C3)

Seule la copie de travail triée par `scripts/sources/strip_sel.py` sert de source. Le rapport
complet (tous les crates, fichiers supprimés, vérification, contrôle croisé avec le script de
l'éditeur) est dans [`crates/lyxal_mail/SOURCES.md`](../lyxal_mail/SOURCES.md). Résultat pour les
crates de Stalwart qui alimentent ce crate (commit `3adead9`, tri du 18 novembre 2026) :

| Crate Stalwart | Fichiers supprimés (`LicenseRef-SEL` seule) | Lignes de ces fichiers | Fichiers avec extraits | Extraits retirés | Lignes d'extraits retirées | Fichiers `.rs` après tri | Lignes `.rs` après tri | Usage prévu dans Lyxal |
| :--- | -: | -: | -: | -: | -: | -: | -: | :--- |
| `dav-proto` | 0 | 0 | 0 | 0 | 0 | 28 | 8 894 | `lyxal_dav` |
| `dav` | 0 | 0 | 8 | 23 | 245 | 49 | 21 866 | `lyxal_dav`, `lyxal_calendar`, `lyxal_contacts` |
| `calcard` | 0 | 0 | 0 | 0 | 0 | 74 | 43 166 | `lyxal_dav` |
| `groupware` | 0 | 0 | 2 | 3 | 37 | 49 | 25 938 | `lyxal_calendar`, `lyxal_contacts` |
| **Total** | **0** | **0** | **10** | **26** | **282** | **200** | **99 864** | |

Les parties DAV de Stalwart ne contiennent **aucun fichier** entièrement propriétaire. Les
extraits retirés portent sur les organisations multiples (`tenant`) et leurs quotas :

* `crates/dav/src/request.rs` : 1 extrait(s), 9 ligne(s)
* `crates/dav/src/calendar/update.rs` : 3 extrait(s), 29 ligne(s)
* `crates/dav/src/card/update.rs` : 3 extrait(s), 30 ligne(s)
* `crates/dav/src/common/acl.rs` : 2 extrait(s), 50 ligne(s)
* `crates/dav/src/common/dead/containers.rs` : 8 extrait(s), 60 ligne(s)
* `crates/dav/src/common/propfind/mod.rs` : 2 extrait(s), 27 ligne(s)
* `crates/dav/src/file/update.rs` : 2 extrait(s), 22 ligne(s)
* `crates/dav/src/principal/propsearch.rs` : 2 extrait(s), 18 ligne(s)
* `crates/groupware/src/calendar/itip.rs` : 2 extrait(s), 29 ligne(s)
* `crates/groupware/src/calendar/storage.rs` : 1 extrait(s), 8 ligne(s)

Dans `crates/dav`, les extraits se répartissent ainsi entre les futurs crates : socle
(`request.rs`, `common/`, `principal/` : 15 extraits) pour `lyxal_dav` ; `calendar/` (3) pour
`lyxal_calendar` ; `card/` (3) pour `lyxal_contacts` ; `file/` (2), hors programme.

## 3. Éléments portés

Fichiers absents de ce tableau : écrits pour Lyxal. Chaque lot ajoute ses lignes.

| Élément de Lyxal (fichier ou dossier) | Projet | Commit | Licence | Chemin d'origine | Nature (porté / modèle) | Lot |
| :--- | :--- | :--- | :--- | :--- | :--- | :- |
| `src/ical/names.rs` | Stalwart | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL` (AGPL) | `crates/calcard/src/icalendar/mod.rs`, `types.rs` | porté : noms des composants, propriétés et types, type et séparateur par défaut | 14a |
| `src/ical/value.rs` | Stalwart | `3adead9` | idem | `crates/calcard/src/common/parser.rs`, `crates/calcard/src/icalendar/parser.rs`, `writer.rs` | modèle : lecture et écriture des valeurs | 14a |
| `src/ical/model.rs`, `src/ical/parse.rs` | Stalwart | `3adead9` | idem | `crates/calcard/src/icalendar/mod.rs`, `parser.rs` | modèle : composants à plat, lecture | 14a |
| `src/text/head.rs` | Stalwart | `3adead9` | idem | `crates/calcard/src/common/tokenizer.rs` | modèle : guillemets et accent circonflexe des paramètres | 14a |
| `src/text/write.rs` | Stalwart | `3adead9` | idem | `crates/calcard/src/common/writer.rs` | modèle : repli des lignes | 14a |
| `src/tz/names.rs` | Stalwart, données d'Unicode (CLDR `windowsZones`) et numéros `CdoTimeZoneId` d'Exchange | `3adead9` | idem ; données CLDR sous `Unicode-3.0` (`LICENSES/Unicode-3.0.txt`) | `crates/calcard/src/common/timezone.rs` | porté : 303 noms et 75 numéros de fuseaux | 14b |
| `src/tz/resolve.rs`, `src/tz/custom.rs` | Stalwart | `3adead9` | idem | `crates/calcard/src/common/timezone.rs`, `crates/calcard/src/icalendar/timezone.rs` | modèle : ordre des recherches d'un `TZID`, fuseau propre | 14b |
| `src/recur/` | Stalwart | `3adead9` | idem | `crates/calcard/src/icalendar/dates.rs`, `crates/calcard/src/datecalc/` | modèle : maîtres, exceptions, `RANGE=THISANDFUTURE` ; le calcul des règles est écrit pour Lyxal | 14b |
| `src/vcard/names.rs` | Stalwart | `3adead9` | idem | `crates/calcard/src/vcard/types.rs` | porté : noms des propriétés et types par défaut ; types de la 3.0 et noms d'Apple ajoutés | 14c |
| `src/vcard/media.rs` | Stalwart | `3adead9` | idem | `crates/calcard/src/vcard/media_type.rs` | porté : noms courts des types de fichiers | 14c |
| `src/vcard/parse.rs` | Stalwart | `3adead9` | idem | `crates/calcard/src/vcard/parser.rs` | modèle : paramètres sans nom, base64 et QUOTED-PRINTABLE sans repli | 14c |
| `src/vcard/encoding.rs` | Stalwart | `3adead9` | idem | `crates/calcard/src/common/decode.rs` | modèle : jeu de caractères supposé | 14c |
| `src/xml/read.rs` | Stalwart | `3adead9` | idem | `crates/dav-proto/src/parser/tokenizer.rs`, `mod.rs` | modèle : découpage par `quick-xml`, noms résolus par espace ; bornes, refus et espaces de noms écrits pour Lyxal | 14d |
| `src/xml/value.rs` | Stalwart | `3adead9` | idem | `crates/dav-proto/src/parser/value.rs` | modèle : valeur d'une propriété inconnue, langue héritée | 14d |
| `tests/fixtures/vobject/rules.txt` | sabre/vobject | `07b55f4` | BSD-3-Clause | `tests/VObject/Recur/RRuleIteratorTest.php` | porté : règles, débuts et dates attendues, remis en une ligne par cas | 14e |
| `tests/itip.rs` | sabre/vobject | `07b55f4` | BSD-3-Clause | `tests/VObject/ITip/` | modèle : cas attendus, code et écarts écrits pour Lyxal | 18a |
| `src/itip/` | Stalwart, sabre/vobject | `3adead9`, `07b55f4` | — | `crates/groupware/src/scheduling/`, `lib/ITip/Broker.php` | comportements comparés à la lecture, sans copie | 18a |
| `tests/vobject.rs` | sabre/vobject | `07b55f4` | BSD-3-Clause | `tests/VObject/` : `Recur/EventIterator/`, `Component/`, `Parser/`, `Splitter/`, `TimeZoneUtilTest.php`, `VCardConverterTest.php`, essais d'anomalies (`Issue*Test.php`…) | modèle : cas et résultats attendus, code écrit pour Lyxal | 14e |
| `src/webdav/grammar.rs`, `request.rs`, `report.rs` | Stalwart | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL` (AGPL) | `crates/dav-proto/src/parser/mod.rs`, `requests/propfind.rs`, `propertyupdate.rs`, `mkcol.rs`, `report.rs` | modèle : lecture d'un corps élément par élément ; bornes et refus écrits pour Lyxal | 15a |
| `src/webdav/response.rs` | Stalwart | `3adead9` | idem | `crates/dav-proto/src/responses/multistatus.rs`, `propstat.rs`, `error.rs` | modèle : forme des réponses ; écriture au fur et à mesure | 15a |
| `tests/webdav_headers.rs`, `tests/webdav_requests.rs` | sabre/dav | `be1d58d` | BSD-3-Clause | `tests/Sabre/DAV/GetIfConditionsTest.php`, `ServerPreconditionsTest.php`, `HTTPPreferParsingTest.php`, `Xml/Request/` ; `tests/Sabre/DAVACL/` | modèle : cas et résultats attendus, code écrit pour Lyxal | 15a |
| `tests/engine_sabre.rs`, `tests/engine_rules.rs` | sabre/dav | `be1d58d` | BSD-3-Clause | `tests/Sabre/DAV/ServerPreconditionsTest.php`, `ServerMKCOLTest.php`, `Sync/PluginTest.php` ; `tests/Sabre/DAVACL/ExpandPropertiesTest.php`, `PrincipalPropertySearchTest.php` | modèle : cas et résultats attendus, code écrit pour Lyxal | 15c |

La conversion entre versions (`src/vcard/convert.rs`) est écrite d'après les RFC 6350 et 2426. Ses
équivalences ont été comparées, à la lecture et sans copie, à `sabre/vobject` (`VCardConverter.php`,
BSD-3-Clause), à Evolution (`e-vcard.c`, LGPL) et à ez-vcard.

La conversion en JSContact (`src/jscontact/`, `src/json/`) est écrite d'après les RFC 9553, 9554 et 9555,
dont les exemples sont dans `tests/jscontact/rfc9555.rs`. Comparée à la lecture, sans copie, à Stalwart
(`crates/calcard/src/jscontact/`, commit `3adead9`). Écarts voulus :

| Sujet | Stalwart | Ici |
| :--- | :--- | :--- |
| Écriture | carte entière reconstruite | seules les lignes touchées |
| Contrôle du texte produit | aucune relecture | relu, refusé s'il ne redit pas l'objet |
| Clé d'un élément sans `PROP-ID` | son rang (`k1`, `k2`…) | tirée du contenu : une insertion ne la change pas |
| Traduction d'une propriété | la première langue du nom seulement | chaque langue |
| Étiquette d'Apple | rendue telle quelle (`_$!<Mobile>!$_`) | sans son habillage |

La lecture en JSCalendar (`src/jscalendar/`) est écrite d'après `draft-ietf-calext-jscalendarbis-25` et
`draft-ietf-calext-jscalendar-icalendar-33`, dont les exemples sont dans `tests/jscalendar/draft33.rs`, et
la RFC 7265 (jCal). Les dates viennent de `src/recur/`.

`src/civil.rs` suit les algorithmes de calendrier publiés par Howard Hinnant (domaine public), écrits
ici en Rust. La base IANA vient de `jiff-tzdb` (domaine public). `python-dateutil` (BSD-3-Clause ou
Apache-2.0) sert d'oracle hors du dépôt : aucun code n'en est repris.

L'écrivain et les noms XML (`src/xml/write.rs`, `src/xml/names.rs`) sont écrits d'après XML 1.0
(5ᵉ édition) et Namespaces in XML 1.0. La suite de conformité du W3C et expat ont servi de
comparaison, hors du dépôt.

`calcard` n'a aucun essai dans le dépôt figé de Stalwart : rien n'en a été transposé.

Les fichiers `tests/fixtures/ical/*.ics` et `tests/fixtures/vcard/*.vcf` sont écrits pour Lyxal : ils imitent la forme des
fichiers d'Apple, d'Android, d'Outlook, d'Exchange, de Google et d'Evolution, avec des noms fictifs
(`example.org`).

« Porté » : code repris et adapté. « Modèle » : fonctionnement repris, code réécrit. Les
mentions de droit d'auteur et de licence des fichiers portés sont conservées dans les fichiers.
