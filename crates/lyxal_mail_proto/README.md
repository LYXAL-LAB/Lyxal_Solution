# `lyxal_mail_proto` — syntaxes du courrier

**État : lot 10 du programme courrier réalisé (interprète Sieve, syntaxe ManageSieve,
conformité Pigeonhole ; lot 9 réalisé) ; lot 7a réalisé (lecture des rapports DMARC et TLS
reçus) ; sous-lot 7b réalisé (syntaxe des politiques MTA-STS) ; sous-lot 7c réalisé (écriture des
rapports émis, découverte TLS-RPT) ; sous-lot 7f réalisé (paramètre et annonce `REQUIRETLS`) ;
lot 7 réalisé (conformité : cas de Mox transposés, § « Conformité du lot 7 ») ; lot 11 réalisé
(moteur d'analyse anti-spam, classifieur, conformité sur corpus) ; sous-lots 12b à 12e réalisés (syntaxe
JMAP).** Crate Rust membre du workspace,
sous licence `AGPL-3.0-only`. Il contient quatorze modules : `mime`, la lecture d'un
message (lot 4) ; `smtp`, la syntaxe SMTP côté serveur (lot 5, `AUTH` au lot 6) et côté client
(lot 6) ; `dsn`, l'écriture et la lecture des avis de non-remise (lot 6) ; `imap`, la syntaxe
IMAP4rev2 et IMAP4rev1 côté serveur, portée de Stalwart `imap-proto` (lot 8) ; `sasl`, la
lecture SASL commune à `AUTH` de SMTP et à `AUTHENTICATE` d'IMAP (lot 8) ; `text`, les termes de
l'index plein texte (sous-lot 9b, pièces jointes au 9c) ; `extract`, le texte des pièces jointes
(PDF, Office Open XML, OpenDocument, EPUB, RTF), porté de Stalwart `text-extract` (sous-lot 9c) ;
`pop3`, la syntaxe POP3 côté serveur, portée de Stalwart `pop3` (sous-lot 9e) ; `sieve`,
l'interprète Sieve, porté de Stalwart `sieve` sans `unsafe` (sous-lot 10a) ; `managesieve`, la
syntaxe ManageSieve côté serveur, portée de Stalwart `managesieve` (sous-lot 10d) ; `report`, la
lecture des rapports DMARC agrégés et TLS SMTP reçus, portée de Stalwart `smtp-report` (sous-lot
7a), et l'écriture des rapports émis, écrite pour Lyxal (sous-lot 7c) ; `tls_policy`, la syntaxe
des politiques MTA-STS (sous-lot 7b) et la découverte TLS-RPT (sous-lot 7c) ; `spam`, l'analyse
anti-spam sans entrée-sortie, portée de Stalwart `spam-filter` avec le jeu de règles
`stalwartlabs/spam-filter` embarqué (sous-lot 11a) ; `jmap`, la syntaxe JMAP, écrite pour Lyxal
(sous-lot 12b). Les sessions
qui s'en servent sont `lyxal_mail::imap`, `lyxal_mail::pop3` et `lyxal_mail::managesieve`. Les
syntaxes des autres protocoles arrivent avec les lots qui les servent (voir
[`ROADMAP.md`](ROADMAP.md)).

Le programme courrier, agendas et contacts (architecture, 23 lots, décisions F1 à F5 et P1 à P15
du CTO) est décrit par `implementation_plan.md` à la racine du dépôt. Utilisé par le dépôt d'un
message de `lyxal_mail` (`MailIngest`), qui range enveloppe et structure en base, et par la
session SMTP entrante de `lyxal_mail` (`lyxal_mail::smtp`, lot 5) ; le client d'envoi
(`lyxal_mail::outbound`), le dépôt authentifié (`AUTH` des ports 587 et 465), les avis produits
(`DsnBuilder`) et les avis reçus sur les adresses de retour (`parse_dsn`, sous-lot 6f) de
`lyxal_mail` s'appuient sur la syntaxe du lot 6.

## Objet

Crate **Rust pur, sans base de données ni logique métier** (comme `lyxal_parsing`) : il lit les
langages du courrier et rend des types Lyxal, rien d'autre. Il n'écoute aucun port, n'ouvre
aucune session, ne touche pas à SurrealDB et ne décide d'aucune règle (accepter un destinataire,
ranger un message) : tout cela appartient à [`lyxal_mail`](../lyxal_mail/README.md). Pas de
`tokio`, pas de cryptographie, aucune clé lue ; les mots de passe lus par `AUTH` sont seulement
gardés dans des tampons effacés à leur libération (`zeroize`).

## Lecture MIME (`lyxal_mail_proto::mime`)

```rust
pub fn parse(raw: &[u8], limits: &MimeLimits) -> Result<ParsedMessage, MimeError>;
```

`ParsedMessage` porte ce dont IMAP (`ENVELOPE`, `BODYSTRUCTURE`) et JMAP ont besoin pour lister
un message sans ouvrir son fichier, et rien de plus (ni corps, ni texte des pièces jointes, ni
aperçu, décision M8) :

| Champ | Contenu |
| :--- | :--- |
| `envelope` | Valeur brute de `Date`, sujet décodé, adresses de `From`, `Sender`, `Reply-To`, `To`, `Cc`, `Bcc` (groupes compris), `Message-ID`, `In-Reply-To`, `References` (sans `<>`) |
| `structure` | Arbre des parties : type et sous-type en minuscules, paramètres, disposition, nom de fichier (RFC 2231 décodé), `Content-ID`, description, langues, emplacement, encodage de transfert, positions dans le message brut (`header_offset`, `body_offset`, `end_offset`), taille et nombre de lignes du corps transmis, pièce jointe ou non, réparation signalée (`malformed`) ; messages joints lus avec leur enveloppe |
| `thread` | `Message-ID` et ancêtres sans doublon, du plus proche au plus lointain (`In-Reply-To`, puis `References` de la fin vers le début) |
| `base_subject` | Sujet de base selon la seule règle de la RFC 5256 §2.1 (`mime::subject`, décision du CTO du 2026-12-03) : `Re:`, `Fw:`, `Fwd:` en casse indifférente, blocs `[…]` de tête, `(fwd)` final, enveloppes `[fwd: …]`, blancs ramenés à une espace ; essai `base_subject_follows_rfc_5256_section_2_1` |
| `reply` | Le sujet porte une marque de réponse ou de transfert : l'extraction a retiré un `(fwd)` final, un préfixe `Re:` / `Fw:` / `Fwd:` ou une enveloppe `[fwd: …]` (un bloc `[…]` retiré seul n'en est pas une ; RFC 5256 §2.1 et §4) : réunion des fils par le sujet de `THREAD=REFERENCES` (sous-lot 9d) |
| `sent_at` | Date de `Date` (`time::OffsetDateTime`), `None` si absente ou illisible ; `sent_offset()` : son décalage en minutes (de −1 439 à 1 439, `None` au-delà), gardé par `lyxal_mail` pour `SENTON` et `ENVELOPE` (sous-lot 9d) |
| `sort` | Clés de tri (`SortKeys`, sous-lot 9d) : partie locale en minuscules ASCII de la première adresse de `From`, `To`, `Cc` (RFC 5256 §3) ; nom affiché, sinon adresse, en minuscules, de la première adresse de `From` et `To` (`SORT=DISPLAY`, RFC 5957) ; 64 octets au plus, coupés à une limite de caractère ; première adresse : la première entrée du champ, comme la première adresse de l'`ENVELOPE` d'IMAP (début d'un groupe compris : son nom tient lieu de partie locale et de nom affiché ; boîte sans adresse : nom affiché seul ; route source obsolète ignorée ; sous-lot 9f, scripts `sort-addresses` et `sort-display-from` d'`imaptest`, comme Dovecot) |
| `has_attachment` | Au moins une pièce jointe : disposition `attachment`, message joint, ou nom de fichier sans disposition `inline` ; un `multipart` par sa seule disposition `attachment` (parties des messages joints exclues) |
| `is_report` | Partie racine `multipart/report` (avis de non-remise : pas de rapprochement de fil par le sujet) |

Sujet de base : écrit pour Lyxal dans `mime::subject` d'après la RFC 5256 §2.1 seule (décision
du CTO du 2026-12-03, question Q2 du lot 9), au lieu de `thread_name` de `mail-parser`, qui
retirait tout mot de quatre lettres au plus suivi de `:` (`Ad: x` → `x`) ; aucun préfixe d'une
autre langue (`AW:`, `SV:`) n'est retiré ; enveloppes `[fwd: …]` imbriquées ouvertes une à une
(étape 6 répétée). Groupes : un commentaire
seul dans un groupe nommé (`groupe: (texte) ;`), que `mail-parser` lit comme une boîte sans
adresse, est écarté (RFC 5322 §3.4 ; sous-lot 9f).

`parse` ne rejette presque rien : un message reçu se garde même mal formé (frontière absente,
partie coupée, type incomplet, date illisible). `MimeError` seulement pour un message vide, sans
aucun champ d'en-tête lisible, ou au-delà des limites ; `lyxal_mail` la traduit en
`MAIL_MESSAGE_MALFORMED`. Les erreurs ne contiennent aucune donnée du message.

`parse_deposit` (dépôt `APPEND` du titulaire, décision du CTO du 2026-12-03, question Q1 du
lot 9) accepte en plus un message sans aucun champ d'en-tête qui commence par une ligne vide :
enveloppe vide, une partie `text/plain` dont le corps suit cette ligne. Un texte sans ligne vide
de tête (`bonjour`) reste refusé (`MimeError::NoHeader`) : `mail-parser` ne le lit pas, et
l'index ne le pourrait pas. La réception SMTP et le dépôt des ports 587 et 465 gardent `parse`.

### Texte pour la recherche (`mime::search`, lot 8)

`SearchableMessage::parse` puis `header_contains(champ, texte)`, `body_contains(texte)`,
`text_contains(texte)` : critères `HEADER`, `BODY` et `TEXT` de `SEARCH` (RFC 9051 §6.4.4) quand
ils lisent le message lui-même (la session IMAP de `lyxal_mail` cherche l'enveloppe en base et
n'appelle ce module que pour les candidats, dans ses bornes). Sous-chaîne sans casse (minuscules
Unicode des deux côtés, texte cherché mis en forme par `normalize_needle`) ; en-têtes : valeur
brute dépliée et valeur décodée (mots RFC 2047) ; corps : texte décodé de chaque partie `text/*`
(encodage de transfert et jeu de caractères par `mail-parser`), messages joints compris, HTML
ramené au texte par `mail-parser` (balises, styles et scripts retirés, entités décodées ;
sous-lot 9c, comme l'index) ; pièces jointes binaires non lues ici (leur texte est servi par
l'index, champ `a`).
Rien n'est gardé ; `Debug` sans contenu.

### Limites

| Limite (`MimeLimits`) | Défaut | Effet |
| :--- | -: | :--- |
| `max_depth` | 20 | Profondeur de la structure (racine 0, +1 par partie de `multipart` et par message joint) |
| `max_parts` | 1 000 | Parties, messages joints compris (jusqu'à 65 535) |
| `max_addresses` | 1 000 | Adresses de l'enveloppe du message et de ses messages joints |

La taille du message est bornée par l'appelant (taille maximale et budget mémoire de
`lyxal_mail`). `mail-parser` lit le message en place sans décoder les corps ; seul le contenu
des messages joints encodés est décodé pour être lu.

### Comment `mail-parser` est utilisé

* Version **1.0.1** (Rust 1.98, décision du CTO du 21 novembre 2026), fonction `full_encoding`
  (jeux de caractères à plusieurs octets par `encoding_rs`) ; champs non utilisés ignorés.
* `mail-parser` 1.0 range parties et messages joints dans des tables plates et borne lui-même la
  profondeur, le nombre de parties et l'imbrication des messages joints encodés (trois niveaux ;
  au-delà, la partie reste une feuille marquée `malformed`). Il est réglé un cran au-dessus de
  `MimeLimits` : la partie de trop est lue, puis refusée par ce crate (`TooDeep`,
  `TooManyParts`).
* La projection en types Lyxal n'est pas récursive (pile explicite) : sa pile d'appel ne dépend
  pas de la profondeur du message, même sous `max_depth = 255`.
* **Messages joints encodés** (`message/rfc822` ou `message/global` en `base64` ou
  `quoted-printable`) : décodés et lus par `mail-parser` ; leurs parties n'ont pas de positions
  (`position: None`) : elles ne sont pas lisibles par plage dans le fichier.

## Termes de l'index plein texte (`lyxal_mail_proto::text`, lot 9, sous-lot 9b)

Un message devient un ensemble de **termes** (`MessageTerms::from_raw(raw, &TextLimits)`), le
texte normalisé d'un mot dans un **champ** ; `lyxal_mail` calcule le jeton opaque de chaque terme
avec la clé de recherche du compte (HMAC de `Term::hmac_input` : `champ ‖ 0x00 ‖ terme`). Ce
module ne lit aucune clé et ne calcule aucun jeton.

| Champ | Lettre | Contenu | Termes |
| :--- | :-: | :--- | :--- |
| `Subject` | `s` | sujet décodé | mots et préfixes (3 caractères et plus) |
| `From`, `To`, `Cc`, `Bcc` | `f`, `t`, `c`, `k` | noms, groupes, adresses entières et leurs mots | mots et préfixes |
| `Body` | `b` | texte des parties `text/*` (HTML ramené au texte par `mail-parser`) | mots et racines |
| `Attachment` | `a` | pièces jointes (sous-lot 9c) : nom de fichier, texte des documents lus par `extract`, parties texte et HTML, sujet et corps des messages joints | mots et racines |
| `Header` | `h` | autres en-têtes : `nom:mot` pour chaque mot de la valeur décodée | mots liés au nom |
| `Name` | `n` | nom de chaque en-tête présent | nom |
| `Any` | `x` | tout mot du message (en-têtes, noms d'en-têtes, corps) | mots et racines |

* **Mots** : frontières de mots Unicode (UAX #29, `unicode-segmentation`) ; un mot à ponctuation
  interne (`jean.dupont`, `l'été`, `12,50`) donne aussi ses morceaux ; chinois, japonais, coréen :
  bigrammes de caractères, sans dictionnaire ; 1 à 64 caractères.
* **Normalisation** : minuscules Unicode, NFKD, marques diacritiques retirées (`Été` → `ete`) ;
  les syllabes hangûl deviennent des jamos des deux côtés.
* **Langue et racines** : langue détectée par `whatlang` sur le début du texte (16 Kio), sinon
  `TextLimits::default_language` (langue principale de l'installation) ; racine Snowball par
  `rust-stemmers` (18 langues), rangée comme le terme `~<racine>`.
* **Bornes** : 1 Mio de texte lu par message, 200 000 termes ; au-delà, `truncated()`.
* **Critères** (`Criterion::new(kind, texte, langues)`) : conjonction de 1 à 32 groupes, chaque
  groupe une disjonction de termes : `Body` (forme et racines du mot dans `b` et `a`), `Text`
  (forme et racines dans `x`), `Prefix(champ)` (début de mot ; adresse d'un seul tenant cherchée
  par son début), `Header(nom)` (`h`, ou `n` pour un texte vide). `None` : critère que l'index ne
  sert pas (mot de moins de trois caractères pour un début de mot, plus de 32 mots, aucun mot).
  `MessageTerms::matches(&Criterion)` donne le même sens pour un message pas encore indexé.
* **Pièces jointes** (`text::attachments`, sous-lot 9c) : lues après les en-têtes et le corps, dans
  le même budget de texte (1 Mio) : un gros document ne chasse jamais le corps. Chacune donne les
  mots de son nom ; une partie texte son texte (RTF lu par `extract`), une partie HTML son texte,
  un document d'un format lu son texte par `extract` (langue détectée par pièce, racines dans
  `a`), un message joint son sujet, son corps et ses propres pièces. Bornes
  (`TextLimits::attachments`, `AttachmentLimits`) : 64 pièces lues (au-delà : non lues), bornes
  d'un document de `extract::Limits` (décompression partagée par tout le message : 256 Mio), 3 s
  depuis le début du découpage (`time`, ajout de Lyxal : sous le délai de 5 s de `lyxal_mail`,
  le corps reste toujours indexé). Comptes (`MessageTerms::attachments`, `AttachmentCounts`) :
  `read`, `unread` (format non lu, bornes atteintes avant la lecture), `unreadable` (format lu,
  document refusé : chiffré, trop grand, abîmé), `encrypted` (PDF chiffrés, question Q5).
* `TEXT_VERSION` (2 depuis le sous-lot 9c, pièces jointes) : toute évolution qui change les
  termes l'augmente (réindexation).
* `Debug` de `Term`, `Word`, `MessageTerms` et `Criterion` sans aucun texte.

Écrit pour Lyxal OS sur le modèle de Stalwart `nlp` et `store/search` (champs, langue par
message, racines, borne de 1 Mio) et `email/.../attachment.rs` (budgets des pièces jointes), sans
code repris (`SOURCES.md`).

## Texte des pièces jointes (`lyxal_mail_proto::extract`, sous-lot 9c)

```rust
let mut extractor = Extractor::new(Limits::default());
let extraction = extractor.extract_until(data, Hints::new().with_media_type(ct), &mut text, Some(deadline))?;
```

Porté de Stalwart `text-extract` (décision R5, `SOURCES.md` §8), sans réseau, sans base, sans
cryptographie. Le format est reconnu d'après le contenu (signature PDF, en-tête RTF, archive ZIP :
paquet Office Open XML, `mimetype` OpenDocument ou EPUB) ; les indices (`Hints` : type déclaré,
nom de fichier) départagent et évitent d'ouvrir ce qui ne peut pas être lu (`may_be_supported` :
images, sons…).

| Format (`Format`) | Texte rendu |
| :--- | :--- |
| `Pdf` | texte des pages (polices simples, composites et Type 3, encodages, `ToUnicode`, tables CID d'Adobe, mise en lignes et colonnes, texte réel des contenus marqués), annotations et champs de formulaire ; réparation des tables de renvois abîmées ; filtres Flate, LZW, ASCII85, ASCIIHex, RunLength, prédicteurs |
| `Docx`, `Xlsx`, `Pptx` | paragraphes, tableaux, notes, commentaires, en-têtes et pieds ; cellules (chaînes partagées, nombres mis en forme par leur format, dates) ; diapositives, notes, graphiques |
| `Odt`, `Ods`, `Odp` | texte, cellules, diapositives, objets incorporés |
| `Epub` | chapitres XHTML dans l'ordre de lecture (sans styles ni scripts) |
| `Rtf` | texte, jeux de caractères et codes Unicode, sans groupes de destination |

* **PDF chiffrés non lus** : un PDF qui déclare `/Encrypt` est refusé (`Error::Encrypted`) ; le
  déchiffrement de Stalwart (RC4, AES-CBC, MD5, SHA-2) n'est pas porté : ces primitives n'existent
  qu'à travers `lyxal_crypto` (§11.3 des standards, question Q5 du plan, aucun besoin signalé au
  9c). Beaucoup de PDF chiffrés le sont avec un mot de passe vide (droits d'impression) : leur
  texte n'est pas indexé ; `lyxal_mail` les compte (`search_pdf_encrypted`).
* **Bornes** (`Limits`, valeurs par défaut de Stalwart) : 64 Mio lus par document
  (`Error::TooLarge` au-delà), 4 Mio de texte produit, 10 000 entrées d'archive et 10 000 parties,
  64 Mio décompressés par partie ou flux, 256 Mio au total (une bombe de décompression s'arrête
  au budget : texte rendu jusque-là, `truncated`), profondeur RTF 256, 2²⁰ objets PDF ; échéance
  par appel (`extract_until`, ajout de Lyxal : horloge lue tous les 64 appels, `timed_out`).
* **Sûreté** : aucun `unsafe`, `unwrap`, `expect`, `panic!` ; indexation directe seulement dans
  des tables de taille fixe ; aucune récursion non bornée ; essais de documents hostiles (bombes,
  imbrications de 200 000 niveaux, arbres de pages en boucle, 12 000 entrées, documents tronqués
  ou altérés, octets quelconques) et six cibles de fuzzing (`extract_pdf`, `extract_rtf`,
  `extract_zip`, `extract_ooxml`, `extract_odf`, `extract_epub`) lancées 60 s à leur création ;
  `lyxal_mail` appelle la lecture hors de la boucle asynchrone, sous délai.
* `inflate` : DEFLATE brut par `miniz_oxide` (remplace `flate2` de Stalwart, aucun paquet ajouté).
* Aucun texte n'est journalisé ; l'appelant décide quoi garder.

## Rapports reçus (`lyxal_mail_proto::report`, sous-lot 7a)

Lecture des rapports DMARC agrégés (RFC 7489, XML) et TLS SMTP (RFC 8460, JSON), portée de
Stalwart `smtp-report` (`SOURCES.md` §12) ; aucune base, aucune décision : `lyxal_mail`
(`ReportIngest`) contrôle le domaine et range le rapport.

| Élément | Rôle |
| :--- | :--- |
| `read_message` | Cherche le rapport dans un message (`mail-parser`) : DMARC — `application/zip`, `application/x-zip-compressed`, `application/gzip`, `application/x-gzip`, `text/xml`, `application/xml` (ou noms en `.zip`, `.gz`, `.xml`) ; TLS — `application/tlsrpt+gzip`, `application/tlsrpt+json`, `application/tlsrpt+zip` ; `max_candidate_parts` parties essayées au plus |
| `read_document` | Lit un document déjà extrait (essais, outils) |
| `dmarc::AggregateReport` | Métadonnées de l'émetteur, politique publiée (`p`, `sp`, `pct`, `adkim`, `aspf`), lignes (adresse IP de la source, nombre, disposition, résultats DKIM et SPF évalués, identifiants, résultats d'authentification) ; lecture `quick-xml` en flux, profondeur et longueur de texte bornées, échéance contrôlée en cours de lecture |
| `tlsrpt::TlsReport` | Émetteur, période, politiques (type, domaine, MX), sessions réussies et en échec, détails d'échec (type de résultat, adresses, MX) ; `serde_json` |
| `ReportLimits` | Bornes : partie 10 Mio, document décompressé 50 Mio et rapport 1:200, 100 000 lignes DMARC, 1 000 politiques TLS, 1 000 détails d'échec, profondeur 32, texte 1 024 octets, 4 parties essayées, 10 s |
| `ReportError` | Motif sans donnée du message (`reason()` : `message`, `not_found`, `parse`, `decompress`, `too_large`, `limits`, `timeout`), compté par l'appelant |

Décompression : gzip (CRC-32 et taille contrôlés, CRC-32 écrit en local) et ZIP (une entrée
lue : la première au nom de l'extension attendue, sinon la première lisible) par le DEFLATE et le
lecteur ZIP de `extract` (sous-lot 9c), plafonnés par `max_decompressed_bytes` et par
`max_ratio` fois la taille compressée.

**Écriture des rapports émis** (`report::write`, sous-lot 7c, écrite pour Lyxal depuis les RFC
7489 annexe C et §7.2, 8460 §4 et §5) ; chaque document écrit est relu par les lecteurs du 7a
(essais d'aller-retour) :

| Élément | Rôle |
| :--- | :--- |
| `AggregateReport::to_xml` | Document XML d'un rapport DMARC agrégé : émetteur, période, politique publiée, lignes (source, nombre, disposition, DKIM et SPF évalués, identifiants, résultats d'authentification) ; texte échappé ; `envelope_to` jamais écrit (aucune adresse de destinataire) |
| `TlsReport::to_json` | Document JSON d'un rapport TLS SMTP (`serde_json`) : organisation, période, contact, identifiant, politiques avec leurs sessions et détails d'échec |
| `gzip` | Membre gzip unique (RFC 1952) par le DEFLATE de `miniz_oxide`, déjà utilisé par `extract` (aucune dépendance nouvelle), sans nom ni date : sortie déterministe |
| `ReportMessage::write` | Message entier en CRLF : `Subject: Report Domain: … Submitter: … Report-ID: <…>`, partie texte, pièce `<submitter>!<domaine>!<début>!<fin>!<id>.xml.gz` (`application/gzip`, `multipart/mixed`) ou `.json.gz` (`application/tlsrpt+gzip`, `multipart/report; report-type="tlsrpt"`, en-têtes `TLS-Report-Domain` et `TLS-Report-Submitter`) ; `Message-ID` ajouté par la préparation de l'envoi de `lyxal_mail` |

`tls_policy::discover_tlsrpt` lit les TXT de `_smtp._tls.<domaine>` (RFC 8460 §3) : seuls ceux
dont la version, avant le premier `;`, vaut exactement `v=TLSRPTv1` comptent ; un seul permis ;
champs `nom=valeur` séparés par `;` (un `;` final permis, champ vide ou valeur vide refusés) ;
champs `rua` répétés réunis, chaque adresse séparée par `,` étant un URI (schéma puis `:`,
caractères de la RFC 3986, échappements `%HH` complets), 8 au plus ; sinon aucun rapport.

## Syntaxe SMTP (`lyxal_mail_proto::smtp`)

Lecture des commandes d'un serveur expéditeur et écriture de nos réponses (RFC 5321), pour la
réception sur le port 25 (§4 du plan du lot 5). Aucune décision
de session ici : états, destinataires, politique et délais appartiennent à `lyxal_mail::smtp`.

| Élément | Rôle |
| :--- | :--- |
| `CommandReceiver` | Accumule une ligne de commande, la contrôle et la lit ; consomme **une ligne au plus** par appel (`Ingested { consumed, item }`) : le reste de l'entrée revient à l'appelant |
| `parse_command`, `Request` | `EHLO`, `HELO`, `MAIL`, `RCPT`, `DATA`, `BDAT`, `RSET`, `NOOP`, `QUIT`, `STARTTLS`, `VRFY`, `EXPN`, `HELP`, `AUTH <mécanisme> [réponse initiale]` (nom de mécanisme SASL contrôlé, réponse initiale gardée dans un `SaslData`) ; `LHLO`, `ETRN`, `ATRN`, `BURL` reconnus pour être refusés (`502`) |
| `MailFrom`, `RcptTo` | Chemin (`<>`, `<Postmaster>`, boîte, adresse littérale `[IPv4]` / `[IPv6:…]`, route source lue puis signalée), `SIZE`, `BODY` (`7BIT`, `8BITMIME`, `BINARYMIME`), `SMTPUTF8`, `AUTH=` (RFC 4954 §5, `uses_auth`) ; paramètres DSN (`RET`, `ENVID`, `NOTIFY`, `ORCPT`, `uses_dsn`) acceptés par la session seulement là où `DSN` est annoncé (dépôt authentifié, décision E22) ; `ENVID` décodé par `decoded_envid`, `ORCPT` par `DsnOrcpt::decode` ; `REQUIRETLS` (RFC 8689, sous-lot 7f) lu sans valeur (`requiretls`), valeur ou répétition : `501 5.5.4` ; tout autre paramètre : `555 5.5.4` |
| `Mailbox::parse`, `Domain::parse` | Boîte et domaine lus d'une chaîne (adresses en base, nom `EHLO` du client) |
| `DataReceiver` | Contenu de `DATA` jusqu'à la seule fin `CRLF.CRLF`, bourrage retiré |
| `BdatReceiver` | Morceaux `BDAT` (RFC 3030) : exactement la taille annoncée, fins de ligne contrôlées sur tout le message |
| `DataOutcome` | Taille, dépassement de `max_message_bytes`, CR isolé, LF isolé, octet nul |
| `Response`, `EnhancedStatus` | Réponse sur une ou plusieurs lignes, code étendu (RFC 3463) ; texte assaini (ASCII imprimable, 512 octets par ligne) |
| `ehlo_response`, `Extensions` | Réponse à `EHLO` : `PIPELINING`, `SIZE`, `8BITMIME`, `SMTPUTF8`, `ENHANCEDSTATUSCODES`, `STARTTLS` (selon l'écoute), `CHUNKING` (`Extensions::inbound`, décision S5) ; plus `DSN` et `AUTH PLAIN LOGIN` (session chiffrée) pour le dépôt authentifié (`Extensions::submission`, décisions E14, E22) ; `REQUIRETLS` en dernier, sur une session chiffrée seulement (`inbound` et `submission` reçoivent `encrypted`, sous-lot 7f) ; `Response::greeting` : `220 <hostname> ESMTP` ; `Response::diagnostic` : la réponse sur une ligne, pour `Diagnostic-Code` |
| `AuthExchange`, `AuthStep`, `AuthError` | Échange `AUTH PLAIN` (RFC 4616) et `AUTH LOGIN` : voir plus bas ; identifiants rendus en `sasl::Credentials` |
| `CommandReceiver::ingest_line` | Ligne de réponse du client pendant `AUTH`, mêmes contrôles qu'une commande, rendue en `SaslData` |
| `xtext` | Codage `xtext` (RFC 3461 §4) et adresses `utf-8-addr-xtext` / `utf-8-addr-unitext` (RFC 6533 §3) |
| `SmtpError` | Refus sans donnée du client ; `response()` donne le code (`500 5.5.1`, `501 5.5.4`, `501 5.1.7`, `501 5.1.3`, `555 5.5.4`, `553 5.6.7`, `500 5.5.2`) |
| `SmtpLimits` | `max_line_bytes` (4 096 ; 512 à 65 536) et `max_message_bytes` (50 Mio ; 1 Mio à 1 Gio), décision S19 |

### Fins de ligne et contrebande SMTP (décision S7)

* Une commande ne se termine que par CRLF : un LF seul, un CR isolé ou un octet nul fait refuser
  la ligne (`500 5.5.2`), qui est entièrement consommée ; le dialogue reste synchronisé.
* La fin de `DATA` n'est reconnue que sur `CRLF.CRLF` (le CRLF de la commande `DATA` compte :
  un message vide est `.` CRLF). Tout CR isolé ou LF isolé dans les données est signalé
  (`DataOutcome::line_ending_error`) ; la lecture continue jusqu'à la vraie fin et la session
  refuse le message (`500 5.5.2`). Variantes essayées : `LF.LF`, `LF.CRLF`, `CRLF.LF`, `CR.CR`,
  `CRLF.CR`, `CR.CRLF`, octet nul avant ou après le point. `BDAT` suit la même règle (CRLF coupé
  entre deux morceaux accepté, CR final isolé refusé).
* Plus strict que Mox, qui accepte un LF isolé loin d'un point (point à vérifier par les essais
  réels, ROADMAP).

### PIPELINING, STARTTLS, BDAT

`CommandReceiver` ne lit jamais au-delà d'une ligne : la session traite les commandes une à une
et garde le reste de l'entrée. `Request::ends_pipeline_group` dit quand envoyer les réponses en
attente (RFC 2920 §3.1) ; `Request::forbids_pipelined_input` vaut pour `STARTTLS` (octets reçus
en clair avant la négociation : injection, fermeture) et `DATA` (données avant `354` :
`554 5.5.0`). Après `BDAT`, l'appelant remet le reste de l'entrée à `BdatReceiver`, qui ne lit
que la taille annoncée, même si le morceau ressemble à des commandes.

### Mémoire

Au plus `max_line_bytes` octets gardés par ligne ; une ligne plus longue est lue sans être
gardée jusqu'à son LF, puis refusée (`500 5.5.2`). Le contenu au-delà de `max_message_bytes` est
lu et compté sans être gardé (`552 5.3.4` par la session). Aucune autre accumulation : le
nombre de destinataires, de messages et d'erreurs est borné par la session (S19).

### Adresses internationales

UTF-8 permis dans les parties locales et les domaines (U-label) ; `MAIL FROM` non ASCII sans
`SMTPUTF8` refusé (`553 5.6.7`) ; pour `RCPT TO`, la session contrôle `ForwardPath::is_ascii`
selon sa transaction. UTF-8 invalide toujours refusé, jamais converti avec perte. La conversion
en A-label (`idna`) est faite par `lyxal_mail` (décision S16).

### `AUTH` côté serveur (lot 6, décision E14)

`AuthExchange::start(mécanisme, réponse initiale)` puis, tant qu'il rend un défi `334`,
`AuthExchange::step` sur la ligne suivante (`CommandReceiver::ingest_line`). Le module ne vérifie
aucun mot de passe : il rend `sasl::Credentials` (identifiant UTF-8, mot de passe en octets),
vérifiés par `lyxal_mail` (mots de passe d'application de `lyxal_auth`). Depuis le lot 8, la
lecture des éléments de l'échange et de `PLAIN` est celle du module commun `sasl` (voir plus
bas) ; `smtp::auth` n'ajoute que `LOGIN` et les réponses SMTP.

* `PLAIN` : `[authzid] NUL authcid NUL passwd` ; `authzid` non vide et différent de `authcid`
  refusé (`535 5.7.8` : aucune connexion « au nom de ») ; sans réponse initiale, défi `334 ` vide.
* `LOGIN` : défis `Username:` et `Password:` en Base64 ; l'identifiant peut venir en réponse
  initiale (anciens Outlook).
* Réponse initiale `=` : réponse vide ; `*` : annulation (`501 5.0.0`) ; Base64 invalide
  (`501 5.5.2`) ; élément de plus de 1 024 octets encodés (`500 5.5.6`) ; mécanisme inconnu
  (`504 5.5.4`) ; échange terminé (`503 5.5.1`).
* Secrets : réponse initiale, lignes de l'échange et mot de passe dans des tampons effacés à leur
  libération, masqués dans tout `Debug` (`[REDACTED]`) ; le tampon de ligne du
  `CommandReceiver` est effacé après chaque ligne et réservé d'un coup (aucune copie laissée par
  une réallocation).

## Client SMTP (`lyxal_mail_proto::smtp::client`, lot 6)

Syntaxe du client d'envoi de `lyxal_mail::outbound` (décisions E1, E10) ; aucune connexion
ouverte, aucune décision (extensions employées, `PIPELINING`, `STARTTLS`, classement des échecs).

| Élément | Rôle |
| :--- | :--- |
| `ReplyReader` | Lit une réponse sur une ou plusieurs lignes, **une à la fois** (réponses en `PIPELINING` dans l'ordre ; octets restés après le `220` de `STARTTLS` visibles par l'appelant, `has_partial_reply`) ; même code sur chaque ligne ; code étendu lu seulement si `ENHANCEDSTATUSCODES` est annoncé (`set_enhanced_status_codes`) et si sa classe est celle du code (comme Mox) ; `250` sans texte accepté ; CRLF strict (CR ou LF isolé : erreur de protocole) ; 512 octets par ligne, 1 000 lignes ; rend une `Response` au texte assaini |
| `ServerExtensions::from_ehlo` | `PIPELINING`, `SIZE [n]`, `8BITMIME`, `SMTPUTF8`, `STARTTLS`, `DSN`, `ENHANCEDSTATUSCODES`, `CHUNKING`, `REQUIRETLS`, `AUTH <mécanismes>` (et forme ancienne `AUTH=`, 32 mécanismes au plus) ; mots inconnus ignorés |
| `ClientCommand`, `MailCommand`, `RcptCommand` | `EHLO`, `HELO`, `STARTTLS`, `AUTH PLAIN` (relais), `MAIL FROM` (`SIZE`, `BODY`, `SMTPUTF8`, `RET`, `ENVID` en xtext, `REQUIRETLS` en dernier, sous-lot 7f), `RCPT TO` (`NOTIFY`, `ORCPT` relayé tel que reçu ou construit par `DsnOrcpt::for_mailbox`), `DATA`, `RSET`, `NOOP`, `QUIT` ; aucun CR ni LF possible (chemins typés, nom `EHLO` relu, valeurs codées), `BODY=BINARYMIME` refusé (pas de `BDAT`, décision E10) ; mot de passe masqué dans le `Debug` |
| `DotStuffer` | Bourrage de `DATA` **en flux** : point doublé en début de ligne, `CRLF.CRLF` final (CRLF ajouté si la dernière ligne n'en a pas) ; CR ou LF isolé **refusé** (seconde garde contre la contrebande SMTP vers l'extérieur) |

## Avis de non-remise (`lyxal_mail_proto::dsn`, lot 6)

Décisions E22, E23. Le module écrit et lit ; il ne décide d'aucun avis (`lyxal_mail::dsn` :
avis produits par le worker d'envoi, avis reçus lus par `BounceProcessor` ; un message dont
`parse_dsn` dit qu'il porte un rapport, même illisible, sert aussi la règle contre la
rétrodiffusion de la réception).

* **Écriture** (`DsnBuilder::build`) : `multipart/report; report-type=delivery-status`
  (RFC 6522) en trois parties — texte lisible en français puis en anglais (UTF-8,
  quoted-printable ; nos seules données : adresses, codes étendus, dates), rapport
  `message/delivery-status` (RFC 3464 : `Reporting-MTA`, `Original-Envelope-Id`, `Arrival-Date` ;
  par destinataire `Original-Recipient`, `Final-Recipient`, `Action`, `Status`, `Remote-MTA`,
  `Diagnostic-Code`, `Last-Attempt-Date`, `Will-Retry-Until`), puis les en-têtes du message
  (`text/rfc822-headers`, `RET=HDRS`) ou le message entier (`message/rfc822`, `RET=FULL`,
  256 Kio au plus ; au-delà, en-têtes seuls). Variante internationale (RFC 6533) quand l'envoi
  exigeait `SMTPUTF8` : `message/global-delivery-status`, `message/global-headers`,
  `message/global`, adresses `utf-8` en clair ; sinon une adresse non ASCII s'écrit en
  `utf-8-addr-xtext`. En-têtes `From: Mail Delivery System <…>`, `In-Reply-To` et `References`
  (fil du message d'origine), `Auto-Submitted: auto-replied`. Textes distants (`Remote-MTA`,
  `Diagnostic-Code`) assainis : caractères de commande retirés, 4 096 octets par champ, lignes
  repliées sous 998 octets ; aucun ne peut créer un champ.
* **Lecture** (`parse_dsn(brut, &ParsedMessage)`) : première partie `delivery-status` (ou
  `global-delivery-status`) de la structure MIME du lot 4, sous `multipart/report` ou non ;
  codages `7bit`, `8bit`, `base64`, `quoted-printable`. Tolérante aux avis réels : casse des
  champs, commentaires, fins de ligne LF, groupe du message absent, `Status` absent (déduit de
  l'action), chevrons autour d'une adresse, groupes illisibles ignorés et comptés
  (`ignored_recipients`). Bornée : rapport de 64 Kio, 100 destinataires.
* Dates des champs : `format_date`, `parse_date` (lecteur de `mail-parser`).

## Syntaxe IMAP (`lyxal_mail_proto::imap`, lot 8)

IMAP4rev2 (RFC 9051) et IMAP4rev1 (RFC 3501), extensions du plan du lot 8 (§3.2) ; **portée** de
Stalwart `imap-proto` (décision I1, écarts dans `SOURCES.md` §6). Sans base, sans réseau, sans
`tokio`, sans logique métier : le module dit si une commande est bien formée et écrit une
réponse ; il ne décide pas si un dossier existe ni si la commande est permise dans l'état de la
session.

| Élément | Rôle |
| :--- | :--- |
| `Receiver::ingest` | Une commande à la fois (étiquette, commande, jetons : atome, chaîne, littéral, signes de `FETCH`), le reste de l'entrée laissé à l'appelant ; `Received::LiteralWanted` pour un littéral synchronisé (la session répond `+` puis `accept_literal`, ou refuse par `refuse_literal` sans recevoir un octet) ; `expect_line` puis `Received::Line` pour la réponse SASL d'`AUTHENTICATE` et le `DONE` d'`IDLE` ; `set_authenticated` change les bornes |
| `ReceiveError` | Refus de lecture, texte fixe sans recopie de l'entrée, étiqueté si l'étiquette a été lue ; `is_fatal()` : la session répond puis ferme (`* BYE`) |
| `Request::parse(ParseContext)` | Arguments typés de chaque commande (`ParsedCommand`) selon la version et `UTF8=ACCEPT` ; `ParseFailure` (`BAD`, `BAD [LIMIT]`, `NO [BADCHARSET]`) |
| `response::*` | Arguments et réponses par commande : `CAPABILITY` (listes du port 143 avant TLS, avant et après authentification), `ENABLED`, `SELECT` (`EXISTS`, `FLAGS`, `LIST` en rev2, `RECENT 0` en rev1, `PERMANENTFLAGS`, `UIDVALIDITY`, `UIDNEXT`, `HIGHESTMODSEQ` ou `NOMODSEQ`, `MAILBOXID`, `CLOSED`), `LIST` / `LSUB` (attributs, `CHILDINFO`, `OLDNAME`, `STATUS` de `LIST-STATUS`), `STATUS`, `SEARCH` / `ESEARCH`, `EXPUNGE` / `VANISHED`, `FETCH` (dont `ENVELOPE` et `BODYSTRUCTURE` depuis les types de `mime`), `QUOTA`, `QUOTAROOT`, `NAMESPACE`, `ID`, codes de réponse (`ResponseCode`), continuation `+` |
| `response::fetch::write_*_prefix`, `write_literal_header` | En-tête d'un littéral (`BODY[…] {n}`, `BINARY[…] ~{n}`, `RFC822 {n}`) : l'appelant envoie ensuite les octets en flux, aucune réponse entière en mémoire (décision I30) |
| `utf7` | Noms de dossiers : UTF-7 modifié strict (forme non canonique refusée) pour une session rev1, UTF-8 sinon (décision I21) ; `INBOX` sans égard à la casse |
| `date` | `date-time` et `date` lus et écrits par `time` |
| `Flag`, `Keyword` | Drapeaux système et mots-clés (atomes de 255 octets au plus, règle `fn::mail_keywords_rule`) |
| `Sequence`, `parse_sequence_set` | Ensembles de séquences (`*`, `$`, plages inversées ; numéros `nz-number` : ni `0` ni zéro en tête), `resolve` en intervalles croissants |
| `ImapLimits` | `max_line_bytes`, `max_command_bytes`, `max_append_bytes` (section `[imap]` de l'hôte, plan §15) |
| `response::sort`, `parser::sort` (sous-lot 9d) | `SORT [RETURN (…)] (critères) charset recherche` et `UID SORT` : critères `ARRIVAL`, `CC`, `DATE`, `FROM`, `SIZE`, `SUBJECT`, `TO`, `DISPLAYFROM`, `DISPLAYTO` (RFC 5957), chacun précédé ou non de `REVERSE`, 18 au plus ; `CHARSET` exigé (`UTF-8`, `US-ASCII`, jeux de `mail-parser` ; inconnu : `NO [BADCHARSET]`) ; options de `RETURN` et critères lus par l'analyseur de `SEARCH`, avec ses bornes ; réponse `* SORT …` (`(MODSEQ n)` avec un critère `MODSEQ`) ou `* ESEARCH` (`ESORT`, RFC 5267 : `ALL` dans l'ordre du tri, plages croissantes seules réunies) |
| `response::thread`, `parser::thread` (sous-lot 9d) | `THREAD algorithme charset recherche` et `UID THREAD` (`ORDEREDSUBJECT`, `REFERENCES`) ; réponse `* THREAD` **en arbre** (parenthèses imbriquées de la RFC 5256 §4 : enfants uniques à plat, une liste par enfant à partir de deux, parent manquant sans numéro), écrite sans récursion |
| `thread` (sous-lot 9d) | Algorithmes de la RFC 5256 §2.1 (`ORDEREDSUBJECT`) et §2.2 (`REFERENCES` : conteneurs et liens par `References`, à défaut premier `In-Reply-To`, 50 dernières références, boucles refusées, `Message-ID` en double tenu pour un message à part, parents manquants retirés ou gardés à la racine, fils réunis par sujet de base, frères triés par date d'envoi puis numéro) ; `Threader` (identifiants et sujets internés, mémoire tenue rendue par `memory()` pour la réservation de l'appelant), `ThreadTree` (libéré sans récursion), budget de pas du contrôle des boucles (`ThreadError::TooComplex`) ; aucune récursion, liens en listes doublement chaînées |

### Bornes (plan §4.3)

| Borne | Valeur |
| :--- | -: |
| Ligne de commande, littéraux exclus (`max_line_bytes`) | 65 536 (8 192 à 1 Mio) |
| Commande entière, littéraux compris, message d'`APPEND` exclu (`max_command_bytes`) | 1 Mio (64 Kio à 16 Mio) |
| Commande avant authentification | 64 Kio |
| Littéral hors message d'`APPEND` | 64 Kio |
| Littéral non synchronisé (`LITERAL-`) | 4 096 octets ; au-delà, refus avant lecture et connexion fermée |
| Message d'`APPEND` (`max_append_bytes`) | 50 Mio (1 Mio à 1 Gio) ; la session le réduit à l'`APPENDLIMIT` |
| Étiquette | 128 octets |
| Littéraux par commande | 1 000 |
| Critères de `SEARCH` (et de `SORT`, `THREAD`) | 64 niveaux, 1 000 nœuds (pile explicite, aucune récursion) |
| Critères de tri | 18 |
| Ensemble de séquences | 10 000 éléments |

Une erreur de lecture rend `BAD` avec un texte fixe et **saute le reste de sa ligne** (littéraux
non synchronisés compris : la ligne suivante est bien une commande) ; seuls un littéral non
synchronisé trop grand et une annonce de littéral illisible ferment la connexion. Le compte des
`BAD` consécutifs (trois avant authentification, dix après) appartient à la session.

## Syntaxe POP3 (`lyxal_mail_proto::pop3`, sous-lot 9e)

Portée de Stalwart `pop3/src/protocol` (décision R8 ; provenance et écarts : `SOURCES.md` §9).
RFC 1939, 2449, 2595 §4, 3206, 5034, 6856.

* **Récepteur** (`Receiver`, `Received`, `RequestError`) : une ligne entière à la fois, les
  octets qui suivent restent à l'appelant (commandes enchaînées, refus de l'entrée lue avant
  `STLS` par la session) ; 512 octets au plus CRLF compris (`MAX_LINE_BYTES`), `AUTH` et ligne de
  l'échange SASL 1 088 (`MAX_SASL_LINE_BYTES`) ; ligne trop longue sautée jusqu'à sa fin puis
  refusée, mémoire bornée ; `CRLF` exigé, CR isolé et octet nul refusés ; ligne vide ignorée ;
  ligne de l'échange SASL lue à la demande (`expect_sasl_line`, après `+ `).
* **Commandes** (`Command`) : `USER`, `PASS` (tout le reste de la ligne, tampon effacé, `Debug`
  masqué), `AUTH` (`Mechanism::Plain`, les autres « non offerts », réponse initiale en
  `SaslData`), `QUIT`, `STAT`, `LIST`, `RETR`, `DELE`, `NOOP`, `RSET`, `TOP`, `UIDL`, `CAPA`,
  `STLS`, `UTF8` ; noms sans égard à la casse ; arguments séparés par des espaces ou des
  tabulations ; numéro de message de 1 à 4 294 967 295 (0, signe, plus de dix chiffres :
  `InvalidNumber`), lignes de `TOP` de 0 à 4 294 967 295 ; identifiant et mot de passe de
  255 octets au plus. **`APOP` n'est pas porté** (commande inconnue).
* **Réponses** (`response`) : `+OK` (texte facultatif), `-ERR [code]` (`ResponseCode` :
  `SYS/TEMP`, `SYS/PERM`, `AUTH`, `IN-USE`), `STAT`, listes de `LIST` et `UIDL` écrites ligne
  par ligne (`<UIDVALIDITY>.<UID>`), `+OK <taille> octets`, `Capabilities` (`USER` et
  `SASL PLAIN` seulement sous TLS avant l'authentification, `STLS` en clair, puis `TOP`, `UIDL`,
  `RESP-CODES`, `AUTH-RESP-CODE`, `PIPELINING`, `UTF8`). Texte d'erreur fixe, jamais une recopie
  de l'entrée.
* **Bourrage en flux** (`DotStuffer`, `MessageEnd`) : point de tête doublé, LF isolé changé en
  CRLF, CRLF ajouté à une dernière ligne qui n'en a pas, puis `.` ; morceaux reçus un à un.
  `TopFilter` (`TOP msg n`) : en-têtes, ligne vide (`CRLF` ou LF seul), `n` lignes du corps,
  puis `is_done` (le reste n'est pas lu) ; ligne vide ajoutée à un message sans corps.

## Interprète Sieve (`lyxal_mail_proto::sieve`, sous-lot 10a)

Porté de Stalwart `sieve` (provenance, parties non portées et écarts : `SOURCES.md` §10) ;
décisions du lot 10 (V1 à V13, Q1 à Q12) : `crates/lyxal_mail/README.md`, § « Lot 10 : décisions
du CTO et bilan ». Aucun `unsafe`,
aucun arrêt du processus ; aucune entrée-sortie : le crate compile et exécute, l'appelant
(`lyxal_mail`, sous-lot 10c) lit les scripts, répond aux demandes et applique les actions.

* **Compilation** (`Compiler::new(&Profile, CompileLimits)`, `compile`) : erreur `CompileError`
  avec ligne et colonne (0 quand l'erreur ne désigne aucun endroit, par ex. script trop long) et
  texte anglais stable ; code compilé toujours vérifié. `CompiledScript` (partagé par `Arc`) :
  `summary()` lit dans le code ce que le script peut faire (`requires`, `redirect` et cible
  calculée, `vacation`, `reject`, `editheader`, `include`), `compiled_bytes()` sa taille.
* **Profil** (`Profile::lyxal`, plan §5.1) : comparateurs `i;octet`, `i;ascii-casemap`,
  `i;ascii-numeric`, `fileinto`, `envelope`, `encoded-character` (`${hex:…}`, `${unicode:…}`, comme `${nom}` de `variables`, laissés tels
  quels sans leur `require`), `relational`, `subaddress`,
  `copy`, `body`, `imap4flags`, `variables`, `vacation`, `vacation-seconds`, `date`, `index`,
  `mailbox`, `special-use`, `mailboxid`, `duplicate`, `include`, `reject`, `ereject`,
  `editheader`, `mime`, `foreverypart`, `extracttext`, `replace`, `enclose`, `environment`,
  `ihave`, `regex`, `spamtest`, `spamtestplus`, `virustest`, `fcc` ; `extensions()` les rend dans
  l'ordre de la capacité `SIEVE` de ManageSieve, `remove` en retire une (réglage d'une
  organisation). Toute autre extension (`enotify`, `extlists`, `envelope-dsn`, `redirect-dsn`,
  `envelope-deliverby`, `redirect-deliverby`, `convert`, `mboxmetadata`, `servermetadata`,
  `imapsieve`, `vnd.*`) et `include :global` sont refusés **à la compilation**. Les paramètres
  et parties d'enveloppe de ces extensions DSN et `deliverby` (`redirect :notify`, `:ret`,
  `:by…`, `envelope "orcpt"`, `"envid"`, `"notify"`, `"ret"`, `envelope :zone`) ne sont plus lus
  par le compilateur (sous-lot 10e, décision du CTO) : étiquette ou partie inconnue.
* **`extracttext`** (RFC 5703 §7) : seulement dans une boucle `foreverypart`, et avec
  `variables` et `foreverypart` dans les `require` du script (comme Pigeonhole ; sous-lot 10e).
* **Bornes** (plan §6) : compilation (`CompileLimits` : script 64 Kio, chaîne 4 096 octets, nom
  de variable 32, en-tête ajouté 1 024, 15 blocs et 15 tests imbriqués, 3 `foreverypart`, 30
  variables de correspondance, 128 variables locales, 6 `include`) ; exécution (`RunLimits` :
  10 000 instructions, 2 Mio d'arène, **échéance de 200 ms**, 1 Mio de texte lu par `body` et
  `extracttext` par partie, variable de 4 096 octets, 3 inclusions imbriquées, 3 messages
  produits, 3 redirections, 30 `Received` au plus pour une redirection ou une réponse
  d'absence). L'échéance, qui compte l'attente des réponses de l'appelant, est contrôlée
  toutes les 256 instructions, après chaque lecture du message (test `body`, `header`…), à
  chaque reprise et avant de rendre un résultat ; le volume lu est en outre compté (192 Mio au
  plus) et le texte décodé gardé pour `body` et `extracttext` est imputé aux 2 Mio de l'arène.
  Un `keep` explicite est gardé après `redirect`, `fileinto` ou `discard`, qui n'annulent que
  la garde implicite (RFC 5228, §4.4) ; l'entité de `replace :mime` n'apporte que ses en-têtes
  `Content-*` non protégés, toujours séparés du corps par une ligne vide.
* **Exécution pas à pas** (`Execution::new(&Runtime, &CompiledScript, &Message,
  &mut Arena, ExecutionParams)`, `step`, `resume`) : `Step::Pending(Request)` quand le script a
  besoin de l'appelant — `Include` (script personnel, répondre `Input::Script`),
  `MailboxExists` (dossiers par chemin ou identifiant, rôles), `Seen` (`duplicate` ou
  `vacation` : identifiant **en clair**, durée, `:last` ; l'appelant le range sous son empreinte
  calculée par `lyxal_crypto`) ; puis `Step::Finished(Outcome)` : actions possédées dans l'ordre
  (`Keep` avec `explicit` — vrai pour le seul `keep` écrit par le script, faux pour la garde
  implicite —, `FileInto` avec dossier, identifiant, rôle, `:create` et drapeaux, `Discard`,
  `Reject`, `Redirect`, `Vacation`), messages produits (`editheader`, `replace`, `enclose`,
  réponse d'absence) désignés par `MessageRef`, nombre d'instructions. **Une erreur d'exécution
  (borne, échéance, inclusion manquante) rend la seule garde implicite** et l'erreur
  (`RunError`), jamais une partie des actions décidées avant elle (RFC 5228 §2.10.6).
* **Arène** (`Arena`) : mémoire de l'exécution réutilisable d'un message à l'autre, vidée à
  chaque début, bornée par `max_memory_bytes`.
* **Réponse d'absence** : contrôles de la RFC 5230 §4.5 et de la RFC 3834 portés de Stalwart —
  aucune réponse à `<>`, à `MAILER-DAEMON`, `owner-*`, `*-request`, à un message
  `Auto-Submitted` autre que `no`, `Precedence: bulk`, `list` ou `junk`, `List-*`, ni à un
  message dont aucune adresse du compte n'est destinataire ; sujet `Auto: <sujet>` par défaut ;
  une réponse par expéditeur et par période (demande `Seen` de sorte `Vacation`). En-têtes en
  ASCII (RFC 2047), sans caractère de contrôle ni champ mal formé du message reçu.
  `sieve::absence` (sous-lot 12g) engendre et compile le script d'une seule action d'une absence
  réglée hors des filtres : textes échappés, texte et HTML en une entité de 512 Kio au plus.
* **En-têtes protégés** : `editheader`, `replace` et `enclose` ne retirent ni n'ajoutent
  `Received`, `Authentication-Results`, `DKIM-Signature`, `Return-Path`, `Auto-Submitted` ni
  aucun `ARC-*` (sans égard à la casse).
* **Expressions régulières** (`regex`, décision V9) : moteur à temps linéaire ; référence
  arrière ou assertion de contexte refusée à la compilation (`Invalid regular expression`).
* **Sous-adressage** coupé (`ExecutionParams::subaddress = false`, domaine sans `+`) :
  `:detail` ne trouve rien et `:user` rend toute la partie locale.

### Suite Pigeonhole (banc `vnd.dovecot.testsuite`)

`cargo test -p lyxal_mail_proto --features sieve-testsuite --lib pigeonhole -- --nocapture`
lit les 148 fichiers `.svtest` de Pigeonhole (commit figé, `SOURCES.md` §1) dans
`.sources/pigeonhole` (`scripts/sources/fetch_sources.sh pigeonhole`) ou dans `PIGEONHOLE_DIR` ;
absents, l'essai le dit et ne vérifie rien. Chaque fichier est compilé sous le profil Lyxal plus
l'extension d'essai ; commandes interprétées : `test`, `test_fail`, `test_set` (message,
enveloppe), `test_message` (`:smtp`, `:folder`), `test_result_action`, `test_result_execute`,
`test_result_reset`, `test_script_compile`, `test_script_run`, `test_error`,
`test_mailbox_create` ; `test_config_*`, `test_binary_*`, `test_imap_metadata_set` et
`test_result_print` acceptées sans effet. Le nombre de tests réussis est gardé comme plancher
par l'essai (`PASSED_FLOOR`, 404).

| Relevé | Fichiers refusés | Exécutés | Tests réussis | En échec | Non pris en charge |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Sous-lot 10a | 26 | 122 | 349 | 228 | 3 |
| Sous-lot 10e (4 décembre 2026) | 27 | 121 | **404** | 168 | 3 |

**Corrigé au 10e** (extensions du profil, décision du CTO : tous les échecs triés, ceux des
extensions retenues corrigés) : étiquette collée au mot précédent et fins de ligne `CRLF` des
chaînes (lexer), comparateur inconnu refusé, `vacation-seconds` qui implique `vacation`,
redirection en double sans second envoi, `removeflag` ordonné, `hasflag :count` sur des
drapeaux distincts, motif `:matches` à barre oblique finale, `extracttext` (dans
`foreverypart`, avec `variables` et `foreverypart` requis) ; extensions DSN et `deliverby`
retirées du compilateur (`testsuite.svtest`, qui emploie l'enveloppe `auth`, est désormais
refusé : un fichier refusé de plus). Le banc lui-même tire l'enveloppe des en-têtes du message
d'essai, remet tout le résultat à zéro par `test_result_reset` et range une fois un dossier
nommé deux fois. Réussis en entier : `lexer`, `control-*`, `test-*`, `match-types`,
`comparators` (hors `i;unicode-casemap`), `encoded-character`, `date`, `ihave`, `index`,
`mailbox`, `special-use` et `duplicate` à l'exécution, `relational`, `regex`, `subaddress`,
`variables`, `include`, `mime`, `imap4flags`, `editheader` et `vacation` hors des fichiers et
tests classés ci-dessous.

**Échecs restants, classés** (tous en dehors d'un défaut connu des extensions retenues) :

| Classe | Tests | Raison |
| :--- | ---: | :--- |
| Nombre d'erreurs (`test_error :count`) | 63 | **Écart voulu** (décision du CTO) : le compilateur s'arrête à la **première** erreur, Pigeonhole les compte toutes (`compile/errors` 19, `compile/recover` 3, `errors.svtest` de `body`, `duplicate`, `editheader`, `imap4flags`, `include`, `index`, `mime`, `regex`, `relational`, `special-use`, `variables`). Le script est bien refusé, à la ligne de sa première erreur |
| Extensions refusées par le profil (§5.2 du lot 10) | 27 fichiers refusés (avec les 3 ci-dessous), 24 tests | `enotify`, `extlists`, `mboxmetadata` / `servermetadata`, `vnd.dovecot.*`, programmes extérieurs (`vnd.dovecot.pipe`, `filter`, `execute`), `i;unicode-casemap`, plusieurs scripts à la suite (`multiscript`, `test_multiscript`) ; leurs fichiers `errors.svtest` exécutés en échec |
| Réglages de Dovecot (`test_config_set`, sans effet) | ≈ 38 | `spamtest`, `spamtestplus`, `virustest` (verdict « non analysé » jusqu'au lot 11 du courrier), délimiteurs de sous-adresse configurés, en-têtes protégés configurés et taille d'`editheader`, longueur des variables (4 000 octets de Pigeonhole, 4 096 octets ici), sujet d'absence configuré, limite de temps de calcul (`errors-cpu-limit` : notre échéance est de 200 ms), `sieve_user_email` |
| Redirection : enveloppe et boucle (`execute/smtp`, 12) | 12 | l'interprète rend l'action ; l'enveloppe (`rp=`, expéditeur du compte), la détection des boucles (`Received` comptés, nœud) et l'absence de `X-Sieve-Redirected-From` relèvent de `lyxal_mail` (`lyxal_mail::sieve`), pas du banc |
| Inclusions résolues à l'exécution | 6 | `include` demande le script à l'appelant pendant l'exécution (`Request::Include`, scripts en base) : une inclusion absente ou circulaire est une erreur d'exécution (garde implicite), pas de compilation ; espaces de noms par fichier et par dictionnaire de Dovecot non offerts |
| Conflits et limites d'actions | 9 | conflits de `reject` avec `keep`, `fileinto`, `redirect`, `vacation` acceptés (`reject` l'emporte, garde implicite annulée, règle de `lyxal_mail`) ; limites d'actions et de redirections : actions au-delà sautées sans échec (bornes du §6) ; dossier absent ou au nom invalide : remis dans la boîte de réception par `lyxal_mail` (pas d'échec d'exécution) |
| Ordre et forme du résultat | 4 | `keep` rangé en fin d'issue (`execute/actions`) ; drapeaux rangés et mot-clé `$HasNoAttachment` propre à Dovecot (`imap4flags/flagstore`, `execute`, `fuzz1`) |
| Réponse d'absence (`vacation/message`, `reply`) | 8 | adresses du compte remises par l'appelant (`ExecutionParams`) : pas d'« adresse configurée », pas de réponse pour le destinataire d'origine (`ORCPT`) ni pour « tout destinataire » ; `To` de la réponse = expéditeur d'enveloppe (RFC 5230 §5.7) même inconnu |
| Autres écarts mineurs | 12 | `address-normalize` (adresse de redirection non normalisée par le banc) ; enveloppe à route source acceptée (`envelope`) ; environnement `name` = `Lyxal` ; `body` sur `message/rfc822`, type à double barre oblique, recherche imbriquée ; `mime/calendar-example` (partie mal formée lue autrement par `mail-parser`) ; variables de correspondance remises à zéro après `body` ; `editheader` : valeur avec `NUL` non refusée à la compilation, nom de champ calculé non contrôlé à l'exécution, garde après une erreur d'exécution ; `fuzz2` |
| Plus strict que Pigeonhole | 2 fichiers | nom d'en-tête invalide refusé à la compilation (`test-header.svtest`, `mime/header.svtest` refusés en entier) |

L'**oracle différentiel `sieve-test`** (plan du lot 10, §11.3) n'est pas fait : `sieve-test`
n'est pas installé sur la machine des essais (paquet `dovecot-sieve` de Debian, installable) ;
ouvert dans la [`ROADMAP.md`](ROADMAP.md).

### Mesures (sous-lot 10a)

Essais `#[ignore]` de `tests/sieve_measures.rs`, profil optimisé, machine virtuelle de 4 cœurs
partagée (`cargo test -p lyxal_mail_proto --release --test sieve_measures -- --ignored
--nocapture --test-threads 1`) ; comparaison avec Stalwart `sieve` d'origine (même commit, mêmes
scripts et message, banc hors dépôt, même machine, lancés à la suite) :

| Mesure | Objectif (plan §12) | Lyxal | Stalwart d'origine |
| :--- | :--- | :--- | :--- |
| Compilation, script de 5 Kio (100 règles ; code de 8 048 octets) | p95 ≤ 2 ms | p50 97 µs, p95 134 µs | p50 83 µs, p95 112 µs |
| Compilation, script de 64 Kio | ≤ 50 ms | p50 1,16 ms, p95 1,34 ms | p50 1,06 ms, p95 1,51 ms |
| Exécution, 100 règles `header` / `address` / `fileinto`, message de 10 Kio | p99 ≤ 1 ms | p50 16,8 µs, p99 34 µs (279 instructions) | p50 15,7 µs, p99 34 µs |
| Pire cas : borne de 10 000 instructions atteinte | ≤ 200 ms | 28 µs (au plus 59 µs) | — |
| Pire cas : 600 tests `body :contains` sur 1 Mio | ≤ 200 ms | arrêt par le compte du volume lu, 179 ms en médiane, 202 ms au pire | — |
| Pire cas : 100 tests `body :regex` sur 1 Mio | ≤ 200 ms | 3,5 ms en médiane, 5,2 ms au pire | — |

Écart au code d'origine (objectif ≤ 20 %) : compilation + 17 % en médiane (dont environ 5 points
pour la vérification du code compilé, que Stalwart ne fait qu'au chargement), + 10 % pour 64 Kio ;
exécution + 7 % en médiane, identique au 99e centile. L'échéance est dépassée au plus de la durée
d'une lecture du message (≈ 1 ms sur 1 Mio) : elle est contrôlée après chacune. Mesures de bout en
bout (remise, cache, ManageSieve) : `crates/lyxal_mail/README.md`.

## Syntaxe ManageSieve (`lyxal_mail_proto::managesieve`, sous-lot 10d)

Portée de Stalwart `managesieve` (`src/core`, `src/op` : commandes, codes, capacités ;
provenance et écarts : `SOURCES.md` §11). RFC 5804.

* **Récepteur** (`Receiver`, `Received`, `ReceiveFailure`) : propre au protocole (Stalwart
  réemployait le récepteur d'IMAP) ; une commande à la fois, les octets qui suivent restent à
  l'appelant ; noms de commande sans égard à la casse ; arguments atomes, chaînes entre
  guillemets (`\"` et `\\` seuls échappements, CR, LF et octet nul refusés) et littéraux
  `{n+}` ; ligne de 8 Kio au plus hors littéraux (`MAX_LINE_BYTES`), 4 arguments au plus.
  **Littéraux** : avant l'authentification, gardés s'ils tiennent avec la ligne dans 4 Kio
  (`UNAUTHENTICATED_COMMAND_BYTES`), sinon fermeture (`BYE`) ; après, annoncés à la session
  (`Received::Literal`), qui les garde (`accept_literal`, mémoire réservée d'abord) ou les fait
  lire sans les garder (`discard_literal`, commande refusée `NO (QUOTA/MAXSIZE)`). Littéral
  synchronisant `{n}` (hors de la grammaire de la RFC 5804 §4, qui n'en permet pas au client)
  et taille illisible : `BYE`. Erreur ordinaire : la suite de la ligne est sautée (littéraux
  annoncés compris), la session reste synchronisée. Réponse d'un échange SASL lue à la demande
  (`expect_sasl_response` : une chaîne seule). Arguments en tampons effacés à leur libération,
  `Debug` masqué. Même résultat quel que soit le découpage de l'entrée.
* **Commandes** (`Command`) : `AUTHENTICATE`, `STARTTLS`, `LOGOUT`, `CAPABILITY`, `HAVESPACE`,
  `PUTSCRIPT`, `LISTSCRIPTS`, `SETACTIVE`, `GETSCRIPT`, `DELETESCRIPT`, `RENAMESCRIPT`,
  `CHECKSCRIPT`, `NOOP`, `UNAUTHENTICATE` ; nombre et forme des arguments contrôlés par la
  session.
* **Réponses** (`response`) : `OK`, `NO`, `BYE` avec code (`ResponseCode` : `AUTH-TOO-WEAK`,
  `ENCRYPT-NEEDED`, `QUOTA`, `QUOTA/MAXSCRIPTS`, `QUOTA/MAXSIZE`, `TRYLATER`, `ACTIVE`,
  `NONEXISTENT`, `ALREADYEXISTS`, `WARNINGS`, `TAG`) et texte ; chaîne du serveur entre
  guillemets, ou en littéral `{n}` dès qu'elle contient CR, LF, un octet nul, de l'UTF-8 invalide
  ou plus de 1 024 octets ; lignes de `LISTSCRIPTS`, script de `GETSCRIPT`, défi SASL,
  `Capabilities` (`IMPLEMENTATION`, `SASL`, `SIEVE`, `STARTTLS`, `MAXREDIRECTS`, `OWNER`,
  `VERSION "1.0"`). Codes `REFERRAL`, `SASL` et `TRANSITION-NEEDED` non portés (aucun renvoi,
  aucune donnée SASL de fin, aucune transition).

## Politiques MTA-STS (`lyxal_mail_proto::tls_policy`, sous-lot 7b)

Syntaxe MTA-STS (RFC 8461), écrite pour Lyxal, sans réseau ni base :

* `discover` : lecture des TXT de `_mta-sts.<domaine>` ; seuls ceux qui commencent par
  `v=STSv1` comptent ; aucun : `StsDiscovery::None` ; plusieurs, ou un seul illisible :
  `Invalid` (pas de politique) ; `id` de 1 à 32 lettres ou chiffres ; champs séparés par `;`,
  un `;` final permis, champ vide (`;;`) ou extension de valeur vide refusés (RFC 8461 §3.1).
* `parse_policy` : lecture du fichier `/.well-known/mta-sts.txt` (`StsPolicy` : `mode`
  `enforce`, `testing` ou `none`, motifs `mx` exacts ou `*.<suffixe>`, `max_age`) ; 64 Kio,
  32 motifs `mx` et `max_age` de 31 557 600 s au plus (au-delà : invalide, jamais borné en
  silence) ; `version` et `mode` sensibles à la casse ; fins de ligne CRLF ou LF ; pour un champ
  répété hors `mx`, la première valeur est gardée ; erreurs classées (`PolicyError`).
* `StsPolicy::allows` : un nom de MX correspond-il à un motif (un seul label pour `*.`, casse
  et point final ignorés) ; `to_text` et `lines` : texte canonique et lignes rendues dans les
  rapports TLS-RPT.
* `is_policy_content_type` : `text/plain`, paramètres permis.

`lyxal_mail` s'en sert à l'envoi (lecture des politiques des destinataires) et pour servir la
politique de nos domaines.

## Conformité du lot 7 : cas de Mox (`tests/mox_conformance.rs`)

Cas de Mox (commit `b32f0def9763b2644ad7bd1e8b3894786e80858b`, MIT, `LICENSES/MIT-Mox.txt`,
`SOURCES.md` §15) transposés là où ce crate a un équivalent ; rapports réels de Mox versés sans
changement dans `tests/corpus/mox/` :

| Mox | Transposé | Ce qui est vérifié |
| :--- | :--- | :--- |
| `mtasts/parse_test.go` (`TestRecord`, `TestParsePolicy`) | `mtasts_record::record`, `record_lookup`, `policies` | TXT `_mta-sts` (version, `id`, extensions, blancs, `;` final), lecture de plusieurs TXT, politiques valides et refusées |
| `mtasts/mtasts_test.go` (`TestMatches`) | `mtasts_record::matches` | motifs `mx` exacts et `*.`, un seul label pour le joker |
| `tlsrpt/parse_test.go` (`TestRecord`, `TestParseMessage`, rapport de la RFC 8460) | `tlsrpt_record::record`, `record_lookup`, `tls_report_of_the_rfc`, `tls_report_messages`, `tls_report_real` | TXT `_smtp._tls` (version, `rua` répétés, URI, extensions), document JSON de la RFC, messages `multipart/report` et à une partie, rapports réels de Microsoft et d'exemple |
| `dmarcrpt/parse_test.go` (`TestParseReport`, `TestParseMessageReport`) | `dmarc_reports::parse_report`, `parse_message_report` | document de référence de Mox, rapports réels de Google, Mail.ru, Outlook.com, XS4ALL et Yahoo, messages sans rapport |

**Écarts relevés et corrigés** (un essai en échec avant la correction, `src/tls_policy.rs`) :
TXT `_mta-sts` à extension de valeur vide ou à champ vide (`;;`) acceptés ; TXT `_smtp._tls`
dont les `rua` répétés ne gardaient que le premier, dont une adresse sans schéma, avec un blanc
ou un échappement incomplet était acceptée, ou à extension vide ou `;;` accepté.

**Écarts déclarés** (comportement gardé, raison dans l'essai) : une extension mal formée d'une
politique MTA-STS est ignorée (Mox la refuse ; RFC 8461 §3.2 : champs inconnus ignorés) ; un
rapport TLS enveloppé dans `multipart/related` est lu (Mox exige `multipart/report`). Cas de Mox
sans équivalent ici (lecture réseau, DANE, DNS) : transposés dans `lyxal_mail`
(`tests/it/mox.rs`).

## Anti-spam (`lyxal_mail_proto::spam`, sous-lot 11a)

Analyse d'un message **sans entrée-sortie**, portée de Stalwart `spam-filter` (commit `3adead9`,
option AGPL), avec le jeu de règles `stalwartlabs/spam-filter` v3.0.8 et ses listes embarqués à
la compilation (`src/spam/data/`, jamais téléchargés). Trois temps, comme l'interprète Sieve
(plan du lot 11, §4.2) :

```rust
let rules = RuleSet::embedded()?;                       // une fois au démarrage
let texts = MessageTexts::new(&message, TextLimits::default());
let analysis = Analysis::new(&rules, &message, &texts, input); // temps 1 : CPU, sans réseau
let answers = resolve(analysis.questions()).await;      // temps 2 : chez l'appelant, sous délai
let tags = analysis.finish(&answers);                   // temps 3 : listes DNS, règles
let score = tags.score(rules.scores());                 // ou une table surchargée
let verdict = score.verdict(&thresholds);               // Ham, Junk, Quarantine, Reject
```

* **Entrée** (`SpamInput`) : adresse et nom `EHLO` du client, identité authentifiée, TLS,
  enveloppe (`SMTPUTF8`, `8BITMIME`), résultats SPF, DKIM (par signature), ARC, DMARC et
  politique, nom inverse, heure de réception (le crate ne lit l'horloge que pour l'échéance),
  domaines locaux (traités comme domaines de confiance), adresse piège (`SPAM_TRAP`), route
  locale, échéance. Types propres à Lyxal : `mail-auth` n'est jamais une dépendance.
* **Analyses** (ordre de Stalwart) : adresse IP, DMARC et ARC, `EHLO`, en-têtes, `Received`,
  `Message-ID`, `Date`, sujet, `From`, `Reply-To`, destinataires, domaines et adresses, liens,
  MIME et pièces jointes, HTML, adresse piège. Pyzor et LLM ne sont pas portés ; le classifieur
  a sa section (ci-dessous).
* **Questions** (`Question`) : existence d'une adresse ou d'un `MX` (`HELO_NORES_A_OR_MX`,
  `FROMHOST_NORES_A_OR_MX`, `HOMOGRAPH_URL`) et listes DNS (`Dnsbl { list, name }`), sans
  doublon, `MAX_QUESTIONS` (512) au plus, chaque liste interrogée pour 50 noms distincts au plus
  par sorte d'élément (`set_dnsbl_max_checks`). Réponse absente ou `Answer::Unknown` : aucune
  étiquette. Code d'une liste hors de `127.0.0.0/8` : aucune étiquette, liste rendue par
  `Tags::refused_dnsbl` (plan §4.10). Route locale : aucune question, ni contrôle IP ni `EHLO`.
* **Listes DNS désactivées par défaut** (décision J4) : `set_dnsbl_enabled(id, true)` liste par
  liste, ou `enable_upstream_dnsbl()` (réglage du jeu d'origine, essais) ; `dnsbl_scope(id)`
  rend la sorte d'élément qu'une liste interroge (bornes de l'appelant).
* **Règles** : 63 règles chargées (url, domaine, adresse, IP, en-tête, corps, composées), une
  passe dans l'ordre des priorités ; 16 listes DNS. Écartées et rendues par
  `RuleSet::discarded()` avec leur raison : `STWT_PHISHED_OPEN`, `STWT_PHISHED_TANK` (listes
  HTTP de PhishTank et OpenPhish), `STWT_BLOCKED_DOMAIN` (liste HTTP), `STWT_MSBL_EBL_EMAIL` et
  `STWT_SURBL_HASHBL_DOMAIN` (zone calculée par `hash()`, hors de la liste fermée). `key_exists`
  ne lit que les listes embarquées : `trusted-domains`, `url-redirectors`,
  `stwt_disposable_domains` (domaines jetables, 64 322) et `stwt_free_domains` (vide : aucune
  liste sous licence connue ; `replace_list` la remplit) ; toute autre liste vaut faux.
* **Moteur d'expressions** (`spam::expr`) : sous-ensemble de celui de Stalwart, lu en notation
  polonaise inverse et évalué sur une pile, liste fermée de fonctions (`FUNCTIONS`) ; `hash`,
  `matches`, variables système et constantes nommées refusées à la lecture ; 4 096 octets au
  plus.
* **Score** (`ScoreTable`, `Score`, `Thresholds`, `Verdict`) : table `scores.txt` du jeu,
  complétée par `lyxal_scores.txt` (réputation et listes d'expéditeurs, posées par `lyxal_mail`)
  (surchargeable par `set`), étiquettes `X_*` sans point omises de la liste, `reject` ou
  `discard` d'une étiquette ⇒ `Verdict::Reject` ; pourcentage de `spamtest` selon la formule de
  Stalwart (50 au seuil « Junk ») ; `probability_tag` pour le classifieur.
* **Bornes** : texte des parties (`TextLimits` : 256 Kio de corps, 64 Kio par pièce jointe,
  1 Mio par message), questions, comparaison des destinataires deux à deux limitée aux 100
  premiers, échéance relue entre deux analyses et avant chaque règle (`SpamInput::deadline`,
  `Tags::timed_out`). Aucun `unsafe`, aucun arrêt sur une entrée quelconque.

Non portés (plan §3.2, `SOURCES.md` §16) : suivi des redirections des liens raccourcis (aucune
requête HTTP, décision J3), Pyzor, LLM, pays et ASN de l'adresse IP, DKIM2.

### Classifieur (`lyxal_mail_proto::spam::classifier`, sous-lot 11d)

Régression logistique FTRL-Proximal sur des traits hachés, portée de Stalwart (`nlp`,
`spam-filter`). Aucune cryptographie ni entrée-sortie dans ce crate : la fonction d'empreinte à
clé est remise par l'appelant (HMAC-SHA256 de `lyxal_mail`, décision J16).

```rust
let tokens = analysis.tokens();                       // après le temps 1 ; None : échéance dépassée
let features = tokens.features(|token| keyed(token))?; // 64 bits par jeton, rangeables
trainer.fit(&samples, epochs(least_seen));            // état complet (z, n), apprentissage
let classifier = trainer.classifier();                // poids seuls
let base = classifier.base(&features);                // part de l'organisation, une fois
let probability = classifier.probability(base, &features, account); // puis chaque compte
let tag = probability_tag(probability);               // PROB_SPAM_* / PROB_HAM_*
```

* **Jetons** (`MessageTokens`, `MAX_TOKENS` 10 000) : racines des mots (langue par `text`, mots
  vides retirés, bigrammes des langues sans espaces), adresses, liens, nombres, types des
  parties, `EHLO`, nom inverse, chacun sous son emplacement ; triés, sans doublon. Ils ne
  quittent jamais la mémoire. `MessageTokens::read` les tire aussi d'un message rangé.
* **Traits** (`MessageFeatures`) : empreinte de 64 bits et poids de chaque jeton (12 octets),
  indépendants de la taille du modèle. Chaque jeton compte deux fois : pour l'organisation et
  pour le compte.
* **Modèle** (`Trainer`, `Classifier`, 2^16 à 2^22 cases) : hyperparamètres de Stalwart ;
  résultat déterministe ; fichier dense ou creux, relu sans confiance (taille, bornes, valeurs
  finies ; intégrité par le chiffrement authentifié de `lyxal_storage`).

`src/spam/tests/classifier.rs` rejoue les cas `classifier` et `classifier_features` de Stalwart
0.15.5 (écarts : numéro d'AS, dictionnaires chinois et japonais, racines sans accents).

### Corpus de Stalwart 0.15.5 et règles

`src/spam/tests/corpus.rs` rejoue 18 fichiers `.test` du corpus publié avec Stalwart 0.15.5
(`tests/corpus/stalwart-antispam/`, AGPL-3.0-only) avec les analyses, les listes et les réponses
DNS simulées de son banc : 235 cas, dont 16 écarts écrits un par un avec leur raison (liste
figée des domaines jetables, redirections non suivies, règles écartées, Pyzor), contrôlés à
l'identique ; les cas `combined` comparent aussi la liste triée des points et le score total.
Pyzor et LLM ne sont pas transposés. `src/spam/tests/rules.rs`
vérifie le nombre de règles et de listes, les écartées, et que **chaque règle se déclenche**
au moins une fois (corpus et 22 messages construits ; `HAS_QR_CODE`, étiquette du jeu v3.0.8
qu'aucune analyse du commit `3adead9` ne pose, est posée à la main pour ses deux règles).

### Mesures (sous-lot 11a)

`tests/spam_measures.rs` (`#[ignore]`, profil optimisé, machine des lots 9 et 10) :

| Mesure | Relevé | Objectif (plan §12) |
| :--- | :--- | :--- |
| Temps 1 et 3 d'un message de 10 Kio (texte et HTML, 10 liens), lecture MIME comprise | p50 137 µs, p95 162 µs | p95 ≤ 5 ms |
| Message de 1 Mio (256 Kio de texte et HTML, pièce jointe de 768 Kio) | p50 4,6 ms, p95 5,5 ms | ≤ 50 ms |
| Compilation du jeu de règles et des listes | p50 9 ms, p95 38 ms, max 74 ms | ≤ 100 ms |

Cas hostile de `tests/spam.rs` : 20 000 destinataires dans 20 000 champs `To` (750 Kio) en
64 ms (26,7 s avant la borne des 100 destinataires comparés deux à deux).

### Conformité sur corpus (sous-lot 11f)

`tests/spam_corpus.rs` (`#[ignore]`) juge le corpus public de SpamAssassin, récupéré hors du dépôt
par `scripts/sources/fetch_sources.sh --spam-corpus` : règles seules, puis avec le classifieur
appris sur une moitié et éprouvé sur l'autre. Résultats et limites : README de `lyxal_mail`,
« Lot 11 : conformité et mesures ».

## Syntaxe JMAP (`lyxal_mail_proto::jmap`, sous-lot 12b)

Lecture et écriture de JMAP, **sans base, réseau ni horloge**, écrites d'après les RFC. L'exécution
des méthodes appartient à `lyxal_mail`. Deux sous-modules :

* **`jmap::core`** (RFC 8620, 8887, 9749) ne sait rien du courrier, pour servir aussi les agendas et
  les contacts : JSON sous bornes (`json`), requête et réponse (`request`), références `#x` et
  pointeurs (`pointer`), erreurs de requête, de méthode et d'objet (`error`), arguments communs des
  méthodes (`method`), `PatchObject` (`patch`), filtre postfixe (`filter`), objet session
  (`session`), notifications (`push`), trames WebSocket (`websocket`) ;
* **`jmap::mail`** (RFC 8621, 9425, 9661) : noms et capacités des 34 méthodes (`method`), objets
  (`mailbox`, `thread`, `identity`, `submission`, `vacation`, `sieve`, `quota`, `snippet`),
  propriétés d'un message (`email`), formes des champs d'en-tête (`header`, `address`), découpage du
  corps (`body`), filtre et tri d'`Email/query` (`search`), message à créer (`draft`, `build`),
  identifiants de blob (`blob`).

Règles à connaître pour s'en servir :

* `Fields` lit un objet membre par membre et réunit les noms faux. Un argument ou une propriété
  inconnus sont refusés, jamais ignorés ;
* un message est dans **un seul dossier** (décision J1) : deux `mailboxIds` donnent
  `tooManyMailboxes` ;
* un `blobId` porte sa source : `M<message>`, `U<téléversement>`, `P<1-2>_M<message>` pour une partie ;
* `BodyStructure::property` rend `ContentNeeded` quand il lui faut des octets que la structure
  rangée n'a pas : champs d'en-tête ou texte d'une partie. La taille décodée est lue avec le message
  (`BodyPart::decoded_size`). L'appelant lit alors le fichier ;
* `mail::decode` décode une partie au fil de la lecture et `mail::preview` tire l'aperçu d'un début de
  texte ou de HTML ;
* le découpage `textBody` / `htmlBody` / `attachments` suit l'algorithme de la RFC 8621 §4.1.4 sans
  récursion. Les parties que ce code laisserait de côté vont dans `attachments` : aucune ne se perd ;
* `SearchProgram` a la forme du programme de `fn::mail_message_search` de `lyxal_mail` (nœuds postfixes,
  `and` et `or` à deux opérandes), avec les critères de dossier, de fil et de pièce jointe en plus ;
* `mail::highlight` marque les mots cherchés dans un texte comme l'index les trouve (forme, racine
  ou début) et rend du HTML échappé, jamais coupé au milieu d'une marque ou d'une entité ;
* `Draft::build` reçoit de l'appelant l'identifiant du message, la date et le début des séparateurs
  de parties, **tiré au sort pour chaque message**. Un blob est écrit en base64, à l'octet près ; un
  message joint reste tel quel s'il est transportable (lignes de 998 octets, CRLF, pas d'octet nul).

| Borne | Valeur |
| :--- | :--- |
| Requête (`CoreLimits`) | 10 000 000 octets, 16 appels, 500 objets par appel |
| JSON | 32 niveaux, 200 000 valeurs, membre répété refusé |
| Référence de résultat | 5 000 éléments, 20 000 valeurs parcourues, 512 Kio ; 8 par appel |
| Pointeur | 32 segments |
| Filtre d'`Email/query` | 1 000 nœuds, 32 niveaux, 32 critères de texte, texte de 1 024 octets, 32 mots |
| Tri | 16 critères |
| Propriétés demandées | 256 |
| Mots-clés d'un message | 1 000 |
| Message à créer | 1 000 parties, 20 niveaux, taille donnée par l'appelant |

## SASL commun (`lyxal_mail_proto::sasl`, lot 8)

`decode_element` (Base64, `=` réponse vide, `*` annulation, 1 024 octets encodés au plus),
`parse_plain` et `read_plain` (`[authzid] NUL authcid NUL passwd`, `authzid` différent de
`authcid` refusé), `Credentials` (mot de passe en `Zeroizing<Vec<u8>>`, `Debug` masqué),
`SaslData`. Employé par `smtp::AuthExchange` (`AUTH PLAIN` et `LOGIN`), par la session IMAP
pour `LOGIN` et `AUTHENTICATE PLAIN` (réponse initiale de `SASL-IR` ou ligne après `+`) et par la
session POP3 pour `USER` / `PASS` et `AUTH PLAIN` (sous-lot 9e).

## Essais

`cargo test -p lyxal_mail_proto` :

* `tests/mime_messages.rs` : messages écrits pour Lyxal — enveloppe, groupes, mots encodés
  (UTF-8, ISO-8859-1, Shift_JIS), en-têtes repliés, date et décalage, `multipart` imbriqués et
  positions relues dans le message brut, RFC 2231, message joint non encodé et encodé, digest,
  avis de non-remise, messages tronqués ou mal formés, refus, limites (5 000 parties sous une
  limite relevée), imbrication profonde (200 000 messages joints en clair, 50 000 cachés dans un
  message joint en base64, 990 `multipart`) sur une pile de 2 Mio, sous les limites par défaut
  et les plus hautes ;
* `tests/mime_corpus.rs` : corpus de `mail-parser` 0.11.9 (`tests/corpus/mail-parser/`, messages des
  RFC et mal formés), y compris chaque préfixe des premiers messages ;
* `tests/mime_properties.rs` : propriétés `proptest` (aucun arrêt, positions dans les bornes,
  limites tenues) sur des octets quelconques et sur des assemblages de fragments MIME ;
  `PROPTEST_CASES` augmente le nombre de cas (200 000 passés lors de la création) ;
* `tests/smtp_commands.rs` : toutes les commandes et leurs paramètres, chemins (guillemets, route
  source, adresses littérales, `Postmaster`, longueurs), `SMTPUTF8`, refus et réponses d'erreur ;
* `tests/smtp_receiver.rs` : CRLF strict, chaque point de découpage d'un flux, limite de ligne
  exacte, 64 Mio sans LF sans croissance de la mémoire, `PIPELINING`, aucune lecture au-delà de
  `STARTTLS`, `DATA` et `BDAT` ;
* `tests/smtp_data.rs` : bourrage, fin `CRLF.CRLF` seule, variantes de contrebande, octet nul,
  dépassement de taille, morceaux `BDAT`, cas de Mox `smtp/data_test.go` transposés ;
* `tests/smtp_responses.rs` : réponses sur une et plusieurs lignes, codes étendus, assainissement,
  réponse à `EHLO` (S5, dépôt authentifié), forme `Diagnostic-Code` ;
* `tests/smtp_corpus.rs` : dialogues tirés des RFC 5321, 2920, 3030, 1870, 3207, 3461, 6531
  (`tests/corpus/smtp/`) lus sous plusieurs découpages ; réponses du serveur relues par le
  `ReplyReader` du client ;
* `tests/smtp_client.rs` (lot 6) : réponses sur une et plusieurs lignes, codes étendus annoncés ou
  non, lignes trop longues, 1 000 lignes, CR et LF isolés, une réponse à la fois ; extensions de
  `EHLO` ; commandes écrites (paramètres DSN en xtext, `ORCPT` relayé puis décodé, refus de CR
  et LF, `AUTH PLAIN`) ; bourrage ; cas de Mox `smtpclient/client_test.go` transposés ;
  propriétés `proptest` (bourrer puis lire par le `DataReceiver` du lot 5 redonne les octets ;
  aucune fin isolée ne passe ; une réponse écrite par `Response::write_to` est relue à
  l'identique ; aucun arrêt du lecteur) ;
* `tests/smtp_auth.rs` (lot 6) : commande `AUTH`, échanges `PLAIN` et `LOGIN`, Base64 invalide,
  `authzid` différent, annulation, longueurs, masquage, `AUTH=`, `REQUIRETLS` lu (sans valeur,
  une fois) ;
* `tests/dsn.rs` (lot 6) : avis écrits puis relus (cas de Mox `dsn/dsn_test.go` transposés,
  variante internationale, tous les champs et actions, `RET=FULL` et sa limite, textes distants
  injectés), avis de forme Postfix, lectures tolérantes (Base64, quoted-printable, LF, groupes
  illisibles), refus et limites ; propriétés `proptest` (un avis écrit est relu à l'identique ;
  aucun arrêt de la lecture) ;
* `tests/smtp_properties.rs` : propriétés `proptest` (aucun arrêt ; une commande par LF quel que
  soit le découpage ; fin de `DATA` sur la première occurrence de `CRLF.CRLF` seulement, contenu
  et fins isolées conformes à un modèle ; aller-retour du bourrage ; `BDAT` exact ; limite de
  ligne) ; 50 000 cas passés lors de la création ;
* `tests/imap_receiver.rs` (lot 8) : découpage, chaînes et échappements, signes de `FETCH`,
  une commande à la fois, littéraux synchronisés (attente, acceptation, refus), littéraux non
  synchronisés lus ou refusés (`LITERAL-`, fermeture), littéral trop grand refusé avant
  lecture, reprise après une erreur (ligne sautée, littéral non synchronisé compris), annonce
  illisible, étiquette, `UID`, extensions écartées, octet nul, bornes de ligne, de commande
  avant authentification et de nombre de littéraux, lignes brutes, `Debug` et réponses sans
  recopie ;
* `tests/imap_commands.rs` (lot 8) : chaque commande, exemples des RFC 9051 (§8), 7162, 5258,
  5819, 6154 ; cas de Mox `imapserver/*_test.go` transposés (commandes acceptées et refusées
  pour leur syntaxe) ; noms en UTF-7 modifié et UTF-8 ; arbre de `SEARCH` et ses bornes ;
  ensembles de séquences ; `SORT`, `UID SORT`, `ESORT` et `THREAD` (exemples des RFC 5256 §4 et
  5267, `REVERSE`, `CHARSET` connu, décodé ou inconnu, refus de syntaxe, bornes ; sous-lot 9d) ;
* `tests/imap_responses.rs` (lot 8) : réponses d'état et codes, capacités, `SELECT`, `LIST` et
  `STATUS`, `ESEARCH`, `EXPUNGE` et `VANISHED`, `QUOTA`, `FETCH` (dont en-têtes de littéral en
  flux), `ENVELOPE` et `BODYSTRUCTURE` depuis des messages lus par `mime`, règles de guillemets
  et de littéraux, cas de Mox `utf7_test.go`, dates ; capacités du tri et des fils (9d) ;
* essais unitaires du sous-lot 9d : clés de tri (`mime::sort`), sujet de base et marque de
  réponse de la RFC 5256 §2.1, réponses `* SORT`, `* ESEARCH` dans l'ordre du tri et `* THREAD`
  (exemples de la RFC 5256 §4, chaîne de 100 000 messages écrite sans récursion), algorithmes de
  fil (`REFERENCES` : exemple de la RFC 5256 §4, parent manquant, réunion par sujet, boucles,
  doublons, `In-Reply-To` ; `ORDEREDSUBJECT` ; chaîne de 100 000 réponses) ; mesure `#[ignore]`
  `measure_threads_of_100_000_messages` ;
* `tests/pop3_receiver.rs` et essais unitaires de `src/pop3/` (sous-lot 9e) : chaque commande,
  refus (inconnue, `APOP`, arguments absents ou en trop, numéro 0, hors bornes ou à onze
  chiffres, UTF-8 invalide, LF seul, CR isolé, octet nul), lignes trop longues sautées par
  morceaux, `AUTH` et ligne SASL plus longues, lignes vides, `Debug` sans mot de passe ;
  réponses et capacités selon l'état ; bourrage (points, LF isolés, fin) et `TOP` (zéro ligne,
  `n` lignes, LF seuls, en-têtes seuls) ; dialogue de la RFC 1939 §10 lu sous chaque découpage ;
  propriétés `proptest` (bourrage en flux égal à un bourrage de référence octet par octet quel
  que soit le découpage, aucune ligne `.` avant la fin ; `TOP` indépendant du découpage ;
  récepteur sans arrêt et indépendant du découpage sur des octets quelconques et sur des
  commandes assemblées) ;
* `tests/imap_properties.rs` (lot 8) : propriétés `proptest` (nom UTF-8 → UTF-7 modifié → UTF-8
  inchangé ; aucun découpage ne change le résultat du récepteur ; aucun arrêt sur des octets
  quelconques ; chaîne écrite puis relue par le récepteur ; ensemble de séquences et mot-clé
  écrits puis relus) et cas de découpage trouvés par le fuzzing ;
* `fuzz/` : cibles `cargo fuzz` `mime_parse` (lot 4), `smtp_request` et `smtp_data` (lot 5),
  `smtp_reply` (réponses, extensions, réécriture relue à l'identique, bourrage relu par le
  serveur) et `dsn_parse` (avis, échanges `AUTH`) (lot 6), `imap_receiver` (même résultat quel
  que soit le découpage, littéraux acceptés ou refusés), `imap_command`, `imap_sequence_set`,
  `imap_search` (profondeur et nœuds bornés) et `imap_utf7` (lot 8), `pop3_request` (sous-lot
  9e : récepteur et bourrage indépendants du découpage), `sieve_compile` (aucun arrêt, même
  résultat à la seconde compilation) et `sieve_run` (script et message tirés des octets,
  réponses aux demandes tirées des octets, exécution toujours terminée, garde implicite seule
  après une erreur) (sous-lot 10a), `managesieve_request` (sous-lot 10d : même résultat quel
  que soit le découpage, littéraux gardés ou refusés, réponse SASL, réponses d'erreur d'une
  seule ligne), `spam_analyze` (sous-lot 11a : message, entrée et réponses aux questions tirés
  des octets, analyse toujours terminée, questions bornées) et `spam_expr` (expressions
  quelconques compilées et évaluées sans arrêt), `jmap_request` (requête lue, réécrite et relue à
  l'identique, trames WebSocket, identifiants de blob), `jmap_reference` (résultat dans les bornes),
  `jmap_patch` (seules les propriétés nommées changent, une seconde application ne change rien),
  `jmap_filter` (programme borné, même réponse que le filtre d'origine) et `jmap_message` (message
  créé puis relu, sujet et texte gardés ; message quelconque lu avec toutes ses propriétés)
  (sous-lot 12b, dictionnaire `fuzz/jmap.dict`), `jmap_snippet` (sous-lot 12d : extrait borné, marques
  fermées, aucun autre HTML), `sieve_absence` (sous-lot 12g : textes et message reçu quelconques,
  script toujours compilé, une réponse au plus, relue, chaque en-tête une fois), paquet hors du workspace ;
  lancées par la CI (`scripts/ci/groupware_fuzz.sh lyxal_mail_proto`) : 30 s par cible sur une
  demande qui touche le crate, 600 s chaque semaine ; une heure par cible au lot 21
  (`cargo +nightly-2026-10-20 fuzz run <cible>`). Au lot 8, `imap_receiver` a trouvé une
  dépendance du point d'arrêt d'une borne au découpage de l'entrée (corrigée, couverte par un
  essai), puis a tourné 120 s sans incident ; les quatre autres cibles IMAP, 60 s sans incident.
  Sous-lot 9c (60 s par cible, contrôles de dépassement actifs) : aucun arrêt — `extract_pdf`
  182 092 exécutions, `extract_rtf` 865 177, `extract_zip` 530 458, `extract_ooxml` 292 321,
  `extract_odf` 529 843, `extract_epub` 416 248. Sous-lot 9e : `pop3_request`, 436 163
  exécutions, aucun arrêt. Sous-lot 10a (120 s par cible) : `sieve_compile` 1 578 154
  exécutions, `sieve_run` 692 540 exécutions, aucun arrêt. Sous-lot 10d : `managesieve_request`,
  587 716 exécutions en 60 s, aucun arrêt (un premier passage a trouvé une boucle de la cible
  elle-même, qui relisait le récepteur fermé après une erreur fatale ; cible corrigée).
  Sous-lot 11a (60 s par cible) : `spam_analyze` 144 452 exécutions, `spam_expr` 2 642 825
  exécutions, aucun arrêt. Sous-lot 12b (60 s par cible,
  300 s pour `jmap_message`, graines tirées des exemples des RFC) : `jmap_request` 1 402 167
  exécutions, `jmap_reference` 3 392 580, `jmap_patch` 2 503 026, `jmap_filter` 2 937 280,
  `jmap_message` 518 539, aucun arrêt (l'assertion de `jmap_patch` était fausse au premier
  passage : cible corrigée). Sous-lot 12d : `jmap_snippet` 163 660 exécutions en 120 s,
  `jmap_message` 179 729 en 60 s, aucun arrêt. Sous-lot 12g : `sieve_absence` 489 057
  exécutions en 300 s, aucun arrêt.
* `tests/sieve.rs` (sous-lot 10a) : exemples des RFC 5228, 5229, 5230, 5231, 5232, 3894, 5173,
  5233, 5235, 5293, 5429, 5490, 6609 et 7352 ; extensions refusées et `include :global` ;
  position des erreurs ; borne de la taille du script ; bornes d'instructions, de mémoire,
  d'échéance, d'inclusions et de redirections (garde implicite seule, aucun arrêt) ; résumé ;
  contrôles de la réponse d'absence (`List-*`, `Precedence`, `Auto-Submitted`, `<>`,
  `MAILER-DAEMON`, destinataire absent) ; en-têtes protégés d'`editheader` ; référence arrière
  refusée ; sous-adressage coupé ; demandes `Include`, `MailboxExists`, `Seen` ; octets
  quelconques compilés sans arrêt ; paramètres DSN et `deliverby` refusés, `extracttext` hors
  de `foreverypart` ou sans `variables` refusé (sous-lot 10e) ;
* JMAP (sous-lot 12b, essais dans `src/jmap/`) : exemples des RFC 8620, 8621, 8887, 9425, 9661 et
  6901 rejoués ; découpage du corps comparé, sur des arbres tirés au hasard, à l'algorithme récursif
  de la RFC 8621 §4.1.4 transposé ligne à ligne ; brouillons de la RFC construits puis relus par
  `mime::parse` ; chaque refus et chaque borne ;
* suite Pigeonhole (fonctionnalité `sieve-testsuite`) et mesures de l'interprète : section
  « Interprète Sieve » ci-dessus.
* anti-spam (sous-lot 11a) : corpus de Stalwart 0.15.5 et déclenchement de chaque règle
  (`src/spam/tests/`, section « Anti-spam » ci-dessus) ; `tests/spam.rs` par l'API publique —
  trois temps, réponses absentes, route locale, listes DNS désactivées par défaut, code hors de
  `127.0.0.0/8` refusé, questions bornées, échéance, score et verdict, expressions refusées,
  messages hostiles (1 Mio, imbrication, 20 000 destinataires, octets quelconques et mutés) sans
  arrêt ; mesures `tests/spam_measures.rs`.
* mesures du texte des pièces jointes (sous-lot 9c, essai `#[ignore]`
  `measure_a_five_mebibyte_pdf_and_docx`, profil optimisé, machine de 4 cœurs partagée) : PDF de
  4 Mio (1 200 pages, 3,4 Mio de texte) lu en 160 ms en médiane, 181 ms au pire (objectif ≤ 1 s
  pour 5 Mio : tenu) ; DOCX du même texte en 8 ms ; en profil de développement, bombe XML de
  32 Mio dans un DOCX de moins de 1 Mio et 64 Mio de zéros d'un flux PDF arrêtés au budget de
  2 Mio, 200 000 niveaux d'imbrication XML et RTF lus sans débordement de pile, échéance passée :
  lecture arrêtée.

### Oracle différentiel `imap-codec` (`tools/imap_oracle/`, décision I27)

Paquet hors du workspace (son propre `[workspace]`, `Cargo.lock` gardé), seul à dépendre
d'`imap-codec` (`=1.0.0`, crates.io, `MIT OR Apache-2.0`, vérifié le 30 novembre 2026 ;
fonctionnalités `ext_condstore_qresync` et `starttls`, fins de ligne strictes) ; lancé à la main
(`cargo run --release` dans le dossier). Il fait relire par `imap-codec` chaque réponse écrite par
`imap::response` (codes, capacités, `SELECT` rev1 et rev2, `LIST` / `LSUB` / `STATUS`, `SEARCH`,
`ESEARCH`, `EXPUNGE`, `VANISHED`, `QUOTA`, `FETCH` de chaque élément, `ENVELOPE` et
`BODYSTRUCTURE` des 33 messages lisibles du corpus, UTF-7 modifié et UTF-8, salutation,
continuation ; `SORT`, `ESORT` et `THREAD` au sous-lot 9d) et compare l'accueil de 67 commandes
(dont 16 fautives) par les deux analyseurs.

Résultat du 30 novembre 2026 : **240 réponses relues sans erreur, 0 désaccord** ; 23 cas à part,
tous expliqués : réponses d'extensions qu'`imap-codec` 1.0.0 ne lit pas (`ESEARCH`, `VANISHED`,
`ID`, `NAMESPACE`, données étendues et `OLDNAME` de `LIST`, `HIGHESTMODSEQ` de `STATUS`, `MODSEQ`
de `FETCH` et de `SEARCH`, `STATUS=SIZE` et `DELETED`, `OBJECTID`, `BINARY`, noms UTF-8 de
`UTF8=ACCEPT`), commandes de `CONDSTORE` qu'il ne lit pas (`(CONDSTORE)`, `SEARCH MODSEQ`,
`CHANGEDSINCE`), et deux refus voulus de Lyxal, plus strict que lui : drapeau système inconnu
dans `STORE` (`\Inconnu`, `BAD`) et `STATUS INBOX ()` (la grammaire exige un élément). Ces
réponses-là n'ont donc pas d'oracle indépendant (`imap-codec` 2.0, encore en version alpha, à
essayer quand il sera stable : `ROADMAP.md`).

Passage du 2 décembre 2026 (sous-lot 9d) : **240 réponses relues sans erreur, 0 désaccord sur
67 commandes** ; 32 cas à part, les 23 ci-dessus et 9 du tri et des fils : `imap-codec` 1.0.0
n'a aucune extension de tri ni de fil (réponses `* SORT`, `* SORT … (MODSEQ n)`, `* ESEARCH` de
`ESORT`, `* THREAD` en arbre, et commandes `SORT`, `UID SORT`, `SORT RETURN`, `THREAD`,
`UID THREAD`, non comparées) ; les deux commandes fautives (`SORT DATE …` sans parenthèses,
`THREAD` sans algorithme) sont refusées par les deux. Le tri et les fils n'ont donc pas d'oracle
`imap-codec` : leurs réponses sont vérifiées sur les exemples de la RFC 5256 §4 par les essais, et
par `imaptest` (scripts `sort`, `thread`, `esort` et voisins, passage du sous-lot 9f : README de
`lyxal_mail`, « Conformité : `imaptest` »).

## Licence

`license = "AGPL-3.0-only"` dans son propre `Cargo.toml` (décision P2), et non la licence
`MIT OR Apache-2.0` du workspace : le crate reçoit le code écrit sur le modèle des crates de
Stalwart (`smtp-proto` au lot 5 ; `imap-proto`, `text-extract`, `pop3`, `sieve` (sous-lot 10a),
`managesieve` (sous-lot 10d), `smtp-report` (sous-lot 7a) ensuite,
publiés sous `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue) et de Mox (MIT). Les
parties de Stalwart sous `LicenseRef-SEL` seule ne sont jamais utilisées (décision F5). La
syntaxe SMTP (`SOURCES.md` §4) et la syntaxe JMAP (§17) ne recopient aucune ligne de Stalwart ; la syntaxe IMAP est portée
de `imap-proto`, chaque fichier gardant la mention de droit d'auteur de Stalwart et l'option
`AGPL-3.0-only` (`SOURCES.md` §6), comme `text-extract` (§8), `pop3` (§9), `sieve` (§10) et
`managesieve` (§11), `smtp-report` (§12) et `spam-filter` (§16) ; le jeu de règles
`stalwartlabs/spam-filter` embarqué reste sous `MIT OR Apache-2.0` (`LICENSES/MIT-spam-filter.txt`,
`Apache-2.0.txt`), la liste des domaines jetables sous MIT (`LICENSES/MIT-disposable-email-domains.txt`),
le corpus d'essai de Stalwart 0.15.5 sous `AGPL-3.0-only` ;
la suite Pigeonhole (LGPL-2.1) n'est jamais copiée : le banc la lit dans `.sources/` ; le corpus
d'essai repris de
`mail-parser` reste sous MIT (`LICENSES/MIT-mail-parser.txt`), les cas d'essai transposés de Mox
aussi (`LICENSES/MIT-Mox.txt`). Exception nommée dans `deny.toml` ; aucun paquet sous licence
permissive ne dépend de ce crate (`scripts/ci/check_agpl_isolation.py`).

## Dépendances

`mail-parser` 1.0.1 (`Apache-2.0 OR MIT` ; dépendances `encodify`, `hashify`, `memchr`,
`simdutf8`, `encoding_rs`), `memchr` 2 (`Unlicense OR MIT`, syntaxe SMTP), `base64` 0.22
(`MIT OR Apache-2.0`, `AUTH`, avis et clés push de JMAP), `zeroize` 1 (`Apache-2.0 OR MIT`, effacement des mots de
passe lus), `encodify` 1.0.2 (`Apache-2.0 OR MIT`, UTF-7 modifié des noms de dossiers IMAP ;
déjà dans l'arbre par `mail-parser`), `unicode-segmentation`, `unicode-normalization`,
`rust-stemmers` (déjà dans l'arbre) et `whatlang` 0.18 (MIT, index plein texte, lot 9b), `time`,
`thiserror` ; pour l'interprète Sieve (sous-lot 10a) : `bumpalo` (arène bornée), `ahash`,
`smallvec`, `hashbrown`, `regex` (sans références arrière) et `mail-builder` 2.0.1 (réponse
d'absence, `Message-ID`, message créé par JMAP), tous `MIT OR Apache-2.0` ou `Apache-2.0 OR MIT` ; pour les rapports
reçus (sous-lot 7a) : `quick-xml` 0.42 (MIT), `serde` et `serde_json` (`MIT OR Apache-2.0`, aussi JMAP) ;
pour l'anti-spam (sous-lot 11a) : `decancer` 4.0.0 (MIT) et `unicode-security` 0.1.3
(`MIT OR Apache-2.0`, avec `unicode-script`), paquets nouveaux, `psl` 2.1, `idna` 1.1, `http` 1,
`infer` 0.22 (sans fonctionnalité par défaut) et `toml` (lecture des règles), déjà dans l'arbre ; en essai,
`proptest`. Aucun crate Lyxal, aucune crate
cryptographique (`mail-auth` n'est jamais une dépendance).

Consommateurs : `lyxal_mail` (dépôt d'un message, lot 4 ; session SMTP, lot 5 ; envoi, dépôt
authentifié et avis, lot 6 ; termes de l'index plein texte, lot 9 ; session ManageSieve,
sous-lot 10d ; rapports reçus, sous-lot 7a ; étape anti-spam de la remise, sous-lot 11c) et
`apps/lyxal-groupware`. `lyxal-server`
ne le lie pas.

## Documents

* [`SOURCES.md`](SOURCES.md) — provenance : sources figées, tri du code propriétaire, éléments repris.
* [`ROADMAP.md`](ROADMAP.md) — lots à venir, essais réels à faire.
* Étude des sources : [`crates/lyxal_mail/RECHERCHE_SOURCES.md`](../lyxal_mail/RECHERCHE_SOURCES.md).
