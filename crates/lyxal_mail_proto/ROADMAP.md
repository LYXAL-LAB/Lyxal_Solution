# Feuille de route — `lyxal_mail_proto`

Évolutions à venir du crate. Son état (lecture MIME, lot 4 ; syntaxe SMTP, lot 5 ; client SMTP,
`AUTH` et avis de non-remise, lot 6 ; syntaxe IMAP, SASL commun, texte pour la recherche et
oracle `imap-codec`, lot 8 ; termes de l'index, texte des pièces jointes, tri et fils, syntaxe
POP3, conformité, lot 9 ; interprète Sieve, sous-lot 10a ; syntaxe ManageSieve, sous-lot 10d)
est décrit par
le [`README.md`](README.md), la provenance
de ses sources par [`SOURCES.md`](SOURCES.md). Le programme est décrit par
`implementation_plan.md` à la racine du dépôt ; chaque lot a son propre plan, validé par le CTO
avant toute ligne de code (`.agents/AGENTS.md` §3).

## Lots du programme, dans l'ordre

| Lot | Contenu pour ce crate | Source | Prérequis |
| :- | :--- | :--- | :--- |
| 7 — Transport sûr et rapports | Formats des rapports DMARC et TLS-RPT ; paramètre `REQUIRETLS` de `MAIL FROM` lu (refusé au lot 6, décision E26) | Stalwart `smtp-report` | lot 6 |
| 10 — Sieve (10a et 10d réalisés) | Conformité de l'interprète et de ManageSieve (clients indépendants), mesures de bout en bout (sous-lot 10e) | Pigeonhole ; `sievelib`, `sieve-connect` | sous-lots 10a à 10d |
| 12 — JMAP courrier | Types JMAP (cœur, courrier) | Stalwart `jmap-proto` | lots 6, 8 |
| 21 — Durcissement et conformité | Fuzzing des analyseurs, corrections | Bancs de Mox transposés | lots 12, 20 |
| 22 — Essais réels et clôture | Audit `lyxal-audit`, `README.md` et `SOURCES.md` définitifs | — | lot 21, moyens P11 |

## Lecture MIME : points ouverts (lot 4)

* **Dates** : seule la date de `Date` est lue (`sent_at`) ; la date de réception est celle du
  dépôt (`lyxal_mail`).
* **Fuzzing** : cible `fuzz/` préparée, lancée au lot 21.

## Termes de l'index : points ouverts (sous-lot 9b)

* **Langue d'un critère** : non devinée sur quelques mots ; racines calculées dans les langues
  de la section `[search]` de l'hôte (`fr`, `en` par défaut). Un message dans une autre langue
  n'est trouvé par une forme fléchie que si sa langue est réglée.
* **Chinois et japonais** : bigrammes sans dictionnaire (un mot de trois caractères est cherché
  par ses deux bigrammes, dans n'importe quel ordre) ; à revoir avec de vrais messages (essais
  réels du lot 22 : aucun corpus réel chinois ou japonais au lot 9).
* **Fuzzing** : cible `text_terms` à créer au lot 21.

## Tri et fils : points ouverts (sous-lot 9d)

* **Comparaisons** : `i;ascii-casemap` pour le sujet de base et les parties locales (RFC 5256
  §3) ; pour `DISPLAYFROM` et `DISPLAYTO`, minuscules Unicode simples et non la comparaison
  `i;unicode-casemap` complète de la RFC 5051 (titres, décomposition) ; clés coupées à 64
  octets et sujet de base à 256 caractères (au-delà, égalité départagée par la séquence). À
  confronter aux logiciels réels (essais réels).
* **Sujet de base** : règle de la RFC 5256 §2.1 seule (décision du CTO du 2026-12-03) ; les
  préfixes de réponse d'autres langues (`AW:`, `SV:`) ne sont pas retirés, des réponses ainsi
  marquées ne sont réunies par sujet que si leurs `References` les relient. À confronter aux
  logiciels réels (essais réels).
* **Message sans en-tête ni ligne vide de tête** (`bonjour`) : refusé même au dépôt
  (`parse_deposit`) ; à revoir seulement si un logiciel réel en dépose.
* **`ORDEREDSUBJECT`** : les messages sans sujet forment un seul fil (sujet de base vide égal
  pour tous, lecture littérale de la RFC 5256 §2.1), comme Dovecot (`thread-orderedsubject`
  d'`imaptest`).
* **Oracle** : `imap-codec` 1.0.0 ne lit ni `* SORT` ni `* THREAD` ; réponses vérifiées sur les
  exemples de la RFC 5256 §4 et par `imaptest` (sous-lot 9f) ; `imap-codec` 2.0 à essayer
  quand il sera stable.
* **Fuzzing** : `SORT` et `THREAD` passent par la cible `imap_command` ; cible propre du calcul
  des fils (`imap_thread` : entrées quelconques, budget de pas, aucune récursion) à créer au
  lot 21.

## Texte des pièces jointes : points ouverts (sous-lot 9c)

* **PDF chiffrés** (question Q5) : non lus ; comptés par `lyxal_mail` (`search_pdf_encrypted`).
  Décision du CTO après les essais réels : soit rester ainsi, soit ajouter à `lyxal_crypto` un
  déchiffrement PDF (RC4, AES-128/256-CBC, MD5, SHA-2 ; déchiffrement seulement), au moins pour
  le mot de passe utilisateur vide.
* **Corpus réel** : les essais lisent des documents construits en mémoire ; à confronter à de
  vrais documents (PDF de logiciels variés, Office, LibreOffice) reçus en essais réels (lot 22 :
  aucun corpus réel au lot 9) ; extraction d'un PDF de 5 Mio mesurée au 9c sur un document
  construit (160 ms en médiane, objectif ≤ 1 s tenu), à refaire sur de vrais documents.
* **Formats non lus** : anciens formats binaires d'Office (`.doc`, `.xls`, `.ppt`), archives
  (`.zip` hors paquets bureautiques), images (aucune reconnaissance de caractères) : non prévus
  au lot 9.
* **Fuzzing** : six cibles `extract_*` lancées 60 s à leur création, longuement au lot 21 ;
  dépassements arithmétiques vérifiés par le fuzzing (contrôles actifs) et non par les lints.

## Syntaxe SMTP : points ouverts (lot 5)

* **LF isolé** : refusé partout (décision S7), plus strictement que Mox, qui l'accepte loin d'un
  point parce que des messages réels en contiennent ; à confirmer par les essais réels (lot 5,
  `crates/lyxal_mail/ROADMAP.md`) avant la mise en service.
* **Parties locales UTF-8** : gardées telles que reçues, sans normalisation NFC (Mox normalise) ;
  sans effet au lot 5 (les adresses de Lyxal sont ASCII, plan §8) ; à revoir avec le lot 13.
* **`LMTP`** : `LHLO` reconnu et refusé ; aucune syntaxe propre tant qu'aucun besoin n'existe
  (plan du lot 5, §2).
* **Fuzzing** : cibles `smtp_request` et `smtp_data` lancées 60 s à leur création, longuement au
  lot 21.

## Client SMTP, `AUTH` et avis : points ouverts (lot 6)

* **Longueur des lignes de réponse** : 512 octets, CRLF compris (RFC 5321 §4.5.3.1.5) ; une
  ligne plus longue d'un serveur distant est une erreur de protocole. À confirmer par les essais
  réels avant la mise en service (serveurs qui dépasseraient la limite).
* **`AUTH=`** (RFC 4954 §5) : lu par la syntaxe ; refusé sur le port 25 (`AUTH` non annoncé) ;
  son sort sur le dépôt authentifié est décidé par la session de `lyxal_mail` (sous-lot 6e).
* **Champs `Original-Envelope-Id` et `Original-Recipient` écrits décodés** (xtext retiré), comme
  le lisent les avis réels de Postfix : lecture des RFC 3461 §4.2, §4.4 et 3464 §2.2.1, §2.3.1
  faite de mémoire, à revérifier.
* **Lecture tolérante des avis** : formes de Postfix et de Mox couvertes par les essais ; avis
  de Gmail, Outlook.com, Yahoo et Exim à confronter aux essais réels. Seule la première partie
  `delivery-status` de l'arbre est lue (un avis qui en joint plusieurs n'est lu qu'en partie).
* **Fuzzing** : cibles `smtp_reply` et `dsn_parse` lancées 60 s à leur création, longuement au
  lot 21.

## Syntaxe IMAP : points ouverts (lot 8)

* **Tolérances de Stalwart gardées** (`SOURCES.md` §6) : LF seul en fin de ligne, blancs en fin
  de commande, échappement d'un caractère quelconque dans une chaîne ; Mox est plus strict.
  Le numéro de séquence `0` (et tout zéro en tête) n'est plus toléré : refusé à la lecture
  (`nz-number`). À confronter aux dialogues des logiciels réels (essais réels, ci-dessous).
* **Oracle `imap-codec`** (`README.md`, « Oracle différentiel ») : 0 désaccord, mais
  `imap-codec` 1.0.0 ne lit pas les réponses de 13 extensions annoncées (`ESEARCH`, `VANISHED`,
  `ID`, `NAMESPACE`, `LIST-EXTENDED`, `CONDSTORE` en partie, `STATUS=SIZE`, `OBJECTID`,
  `BINARY`, `UTF8=ACCEPT`…) : à relire par `imap-codec` 2.0 quand il sera publié en version
  stable (2.0.0-alpha.10 au 30 novembre 2026), ou par un autre analyseur indépendant (lot 21).
* **`CHARSET`** : un jeu de caractères connu de `mail-parser` est accepté et le texte cherché
  décodé (le plan annonçait `UTF-8` et `US-ASCII` seulement) ; `NO [BADCHARSET]` sans la liste
  des jeux acceptés.
* **`ENVELOPE`** : adresse sans domaine écrite avec un hôte vide (`""`, `NIL` marquant un
  groupe) ; nom affiché et sujet non ASCII réencodés en mots RFC 2047 pour une session sans
  UTF-8 (comme Stalwart) ; date rendue telle qu'écrite dans le message. À vérifier avec les
  logiciels réels.
* **`BODYSTRUCTURE`** : empreinte MD5 toujours `NIL` ; partie vide `text/plain` écrite pour un
  `multipart` sans partie lisible et pour un message joint illisible (la grammaire exige une
  partie) ; nombre de lignes 0 quand `mime` ne le connaît pas.
* **Recherche dans le texte** (`mime::search`) : minuscules Unicode simples (pas la
  comparaison `i;unicode-casemap` de la RFC 5051) ; pièces jointes non lues (servies par l'index
  plein texte, champ `a`).
* **Points de norme lus de mémoire** (à relire au lot 21) : RFC 7888 §4 (`LITERAL-`), RFC 6855
  §4 (`APPEND … UTF8 (~{n})`), RFC 7162 §3.1.5 (`MODSEQ` avec entrée de drapeau), RFC 9208
  (`DELETED-STORAGE`), RFC 8474 (`MAILBOXID`, `EMAILID`, `THREADID`), RFC 5182 §2.4 (`SAVE` avec
  `MIN` ou `MAX`), RFC 5032 (`OLDER`, `YOUNGER`).
* **Fuzzing** : cibles `imap_receiver`, `imap_command`, `imap_sequence_set`, `imap_search`,
  `imap_utf7` lancées 60 à 120 s à leur création, longuement au lot 21.

## Syntaxe POP3 : points ouverts (sous-lot 9e)

* **Clients indépendants** : pas d'analyseur POP3 comparable à `imap-codec` ; les réponses sont
  relues par `poplib` de Python et `fetchmail` (`scripts/conformance/pop3.sh`, hors CI ; passage
  du sous-lot 9f sans écart, README de `lyxal_mail`, « Conformité : clients POP3 »). Entrée en CI
  au lot 21 avec une image préparée.
* **Lignes** : `CRLF` exigé (LF seul refusé, plus strict que Stalwart), 512 octets ; confirmé
  avec `poplib` et `fetchmail` (décision du CTO après le 9e), à revoir aux essais réels avec
  d'autres logiciels (Outlook, Thunderbird, clients mobiles).
* **Fuzzing** : cible `pop3_request` lancée brièvement à sa création, longuement au lot 21.

## Interprète Sieve : points ouverts (sous-lot 10a)

* **Suite Pigeonhole** (sous-lot 10e, plan du lot 10 §11.3) : trier un par un les 228 tests en
  échec du relevé du 10a (README, « Suite Pigeonhole ») — corriger l'interprète ou le banc,
  écrire chaque écart restant dans le `README.md` ; plusieurs erreurs de compilation rendues par
  script pour `test_error :count` (le compilateur s'arrête à la première) ou écart noté ;
  `test_config_set` des réglages qui ont un équivalent (`sieve_vacation_*`, en-têtes de
  `spamtest` et `virustest`, tailles) ; oracle différentiel `sieve-test` de Pigeonhole.
* **Lecture des paramètres DSN et `deliverby`** gardée dans le compilateur alors que les
  extensions sont refusées par le profil : à retirer au 10e si aucune n'entre au profil.
* **Compilation** : + 17 % en médiane sur le code d'origine (vérification du code compilé
  comprise) ; à remesurer sur la machine de référence du CTO avec les mesures de bout en bout
  (sous-lots 10c et 10e).
* **Fuzzing** : cibles `sieve_compile` et `sieve_run` lancées 120 s à leur création, longuement
  au lot 21.

## Chiffrement des boîtes (décision C7)

Ce crate ne chiffre rien et ne lit aucune clé. Contrainte à tenir dès sa création : ses types
ne supposent jamais que le contenu d'un message est lisible par le serveur (niveaux B et C du
chiffrement, voir [`crates/lyxal_mail/ROADMAP.md`](../lyxal_mail/ROADMAP.md)).

## Essais réels à faire

Les tests automatiques n'appellent aucun service réel. Les essais réels se font sur ordre du
CTO, avec les moyens qu'il fournit (décision P11) ; secrets rangés dans `lyxal_secrets`, jamais
dans le dépôt ni dans une conversation. Chaque lot ajoute ici ses essais ; un essai réussi est
retiré de la liste et noté dans le `README.md`.

| Préalable (moyens P11) | Action | Résultat attendu |
| :--- | :--- | :--- |
| Boîtes d'essai chez Gmail, Outlook.com et Yahoo | Lire avec ce crate des messages réels reçus de ces fournisseurs (lecture MIME du lot 4) | Aucun message refusé ; pièces jointes et jeux de caractères rendus à l'identique |
| Logiciels réels : Thunderbird, Apple Mail, Outlook | Enregistrer leurs dialogues IMAP et SMTP contre le serveur d'essai (lots 5 et 8) | Toutes les commandes reçues sont reconnues ; aucune réponse refusée par le logiciel |
| Boîtes d'essai chez Gmail, Outlook.com et Yahoo ; serveurs Postfix et Exim d'essai | Envoyer vers une adresse inexistante de chacun et lire l'avis reçu par `parse_dsn` ; dialogues d'envoi enregistrés relus par `ReplyReader` (lot 6) | Chaque destinataire en échec lu avec son action et son code étendu ; aucune réponse refusée par le lecteur |
| Scripts Sieve réels exportés d'un autre serveur | Compiler et exécuter à blanc (lot 10) | Scripts acceptés ou refusés avec une erreur précise |
