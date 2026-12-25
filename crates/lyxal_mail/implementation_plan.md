# Plan d'implémentation — lot 11 du programme courrier : anti-spam

**État : validé par le CTO le 2026-12-21 (délégation)** (`.agents/AGENTS.md` §3) : décisions
J1 à J16 au §15, toutes selon l'option recommandée ; décisions d'exécution J17 à J24 (sous-lot 11b), J25 à J30 (sous-lot
11a) et J31 à J43 (sous-lot 11c, le 2026-12-22) au même paragraphe. Sous-lots 11a à 11f
réalisés ; décisions J44 à J55 du sous-lot 11d validées par le CTO le 2026-12-25 (délégation) ;
décisions J56 à J68 du sous-lot 11e validées par le CTO le 2026-12-25 (délégation) ; décisions J69 à
J81 du sous-lot 11f **à valider par le CTO**. Ce plan sera supprimé après
l'exécution du lot (§0.3, point 4) ; son texte restera dans l'historique Git.

Crates touchés : `lyxal_mail_proto` et `lyxal_mail` (`AGPL-3.0-only`), l'hôte
`apps/lyxal-groupware` (AGPL). Aucune extension de `lyxal_crypto` ni de `lyxal_core` n'est
demandée (§9.5) ; aucun code AGPL n'entre dans un paquet permissif ; aucun paquet permissif ne
dépend d'un paquet AGPL (`scripts/ci/check_agpl_isolation.py`). `lyxal-server`, `lyxal_connect`,
`lyxal_infra`, `lyxal_notification` et `lyxal_booking/` ne sont pas touchés.

Références : programme courrier (`implementation_plan.md` à la racine, ligne « 11. Anti-spam »
du §5, décisions F1 à F5, P1 à P15, en particulier **P13** : anti-spam intégré, porté de Stalwart
sans la partie IA, sans Rspamd) ; feuilles de route de [`lyxal_mail`](ROADMAP.md) (lot 11, points
ouverts des lots 6, 7 et 10) et de [`lyxal_mail_proto`](../lyxal_mail_proto/ROADMAP.md)
(`spamtest`) ; état des lots 5 (chaîne de remise, contrôles d'authenticité, liste de blocage), 6
(file d'envoi, transferts d'alias), 7 (ARC, résolveur DNSSEC local), 8 (IMAP, déplacements,
mots-clés), 9 (`lyxal_mail_proto::text`, clés de recherche par compte) et 10 (Sieve, `spamtest`)
dans le [`README.md`](README.md) ; Stalwart 1.1.1 au commit figé
`3adead91f3c87e7415b58c9ed8e6ec05a5dda521` (copie triée par `scripts/sources/strip_sel.py`) ;
Mox au commit figé `b32f0def9763b2644ad7bd1e8b3894786e80858b` ; jeu de règles
`stalwartlabs/spam-filter` (nouvelle source, décision J2).

---

## Résumé en une page

**Ce que le lot apporte**, en clair :

1. **Un score par message** : à l'arrivée, chaque message reçu de l'extérieur est examiné
   (en-têtes, expéditeur, sujet, structure, liens, pièces jointes, résultats SPF, DKIM, DMARC
   et ARC déjà calculés) par les analyses et le jeu de règles de Stalwart ; chaque indice
   relevé ajoute ou retire des points.
2. **Listes publiques de réputation (DNSBL)** : l'adresse IP de l'expéditeur et les domaines
   des liens peuvent être comparés aux listes de Spamhaus, SURBL, etc. Leur usage gratuit est
   **limité** (usage non commercial, volume, résolveur propre) : désactivées par défaut,
   activées liste par liste par l'exploitant après lecture de leurs conditions (décision J4).
3. **Apprentissage** : quand un utilisateur range un message dans « Indésirables » (ou l'en
   sort), le serveur apprend. Un modèle par **organisation**, qui tient aussi compte des
   habitudes de chaque compte, sans jamais garder un mot en clair (décision J1).
4. **Réputation des correspondants** (modèle de Mox) : un expéditeur déjà accepté ou déjà
   refusé par le compte, ou une adresse à qui le compte a écrit, pèse sur le score.
5. **Décision** : sous le seuil, boîte de réception ; au-dessus, dossier « Indésirables » ;
   en option, quarantaine hors des boîtes et refus pendant la session SMTP (sans rétrodiffusion).
   Les filtres Sieve de l'utilisateur voient le verdict (`spamtest`) et peuvent le contredire.

**Découpage proposé** (une demande de fusion par sous-lot, chacune utilisable seule) :

| Sous-lot | Contenu | Pourquoi à cette place | Taille |
| :- | :--- | :--- | :-: |
| **11a — Moteur d'analyse** | `lyxal_mail_proto::spam` : analyses portées de Stalwart `spam-filter/analysis` (sans réseau), moteur d'expressions porté de `common/expr` (sous-ensemble), jeu de règles et listes embarqués, calcul du score ; corpus d'essai de Stalwart transposé | Rust pur, aucune base, aucun réseau ; tout le reste en dépend | L |
| **11b — Socle SurrealQL** | réglages, listes d'expéditeurs, échantillons, réputation, modèle (fiche), quarantaine (tables), gardes, événements, fonctions ; `fn::mail_delivery_commit`, `fn::mail_message_move`, `_copy`, `_flags_set` réécrites | en parallèle de 11a | M |
| **11c — Étape anti-spam de la remise** | `SpamStage` réel : analyse hors de la boucle asynchrone, questions DNS (existence, DNSBL) bornées, verdict par compte, dossier « Junk », en-têtes `X-Spam-*`, `spamtest`, refus SMTP, transferts d'alias, section `[spam]` de l'hôte, mesures | réception utilisable dès ce sous-lot, sans apprentissage | M |
| **11d — Classifieur et apprentissage** | classifieur FTRL porté de Stalwart `nlp/classifier` et `spam-filter/modules/classifier`, modèle par organisation dans `lyxal_storage`, cache par nœud, worker d'apprentissage, réentraînement planifié, apprentissage par déplacement et mots-clés IMAP | le plus coûteux et le plus risqué, isolé | L |
| **11e — Réputation et listes** | réputation par compte (modèle de Mox), réponse à un message envoyé, adresses à qui le compte a écrit, listes d'expéditeurs approuvés et bloqués, adresses pièges | dépend de 11b et 11c | M |
| **11f — Quarantaine, conformité, documents** | quarantaine (fonctions, purge, libération), conformité, mesures de bout en bout, `README.md`, `ROADMAP.md`, `SOURCES.md` définitifs, suppression de ce plan | quarantaine retirable seule (J7) | M |

Ordre : 11a et 11b en parallèle ; 11c après les deux ; 11d et 11e après 11c (indépendants) ; 11f
en dernier.

**Décisions du CTO, validées le 2026-12-21 (délégation)** (détail au §15) : **classifieur de Stalwart 1.1.1
(régression logistique FTRL) à la place du « bayésien » du programme, un modèle par
organisation** (J1), **source nouvelle : jeu de règles `stalwartlabs/spam-filter` (MIT OU
Apache-2.0)** et corpus d'essai de Stalwart 0.15.5 (J2), fonctions réseau de Stalwart non
reprises (Pyzor, suivi des liens, listes HTTP, listes d'adresses hachées) (J3), **DNSBL
désactivées par défaut** (J4), seuils par défaut et refus SMTP désactivé au départ (J5),
apprentissage automatique limité (J6), quarantaine hors des boîtes, désactivée jusqu'au lot 13
(J7), transferts d'alias d'un message indésirable (J8), en-têtes ajoutés (J9), modèle partagé
par l'installation non retenu (J10), envoi sortant et rapports de plaintes reportés (J11),
route locale entre organisations (J12), listes d'expéditeurs par compte (J13), droits (J14),
conservation (J15), hachage des traits (J16).

---

## 0. Écarts au plan du programme

| N° | Écart | Raison |
| :- | :--- | :--- |
| X1 | **Pas de classement « bayésien »** : le programme (§3.2, §5) et la feuille de route parlent de classement bayésien ; Stalwart 1.1.1 n'en a plus. Son classifieur est une **régression logistique entraînée par FTRL-Proximal sur des traits hachés** (`nlp/src/classifier/{ftrl,model,feature,train,reservoir}.rs`, `spam-filter/src/modules/classifier.rs`), un modèle global avec des traits propres à chaque compte. Mox (`junk`, MIT) garde un bayésien à la Graham, par compte. | Décision J1 : porter le classifieur de Stalwart (source du programme, meilleure précision attendue, mémoire et calcul bornés) ; le bayésien de Mox reste le repli |
| X2 | **Réputation écrite d'après Mox**, pas portée de Stalwart | Stalwart 1.1.1 n'a plus de module de réputation (aucun fichier `reputation` dans `spam-filter`) ; Mox (`smtpserver/reputation.go`, 430 lignes, MIT) juge un message d'après l'historique des messages « indésirables » et « non indésirables » du même destinataire |
| X3 | **Jeu de règles hors du serveur** | Les règles, scores et listes de Stalwart ne sont pas dans le serveur : ils viennent du dépôt `stalwartlabs/spam-filter` (licence **MIT OU Apache-2.0**, vérifiée), téléchargés au démarrage par défaut. Lyxal les embarque à une version figée (P14), jamais téléchargés (J2) |
| X4 | **Fonctions réseau de Stalwart non reprises** | Pyzor (empreinte du message envoyée à un serveur public, SHA-1), suivi des redirections des liens en HTTP, listes téléchargées (OpenPhish : usage commercial interdit ; PhishTank ; liste des messageries gratuites sans licence), listes d'adresses hachées (`ebl.msbl.org`, `hashbl.surbl.org` : SHA-1 et MD5 absents de `lyxal_crypto`, adresses des correspondants envoyées à un tiers) — J3 |
| X5 | **Taille** : environ 24 000 lignes (essais compris, §10), **XL** comme prévu | Le programme l'avait classé XL ; la partie données (apprentissage, réputation, quarantaine) s'ajoute au portage |

---

## 1. Périmètre

| Élément | Lot 11 ? | Sous-lot |
| :--- | :-: | :-: |
| Analyses du message (en-têtes, `From`, `Reply-To`, sujet, `Message-ID`, `Date`, `Received`, EHLO, IP, domaines, destinataires, MIME, HTML, liens, pièces jointes, DMARC et ARC) | oui | 11a, 11c |
| Jeu de règles composées et table des scores (`stalwartlabs/spam-filter`) embarqués ; scores surchargés par organisation | oui | 11a, 11b |
| Questions DNS d'existence (A, MX du domaine de l'enveloppe et d'EHLO, hôtes des liens) | oui | 11c |
| Listes DNS (DNSBL, DNSWL, URIBL) choisies par l'exploitant | oui, désactivées par défaut (J4) | 11c |
| Classifieur appris, par organisation, avec traits par compte | oui (J1) | 11d |
| Apprentissage : déplacement vers ou hors de « Junk », mots-clés `$Junk` / `$NotJunk` (et `Junk` / `NonJunk` de Thunderbird), fonction publique de retour | oui | 11d |
| Apprentissage automatique : réponse à un message envoyé (sain), adresse piège (indésirable) | oui (J6) | 11d, 11e |
| Réputation par compte (expéditeur, domaine, correspondants, IP) | oui | 11e |
| Listes d'expéditeurs approuvés et bloqués (organisation, compte) | oui (J13) | 11e |
| Dossier « Junk » ; refus SMTP au-delà d'un seuil ; quarantaine hors des boîtes | oui (J5, J7) | 11c, 11f |
| `spamtest`, `spamtestplus` de Sieve (RFC 5235) | oui | 11c |
| Transfert d'alias vers l'extérieur d'un message indésirable (point ouvert du lot 6) | oui (J8) | 11c |
| Greylisting | **non** (J3) | — |
| Partie IA de Stalwart (`analysis/ai`, `LicenseRef-SEL`) | **non** (F5, P13) | — |
| Pyzor, suivi des liens, listes HTTP, EBL, HashBL | **non** (X4, J3) | — |
| Analyse du courrier **sortant** (comptes volés qui envoient du spam) | **non** (J11) | lot 13 |
| Rapports de plaintes ARF (RFC 5965) et boucles de retour des fournisseurs | **non** (J11) | lot 13 |
| Écrans (quarantaine, réglages, listes) et routes HTTP | **non** | lot 13 ; fonctions publiques prêtes dès 11b |
| JMAP (`Email/set` avec `$junk`, aucune méthode anti-spam normalisée) | **non** | lot 12, sur `fn::mail_spam_feedback` |
| Règles locales écrites par l'administrateur (expressions) | **non** | lot 13 (administration) |

---

## 2. Ce qui existe, ce qui manque

### 2.1. Ce qui existe

* **Chaîne de remise** (`delivery/pipeline.rs`, décisions S9, S10) : ordre fixé par le type,
  antivirus → **anti-spam** → filtres → index → chiffrement. L'étape anti-spam (`SpamStage`) est
  vide : verdict `none`, rangé dans `mail_message.reception.spam` (type `"none"`). Une analyse
  par message (`DeliveryPipeline::screen`), puis le dépôt par compte, un contenu par compte
  (M14), une réponse SMTP unique (S8).
* **Contrôles d'authenticité** (lots 5 et 7) : SPF, DKIM, DMARC, nom inverse, ARC, résultats
  rangés dans `Authentication-Results` et `reception` ; quarantaine DMARC (`p=quarantine`) →
  dossier de rôle `junk` (`Screened.junk`, `default_target(junk)`).
* **Dossiers** : rôle `junk` (« Junk », créé avec le compte, lot 4), attribut `\Junk` d'IMAP
  (lot 8) ; `mail_message.keywords` (minuscules) ; `fn::mail_message_move`, `_copy`, `_flags_set`
  (lot 8) ; origines `move` et `copy` des fiches.
* **Sieve** (lot 10) : `lyxal_mail_proto::sieve::SpamVerdict` (`Unknown`, `Ham`,
  `Probability(f64)`, `Spam`) remis à `spamtest` et `spamtestplus` ; aujourd'hui toujours
  `Unknown`. Redirection et réponse d'absence sautées pour un message en « Junk »
  (`SkipReason::Junk`) ; le lot 10 a réservé la même règle pour un message « jugé indésirable »
  (lot 11).
* **Texte** (lot 9) : `lyxal_mail_proto::text` (mots Unicode, bigrammes CJK, NFKD, langue par
  `whatlang`, racines Snowball), `extract` (texte des pièces jointes, borné).
* **Clés** : `FileKeys::seal_hmac_key` / `open_hmac_key` de `lyxal_secrets` (clé HMAC d'un
  compte scellée par la clé « fichiers » de l'organisation, lot 9) ; `HmacKey` et
  `sign_hmac_sha256` de `lyxal_crypto`.
* **Réseau** : résolveur `hickory` du nœud (`[dns]`), résolveur local qui valide DNSSEC en
  option (`trust_ad`, lot 7e) ; liste de blocage et bannissements de l'installation
  (`mail_network_block`, lot 5).
* **Index** : `mail_message (account, message_id)` (fils) — suffit à reconnaître une réponse à un
  message envoyé.

### 2.2. Ce qui manque

1. Les analyses, les règles, les scores, sans réseau ni base (Rust pur).
2. Les questions DNS de l'analyse, bornées, hors du chemin critique autant que possible.
3. Un verdict **par compte** (le classifieur, la réputation et les listes dépendent du compte),
   la décision (boîte de réception, « Junk », quarantaine, refus), les en-têtes.
4. Le classifieur, son stockage, son entraînement, l'apprentissage à partir des gestes des
   utilisateurs.
5. La réputation par compte et les listes d'expéditeurs.
6. La quarantaine hors des boîtes.

---

## 3. Sources

### 3.1. État des copies et mesures

Mesures faites le 21 décembre 2026 sur une copie partielle du commit figé `3adead9` (dossiers
`crates/spam-filter`, `crates/nlp`, `crates/common/src/expr`,
`crates/common/src/config/mailstore/spamfilter.rs`, `crates/registry/src/schema`), **avant**
tri par `strip_sel.py` ; rien compilé ni exécuté. Tri revérifié au début du sous-lot 11a
(`strip_sel.py --check`).

| Source | Fichiers | Lignes | Parties propriétaires | Destination |
| :--- | -: | -: | :--- | :--- |
| Stalwart `crates/spam-filter` | 36 (31 après tri) | 11 143 (10 122 après tri) | `analysis/ai/` (5 fichiers, 1 000 lignes) ; extraits dans `analysis/mod.rs` (6 lignes) et `analysis/score.rs` (15 lignes) | `analysis/*` (sauf `ai`, `pyzor`), `modules/{html,sanitize,expression,dnsbl}` → `lyxal_mail_proto::spam` (porté) ; `modules/classifier.rs` (1 887) : constructeur de jetons porté, entraînement et stockage **réécrits** (§4.4) ; `lib.rs`, `texts.rs` portés |
| dont `analysis/url.rs` | | 662 | | porté **sans** le suivi des redirections en HTTP (`http_get_header`, environ 150 lignes, X4) |
| dont `analysis/pyzor.rs`, `modules/pyzor.rs` | | 53 + 471 | | **non portés** (X4) |
| Stalwart `crates/nlp` | 24 | 8 278 | aucune | `classifier/` (ftrl 132, model 166, feature 217, train 157, reservoir 98, sgd 126, adam 111, mod 49) → `lyxal_mail_proto::spam::classifier` (FTRL seul ; `sgd`, `adam` non portés) ; `tokenizers/types.rs` et `scan.rs` (1 233, jetons typés : adresses, liens, nombres) portés ; mots et racines : **`lyxal_mail_proto::text` du lot 9 réemployé** (une responsabilité = un endroit) ; `stopwords.rs` (4 234, données), `tokenizers/{chinese,japanese}` (`jieba-rs`), `language/search_snippet.rs` non portés |
| Stalwart `crates/common/src/expr` | 13 | 5 128 | aucune (en-têtes `AGPL-3.0-only OR LicenseRef-SEL`, aucun extrait) | tokeniseur, analyseur, évaluation, `if_block` : sous-ensemble employé par les règles (environ 3 000 lignes) → `lyxal_mail_proto::spam::expr` |
| Stalwart `common/src/config/mailstore/spamfilter.rs` | 1 | 853 | aucune | **modèle** des réglages (seuils, limites des DNSBL, paramètres FTRL) ; lecture réécrite (§5) |
| Stalwart `smtp/src/inbound/spam.rs`, `data.rs` (appel du filtre) | — | — | `data.rs` : 1 extrait (6 lignes) | **modèle** de l'insertion dans la session ; écrit pour Lyxal |
| `stalwartlabs/spam-filter` (jeu de règles) | 14 | 3 319 (règles 525, listes 2 794) | — | données embarquées (J2) : `rules/*.toml` (84 règles : composées 31, DNSBL 18, `from` 8, en-têtes 12, destinataires 4, sujet 5, liens 6 ; **79 chargées au 11a** : 63 règles et 16 listes DNS, 5 écartées, J28), `lists/scores.txt` (430 scores), `file_extensions.txt`, `trusted_domains.txt`, `url_redirectors.txt` ; `url_rewriters.txt` **non embarqué** (aucune analyse portée ne le lit) |
| Stalwart `v0.15.5` (`9aecfc1`, 14 février 2026) `tests/resources/smtp/antispam/` | 25 (18 copiés au 11a ; `classifier*`, `llm.test`, `pyzor.test` non) | — | — | corpus d'essai (une vérification par fichier `.test` : message, paramètres, étiquettes attendues), transposé dans les essais de `lyxal_mail_proto` (J2) ; essais publics, absents du commit `3adead9` |
| Mox `junk/` | 3 (+ essais) | 1 302 (`filter.go` 793, `parse.go` 338, `bloom.go` 171) | — (MIT) | repli de J1 (bayésien par compte) ; essais transposés si retenu |
| Mox `smtpserver/reputation.go`, `analyze.go` | 2 (+ essais 427) | 430 + 708 | — (MIT) | **modèle** de la réputation (§4.6) et de l'ordre des décisions ; essais de `reputation_test.go` transposés |

### 3.2. Ce qui n'est pas porté

| Partie | Raison |
| :--- | :--- |
| `analysis/ai/` et ses extraits (`LicenseRef-SEL`) | F5, P13 |
| Pyzor (`analysis/pyzor.rs`, `modules/pyzor.rs`) | empreinte de chaque message envoyée à un serveur public (donnée de nos utilisateurs chez un tiers), SHA-1 absent de `lyxal_crypto` (J3) |
| Suivi des redirections des liens (`url.rs`, `http_get_header`) | requête HTTP vers un lien choisi par l'expéditeur : confirme la lecture au spammeur, porte de détournement (SSRF), délai à la remise (J3) |
| Listes HTTP (`http_lists.toml`) | OpenPhish : usage commercial interdit (conditions lues) ; PhishTank : inscription fermée (à confirmer) ; liste des messageries gratuites : extrait sans licence ; liste des domaines jetables (`disposable/disposable-email-domains`, MIT) : **embarquée** à une version figée au lieu d'être téléchargée (J2) |
| `ebl.msbl.org` (SHA-1 d'adresse), `hashbl.surbl.org` (MD5 d'hôte et chemin) | adresses de correspondants envoyées hachées à un tiers ; primitives absentes de `lyxal_crypto` (J3) |
| Greylisting (`grey_list_expiry`) | retarde le courrier légitime ; peu efficace contre les envois modernes ; une table de triplets en plus (J3) |
| Téléchargement des règles (`spam_filter_rules_url`) | code (expressions) chargé d'Internet sans signature : version figée, mise à jour par plan (P14, J2) |
| `nlp::classifier::{sgd, adam}`, variante `Ccfh` (deux tables, double hachage) | une seule variante (FTRL à un hachage, celle par défaut de Stalwart) ; `Ccfh` ajoutable plus tard si la mesure le justifie |
| Réglages par le `registry` de Stalwart, stockage clé-valeur, `rkyv` des modèles | P4 : données en SurrealDB, modèle en fichier de `lyxal_storage` (§4.4) |
| Fonctions d'expression qui font du réseau ou lisent un magasin de Stalwart (`key_exists` sur des listes HTTP, `hash(…, 'sha1' \| 'md5')`) | X4 ; les règles qui en dépendent sont écartées et listées au 11a |

### 3.3. Écrit pour Lyxal

* Toute la partie SurrealQL (§8) : réglages, listes, échantillons, réputation, fiches des
  modèles, quarantaine, apprentissage par déplacement et mots-clés.
* Le découpage de l'analyse en trois temps sans entrée-sortie dans `lyxal_mail_proto` (§4.2),
  comme l'interprète Sieve (lot 10).
* Le verdict par compte, la décision, les réponses SMTP, les en-têtes, `spamtest`.
* Le stockage, le cache par nœud, l'entraînement sous bail et le hachage à clé des traits
  (§4.4) ; la réputation (d'après Mox).
* Scores des étiquettes propres à Lyxal (réputation, listes, classifieur), dans
  `lyxal_mail_proto::spam::scores` à côté de la table du jeu de règles.

### 3.4. Données et listes extérieures : licences et conditions d'usage

| Donnée ou service | Licence ou conditions (lues le 21 décembre 2026, sauf mention) | Usage proposé |
| :--- | :--- | :--- |
| `stalwartlabs/spam-filter` v3.0.8 (`3a8ce00`, 20 décembre 2026) ou v3.0.4 (`8c2e18b`, 1er novembre 2026, dernière avant le commit figé de Stalwart) | MIT OU Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) ; mention « Copyright (C) 2024, Stalwart Labs » gardée | embarqué (J2) ; les deux licences recopiées dans `crates/lyxal_mail_proto/LICENSES/` |
| Liste des domaines jetables (`disposable/disposable-email-domains`) | MIT (fichier `LICENSE` lu) | embarquée, version figée |
| `trusted_domains.txt`, `url_redirectors.txt`, `file_extensions.txt` | dans le jeu de règles (MIT OU Apache-2.0) | embarqués |
| Liste des suffixes publics | MPL-2.0 (données), déjà embarquée par `psl` (décision S4) | domaine d'organisation (déjà employé par DMARC) |
| **Spamhaus** ZEN, DBL (miroirs publics) | gratuits pour un **usage non commercial** de petites et moyennes organisations ; volume « raisonnable » ; requêtes depuis un **résolveur récursif propre** (ou public avec ECS) ; requêtes d'hébergements mutualisés **refusées** ; usage par des fournisseurs d'accès ou des **services commerciaux de filtrage** : abonnement « Datafeed » ; clé gratuite « Data Query Service » proposée en contournement (conditions de la clé non lues) | désactivé par défaut ; activable avec une clé DQS rangée dans `lyxal_secrets` (J4) |
| **SURBL** (`multi.surbl.org`) | gratuit pour moins de 1 000 utilisateurs **ou** moins de 250 000 messages par jour ; **interdit** dans un produit ou service payant ; au-delà, flux payant | désactivé par défaut |
| **URIBL** (`multi.uribl.com`) | miroirs publics pour les « faibles volumes » ; au-delà, flux payant (seuil non chiffré sur la page lue ; requêtes par résolveurs publics refusées : non vérifié) | désactivé par défaut |
| **DNSWL** (`list.dnswl.org`, `dwl.dnswl.org`) | gratuit sans inscription sous 100 000 requêtes par jour ; abonnement au-delà et pour tout **vendeur commercial** | désactivé par défaut |
| SpamCop, Mailspike, SenderScore, Barracuda, SpamEatingMonkey, `virusfree.cz`, `blocklist.de` | conditions **non lues** (à lire au sous-lot 11c ; Barracuda exige l'inscription des résolveurs, souvenir à vérifier) | désactivés par défaut ; activables seulement après lecture notée dans `SOURCES.md` |

Conséquence : **aucune requête vers un service extérieur n'est faite tant que l'exploitant n'a
pas activé une liste** (réglage de l'installation), et la documentation d'exploitation rappelle
qu'une installation qui vend un service de courrier relève presque partout de l'usage
commercial. Les listes reçoivent l'adresse IP des serveurs expéditeurs et les domaines des liens
reçus (données de tiers), jamais une adresse de nos utilisateurs.

### 3.5. Dépendances

| Crate | Licence | État | Usage |
| :--- | :--- | :--- | :--- |
| `mail-parser` `=1.0.1`, `idna`, `psl`, `unicode-normalization`, `memchr`, `hashify`, `whatlang`, `rust-stemmers`, `ahash`, `hashbrown`, `smallvec` | permissives | déjà dépendances | lecture, domaines, jetons |
| `infer` 0.22 | MIT (confirmé par `cargo deny`, 11a) | déjà dans l'arbre (`lyxal_storage`) | type réel des pièces jointes (`mime.rs`) |
| `decancer` 4 | MIT (confirmé, 11a) | **nouvelle** | caractères trompeurs du nom affiché et du sujet |
| `unicode-security` 0.1 | MIT OR Apache-2.0 (confirmé, 11a) | **nouvelle**, avec sa dépendance `unicode-script` 0.5 (MIT OR Apache-2.0) | scripts mêlés (homographes) des domaines |
| `compact_str` | MIT (à confirmer) | non : remplacé par `String` | — |
| `xxhash-rust` | — | non (J16) | — |

`cargo deny check licenses` à chaque sous-lot. **Aucune crate cryptographique** : `sha1` (dépendance
de `spam-filter`) n'est pas reprise (X4) ; les traits sont hachés par
`lyxal_crypto::sign_hmac_sha256` (J16).

---

## 4. Architecture

### 4.1. Répartition entre crates

| Crate | Contenu du lot 11 |
| :--- | :--- |
| `lyxal_mail_proto::spam` | Analyses, moteur d'expressions, règles et listes embarquées, scores, accumulation et pourcentage, constructeur de jetons du classifieur, FTRL (prédiction, mise à jour, sérialisation du modèle), réservoir d'échantillons. Rust pur, sans base, sans réseau, sans horloge cachée (date remise par l'appelant). |
| `lyxal_mail` (SurrealQL) | Tables, réglages, gardes, événements, fonctions publiques et internes (§8, §9.2) ; apprentissage déclenché dans `fn::mail_message_move`, `_copy`, `_flags_set` réécrites. |
| `lyxal_mail` (Rust) | `spam` : `SpamEngine` (règles compilées, cache des modèles par organisation, questions DNS, verdict par compte), `SpamTrainer` (worker), `SpamSettings` ; `delivery` : `SpamStage` réel, cible par défaut d'après le verdict ; `smtp` : refus ; modèles et wrappers. |
| `apps/lyxal-groupware` | Section `[spam]`, worker `lyxal_mail:mail.spam_train`, tâche `mail.spam_retrain`, sonde, mesures. |

### 4.2. Analyse en trois temps (`lyxal_mail_proto::spam`)

Comme l'interprète Sieve, le crate ne fait aucune entrée-sortie ; l'appelant répond à ses
questions :

1. **Lecture** (`Analysis::new(&message, input)`, synchrone, CPU) : message lu une fois par
   `mail-parser` (le même lu par Sieve et l'index), texte des parties dans les bornes de §5
   (`max_message_text`, `max_body_text`, `max_attachment_text`), liens, domaines, adresses,
   pièces jointes ; étiquettes sans réseau (en-têtes, sujet, MIME, HTML, date, `Received`,
   `Message-ID`, `Reply-To`, destinataires, DMARC et ARC lus de l'entrée). Rend une liste
   **bornée** de questions : `Exists { name, kind: A | Mx }`, `Dnsbl { zone, query }`.
2. **Réponses** (asynchrone, dans `lyxal_mail`) : questions posées en parallèle au résolveur du
   nœud, sous un délai global (§5) ; une question sans réponse dans le délai vaut « inconnu »
   (aucune étiquette), comptée.
3. **Score** (`Analysis::finish(answers)` puis `score(account_inputs)`, synchrone) : étiquettes
   des DNSBL, règles composées évaluées par le moteur d'expressions, scores ; puis, **par
   compte**, ajout des étiquettes du classifieur, de la réputation et des listes, et
   réévaluation des seules règles composées qui les lisent.

API indicative : `SpamInput { client_ip, ehlo, helo_verified, mail_from, rcpt: Vec<String>,
authentication: AuthResults { spf, dkim: Vec<DkimResult>, dmarc, arc, iprev }, tls, local_route,
received_at }` ; `Analysis` ; `Question`, `Answer` ; `Tags` ; `ScoreTable` (scores du jeu de
règles + surcharges de l'organisation) ; `Score { total, percent, tags: Vec<(Tag, f32)> }` ;
`Verdict { Ham, Junk, Quarantine, Reject }` calculé contre des `Thresholds`.

Le moteur d'expressions porté refuse à la compilation toute fonction absente de la liste
fermée du profil Lyxal ; les règles qui ne compilent pas sont **écartées au sous-lot 11a et
listées** dans `SOURCES.md` (jamais en silence : un essai compte les règles chargées).

### 4.3. Place dans la chaîne de remise, verdict, réponses SMTP

```text
antivirus (message) → anti-spam : analyse (message) + verdict (compte) → filtres Sieve (compte)
                    → index → chiffrement → inscription
```

* **Une analyse par message** (temps 1 à 3 jusqu'aux étiquettes communes), sur les octets reçus
  (avant nos en-têtes), dans `DeliveryPipeline::screen`, **hors de la boucle asynchrone**
  (`spawn_blocking`, mémoire réservée sur le budget du nœud, classe « réception SMTP »).
* **Un verdict par compte** : `fn::mail_spam_prepare` (un aller-retour pour tous les comptes du
  message) rend pour chaque compte : réglages effectifs (seuils, surcharges), listes
  d'expéditeurs qui s'appliquent, compteurs de réputation, réponse à un message envoyé, version
  du modèle de l'organisation. Le classifieur et la réputation ajoutent leurs étiquettes, puis
  le score du compte est comparé aux seuils de son organisation.
* **Cible par défaut** (avant Sieve) : `Ham` → boîte de réception ; `Junk` (ou quarantaine
  DMARC) → dossier de rôle `junk` et mot-clé `$junk` ; `Quarantine` → quarantaine (§4.8) ;
  `Reject` → aucun dépôt pour ce compte.
* **Sieve** s'exécute ensuite avec ce verdict (`spamtest`) ; un `fileinto "INBOX"` ou un
  `keep` explicite d'un script l'emporte sur « Junk » (choix de l'utilisateur, comme Stalwart) ;
  la quarantaine et le refus sont décidés **avant** Sieve et ne sont pas annulables par un
  script (protection de l'organisation). Redirections et réponses d'absence sautées pour un
  verdict `Junk` ou au-delà (règle réservée au lot 10, `SkipReason::Junk`).
* **Réponse SMTP** (S8 inchangée, une réponse par transaction) : tous les comptes en `Reject`
  (et aucun transfert ni adresse de retour) → `550 5.7.1 Message refused` (texte neutre, sans
  étiquette ni score) ; sinon `250`, les comptes en `Reject` recevant le message en quarantaine si
  l'organisation en a le seuil (J79), sinon en « Junk »
  (jamais d'abandon silencieux d'un message accepté). Analyse impossible (panne interne) →
  verdict `not_scanned`, remise normale, comptée (l'anti-spam ne bloque jamais le courrier).
* **Rangé** : `mail_message.reception.spam` devient `{ verdict: "ham" | "junk" | "quarantine" |
  "not_scanned", score, percent }` (READONLY), les étiquettes ne sont pas rangées (J9).

Chemins concernés : réception du port 25 ; route locale entre organisations (J12) ; messages
reçus sur une adresse de retour. **Non concernés** : dépôt du titulaire (`APPEND`), dépôt
authentifié (587, 465 : J11), avis composés par le serveur, rapports DMARC et TLS reçus (rangés
sans dépôt, lot 7a), copies et déplacements IMAP.

### 4.4. Classifieur (J1, J10, J16)

* **Algorithme** : celui de Stalwart 1.1.1, porté — régression logistique, FTRL-Proximal
  (`alpha`, `beta`, `l1`, `l2`), traits hachés dans une table de 2^`bits` poids (20 par défaut,
  comme Stalwart), traits pondérés en échelle logarithmique et normés (L2). Jetons : mots (par
  `lyxal_mail_proto::text`, racines), jetons typés (adresses, domaines, liens, nombres, types de
  pièces), préfixés par leur emplacement (sujet, corps, en-tête) ; étiquettes des analyses en
  traits (comme Stalwart).
* **Un modèle par organisation**, jamais partagé entre organisations (J10). Chaque jeton donne
  **deux traits** : un trait de l'organisation et un trait du compte (jeton combiné à
  l'identifiant du compte), comme les traits « de base et du compte » de Stalwart : le modèle
  apprend ce qui est indésirable pour tous les membres **et** pour chacun.
* **Hachage à clé** (J16) : index d'un trait = 64 premiers bits de
  `HMAC-SHA256(clé de l'organisation, emplacement ‖ jeton)` (par `lyxal_crypto::sign_hmac_sha256`),
  le trait du compte mêlant ce résultat à l'identifiant du compte par un mélange d'entiers. La
  clé (32 octets tirés par `OsRng`) est scellée par `FileKeys::seal_hmac_key` de `lyxal_secrets`
  (même mécanisme que la clé de recherche d'un compte, lot 9) et rangée dans `mail_spam_model`.
  Sans la clé maîtresse de l'hôte, ni le modèle ni les échantillons ne permettent de retrouver
  un mot par dictionnaire.
* **Seuil d'activité** : le classifieur n'est consulté qu'après 100 échantillons sains **et** 100
  indésirables dans l'organisation (Stalwart) ; avant, règles, DNSBL et réputation décident
  seules. La probabilité devient une étiquette (`PROB_SPAM_*` / `PROB_HAM_*` du jeu de règles,
  avec ses scores).
* **Stockage** : poids et état FTRL sérialisés dans **un fichier chiffré de `lyxal_storage`**
  (bucket du courrier, clé de fichier scellée comme un contenu) ; fiche `mail_spam_model` en
  SurrealDB : organisation, version, objet, compteurs, date d'entraînement, bail. Taille :
  2^20 × 4 octets = 4 Mio de poids pour la prédiction ; l'état complet de l'entraîneur (z, n)
  mesuré au 11d : 16 Mio en mémoire, 12 Mio au plus dans le fichier (0,6 Mo après 200 messages).
* **Cache par nœud** : poids seuls, par `(organisation, version)` (version rendue par
  `fn::mail_spam_prepare`), retrait du moins récemment employé sous `[spam] model_cache_bytes`
  (256 Mio par défaut, soit 64 organisations à 2^20) ; un modèle absent du cache est lu en
  arrière-plan et le message est jugé **sans classifieur** (aucune attente de la remise), compté.
* **Entraînement** (worker `lyxal_mail:mail.spam_train`, un par nœud, bail par organisation) :
  échantillons réservés par lots (`fn::mail_spam_sample_claim`, génération), contenu lu et
  déchiffré par `lyxal_storage`, jetons, traits hachés **rangés dans l'échantillon** (vecteur
  creux, quelques Kio ; sert aux réentraînements sans relire le contenu), mise à jour en ligne
  du modèle, nouvelle version écrite (`fn::mail_spam_model_commit`, garde de génération).
  Réentraînement complet planifié (`mail.spam_retrain`, toutes les 12 h comme Stalwart) depuis
  le réservoir des échantillons gardés, quand une étiquette a changé (un message sorti de
  « Junk » après y être entré). Calcul hors de la boucle asynchrone.

### 4.5. Apprentissage

| Source | Étiquette | Où c'est décidé |
| :--- | :--- | :--- |
| Message déplacé ou copié **vers** un dossier de rôle `junk` (IMAP `MOVE`, `COPY` ; plus tard JMAP) | indésirable | `fn::mail_message_move`, `_copy` réécrites (SurrealQL) |
| Message déplacé **hors** du rôle `junk` vers un dossier qui n'est ni `junk` ni `trash` | sain | idem |
| Mot-clé `$junk` ou `junk` posé | indésirable | `fn::mail_message_flags_set` réécrite |
| Mot-clé `$notjunk` ou `nonjunk` posé | sain | idem |
| `fn::mail_spam_feedback` (titulaire ; JMAP et écrans plus tard) | choisie | fonction publique |
| Réponse reçue à un message envoyé par le compte (J6) | sain | `fn::mail_delivery_commit` (verdict `ham`, réponse reconnue) |
| Message reçu sur une adresse piège de l'organisation (J6) | indésirable | remise : traits calculés à la remise, aucun contenu gardé |
| Deux listes DNS ou plus (`learn_spam_from_rbl_hits` de Stalwart) | — | **non** par défaut (J6) |

* Un échantillon par `(compte, contenu)` : `mail_spam_sample:⟨<clé du compte>_<clé du contenu>⟩`,
  la dernière étiquette l'emporte (un message mis en « Junk » puis ressorti devient sain).
* Le contenu est lié par `REFERENCE ON DELETE CASCADE` : **un message effacé par l'utilisateur
  efface son échantillon** (ce qui a déjà été appris reste dans les poids, sans être
  réversible ; le prochain réentraînement complet l'oublie).
* Conservation : 180 jours (Stalwart), purge par `mail.maintenance` (J15) ; organisation sans
  apprentissage (`spam_learning = false`) : aucun échantillon écrit.
* Mots-clés `$junk` / `$notjunk` posés **par le serveur** à la remise : ne déclenchent pas
  d'apprentissage (origine `delivery`).

### 4.6. Réputation (d'après Mox, J14)

Compteurs `ham` / `spam` et deux dernières étiquettes, **par compte**, pour des identités
hachées (HMAC de la clé de l'organisation sur `compte ‖ sorte ‖ valeur`) :

| Sorte | Valeur | Condition |
| :--- | :--- | :--- |
| `from` | adresse de `From` | séparée selon que DMARC est `pass` ou non (Mox : `MsgFromValidated`) |
| `from_domain`, `from_org` | domaine, domaine d'organisation de `From` | idem |
| `dkim` | domaine d'une signature DKIM valide | — |
| `spf` | domaine SPF `pass` de `MAIL FROM` | — |
| `ip` | réseau `/24` (IPv4) ou `/48` (IPv6) du client | jamais pour la route locale |
| `sent_to` | adresse à laquelle le compte a écrit | écrite par le worker d'envoi (lot 6) après la remise d'un dépôt authentifié |

Mise à jour : à l'écriture d'un échantillon (apprentissage) et à l'envoi (`sent_to`). Lecture :
`fn::mail_spam_prepare` lit au plus 8 fiches par compte par identifiant (aucun index). Effet :
étiquettes `REP_*` (Lyxal) avec scores, par exemple « deux derniers messages de cette adresse
validée jugés sains » (fort négatif), « jugés indésirables » (positif), « le compte a écrit à
cette adresse » (négatif) ; ordre et conclusions de Mox (`reputation.go`, essais transposés).
Réputation de l'**installation** (IP des expéditeurs, toutes organisations confondues) : non
(J10, isolement des organisations ; la liste de blocage du lot 5 reste l'outil de
l'exploitant).

### 4.7. Listes d'expéditeurs (J13)

`mail_spam_sender` : organisation, compte (absent : liste de l'organisation), `allow` ou
`block`, adresse ou domaine (`@exemple.fr`), validés par `lyxal_core`. **Approuvé** ne vaut que
pour un `From` authentifié (DMARC `pass`, ou DKIM aligné) — sinon un faussaire passerait (règle
de Mox) — et donne une étiquette `USER_ALLOW` fortement négative ; **bloqué** donne
`USER_BLOCK` (verdict `Junk` au moins, jamais un refus SMTP). 500 entrées par compte, 5 000 par
organisation (J13). Texte en clair, lisible par le titulaire (ses propres listes) et
l'administrateur (liste de l'organisation) seulement.

### 4.8. Quarantaine (J7)

* Seuil `spam_quarantine_score` de l'organisation (absent par défaut : **désactivée**).
* Un message au-delà est **retenu hors des boîtes** : contenu écrit chiffré comme un message,
  fiche `mail_quarantine` (organisation, compte, contenu, score, verdict, raison
  `score` | `attachment` | `dmarc`, enveloppe minimale : date, expéditeur, sujet — lisibles du
  seul titulaire, comme `mail_message.envelope`), échéance (30 jours, J15).
* Le titulaire liste, libère (inscription dans la boîte de réception par
  `fn::mail_delivery_commit`, échantillon sain si l'apprentissage est actif) ou supprime ; il est
  prévenu par l'événement `mail.spam.quarantined` (sans donnée personnelle) qu'un module de
  notification peut résumer. L'administrateur voit **des nombres** par compte, jamais
  l'expéditeur ni le sujet (M11).
* Aucune vue IMAP : la libération passe par les fonctions publiques, puis par les écrans et
  routes du lot 13 ; c'est pourquoi la quarantaine reste désactivée par défaut jusque-là.

### 4.9. Transferts d'alias, adresses de retour, rapports

* **Alias vers l'extérieur** (point ouvert du lot 6, J8) : un message jugé `Junk` (score ou
  quarantaine DMARC) **n'est pas transféré** ; si le message n'a **que** des transferts
  extérieurs comme destinataires, il est refusé `550 5.7.1` (l'expéditeur est prévenu par son
  serveur, aucune rétrodiffusion) ; sinon le transfert est sauté et compté, les copies locales
  vont en « Junk ».
* **Adresses de retour** (`rp=`, avis reçus) : analyse comme le reste (un avis forgé est un
  spam classique), sans refus SMTP (un avis légitime ne doit jamais être perdu) : au pire
  « Junk ».
* **Adresses de rapport** (lot 7a) : pas d'analyse (rien n'est déposé en boîte).

### 4.10. Listes DNS et résolveur (J4)

* Zones du jeu de règles (`rules/dnsbl.toml`, 18 entrées) déclarées au catalogue embarqué ;
  l'exploitant active celles qu'il a le droit d'interroger (`mail_settings.spam_dnsbl`, portée
  installation) ; une zone Spamhaus DQS prend la clé rangée dans `lyxal_secrets`
  (`spam_dnsbl_key`, chemin seulement, clé en `SecretString`, jamais au journal ni dans une
  mesure ; elle voyage dans la question DNS, en clair sur le réseau : limite connue du service).
* Bornes (Stalwart : 50 par sorte ; Lyxal plus serré) : 1 adresse IP (client), 10 domaines, 20
  liens par message, 16 questions en vol par message, délai global de 1,5 s (§5) ; réponses
  `127.0.0.x` lues selon la zone (codes de Spamhaus, de DNSWL) ; une réponse hors de
  `127.0.0.0/8` (zone détournée ou « refusée » par l'opérateur, comme `127.255.255.254` de
  Spamhaus) ⇒ aucune étiquette, zone marquée en erreur, comptée et sonde « dégradé ».
* **Résolveur** : celui du nœud (`[dns]`). Spamhaus refuse les résolveurs publics et mutualisés :
  la documentation d'exploitation demande un résolveur récursif local (Unbound, déjà conseillé
  pour DANE au lot 7e). Aucune liste n'est interrogée pour la route locale (J12).

### 4.11. En-têtes ajoutés (J9)

`X-Spam-Status: Yes|No, score=<s>, required=<seuil>` et `X-Spam-Score: <s>` ajoutés à la copie de
chaque compte (un contenu par compte, M14), après retrait de tout `X-Spam-*` reçu (comme les
`Authentication-Results` falsifiés). Pas de liste des étiquettes dans le message (elle
renseignerait un spammeur qui s'envoie des essais) : les étiquettes principales vont au journal
de remise (noms de règles seulement, §7.4).

### 4.12. Chiffrement des boîtes (P15)

L'analyse et le verdict se font **sur le clair, à la remise**, avant l'étape de chiffrement :
rien ne change pour le niveau A. Niveau B (lot 12 bis) : l'apprentissage **après coup** relit le
contenu, impossible pour une boîte chiffrée à la clé de l'utilisateur ; ce plan ne garde donc
aucun contrat qui suppose le contenu relisible hors du worker, et le plan du 12 bis tranchera
(traits hachés gardés dès la remise pour ces comptes, ou apprentissage coupé). Niveau C : un
message chiffré par l'expéditeur n'expose que ses en-têtes ; l'analyse fonctionne en mode
dégradé, sans hypothèse sur le corps.

---

## 5. Réglages

**Hôte** (`[spam]` de `lyxal-groupware`, protège le nœud ; contrôlé au démarrage) :

| Réglage | Défaut | Bornes | Stalwart |
| :--- | -: | :--- | :--- |
| `enabled` | `true` | — | `enable` |
| `max_message_text_bytes` / `max_body_text_bytes` / `max_attachment_text_bytes` | 1 Mio / 256 Kio / 64 Kio | 64 Kio à 16 Mio | idem |
| `analysis_deadline_ms` (temps 1 et 3, hors DNS) | 200 | 20 à 2 000 | — |
| `dns_deadline_ms` (temps 2, toutes questions) | 1 500 | 200 à 5 000 | — |
| `dns_in_flight` (par message) / `dnsbl_domains` / `dnsbl_urls` | 16 / 10 / 20 | 1 à 64 / 0 à 50 / 0 à 50 | 50 par sorte |
| `model_cache_bytes` (lu à partir du 11d, J42) | 256 Mio | 0 à 8 Gio | — |
| `train_batch` / `train_interval_seconds` (lus à partir du 11d, J42) | 200 / 60 | 1 à 2 000 / 10 à 3 600 | — / `train_interval` 12 h (réentraînement) |

**Installation** (`mail_settings`, portée installation, droit de l'exploitant) :
`spam_dnsbl` (zones activées, vide), `spam_dnsbl_key` (chemin `lyxal_secrets`, absent),
`spam_model_bits` (20 ; 16 à 22), `spam_min_samples` (100), `spam_sample_retention_days`
(180 ; 30 à 400), `spam_quarantine_retention_days` (30 ; 1 à 90).

**Organisation** (`mail_settings`, plafonnés par l'installation) : `spam_enabled` (`true`),
`spam_junk_score` (5,0, Stalwart), `spam_quarantine_score` (absent), `spam_reject_score`
(absent : J5), `spam_scores` (surcharges `étiquette → score`, 256 au plus, ±100),
`spam_learning` (`true`), `spam_learn_replies` (`true`), `spam_traps` (adresses pièges : voir
`mail_address.kind = "trap"`, §8).

---

## 6. Confidentialité

* **Pourquoi par organisation** (J1) : l'organisation est déjà la frontière d'isolement de
  toutes les données de Lyxal (`tenant`) ; un modèle par compte n'apprendrait presque rien
  (quelques gestes par mois), un modèle de l'installation mêlerait les gestes d'organisations
  étrangères (empoisonnement par une autre organisation, déduction de ce qu'une autre reçoit).
  Les traits **par compte** du modèle de l'organisation rendent la personnalisation sans
  stockage par compte. Un membre ne peut pas lire le modèle ; il pourrait au mieux sonder ses
  propres verdicts, et les traits rares appris d'un seul compte restent dans les traits de ce
  compte pour l'essentiel (mesure de ce point au 11d, sur corpus : l'influence d'un jeton vu
  dans un seul compte sur le verdict des autres comptes). Mesuré : un mot marqué 50 fois par un
  compte porte un message sain ordinaire à 0,73 chez lui, 0,02 chez un compte qui a appris, 0,14
  chez un compte neuf ; un message fait de ce seul mot bascule pour tous (0,95).
* **Rien en clair** : jetons, identités de réputation et traits rangés hachés à clé (HMAC), clé
  scellée par `lyxal_secrets` ; modèle chiffré au repos ; échantillons effacés avec le message.
* **Hors de la base** : ni événement, ni journal, ni mesure ne porte une adresse, un domaine,
  une IP, un sujet ou un mot. Les étiquettes (noms de règles) et les zones DNS (noms de
  configuration) ne sont pas des données personnelles.
* **Vers l'extérieur** : seules les DNSBL activées par l'exploitant reçoivent l'IP du serveur
  expéditeur et des domaines de liens ; rien d'autre ne quitte l'installation (X4).
* **Effacement** : suppression d'un compte → ses échantillons, sa réputation, ses listes, sa
  quarantaine ; suppression d'une organisation → son modèle (fiche et fichier) et sa clé.

---

## 7. Droits, événements, mesures

### 7.1. Droits (J14)

| Action | Qui |
| :--- | :--- |
| Réglages de l'organisation, liste de l'organisation, état du modèle, remise à zéro du modèle | `mail.domain.manage` (administrateur de l'organisation) |
| Réglages de l'installation, zones DNSBL | exploitant (`fn::mail_can({ action: "manage" })` sans organisation, comme la liste de blocage) |
| Listes du compte, retour (`fn::mail_spam_feedback`), quarantaine du compte | titulaire (`mail.mailbox.access`) |
| Préparation du verdict, échantillons, modèle, réputation | session système, compte de service `mail.worker` |

Aucun droit nouveau (J14).

### 7.2. Événements (`fn::event_publish`, sans donnée personnelle)

* `mail.message.received` : charge enrichie d'un champ `spam` (`ham`, `junk`, `not_scanned`),
  réécrite en place.
* `mail.spam.quarantined` : `{ tenant, account, quarantine, reason, at }` (aucun expéditeur ni
  sujet).
* `mail.spam.model_trained` : `{ tenant, version, ham_samples, spam_samples, kind:
  "online" | "full", at }`.
* `mail.spam.model_reset` : `{ tenant, at }`.

Producteur sans consommateur connu (§5.6.1).

### 7.3. Mesures (`/metrics`, section `mail.spam`, sans adresse, domaine, IP ni mot)

Messages analysés et non analysés (motif) ; verdicts par classe ; histogramme des scores (paliers
fixes) ; durée des temps 1, 2, 3 et de la préparation ; questions DNS par sorte et issue (zone
par son identifiant de configuration, `listed`, `clean`, `timeout`, `error`, `refused`) ;
étiquettes vues (compteur par nom de règle, liste fermée du jeu embarqué) ; classifieur
(consulté, inactif faute d'échantillons, modèle absent du cache, mémoire du cache) ;
apprentissage (échantillons par source et étiquette, lots, durée, versions écrites,
réentraînements) ; réputation (fiches lues, étiquettes par sorte) ; refus SMTP, transferts
sautés, quarantaines, libérations.

### 7.4. Journal et sondes

Une ligne par message analysé : identifiant de remise, score, verdict, cinq étiquettes
principales (noms), durée — ni adresse, ni sujet. Sonde « dégradé » : plus de la moitié des
questions DNSBL en échec ou refusées sur 5 minutes ; échantillons en attente depuis plus d'une
heure ; réentraînement en échec trois fois de suite. Jeu de règles qui ne compile pas : arrêt au
démarrage (c'est du code embarqué, jamais une donnée saisie).

---

## 8. Données (SurrealQL)

### 8.1. Tables nouvelles (`schema/29_` à `schema/33_`)

| Table | Identifiant | Champs principaux | Droits |
| :--- | :--- | :--- | :--- |
| `mail_spam_model` | `mail_spam_model:⟨<clé de l'organisation>⟩` | `tenant`, `key` (`{ sealed, key_id, created_at }`, posée une fois), `bits`, `version`, `object` (`lyxal_storage`, absent avant le premier entraînement), `ham_samples`, `spam_samples`, `trained_at`, `retrained_at`, `lease` (`{ node, generation, until }`) | lecture : administrateur (sans `key` ni `object`, par fonction) ; écriture : session système |
| `mail_spam_sample` | `⟨<clé du compte>_<clé du contenu>⟩` | `tenant`, `account`, `content` (`REFERENCE ON DELETE CASCADE`), `label` (`ham`, `spam`), `source`, `features` (octets, absent tant que le worker ne l'a pas lu), `state` (`pending`, `trained`), `lease`, `created_at`, `expires_at` ; index `(state, created_at)`, `expires_at` | session système, compte de service |
| `mail_spam_reputation` | `⟨<clé du compte>_<empreinte>⟩` | `tenant`, `account`, `kind`, `ham`, `spam`, `last` (deux étiquettes), `updated_at` ; index `updated_at` (purge) | idem |
| `mail_spam_sender` | `s<UUID v7>` | `tenant`, `account?`, `kind` (`allow`, `block`), `value`, `value_key` (calculé, minuscules) ; index unique `(tenant, account, value_key)` | titulaire (compte), `mail.domain.manage` (organisation) |
| `mail_quarantine` | `q<UUID v7>` | `tenant`, `account`, `content` (lecteur du contenu, comme un message), `score`, `reason`, `envelope { date, from, subject }`, `received_at`, `expires_at`, `released_at?` ; index `(account, received_at)`, `expires_at` | titulaire ; administrateur : nombres seulement (fonction) |

### 8.2. Champs nouveaux et réécrits

* `mail_message.reception.spam` : `{ verdict, score, percent }` au lieu de `"none"`.
* `mail_address.kind` : sorte `trap` (adresse piège : acceptée, rien déposé, échantillon
  indésirable), réservée à l'administrateur (J6).
* `mail_settings` : réglages du §5.
* `mail_content` : la quarantaine compte parmi les lecteurs (`refs`), comme un message.

### 8.3. Gardes

Événements de garde (`fn::mail_write_refusal`) : `tenant`, `account` immuables ; `mail_spam_model.key`
posée une fois (rescellement seul ensuite, comme `search_key`) ; `version` croissante ;
compteurs d'échantillons tenus par la garde de `mail_spam_sample` ; limites des listes
d'expéditeurs contrôlées aussi par la garde (une écriture directe ne les contourne pas) ;
`mail_quarantine` : libérée une fois.

### 8.4. Fonctions réécrites en place (zéro dette, tous les appelants mis à jour)

| Fonction | Changement |
| :--- | :--- |
| `fn::mail_delivery_commit` | élément : `reception.spam` objet ; cible `quarantine` (exclusive des autres cibles) ; échantillon d'apprentissage automatique (`learn: { label, source, features? }`) écrit dans la transaction ; mot-clé `$junk` posé avec la cible par défaut `junk` |
| `fn::mail_message_move`, `fn::mail_message_copy` | rôle du dossier source et cible ⇒ échantillon (§4.5), si l'organisation apprend ; un appel de 1 à 1 024 messages écrit ses échantillons en un lot |
| `fn::mail_message_flags_set` | mots-clés `$junk`, `junk`, `$notjunk`, `nonjunk` ajoutés ⇒ échantillon |
| `fn::mail_settings_set`, `fn::mail_settings_get`, `fn::mail_settings_effective` | réglages du §5 |
| `fn::mail_account_purge_step`, `fn::mail_delivery_purge` | échantillons, réputation, listes, quarantaine du compte ; échus |
| `fn::mail_address_create` | sorte `trap` |

Appelants Rust à mettre à jour : `DeliveryPipeline`, `SpamStage`, `MailIngest::receive`,
`Reception` (route locale, adresses de retour, transferts), `DsnComposer`, modèles
`DeliveryItem`, `ReceptionResults`, `ResolvedRecipient`, IMAP (`MOVE`, `COPY`, `STORE`), essais
`reception.rs`, `returns.rs`, `delivery.rs`, `imap*.rs`, `sieve.rs`.

---

## 9. Contenu exigé par `AGENTS.md` §3

### 9.1. Fonctions de `lyxal_core` réutilisées

* Fonctions appelées souvent (préparation du verdict, échantillons, déplacements) :
  `fn::validation_fields_execute` avec `fn::validation_record`, `fn::validation_enum`,
  `fn::validation_float`, `fn::validation_integer_range`, `fn::validation_boolean`,
  `fn::validation_array_length`, `fn::validation_array_of_strings`,
  `fn::validation_hexadecimal` (empreintes), `fn::validation_bytes` (traits),
  `fn::validation_max_serialized_length`.
* Listes d'expéditeurs : `fn::validation_email`, `fn::validation_domain` ;
  `fn::sanitize_object_execute` (`trim`, `lowercase`) ; réglages : moteur
  `fn::validation_object_execute` (comme aujourd'hui), `fn::validation_object_keys` et
  `fn::validation_regex` (noms d'étiquettes `^[A-Z0-9_]{1,64}$` des surcharges),
  `fn::validation_dns_name` (zones).
* Élément de `fn::mail_delivery_commit` : primitives appelées directement et
  `fn::validation_checks_report` (forme déjà décidée, S12 et P4 : aucune décision nouvelle).
* **Aucun besoin nouveau du Core** : l'analyse et le classifieur sont en Rust (traitement d'un
  message, calcul lourd, §10 des standards).

### 9.2. Fonctions SurrealQL nouvelles (`$params: object`, `fn::result_ok` / `fn::error_result`, `COMMENT`)

| Fonction | Droit | Paramètres → résultat |
| :--- | :--- | :--- |
| `fn::mail_spam_prepare` | session système, `mail.worker` | `{ tenant, accounts: 1 à 64 × { account, reputation: [empreinte] ≤ 8, replies: [Message-ID] ≤ 16 }, senders: { address, domain, org_domain, authenticated } }` → `{ settings, model: { version, bits, active } \| NONE, accounts: [{ account, allow, block, reputation: [{ hash, ham, spam, last }], replied }] }` |
| `fn::mail_spam_feedback` | titulaire | `{ messages: 1 à 256, label }` → `{ recorded }` (`MAIL_SPAM_LEARNING_DISABLED`) |
| `fn::mail_spam_sender_list` | titulaire ; `mail.domain.manage` (organisation) | `{ account? \| tenant?, kind?, cursor? }` → `{ items, cursor }` |
| `fn::mail_spam_sender_add` | idem | `{ account? \| tenant?, kind, value }` → `{ entry }` (`MAIL_SPAM_SENDER_INVALID`, `_EXISTS`, `_LIMIT`) |
| `fn::mail_spam_sender_remove` | idem | `{ entry }` → `{ entry }` (`DELETE … RETURN BEFORE` vérifié) |
| `fn::mail_spam_model_status` | `mail.domain.manage` | `{ tenant? }` → `{ active, version, ham_samples, spam_samples, trained_at, retrained_at }` |
| `fn::mail_spam_model_reset` | `mail.domain.manage` | `{ tenant? }` → `{ reset }` (modèle, échantillons et réputation de l'organisation effacés ; nouvelle clé) |
| `fn::mail_quarantine_list` | titulaire | `{ account?, cursor?, limit ≤ 100 }` → `{ items: [{ quarantine, received_at, score, reason, envelope }], cursor }` |
| `fn::mail_quarantine_release` | titulaire | `{ quarantine, learn (vrai) }` → `{ message }` (`MAIL_QUARANTINE_NOT_FOUND`, `_RELEASED`) |
| `fn::mail_quarantine_delete` | titulaire | `{ quarantine }` → `{ quarantine }` |
| `fn::mail_quarantine_summary` | `mail.domain.manage` | `{ tenant? }` → `{ accounts: [{ account, count, oldest }] }` |
| `fn::mail_spam_sample_claim` | session système | `{ node, generation, limit ≤ 2 000 }` → `{ samples: [{ sample, tenant, account, content, label, features? }] }` |
| `fn::mail_spam_sample_record` | session système | `{ generation, items: [{ sample, features, reputation: [{ hash, kind }] }] }` → `{ recorded }` (`MAIL_SPAM_LEASE_LOST`) |
| `fn::mail_spam_model_claim` / `fn::mail_spam_model_commit` | session système | bail du modèle d'une organisation ; `{ tenant, generation, version, object, ham_samples, spam_samples, kind }` → `{ version }` |
| `fn::mail_spam_key_set` | session système | `{ tenant, sealed, key_id }` → `{ key }` (posée une fois) |
| `fn::mail_spam_key_open` | session système | `{ tenant }` → `{ key?, reset_at?, learning }` (11e) |
| `fn::mail_spam_trap_record` | session système | `{ tenant, digest, features, reset_at }` → `{ result: recorded, known, limit, disabled ou stale }` (11e) |
| `fn::mail_spam_sent_record` | session système (worker d'envoi) | `{ items: 1 à 500 × { account, hash } }` → `{ recorded }` |

Fonctions internes : `fn::mail_spam_settings` (réglages effectifs), `fn::mail_spam_learn` (écrit
un lot d'échantillons ; appelée par les fonctions de §8.4), `fn::mail_spam_purge`,
`fn::mail_quarantine_put` (appelée par `fn::mail_delivery_commit`). Chaque fonction sous 300
lignes ; écriture principale vérifiée (`MAIL_WRITE_FORBIDDEN`).

### 9.3. Types Rust

`lyxal_mail::models::spam` (`#[derive(SurrealValue)]`, wrappers `store.call_fn` d'une ligne) :
`SpamPrepareParams` / `SpamPrepared` (`SpamAccountPrepared`, `SpamModelRef`,
`SpamEffectiveSettings`) ; `SpamFeedbackParams` / `SpamFeedbackResult` ;
`SpamSenderListParams` / `SpamSenderPage` ; `SpamSenderAddParams` / `SpamSenderEntry` ;
`SpamSenderRemoveParams` / `SpamSenderRemoveResult` ; `SpamModelStatusParams` /
`SpamModelStatus` ; `SpamModelResetParams` / `SpamModelResetResult` ;
`QuarantineListParams` / `QuarantinePage` ; `QuarantineReleaseParams` /
`QuarantineReleaseResult` ; `QuarantineDeleteParams` / `QuarantineDeleteResult` ;
`QuarantineSummaryParams` / `QuarantineSummary` ; `SpamSampleClaimParams` /
`SpamSampleBatch` ; `SpamSampleRecordParams` / `SpamSampleRecordResult` ;
`SpamModelClaimParams` / `SpamModelLease` ; `SpamModelCommitParams` / `SpamModelCommitResult` ;
`SpamKeySetParams` / `SpamKeySetResult` (internes au crate, 11d) ; `SpamSentRecordParams` / `SpamSentRecordResult`.
Réécrits : `ReceptionResults.spam: SpamResult` (verdict, score, pourcentage),
`DeliveryTarget::Quarantine`, `DeliveryItem.learn`.

`lyxal_mail::spam` : `SpamEngine`, `SpamSettings` (section `[spam]`), `ModelCache`,
`SpamTrainer` (worker), `SpamMetrics`. `lyxal_mail_proto::spam` : `SpamInput`, `Analysis`,
`Question`, `Answer`, `Tags`, `ScoreTable`, `Score`, `Thresholds`, `Verdict`, `RuleSet`
(règles embarquées compilées), `expr::{Expr, Compiler}`, `classifier::{Model, Trainer, Ftrl,
FeatureHasher, Features, Reservoir}`, `tokens::TokenBuilder`. `SpamVerdict` de Sieve alimenté
par `Score::percent`.

### 9.4. Codes d'erreur nouveaux (master data, thème nouveau `error/antispam/`, fr / en)

| Code | Sens | À réessayer |
| :--- | :--- | :-: |
| `MAIL_MESSAGE_SPAM` | message refusé comme indésirable (réponse SMTP `550 5.7.1`) | non |
| `MAIL_SPAM_LEARNING_DISABLED` | apprentissage coupé par l'organisation | non |
| `MAIL_SPAM_SENDER_INVALID` | adresse ou domaine invalide | non |
| `MAIL_SPAM_SENDER_EXISTS` | entrée déjà présente | non |
| `MAIL_SPAM_SENDER_LIMIT` | nombre d'entrées atteint | non |
| `MAIL_SPAM_SENDER_NOT_FOUND` | entrée absente ou invisible | non |
| `MAIL_SPAM_LEASE_LOST` | bail d'échantillons ou de modèle perdu (worker) | oui |
| `MAIL_SPAM_MODEL_NOT_FOUND` | aucun modèle pour l'organisation | non |
| `MAIL_QUARANTINE_NOT_FOUND` | élément absent, échu ou invisible | non |
| `MAIL_QUARANTINE_RELEASED` | élément déjà libéré | non |

Codes réutilisés : `MAIL_INVALID_PARAMETERS`, `MAIL_PERMISSION_DENIED`, `MAIL_WRITE_FORBIDDEN`,
`MAIL_ACCOUNT_NOT_FOUND`, `MAIL_MESSAGE_NOT_FOUND`, `MAIL_QUOTA_EXCEEDED`. 82 → 92 codes
`MAIL_*`.

### 9.5. Besoins signalés au CTO

* **Cryptographie** : **aucune extension**. HMAC-SHA256 (`sign_hmac_sha256`, `HmacKey`) pour le
  hachage des traits et des identités ; clés scellées par `FileKeys::seal_hmac_key` ;
  `OsRng` pour les clés. Les primitives que la source emploie et que `lyxal_crypto` n'offre pas
  (SHA-1 de Pyzor et de l'EBL, MD5 de HashBL) ne sont **pas** demandées : leurs fonctions ne sont
  pas reprises (X4, J3). Si le CTO voulait EBL ou HashBL, il faudrait une empreinte SHA-1 et MD5
  « non sécuritaire » dans `lyxal_crypto` (extension à valider).
* **Core** : aucun besoin nouveau.
* **Dépendances** : `decancer`, `unicode-security` (nouvelles, licences à confirmer) ; `infer`
  (déjà dans l'arbre).
* **Sources nouvelles figées** (P14) : jeu de règles `stalwartlabs/spam-filter`, liste
  `disposable-email-domains`, essais de Stalwart 0.15.5 (J2).

---

## 10. Sous-lots et estimation

Chaque sous-lot est une PR qui compile, passe ses essais et met à jour `README.md`, `ROADMAP.md`
et `SOURCES.md`.

| Sous-lot | Contenu | Crates | Lignes (essais compris) | Taille |
| :- | :--- | :--- | -: | :-: |
| **11a — Moteur d'analyse** | `lyxal_mail_proto::spam` : analyses (§3.1), moteur d'expressions (sous-ensemble, liste fermée de fonctions), jeu de règles et listes embarqués (règles qui ne compilent pas listées), scores et verdict (constructeur de jetons du classifieur reporté au 11d, J30) ; corpus de Stalwart 0.15.5 transposé ; cibles de fuzzing `spam_analyze`, `spam_expr` ; mesures (§12) | `lyxal_mail_proto` | 9 000 | L |
| **11b — Socle SurrealQL** | tables, champs, gardes, événements, fonctions §9.2, réécritures §8.4 avec appelants Rust ; erreurs `error/antispam/` ; banc `tests/antispam.test.surql` ; mesures de `fn::mail_spam_prepare` et des déplacements avec apprentissage | `lyxal_mail` | 4 000 | M |
| **11c — Étape anti-spam** | `SpamEngine` (sans classifieur), questions DNS et DNSBL, verdict par compte, cible par défaut, `$junk`, en-têtes, `spamtest`, refus SMTP, transferts d'alias (J8), route locale (J12), section `[spam]`, mesures, sonde | `lyxal_mail`, hôte | 3 500 | M |
| **11d — Classifieur et apprentissage** | FTRL et traits hachés à clé (`lyxal_mail_proto`), clé et modèle par organisation, fichier `lyxal_storage`, cache, worker `mail.spam_train`, tâche `mail.spam_retrain`, apprentissage IMAP, `fn::mail_spam_feedback`, réponses et pièges ; mesure de l'isolement entre comptes (§6) | `lyxal_mail_proto`, `lyxal_mail`, hôte | 4 500 | L |
| **11e — Réputation et listes** | réputation par compte (essais de Mox transposés), `sent_to` au worker d'envoi, listes d'expéditeurs | `lyxal_mail` | 2 000 | M |
| **11f — Quarantaine, conformité, documents** | quarantaine (§4.8), purge ; corpus réels de conformité (§11.3), mesures de bout en bout, documents définitifs, suppression de ce plan | tous | 1 500 | M |
| **Total** | | | **≈ 24 500** | **XL** |

---

## 11. Essais

### 11.1. Banc SurrealQL (`tests/antispam.test.surql`, `scripts/ci/test_lyxal_modules.py`)

Chaque fonction nouvelle ou réécrite appelée sous : session système, compte de service,
titulaire, autre membre, administrateur, exploitant, autre organisation. Cas : préparation
(réglages effectifs, surcharges plafonnées, listes du compte et de l'organisation, réputation,
réponse reconnue, modèle absent ou inactif, 64 comptes) ; listes (ajout, doublon sans casse,
invalide, limite par la fonction **et** par écriture directe, suppression, invisibles d'un autre
membre) ; apprentissage par `MOVE` vers et hors de « Junk », vers la corbeille (rien), `COPY`,
mots-clés (quatre formes), organisation sans apprentissage (rien), dernière étiquette qui
l'emporte, échantillon effacé avec le contenu ; bail des échantillons et du modèle (génération
perdue → `MAIL_SPAM_LEASE_LOST`) ; version du modèle croissante ; clé posée une fois ;
quarantaine (inscription, liste du titulaire, invisible de l'administrateur sauf nombres,
libération une fois, suppression, échéance, contenu gardé tant qu'elle le lit) ; adresse piège ;
`reception.spam` rangé ; remise à zéro ; événements publiés une fois, sans adresse ni sujet ;
écritures filtrées (`MAIL_WRITE_FORBIDDEN`) ; purge d'un compte et suppression d'une
organisation (modèle, clé, échantillons, réputation, listes, quarantaine).

### 11.2. Essais Rust

* `lyxal_mail_proto::spam` : corpus de Stalwart 0.15.5 (`tests/resources/smtp/antispam/*.test`,
  25 fichiers, étiquettes attendues), écarts dus à la version 1.1.1 ou aux parties non portées
  écrits un par un ; chaque règle du jeu embarqué compilée et déclenchée au moins une fois par
  un message construit ; expressions refusées (fonction hors liste) ; bornes (texte, liens,
  questions, échéance) ⇒ jamais de panique ; FTRL : convergence sur `classifier.ham` /
  `classifier.spam` du même corpus, sérialisation stable, traits identiques à clé égale et
  différents à clé différente ; fuzzing (`spam_analyze`, `spam_expr`).
* `lyxal_mail` (`tests/it/antispam.rs`, base embarquée, faux résolveur, faux DNSBL) : verdicts
  `Ham`, `Junk`, quarantaine, refus (tous les comptes, un seul) ; `spamtest` vu par Sieve et
  `fileinto "INBOX"` qui l'emporte ; redirection et réponse d'absence sautées ; transfert d'alias
  sauté ou refusé (J8) ; avis sur adresse de retour jamais refusé ; zone DNSBL qui répond hors de
  `127.0.0.0/8` ⇒ aucune étiquette ; délai DNS dépassé ⇒ remise sans attendre davantage ;
  classifieur absent du cache ⇒ remise sans lui ; apprentissage de bout en bout (100 + 100
  échantillons par `MOVE`, modèle actif, verdict qui change) ; deux nœuds (modèle entraîné sur
  l'un, nouvelle version employée par l'autre) ; listes approuvées ignorées pour un `From` non
  authentifié ; aucune adresse, aucun sujet, aucun mot au journal ni dans les mesures (essai qui
  lit le journal capturé).
* Hôte : section `[spam]` contrôlée, worker et tâche inscrits, sonde, `/metrics`.

### 11.3. Conformité (hors CI jusqu'au lot 21, décision P10)

* **Corpus publics** (licences à vérifier au 11f, jamais copiés dans le dépôt, récupérés par
  `fetch_sources.sh`) : corpus public de SpamAssassin (`spamassassin.apache.org/old/publiccorpus`,
  licence à lire), TREC 2007 Public Spam Corpus (usage soumis à accord, à lire). Mesures : taux
  de faux positifs et de faux négatifs avec règles seules, avec DNSBL simulées, puis avec le
  classifieur entraîné sur une moitié et éprouvé sur l'autre. Objectif proposé : moins de 0,1 %
  de faux positifs à 5,0.
* **Oracle différentiel** : le même message analysé par Stalwart 1.1.1 compilé hors du dépôt
  (`tools/spam_oracle/`, comme `tools/dkim_oracle/`) et par Lyxal : étiquettes comparées, écarts
  écrits.

### 11.4. Essais réels (à reporter dans `ROADMAP.md` et `docs/14-roadmap/PLAN_ESSAIS_REELS.md`)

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

À préparer dans `PLAN_ESSAIS_REELS.md` (vague 1, courrier) : **résolveur Unbound** sur le serveur
d'essai (déjà utile à DANE) ; **inscription Spamhaus DQS** (gratuite, sur décision du CTO après
lecture des conditions ; clé rangée dans le gestionnaire puis `lyxal_secrets`) ; une adresse
d'essai publiée pour attirer du spam (sans lien avec l'entreprise) ; aucune autre inscription
payante.

---

## 12. Objectifs de performance (mesurés aux sous-lots, machine des lots 9 et 10 puis machine de référence)

| Mesure | Objectif proposé |
| :--- | :--- |
| Analyse temps 1 et 3 d'un message de 10 Kio (texte et HTML, 10 liens) | p95 ≤ 5 ms ; d'un message de 1 Mio avec pièces jointes : ≤ 50 ms ; jamais au-delà de `analysis_deadline_ms` |
| Compilation du jeu de règles au démarrage | ≤ 100 ms |
| Questions DNS sans DNSBL (existence, résolveur en cache) | p95 ≤ 20 ms ; avec 4 zones DNSBL, résolveur local : p95 ≤ 150 ms ; jamais au-delà de `dns_deadline_ms` |
| `fn::mail_spam_prepare` pour 1 compte ; pour 64 comptes | p95 ≤ 5 ms ; ≤ 40 ms |
| Classifieur (jetons, hachage à clé de 5 000 jetons, prédiction) | p95 ≤ 4 ms par message et ≤ 0,5 ms par compte supplémentaire ; hachage HMAC mesuré seul (J16) |
| Surcoût total de l'anti-spam sur la remise (banc du lot 5, sans DNSBL) | ≤ 15 % de débit perdu ; latence `CRLF.CRLF` → `250` : +15 ms au p95 au plus |
| `MOVE` d'un message vers « Junk » (apprentissage compris) | écart p95 ≤ 5 ms par rapport au lot 8 ; `MOVE` de 1 000 messages : ≤ 20 % de plus |
| Entraînement en ligne d'un lot de 200 échantillons de 10 Kio | ≤ 2 s (lecture et déchiffrement compris) ; réentraînement complet de 10 000 échantillons : ≤ 60 s, hors de la boucle asynchrone |
| Mémoire : modèle 2^20 en cache ; état de l'entraîneur | 4 Mio ; mesuré (≤ 24 Mio) |

**Mesuré au 11d** (`README.md`, « classifieur et apprentissage ») : mémoire, coût par compte
supplémentaire et réentraînement complet (10,9 s) tenus. **Non tenu** : lot en ligne de 200
échantillons, environ 8 s au lieu de 2 s, dont 7 s à ouvrir les contenus un par un par
`lyxal_storage` (deux appels de fonction par fichier) ; sans effet sur la remise, le worker étant
seul à attendre (un lot plein se traite en moins que son intervalle de 60 s). Une ouverture groupée
des clés dans `lyxal_storage` le corrigerait : à décider par le CTO (J55). **Non établi** : 4 ms au
p95 pour jetons, hachage et prédiction (moyennes seulement : 2 ms pour le hachage et la
prédiction, 6 ms pour la lecture, l'analyse et les jetons réunis).

**Mesuré au 11e** (`README.md`, « réputation et listes d'expéditeurs ») : `fn::mail_spam_prepare`
avec huit fiches de réputation par compte, 5,1 ms au p95 pour un compte (objectif 5 ms, à la
limite, machine chargée). **Non tenu** : 64 comptes, 135 ms au p95 au lieu de 40 ms (60 ms sans
réputation).

**Mesuré au 11f** (`README.md`, « réputation et listes d'expéditeurs » et « Lot 11 : conformité et
mesures »). Tenus : `fn::mail_spam_prepare` pour 64 comptes sans historique (31 ms au p95), débit de
la remise (7 à 17 % de perte, 12 % en moyenne), réentraînement (14,4 s). **Non tenus** : 64 comptes
avec huit fiches de réputation (47 ms, contre 160 avant), avec deux messages cités en plus (86 ms,
contre 214) ; un compte (8,7 ms au lieu de 5) ; latence de la remise à huit clients (+ 22 à + 29 ms
au p95 au lieu de + 15) ; déplacement vers « Junk » (+ 13 à + 23 ms au p95 au lieu de 5, un tiers de
plus pour 1 000 messages au lieu de 20 %) ; lot d'apprentissage (8,1 s au lieu de 2, J55). **Non
établis** : questions DNS (aucun vrai résolveur), p95 du classifieur, surcoût avec modèle appris et
historique.

---

## 13. Possibilités SurrealDB évaluées

Checklist §13 des standards. Points à vérifier sur le binaire `surreal` 3.3.4 au début du 11b
(base en mémoire et serveur) ; les mesures de coût y sont faites.

| Fonction de SurrealDB 3.3.4 | Décision |
| :--- | :--- |
| Tables de relation (`TYPE RELATION`, `->` / `<-`) entre compte et identités de réputation, ou compte et expéditeurs | **non retenues** : lecture par identifiant composé (`⟨compte_empreinte⟩`), sans parcours ; un lien `record<…>` suffit pour les listes |
| Recherche plein texte (`FULLTEXT`, `search::score`) pour classer les messages | **non retenue** : le score BM25 n'est pas un classifieur, et les textes ne sont pas en base (contenus chiffrés) ; l'index du lot 9 est par compte et à jetons opaques |
| Index vectoriel `HNSW` (voisins proches de spams connus) | **non retenu** : demanderait des représentations du contenu (IA ou plongements) hors périmètre (P13) et un index par organisation ; le classifieur linéaire suffit |
| Poids du modèle en base (champ `bytes`) | **non retenu, à mesurer en 11b** : 4 à 20 Mio par organisation, réécrits à chaque version ; fichier chiffré de `lyxal_storage` et fiche légère en base (même partage que les contenus) |
| Requêtes en direct (`LIVE SELECT`) pour prévenir les nœuds d'une nouvelle version du modèle | **non retenues** : la version est rendue par `fn::mail_spam_prepare`, déjà appelée à chaque remise ; le cache se met à jour seul |
| (11d) Pages du réentraînement | **utilisées** : index `(tenant, label, labeled_at)`, suite par date et identifiant (ordre total), sans `START` ; traits en `bytes` dans la fiche |
| (11d) Fichier courant du modèle | **`REFERENCE` utilisé** : `lyxal_storage` refuse de le supprimer tant qu'il est courant ; les fichiers remplacés (`retired`) n'en ont pas, pour être supprimés |
| (11e) Réputation lue au verdict | **identifiants composés utilisés** : `⟨compte_empreinte⟩`, 8 lectures directes par compte dans `fn::mail_spam_prepare`, sans index ni parcours ; relation compte → identité non retenue (rien à parcourir) |
| (11e) Compteurs de réputation | **`UPSERT` atomique utilisé** (`ham += 1`) dans la transaction de l'échantillon ou de l'envoi ; vue calculée (`DEFINE TABLE … AS SELECT count() GROUP BY`) non retenue : la réputation survit aux échantillons (365 jours contre 180) et garde l'ordre des deux dernières étiquettes |
| (11e) Listes d'expéditeurs | **index unique composé utilisé** `(tenant, scope_key, value)` : trois valeurs cherchées (adresse, domaine, domaine d'organisation) ; plein texte non retenu (égalité exacte) |
| (11e) Plafond des pièges | **index composé existant utilisé** `(tenant, label, labeled_at)` : lecture bornée des dernières 24 heures ; index `COUNT` non retenu (fenêtre glissante) |
| (11e) Fichier de modèle jamais validé | **tableau d'objets imbriqués dans la fiche du modèle utilisé** (écrit et soldé avec la version, sans transaction de plus) ; `CHANGEFEED` de `storage_object` et liste du bucket non retenus (coût, et un fichier en cours d'écriture y ressemble à un orphelin) |
| (11f) Pages de la quarantaine | **plage d'identifiants ordonnés utilisée** (compte, date décroissante) : page sans tri ni index |
| (11f) Nombres de la quarantaine | **compteurs sur `mail_account` utilisés**, tenus par la garde ; index `COUNT` et vue calculée non retenus : ils demanderaient à l'administrateur un droit de lecture sur les fiches |
| (11f) Libération | **transaction et garde `DEFINE EVENT` utilisées** : inscription et fermeture de la fiche ensemble, une seule fois |
| (11f) Lectures groupées de `fn::mail_spam_prepare` | **lectures par liste d'identifiants et par égalité sur index utilisées** ; `IN` sur un champ d'un index composé non retenu : il parcourt tout le préfixe (vérifié par `EXPLAIN`) ; index sur `message_id` seul non retenu : coût à chaque écriture de message |
| (11e) Requête `LIVE` pour prévenir d'un changement de liste | **non retenue** : listes lues à chaque remise, aucun cache à rafraîchir |
| `CHANGEFEED` / `SHOW CHANGES` comme file d'apprentissage | **non retenu** : il faut un bail par échantillon, une étiquette qui change et un effacement en cascade ; table `mail_spam_sample` avec index `(state, created_at)` (forme déjà employée par l'index plein texte) |
| Séquences (`DEFINE SEQUENCE`) pour la version du modèle | **non retenues** : compteur propre à chaque organisation, incrémenté sous la garde de génération |
| Index `COUNT` pour compter les échantillons d'une organisation | **non retenu** : compteurs `ham_samples` / `spam_samples` tenus par la garde (lus à chaque remise, un index `COUNT` ne compte pas par étiquette) ; à comparer en 11b |
| Vues calculées (`DEFINE TABLE … AS SELECT`) pour le résumé de la quarantaine | **non retenues** : résumé par fonction, rare ; une vue serait recalculée à chaque remise en quarantaine |
| Champs calculés (`VALUE`) | **utilisés** : `value_key` (minuscules) des listes, `expires_at` d'après les réglages |
| Index uniques et composés | **utilisés** : `(tenant, account, value_key)` des listes ; `(account, received_at)` de la quarantaine ; `(state, created_at)`, `expires_at` des échantillons ; `mail_message (account, message_id)` existant pour les réponses |
| `REFERENCE ON DELETE CASCADE` | **utilisé** : échantillon effacé avec son contenu, tout effacé avec l'organisation (à vérifier : cascade d'un contenu supprimé par la purge vers ses échantillons) |
| Événements (`DEFINE EVENT`) | **utilisés** : gardes, publications `mail.spam.*` ; l'apprentissage est décidé **dans** les fonctions de déplacement (lisibles, bornées) et non par un événement sur `mail_message` (le dossier d'origine d'un déplacement n'est pas connu d'un événement `CREATE`) |
| Permissions par table et règle de lecture par fiche (P1) | **utilisées** : listes et quarantaine du titulaire comme `mail_message` ; modèle, échantillons, réputation fermés hors session système et compte de service |
| Transactions | **utilisées** : déplacement et échantillons dans la même transaction ; inscription et échantillon automatique ; libération de quarantaine |
| `DEFINE ACCESS` | **non retenu** : sessions existantes |
| `FLEXIBLE` | **non retenu** : réglages et résultats à forme fermée ; surcharges de scores en `object` contrôlé par `lyxal_core` (clés et valeurs) |

---

## 14. Risques, références à corriger, ce qui n'a pas pu être vérifié

### 14.1. Risques

| Risque | Effet | Parade |
| :--- | :--- | :--- |
| **Faux positifs** (courrier légitime en « Junk » ou refusé) | perte de confiance, courrier manqué | refus SMTP désactivé au départ (J5), « Junk » seulement ; listes approuvées ; réputation des correspondants ; Sieve qui l'emporte ; essais réels sur plusieurs semaines avant d'activer le refus |
| Jeu de règles écrit pour Stalwart 1.x plus récent que le commit figé | règles qui ne compilent pas ou étiquettes jamais produites | compilation de chaque règle au 11a, liste des écartées ; version v3.0.4 en repli (J2) |
| DNSBL employées hors de leurs conditions | blocage par l'opérateur, litige | désactivées par défaut, conditions dans `SOURCES.md`, refus `127.255.255.x` reconnu et signalé |
| Empoisonnement du modèle par un membre (marque tout comme sain) | spam qui passe pour l'organisation | traits du compte séparés ; remise à zéro par l'administrateur ; seuil d'activité ; mesure de l'influence d'un compte (§6) |
| Classifieur sur petites organisations (jamais 100 + 100 échantillons) | anti-spam moins bon | règles, DNSBL et réputation seules ; modèle partagé non retenu (J10), à rouvrir avec des mesures |
| Mémoire des modèles sur un nœud qui sert beaucoup d'organisations | pression mémoire | cache borné, remise sans classifieur plutôt qu'attente, `bits` réglable |
| Coût sur la remise (objectif C5 déjà non tenu) | débit | analyse hors de la boucle, une préparation par message, DNS borné, objectifs §12 |
| Portage de 15 000 lignes de Stalwart dont un moteur d'expressions | délai, bogues | sous-ensemble du moteur, corpus de 0.15.5, oracle différentiel, fuzzing |
| Spammeur qui sonde nos verdicts | contournement | pas d'étiquettes dans les en-têtes (J9), aucun texte de refus détaillé |
| Apprentissage après coup impossible pour le niveau B du chiffrement | modèle moins bon pour ces comptes | tranché au plan du 12 bis (§4.12) |

### 14.2. Références corrigées avec la validation (2026-12-21)

* Programme (`implementation_plan.md` racine) §3.1 et §5, `crates/lyxal_mail/ROADMAP.md` (ligne
  du lot 11) : « classement bayésien » remplacé par le classifieur FTRL par organisation (X1,
  J1) ; réputation d'après Mox (X2).
* `crates/lyxal_mail/README.md` (« Filtrage », « Lots du programme ») : même correction.
* `crates/lyxal_mail/SOURCES.md` §2 : `nlp` → `lyxal_mail_proto` (classifieur FTRL, jetons
  typés) ; `spam-filter` → `lyxal_mail_proto` (analyses, règles, scores), `lyxal_mail` (modèle de
  l'étape de remise et de l'entraînement).
* `docs/14-roadmap/PLAN_ESSAIS_REELS.md` : essais réels du lot 11 ajoutés (vague 1, §11.4).

### 14.3. Ce qui n'a pas pu être vérifié

* **Conditions** des DNSBL non lues (§3.4) et de la clé Spamhaus DQS ; refus des résolveurs
  publics par URIBL ; état des inscriptions à PhishTank.
* **Licences** des corpus : SpamAssassin lue au 11f (droits aux auteurs, usage d'essai local) ; TREC non
  lue ni acceptée (celles de `decancer` et `unicode-security` sont
  vérifiées au 11a).
* **Compatibilité** du jeu de règles v3.0.8 avec l'analyseur du commit `3adead9` : relevée au
  11a — toutes les règles compilent avec le sous-ensemble du moteur (J25) ; 5 écartées faute de
  liste ou de service (J28) ; `HAS_QR_CODE` et `MANY_INVISIBLE_PARTS` ne sont produites par
  aucune analyse du commit figé (`QR_CODE_SHORT_BODY` et `QR_CODE_LURE` ne se déclenchent
  jamais).
* **Corpus de 0.15.5** : écarts classés au 11a — 16 cas sur 235 (liste jetable figée plus
  récente, redirections non suivies, homographes guéris, listes d'empreintes écartées, pyzor),
  écrits un par un dans `src/spam/tests/corpus.rs`.
* **Taille réelle** de l'état FTRL et coût du hachage HMAC de 5 000 jetons : mesurés au 11d
  (16 Mio à 2^20 ; environ 2 ms avec la prédiction, HMAC à clé gardé, sans le repli de J16).
* **Thunderbird** pose-t-il `Junk` / `NonJunk` par `STORE` seulement, ou déplace-t-il aussi ;
  Outlook et Apple Mail : comportements à observer en essais réels.
* **SurrealDB** : cascade `REFERENCE ON DELETE CASCADE` déclenchée par la purge d'un contenu
  (suppression par une fonction de la session système) ; coût de 8 lectures par identifiant par
  compte dans `fn::mail_spam_prepare`.
* **Sous-lot 11c** : aucune liste DNS réelle interrogée (faux résolveur ; essais réels au lot
  22) ; conditions des listes hors catalogue toujours non lues (J38) ; forme des noms Spamhaus
  DQS (`<clé>.zen.dq.spamhaus.net`) écrite d'après la documentation connue, à confirmer avec une
  vraie clé ; l'essai « journal capturé » du §11.2 n'est pas écrit (la ligne de journal ne porte
  que l'empreinte de la remise, le score, le verdict et des noms de règles ; les mesures sont
  éprouvées) ; objectifs du §12 non mesurés à ce sous-lot (mesure de bout en bout prévue au
  11f).

---

## 15. Décisions du CTO (J1 à J81)

Toutes validées par le CTO le 2026-12-21 (délégation), selon l'option recommandée par le plan.

| # | Question (en clair) | Décision retenue |
| :-: | :--- | :--- |
| **J1** | **Quel « cerveau » pour apprendre ?** Le programme parlait d'un classement bayésien ; Stalwart 1.1.1 l'a remplacé par une régression logistique (FTRL) sur des mots hachés. (A) porter celui de Stalwart, **un modèle par organisation** qui apprend aussi les habitudes de chaque compte ; (B) le bayésien de Mox, **un modèle par compte** (simple, mais un compte apprend peu et la base grossit d'une ligne par mot et par compte) ; (C) un modèle pour toute l'installation (ce que fait Stalwart, mais les organisations s'influencent). | Validée par le CTO le 2026-12-21 (délégation) : **A**. Isolement par organisation comme partout dans Lyxal, personnalisation par compte sans stockage par compte, source du programme ; B en repli si la mesure du 11d déçoit. |
| **J2** | **Sources nouvelles à figer** : le jeu de règles de Stalwart (dépôt à part, MIT OU Apache-2.0), la liste des domaines jetables (MIT), les fichiers d'essai anti-spam publiés avec Stalwart 0.15.5 (AGPL, dans un crate AGPL). Règles **embarquées** à une version figée, jamais téléchargées au démarrage comme le fait Stalwart. | Validée par le CTO le 2026-12-21 (délégation) : **Oui**, règles v3.0.8 figées au commit `3a8ce00dcd988c281a6f4fb46204a351f5887105` (dernière, corrections comprises ; règles qui ne compilent pas avec notre version écartées et listées), v3.0.4 en repli ; mise à jour par plan (P14). |
| **J3** | **Fonctions de Stalwart qui parlent à des tiers** : Pyzor (empreinte de chaque message envoyée à un serveur public), visite des liens raccourcis, listes téléchargées (OpenPhish interdit l'usage commercial), listes d'adresses hachées (adresses des correspondants envoyées à un tiers), greylisting (retarde le courrier). | Validée par le CTO le 2026-12-21 (délégation) : **Ne pas les reprendre.** Aucune primitive cryptographique nouvelle n'est alors nécessaire. |
| **J4** | **Listes publiques (Spamhaus, SURBL, DNSWL…)** : très utiles mais gratuites seulement en usage non commercial et à faible volume, et Spamhaus refuse les résolveurs des hébergeurs. | Validée par le CTO le 2026-12-21 (délégation) : **Désactivées par défaut** ; l'exploitant active chaque liste après avoir lu ses conditions (clé Spamhaus DQS dans le coffre-fort) ; résolveur local exigé ; refus de l'opérateur détecté et signalé. |
| **J5** | **Seuils** : « Indésirables » à 5 points (Stalwart) ; refus pendant la session SMTP au-delà d'un seuil fort (par exemple 15) ? | Validée par le CTO le 2026-12-21 (délégation) : 5 pour « Junk » ; **refus SMTP désactivé au départ**, activable par organisation après les essais réels ; jamais d'abandon silencieux. |
| **J6** | **Apprentissage automatique** : apprendre « sain » d'une réponse à un message que l'utilisateur a envoyé, « indésirable » d'une adresse piège ; apprendre « indésirable » dès que deux listes publiques signalent l'expéditeur ? | Validée par le CTO le 2026-12-21 (délégation) : Réponses **oui**, pièges **oui** (créées par l'administrateur), listes **non** (le filtre se renforcerait de ses propres erreurs). |
| **J7** | **Quarantaine** : retenir les messages les plus suspects hors des boîtes, consultables et libérables par le titulaire (l'administrateur ne voit que des nombres). Sans écran avant le lot 13, et IMAP ne sait pas la montrer. | Validée par le CTO le 2026-12-21 (délégation) : **La construire (11f) mais la laisser désactivée** jusqu'aux écrans du lot 13 ; d'ici là, « Junk ». Retirable du lot si le temps manque. |
| **J8** | **Alias qui transfère vers l'extérieur** et message indésirable (point ouvert du lot 6). | Validée par le CTO le 2026-12-21 (délégation) : **Ne pas transférer** ; refus `550` si le transfert était le seul destinataire (l'expéditeur est prévenu, aucune rétrodiffusion). |
| **J9** | **En-têtes ajoutés** : `X-Spam-Status` et `X-Spam-Score` (lus par Thunderbird et les filtres) ; la liste des règles touchées ? | Validée par le CTO le 2026-12-21 (délégation) : Les deux en-têtes **oui** ; la liste des règles **non** dans le message (elle aide les spammeurs), seulement au journal. |
| **J10** | **Modèle commun à toute l'installation** pour aider les petites organisations ? | Validée par le CTO le 2026-12-21 (délégation) : **Non** dans ce lot (isolement) ; à rouvrir avec des mesures, éventuellement sur adhésion volontaire des organisations. |
| **J11** | **Analyse du courrier que nos utilisateurs envoient** (compte volé) et **rapports de plaintes** des grands fournisseurs (ARF, boucles de retour). | Validée par le CTO le 2026-12-21 (délégation) : **Reporter au lot 13** (exploitation) ; les limites d'envoi du lot 6 restent la protection. |
| **J12** | **Courrier entre deux organisations de l'installation** (route locale) : l'analyser ? | Validée par le CTO le 2026-12-21 (délégation) : **Oui**, sans les contrôles de réseau (IP, EHLO, listes) ; un compte volé d'une organisation ne doit pas inonder les autres. |
| **J13** | **Listes d'expéditeurs approuvés et bloqués** par compte (500) et par organisation (5 000) ; « approuvé » ne vaut que si l'expéditeur est authentifié. | Validée par le CTO le 2026-12-21 (délégation) : **Oui**. |
| **J14** | **Droits** : aucun droit nouveau (titulaire pour ses listes, sa quarantaine et ses retours ; `mail.domain.manage` pour l'organisation ; exploitant pour les listes publiques). | Validée par le CTO le 2026-12-21 (délégation) : **Oui**. |
| **J15** | **Conservation** : échantillons 180 jours (effacés avec le message), quarantaine 30 jours, réputation effacée après un an sans usage. | Validée par le CTO le 2026-12-21 (délégation) : **Oui**. |
| **J16** | **Hachage des mots** : par HMAC-SHA256 de `lyxal_crypto` avec une clé par organisation (aucun mot retrouvable sans la clé maîtresse ; environ 2 ms par message, à mesurer), ou par le hachage rapide non cryptographique de Stalwart (`xxh3`, sans clé : un mot se retrouve par dictionnaire dans les échantillons rangés en base). | Validée par le CTO le 2026-12-21 (délégation) : **HMAC à clé** ; repli sur un hachage rapide graine secrète seulement si la mesure du 11d dépasse l'objectif. |
| **J17** | (11b) **Quarantaine au 11b** : jusqu'où aller avant le 11f ? | Validée par le CTO le 2026-12-21 (délégation) : Table `mail_quarantine`, sa garde (création par le worker sur un contenu rangé du même compte, libération une seule fois, `MAIL_QUARANTINE_RELEASED`) et le compte des références du contenu dès le 11b ; fonctions (liste, libération, suppression, résumé), cible `quarantine` de `fn::mail_delivery_commit` (`fn::mail_quarantine_put`), purge, événement `mail.spam.quarantined` et variante Rust `DeliveryTarget::Quarantine` reportés au 11f. |
| **J18** | (11b) **Adresses pièges** | Validée par le CTO le 2026-12-21 (délégation) : Sorte d'adresse `trap`, apprentissage « indésirable » d'un piège et réglage `spam_traps` reportés au 11e (avec la réputation et les listes). |
| **J19** | (11b) **Droits sur les échantillons** (M11) | Validée par le CTO le 2026-12-21 (délégation) : Le titulaire lit, crée et réétiquette ses échantillons, sous la garde : état `pending`, sans bail, traits, identités et compte appliqué inchangés ; seul le worker les apprend. `mail.domain.manage` efface échantillons et réputation (remise à zéro) sans pouvoir lire les échantillons, la quarantaine ni les listes des comptes ; le nombre d'échantillons effacés est celui des compteurs du modèle. |
| **J20** | (11b) **Baux et versions du modèle** | Validée par le CTO le 2026-12-21 (délégation) : Bail d'un échantillon `{ node, generation, until }` à jeton choisi par le nœud, `fn::mail_spam_sample_record` rend un résultat partiel `{ recorded, lost, missing }` ; bail du modèle à génération incrémentée par la base, renouvelé sous la même génération par le même nœud, `{ acquired: false }` quand un autre nœud le tient ; `fn::mail_spam_model_commit` n'écrit aucun compteur (tenus par la garde), garde la version sans fichier (`cleared`, `release`) et range l'ancien fichier dans `retired` (64 au plus) ; la remise à zéro garde la version, retire clé, fichier et bail, reprend `bits` de l'installation, pose `reset_at` et efface échantillons et réputation de l'organisation ; `fn::mail_spam_key_set` rend `{ sealed, key_id, created_at, created }` comme `fn::mail_search_key_set`. Enveloppe scellée jamais dans un modèle public (§12.3 des règles) : `SpamModelKey` et le champ `key` de `SpamModelLease` sont `pub(crate)` ; l'enveloppe `fn::mail_spam_key_set` et `SpamKeySetParams` sont écrites au 11d, avec l'entraîneur qui les appelle. |
| **J21** | (11b) **Réputation** | Validée par le CTO le 2026-12-21 (délégation) : Empreintes d'identité de 32 chiffres hexadécimaux en minuscules ; réputation comptée une fois par étiquette d'échantillon (`applied`) : un réétiquetage ou des identités changées déplacent le compte ; `sent_to` compté sain et inscrit dans `last` ; réputation purgée après 365 jours sans écriture. |
| **J22** | (11b) **`reception.spam` et remise** | Validée par le CTO le 2026-12-21 (délégation) : `reception.spam` devient `{ verdict, score?, percent? }`, `not_scanned` si et seulement si sans score ; la remise accepte `ham`, `junk` et `not_scanned` (`quarantine` réservé au message libéré, 11f) ; mot-clé `$junk` posé dans le dossier de rôle `junk` pour un verdict `junk` ; `learn { label, source: "reply" }` sans traits (lus par le worker au 11d), appliqué seulement si `spam_learning` et `spam_learn_replies` ; la charge de `mail.message.received` gagne `spam` (verdict seul). |
| **J23** | (11b) **Réponse reconnue** | Validée par le CTO le 2026-12-21 (délégation) : `replied` est vrai quand un Message-ID cité par In-Reply-To ou References est celui d'un message du dossier de rôle `sent` du compte. |
| **J24** | (11b) **Détails d'exécution** | Validée par le CTO le 2026-12-21 (délégation) : Unicité des listes d'expéditeurs par un champ calculé `scope_key` (organisation ou compte) ; identifiants `s<uuid v7 sans tirets>` ; seuils d'une organisation non plafonnés par l'installation ; modèle actif quand version > 0 et au moins `spam_min_samples` échantillons de chaque étiquette ; `MAIL_MESSAGE_SPAM` en HTTP 422 ; gestes du titulaire par lots de 500 messages (limite existante de `fn::mail_message_move`, `_copy`, `_flags_set`) au lieu de 1 024 ; fonctions en deux fichiers (`mail_spam.surql` titulaire et administrateur, `mail_spam_worker.surql` worker) ; surcharges `spam_scores` rangées en nombres décimaux. |
| **J25** | (11a) **Moteur d'expressions** : porter tout `common/src/expr` de Stalwart (variables du serveur, constantes nommées, fonctions asynchrones, `hash`) ou le seul sous-ensemble des règles ? | Validée par le CTO le 2026-12-21 (délégation) : **sous-ensemble fermé** — variables du filtre seulement, fonctions synchrones d'une liste fermée, `key_exists` lu dans les listes embarquées ; `hash`, `matches`, captures, constantes nommées, variables système et fonctions asynchrones refusées à la compilation ; profondeur et longueur bornées ; évaluation directe sans programme compilé ni optimiseur (`guard.rs`). |
| **J26** | (11a) **Domaines de confiance** : Stalwart lit les domaines locaux dans son annuaire. | Validée par le CTO le 2026-12-21 (délégation) : les **domaines locaux remis par l'appelant** (`SpamInput`) s'ajoutent à `trusted_domains.txt`. |
| **J27** | (11a) **Requêtes DNS** (existence d'un domaine, MX, nom guéri d'un homographe, listes DNSBL) : le crate ne fait aucun réseau. | Validée par le CTO le 2026-12-21 (délégation) : **questions bornées** remises à l'appelant (`Analysis::questions`, 512 au plus, 50 par sorte de liste comme Stalwart), réponses rendues à `finish` ; réponse d'une liste hors de `127.0.0.0/8` refusée sans étiquette et notée (`Tags::refused_dnsbl`) ; route locale : aucune question de réseau (J12). |
| **J28** | (11a) **Règles et listes sans source utilisable** : `STWT_BLOCKED_DOMAIN`, `STWT_PHISHED_OPEN`, `STWT_PHISHED_TANK` (listes en ligne, J3), `STWT_MSBL_EBL_EMAIL` et `STWT_SURBL_HASHBL_DOMAIN` (empreintes SHA-1 et MD5, J3) ; liste des messageries gratuites (extrait sans licence). | Validée par le CTO le 2026-12-21 (délégation) : les 5 règles **écartées à la lecture et listées** (essai qui le vérifie) ; liste absente lue comme vide ; messageries gratuites **vides par défaut, remplaçables** par l'appelant (`replace_list`) ; liste jetable figée (`gh-pages` `2a4b519`, `domains_mx.txt`). |
| **J29** | (11a) **Coûts sur un message hostile** : comparaison des destinataires deux à deux (quadratique : 26,7 s pour 20 000 destinataires) ; durée d'une analyse. | Validée par le CTO le 2026-12-21 (délégation) : comparaison **bornée aux 100 premiers destinataires** (64 ms pour 20 000) ; **échéance** remise par l'appelant (`SpamInput::deadline`), vérifiée entre deux étapes et avant chaque règle, analyse arrêtée et notée (`Tags::timed_out`) ; date de réception remise par l'appelant (aucune horloge cachée) ; adresse piège remise en indicateur ; une seule passe des règles (pas d'IA). |
| **J30** | (11a) **Constructeur de jetons du classifieur**, prévu au 11a (§10) : sans classifieur ni essais `classifier*`, il ne serait ni employé ni éprouvé. | Validée par le CTO le 2026-12-21 (délégation) : **reporté au 11d** avec le classifieur, ses essais du corpus et la réévaluation par compte des règles composées qui lisent ses étiquettes ; les jetons typés des textes (`nlp/src/tokenizers/types.rs`) sont portés au 11a, employés par les analyses. |
| **J31** | (11c) **Forme de l'analyse hors de la boucle asynchrone** : les trois temps du moteur empruntent le message, les questions DNS se posent entre le temps 1 et le temps 3. | Validée par le CTO le 2026-12-22 (délégation) : **une seule tâche bloquante** par message (`spawn_blocking`) qui lit le message, pose ses questions par un canal à usage unique, attend les réponses (`blocking_recv`) et rend les étiquettes ; la mémoire (octets reçus et textes lus, bornés par `[spam]`) est réservée sur le budget du nœud, classe « réception SMTP » ; les questions sont résolues par la boucle asynchrone, `dns_in_flight` à la fois, sous `dns_deadline_ms`. |
| **J32** | (11c) **Verdict par compte** (§4.3) : au 11c rien ne distingue deux comptes d'une organisation (classifieur au 11d, réputation, listes et réponse à un message envoyé au 11e). | Validée par le CTO le 2026-12-22 (délégation) : **un verdict par organisation** au 11c, calculé une fois et appliqué à chacun de ses comptes ; `fn::mail_spam_prepare` est appelée (comptes du message, 64 au plus par appel, sans expéditeur) pour ses seuils et surcharges, ses autres rendus sont lus aux 11d et 11e, où le verdict devient propre au compte sans changer la chaîne ; une organisation touchée par un alias sans compte servi est jugée par ses réglages effectifs (`fn::mail_settings_get`, gardés 60 s par nœud). |
| **J33** | (11c) **Verdicts `Quarantine` et `Reject` avant le 11f** : la quarantaine hors des boîtes (dépôt, libération, purge) est du 11f ; un `Reject` qui n'arrête pas la transaction doit quand même être remis (§4.3). | Validée par le CTO le 2026-12-22 (délégation) : jusqu'au 11f, un score au-delà de `spam_quarantine_score` range le message en « Junk » (verdict rangé `junk`, compté `verdict.quarantine`) ; un `Reject` sans refus de la transaction est rangé en « Junk » (compté `reject_downgraded`). |
| **J34** | (11c) **Règle exacte du refus SMTP** (§4.3, §4.9) et route locale. | Validée par le CTO le 2026-12-22 (délégation) : refus `550 5.7.1 Message refused` au **port 25 seulement**, sans adresse de retour ni adresse de rapport dans la transaction, quand (a) tous les destinataires à compte sont d'organisations qui refusent et qu'aucun alias ne transfère, ou (b) aucun compte n'est servi et tous les alias qui transfèrent jugent le message indésirable ; motif `spam` des refus de la réception ; la **route locale ne refuse jamais** pour ce motif (l'expéditeur est un titulaire, un avis serait une rétrodiffusion : au pire « Junk »), et n'interroge aucune liste DNS (J12). |
| **J35** | (11c) **Analyse impossible** (§4.3) : cas à couvrir. | Validée par le CTO le 2026-12-22 (délégation) : `not_scanned`, remise normale, compté par motif : `memory` (budget du nœud épuisé), `unreadable` (message illisible), `failed` (tâche d'analyse arrêtée), `prepare` (réglages illisibles en base), `disabled` (organisation qui a coupé l'anti-spam) ; une échéance dépassée garde les étiquettes déjà posées (`analysis_timed_out`) ; aucun de ces cas ne refuse ni ne retarde un message. |
| **J36** | (11c) **En-têtes** (§4.11) et **`spamtest`** (RFC 5235) : place des en-têtes, copie vue par Sieve, échelle. | Validée par le CTO le 2026-12-22 (délégation) : `X-Spam-Status` et `X-Spam-Score` posés après notre `Return-Path` de tête, un contenu par organisation ; tout `X-Spam-*` reçu est retiré dès que le message est dans le champ de l'analyse, même sans verdict ; le script Sieve lit la copie ainsi marquée ; `spamtest` lit le pourcentage du moteur (`Score::percent`, formule de Stalwart : 50 au seuil « indésirable ») : sans verdict « non analysé » (0), pourcentage 0 « sain », 100 « indésirable certain », entre les deux une probabilité (`spamtestplus` : le pourcentage). |
| **J37** | (11c) **`keep` explicite** (§4.3) : l'interprète ne distinguait pas la garde implicite du `keep` écrit par le script. | Validée par le CTO le 2026-12-22 (délégation) : `Action::Keep` de `lyxal_mail_proto::sieve` porte `explicit` (vrai pour le seul `keep` du script) ; un `keep` explicite ou un `fileinto "INBOX"` l'emporte sur le verdict « indésirable » de l'anti-spam, **jamais** sur la quarantaine DMARC (règle du lot 5 inchangée) ; contrat changé dans le même changement pour tous les appelants (§0.3). |
| **J38** | (11c) **Catalogue des listes DNS** (§3.4, §4.10) : les conditions de SpamCop, Mailspike, SenderScore, Barracuda, SpamEatingMonkey, `virusfree.cz` et `blocklist.de` restent non lues (aucun accès réseau à leurs pages pendant le sous-lot). | Validée par le CTO le 2026-12-22 (délégation) : catalogue du 11c **limité aux six zones aux conditions lues** : `zen.spamhaus.org`, `dbl.spamhaus.org`, `multi.surbl.org`, `multi.uribl.com`, `list.dnswl.org`, `dwl.dnswl.org` ; une zone de `spam_dnsbl` hors catalogue est ignorée, comptée (`dnsbl_zones_ignored`) et signalée au journal de l'exploitant ; les autres entrées de `rules/dnsbl.toml` restent désactivées jusqu'à lecture notée dans `SOURCES.md`. |
| **J39** | (11c) **Bornes des questions aux listes** (§4.10) : le moteur pose aussi des questions pour les adresses IP citées dans les liens et pour les adresses de courrier. | Validée par le CTO le 2026-12-22 (délégation) : questions de portée « adresse IP » bornées au nombre de listes d'adresses IP activées (l'adresse du client, posée la première) ; portées « domaine » et « adresse » ensemble bornées par `dnsbl_domains`, portée « lien » par `dnsbl_urls` ; une question au-delà reçoit « inconnu » et est comptée `skipped` ; `RuleSet::dnsbl_scope` (lecture seule) ajouté à `lyxal_mail_proto::spam` pour ce classement. |
| **J40** | (11c) **Clé Spamhaus DQS** (§4.10) : forme et panne. | Validée par le CTO le 2026-12-22 (délégation) : clé lue dans `lyxal_secrets` par le chemin `spam_dnsbl_key`, gardée 5 minutes avec les réglages de l'installation, acceptée si elle est faite de 1 à 64 lettres et chiffres ASCII ; avec une clé, les zones Spamhaus sont interrogées sous `<clé>.zen.dq.spamhaus.net` et `<clé>.dbl.dq.spamhaus.net` ; clé déclarée mais illisible ou mal formée : zones Spamhaus **non interrogées** (comptées `error`, sonde « dégradé »), jamais de repli sur les miroirs publics. |
| **J41** | (11c) **Champ de l'analyse** : domaines locaux remis au moteur, messages non analysés. | Validée par le CTO le 2026-12-22 (délégation) : domaines locaux de l'analyse = domaines des destinataires acceptés de la transaction ; une transaction qui ne vise que des adresses de rapport et un avis composé par le serveur ne sont pas analysés (`ReceivedMessage::analysis` absent : copie inchangée, aucun verdict). |
| **J42** | (11c) **Détails muets** : section `[spam]`, sonde, compteurs d'étiquettes. | Validée par le CTO le 2026-12-22 (délégation) : `[spam]` de l'hôte ne porte au 11c que les réglages lus par le 11c (`model_cache_bytes`, `train_batch` et `train_interval_seconds` arrivent avec le 11d : pas de réglage sans effet) ; anti-spam inactif sur un nœud sans résolveur DNS ; la sonde ne juge le taux d'échec des listes DNS qu'à partir de 10 questions sur 5 minutes ; compteur d'étiquette seulement pour un nom présent dans la table des scores embarquée (liste fermée). |
| **J43** | (11c) **Avis reçus sur une adresse de retour** (§4.9 : « au pire Junk ») : le message reçu n'est déposé dans aucune boîte, c'est l'avis **composé par le serveur** qui est remis à l'expéditeur d'origine ; l'adresse porte un jeton vérifié (jeton inconnu : `550 5.1.1`). | Validée par le CTO le 2026-12-22 (délégation) : au 11c l'avis reçu est analysé et compté, la transaction n'est **jamais refusée** pour ce motif, et l'avis composé par le serveur est remis sans verdict (non analysé, J41) ; le rangement en « Junk » de l'avis d'après le verdict du message reçu est **reporté au 11e** (réputation et réponse à un message envoyé, qui donnent le signal propre à ce cas), signalé au CTO. |
| **J44** | (11d) **Jetons du classifieur : écarts à Stalwart.** | Validée par le CTO le 2026-12-25 (délégation) : 10 000 jetons au plus par message ; bigrammes à la place des dictionnaires chinois et japonais ; racines sans accents de l'index du lot 9 ; étiquettes d'analyse et numéro d'AS non repris ; analyse arrêtée à son échéance : pas de classifieur pour ce message. |
| **J45** | (11d) **Ce que garde un échantillon.** | Validée par le CTO le 2026-12-25 (délégation) : Empreintes à clé de 64 bits et poids (12 octets par jeton), indépendants de la taille du modèle et du compte ; jamais les jetons. |
| **J46** | (11d) **Équilibre des classes et passes.** | Validée par le CTO le 2026-12-25 (délégation) : Lot en ligne complété par 1 024 échantillons récents au plus de l'étiquette qui manque ; trois passes jusqu'à 50 échantillons de l'étiquette la moins vue, deux jusqu'à 200, une ensuite. Réentraînement complet : l'étiquette la moins fournie complétée à chaque lot par ses 1 024 derniers échantillons lus au plus, repris à tour de rôle. |
| **J47** | (11d) **Relecture d'un message rangé.** | Validée par le CTO le 2026-12-25 (délégation) : Nos en-têtes de tête (`Return-Path`, `X-Spam-*`, un `Received`, un `Authentication-Results`) retirés et relus pour l'enveloppe, `EHLO`, le nom inverse et DMARC : le message appris est celui qui a été jugé. |
| **J48** | (11d) **Ordre des écritures et contenus illisibles.** | Validée par le CTO le 2026-12-25 (délégation) : Fichier, version, puis échantillons marqués : un arrêt fait réapprendre le lot, il ne perd aucun geste. Contenu effacé, altéré ou de plus de 64 Mio : marqué appris sans traits ; panne du support : repris plus tard. |
| **J49** | (11d) **Réentraînement complet.** | Validée par le CTO le 2026-12-25 (délégation) : Dû quand une étiquette a changé (`relabeled_at`), pas à l'effacement d'un message (oublié au réentraînement suivant) ; 50 000 échantillons par étiquette au plus, les plus récents ; reconstruction du même genre quand le fichier du modèle est perdu ou altéré. |
| **J50** | (11d) **Fichiers des versions remplacées.** | Validée par le CTO le 2026-12-25 (délégation) : Supprimés au bail suivant (un nœud peut encore les lire) ; le fichier courant ne peut pas être supprimé par `lyxal_storage` (`REFERENCE`). Reste au 11e : fichier écrit mais jamais validé (arrêt brutal entre les deux), à supprimer par la maintenance. |
| **J51** | (11d) **Cache et chargement.** | Validée par le CTO le 2026-12-25 (délégation) : Modèles comptés sous `model_cache_bytes`, hors du budget mémoire des messages ; version précédente servie pendant le chargement, jamais après une remise à zéro (`reset_at` rendu par `fn::mail_spam_prepare`) ; chargement en échec retenté après 60 s ; modèle plus grand que le cache jamais chargé. |
| **J52** | (11d) **Verdict par compte et verdict de l'organisation (suite de J32).** | Validée par le CTO le 2026-12-25 (délégation) : Le classifieur est consulté pour chaque compte servi ; les transferts d'un alias suivent un verdict de l'organisation sans compte ; alias sans compte servi : règles seules. Une copie du message par résultat distinct. Mesure `verdict.*` par compte. |
| **J53** | (11d) **Étiquettes `PROB_*` après les règles (J30).** | Validée par le CTO le 2026-12-25 (délégation) : Ajoutées après les règles composées : aucune du jeu embarqué ne les lit (vérifié par un essai). |
| **J54** | (11d) **Fonctions SurrealQL ajoutées et clé maîtresse.** | Validée par le CTO le 2026-12-25 (délégation) : `fn::mail_spam_model_open`, `_sample_page`, `_retrain_due`, `_training_backlog`, réservées au compte de service ; champ `relabeled_at` et index `(tenant, label, labeled_at)`. Sans clé maîtresse du coffre-fort : règles seules, aucun apprentissage. Octets d'un contenu absents du support : vus comme une panne (échantillon repris, sonde « dégradé » après une heure). |
| **J55** | (11d) **Objectif du lot en ligne non tenu** (8 s au lieu de 2 s pour 200 messages de 10 Kio). | Validée par le CTO le 2026-12-25 (délégation) : Accepter au 11d (travail de fond, moins que l'intervalle de 60 s) ; ouverture groupée des clés de fichiers à ajouter à `lyxal_storage` si les essais réels le demandent. |
| **J56** | (11e) **Réputation : écarts à Mox.** | Validée par le CTO le 2026-12-25 (délégation) : compteurs sains et indésirables et deux dernières étiquettes par identité, au lieu d'une relecture des messages : pas de fenêtre de temps (fiches retirées après 365 jours sans écriture) ; un domaine n'est condamné qu'à partir de 5 messages indésirables et aucun sain, faute de compter ses auteurs distincts ; un seul réseau par client (`/24`, `/48`), concluant à partir de 5 messages ; « a écrit à » par adresse seulement, pas par domaine ; aucune réputation de domaine ni de signature pour une messagerie grand public. |
| **J57** | (11e) **« Expéditeur authentifié ».** | Validée par le CTO le 2026-12-25 (délégation) : domaine de `From` en `dmarc=pass`, ou signature DKIM réussie de même domaine d'organisation ; plusieurs auteurs : jamais authentifié, aucune réputation d'auteur. Un signal sain tiré d'un auteur non authentifié ne vaut que -1 point. |
| **J58** | (11e) **Points des étiquettes `REP_*`, `USER_ALLOW` et `USER_BLOCK`.** | Validée par le CTO le 2026-12-25 (délégation) : de -5 à +6 pour la réputation (seuil « Junk » : 5), -20 et +10 pour les listes ; fichier `lyxal_scores.txt` de `lyxal_mail_proto`, surchargeables par `spam_scores` ; à revoir avec le corpus du 11f. |
| **J59** | (11e) **Portée des listes.** | Validée par le CTO le 2026-12-25 (délégation) : bloqué l'emporte sur approuvé, à tout niveau ; bloqué : « Junk » au moins, jamais un refus ni une quarantaine de ce seul fait (les autres étiquettes peuvent toujours y mener) ; la liste de l'organisation vaut aussi pour les transferts de ses alias ; un domaine couvre ses sous-domaines par le domaine d'organisation ; domaine accentué refusé à la saisie (forme `xn--…` demandée), la base n'ayant pas de conversion IDN. |
| **J60** | (11e) **Réponse à un message envoyé.** | Validée par le CTO le 2026-12-25 (délégation) : `TRUSTED_REPLY` d'un expéditeur authentifié seulement (un `Message-ID` cité se copie) ; apprise saine seulement si le message est sain sans ce signal ni la liste des bloqués : le filtre ne s'apprend pas lui-même. |
| **J61** | (11e) **Quand compter « a écrit à ».** | Validée par le CTO le 2026-12-25 (délégation) : après la remise au serveur du destinataire (pas au dépôt), pour les seuls dépôts authentifiés ; panne comptée, jamais rejouée ; compte rendu par `fn::mail_queue_claim`. |
| **J62** | (11e) **Clé de hachage.** | Validée par le CTO le 2026-12-25 (délégation) : jamais créée au verdict (rien à lire) ; créée par le premier envoi, le premier piège ou le premier apprentissage, si l'organisation apprend. |
| **J63** | (11e) **Échantillon d'une adresse piège.** | Validée par le CTO le 2026-12-25 (délégation) : appris pour l'organisation entière, sans compte, contenu ni identité de réputation (l'expéditeur d'un piège est souvent usurpé) ; une fois par message (empreinte BLAKE3), 200 au plus par organisation et par 24 heures, pour qu'un tiers qui connaît le piège ne remplisse pas le modèle. |
| **J64** | (11e) **Place d'une adresse piège.** | Validée par le CTO le 2026-12-25 (délégation) : réponse `250` puis message écarté ; `SPAM_TRAP` pour les seuls comptes de la même organisation ; jamais `postmaster` ni `abuse` (RFC 2142) ; route locale : acceptée, rien d'appris (un membre ne doit pas empoisonner le modèle) ; `spam_traps` faux : ni appris, ni pesé. |
| **J65** | (11e) **Suite de J43 : constat corrigé.** | Validée par le CTO le 2026-12-25 (délégation) : le message reçu sur une adresse de retour **est** déposé dans la boîte du compte qui avait écrit (`BounceProcessor`, lot 6), contrairement à ce que dit J43 ; l'étape du 11c le range déjà en « Junk » d'après le verdict de ce compte, sans jamais le refuser. Le 11e n'ajoute donc que l'essai qui le prouve. L'avis composé par le serveur reste non analysé (J41). |
| **J66** | (11e) **Suite de J50 : fichier de modèle jamais validé.** | Validée par le CTO le 2026-12-25 (délégation) : journal d'intention dans la fiche du modèle (`writing`, 64 clés au plus), écrit sous le bail avant le fichier et soldé par la validation ; le bail suivant (apprentissage ou `mail.spam_retrain`) supprime le fichier ; une clé restée sans fichier est oubliée après deux baux (30 minutes), pour qu'une panne du stockage ne remplisse pas le journal. Lister le bucket a été écarté : `fn::storage_object_list` lit tous les fichiers du courrier de l'organisation, et une liste ne distingue pas un fichier en cours d'écriture d'un orphelin. Un arrêt survenu avant cette version ne laisse rien à reprendre (aucune installation, §0). |
| **J67** | (11e) **Fonctions SurrealQL ajoutées.** | Validée par le CTO le 2026-12-25 (délégation) : `fn::mail_spam_key_open` et `fn::mail_spam_trap_record`, réservées au compte de service ; `fn::mail_spam_prepare` accepte 0 compte et rend la liste de l'organisation ; `fn::mail_spam_model_claim` (`writing`) et `_commit` (`abandoned`) étendues. |
| **J68** | (11e) **Panne de la réputation ou des listes.** | Validée par le CTO le 2026-12-25 (délégation) : clé illisible : jugé sans réputation, compté ; `fn::mail_spam_prepare` en échec : `not_scanned`, remise normale (inchangé). Jamais de message perdu ni refusé. |
| **J69** | (11f) **Place d'un message retenu.** | Validée par le CTO le 2026-12-25 (délégation) : comptée dans le volume et le quota du compte dès la remise, comme un message ; la libération ne recontrôle donc pas le quota et ne peut pas échouer pour ce motif. Sans cela, un compte plein ne pourrait plus libérer un message pourtant accepté. |
| **J70** | (11f) **Nombres vus par l'administrateur.** | Validée par le CTO le 2026-12-25 (délégation) : `quarantine_count` et `quarantine_oldest` tenus sur `mail_account` par la garde : l'administrateur n'a aucun droit de lecture sur `mail_quarantine`, même filtré. Fiches échues comptées jusqu'à leur purge. |
| **J71** | (11f) **Libération sans relire le contenu.** | Validée par le CTO le 2026-12-25 (délégation) : la fiche garde (`entry`) ce que l'inscription d'une remise écrit, retiré à la libération. La garde de `mail_message` permet au titulaire **une seule** écriture d'origine `delivery` : celle du message que retient sa fiche, à l'identique. La fiche libérée reste jusqu'à son échéance (seconde libération : `MAIL_QUARANTINE_RELEASED`). |
| **J72** | (11f) **Identifiant et pages.** | Validée par le CTO le 2026-12-25 (délégation) : identifiant ordonné par compte et date décroissante : une page est une plage d'identifiants, sans tri. UUID écrit sans tirets, car `fn::validation_record` de `lyxal_core` refuse un identifiant qui demande des accents graves : **limite du Core signalée**, non contournée ailleurs. |
| **J73** | (11f) **Échéance.** | Validée par le CTO le 2026-12-25 (délégation) : comptée depuis la mise en quarantaine, pas depuis la date de réception : un message retardé garde ses 30 jours. |
| **J74** | (11f) **Cible exclusive ; adresse de retour.** | Validée par le CTO le 2026-12-25 (délégation) : un message retenu n'est rangé nulle part ailleurs et aucun script Sieve n'est exécuté. Un avis reçu sur une adresse de retour n'est jamais retenu : « Junk » au pire, car son titulaire attend la réponse à un envoi. |
| **J75** | (11f) **Raison et quarantaine DMARC.** | Validée par le CTO le 2026-12-25 (délégation) : ordre `dmarc`, `attachment`, `score` ; seul un score au-delà du seuil retient. `p=quarantine` sous ce seuil reste « Junk », comme sans quarantaine (décision S8 inchangée). |
| **J76** | (11f) **Pièce jointe dangereuse.** | Validée par le CTO le 2026-12-25 (délégation) : étiquettes `MIME_BAD_EXTENSION`, `MIME_DOUBLE_BAD_EXTENSION`, `MIME_BAD_EXT_WITH_BAD_UNICODE`, `MIME_BAD_UNICODE`. `MIME_BAD_ATTACHMENT` écartée : simple écart entre type et extension, fréquent. Ne change que la raison affichée, jamais le verdict. |
| **J77** | (11f) **`fn::mail_spam_prepare` regroupée.** | Validée par le CTO le 2026-12-25 (délégation) : contrat changé : réponses citées communes au message, réputations en une seule liste où chaque fiche porte son compte. Entrées toujours contrôlées par `lyxal_core`, empreintes de tout le lot en une expression. Défaut corrigé au passage : `message_id IN` relisait tous les messages du compte, et `value IN` toutes les listes de l'organisation ; lectures par égalité désormais. |
| **J78** | (11f) **Maintenance.** | Validée par le CTO le 2026-12-25 (délégation) : le bilan rend aussi les échantillons, la réputation et la quarantaine retirés, et la purge recommence tant qu'une des cinq sortes remplit un lot : sans cela, plus de 1 000 messages retenus échus par passage s'accumulaient. |
| **J79** | (11f) **Score au-delà du refus, non refusé.** | Validée par le CTO le 2026-12-25 (délégation) : retenu aussi quand l'organisation a un seuil de quarantaine atteint (il serait sinon plus visible qu'un message moins grave) ; « Junk » sans ce seuil et pour une adresse de retour. Le §4.3 est corrigé en ce sens. |
| **J80** | (11f) **Points J58 après le corpus.** | Validée par le CTO le 2026-12-25 (délégation) : inchangés. Le corpus n'éprouve ni la réputation ni les listes (aucun historique de compte) ; il n'apporte donc rien sur ces points. L'objectif de 0,1 % de faux positifs n'est pas tenu (0,48 à 0,87 % avec le classifieur) et vient des règles de Stalwart ; aucun point n'est retouché sur un corpus de 2002 à 2005, pour ne pas régler le filtre sur ses défauts. À reprendre sur du courrier réel. |
| **J81** | (11f) **Conformité réduite.** | Validée par le CTO le 2026-12-25 (délégation) : TREC 2007 non récupéré (accord à accepter par une personne) ; listes DNS simulées non faites (circulaire) ; oracle `tools/spam_oracle/` non construit (`spam-filter` tire presque tout le serveur Stalwart, non tenté sur la machine partagée). Notés dans `ROADMAP.md`. |

Les décisions prises en cours d'exécution s'ajoutent à la suite (J31 et suivantes), avec leur
date.

---

## 16. Checklist (§13 des standards)

* [x] Responsabilité dans le module courrier ; Core vérifié (validation, sanitize, security,
  utils) ; aucun besoin nouveau ; entrées par le moteur du Core (§9.1).
* [x] Dépendances : aucune circulaire ; aucun paquet permissif vers un paquet AGPL ; données
  MIT / Apache recopiées avec leurs licences dans un crate AGPL.
* [x] SurrealQL : `$params: object`, `fn::result_ok` / `fn::error_result`, `COMMENT`, 300
  lignes au plus, écriture principale vérifiée (`MAIL_WRITE_FORBIDDEN`), banc prévu (§11.1).
* [x] Possibilités SurrealDB évaluées (§13).
* [x] Rust : `XxxParams` / `XxxResult` (§9.3), `store.call_fn`, aucun `panic!`, aucun `unsafe`,
  aucun `raw_query()` métier, calcul hors de la boucle asynchrone, aucun secret exposé (clé
  DQS en `SecretString`).
* [x] HTTP sortant : **aucun** (X4).
* [x] Erreurs : dix codes `MAIL_*` nouveaux (thème `antispam`), aucune erreur silencieuse
  (question DNS, modèle absent, analyse impossible : comptés et journalisés ; jamais de perte
  de courrier).
* [x] Événements : `mail.spam.quarantined`, `.model_trained`, `.model_reset`, champ `spam` de
  `mail.message.received` ; producteur sans consommateur connu ; aucune donnée personnelle.
* [x] Cryptographie : tout par `lyxal_crypto` (HMAC-SHA256, `OsRng`, clés scellées par
  `lyxal_secrets`) ; aucune extension demandée ; SHA-1 et MD5 de la source non repris.
* [x] Confidentialité : modèle par organisation justifié (§6), jetons et identités hachés à clé,
  échantillons effacés avec le message, ni adresse ni contenu dans les événements, le journal
  et les mesures.
* [x] Zéro dette : fonctions réécrites en place avec leurs appelants (§8.4), `SpamStage` vide et
  `reception.spam = "none"` retirés, parties non retenues non portées ; ce plan supprimé après
  le lot ; `ROADMAP.md` tenues (§14.2).
* [x] Provenance : portages inscrits dans `SOURCES.md` (`spam-filter`, `nlp`, `common/expr` ;
  modèles de Mox), aucune partie `LicenseRef-SEL` (`analysis/ai`, extraits de `mod.rs`,
  `score.rs`, `data.rs` non repris).
* [x] **Validation explicite du CTO** : plan entier, J1 à J16, le 2026-12-21 (délégation) ; décisions d'exécution J17 à J24 du sous-lot 11b et J25 à J30 du sous-lot 11a, même date ; J31 à J43 du sous-lot 11c le 2026-12-22 (délégation).
* [x] Validation des décisions d'exécution J44 à J55 du sous-lot 11d le 2026-12-25 (délégation).
* [x] Validation des décisions d'exécution J56 à J68 du sous-lot 11e le 2026-12-25 (délégation).
* [ ] Validation des décisions d'exécution J69 à J81 du sous-lot 11f.
