# Feuille de route — `lyxal_mail_proto`

Évolutions à venir du crate. Son état (lecture MIME, lot 4 ; syntaxe SMTP, lot 5 ; client SMTP,
`AUTH` et avis de non-remise, lot 6 ; syntaxe IMAP, SASL commun, texte pour la recherche et
oracle `imap-codec`, lot 8 ; termes de l'index, texte des pièces jointes, tri et fils, syntaxe
POP3, conformité, lot 9 ; interprète Sieve, syntaxe ManageSieve, conformité Pigeonhole, lot 10 ;
rapports DMARC et TLS reçus et émis, politiques MTA-STS, découverte TLS-RPT, `REQUIRETLS` et
cas de Mox transposés, lot 7 ; moteur d'analyse anti-spam, sous-lot 11a) est décrit par
le [`README.md`](README.md), la provenance
de ses sources par [`SOURCES.md`](SOURCES.md). Le programme est décrit par
`implementation_plan.md` à la racine du dépôt ; chaque lot a son propre plan, validé par le CTO
avant toute ligne de code (`.agents/AGENTS.md` §3).

## Lots du programme, dans l'ordre

| Lot | Contenu pour ce crate | Source | Prérequis |
| :- | :--- | :--- | :--- |
| 21 — Durcissement et conformité | Fuzzing des analyseurs, corrections | Bancs de Mox transposés | lots 12, 20 |
| 22 — Essais réels et clôture | Audit `lyxal-audit`, `README.md` et `SOURCES.md` définitifs | — | lot 21, moyens P11 |

## Syntaxe JMAP : points ouverts (sous-lot 12b)

* **Ordre en arbre des dossiers** (`sortAsTree`, `filterAsTree`), mise en valeur des extraits de
  recherche et aperçu d'un message : écrits avec les méthodes qui les servent (sous-lots 12c, 12d
  et 12g).
* **Tris `allInThreadHaveKeyword` et `someInThreadHaveKeyword`** d'`Email/query` : refusés
  (`unsupportedSort`), à ajouter si un client les demande.
* **Cœur pour les agendas et les contacts** (lot 20) : `jmap::core` est prêt, leurs types restent à
  écrire.
* **Fuzzing** : cibles `jmap_*` lancées brièvement à leur création, longuement au lot 21.

## Rapports et politiques TLS : points ouverts (lot 7, réalisé)

Lecture et écriture des rapports, politiques MTA-STS, découverte TLS-RPT et `REQUIRETLS` sont
faites ; les cas de Mox sont transposés (README, « Conformité du lot 7 »). Restent :

* **Textes des RFC 7489, 8460 et 8461** non relus en entier : nom de la pièce jointe, sujet,
  en-têtes et champs facultatifs des rapports émis, plusieurs TXT, bornes de `max_age`, à
  confronter (les grammaires des TXT ont été corrigées sur les cas de Mox).
* **ZIP** : une seule entrée lue (la première qui porte un rapport) ; un ZIP de plusieurs
  rapports n'en rend qu'un.
* **Fuzzing** des lecteurs XML, JSON, gzip et ZIP, de `parse_policy`, `discover`,
  `discover_tlsrpt` et des écritures (textes hostiles dans les noms de domaine lus) : lot 21.

## Anti-spam : points ouverts (sous-lot 11a)

* **Classifieur** : mots des langues sans espaces découpés en bigrammes, sans dictionnaire ;
  numéro d'AS de l'adresse IP non repris (aucune source embarquée). Aucune règle composée du jeu
  embarqué ne lit les étiquettes du classifieur (vérifié par un essai) : si un jeu futur en
  porte, ces règles devront être évaluées par compte.
* **Écarts du corpus** : 16 cas sur 235 diffèrent de Stalwart pour des raisons listées
  (`src/spam/tests/corpus.rs`, `SOURCES.md` §16) ; à revoir si la liste jetable figée change
  ou si les redirections sont un jour suivies (décision J3).
* **Liste des messageries gratuites** : vide par défaut (Stalwart la lit d'un service en
  ligne) ; à remplir par l'appelant (`replace_list`) ou par une liste figée décidée par le CTO.
* **Règles sans producteur** : `HAS_QR_CODE` et `MANY_INVISIBLE_PARTS` ne sont posées par
  aucune analyse du commit `3adead9` : `QR_CODE_SHORT_BODY` et `QR_CODE_LURE` ne se
  déclenchent jamais, `AUTOGEN_PHP_SPAMMY` seulement par ses autres conditions.
* **Performances** : mesurées au 11a (`README.md`, « Anti-spam ») sur la machine des essais ;
  à remesurer sur la machine de référence du CTO et sur du courrier réel (lot 22).
* **Fuzzing** : cibles `spam_analyze` et `spam_expr` lancées brièvement à leur création,
  longuement au lot 21.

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

## Interprète Sieve : points ouverts (lot 10)

* **Oracle différentiel `sieve-test`** de Pigeonhole (mêmes scripts, mêmes messages, actions
  comparées, sur le modèle de `tools/dkim_oracle/`) : non fait au lot 10, `sieve-test` absent
  de la machine des essais (paquet `dovecot-sieve` de Debian) ; à faire au lot 21.
* **Plusieurs erreurs de compilation par script** : le compilateur s'arrête à la première
  (écart accepté par le CTO, 63 tests Pigeonhole `test_error :count`) ; à reprendre seulement si
  un logiciel réel affiche la liste des erreurs.
* **Réglages de Dovecot dans le banc** (`test_config_set`) : sans effet ; relier ceux qui ont un
  équivalent dans `RunLimits` / `ExecutionParams` (sujet d'absence, en-têtes protégés, taille
  d'`editheader`) si le CTO le demande ; `spamtest`, `spamtestplus` et `virustest` avec le
  verdict de l'anti-spam (lot 11, côté `lyxal_mail`).
* **Écarts mineurs relevés par Pigeonhole** (README, « Suite Pigeonhole ») à trancher :
  `editheader` (valeur avec `NUL` acceptée à la compilation, nom de champ calculé non contrôlé à
  l'exécution), `body` sur `message/rfc822`, enveloppe à route source acceptée, variables de
  correspondance après `body`.
* **Compilation** : + 17 % en médiane sur le code d'origine (vérification du code compilé
  comprise) ; à remesurer sur la machine de référence du CTO.
* **Fuzzing** : cibles `sieve_compile`, `sieve_run` et `managesieve_request` lancées à leur
  création, longuement au lot 21.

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
| Courrier réel reçu par une boîte d'essai (indésirable et légitime) | Analyser avec `spam::Analysis` et comparer au classement de Stalwart sur les mêmes messages (sous-lot 11a) | Mêmes étiquettes hors écarts listés ; temps conformes aux objectifs du plan |
| Scripts Sieve réels exportés d'un autre serveur | Compiler et exécuter à blanc (lot 10) | Scripts acceptés ou refusés avec une erreur précise |
| Domaine d'essai publiant `rua=` et `_smtp._tls` (P11, P12) | Lire les rapports DMARC et TLS réels de Gmail, Outlook.com et Yahoo ; faire relire nos rapports émis par leurs outils (lot 7) | Aucun rapport refusé ; nos rapports acceptés par les destinataires |
