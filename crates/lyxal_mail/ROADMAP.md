# Feuille de route — `lyxal_mail`

Évolutions à venir du crate (contrat réseau réalisé au lot 3, socle courrier au lot 4,
réception SMTP au lot 5, envoi au lot 6, IMAP au lot 8, recherche plein texte, tri, fils et POP3
au lot 9, filtres Sieve, ManageSieve et réponse d'absence au lot 10, transport sûr et rapports
au lot 7 : rapports DMARC et TLS reçus et émis, MTA-STS, ARC, DANE à l'envoi, `REQUIRETLS`,
anti-spam au lot 11, JMAP au lot 12).
Son objet et son état actuel sont décrits par le [`README.md`](README.md), les
études et les mesures par [`RECHERCHE_SOURCES.md`](RECHERCHE_SOURCES.md), la provenance des
sources par [`SOURCES.md`](SOURCES.md). Le programme est décrit par `implementation_plan.md` à la
racine du dépôt ; chaque lot a son propre plan, validé par le CTO avant toute ligne de code
(`.agents/AGENTS.md` §3).

## Lots du programme, dans l'ordre

| Lot | Contenu pour ce crate | Sources principales | Prérequis |
| :- | :--- | :--- | :--- |
| 13 — Administration du courrier | Routes HTTP (domaines, clés DKIM et rotation, contrôle DNS, file, quarantaine), certificats automatiques, configuration automatique des logiciels | Stalwart `common/network/{acme,autoconfig}` ; Mox `autotls` | lot 6 |
| 21 — Durcissement et conformité | Fuzzing, essais de charge, suites de conformité (décision P10), corrections | Bancs de Mox transposés | lots 12, 20 |
| 22 — Essais réels et clôture | Essais ci-dessous, audit `lyxal-audit`, procédures d'exploitation, documents définitifs | — | lot 21, moyens P11 |

## Points relevés au lot 12 (JMAP)

* **Comptes partagés** : une personne ne voit que le sien ; les droits par dossier viendront avec le
  partage. `Email/copy` et `Blob/copy` entre deux comptes sont déjà écrits et essayés.
* **Navigateurs** : ni `Bearer` ni CORS, à ouvrir avec le webmail. Bulwark et Twake Mail en ont besoin
  pour se connecter depuis une page.
* **Conformité en CI** : les deux suites publiques (`scripts/conformance/jmap.sh`) restent hors CI,
  comme `imaptest` ; entrée au lot 21 avec une image préparée. Mailtemps, application fermée, est
  essayé au lot 22.
* **Notifications vers l'écran de Lyxal.** Un navigateur ne peut pas ouvrir le WebSocket JMAP
  (`Origin` refusé, J3) et `EventSource` ne lui permet pas d'envoyer un mot de passe d'application.
  Rien ne dit aujourd'hui comment l'écran apprendra qu'un message est arrivé. Pistes, à décider avec
  le webmail : son propre serveur ouvre la connexion et la relaie à la page ; un ticket court, obtenu
  par la session interactive et lié à une origine déclarée, ouvre le WebSocket ; la page interroge à
  intervalle régulier.

## Lot 7 (réalisé) : points ouverts

Le lot 7 (rapports DMARC et TLS reçus et émis, MTA-STS, ARC, DANE à l'envoi, `REQUIRETLS`,
conformité hors ligne et mesures) est fait ; son plan est supprimé (README, « Lot 7 : décisions
du CTO et bilan »). Restent, pour les lots suivants ou pour le CTO :

* **Essais réels** (lot 22, moyens P11 et P12, tableau ci-dessous) : rapports de Gmail,
  Outlook.com et Yahoo reçus et lus ; nos rapports remis à de vrais domaines et lus par leurs
  outils ; envoi vers un domaine en MTA-STS `enforce` et vers un domaine DANE (DANE-EE et
  DANE-TA), refus d'un TLSA faux, résolveur Unbound en boucle locale ; envoi `REQUIRETLS` vers un
  serveur qui l'annonce (Mox, Postfix récent) et vers un serveur qui ne l'annonce pas, avis rendu
  sous `REQUIRETLS` ; transfert scellé reçu par Gmail et Outlook.com (`arc=pass` attendu) et
  message d'une liste de confiance sous `p=reject` accepté ; outils publics de contrôle MTA-STS et
  DANE, politique de nos domaines vue de l'extérieur.
* **Deux objectifs de durée non tenus** (README, « Mesures du lot 7 ») : après le contrôle par
  les primitives et `fn::validation_checks_report` (décision du CTO du 2026-12-07) et la
  réduction du coût restant, écriture d'un lot de 500 comptes du registre en 2,4 s pour DMARC et
  1,4 s pour TLS (avant 9,2 s et 4,0 s ; objectif 250 ms) et lecture avec inscription d'un
  rapport DMARC reçu de 10 000 lignes en 55 à 59 s (avant 140 s ; objectif 3 s). Coût restant :
  contrôle d'une ligne (1,5 ms au serveur) et écriture (garde, assertions, index : 0,6 ms par
  ligne), l'écriture seule dépassant déjà 3 s pour 10 000 lignes. Décision à prendre : réponse
  250 avant l'inscription d'un rapport reçu (rapport brut rangé chiffré par `lyxal_storage` et
  travail sous bail, inscription par un worker ; perte du 451 sur panne de la base, file et
  quotas à borner), ou mise en cache par lot des contrôles de valeurs répétées (extension du
  Core), ou objectifs revus.
* **Mesures sur la machine de référence** : objectifs du lot 7 mesurés sur une machine virtuelle
  partagée de 4 cœurs ; à remesurer avec les autres objectifs.
* **Oracle différentiel d'ARC** : `tools/dkim_oracle/` (hors du workspace, `mail-auth`) n'est pas
  étendu à ARC ; `mail-auth` ne peut pas entrer dans les essais du workspace
  (`check_crypto_dependencies.py`).
* **Succès d'un TLS `WebPki` réellement vérifié** dans `lyxal_mail` : essayé par un faux TLS et
  par les essais de `lyxal_crypto` (autorité d'essai interne au crate) ; aucune autorité d'essai
  publique n'est ajoutée à `lyxal_crypto` (W5 non écrite, README) ; à rouvrir si un essai de bout
  en bout l'exige.
* **`sts-webpki-invalid`** : jamais produit, `lyxal_outbound` ne distingue pas un certificat
  refusé du serveur de politique des autres pannes (tout échec de lecture vaut
  `sts-policy-fetch-error`).
* **Essai du résolveur `hickory`** contre un faux serveur DNS qui pose `AD` (lectures validées
  essayées sur le résolveur statique et par les réglages).
* **Conflit d'écriture à la préparation des envois** (préexistant, relevé au 7c) : plusieurs
  envois préparés en même temps avec une clé DKIM pas encore en cache du nœud peuvent échouer en
  `SURREAL_DATABASE_ERROR` (lectures journalisées des secrets en concurrence) ; les destinataires
  sont repris 5 minutes plus tard. À analyser avec `lyxal_secrets`.
* **Textes des RFC** : la RFC 8617 (ARC) a été relue pour la conformité ; les RFC 7489, 8460,
  8461, 7671 et 7672 ne l'ont pas été en entier (règles tirées du plan, de Mox et des cas de
  Mox transposés) : nom de la pièce et sujet des rapports émis, plusieurs TXT, bornes de
  `max_age`, à confronter.
* **Écran de consultation des rapports** : `fn::mail_report_list`, `_get` et `_summary` existent ;
  routes HTTP et écran d'administration au lot 13.
* **Certificats de `mta-sts.<domaine>`** : fournis par l'exploitant dans `[tls]` jusqu'aux
  certificats automatiques (lot 13).
* **DANE de nos propres serveurs** (TLSA publiés, zones signées) : reporté (W14, lot 13 et
  `lyxal_infra`).
* **Conformité en CI** : les cas de Mox et la suite ARC de ValiMail sont des essais ordinaires
  (en CI) ; essais réels hors CI (lot 22).

## Lot 10 (réalisé) : points ouverts

Le lot 10 (interprète Sieve, filtres à la réception, réponse d'absence, ManageSieve, conformité
et mesures) est fait ; son plan est supprimé (README, « Lot 10 : décisions du CTO et bilan »).
Restent, pour les lots suivants ou pour le CTO :

* **`SETACTIVE` (objectif p95 ≤ 30 ms non tenu)** : 52 à 66 ms au 95e centile au 10e sur une
  machine chargée, après l'activation par nom (environ 20 % de gagné). Le reste tient aux deux
  écritures (ancien script désactivé, nouveau activé), chacune avec sa garde et la publication de
  son événement. À remesurer sur la machine de référence ; si l'écart demeure, pistes à trancher
  par le CTO : garde allégée pour une écriture qui ne change que `active` et `activated_at`, ou
  un seul événement de bascule au lieu de deux.
* **`DELETESCRIPT` et `RENAMESCRIPT`** résolvent encore le nom par `fn::mail_sieve_script_get`,
  qui lit le texte (≤ 64 Kio) : lecture par nom sans le texte, comme `SETACTIVE`, si une mesure
  le justifie.
* **Absence réglée par un administrateur** (décision G-8 du sous-lot 12g) : la réponse d'absence
  n'est lue et écrite que par la personne. Régler celle d'un collègue parti sans l'avoir fait est
  un besoin à part : fonction de l'administration (lot 13), trace au journal et avis à la personne.
* **Scripts imposés par l'organisation** (`include :global`, scripts d'administration) : lot 13
  (Q10). **Notifications** (`enotify`) : à revoir avec le webmail et `lyxal_notification` (Q6).
* **`virustest`** : verdict « non analysé » (l'antivirus refuse un message infecté avant
  Sieve) ; `spamtest` et `spamtestplus` lisent le verdict de l'anti-spam depuis le sous-lot 11c.
* **Débit des réponses d'absence en rafale** sur un même compte (6 remises/s, conflits des
  compteurs d'envoi) : accepté par le CTO, repris avec les travaux de performance (remesure sur
  la machine de référence).
* **Écarts de l'interprète à la suite Pigeonhole** et oracle `sieve-test` : feuille de route de
  [`lyxal_mail_proto`](../lyxal_mail_proto/ROADMAP.md).
* **Conformité en CI** : la suite Pigeonhole (fonctionnalité `sieve-testsuite`) et les clients
  ManageSieve (`sievelib`, `sieve-connect`, `scripts/conformance/managesieve.sh`) restent hors
  CI (téléchargements, outils extérieurs) ; entrée en CI au lot 21 avec une image préparée.

## Lot 9 (réalisé) : points ouverts

Le lot 9 (recherche plein texte, texte des pièces jointes, `SORT`, `THREAD`, `ESORT`, POP3,
conformité et mesures) est fait ; son plan est supprimé (README, « Lot 9 : décisions du CTO et
bilan »). Restent, pour les lots suivants ou pour le CTO :

* **Mot fréquent dans un gros dossier (objectif 2 s non tenu au 9b).** Au 9b, 4,3 s en médiane pour un mot présent dans 50 000 messages
  (10,2 s combiné à `\Seen`) ; en fin de lot 9, sur un corpus réel de 3 240 messages (`index_load`),
  un mot présent dans 2 617 messages en 243 ms au 95e centile : l'objectif n'est en jeu que dans
  un gros dossier, non remesuré en fin de lot 9 (corpus réel de cette taille non disponible). Pistes, à
  décider par le CTO : ensembles rendus en identifiants de messages convertis en Rust (sans
  `fn::mail_search_uids`), drapeaux lus par les index `(dossier, seen)` pour les seuls trouvés au
  lieu du parcours par fenêtres, ou plafond de résultat annoncé au client.
* **Tri, fils et photographie POP3 d'un gros dossier.** Requête propre `fn::mail_message_keys` (décision du CTO après le 9d) :
  part de la base ramenée de 6,3 à 3,9 s (tri) et de 6,5 à 4,0 s (fils) pour 100 000 messages,
  photographie POP3 de 50 000 messages de 2,1 à 1,3 s. De bout en bout (`keys_load`, base
  embarquée dans le processus, machine virtuelle de 4 cœurs) : `SORT (DATE) UTF-8 ALL` 4,6 s
  (objectif 3 s), `THREAD=REFERENCES UTF-8 ALL` 5,7 s (objectif 5 s), `PASS` puis `STAT` 1,9 s en
  médiane et 2,09 s au 95e centile (objectif 2 s), `RETR` de 10 Kio 89 ms au 95e centile
  (objectif 60 ms) : **non tenus** dans cette configuration. Depuis, clés et photographie sont
  lues sous la session système après le contrôle unique du titulaire (décision du CTO du
  2026-12-03 ; deux fois moins cher au banc), non remesuré de bout en bout. **Décision du CTO du
  2026-12-03 (question Q4)** : remesurer d'abord avec un serveur SurrealDB séparé sur une machine
  proche de la production, puis choisir une piste ; rien d'autre à coder avant. Pistes alors à
  trancher : clés de tri gardées en mémoire par dossier et tenues à jour par les changements
  (comme les numéros de séquence), lectures de plages en parallèle ; pour `RETR`, détail du temps
  de lecture du contenu chiffré par `lyxal_storage`. La même remesure vaut pour le débit du
  rattrapage de l'index (ci-dessous).
* **État d'un compte compté à la demande** (`fn::mail_search_status`) : 4,7 s pour 100 000
  documents ; à n'appeler que pour l'exploitation (pas de sonde périodique par compte).
* **Place sur disque de l'index (objectif à fixer par le CTO).** 674 Mio après arrêt pour 110 000 messages de 250 mots au 9a (4,6 Gio
  de journaux RocksDB pendant le chargement ; SurrealDB 3.3.4 n'offre pas de compactage à la
  demande). En fin de lot 9, sur un corpus réel (`index_load`) : 1 017 jetons et 16,9 Kio de jetons par
  message (5,3 fois le texte brut) ; place sur disque non mesurée (aucun serveur RocksDB à part
  dans le conteneur) : à mesurer avec `LYXAL_SURREAL_DATA_DIR` sur la machine de référence, puis
  objectif à fixer par le CTO.
* **Débit du rattrapage et indexation à la remise.** Objectif ≥ 100 messages de 10 Kio par seconde et par nœud. En fin de lot 9, sur
  un corpus réel (`index_load`, base embarquée dans le processus) : **19 messages par seconde**,
  non tenu ; indexation à la remise tenue (écart p95 de 14 ms, objectif 15 ms). À remesurer avec
  un serveur SurrealDB à part ; un rattrapage de 100 000 messages durerait environ 1 h 30 à ce
  débit, pendant lequel la recherche lit les contenus pas encore indexés (`NO [LIMIT]` au-delà de
  2 000). Pistes si c'est trop long :
  garder les jetons de l'ancienne version comme réponse approchée pendant une réindexation, ou
  réindexer d'abord les messages récents.
* **Clés de recherche et rotation de la clé « fichiers » (question au CTO, sous-lot 9b).** Une
  clé de recherche est scellée par la clé « fichiers » de l'organisation, comme les clés des
  fichiers ; mais le nettoyage de `lyxal_storage` (hôte `lyxal-server`) détruit une clé
  « fichiers » retirée dès que plus aucun **fichier** ne l'emploie, sans savoir qu'une clé de
  recherche en dépend : après une rotation, la clé de recherche d'un compte deviendrait
  illisible (jetons sans clé, recherche en échec, worker en échec `key`). Aucun rescellement des
  clés de recherche n'est fait. À trancher avant la première rotation : rescellement par la
  maintenance de `lyxal_mail` et avis « clé encore utilisée » de chaque module qui scelle par
  `FileKeys`, ou nouvelle clé et réindexation du compte quand sa clé est perdue.
* **Lecture des contenus pas encore indexés** : bornée par `imap.search_content_max_messages`
  (2 000) ; au-delà, `NO [LIMIT]` pendant un rattrapage ; pendant une réindexation vers une
  version plus haute du découpage, `NO [LIMIT]` « Index under construction » pour un compte de
  plus de 50 000 contenus (accepté par le CTO après le 9c).
* **PDF chiffrés non lus** (question Q5) : seul leur nom est indexé ; comptés par nœud
  (`search_pdf_encrypted`). À trancher par le CTO après les essais réels : rester ainsi, ou
  ajouter à `lyxal_crypto` un déchiffrement PDF (RC4, AES-128/256-CBC, MD5, SHA-2 ;
  déchiffrement seulement), au moins pour le mot de passe utilisateur vide (droits d'impression).
* **Extraction sur de vrais documents** : PDF de 5 Mio en 160 ms au 9c (document construit,
  objectif ≤ 1 s tenu) ; à refaire sur des documents réels de logiciels variés (lot 22).
* **`DISPLAYFROM` et `DISPLAYTO`** : comparés en minuscules Unicode simples jusqu'aux essais
  réels (décision du CTO) ; comparaison `i;unicode-casemap` de la RFC 5051 à revoir après eux.
* **Conformité en CI** : `imaptest` et les clients POP3 (`poplib`, `fetchmail`) restent hors CI
  (téléchargements, outils extérieurs) ; entrée en CI au lot 21 avec une image préparée.
  `imaptest` s'arrête sur une chaîne de recherche qui exige un littéral sans `LITERAL+`
  (décision I4) : la charge mêlée (`stress-sort`) ne dure que quelques minutes.

## Publication DNS par `lyxal_infra` (après son lot 2)

Le courrier déclare MX, SPF, DMARC et ses clés DKIM à `lyxal_infra` (README, « État actuel :
publication DNS »). Restent :

* **Activation plus rapide.** Une clé est activée au passage suivant de `mail.dkim_provision`
  (10 minutes au plus) après sa publication ; l'événement `infra.record.published` de
  `lyxal_infra` pourra être consommé pour l'activer aussitôt (feuille de route de `lyxal_infra` ;
  non nécessaire au lot 2).
* **Réglages par domaine (lot 13).** Les valeurs publiées (MX, SPF, DMARC, durée de vie) sont
  celles de l'hôte (`[dns.publish]`), les mêmes pour tous les domaines ; politique DMARC par
  domaine (passage à `quarantine` après quelques semaines de rapports, lot 7), SPF propre à un
  domaine qui envoie aussi par un autre service, et écran d'administration de l'état
  (`mail_domain_dns`, `dns_state` des clés) : lot 13.
* **Enregistrements du lot 7.** `rua=` du DMARC et TXT `_smtp._tls` déclarés depuis le
  sous-lot 7a ; MTA-STS (TXT `_mta-sts` et `CNAME mta-sts`) depuis le sous-lot 7b ; TLSA de
  DANE (DANE de nos serveurs reporté, décision W14) à ajouter à la même déclaration
  (`fn::mail__dns_records`) ; TLSA attend l'ajout de ce type à `lyxal_infra`.
* **Plusieurs nœuds de `lyxal-groupware`.** Les valeurs déclarées sont celles du nœud qui
  réserve la tâche : `[dns.publish]` (et `smtp.hostname` quand `mx_hosts` est absent) doit être
  le même sur tous les nœuds, sinon les déclarations alternent d'un passage à l'autre.
  **Contrôle de divergence** (validé par le CTO) : chaque nœud notera l'empreinte des valeurs DNS
  qu'il publierait pour un domaine (configuration `[dns.publish]`) ; si plusieurs nœuds vivants
  annoncent des empreintes différentes pour le même domaine, une alerte le signale (sonde
  « dégradé », sans nom de domaine ni valeur) au lieu de laisser les déclarations alterner.
* **Essai réel** (ROADMAP de `lyxal_infra`, essais réels) : domaine de la sous-zone d'essai chez
  Scaleway, MX, SPF, DMARC et deux DKIM publiés, clés activées, message vers Gmail avec DKIM
  `pass`.

## Points relevés au lot 0, à traiter dans les plans des lots

Mesures et essais détaillés dans [`RECHERCHE_SOURCES.md`](RECHERCHE_SOURCES.md) (section
« Mesures SurrealDB ») et dans le compte rendu du lot 0.

* **Recherche (lot 9).** Moteur retenu (R1) : index plein texte de SurrealDB sur des jetons
  opaques par compte (sous-lot 9a, mesures du README) ; le tri par date d'un mot fréquent reste
  cher : l'index rend tous les messages trouvés avant le tri (JMAP : 0,8 s pour 5 000).
* **Liste des suffixes publics (décision S4).** Embarquée par la crate `psl` à version figée
  (`EmbeddedSuffixList`) : la liste vieillit avec la version ; sa mise à jour (changement de
  version, par plan, décision P14) est à inscrire dans les procédures d'exploitation. La crate
  déclare `MIT/Apache-2.0` sans mentionner la MPL-2.0 de la liste qu'elle embarque : à confirmer
  par le CTO (repli : fichier de la liste sous MPL-2.0, exception nommée dans `deny.toml`).
  `PublicSuffixList` (liste fournie par l'appelant) ne sert qu'aux essais
  (`SmtpInboundHandler::with_suffix_list`, essais DMARC) ; la session SMTP de l'hôte emploie
  `EmbeddedSuffixList` : à retirer, ou à garder comme liste chargée d'un fichier, avec la décision
  sur la licence.
* **Liste de blocage (lot 5).** Lue par chaque nœud toutes les 30 s et appliquée à
  l'acceptation ; bannissement après trois sessions fautives en 10 minutes. Un bannissement
  automatique est rangé ramené à son réseau (`/32`, `/64`) ; une entrée manuelle est rangée telle
  qu'elle est donnée (`fn::validation_cidr` valide la syntaxe sans ramener l'adresse à son réseau :
  `192.0.2.7/24` et `192.0.2.0/24` sont deux entrées, toutes deux appliquées comme `192.0.2.0/24`
  par les nœuds) : forme canonique à produire par l'appelant (route d'administration, lot 13), ou
  primitive de `lyxal_core` à demander au CTO. Les entrées échues ne sont pas purgées (elles
  portent le nombre de récidives) : durée de conservation à décider. Les compteurs de récidive et
  de cadence restent par nœud.
* **Réception SMTP, non mesuré (lot 5).** Mémoire d'un nœud avec 1 000 sessions ouvertes et
  lentes ; deux vrais hôtes recevant par SMTP dans un même compte ; résolveur DNS réel ;
  antivirus réel. Banc SMTP Python contre le vrai binaire (§10.5 du plan du lot 5) non écrit : les
  mesures de charge passent par `tests/it/smtp_load.rs` (même chemin, dans le processus).

## Points relevés au lot 4, à décider avant les protocoles

Mesures : [`README.md`](README.md), section « Mesures ».

* **Recherches qui lisent tout le compte (sous-lot 12d).** Tri par sujet, texte présent partout ou
  mot-clé de fil trop rare pour remplir la page : 0,6 à 0,9 s pour 5 000 messages, en proportion de
  la taille ; `METHOD_TIMEOUT` (30 s) arrête les autres. À mesurer sur 100 000 messages.
* **Mesures du lot 12 à refaire sur le vrai serveur** (`README.md`) : boîte de 100 000 messages
  (`jmap_measures`, dont `Email/queryChanges` d'une liste filtrée, qui relit chaque message changé pour
  sa seule date), 1 000 personnes qui relisent leur boîte (`jmap_readers_load`), notifications et
  retours en masse (`jmap_push_load`), bancs de charge SMTP et IMAP. La machine de développement est
  partagée et ses quatre cœurs étaient pris.
* **Requêtes simultanées vers la base.** Chaque requête en attente prend 1 à 2 Mio à SurrealDB, qui n'en
  limite pas le nombre ; un nœud borne les siennes par compte et par mémoire, pas au total. À décider
  avec les mesures du vrai serveur : une limite par nœud.
* **Suites de mots (sous-lot 12d).** `"toiture nord"` trouve les messages qui ont les deux mots, même
  séparés : l'index n'a pas les positions.
* **Aperçu à froid (lot 12).** 450 ms au 95ᵉ centile pour 50 messages (objectif 300 ms), et
  500 ms pour 50 extraits de recherche : une ouverture de fichier par message, huit à la fois. À
  revoir hôte optimisé, ou aperçu rangé à la remise.
* **Suppressions lentes de SurrealDB (sous-lot 12e).** Supprimer une fiche coûte d'autant plus que la
  base a de tables, et surtout sur RocksDB : à chaque suppression, la base relit les champs de toutes
  ses tables pour savoir si une référence peut viser la fiche. Par suppression, 20 dans une
  transaction, base de 166 tables (courrier, agendas, contacts, notifications) : RocksDB, 20 à 24 ms
  en 3.3.4 et 22 à 28 ms en 3.3.5, donc aucun gain à changer de version ; SurrealKV et mémoire,
  environ 3 ms. Avec 12 tables, RocksDB : environ 2 ms. Déplacer ou effacer un message n'en
  retire plus qu'une (trois auparavant), soit 20 à 35 ms par message sur RocksDB et 8 à 15 ms sur
  SurrealKV (`README.md`). La file d'envoi, elle, ne retire plus de
  fiche. Ranger 100 messages en JMAP coûte ce que coûte la base (mesure alternée) : à revoir avec un
  moteur SurrealKV, ou en masquant les fiches avant de les retirer par la maintenance.
* **Moteur du serveur de production : RocksDB ou SurrealKV (lot 12).** SurrealKV déplace et efface 1,6 à 4
  fois plus vite, à lectures par fenêtre égales. Contre lui : une lecture en ordre décroissant ralentit
  tant que les écritures récentes ne sont pas rangées (143 ms contre 1,6 ms,
  [`RECHERCHE_SOURCES.md`](RECHERCHE_SOURCES.md)) ; les pages par date se lisent en ordre croissant, les
  autres lectures restent à recenser. À choisir après un essai sur la machine de production : remise
  continue, plusieurs écrivains, coupure brutale et reprise, sauvegarde, place sur disque.
* **Avis d'un envoi JMAP.** L'avis de non-remise arrive dans la boîte de la personne, mais
  `dsnBlobIds` reste vide : rien ne le relie à l'envoi. Aucun des logiciels examinés au lot 12 ne lit
  cette propriété ; le lien coûterait un champ et une écriture à chaque avis. À reprendre si l'un
  d'eux la demande.
* **Coût d'un déplacement et d'un effacement (lot 12).** Le socle JMAP ajoute 27 % à un déplacement
  par lot de 100 (13,4 à 17,1 ms par message) et environ un tiers à un effacement, `\Deleted` posé
  compris (10,3 à 13,8 ms) : fil et compteurs y sont tenus fiche par fiche. Même
  remède que ci-dessous : effets par lot plutôt que par fiche.
* **Effacement des messages `\Deleted` d'un grand dossier (lot 8).** Environ 6 ms par message,
  aussi sous la session système (gardes et compteurs de chaque fiche) : 10 000 messages d'un
  dossier de 100 000 en 67 s au banc de la base, 102 s de bout en bout (`imap_load.rs`), contre
  l'objectif de 30 s (`README.md`, « Mesures d'IMAP »). `EXPUNGE` rend ses réponses lot par lot. À décider avec le CTO : alléger les
  écritures des événements d'effacement (pierres tombales et compteurs par lot plutôt que par
  fiche), ou accepter le temps.
* **Recherche et liste des UID d'une très grande boîte (lot 8).** `SEARCH UNSEEN` lit l'index
  `(dossier, seen)` depuis 8e : 561 ms sous la session système, 2,5 s sous un membre pour 66 667
  messages trouvés (objectif 2 s), le reste étant la règle de lecture des fiches trouvées ;
  `SELECT` d'un dossier de 100 000 en 2,3 s sous un membre (objectif 1,5 s). De bout en bout
  (`imap_load.rs`) : `SELECT` 3,0 s, `SEARCH UNSEEN` 3,2 s, `SEARCH FROM` 15 s (objectif 10 s).
  À mesurer sur la machine de référence et un serveur SurrealDB ; pistes : règle de lecture
  allégée pour les lectures du titulaire, index des adresses de l'enveloppe (plan à soumettre).
* **Écritures et lectures unitaires d'IMAP (mesurées en 8e).** De bout en bout, base embarquée,
  binaire optimisé : `UID STORE` d'un message p95 52 ms et `UID FETCH BODY.PEEK[]` de 10 Kio p95
  52 ms, contre 30 ms visés (numéro de modification du compte, fiche de contenu et déchiffrement).
  À refaire sur la machine de référence avant toute optimisation.
* **Débit de remise (décisions C5, P7, P8, S11, S12).** Objectif P10 tenu (une remise seule en
  37 ms, environ 105 remises par seconde sur 4 cœurs partagés ; `README.md`, « Mesures de la
  remise »). Par la session SMTP (lot 5) : 88,6 messages par seconde (100 comptes, 50 clients),
  58,6 dans un compte (20 clients), fin des données → `250` en 45 ms (p50) : l'objectif C5 de
  300 par seconde n'est **pas** atteint sur 4 cœurs partagés (`README.md`, « Mesures de la
  réception SMTP ») ; à mesurer sur la machine de référence. Restent, à décider après une mesure
  sur une base persistante :
  * moins d'allers-retours (P8) : `fn::mail_delivery_open` (ouverture du courrier et du fichier
    en une transaction), clôture groupée dans `fn::mail_delivery_commit`, écriture par
    `StorageService` d'un fichier déjà ouvert ; gain mesuré dans la base 34,5 → 31,1 ms, gain de
    débit estimé à 5 à 10 % ;
  * scellement d'une clé de fichier depuis le cache des clés « fichiers » (P7), qui exige
    d'interdire la destruction d'une clé retirée depuis moins que la garde du cache (60 s) plus
    une marge ; gain estimé 2,5 ms par remise.
  Non mesurés : base persistante (cinq validations de transaction par remise), base et hôte sur
  deux machines, plus de 4 cœurs, support S3, messages réels ; cause du refus isolé `SURREAL_DATABASE_ERROR` (une remise sur 3 000, pool de
  4) non cherchée. Hors débit de remise : les 515 autres appels de
  `fn::validation_object_execute` paient le chargement de tout le catalogue (décision P2).
* **Lectures dans une fermeture sous la session d'un membre (cause de l'écart du lot 4, levé
  pour les pages par UID au sous-lot 8b).** Une lecture faite dans une fermeture (`array::fold`,
  `array::map`) évalue la règle de lecture de chaque fiche sans le cache de la session (environ
  0,3 ms au lieu de 13 µs) ; `fn::mail_message_uid_page` lit ses deux premières fenêtres hors de
  toute fermeture. Restent dans des fermetures : les fenêtres suivantes d'une page par UID d'un
  dossier épars, et les fenêtres de la vue par date (`fn::mail_message_date_page`, pages de 50) :
  à reprendre si une mesure les montre lentes.
* **Contention entre deux nœuds (décisions M6, S11).** Le compteur reste par compte ; dans un
  nœud, l'ordre par compte supprime les conflits. Entre deux nœuds simulés dans un processus
  (base embarquée, un compte, 20 clients) : 1 remise refusée sur 1 000 après rejeu (0,1 %, sous
  le seuil de 1 % du repli), 199 conflits rejoués. À mesurer de nouveau avec deux vrais hôtes
  recevant par SMTP, y compris les conflits sur les compteurs de volume de `lyxal_storage`.
  Le dépôt par un titulaire (`MailIngest::deliver`, `APPEND` au lot 8) ne passe pas par l'ordre
  par compte : rejoué sur conflit (décision I24). Sous la charge d'`imaptest` (10 clients d'un
  même dossier, binaire d'essai) : 2 écritures sur 3 172 refusées après cinq rejeux ; mesures de
  `imap_load.rs` dans le `README.md` ; à refaire sur un serveur SurrealDB avec plusieurs vrais
  hôtes.
* **Noms de dossiers en forme NFC (lot 8, plan du lot 8 §4.4).** `lyxal_core` n'a pas de
  primitive de normalisation Unicode NFC : la session IMAP met les noms en NFC avant l'appel
  (crate `unicode-normalization`) ; `fn::mail_mailbox_path_parse` range ce qu'il reçoit. Besoin du
  Core signalé au CTO (§5.7.7), non ajouté : un autre appelant (JMAP, lot 12) devra lui aussi
  normaliser, ou le Core recevoir la primitive.
* **Restes du lot 8.** `BINARY` décodé dans une mémoire réservée et bornée
  (`imap.max_binary_bytes`), pas en flux. Texte cherché par lecture bornée des messages candidats
  (`NO [LIMIT]` au-delà) jusqu'à l'index plein texte (lot 9). `\Recent` jamais posé (I16).
  `MOVE` vers le dossier sélectionné refusé. Extensions non offertes : `ACL` et dossiers partagés,
  `NOTIFY`, `METADATA`, `COMPRESS=DEFLATE`, `MULTIAPPEND`, `CATENATE`, `PREVIEW`, `SCRAM`,
  `OAUTHBEARER`. Conformité `imaptest` (`README.md`) à repasser en binaire optimisé à chaque
  changement de la session, et contre un serveur SurrealDB.
* **Veille d'IMAP (sous-lot 8d).** Délai entre une écriture et le réveil mesuré dans les essais
  (base embarquée, binaire d'essai) : remise → `* n EXISTS` p95 0,16 à 0,2 s sur un nœud (temps
  de la remise compris), dépôt sur un nœud → `EXISTS` sur un autre 0,3 s ; à mesurer sur un
  serveur SurrealDB (`ws://`) avec plusieurs vrais hôtes. 1 000 sessions en veille sur un nœud
  (`imap_load.rs`) : 125 Mio du budget réservés, 0,4 % d'un cœur au repos ; mémoire résidente à
  mesurer dans un processus neuf. Comportement de `LIVE`
  sur une base en grappe non vérifié. Une notification d'un autre dossier du compte coûte une
  relecture (`fn::mail_message_changes`) à chaque session du compte : à revoir si la mesure la
  montre chère (numéro du dossier dans la notification, plan à soumettre). `seq-match-data` de
  `QRESYNC` est contrôlé mais pas exploité (pierres tombales ou liste exacte des UID).
* **Domaines internationaux et parties locales UTF-8 (décisions M10, S16).** Adresses de Lyxal
  en ASCII ; domaines convertis en forme ASCII en Rust par la session SMTP (`idna`) ; aucune
  extension de `lyxal_core` au lot 5 ; saisie d'un domaine ou d'une adresse en Unicode par un
  administrateur : question rouverte au lot 13.
* **Alias vers l'extérieur, listes** : transfert vers l'extérieur fait au lot 6, scellé par ARC au sous-lot 7d (un
  message modifié en chemin ou non signé par son auteur échoue à DMARC chez le destinataire
  final sauf s'il fait confiance à notre sceau) ; listes de diffusion plus tard.
* **Coût de la réservation de la file (sous-lots 6c, 6d).** Échéancier par seconde et lots de
  50 (`README.md`, « Mesure de la réservation ») : 500 destinataires parmi 100 000 en 241 ms
  (908 ms avant), 50 en 58 ms par HTTP (120 ms avant ; environ 36 ms hors authentification).
  Objectif retenu par le CTO : 0,5 ms par destinataire réservé au plus (tenu : environ 0,45 ms,
  dont 0,2 ms pour l'`UPDATE` seul). Piste si un débit plus élevé devient nécessaire : une
  réservation par lot (bail porté par une fiche de réservation au lieu de chaque destinataire,
  gardes et événements allégés pour le compte de service), à instruire dans un plan. Le débit réel de l'envoi n'est pas mesuré sur un
  binaire optimisé (disque du poste de développement insuffisant pour une compilation `release`
  pendant ce sous-lot) : `tests/it/outbound.rs`, `measure_throughput_to_the_fake_mx`, à lancer
  sur la machine de référence.
* **Anti-spam : points ouverts du lot 11.**
  * **Quarantaine** : la garder désactivée jusqu'aux écrans et routes du lot 13 (liste,
    libération, retrait, nombres de l'administrateur, compte des libérations, résumé envoyé au
    titulaire par un module abonné à `mail.spam.quarantined`).
  * **Faux positifs** : 0,48 à 0,87 % sur le corpus public avec le classifieur, objectif 0,1 % non
    tenu. À reprendre sur du courrier réel (lot 22) avant de changer un point ou d'activer le
    refus. Premier suspect : le courrier sans SPF, DKIM ni DMARC, avant l'apprentissage.
  * **Comparaison avec Stalwart 1.1.1** (`tools/spam_oracle/`, hors du workspace) : non faite ;
    `spam-filter` dépend de `common` et de `store`, donc de presque tout le serveur à compiler.
  * **Corpus TREC 2007** : accord d'usage à lire et à accepter par le CTO.
  * **`fn::mail_spam_prepare` pour 64 comptes** : 47 ms au p95 avec huit fiches de réputation par
    compte, 86 ms quand le message en cite deux autres (objectif 40 ms) ; 8,7 ms pour un compte
    (objectif 5 ms). À remesurer sur la machine de référence.
  * **Déplacement vers « Junk »** : l'écriture de l'échantillon ajoute 10 ms par message et un tiers
    du temps de 1 000 messages (objectifs 5 ms et 20 % non tenus) : écriture groupée des
    échantillons à instruire.
  * **Lot d'apprentissage** : l'ouverture des contenus un par un par `lyxal_storage` fait 7 des 8 s
    d'un lot de 200 ; une ouverture groupée des clés le corrigerait (décision J55).
  * **Listes DNS hors catalogue** (SpamCop, Mailspike, SenderScore, Barracuda, SpamEatingMonkey,
    `virusfree.cz`, `blocklist.de`) : conditions à lire avant de les offrir.
* **Envoi : points ouverts du lot 6.**
  * Réponses automatiques reçues sur l'adresse de retour d'un module : écartées ; un module qui
    voudrait les lire demanderait un événement (plan du fournisseur de `lyxal_notification`).
  * Contenu illisible deux fois de suite → échec définitif `5.3.0` : compté par nœud (mémoire),
    un autre nœud recommence le compte.
  * Compteur d'échecs d'une destination remis à zéro seulement par un échec d'une transaction
    avec réponse du serveur (une remise réussie sans aucun échec ne l'écrit pas) ; sans effet
    sur la suspension en cours.
  * Avis de non-remise : `Original-Recipient` (ORCPT) absent des avis produits
    (`fn::mail_submission_get` ne rend pas l'ORCPT des destinataires).
  * Objectifs du lot 6 encore à mesurer (machine de référence, serveur SurrealDB 3.3.4 par
    `ws://`, messages de 10 Kio, faux MX local) : envoi ≥ 150 destinataires remis par seconde
    et par nœud (≥ 300 sur la machine de référence), 100 domaines, file de 10 000 ; délai entre
    le `250` d'un dépôt et le premier essai p95 ≤ 1 s sur le nœud qui a reçu, ≤ 3 s depuis un
    autre nœud ou par le contrat de module ; 20 arrêts `kill -9` pendant l'envoi de 1 000
    messages : aucun destinataire perdu, doublons au faux MX bornés par les transactions en
    vol ; 200 envois simultanés de 25 Mio sous le budget mémoire.
  * À relire : numéros de RFC du lot 6 cités de mémoire (3461, 3464, 3834, 3848, 4616, 6522,
    6533, 7435, 7505, 8098, 8314 ; seul 8689 a été vérifié, dans Mox) ; prise en charge
    d'Ed25519-SHA256 par Gmail, Outlook.com et Yahoo (d'où la double signature) ; `AUTH LOGIN`
    encore exigé par Outlook.
  * Essais non écrits (lot 6) : deux nœuds sur la même base (aucun envoi double hors fenêtre de
    doublon), relais de bout en bout en TLS vérifié (autorité d'essai absente de
    `webpki-roots` : seul le refus est essayé), 200 envois simultanés de 25 Mio (mémoire), 20
    arrêts `kill -9` du binaire (un arrêt brutal du worker est essayé), corpus DKIM de 10 Mio ;
    oracle `mail-auth` (`tools/dkim_oracle/`) non étendu aux signatures produites.
  * Tâche `mail.dkim_provision` (et non `mail.dkim.provision` du plan) : le nom d'une tâche de
    `lyxal_scheduler` a deux segments.
* **Référence d'un module (`client_reference`).** Contrôlée par `fn::validation_identifier` (lettres, chiffres, `_`) comme le prévoit le plan : un identifiant d'enregistrement `table:clé` n'est pas accepté tel quel (le module passe sa clé, ou une forme sans `:`). À revoir avec le plan du fournisseur de `lyxal_notification`.
* **Clés « fichiers » (décisions M19, S13).** Cache écrit dans `lyxal_secrets`
  (`FileKeys::with_cache`), pour les ouvertures seulement, activé par `lyxal-groupware`. Un
  scellement relit toujours le trousseau (2,5 ms par remise) : le sceller depuis le cache
  demanderait qu'une clé « fichiers » retirée ne puisse pas être détruite avant un délai plus
  long que la garde du cache (règle de `lyxal_secrets` à décider par le CTO).
* **Contenus en attente en retard dans la sonde.** La sonde ne compte pas les contenus `pending`
  restés au-delà de leur délai (aucune fonction publique ne les compte ; la maintenance les
  retire) : fonction à ajouter si l'exploitation en a besoin.
* **Dépôt authentifié (sous-lot 6e), non mesuré.** Coût de l'ouverture d'une session SurrealDB
  au nom de l'utilisateur (objectif ≤ 20 ms p95, plan §18 ; sinon repli sur la session système et
  `fn::auth_session_check`) et débit du dépôt (≥ 80 messages par seconde, 20 clients) : banc
  `tests/it/submission_load.rs` non écrit ; essais avec Thunderbird, Apple Mail, Outlook et un
  client Android (`AUTH LOGIN` d'Outlook) : essais réels du lot 6. La limite de destinataires de
  l'organisation (`send_recipients_per_message`) n'est connue qu'à la fin des données (refus
  `550 5.5.3`) : `RCPT TO` n'applique que `smtp.max_recipients` (`452 4.5.3`) ; la lire dès
  `AUTH` demande un droit de lecture des réglages pour `mail.send` (à décider).
* **Essais encore à écrire.** Dépôt sur un serveur SurrealDB 3.3.4 réel (`ws://`) ; panne
  simulée entre chaque étape du dépôt (le banc couvre le refus de l'inscription et l'abandon
  d'un contenu) ; suppression d'une identité puis purge du compte, suppression d'une
  organisation, par le service Rust (couvertes par le banc SurrealQL).
* **À relire.** Modèle `email` de Stalwart (fils, état JMAP, appartenance à plusieurs dossiers) ;
  `maxMailboxesPerEmail` (RFC 8621 §1.3.1) et numéros de RFC cités de mémoire par le plan du lot
  4 ; acceptation de l'UTF-8 par `string::is_email` (SurrealDB 3.3.4).

## Chiffrement des boîtes (décision C7)

| Niveau | Principe | Place dans le programme | Ce que les lots doivent tenir dès maintenant |
| :- | :--- | :--- | :--- |
| **A** — au repos, clés de la plateforme | Contenu des messages et des pièces jointes chiffré avec une clé par organisation, scellée par la clé maîtresse (modèle de `lyxal_secrets`). Protège du vol d'un disque, d'une sauvegarde ou d'un compartiment S3. | **Dans le programme** : primitive disponible dans `lyxal_crypto` (chiffrement de fichiers en flux, `STREAM_FORMAT_V1.md` : une clé par fichier scellée par la clé de l'organisation, segments de 64 Kio, lecture d'une plage) ; branchée au lot 4 (où chiffrer : décision C11 du lot 2) | Les octets passent par `lyxal_storage` ; seule la clé **scellée** de chaque fichier est rangée dans sa fiche ; la déduplication des fichiers chiffrés est impossible |
| **B** — à la remise, clé publique de l'utilisateur | Chaque message est chiffré à l'arrivée avec la clé publique OpenPGP de l'utilisateur : le serveur ne peut plus le relire ; les logiciels classiques déchiffrent. Activable par compte. | **Lot optionnel après le lot 12**, bibliothèque `rpgp` (MIT / Apache-2.0) derrière `lyxal_crypto` | Lots 4 et 5 : drapeau « chiffré » et empreinte de la clé sur chaque message ; ordre antivirus → anti-spam → filtres → index → chiffrement |
| **C** — bout en bout | Clés créées et gardées côté client ; le serveur ne stocke que du chiffré. Exige nos propres logiciels clients (ou une passerelle) et retire au serveur la recherche, les filtres et l'anti-spam sur le contenu des boîtes qui l'activent. | **Gardé dans le programme, sans lot fixé à ce jour** ; plan instruit après le niveau B | Aucun lot ne ferme cette possibilité : modèle des clés par utilisateur, drapeau « chiffré », contenu des messages jamais supposé lisible par le serveur dans les contrats |

Questions encore ouvertes pour le plan du niveau B (étude Proton, §8) : accès d'un
administrateur d'organisation à la boîte d'un membre ; « clé perdue, courrier perdu » ; OpenPGP
seul ou OpenPGP et S/MIME ; recherche pour les comptes chiffrés ; chiffrement sortant vers les
correspondants qui publient une clé.

## Après le programme (décision C8)

Consigné ici, sans lot dans le programme.

### Fonctions à reprendre des logiciels de Proton dans le futur webmail

Le webmail est hors programme (§9 du plan) ; il se construira sur les fonctions publiques du
module. Cette liste sert à vérifier que le serveur porte ce qu'il faut.

| Fonction | Ce que le serveur doit offrir | Lot qui le prépare |
| :--- | :--- | :-: |
| Vue par conversation | Fils de discussion | 4 |
| Dossiers et libellés (un message dans un dossier, plusieurs libellés) | Boîtes IMAP, mots-clés IMAP / JMAP | 4, 8, 12 |
| Envoi différé ; annulation de l'envoi (délai de quelques secondes) | Envoi différé (`FUTURERELEASE`, `EmailSubmission` JMAP avec date) ; file retenue | 6, 12 |
| Mise en attente d'un message | Mot-clé et date de réveil ; tâche `lyxal_scheduler` | 12 ou après |
| Groupes de contacts | Groupes vCard (dans `lyxal_contacts`) | 19 |
| Filtres simples traduits en Sieve, éditeur Sieve | Sieve et ManageSieve | 10 |
| Expiration d'un message ; message protégé par mot de passe pour l'extérieur | Suppression planifiée ; page de lecture hors courrier | après |
| Désabonnement en un clic, vue « lettres d'information » | En-têtes `List-Unsubscribe` exposés | 6, 12 |
| Blocage des images distantes et des traceurs, nettoyage du HTML | Côté webmail | webmail |

### Alias d'adresses à la SimpleLogin

Alias jetables, alias inverses (le correspondant ne voit jamais la vraie adresse), désactivation
d'un alias qui reçoit du spam. Modèle : SimpleLogin (`simple-login/app`, AGPL-3.0, étude Proton
§6.3) : modèle de données et règles de réécriture à la réception et à l'envoi. **À instruire
avec le lot 13** ; toute reprise est inscrite dans `SOURCES.md`.

### Autres suites, hors programme

Stockage de fichiers WebDAV et JMAP fichiers ; bascule de `lyxal_notification` vers ce serveur
comme fournisseur par défaut (son propre plan, après le lot 6) ; migration depuis un autre
serveur de courrier ; DKIM v2 et signatures post-quantiques.

## Essais réels à faire

Les tests automatiques n'appellent aucun service réel : serveurs, clients et résolveur DNS sont
des imitations locales. Les essais réels se font sur ordre du CTO, avec les moyens qu'il fournit
(décision P11) ; secrets rangés dans `lyxal_secrets`, jamais dans le dépôt ni dans une
conversation. Chaque lot ajoute ici ses essais ; un essai réussi est retiré de la liste et noté
dans le `README.md`.

Moyens à fournir par le CTO (décision P11), avant le lot 22 et dès le lot 6 pour l'envoi :

* un **nom de domaine** d'essai et la main sur son **DNS** (MX, SPF, DKIM, DMARC, MTA-STS,
  TLS-RPT, enregistrements SRV de découverte, DNSSEC et TLSA pour DANE) ;
* une **adresse IP publique** avec le **port 25 ouvert en entrée et en sortie**, et la main sur
  son **DNS inverse** ;
* des **logiciels réels** : Thunderbird, Apple Mail (iPhone, Mac), Outlook, un client Android ;
* des **boîtes d'essai** chez Gmail, Outlook.com et Yahoo.

| Lot | Préalable | Action | Résultat attendu |
| :- | :--- | :--- | :--- |
| 5 | Domaine, MX, IP avec port 25 entrant | Envoyer depuis Gmail, Outlook.com et Yahoo vers une adresse du domaine | Message remis en boîte ; `Authentication-Results` exact (SPF, DKIM, DMARC) ; destinataire inconnu refusé dès `RCPT TO` ; essai de relais refusé |
| 5 | Idem | Laisser le port 25 ouvert une semaine | Aucun relais ouvert ; limites par IP tenues ; mémoire stable |
| 5 | Idem, liste de diffusion | Envoyer depuis un domaine en `p=reject` par une liste de diffusion | Refus attendu sans ARC (`550 5.7.1`), puis remise avec `smtp.dmarc_enforce = false` |
| 5 | Idem, serveurs Postfix et Exim réels | Envoyer depuis chacun (en clair et en STARTTLS) | Message remis ; dialogues sans erreur au journal |
| 5 | Idem, `swaks` | Variantes de contrebande SMTP contre le serveur exposé | Chaque variante refusée (`500 5.5.2`), bannissement après récidive |
| 5 | ClamAV réel (`[storage.antivirus]`) | Envoyer la signature EICAR | Refus `554 5.7.1`, aucun dépôt ; `clamd` arrêté : `451 4.3.0` et sonde « dégradé » |
| 6 | Port 25 sortant, DNS inverse, SPF, DKIM, DMARC publiés | Envoyer vers Gmail, Outlook.com et Yahoo | Message en boîte de réception (pas en indésirables) ; SPF, DKIM et DMARC « pass » dans les en-têtes reçus |
| 6 | Idem | Envoyer vers une adresse inexistante de Gmail, Outlook.com et Yahoo | Refus à `RCPT TO` (`mail.submission.failed`) ou avis reçu sur `rp=` et rattaché (`mail.submission.bounced`) ; avis dans la boîte de l'expéditeur |
| 6 | Idem, serveur de destination arrêté | Envoyer vers un domaine d'essai dont le MX ne répond pas | Tentatives espacées, avis de retard après 4 h, échec et avis après 5 jours |
| 6 | Idem, Thunderbird, Apple Mail, Outlook, client Android | Dépôt sur 587 et 465 avec un mot de passe d'application | Dépôt accepté (`AUTH LOGIN` d'Outlook compris) ; usurpation refusée avec un message lisible |
| 6 | Relais d'un fournisseur | Envoi par `[outbound.relay]` | TLS vérifié, message reçu |
| 6 | Alias transféré vers Gmail | Recevoir d'un domaine en `p=reject` signé, transférer | Remis chez Gmail (DKIM de l'auteur intact) ; avis renvoyé à l'expéditeur authentifié seulement |
| 6 | Outil public de contrôle (`mail-tester` ou équivalent, choisi par le CTO) | Envoyer un message type | Score sans pénalité d'authentification |
| 7 | DNSSEC et TLSA, politique MTA-STS, adresse TLS-RPT | Recevoir d'un expéditeur qui applique MTA-STS et DANE ; attendre les rapports | Livraison en TLS vérifié ; rapports TLS et DMARC reçus et lus |
| 7 | `[reports]` rempli, domaine qui envoie vers Gmail, Outlook.com et Yahoo | Laisser partir nos rapports DMARC et TLS-RPT une semaine | Rapports remis (courrier et HTTPS) et lus par les outils des destinataires ; aucune rétrodiffusion |
| 7 | Résolveur Unbound en boucle locale, domaine DANE (DANE-EE et DANE-TA) et domaine en MTA-STS `enforce` | Envoyer vers chacun ; publier un TLSA faux | Envoi en TLS vérifié (`last_result.tls.policy` `tlsa` ou `sts`) ; TLSA faux : courrier retenu, compté `validation-failure` |
| 7 | Serveur qui annonce `REQUIRETLS` (Mox, Postfix récent) et serveur qui ne l'annonce pas | Envoi `REQUIRETLS` vers chacun, puis avis | Remis au premier ; retenu puis `5.7.30` pour le second ; avis rendu sous `REQUIRETLS` |
| 7 | Alias transféré vers Gmail et Outlook.com ; liste de diffusion de confiance | Transférer ; recevoir d'un domaine en `p=reject` par la liste | `arc=pass` chez les destinataires ; message de la liste accepté (`arc_trusted_sealers`) |
| 7 | Outils publics de contrôle MTA-STS et DANE | Contrôler nos domaines | Politique servie et lue ; aucun défaut signalé |
| 8 | Thunderbird, Apple Mail, Outlook, client Android ; mot de passe d'application | Configurer le compte, lire, classer, supprimer, chercher, laisser en veille | Synchronisation juste entre logiciels ; pas de message en double ni perdu ; IDLE fonctionne |
| 9, 10 | Idem | Recherche dans le texte et les pièces jointes ; filtre Sieve et réponse d'absence | Résultats justes ; filtre appliqué à la réception |
| 11 | Flux réel sur le domaine d'essai ; résolveur Unbound local ; clé Spamhaus DQS (décision J4) | Laisser arriver du courrier légitime et du spam pendant plusieurs semaines ; marquer indésirable ou non dans Thunderbird, Apple Mail, Outlook ; activer Spamhaus, SpamCop, DNSWL ; GTUBE et adresses d'essai des listes ; alias transféré vers Gmail ; filtre `spamtest` | Taux de faux positifs et de spam reconnu relevés ; échantillons écrits par chaque logiciel, modèle actif après 100 + 100 ; zones servies, refus de l'opérateur détecté ; transfert d'un indésirable refusé (J8) ; détail : « Anti-spam, essai par essai » ci-dessous |
| 11 | Listes DNS activées après accord ; adresses d'essai des listes (`127.0.0.2`, `dbltest.com`, `test.uribl.com`) ; message GTUBE ou construit | Interroger, envoyer ; puis interroger sans clé depuis le résolveur de l'hébergeur | Étiquettes attendues, « Junk » ou refus selon les seuils ; réponses `127.255.255.x` comptées `refused`, sonde « dégradé » |
| 11 | Alias transféré vers Gmail ; filtre Sieve avec `spamtest` | Recevoir un message indésirable sur l'alias, puis sur le compte filtré | Non transféré, `550 5.7.1` si l'alias est seul destinataire ; `fileinto "INBOX"` l'emporte sur « Junk » |
| 11 | Écrans du lot 13, `spam_quarantine_score` réglé sur un compte d'essai | Recevoir, consulter, libérer, laisser échoir | Message hors des boîtes, libéré une fois en boîte de réception, retiré après 30 jours |
| 12 | Client JMAP | Lire, envoyer, recevoir une notification push | Conforme aux suites JMAP retenues |
| 13 | DNS du domaine | Obtenir un certificat automatique ; configuration automatique dans Thunderbird, Apple Mail, Outlook | Certificat délivré et renouvelé ; compte configuré sans saisie des serveurs |
| 22 | Tout ce qui précède | Rejouer l'ensemble avant la clôture | Liste vide |

### Anti-spam, essai par essai (lot 11)

| Préalable | Action | Résultat attendu |
| :--- | :--- | :--- |
| Domaine d'essai, MX, port 25 ouvert, boîtes Gmail, Outlook.com, Yahoo | Envoyer des messages ordinaires (texte, HTML, pièces jointes, listes de diffusion réelles, lettres d'information) vers le domaine pendant plusieurs semaines | Aucun en « Junk » à tort ; score et étiquettes relevés au journal ; taux de faux positifs mesuré |
| Idem, flux réel non sollicité (adresse publiée sur une page web d'essai) | Laisser arriver le spam plusieurs semaines | Taux d'indésirables reconnus mesuré, avant et après apprentissage |
| Thunderbird, Apple Mail, Outlook, client Android | Marquer comme indésirable, déplacer vers « Junk » et en sortir, bouton « Non indésirable » | Échantillons écrits (`Junk`/`NonJunk` de Thunderbird, `$Junk`/`$NotJunk` d'Apple Mail, déplacements d'Outlook) ; modèle actif après 100 + 100 ; verdicts qui suivent |
| **Résolveur récursif local (Unbound)** sur le serveur d'essai ; **clé Spamhaus DQS** (inscription gratuite à créer, conditions à lire par le CTO) | Activer Spamhaus ZEN et DBL, puis SpamCop et DNSWL | Questions servies (`127.0.0.x`), aucune réponse « refusée » ; depuis le résolveur de Scaleway sans clé : réponses `127.255.255.x` reconnues, zone marquée en erreur, sonde « dégradé » |
| Message de test GTUBE (chaîne d'essai de SpamAssassin, si le jeu de règles la reconnaît ; sinon message construit) et adresses d'essai des listes (`127.0.0.2`, `dbltest.com`, `test.uribl.com`) | Envoyer, interroger | Verdict `Junk` ou refus selon les seuils ; étiquettes DNSBL attendues |
| Alias transféré vers Gmail | Recevoir un message indésirable sur l'alias | Non transféré ; `550 5.7.1` si l'alias est le seul destinataire |
| Filtre Sieve avec `spamtest` dans Thunderbird ou Roundcube | Recevoir un message indésirable | Le filtre voit le score ; `fileinto "INBOX"` l'emporte sur « Junk » |
| Outil public de contrôle (`mail-tester` ou équivalent) | Comparer son score à celui de Lyxal pour les mêmes messages | Écarts expliqués |
