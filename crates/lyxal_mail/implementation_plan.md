# Plan d'implémentation — lot 7 du programme courrier : transport sûr et rapports

**État : validé par le CTO le 2026-12-05, avec ses 12 recommandations** (`.agents/AGENTS.md` §3). Aucune ligne de code n'est écrite
avant sa validation. Ce plan sera supprimé après l'exécution du lot (§0.3, point 4) ; son texte
restera dans l'historique Git.

Crates touchés : `lyxal_mail_proto` et `lyxal_mail` (`AGPL-3.0-only`), l'hôte
`apps/lyxal-groupware` (AGPL) ; `lyxal_crypto` (permissif) pour la seule extension DANE (P6 f,
question Q3) et des vecteurs d'essai ARC (P6 e, question Q4), **écrits pour Lyxal depuis les RFC
et Mox (MIT), sans aucun code AGPL** ; `lyxal_mail` prend `lyxal_outbound` (permissif) comme
dépendance nouvelle (sens AGPL → permissif, permis). Aucun paquet permissif ne dépend d'un paquet
AGPL (`scripts/ci/check_agpl_isolation.py`). `lyxal-server`, `lyxal_connect`, `lyxal_booking` et `lyxal_infra`
ne sont pas touchés (TLSA dans `lyxal_infra` : question Q14).

Références : programme courrier (`implementation_plan.md` à la racine, ligne « 7. Transport sûr
et rapports » du §5, décisions F1 à F5, P1 à P15, en particulier P6 e et f, P7, P11, P12) ;
feuilles de route de [`lyxal_mail`](ROADMAP.md), de
[`lyxal_mail_proto`](../lyxal_mail_proto/ROADMAP.md) et de
[`lyxal_crypto`](../lyxal_crypto/ROADMAP.md) ; état des lots 5 (réception, SPF, DKIM, DMARC,
`Authentication-Results`, résolveur), 6 (file, worker d'envoi, STARTTLS opportuniste, relais,
`tls_peer_info`, DKIM, contrat public de dépôt, transferts, adresses de retour) et 10 (`redirect`
Sieve) dans le [`README.md`](README.md) ; publication DNS par `lyxal_infra` (README, « État
actuel : publication DNS ») ; contrat de [`lyxal_crypto`](../lyxal_crypto/API_CONTRACT.md) (DKIM,
TLS client) ; [`lyxal_outbound`](../lyxal_outbound/README.md) (régimes de destination) ; Stalwart
1.1.1 au commit figé `3adead91f3c87e7415b58c9ed8e6ec05a5dda521` (copie triée par
`scripts/sources/strip_sel.py`) ; Mox au commit figé `b32f0def9763b2644ad7bd1e8b3894786e80858b`.

---

## Recommandations en une page

**Ce que le lot apporte**, en clair :

1. **Rapports reçus** : nos domaines demandent aux grands fournisseurs (Gmail, Outlook…) de nous
   envoyer chaque jour deux rapports : qui envoie du courrier en notre nom et s'il passe les
   contrôles (DMARC), et si nos serveurs ont été joints en TLS sans souci (TLS-RPT). Ces
   rapports sont lus, rangés et consultables par l'administrateur de l'organisation. C'est ce
   qui permettra ensuite de durcir DMARC (`p=quarantine`) sans casser le courrier légitime.
2. **Envoi protégé (MTA-STS)** : quand un domaine destinataire publie une politique MTA-STS, nos
   envois exigent un TLS **vérifié** vers ses serveurs ; plus de repli en clair. Nos propres
   domaines peuvent publier la leur.
3. **Rapports émis** : nous envoyons à notre tour les rapports DMARC (sur le courrier reçu) et
   TLS-RPT (sur nos envois) aux domaines qui les demandent. C'est un signe de sérieux auprès des
   grands fournisseurs.
4. **ARC** : un message que nous faisons suivre (alias vers l'extérieur, redirection Sieve) porte
   un « sceau » qui atteste des contrôles faits à son arrivée ; à la réception, les sceaux des
   autres sont vérifiés et notés.
5. **DANE** : quand un domaine destinataire publie ses certificats dans un DNS signé (DNSSEC),
   nos envois les contrôlent. Il faut un résolveur DNS qui valide DNSSEC (question Q2) et un
   contrôle de certificat nouveau dans `lyxal_crypto` (question Q3).
6. **`REQUIRETLS`** : un expéditeur peut exiger que son message ne voyage jamais en clair ; nous
   l'honorons de bout en bout, ou nous rendons le message avec un avis.

**Découpage proposé** (une demande de fusion par sous-lot, chacune utilisable seule) :

| Sous-lot | Contenu | Pourquoi à cette place | Taille |
| :- | :--- | :--- | :-: |
| **7a — Rapports reçus** | Formats DMARC et TLS-RPT (`lyxal_mail_proto::report`, porté de Stalwart `smtp-report`), adresses de rapport réservées, `rua=` dans le DMARC publié et TXT `_smtp._tls`, lecture, stockage, consultation, purge | Aucune dépendance nouvelle, aucune crypto ; valeur immédiate (préalable au durcissement DMARC) | M |
| **7b — MTA-STS** | Côté envoi : découverte, cache, application, TLS vérifié par `WebPki` (déjà dans `lyxal_crypto`), refus du repli en clair ; classement des échecs TLS et collecte TLS-RPT par nœud ; côté réception : politique servie en HTTPS par `lyxal-groupware`, `_mta-sts` publié | Aucune extension crypto ; `lyxal_outbound` pour la politique | M |
| **7c — Rapports émis** | Collecte DMARC à la réception (par nœud, écrite chaque minute), rapports DMARC et TLS-RPT quotidiens, envoi par la file (origine `report`) ou en HTTPS (TLS-RPT) | A besoin des données de 7b | M |
| **7d — ARC** | Vérification à la réception (`arc=` dans `Authentication-Results`), dérogation DMARC pour des scelleurs de confiance, scellement des transferts et redirections | Primitives DKIM existantes suffisent (Q4) | M |
| **7e — DANE** | Extension `lyxal_crypto` (vérificateur TLSA, PR à part, Q3) ; résolveur DNSSEC (Q2) ; TLSA, priorité sur MTA-STS, type `tlsa` des rapports TLS-RPT | Attend deux décisions du CTO (Q2, Q3) | M |
| **7f — `REQUIRETLS`, conformité, documents** | `REQUIRETLS` en réception, dépôt, file, transferts, envoi et relais ; `TLS-Required: No` ; conformité, mesures de bout en bout, documents définitifs, suppression de ce plan | Exige MTA-STS **et** DANE | S |

Ordre : 7a → 7b → 7c ; 7d dès 7a fusionné (indépendant de 7b, 7c) ; 7e dès les décisions Q2 et Q3
(après 7b) ; 7f en dernier.

**Décisions demandées au CTO** (détail et avis simple au §17) : découpage (Q1), **DNSSEC par un
résolveur local qui valide** (Q2), **extension DANE de `lyxal_crypto`** (Q3), **ARC sans
primitive nouvelle** (Q4), autorité d'essai réservée aux essais (Q5), **politique MTA-STS servie
par `lyxal-groupware`** (Q6), MTA-STS de nos domaines activé domaine par domaine (Q7), adresses
de rapport réservées et rapports non déposés en boîte (Q8), rapports DMARC émis au nom de
l'installation sans rapports d'échec détaillés (Q9), TLS-RPT en HTTPS (Q10), conservation (Q11),
usage d'ARC (Q12), `TLS-Required: No` (Q13), DANE de nos propres serveurs reporté (Q14),
permission `mail.report.read` (Q15), cache des politiques en base (Q16).

---

## 0. Écarts au plan du programme

| N° | Écart | Raison |
| :- | :--- | :--- |
| X1 | **Taille** : environ 19 000 lignes (tests compris, §15), soit **XL** et non L | Six fonctions distinctes, deux formats de rapport dans les deux sens, deux politiques TLS, un résolveur DNSSEC ; les mesures du lot 6 (environ 4 000 lignes par sous-lot) servent d'étalon |
| X2 | **P6 e (ARC) sans primitive nouvelle** dans `lyxal_crypto` | Le contrat DKIM prévoit déjà les en-têtes `ARC-Message-Signature` et `ARC-Seal` (`DkimHeaderCanonicalizer::finish`, `API_CONTRACT.md` §DKIM) ; seuls des vecteurs d'essai et une phrase du contrat s'ajoutent (Q4) |
| X3 | **MTA-STS sans vérificateur nouveau** | Le mode `TlsServerVerification::WebPki` (lot 6) contrôle déjà chaîne, dates et nom du MX : c'est exactement l'exigence de MTA-STS. La feuille de route de `lyxal_crypto` (« vérificateur de certificat pour DANE et MTA-STS ») est à corriger (§16) |
| X4 | **DANE de nos propres serveurs** (publier nos TLSA) **reporté** | Exige des zones signées DNSSEC, le type TLSA dans `lyxal_infra` (absent : A, AAAA, CNAME, MX, TXT, SRV, CAA) et une rotation de certificat coordonnée avec les TLSA (lot 13, ACME) — Q14 |
| X5 | **Publication MTA-STS de nos domaines** dépendante des certificats | La politique est servie en HTTPS sous `mta-sts.<domaine>` : chaque domaine a besoin d'un certificat pour ce nom ; fournis par l'exploitant jusqu'au lot 13 (ACME) — Q6, Q7 |
| X6 | Rapports **d'échec** DMARC (`ruf`, RFC 7489 §7.3) ni demandés ni émis | Ils contiennent des en-têtes, voire le contenu, de messages de tiers (donnée personnelle) — Q9 |

---

## 1. Périmètre

Ligne « 7. Transport sûr et rapports » du programme : MTA-STS, DANE, TLS-RPT, rapports DMARC
reçus et émis, ARC, `REQUIRETLS` ; RFC 8461, 7672, 6698, 8460, 7489, 8617, 8689 ; sources
Stalwart `smtp/reporting`, `smtp-report`, `outbound/{dane,mta_sts}`, Mox ; prérequis lot 6 et
P6 (e, f) ; risque principal « DNSSEC ; vérificateur de certificat sur mesure ».

| Élément | Lot 7 ? | Sous-lot |
| :--- | :-: | :-: |
| Lecture et rangement des rapports DMARC agrégés reçus pour nos domaines (`rua`) | oui | 7a |
| Lecture et rangement des rapports TLS-RPT reçus pour nos domaines | oui | 7a |
| `rua=` ajouté au DMARC publié ; TXT `_smtp._tls` publié | oui | 7a |
| MTA-STS côté envoi (RFC 8461 §3 à §5) | oui | 7b |
| MTA-STS de nos domaines : TXT `_mta-sts`, nom `mta-sts`, politique servie en HTTPS | oui, si un certificat existe | 7b |
| Collecte des résultats TLS de nos envois (pour TLS-RPT) | oui | 7b |
| Rapports DMARC agrégés émis (sur le courrier reçu au port 25) | oui | 7c |
| Rapports TLS-RPT émis (sur nos envois), par courrier ou HTTPS | oui | 7c |
| Vérification ARC à la réception, dérogation DMARC pour scelleurs de confiance | oui | 7d |
| Scellement ARC des transferts d'alias et des redirections Sieve | oui | 7d |
| DANE côté envoi (RFC 7672, 6698), extension `lyxal_crypto` (P6 f) | oui | 7e |
| `REQUIRETLS` (RFC 8689) et `TLS-Required: No` | oui | 7f |
| Rapports d'échec DMARC (`ruf`) | **non** (X6, Q9) | — |
| DANE de nos serveurs (TLSA publiés), signature DNSSEC de nos zones | **non** (X4, Q14) | lot 13 et `lyxal_infra` |
| Certificats automatiques de `mta-sts.<domaine>` | **non** | lot 13 (ACME) |
| Écrans de consultation des rapports | **non** | console, après la clôture (§9 du programme) ; fonctions publiques prêtes dès 7a |
| Rapports SMTP « ARF » de plaintes (RFC 5965) | **non** | anti-spam (lot 11) |

---

## 2. Ce qui existe, ce qui manque

### 2.1. Ce qui existe

* **Résolveur** (`lyxal_mail::dns`, lot 5) : `MailResolver` (TXT, MX, A, AAAA, PTR), une instance
  `HickoryResolver` par nœud, `hickory-resolver` 0.26 **sans DNSSEC** (décision S3), cache de
  16 384 réponses, TTL bornés ; `StaticResolver` pour les essais. Aucune requête TLSA.
* **DMARC** (`auth::DmarcVerifier`) : lit déjà `rua=` et `ruf=` (« lu, non utilisé au lot 5 »),
  `p`, `sp`, `pct`, alignements ; rend un `DmarcOutput` par domaine d'auteur ;
  `Authentication-Results` écrit par `auth::AuthenticationResults` (`spf`, `dkim`, `dmarc`,
  `iprev` ; pas d'`arc`).
* **DKIM** (`auth::DkimVerifier`, `DkimKeyCache`, `sign_headers`) sur `lyxal_crypto::dkim`, dont
  `DkimHeaderCanonicalizer::finish(nom, valeur)` vide `b=` de l'en-tête signé passé en dernier,
  quel que soit son nom (`DKIM-Signature`, `ARC-Message-Signature`, `ARC-Seal`).
* **Envoi** (`lyxal_mail::outbound`, lot 6) : `MxPlan`, `SmtpConnection` avec `TargetTls`
  (`Opportunistic`, `Plain`, `RequiredStartTls`, `Implicit`) et `TlsConnectorProvider` fourni par
  l'hôte ; STARTTLS opportuniste avec **une reconnexion en clair** après une poignée de main ratée
  (décision E9) ; `TlsPeerInfo { version, cipher_suite, verified }` noté dans
  `mail_queue_recipient.last_result.tls` ; pool de connexions par (serveur, adresse, mode TLS) ;
  relais facultatif en TLS vérifié ; `ServerExtensions` lit déjà `REQUIRETLS` dans la réponse à
  `EHLO`.
* **File** : `mail_submission.require_tls` (`option<bool>`, **réservé au lot 7**) ; origines
  `submission`, `module`, `forward`, `dsn`, `redirect`, `vacation` ; clé d'idempotence ;
  adresses de retour `rp=` ; préparation par `Preparer` (signature DKIM au premier passage).
* **Réception** : `MAIL FROM … REQUIRETLS` lu et refusé `555 5.5.4`, extension non annoncée
  (décision E26) ; `Reception` (chemin commun port 25 et route locale) ; `BounceProcessor` pour
  les messages reçus sur une adresse de retour (modèle de ce qu'il faut pour les rapports).
* **Publication DNS** : `fn::mail__dns_records` déclare MX, SPF, DMARC (`v=DMARC1; p=none`, valeur
  de `[dns.publish]`) et DKIM à `lyxal_infra` par `fn::infra_records_declare` ; empreinte de la
  déclaration ; tâche `mail.dkim_provision` toutes les 10 minutes.
* **Hôte** : port HTTP de santé (`[http]`, local par défaut, TLS possible avec le magasin de
  certificats `[tls]`, SNI, rechargement à chaud) ; `lyxal_host::http`.
* **Ailleurs dans le dépôt** : `lyxal_outbound` (HTTP sortant, régime `UserChosen` avec contrôle
  SSRF, aucune redirection suivie, réponse bornée, `WebPki`) ; le registre par nœud écrit chaque
  minute par lots rejouables de `lyxal_connect` (`UsageLedger`, table `connect_usage_batch`) ;
  `lyxal_mail_proto::extract` (lecture ZIP bornée et DEFLATE par `miniz_oxide`, lot 9c).

### 2.2. Ce qui manque

1. Lire et écrire les formats de rapport (XML DMARC, JSON TLS-RPT, compression).
2. Recevoir les rapports adressés à nos domaines, les ranger par organisation, les consulter.
3. Découvrir, garder et appliquer les politiques MTA-STS ; ne plus se replier en clair quand une
   politique l'interdit ; classer les échecs TLS.
4. Servir notre propre politique MTA-STS en HTTPS.
5. Compter, par nœud, ce qu'exigent les rapports émis (résultats DMARC reçus, sessions TLS
   envoyées) sans écrire en base à chaque message, puis composer et envoyer les rapports.
6. Vérifier et poser des sceaux ARC.
7. Un résolveur qui dise si une réponse est validée DNSSEC ; les requêtes TLSA ; un contrôle de
   certificat contre les TLSA dans `lyxal_crypto`.
8. Honorer `REQUIRETLS` d'un bout à l'autre.

---

## 3. Sources

### 3.1. État des copies

Ni `.sources/` (copie triée par `scripts/sources/fetch_sources.sh`) ni un accès réseau à GitHub
n'étaient disponibles pour écrire ce plan (téléchargement refusé) : **aucun fichier de Stalwart ni
de Mox n'a été relu**. Les tailles ci-dessous viennent des mesures du programme (§3.1) et du
rapport du tri (`SOURCES.md` §2). Au début de chaque sous-lot, la copie triée est refaite
(`fetch_sources.sh stalwart mox`, puis `strip_sel.py --check`, comme aux sous-lots 8a, 9e, 10a),
la licence de chaque fichier relu est notée (première ligne `SPDX-License-Identifier`) et
`SOURCES.md` est tenu avant toute copie.

| Source | Taille connue | Parties propriétaires (tri F5) | Usage proposé |
| :--- | :--- | :--- | :--- |
| Stalwart `crates/smtp-report` (formats des rapports DMARC, TLS-RPT, ARF) | 14 fichiers, 3 891 lignes | **aucune** (crate sans `LicenseRef-SEL`) | **porté** dans `lyxal_mail_proto::report` (7a) : lecture et écriture des rapports DMARC agrégés et TLS-RPT ; la partie ARF attend le lot 11 |
| Stalwart `crates/smtp/src/reporting/` (envoi des rapports, analyse des rapports reçus) | partie des 4 041 lignes « rapports » de `smtp` | **`analysis.rs`** (9 extraits, 109 lignes) et **`index.rs`** (6 extraits, 44 lignes) retirés par le tri | **modèle** seulement (7a, 7c) : stockage réécrit en SurrealQL ; l'analyse et l'indexation des rapports reçus, dont des parties sont propriétaires, sont **écrites pour Lyxal** sans relire les extraits retirés |
| Stalwart `crates/smtp/src/outbound/mta_sts/`, `outbound/dane/` | non mesuré séparément (dans les 5 584 lignes « sortantes ») | aucun extrait listé par le tri pour ces dossiers | **modèle** (7b, 7e) ; à mesurer et relire au début de 7b |
| Mox `mtasts`, `dane`, `tlsrpt`, `dmarcdb`, `dmarcrpt` (Go, MIT) | 703, 516, 875, 1 273 lignes (programme §3.1) ; `dmarcrpt` non mesuré | — | **modèle principal du comportement** (code annoté par RFC) et **cas d'essai transposés** (MIT, avis `LICENSES/MIT-Mox.txt`) ; Mox `dane` est la seule source permise pour la partie `lyxal_crypto` (permissive) |
| `mail-auth` 0.16.0 (Apache-2.0 OR MIT) | ARC, rapports | — | **jamais en dépendance** (décision S1) ; l'oracle hors du workspace (`tools/dkim_oracle/`) peut être étendu à ARC (7d) |
| RFC 8461, 8460, 7489, 8617, 7672, 6698, 7671, 8689 | — | — | règles écrites pour Lyxal ; **non relues pour ce plan** (§16) |

### 3.2. Ce qui n'est pas porté

| Partie | Raison |
| :--- | :--- |
| Extraits `LicenseRef-SEL` de `smtp/reporting/{analysis,index}.rs` | F5 ; fonctions écrites pour Lyxal sur SurrealDB |
| Stockage clé-valeur des rapports de Stalwart | P4 (voie B : SurrealQL) |
| Rapports ARF (plaintes, RFC 5965) de `smtp-report` | lot 11 (anti-spam) |
| Rapports d'échec DMARC (`ruf`) | X6, Q9 |
| Tout code AGPL dans `lyxal_crypto` | règle de provenance du programme (§4.1) : le vérificateur DANE est écrit pour Lyxal depuis les RFC, sur le modèle de Mox (MIT) |

### 3.3. Dépendances

| Crate | Licence | État | Usage |
| :--- | :--- | :--- | :--- |
| `lyxal_outbound` | MIT OR Apache-2.0 | crate du dépôt, **nouvelle dépendance de `lyxal_mail`** | politique MTA-STS (`GET`), TLS-RPT en HTTPS (`POST`), régime `UserChosen` (§5.3) |
| `quick-xml` 0.42 | MIT | déjà dans l'arbre (`lyxal_parsing`) | XML des rapports DMARC, si la source portée ne lit pas le XML elle-même (à relever au 7a) |
| `serde_json` | MIT OR Apache-2.0 | déjà dépendance de `lyxal_mail` | JSON des rapports TLS-RPT |
| `miniz_oxide` 0.9 | MIT OR Zlib OR Apache-2.0 | déjà dépendance de `lyxal_mail_proto` | DEFLATE (gzip en lecture et en écriture, ZIP en lecture par le lecteur borné de `extract`) |
| `crc-fast` 1.10 | MIT OR Apache-2.0 | déjà dans l'arbre (`Cargo.lock`) | CRC-32 du gzip (RFC 1952) — ce n'est pas une primitive cryptographique ; repli : table écrite pour Lyxal (30 lignes) |
| `hickory-resolver`, `hickory-proto`, `hickory-net` 0.26.3 | MIT OR Apache-2.0 | déjà dans l'arbre | requêtes TLSA ; bit AD (Q2) ; aucune fonctionnalité `dnssec-*` dans la recommandation |
| `rustls-webpki` 0.103 | ISC | déjà dans l'arbre (par `rustls`) ; **dépendance directe de `lyxal_crypto`** si Q3 est retenue | chaîne d'un DANE-TA (`anchor_from_trusted_cert`), `SubjectPublicKeyInfo` d'un certificat |

`cargo deny check licenses` à chaque sous-lot. Aucune crate cryptographique dans `lyxal_mail`
(`scripts/ci/check_crypto_dependencies.py`).

---

## 4. Architecture

### 4.1. Répartition entre crates

| Crate | Contenu du lot 7 |
| :--- | :--- |
| `lyxal_mail_proto::report` | Lecture et écriture des rapports DMARC agrégés (XML) et TLS-RPT (JSON) ; lecture des pièces gzip, ZIP et non compressées ; écriture gzip ; bornes (§6.4). Rust pur, sans base. |
| `lyxal_mail_proto::smtp` | Paramètre `REQUIRETLS` de `MAIL FROM` lu et rendu (le refus du lot 6 disparaît) ; annonce `REQUIRETLS` dans `EHLO`. |
| `lyxal_mail_proto::tls_policy` | Syntaxe du TXT `_mta-sts` (`v=STSv1; id=…`), du fichier de politique MTA-STS, du TXT `_smtp._tls` (`v=TLSRPTv1; rua=…`) ; motifs `mx` (joker d'une étiquette). |
| `lyxal_mail` (SurrealQL) | Tables §9 ; fonctions §11.2 ; réécritures en place §11.3 (résolution des destinataires, déclaration DNS, dépôt, file) ; gardes ; événement `mail.report.received`. |
| `lyxal_mail` (Rust) | `report` (réception des rapports, registre par nœud, composition et envoi), `tls_policy` (MTA-STS, DANE, choix de la politique d'un domaine, classement des échecs), `auth::arc` (vérification, scellement), `dns` (TLSA, réponses validées), `outbound` (application des politiques, `REQUIRETLS`), `smtp` et `submission` (`REQUIRETLS`). |
| `lyxal_crypto` | `tls` : mode `TlsServerVerification::Dane`, types TLSA, `TlsPeerInfo.dane` (7e, Q3) ; essais ARC (7d, Q4) ; option d'autorité d'essai réservée aux essais (Q5). |
| `apps/lyxal-groupware` | Écoute HTTPS de la politique MTA-STS (§5.4, Q6) ; sections `[reports]`, `[mta_sts]`, `[dns] dnssec`, `[arc]` ; tâches et worker du lot (§8) ; mesures ; résolveur DNSSEC. |

### 4.2. Frontières

* **Données et règles en SurrealQL** : rapports reçus et leurs lignes, cache des politiques
  MTA-STS, compteurs des rapports émis et état de leur envoi, réglages, droits, conservation.
* **Rust** : HTTPS, DNS, TLS, lecture et écriture des formats, compression, signatures (par
  `lyxal_crypto`), décisions de transport prises pendant une connexion.
* **Aucun événement ne porte d'adresse IP, d'adresse de courrier ni de nom de domaine** ; les
  domaines sont désignés par leur identifiant (`mail_domain:<clé>`) ou, dans le journal, par
  l'empreinte BLAKE3 de 12 caractères du lot 6 (décision E28).

### 4.3. Chiffrement des boîtes (P15)

Les rapports reçus ne sont **pas** des messages de boîte : seules leurs données lues sont rangées
(tables §9), jamais le message. Le contenu des messages n'est lu par aucune fonction du lot hors
de la remise (ARC lit les en-têtes et le corps pour l'empreinte, comme DKIM) : aucun contrat ne
suppose un contenu lisible après la remise (niveau C préservé).

---

## 5. MTA-STS (RFC 8461) — sous-lot 7b

### 5.1. Côté envoi : découverte et cache

Pour chaque domaine destinataire **hors route locale et hors relais** :

1. TXT `_mta-sts.<domaine>` par le résolveur du nœud ; aucun enregistrement `v=STSv1` → pas de
   politique (type `no-policy-found` pour TLS-RPT). Plusieurs enregistrements valides : pas de
   politique (règle de la RFC à relire, §16).
2. Politique en cache **valide** et même `id` → appliquée sans requête HTTPS.
3. Sinon `GET https://mta-sts.<domaine>/.well-known/mta-sts.txt` par `lyxal_outbound`
   (`Destination::UserChosen`, `HostRule::AnyPublic`, liste de l'installation vide : tout hôte
   **public** ; nom résolu et **toutes** ses adresses contrôlées par `forbidden_ip`, connexion à
   l'adresse vérifiée ; TLS `WebPki` ; **aucune redirection suivie**, comme l'exige la RFC ;
   réponse de 64 Kio au plus ; délai de 30 s ; `RetryPolicy::NONE` : la reprise est celle de la
   file) ; `200` et `Content-Type: text/plain` exigés.
4. Lecture par `lyxal_mail_proto::tls_policy` : `version: STSv1`, `mode` (`enforce`, `testing`,
   `none`), `mx` (1 à 32 motifs ; joker d'une seule étiquette `*.exemple.fr`), `max_age` (borné à
   un an, valeur de la RFC à relire) ; champ inconnu ignoré ; fichier invalide → `sts-policy-invalid`.
5. Rangement par `fn::mail_sts_policy_store` (cache partagé par tous les nœuds, Q16) et dans un
   cache mémoire du nœud (5 minutes, 10 000 domaines au plus).
6. Échec de la récupération **avec une politique encore valide en cache** : l'ancienne
   s'applique (protection contre une attaque qui bloque la requête) ; **sans politique en cache** :
   traité comme « pas de politique » (envoi opportuniste) et compté `sts-policy-fetch-error`.

Tâche `mail.sts_refresh` (toutes les heures) : politiques qui expirent dans moins de 24 heures
relues (TXT puis HTTPS si l'`id` a changé ou si l'expiration approche), politiques expirées
depuis plus de 7 jours retirées.

### 5.2. Côté envoi : application

| Mode de la politique | MX choisis | TLS | Échec TLS |
| :--- | :--- | :--- | :--- |
| `enforce` | seuls les MX qui correspondent à un motif `mx` ; aucun → échec temporaire `4.7.5` (texte « MTA-STS: no MX matches policy ») | STARTTLS **exigé**, TLS 1.2 au moins, `TlsServerVerification::WebPki` avec le **nom du MX** (chaîne vers `webpki-roots`, dates, nom) | MX suivant ; aucun : échec temporaire (nouvel essai par la file, expiration habituelle) ; **jamais de repli en clair** |
| `testing` | tous | STARTTLS vérifié tenté | repli en opportuniste puis en clair comme au lot 6, échec compté pour TLS-RPT |
| `none` ou pas de politique | tous | opportuniste (lot 6, E9) | lot 6 |

* `TargetTls` gagne `Verified` (STARTTLS exigé, `WebPki`) et `Dane` (7e) ; la clé du pool inclut
  déjà le mode : une connexion ouverte en opportuniste n'est jamais réutilisée pour un domaine en
  `enforce`.
* Le résultat de chaque connexion (succès, ou type d'échec du §7.2) est remis au registre TLS du
  nœud (§7.3) et noté dans `last_result.tls` (`policy` : `none`, `sts`, `tlsa` ; `verified`).
* **Relais sortant** : MTA-STS ne s'applique pas (le relais est joint en TLS vérifié et applique
  ses propres règles) ; rien n'est compté pour TLS-RPT.

### 5.3. Pourquoi `lyxal_outbound`

§11.6 des standards : tout appel HTTP sortant passe par `lyxal_outbound`. Le nom
`mta-sts.<domaine>` est choisi par un tiers (le domaine destinataire) : c'est le régime
`UserChosen` (contrôle SSRF complet), qui refuse une politique servie depuis une adresse interne.
Ses échecs (`Resolve`, `Connect`, `Timeout`, `TooLarge`, statut) sont traduits en types TLS-RPT
(`sts-policy-fetch-error`) et en mesures, jamais masqués. Essais : `OutboundClient::for_local_tests`
(boucle locale, adresse `https://` appelée en HTTP vers le faux serveur).

### 5.4. Côté réception : politique de nos domaines (Q6, Q7)

* Réglage par domaine `mta_sts` : `{ mode: none | testing | enforce, max_age (86 400 à
  31 557 600 s) }`, `none` par défaut (rien n'est publié).
* Politique servie par **`lyxal-groupware`** : nouvelle section `[mta_sts]` (`bind`, désactivée
  par défaut), même pile HTTP que le port de santé (`lyxal_host::http`), TLS par le magasin
  `[tls]` (SNI : certificat de `mta-sts.<domaine>`, fourni par l'exploitant jusqu'au lot 13),
  **une seule route** `GET /.well-known/mta-sts.txt`, domaine lu dans le nom demandé (SNI et
  `Host` égaux, sinon `404`), politique rendue par `fn::mail_sts_policy_serve` (session système) :
  `version: STSv1`, `mode`, un `mx:` par MX publié (`[dns.publish] mx_hosts`, sinon
  `smtp.hostname`), `max_age` ; cache mémoire de 60 s ; rien d'autre n'est servi sur ce port.
* Publication DNS (extension de `fn::mail__dns_records`), **seulement si** `mode` n'est pas
  `none` **et** que le nœud qui déclare a un certificat couvrant `mta-sts.<domaine>` (sinon la
  sonde passe à « dégradé », §8.4) : TXT `_mta-sts.<domaine>` `v=STSv1; id=<20 premiers
  caractères de l'empreinte BLAKE3 de la politique>` (exclusif) ; nom `mta-sts.<domaine>` en
  `CNAME` vers `[mta_sts] host` (nom public de l'écoute HTTPS, exclusif). L'`id` change avec le
  contenu : les expéditeurs relisent la politique.
* Passage de `testing` à `enforce` : par l'administrateur, après lecture des rapports TLS-RPT
  reçus (7a) ; aucun passage automatique (Q7).

---

## 6. Rapports reçus (DMARC et TLS-RPT) — sous-lot 7a

### 6.1. Adresses de rapport

* Deux parties locales **réservées par domaine** (Q8) : `dmarc_report_local` (défaut
  `dmarc-reports`) et `tls_report_local` (défaut `tls-reports`), dans `mail_domain`, refusées si
  une adresse ou un alias les porte déjà (`MAIL_REPORT_ADDRESS_CONFLICT`, même contrôle que
  `module_senders`), et inversement à la création d'une adresse.
* Adresse **sur le même domaine** que la politique : aucun enregistrement d'autorisation
  « destination extérieure » à publier (RFC 7489 §7.1, à relire §16).
* Publication (extension de `fn::mail__dns_records`, déclarée par la tâche existante
  `mail.dkim_provision`) : DMARC `<valeur de [dns.publish] dmarc>; rua=mailto:dmarc-reports@<domaine>`
  (la valeur de base reste celle de l'hôte, sans `rua` ni `ruf` : contrôlé) ; TXT
  `_smtp._tls.<domaine>` `v=TLSRPTv1; rua=mailto:tls-reports@<domaine>` (exclusif).
* `fn::mail_recipient_resolve` rend `kind: report` (`report_kind: dmarc | tls`) pour ces
  adresses ; la session SMTP du port 25 les accepte comme une adresse de boîte.

### 6.2. Traitement (`lyxal_mail::report::ReportIngest`, dans `Reception`)

Après l'antivirus commun (un message infecté est refusé comme les autres) et **sans dépôt en
boîte** (Q8) :

1. Pièces candidates : DMARC — `application/zip`, `application/gzip`, `application/x-gzip`,
   `text/xml`, `application/xml` (et noms en `.zip`, `.gz`, `.xml`) ; TLS-RPT —
   `application/tlsrpt+gzip`, `application/tlsrpt+json` ; 4 pièces au plus.
2. Lecture par `lyxal_mail_proto::report` dans les bornes du §6.4, hors de la boucle asynchrone
   (`spawn_blocking`, comme l'extraction du lot 9c).
3. Contrôles : le domaine de la politique du rapport (`policy_published.domain`,
   `policies[].policy.policy-domain`) est le domaine de l'adresse (sinon rejet compté
   `foreign_domain`) ; période cohérente (fin après début, durée de 1 heure à 7 jours).
4. Inscription : `fn::mail_report_open`, lignes par lots de 500 (`fn::mail_report_rows`),
   `fn::mail_report_close` ; idempotence par `(domaine, type, émetteur, report_id)` : un rapport
   déjà rangé rend `duplicate` sans rien écrire.
5. Réponse SMTP : `250` après l'inscription ; rapport illisible ou hors bornes : `250` quand
   même (rejeter ferait renvoyer le même rapport), compté (`reports_rejected` par motif) ;
   limite quotidienne du domaine atteinte : `250`, écarté, compté ; base indisponible :
   `451 4.3.0` (nouvel essai sans doublon grâce à l'idempotence).
6. Message d'un expéditeur non authentifié (ni SPF `pass` ni DKIM `pass` alignés sur son
   domaine) : rangé quand même, **marqué** `authenticated: false` (visible à la consultation) ;
   rien n'est jamais déduit d'un rapport (aucune action automatique).

### 6.3. Consultation

`fn::mail_report_list`, `fn::mail_report_get`, `fn::mail_report_summary` (§11.2) : droit
`mail.report.read` de l'organisation du domaine (Q15). Les lignes DMARC portent des adresses IP de
serveurs d'envoi (de tiers et des nôtres) : visibles de ce seul droit, jamais dans un événement ni
au journal.

### 6.4. Bornes (réglages de l'installation, `[reports]` de l'hôte)

| Borne | Défaut |
| :--- | :--- |
| Pièce compressée | 10 Mio |
| Après décompression (gzip, ZIP : une seule entrée lue) | 50 Mio, rapport de décompression 1:200 au plus |
| Lignes d'un rapport DMARC / politiques d'un rapport TLS-RPT | 100 000 / 1 000 |
| Détails d'échec d'une politique TLS-RPT | 1 000 |
| Profondeur XML, longueur d'un texte | 32, 1 024 octets |
| Rapports rangés par domaine et par jour | 500 |
| Durée de lecture | 10 s (au-delà : rejeté, compté) |

---

## 7. Rapports émis — sous-lots 7b (collecte TLS) et 7c

### 7.1. Collecte DMARC à la réception (7c)

À chaque message reçu au port 25 (pas la route locale), pour chaque domaine d'auteur dont la
politique DMARC lue porte `rua=` : une entrée du **registre DMARC du nœud** est incrémentée, clé =
(jour UTC, domaine de la politique, adresse IP source, domaine `From`, domaine d'enveloppe,
disposition appliquée, DMARC-DKIM aligné, DMARC-SPF aligné, résultats DKIM (domaine, sélecteur,
résultat ; 5 au plus), résultat SPF (domaine, portée, résultat), raison de dérogation (ARC, 7d)).
Les messages refusés par DMARC (`550`) comptent aussi (disposition `reject`). La politique publiée
(`p`, `sp`, `pct`, `adkim`, `aspf`, `rua`, `ri`) est notée une fois par domaine et par jour.

### 7.2. Collecte TLS à l'envoi (7b)

À chaque connexion vers un MX (hors relais et route locale) : (jour, domaine destinataire, type de
politique `sts` / `tlsa` / `no-policy-found`, texte de la politique ou des TLSA, MX, succès ou
type d'échec). Types d'échec (RFC 8460, liste à relire §16) : `starttls-not-supported`,
`certificate-host-mismatch`, `certificate-expired`, `certificate-not-trusted`,
`validation-failure`, `tlsa-invalid`, `dnssec-invalid`, `dane-required`,
`sts-policy-fetch-error`, `sts-policy-invalid`, `sts-webpki-invalid`. Le détail d'un échec garde
l'adresse IP du MX et de notre nœud (champs prévus par le format), jamais d'adresse de courrier.

### 7.3. Registre par nœud et écriture en base

Même schéma que `lyxal_connect` (PR A6, `UsageLedger`) : les comptes restent **en mémoire du
nœud** (100 000 clés au plus ; au-delà, entrées perdues comptées et sonde « dégradé ») et sont
écrits **une fois par minute** par le worker supervisé `lyxal_mail:mail.report_ledger`, par lots
de 500 (`fn::mail_report_tally_flush`, identifiant de lot tiré par le nœud et inscrit dans
`mail_report_batch` dans la même transaction : un lot rejoué n'est pas compté deux fois) ;
dernière écriture à l'arrêt propre. Une panne du nœud entre deux écritures perd au plus une
minute de comptes : acceptable pour des rapports statistiques (Q11).

Raison (mesurée, §13) : écrire en base à chaque message coûterait peu (0,1 ms) mais **se
heurterait** sur les clés chaudes (même domaine, même serveur d'envoi) : 4,7 % d'écritures
refusées pour conflit avec 20 écrivains sur une même clé, 2,3 % avec une vue calculée ; un refus
ne doit jamais retarder ni refuser une remise.

### 7.4. Composition et envoi (tâche `mail.report_send`, toutes les heures)

1. `fn::mail_report_due` : jours UTC clos depuis plus d'une heure et non encore traités, par
   (type, domaine), 100 par passage.
2. Destinations : DMARC — `rua` de la politique notée (2 adresses au plus, `mailto:` seulement ;
   domaine de l'adresse différent du domaine de la politique : TXT
   `<domaine>._report._dmarc.<domaine de l'adresse>` exigé, sinon ignoré et compté ; suffixe de
   taille `!10m` respecté) ; TLS-RPT — TXT `_smtp._tls.<domaine>` relu au moment de l'envoi
   (absent : rien n'est envoyé, comptes purgés), `mailto:` et `https:` (Q10).
3. Lignes lues par `fn::mail_report_rows_read` (pages de 1 000), document écrit par
   `lyxal_mail_proto::report` puis compressé (gzip), hors de la boucle asynchrone.
4. Envoi :
   * **courrier** : contrat public de dépôt du lot 6, **origine nouvelle `report`**, expéditeur
     `[reports] from` (partie locale déclarée dans `module_senders` d'un domaine actif de
     l'installation choisi par l'exploitant), signé DKIM par ce domaine (`Preparer`, inchangé),
     sujet et nom de pièce au format de chaque RFC (à relire §16), clé d'idempotence
     `report:<type>:<domaine>:<jour>:<n° d'adresse>` (une reprise ne double pas l'envoi) ;
     limite `report_messages_per_day` de l'installation (5 000) ; retours `rp=` comptés, aucun
     avis à personne ;
   * **HTTPS** (TLS-RPT) : `POST` par `lyxal_outbound` (`UserChosen`, `AnyPublic`,
     `application/tlsrpt+gzip`) ; écriture non rejouée si l'issue est inconnue (règle de
     `lyxal_outbound`), comptée.
5. `fn::mail_report_sent` : état `sent`, `skipped` (aucune destination valable) ou `failed`
   (3 essais, puis abandon compté) ; comptes du jour purgés 7 jours après.

Contenu : `org_name` et `contact` de `[reports]` (l'installation, pas une organisation : Q9) ;
`report_id` déterministe (empreinte du type, du domaine et du jour) ; **aucune adresse de
destinataire** n'entre dans un rapport (champ `envelope_to` jamais rempli).

---

## 8. ARC (RFC 8617) — sous-lot 7d

### 8.1. Vérification à la réception

* Au port 25 et sur la route locale, après DKIM : ensembles ARC lus (`ARC-Authentication-Results`,
  `ARC-Message-Signature`, `ARC-Seal`, instances `i=1` à `n`, 50 au plus, numérotation continue,
  un seul en-tête de chaque sorte par instance) ; chaque `ARC-Seal` vérifié (données signées par
  `DkimHeaderCanonicalizer` en `relaxed` : ensembles 1 à `i` dans l'ordre, `b=` du dernier sceau
  vidé), le `ARC-Message-Signature` de la dernière instance vérifié comme une signature DKIM
  (empreinte du corps par `DkimBodyHasher`) ; clés par le résolveur (`<s>._domainkey.<d>`) ;
  règles de `cv=` de la RFC (à relire §16).
* Résultat `arc=pass | fail | none` (avec `smtp.remote-ip` et le domaine du dernier scelleur)
  ajouté à notre `Authentication-Results` ; mesures par résultat.
* **Dérogation DMARC** (Q12) : DMARC `fail` + chaîne `pass` + dernier scelleur dans la liste
  `arc_trusted_sealers` de l'installation (vide par défaut) + `ARC-Authentication-Results` de ce
  scelleur qui montre `dmarc=pass` → disposition ramenée à `none`, raison notée pour le rapport
  DMARC émis (`local_policy`, commentaire `arc=pass`). Rien d'autre ne change avec ARC.

### 8.2. Scellement de nos transferts

* Envois d'origine `forward` (alias vers l'extérieur) et `redirect` (Sieve) : `Preparer` ajoute un
  ensemble ARC d'instance `n+1` (`n` : dernière instance reçue ; aucune au-delà de 50) avant la
  signature DKIM éventuelle :
  * `ARC-Authentication-Results` = copie de notre `Authentication-Results` de la réception (lu en
    tête du contenu rangé, `authserv-id` de l'installation `smtp.authserv_id`, décision 5 du 7d) ;
  * `ARC-Message-Signature` = comme notre `DKIM-Signature` (`relaxed/relaxed`, mêmes en-têtes,
    sans `ARC-*` ni `DKIM-Signature` dans `h=`) ;
  * `ARC-Seal` avec `cv=` (`none` pour `i=1`, sinon le résultat de la réception) ;
  * domaine signataire : celui de l'alias ou du compte qui redirige ; clé **RSA** active du
    domaine (algorithme accepté par ARC à vérifier dans la RFC, §16).
* Chaîne reçue en échec (`cv=fail`) : sceau posé selon la règle de la RFC (à relire), jamais de
  réparation.

### 8.3. Cryptographie

Aucune primitive nouvelle (Q4) : `DkimHeaderCanonicalizer`, `DkimBodyHasher`, `DkimSigningKey`,
`DkimPublicKey::verify` couvrent signatures et vérifications. Ajouts dans `lyxal_crypto` : vecteurs
d'essai ARC (exemples de la RFC 8617 et, si sa licence le permet, la suite d'essai ARC publique
de ValiMail — licence **non vérifiée**), phrase du contrat (`API_CONTRACT.md` §DKIM). Oracle
différentiel hors du workspace (`tools/dkim_oracle/`) étendu à ARC contre `mail-auth`.

---

## 9. DANE (RFC 7672, 6698, 7671) — sous-lot 7e

### 9.1. DNSSEC : ce que permet le résolveur actuel (lu dans `hickory-resolver` 0.26.3)

* **Validation locale** : `hickory-resolver` la fait si l'on active une fonctionnalité Cargo
  `dnssec-aws-lc-rs` (ou `dnssec-ring`) et l'option `validate` ; chaque enregistrement porte
  alors une preuve (`Proof::Secure`, `Insecure`, `Bogus`, `Indeterminate`) ; ancres de confiance
  intégrées ou fichier (`trust_anchor`) ; bornes d'itérations NSEC3. **Mais** la vérification
  des signatures RRSIG se fait alors dans `hickory-proto`, par `aws-lc-rs`, **hors de
  `lyxal_crypto`** ; la fonctionnalité, unifiée par Cargo, s'appliquerait aussi aux résolveurs de
  `lyxal_auth` et `lyxal_infra` du même binaire ; l'ancre de la racine se met à jour avec la
  version de la crate.
* **Bit AD d'un résolveur qui valide** : la réponse garde son en-tête (`Lookup::message()`, champ
  `authentic_data`). Mais sans fonctionnalité `dnssec-*`, `hickory-resolver` n'envoie **ni** le
  bit DO **ni** le bit AD dans ses questions (`DnsRequestOptions::edns_set_dnssec_ok` suit
  `validate`) ; or un résolveur ne pose AD dans sa réponse que si la question porte DO ou AD
  (RFC 6840 §5.7, de mémoire). Il faut donc envoyer les questions « DANE » par la couche basse
  (`hickory-net`, question construite avec AD et DO), sans le cache de `hickory-resolver`.
* **Aujourd'hui** : aucune réponse n'est marquée validée ; DANE est impossible en l'état.

### 9.2. Choix proposé (Q2)

| Voie | Principe | Pour | Contre |
| :--- | :--- | :--- | :--- |
| **A — pas de DANE** | MTA-STS seul | rien à faire | domaines qui publient seulement DANE (fréquent en Europe, d'après les études ; non revérifié) protégés par l'opportuniste seul |
| **B — bit AD d'un résolveur local qui valide** (recommandée) | l'exploitant fait tourner Unbound ou Knot Resolver sur la machine (`127.0.0.1` / `::1`) ; Lyxal pose AD et DO dans ses questions et ne croit le bit AD **que** d'un serveur en boucle locale (sinon refus de démarrer, ou liste explicite `trusted_ad_servers`) | aucune cryptographie hors de `lyxal_crypto` ; pratique de Postfix et, d'après sa documentation, de Mox (non revérifié) ; ancres de la racine tenues par le résolveur du système | un logiciel de plus à exploiter ; si le résolveur ne valide pas, DANE ne s'applique jamais (échec sûr : repli MTA-STS ou opportuniste), d'où la sonde ci-dessous |
| **C — validation par `hickory`** | fonctionnalité `dnssec-aws-lc-rs` | rien à installer | cryptographie hors de `lyxal_crypto` (contraire à l'esprit du §11.3, non vu par `check_crypto_dependencies.py`) ; validateur de `hickory` à éprouver ; effet sur les autres résolveurs du binaire |

Recommandation **B**, avec : réglage `[dns] dnssec = "off" | "trust_ad"` (`off` par défaut ;
`trust_ad` exige que tous les serveurs de `[dns] servers` soient en boucle locale) ; sonde au
démarrage puis toutes les 10 minutes (question sur un nom signé connu : AD attendu ; sinon
« dégradé » et DANE suspendu jusqu'au retour) ; `MailResolver` gagne des lectures « validées »
(`tlsa`, `mx_secure`, `ips_secure`) qui rendent `{ records, secure: bool }`, sans cache propre
(le résolveur local a le sien).

### 9.3. Application côté envoi

* MX du domaine **validé** (réponse sécurisée) ; pour chaque MX : adresses validées, puis TLSA
  `_25._tcp.<MX>` (après suite de `CNAME` validée, règles de nom de base de la RFC 7672 §2.2, à
  relire). Enregistrements utilisables : usages DANE-TA (2) et DANE-EE (3), sélecteurs 0 et 1,
  correspondances 0, 1, 2 ; usages 0 et 1 ignorés pour SMTP (RFC 7672 §3.1.3, à relire).
* TLSA utilisables présents → STARTTLS **exigé** et `TlsServerVerification::Dane` ; échec →
  MX suivant puis échec temporaire, jamais de clair ; TLSA présents mais tous inutilisables →
  opportuniste (règle de la RFC à relire) ; réponse TLSA `Bogus` ou panne sur une zone signée →
  échec temporaire (`dnssec-invalid`).
* **DANE prime sur MTA-STS** quand les deux existent (règle de la RFC 8461, à relire) ; type
  `tlsa` pour TLS-RPT.

### 9.4. Extension de `lyxal_crypto` (P6 f) — API proposée, **aucune ligne avant validation**

Écrite pour Lyxal depuis les RFC 6698, 7671, 7672, sur le modèle de Mox `dane` (MIT) ; aucune
ligne de Stalwart.

```rust
pub enum TlsaUsage { DaneTa, DaneEe }                 // 2 et 3 ; 0 et 1 : non utilisables
pub enum TlsaSelector { FullCertificate, SubjectPublicKeyInfo }   // 0 et 1
pub enum TlsaMatching { Full, Sha256, Sha512 }        // 0, 1, 2
pub struct TlsaRecord { /* usage, selector, matching, data */ }
impl TlsaRecord {
    /// None : usage, sélecteur ou correspondance non utilisable ; Err : données de mauvaise
    /// longueur (32 pour SHA-256, 64 pour SHA-512, 8 Kio au plus pour Full).
    pub fn from_parts(usage: u8, selector: u8, matching: u8, data: &[u8])
        -> Result<Option<Self>, CryptoError>;
}
pub struct DaneTlsa { /* 1 à 32 enregistrements, noms de référence */ }
impl DaneTlsa {
    /// `reference_names` : nom de base TLSA et nom du MX (RFC 7672 §3.2.2), 1 à 4.
    pub fn new(records: Vec<TlsaRecord>, reference_names: Vec<String>) -> Result<Self, CryptoError>;
}
pub enum TlsServerVerification { Opportunistic, WebPki, Dane(Arc<DaneTlsa>) }  // n'est plus Copy
pub struct TlsPeerInfo { /* version, cipher_suite, verified, */ pub dane: Option<TlsaMatch> }
pub struct TlsaMatch { pub usage: TlsaUsage, pub selector: TlsaSelector, pub matching: TlsaMatching }
```

Règles du vérificateur (dans `lyxal_crypto::tls`, seul endroit où un vérificateur existe) :

* **DANE-EE** : le certificat feuille (entier ou sa clé publique) correspond à un enregistrement →
  accepté **sans** contrôle du nom ni des dates (RFC 7672 §3.1.1, à relire).
* **DANE-TA** : un certificat de la chaîne présentée correspond → chaîne vérifiée de la feuille à
  ce certificat pris comme ancre (`rustls-webpki`, `anchor_from_trusted_cert`), dates contrôlées,
  nom de la feuille égal à un des noms de référence.
* Signature de la poignée de main **toujours** vérifiée (algorithmes du fournisseur `aws-lc-rs`).
* SHA-512 calculé par `aws-lc-rs` à l'intérieur du crate (aucune fonction publique nouvelle).
* `tls_client_config(&TlsClientOptions)` construit une configuration par connexion DANE (les TLSA
  changent d'un MX à l'autre) ; coût mesuré au 7e (objectif : moins de 100 µs), magasin de reprise
  de session partagé.
* `rustls-webpki` devient dépendance directe de `lyxal_crypto` (déjà dans l'arbre, ISC).

Essais : poignées de main réelles en mémoire (DANE-EE avec certificat auto-signé, échu, nom faux :
accepté ; DANE-TA avec autorité d'essai : accepté, nom faux et date échue refusés ; aucune
correspondance : refusé ; SHA-256, SHA-512, certificat entier ; signature de poignée de main
falsifiée refusée en TLS 1.2 et 1.3), cas de Mox transposés, bornes, `Debug` lisible (données
publiques).

---

## 10. `REQUIRETLS` (RFC 8689) et `TLS-Required: No` — sous-lot 7f

Règles écrites depuis la RFC 8689 (numéro vérifié dans Mox au lot 6 ; texte **non relu** pour ce
plan, §16) :

* **Réception** (port 25, dépôt 587 / 465) : `REQUIRETLS` annoncé dans `EHLO` (seulement sur une
  session chiffrée, à confirmer) ; paramètre de `MAIL FROM` accepté seulement sur une session TLS
  (sinon refus, code de la RFC) ; le refus `555 5.5.4` du lot 6 (E26) disparaît.
* **Rangement** : `mail_submission.require_tls = true` (dépôt) ; pour un message reçu au port 25
  puis transféré (alias, redirection Sieve), l'indication suit l'envoi `forward` ou `redirect`.
  Un message remis en boîte n'en garde pas trace (aucun usage).
* **Envoi d'un destinataire `require_tls`** : seulement vers un MX authentifié par MTA-STS
  (`enforce` ou `testing`, certificat vérifié) ou par DANE, **et** qui annonce `REQUIRETLS` (le
  paramètre est alors transmis) ; sinon MX suivant, puis échec temporaire, puis à l'expiration
  échec définitif avec avis à l'expéditeur (code étendu de la RFC à relire) ; avis réduit aux
  en-têtes (`RET=HDRS` forcé). Relais : TLS vérifié et `REQUIRETLS` annoncé par le relais, sinon
  même échec. Route locale : remise permise (aucun réseau).
* **`TLS-Required: No`** (en-tête posé par l'expéditeur pour que son message passe malgré une
  politique TLS cassée chez le destinataire) : honoré **seulement** pour un dépôt authentifié
  (origine `submission`) et jamais avec `REQUIRETLS` (Q13) ; il ramène MTA-STS et DANE au mode
  opportuniste pour ce message ; compté.

---

## 11. Contenu exigé par `AGENTS.md` §3

### 11.1. Fonctions de `lyxal_core` réutilisées

* Fonctions appelées souvent (inscription des rapports, cache MTA-STS, comptes) :
  `fn::validation_fields_execute` avec `fn::validation_record`, `fn::validation_domain`,
  `fn::validation_dns_name` (motifs `mx` sans leur `*.` de tête), `fn::validation_ip`,
  `fn::validation_email` (contact d'un rapport), `fn::validation_enum`,
  `fn::validation_integer_range`, `fn::validation_datetime`, `fn::validation_date_range`,
  `fn::validation_max_length`, `fn::validation_max_serialized_length`,
  `fn::validation_array_length`, `fn::validation_hexadecimal` (empreintes, identifiants de lot),
  `fn::validation_uri_scheme` (`mailto`, `https` des destinations `rua`).
* Lots du worker (`fn::mail_report_rows`, `fn::mail_report_tally_flush`, 500 éléments) :
  `fn::validation_fields_execute` d'abord ; **si** la mesure du 7a dépasse 1 ms par élément, passage
  aux primitives appelées directement et `fn::validation_checks_report`, **sur décision du CTO**
  (§5.7.8), comme pour les lots de la file (E32).
* Réglages : moteur `fn::validation_object_execute` de `fn::mail_settings_set` et
  `fn::mail_domain_update`, comme aujourd'hui.
* Nettoyage : `fn::sanitize_lowercase`, `fn::sanitize_domain`, `fn::sanitize_trim`.
* **Besoins du Core** : aucun nouveau. Rappel d'un besoin déjà signalé par `lyxal_infra` : forme
  canonique d'une IPv6 (RFC 5952) ; les adresses IP des rapports sont mises en forme canonique en
  Rust (`std::net::IpAddr`) avant l'appel, et contrôlées par `fn::validation_ip`.

### 11.2. Fonctions SurrealQL nouvelles (`$params: object`, `fn::result_ok` / `fn::error_result`, `COMMENT`)

| Fonction | Sous-lot | Droit | Paramètres → résultat |
| :--- | :-: | :--- | :--- |
| `fn::mail_report_open` | 7a | session système, `mail.worker` | `{ domain, kind (dmarc, tls), reporter: { org_name, contact, report_id }, period: { begin, end }, policy, authenticated, rows_expected }` → `{ report, state: open \| duplicate \| limited }` |
| `fn::mail_report_rows` | 7a | idem | `{ report, rows: [≤ 500] }` → `{ added }` ; rapport non ouvert : `MAIL_REPORT_NOT_FOUND` |
| `fn::mail_report_close` | 7a | idem | `{ report }` → `{ report, messages, failures }` ; publie `mail.report.received` (garde) |
| `fn::mail_report_list` | 7a | `mail.report.read` | `{ domain, kind?, from, to, after?, limit (50, 200 au plus) }` → `{ items: [{ report, kind, reporter, period, messages, failures, authenticated, received_at }], next }` |
| `fn::mail_report_get` | 7a | `mail.report.read` | `{ report, rows_after?, rows_limit (500, 2 000 au plus) }` → `{ report, policy, rows, next }` |
| `fn::mail_report_summary` | 7a | `mail.report.read` | `{ domain, from, to (90 jours au plus) }` → `{ days: [{ day, messages, dmarc_pass, dmarc_fail, tls_success, tls_failure }], failing_sources: [≤ 20 { source_ip, messages, reporters }] }` |
| `fn::mail_report_purge` | 7a | session système, `mail.worker` | `{ limit }` → `{ reports, rows, open_abandoned, tallies, jobs }` (appelée par `mail.maintenance`) |
| `fn::mail_sts_policy_get` | 7b | idem | `{ domains: [≤ 100] }` → `{ policies: [{ domain, txt_id, mode, mx, expires_at }] }` |
| `fn::mail_sts_policy_store` | 7b | idem | `{ domain, txt_id, mode, mx, max_age, fetched_at }` → `{ stored, changed }` ; échec de récupération : `{ domain, error }` → note de l'échec, politique gardée |
| `fn::mail_sts_due` | 7b | idem | `{ limit (100) }` → `{ refresh: [domaines], expired }` (expirées depuis 7 jours retirées) |
| `fn::mail_sts_policy_serve` | 7b | idem | `{ host }` (`mta-sts.<domaine>`) → `{ body, max_age }` ; domaine inconnu, inactif ou mode `none` : `MAIL_STS_NOT_PUBLISHED` |
| `fn::mail_report_tally_flush` | 7b, 7c | idem | `{ batch (identifiant hexadécimal), kind, items: [≤ 500 { day, domain, key, count, policy? }] }` → `{ applied, duplicate }` |
| `fn::mail_report_due` | 7c | idem | `{ limit (100) }` → `{ jobs: [{ job, kind, domain, day, policy }] }` |
| `fn::mail_report_rows_read` | 7c | idem | `{ job, after?, limit (1 000) }` → `{ rows, next }` |
| `fn::mail_report_sent` | 7c | idem | `{ job, outcome (sent, skipped, failed), destinations, submission? }` → `{ job, state }` |

Fonctions internes nouvelles : `fn::mail_report_key` (clé d'idempotence), `fn::mail_report_limits`
(bornes effectives), `fn::mail_report_refusal`, `fn::mail_report_row_check`,
`fn::mail__dns_report_records`, `fn::mail__dns_sts_records`, `fn::mail_sts_policy_text`. Chaque
fonction sous 300 lignes ; écritures principales vérifiées (`MAIL_WRITE_FORBIDDEN`).

### 11.3. Fonctions réécrites en place (zéro dette, tous les appelants mis à jour)

| Fonction | Changement | Appelants |
| :--- | :--- | :--- |
| `fn::mail_recipient_resolve` | `kind: report` (`report_kind`) | session SMTP, route locale (`Reception`) |
| `fn::mail_domain_create`, `fn::mail_domain_update`, `fn::mail_domain_get` | `dmarc_report_local`, `tls_report_local`, `mta_sts { mode, max_age }` ; conflits | administration, essais |
| `fn::mail_address_create`, `fn::mail_address_update` | refus d'une partie locale réservée aux rapports (`MAIL_REPORT_ADDRESS_CONFLICT`) | idem |
| `fn::mail__dns_records`, `fn::mail__dns_config`, `fn::mail_dns_declare`, `fn::mail_dns_sync` | `rua=` du DMARC, TXT `_smtp._tls`, `_mta-sts` et `CNAME mta-sts` (si certificat, §5.4) ; paramètre `mta_sts_hosts` (domaines dont le nœud a le certificat) | `DkimProvisioner` |
| `fn::mail_submission_begin`, `fn::mail_submission_origin` | origine `report` ; `require_tls`, `tls_required_no` | contrat public (inchangé pour les modules), dépôt, transferts, Sieve, rapports |
| `fn::mail_queue_claim`, `fn::mail_queue_complete`, `fn::mail_queue_fail` | `require_tls`, `tls_required_no` rendus ; `last_result.tls.policy` | worker d'envoi |
| `fn::mail_settings_set`, `fn::mail_settings_get` | réglages du §9.2 | administration |

**Contrats publics modifiés** : `fn::mail_submission_begin` reste compatible pour les modules
(champs nouveaux facultatifs, origine `report` réservée à la session système et au compte de
service) ; `mail.submission.*` inchangés (aucun événement pour l'origine `report`, comme `dsn`) ;
`fn::mail_recipient_resolve` est interne au courrier. Aucun appelant hors de `lyxal_mail` et de
`lyxal-groupware` (vérifié par recherche dans le dépôt au début de chaque sous-lot).

### 11.4. Types Rust

`lyxal_mail::models::report` (`#[derive(SurrealValue)]`, wrappers `store.call_fn` d'une ligne) :
`ReportOpenParams` / `ReportOpenResult`, `ReportRowsParams` / `ReportRowsResult`,
`ReportCloseParams` / `ReportCloseResult`, `ReportListParams` / `ReportPage`, `ReportGetParams` /
`ReportDetail`, `ReportSummaryParams` / `ReportSummary`, `ReportPurgeParams` /
`ReportPurgeResult`, `TallyFlushParams` / `TallyFlushResult`, `ReportDueParams` / `ReportDue`,
`ReportRowsReadParams` / `ReportRowsPage`, `ReportSentParams` / `ReportSentResult` ;
`lyxal_mail::models::sts` : `StsPolicyGetParams` / `StsPolicies`, `StsPolicyStoreParams` /
`StsPolicyStoreResult`, `StsDueParams` / `StsDue`, `StsServeParams` / `StsServed`. Réécrits :
`RecipientTarget.kind` (`Report`), `SubmissionOrigin::Report`, `SubmissionBeginParams.require_tls`
et `.tls_required_no`, `ClaimedRecipient.require_tls`, `TargetTls::{Verified, Dane}`,
`LastResultTls.policy`.

Modules Rust : `lyxal_mail::report::{ingest, ledger, compose, send}`, `lyxal_mail::tls_policy::{sts,
dane, choice, failure}`, `lyxal_mail::auth::arc::{verify, seal}`, `lyxal_mail::dns` (lectures
validées) ; `lyxal_mail_proto::report::{dmarc, tlsrpt, gzip}`, `lyxal_mail_proto::tls_policy`.
Aucun `panic!`, aucun `unsafe`, aucun `raw_query()` ; erreurs propagées par `Result`.

### 11.5. Codes d'erreur nouveaux (master data, thème nouveau `error/rapports/`, fr / en)

| Code | Sens | À réessayer |
| :--- | :--- | :-: |
| `MAIL_REPORT_ADDRESS_CONFLICT` | partie locale de rapport déjà portée par une adresse ou un alias, ou l'inverse | non |
| `MAIL_REPORT_INVALID` | rapport hors bornes ou incohérent (domaine, période, lignes) | non |
| `MAIL_REPORT_NOT_FOUND` | rapport ou travail d'envoi absent, ou rapport déjà clos | non |
| `MAIL_REPORT_LIMIT_REACHED` | rapports du domaine pour la journée atteints | non |
| `MAIL_REPORT_RANGE_INVALID` | période de consultation de plus de 90 jours ou inversée | non |
| `MAIL_STS_POLICY_INVALID` | politique MTA-STS hors bornes (motifs, `max_age`, mode) | non |
| `MAIL_STS_NOT_PUBLISHED` | domaine sans politique servie (inconnu, inactif, mode `none`) | non |
| `MAIL_REPORT_SENDER_INVALID` | `[reports] from` absent des `module_senders` d'un domaine actif | non |

Codes réutilisés : `MAIL_INVALID_PARAMETERS`, `MAIL_PERMISSION_DENIED`, `MAIL_WRITE_FORBIDDEN`,
`MAIL_DOMAIN_NOT_FOUND`, `MAIL_DOMAIN_DISABLED`, `MAIL_MODULE_SENDER_CONFLICT`,
`MAIL_SEND_LIMIT_EXCEEDED`. 75 → 83 codes `MAIL_*`. Les échecs de transport (MTA-STS, DANE,
`REQUIRETLS`) ne sont pas des codes `MAIL_*` : ce sont des réponses et des avis SMTP (codes
étendus de la RFC 3463 et de la RFC 8689).

### 11.6. Besoins signalés au CTO

* **Cryptographie** : extension DANE de `lyxal_crypto` (§9.4, Q3) ; ARC sans primitive nouvelle
  (Q4) ; autorité d'essai réservée aux essais (Q5).
* **Core** : aucun nouveau.
* **Dépendances** : `lyxal_outbound` dans `lyxal_mail` ; `rustls-webpki` direct dans
  `lyxal_crypto` (Q3) ; `crc-fast` dans `lyxal_mail_proto` (déjà dans l'arbre).
* **Autre module** : TLSA dans `lyxal_infra`, plus tard (Q14).

---

## 12. Données (SurrealQL)

### 12.1. Tables nouvelles (`schema/23_` à `schema/28_`)

| Table | Clé | Contenu | Permissions | Index | Conservation |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `mail_report` | `mail_report:r<UUID v7>` | `tenant`, `domain` (`record<mail_domain>`), `kind`, `reporter { org_name (256), contact (254), report_id (256) }`, `period { begin, end }`, `day` (`VALUE` : jour UTC du début), `policy` (objet fermé : DMARC `p`, `sp`, `pct`, `adkim`, `aspf` ; TLS-RPT : rien), `authenticated`, `state` (`open`, `closed`), `messages`, `failures`, `rows`, `received_at`, `closed_at` | lecture : organisation du domaine et `mail.report.read` (règle de lecture par fiche du lot 4) ; écriture : session système, compte de service | unique `(domain, kind, reporter_key, report_id)` ; `(domain, day)` ; `(state, received_at)` | 180 jours (Q11) |
| `mail_report_row` | `mail_report_row:⟨<clé du rapport>_<10^6 + rang>⟩` | `report`, `tenant`, `domain`, `day`, `kind` ; DMARC : `source_ip`, `count`, `disposition`, `dkim`, `spf`, `header_from`, `envelope_from`, `auth` (5 DKIM, 1 SPF) ; TLS-RPT : `policy_type`, `policy_domain`, `mx_host`, `success`, `failure`, `details` (1 000 au plus : `result_type`, `sending_ip`, `receiving_mx`, `receiving_ip`, `count`) | comme `mail_report` | `(domain, day)` ; `(domain, source_ip)` | avec son rapport |
| `mail_sts_policy` | `mail_sts_policy:⟨<domaine en minuscules>⟩` | `txt_id`, `mode`, `mx` (32), `max_age`, `fetched_at`, `expires_at`, `last_error { kind, at }`, `failures` | session système, compte de service seulement (cache de l'installation, sans organisation) | `expires_at` | jusqu'à 7 jours après expiration |
| `mail_report_tally` | `mail_report_tally:⟨<type>_<jour>_<empreinte BLAKE3 de la clé>⟩` | `kind`, `day`, `domain` (domaine **extérieur**, texte), `key` (objet de la clé du §7.1 ou §7.2), `count` | compte de service, session système | `(kind, day, domain)` | 7 jours après l'envoi |
| `mail_report_job` | `mail_report_job:⟨<type>_<jour>_<domaine>⟩` | `kind`, `day`, `domain`, `policy` (dernière vue), `state` (`pending`, `sent`, `skipped`, `failed`), `attempts`, `destinations` (2), `submission`, dates | idem | `(state, day)` | 30 jours |
| `mail_report_batch` | `mail_report_batch:⟨<identifiant du lot>⟩` | `node`, `at` | idem | — | 2 jours |

Les adresses IP des tiers ne sont rangées que dans `mail_report_row` (rapports reçus : données
envoyées par les fournisseurs sur notre domaine) et `mail_report_tally` (rapports à émettre), avec
les conservations ci-dessus.

### 12.2. Champs nouveaux

* `mail_domain` : `dmarc_report_local`, `tls_report_local` (`option<string>`, défauts au §6.1),
  `mta_sts { mode, max_age }`.
* `mail_settings` (installation, plafond des organisations quand c'est un réglage d'organisation) :
  `report_retention_days` (180, de 30 à 400), `reports_per_domain_per_day` (500),
  `report_messages_per_day` (5 000, installation), `arc_trusted_sealers` (0 à 50 domaines,
  installation).
* `mail_submission` : `origin` += `report` ; `require_tls` (utilisé) ; `tls_required_no`.
* `mail_queue_recipient` : `origin` += `report` ; `last_result.tls.policy` (`none`, `sts`,
  `tlsa`).

### 12.3. Gardes, événements

* Gardes (`events/mail_guards.surql`) : `mail_report` et `mail_report_row` en écriture réservée ;
  `state` qui ne revient jamais à `open` ; `kind`, `domain`, `tenant` `READONLY`.
* Événement nouveau `mail.report.received` (à la clôture) : `{ tenant, domain (identifiant),
  report (identifiant), kind, messages, failures, authenticated, at }` — ni IP, ni émetteur, ni
  nom de domaine. Publié par `fn::event_publish`, résultat vérifié (`THROW` annule la clôture).
* Permission nouvelle `mail.report.read` (seed `seeds/mail_auth.surql`, rejouable), donnée au
  rôle d'administrateur de l'organisation comme `mail.domain.manage` (Q15).

---

## 13. Possibilités SurrealDB évaluées

Checklist §13 des standards. Mesures faites pour ce plan sur le binaire `surreal` 3.3.4 (`surreal
start memory`, serveur par HTTP, session racine, machine de 4 cœurs partagés, 5 décembre 2026 ;
chaque requête paie environ 40 ms d'aller-retour et d'authentification, retirés des coûts par
opération mesurés dans une boucle `FOR` d'une seule requête) ; base presque vide : une base de
Lyxal OS coûte plus cher par écriture (constat du lot 6 : `DELETE` proportionnel au nombre de
tables).

| Fonction de SurrealDB 3.3.4 | Décision |
| :--- | :--- |
| Vue calculée (`DEFINE TABLE … AS SELECT … GROUP BY`) pour les comptes des rapports à émettre | **non retenue** (mesurée) : `CREATE` d'une ligne 0,046 ms, avec la vue 0,084 ms — coût acceptable — mais **2,3 % des `CREATE` refusés pour conflit** avec 20 écrivains sur un même groupe (1 000 essais) : un refus ferait échouer une remise. Registre par nœud (§7.3) à la place |
| `UPSERT … SET n += 1` par message | **non retenu** (mesuré) : 0,105 ms par message, mais **4,7 %** refusés pour conflit avec 20 écrivains sur une même clé (p50 155 ms, p95 240 ms par la requête HTTP) ; écriture par lots d'un nœud : 500 clés en 101 ms (0,2 ms par clé), une transaction par minute |
| Vue calculée pour le résumé des rapports **reçus** (`fn::mail_report_summary`) | **à mesurer au 7a** : un seul écrivain par rapport (pas de clé chaude), mais permissions d'une vue et coût de `mail_report_row` (100 000 lignes) à vérifier ; repli : comptes `messages` et `failures` tenus par `fn::mail_report_close` et lecture par l'index `(domain, day)` |
| Index unique composé (idempotence d'un rapport) | **utilisé** : `(domain, kind, reporter_key, report_id)` |
| Identifiants composés lisibles (`⟨<type>_<jour>_<…>⟩`) | **utilisés** pour les comptes, les travaux et les lots : écriture et lecture directes par identifiant, plages par jour |
| Champ calculé (`VALUE`) | **utilisé** : `day` de `mail_report` et `mail_report_row` |
| Tables de relation (`TYPE RELATION`) rapport → lignes | **non retenues** : lien `record<mail_report>` et index ; aucun parcours de graphe |
| Recherche plein texte, `HNSW` | **non retenus** : rien à chercher en texte libre dans les rapports |
| `LIVE SELECT` (cache MTA-STS des nœuds) | **non retenu** : cache mémoire de 5 minutes ; une politique change rarement et la RFC tolère un cache plus long |
| `CHANGEFEED` / `SHOW CHANGES` | **non retenu** : aucun historique demandé ; rapports immuables une fois clos |
| Séquences (`DEFINE SEQUENCE`) | **non retenues** : identifiants UUID v7 et rangs calculés par le lot |
| Index `COUNT` | **non retenu** : limite quotidienne d'un domaine lue par l'index `(domain, day)` (500 au plus) |
| Événements (`DEFINE EVENT`) | **utilisés** : gardes et `mail.report.received` |
| Permissions par table, règle de lecture par fiche | **utilisées** (§12.1) ; écritures réservées vérifiées sous une identité non autorisée (`MAIL_WRITE_FORBIDDEN`) |
| `DEFINE ACCESS` | **non retenu** : sessions existantes |
| Transactions | **utilisées** : lot de comptes + identifiant de lot ; clôture d'un rapport + événement |
| `FLEXIBLE` / objets imbriqués | **objets fermés** (politique, résultats d'authentification, détails d'échec bornés) ; aucun `FLEXIBLE` : les formats sont connus |

Mesure reprise au 7a et au 7c **dans une base de Lyxal OS complète** (tables du courrier
installées) : écriture d'un lot de 500 comptes, inscription de 500 lignes de rapport, résumé de
90 jours sur 100 000 lignes.

---

## 14. Hôte `lyxal-groupware`, tâches, sondes, mesures

### 14.1. Configuration

| Section | Réglages |
| :--- | :--- |
| `[reports]` | `enabled` (`false` : ni collecte ni envoi), `organization`, `contact`, `from` (adresse d'un domaine actif, partie locale dans `module_senders`), bornes du §6.4 |
| `[mta_sts]` | `enabled` (`false`), `bind`, `host` (nom public de l'écoute, cible des `CNAME`), `proxy_networks` |
| `[dns]` | `dnssec` (`off` ; `trust_ad` : Q2), `trusted_ad_servers` (vide : boucle locale exigée) |
| `[outbound]` | `mta_sts` (`true`), `dane` (`true` si `dnssec = "trust_ad"`), `sts_fetch_timeout_seconds` (30) |

### 14.2. Tâches et worker

| Nom | Sorte | Fréquence | Rôle |
| :--- | :--- | :--- | :--- |
| `mail.sts_refresh` | tâche `handler` | toutes les heures | §5.1 |
| `mail.report_send` | tâche `handler` | toutes les heures | §7.4 |
| `lyxal_mail:mail.report_ledger` | worker supervisé (`Required` si `[reports] enabled`) | chaque minute, et à l'arrêt | §7.3 |
| `mail.maintenance` (existante) | tâche | inchangée | purges du §12.1 |
| `mail.dkim_provision` (existante) | tâche | inchangée | déclarations DNS du §5.4 et du §6.1 |

### 14.3. Sondes (« dégradé », sans nom de domaine ni adresse)

DNSSEC demandé mais la sonde AD échoue (DANE suspendu) ; travail d'envoi de rapport en retard de
plus de 24 heures ; écriture du registre en échec depuis plus de 5 minutes ou entrées perdues ;
domaine en `mta_sts` `testing` ou `enforce` sans certificat pour `mta-sts.<domaine>` sur ce nœud.

### 14.4. Mesures (`/metrics`, sans adresse ni domaine)

Politiques MTA-STS : lues, servies depuis le cache, échecs par type, refusées ; connexions par
politique (`none`, `sts_testing`, `sts_enforce`, `dane`) et par issue ; échecs TLS par type
TLS-RPT ; destinataires retenus faute de TLS conforme ; DNSSEC : réponses sécurisées, non
sécurisées, en échec ; rapports reçus par type et issue (rangés, doublons, rejetés par motif,
limités) ; comptes du registre, lots écrits, entrées perdues ; rapports émis (envoyés, ignorés,
en échec) ; ARC : chaînes `pass`, `fail`, `none`, dérogations, sceaux posés ; `REQUIRETLS` :
acceptés, refusés, échecs d'envoi ; `TLS-Required: No` honorés.

### 14.5. Journal

Une ligne par décision de politique (domaine par son empreinte de 12 caractères, politique,
issue) ; une par rapport reçu (identifiant, type, nombre de lignes, issue) ; une par rapport émis
(travail, issue). Ni adresse IP de tiers, ni adresse de courrier, ni contenu.

---

## 15. Essais, objectifs, estimation

### 15.1. Banc SurrealQL (`scripts/ci/test_lyxal_modules.py`)

`tests/rapports.test.surql` (ouverture, lignes, clôture, doublon, limite quotidienne, période
invalide, isolement des organisations, lecture refusée sans `mail.report.read`, écritures
refusées sous un membre → `MAIL_WRITE_FORBIDDEN`, événement sans donnée personnelle, purge) ;
`tests/sts.test.surql` (cache, échec noté sans perte de la politique, expiration, politique
servie, mode `none`) ; `tests/comptes_rapports.test.surql` (lot rejoué sans double compte,
travaux dus, lecture paginée, état final) ; ajouts à `dns.test.surql` (`rua`, `_smtp._tls`,
`_mta-sts` avec et sans certificat), `envoi.test.surql` et `file.test.surql` (origine `report`,
`require_tls`, `tls_required_no`), `adresses.test.surql` (conflits des parties locales). Chaque
fonction publique appelée.

### 15.2. Essais Rust

* `lyxal_mail_proto` : rapports des RFC (exemples de la RFC 7489 annexe C et de la RFC 8460,
  à relire), rapports réels anonymisés de Mox (MIT) s'il en contient, aller-retour écriture →
  lecture, bornes (bombe de décompression, XML trop profond, 100 001 lignes) ; cibles de
  fuzzing `report_dmarc`, `report_tlsrpt`, `sts_policy`.
* `lyxal_mail` : `tests/it/reports.rs` (rapport reçu de bout en bout au port 25, gzip et ZIP,
  doublon, rapport d'un expéditeur non authentifié, antivirus) ; `tests/it/mta_sts.rs` (faux
  serveur de politique par `OutboundClient::for_local_tests`, faux MX TLS : `enforce` accepté,
  certificat faux refusé sans repli en clair, MX hors motif écarté, `testing` qui se replie,
  politique en cache gardée quand le serveur de politique tombe, redirection refusée) ;
  `tests/it/report_send.rs` (registre, lot rejoué, rapport composé, envoyé par le faux MX et
  relu par notre lecteur ; `POST` vers un faux serveur HTTPS) ; `tests/it/arc.rs` (chaîne
  reçue vérifiée, chaîne cassée, sceau posé sur un transfert et vérifié par notre vérificateur
  et par l'oracle `mail-auth` hors workspace) ; `tests/it/dane.rs` (faux résolveur qui pose AD,
  TLSA DANE-EE et DANE-TA, zone non signée, réponse `Bogus`) ; `tests/it/requiretls.rs`.
* `lyxal-groupware` : écoute `[mta_sts]` (SNI, `Host`, `404`), réglages, sonde DNSSEC.

**Difficulté d'essai** (déjà relevée au lot 6) : le mode `WebPki` n'accepte que les autorités de
`webpki-roots` ; une autorité d'essai ne peut donc pas prouver le **succès** d'un envoi MTA-STS.
Proposition Q5 : une fonctionnalité Cargo `test-trust-anchors` de `lyxal_crypto`, activée
**seulement** dans les `dev-dependencies`, qui ajoute `TlsServerVerification::WebPkiWithAnchors`
(autorités fournies) ; jamais compilée dans un hôte (contrôle ajouté à
`check_crypto_dependencies.py`).

### 15.3. Conformité (hors CI jusqu'au lot 21, P10)

Cas de Mox (`mtasts`, `dane`, `tlsrpt`, `dmarcrpt`) transposés ; suite d'essai ARC publique si sa
licence le permet ; oracle `mail-auth` (ARC) ; essais réels (P11, P12) : rapports de Gmail,
Outlook.com et Yahoo reçus et lus, envoi vers un domaine en MTA-STS `enforce` et un domaine DANE,
outils publics de contrôle MTA-STS et DANE, politique de nos domaines vue de l'extérieur.

### 15.4. Objectifs (mesurés aux sous-lots, machine de référence)

| Mesure | Objectif |
| :--- | :--- |
| Surcoût d'un envoi quand la politique MTA-STS est en cache | ≤ 1 ms (lecture TXT servie par le cache du résolveur) |
| Construction d'une configuration TLS DANE | ≤ 100 µs |
| Collecte DMARC à la réception | ≤ 20 µs par message (mémoire), aucun accès à la base |
| Écriture d'un lot de 500 comptes dans une base de Lyxal OS | ≤ 250 ms |
| Lecture d'un rapport DMARC de 10 000 lignes (gzip) et inscription | ≤ 3 s, mémoire ≤ 64 Mio |
| Composition d'un rapport de 10 000 lignes | ≤ 2 s |

### 15.5. Estimation

| Sous-lot | Lignes (Rust + SurrealQL, essais compris) | Taille |
| :- | -: | :-: |
| 7a | 4 500 | M |
| 7b | 4 000 | M |
| 7c | 3 500 | M |
| 7d | 2 500 | S |
| 7e | 3 000 (dont `lyxal_crypto` 1 200) | M |
| 7f | 1 500 | S |
| **Total** | **≈ 19 000** | **XL** (X1) |

---

## 16. Risques, références à corriger, ce qui n'a pas pu être vérifié

### 16.1. Risques

| Risque | Effet | Parade |
| :--- | :--- | :--- |
| Politique MTA-STS `enforce` d'un destinataire dont les certificats sont mal faits | courrier retenu puis rendu | règle de la RFC (aucun repli) ; TLS-RPT envoyé au domaine ; mesure et journal ; `TLS-Required: No` pour les dépôts authentifiés (Q13) |
| Premier contact sans politique en cache (confiance au premier usage) | un attaquant qui bloque la première lecture empêche la protection | limite connue de MTA-STS ; DANE la comble (7e) ; cache partagé par tous les nœuds (Q16) |
| Résolveur qui ne valide pas DNSSEC alors qu'on le croit | DANE jamais appliqué, ou faux sentiment de sécurité | résolveur en boucle locale exigé ; sonde AD (§9.2) |
| Vérificateur DANE sur mesure (P6 f) | certificat accepté à tort | écrit dans `lyxal_crypto` seul, essais de poignée de main réels, cas de Mox, relecture extérieure demandée (comme le chiffrement en flux) |
| Flot de rapports reçus (ou rapports forgés) | base remplie | bornes du §6.4, limite par domaine et par jour, marque `authenticated`, aucune action automatique |
| Données personnelles dans les rapports (adresses IP de serveurs) | exposition | droit `mail.report.read`, conservation (Q11), jamais dans les événements ni le journal, aucun rapport d'échec (`ruf`) |
| Rapports émis rejetés ou classés indésirables | perte d'utilité | signés DKIM, adresse `module_senders`, débit borné |
| ARC peu utilisé, statut incertain à l'IETF (le README de `mail-auth` le disait « en voie de classement historique », non revérifié) | travail de faible rendement | sous-lot court (aucune primitive nouvelle), dérogation fermée par défaut (Q12) ; retirable seul |
| Certificats de `mta-sts.<domaine>` à fournir à la main jusqu'au lot 13 | publication MTA-STS peu utilisée avant ACME | mode `none` par défaut, sonde quand un certificat manque |
| Taille XL | délai | six PR fusionnables seules ; 7d et 7f retirables |

### 16.2. Références à corriger (signalées, non modifiées par ce plan)

* `crates/lyxal_crypto/ROADMAP.md` §1 : « vérificateur de certificat pour DANE **et MTA-STS**
  (P6 f) » — MTA-STS n'a besoin d'aucun vérificateur nouveau (X3) ; à corriger avec 7e.
* `crates/lyxal_mail/ROADMAP.md`, ligne du lot 7 : `REQUIRETLS` manquait (présent dans la
  feuille de route de `lyxal_mail_proto` et au programme) ; corrigé avec 7a.
* Programme §6 : `hickory-resolver` « avec DNSSEC » — aucune fonctionnalité DNSSEC n'est activée
  aujourd'hui (décision S3) ; la décision Q2 tranchera.

### 16.3. Ce qui n'a pas pu être vérifié

* **Texte des RFC** (pas d'accès au réseau) : 8461 (taille et durée maximales d'une politique,
  plusieurs TXT, priorité de DANE, `Content-Type`, refus des redirections), 8460 (liste exacte
  des types d'échec, forme du JSON, nom et sujet du courrier, `TLS-Report-Domain`), 7489 §7.1 et
  §7.2 (vérification des destinations extérieures, nom de la pièce, sujet, `!` de taille, `ri`),
  8617 (règles de `cv=`, algorithmes permis, scellement d'une chaîne en échec, contenu de l'AAR),
  7672 et 7671 (nom de base TLSA, usages 0 et 1, dates de DANE-EE et DANE-TA, TLSA
  inutilisables), 8689 (annonce de `REQUIRETLS`, codes de refus et d'échec, avis), 6840 §5.7 (bit
  AD). Chaque règle marquée « à relire » est relue dans la RFC au début de son sous-lot ; un écart
  est écrit dans le plan avant tout code.
* **Sources Stalwart et Mox** : non relues (§3.1) ; tailles des dossiers `outbound/{mta_sts,dane}`
  et `reporting/` à mesurer ; lecture XML de `smtp-report` (propre ou `quick-xml`) inconnue.
* **Mox** exige-t-il un résolveur qui valide DNSSEC pour DANE (affirmation de mémoire) ?
* **Licence de la suite d'essai ARC** de ValiMail.
* **`hickory`** : comportement réel du bit AD dans les réponses mises en cache et par TCP (lu
  dans le code, non essayé) ; coût d'un client `hickory-net` séparé.
* **Scaleway** : signature DNSSEC des zones et type TLSA (pour Q14).
* **Usage réel** : part des domaines qui publient MTA-STS, DANE, TLS-RPT ; comportement de Gmail
  et Outlook.com envers nos rapports.

---

## 17. Points soumis au CTO

| # | Question (en clair) | Recommandation |
| :-: | :--- | :--- |
| **Q1** | **Découpage** : six demandes de fusion dans l'ordre « rapports reçus, MTA-STS, rapports émis, ARC, DANE, `REQUIRETLS` » ? Le lot est plus gros que prévu (XL au lieu de L). | **Oui**. Les rapports reçus d'abord (aucun risque, utiles tout de suite) ; DANE après vos décisions Q2 et Q3 ; ARC et `REQUIRETLS` retirables seuls si le temps manque. |
| **Q2** | **Comment savoir qu'une réponse DNS est authentique (DNSSEC) ?** DANE n'a de sens qu'avec des réponses DNS signées et vérifiées. (A) renoncer à DANE ; (B) demander à l'exploitant d'installer sur la machine un petit résolveur DNS qui vérifie (Unbound), et croire son verdict ; (C) faire la vérification nous-mêmes par la bibliothèque DNS, ce qui met de la cryptographie hors de `lyxal_crypto`. | **B**, désactivé par défaut et réservé à un résolveur sur la même machine ; une sonde signale tout résolveur qui ne vérifie pas. C'est ce que font Postfix et Mox. |
| **Q3** | **Nouveau contrôle de certificat dans `lyxal_crypto`** pour DANE : comparer le certificat du serveur destinataire à ce que son DNS signé publie (API §9.4), écrit pour Lyxal depuis les normes et sur le modèle de Mox (MIT), et `rustls-webpki` (déjà présent) en dépendance directe. | **Oui**, dans une demande de fusion à part de `lyxal_crypto`, avec relecture extérieure si possible. Aucune ligne avant votre accord. |
| **Q4** | **ARC sans primitive nouvelle** : les fonctions DKIM déjà validées suffisent pour signer et vérifier les sceaux ARC ; `lyxal_crypto` ne reçoit que des essais et une phrase du contrat. | **Oui** : la décision P6 e est tenue sans nouvelle surface cryptographique. |
| **Q5** | **Autorité de certification d'essai** : pour prouver en test qu'un envoi protégé réussit, il faut faire confiance à une autorité inventée ; ajouter cette possibilité à `lyxal_crypto`, mais compilée **uniquement** dans les essais (jamais dans un serveur, contrôle automatique) ? | **Oui** : sans elle, seuls les refus sont essayés, pas les succès. |
| **Q6** | **Qui publie notre politique MTA-STS** (une petite page web `https://mta-sts.<domaine>/…`) : `lyxal-groupware` (sur une écoute HTTPS dédiée, une seule page) ou `lyxal-server` ? Les certificats de `mta-sts.<domaine>` sont fournis par l'exploitant jusqu'au lot 13 (certificats automatiques). | **`lyxal-groupware`** : le courrier reste dans son hôte, `lyxal-server` ne connaît pas le courrier (licence et isolement). |
| **Q7** | **MTA-STS de nos domaines** : activé automatiquement ou par l'administrateur, domaine par domaine ? | **Par l'administrateur** : « aucune » par défaut, puis « essai », puis « exigé » après lecture des rapports TLS ; jamais de passage automatique (une erreur bloquerait le courrier entrant). |
| **Q8** | **Adresses de rapport** : réserver dans chaque domaine deux adresses (`dmarc-reports@`, `tls-reports@`) dont les messages sont lus et rangés en données, **sans** les déposer dans une boîte (des centaines par jour). | **Oui** ; noms modifiables par domaine ; conflit refusé avec une adresse existante. |
| **Q9** | **Rapports que nous émettons** : au nom de l'installation (pas de chaque organisation), DMARC agrégés et TLS-RPT seulement ; **aucun rapport d'échec détaillé** (il contiendrait des extraits de messages de tiers). | **Oui**, désactivé tant que l'exploitant n'a pas rempli `[reports]` (nom, contact, adresse d'envoi). |
| **Q10** | **TLS-RPT par HTTPS** : certains domaines demandent leurs rapports TLS par une adresse web plutôt que par courrier. Le faire (par `lyxal_outbound`, contrôles anti-détournement compris) ? | **Oui** ; une écriture d'issue inconnue n'est jamais rejouée (règle de `lyxal_outbound`). |
| **Q11** | **Conservation** : rapports reçus 180 jours (réglable de 30 à 400) ; comptes des rapports émis effacés 7 jours après l'envoi ; une panne de nœud peut perdre au plus une minute de comptes (statistiques seulement). | **Oui**. |
| **Q12** | **Usage d'ARC** : vérifier et noter les sceaux reçus, sceller nos transferts ; **ne faire confiance** au sceau d'un tiers (pour accepter un message qui échoue DMARC) que pour une liste de transmetteurs de confiance, **vide par défaut**. | **Oui**. |
| **Q13** | **`TLS-Required: No`** (un expéditeur demande que son message passe même si le TLS du destinataire est cassé) : l'honorer seulement pour nos utilisateurs authentifiés, jamais pour un message seulement transféré. | **Oui** ; compté. |
| **Q14** | **DANE pour nos propres serveurs** (publier nos certificats dans un DNS signé) : à faire plus tard, avec les certificats automatiques (lot 13) et l'ajout du type TLSA et de DNSSEC dans `lyxal_infra`. | **Reporter** ; inscrit dans les feuilles de route de `lyxal_mail` et `lyxal_infra`. |
| **Q15** | **Droit de lire les rapports** : nouveau droit `mail.report.read` (donné aux administrateurs, attribuable à un analyste sécurité sans le droit de gérer les domaines) ? | **Oui**. |
| **Q16** | **Cache des politiques MTA-STS** : partagé en base par tous les nœuds (une politique lue par un nœud protège tous les autres), plus un cache mémoire de 5 minutes. | **Oui**. |

**Décisions du CTO du 2026-12-05** (recommandations retenues, une par question) :

| # | Décision |
| :-: | :--- |
| **W1** | (Q1) Six demandes de fusion dans l'ordre 7a, 7b, 7c, 7d, 7e, 7f ; 7d dès 7a fusionné ; 7e après W2 et W3 ; ARC et `REQUIRETLS` retirables seuls. |
| **W2** | (Q2) DNSSEC par un résolveur local qui valide (voie B), désactivé par défaut, réservé à un résolveur sur la même machine ; sonde pour tout résolveur qui ne valide pas. |
| **W3** | (Q3) Vérificateur TLSA dans `lyxal_crypto` (API §9.4), dans une demande de fusion à part, écrit pour Lyxal depuis les RFC et Mox ; `rustls-webpki` en dépendance directe. |
| **W4** | (Q4) ARC sans primitive nouvelle : primitives DKIM existantes, essais et une phrase du contrat de `lyxal_crypto`. |
| **W5** | (Q5) Autorité de certification d'essai dans `lyxal_crypto`, compilée dans les seuls essais (contrôle automatique). |
| **W6** | (Q6) Politique MTA-STS de nos domaines servie par `lyxal-groupware` (écoute HTTPS dédiée, une page). |
| **W7** | (Q7) MTA-STS de nos domaines activé par l'administrateur, domaine par domaine (`none`, puis `testing`, puis `enforce`), jamais automatiquement. |
| **W8** | (Q8) Deux adresses de rapport réservées par domaine (`dmarc-reports`, `tls-reports`, modifiables), lues et rangées en données, jamais déposées en boîte ; conflit refusé. |
| **W9** | (Q9) Rapports émis au nom de l'installation, DMARC agrégés et TLS-RPT seulement, aucun rapport d'échec détaillé ; désactivés tant que `[reports]` n'est pas rempli. |
| **W10** | (Q10) TLS-RPT envoyé aussi en HTTPS par `lyxal_outbound` ; écriture d'issue inconnue jamais rejouée. |
| **W11** | (Q11) Rapports reçus gardés 180 jours (30 à 400) ; comptes des rapports émis effacés 7 jours après l'envoi ; une minute de comptes au plus perdue par panne de nœud. |
| **W12** | (Q12) ARC vérifié et noté, transferts scellés ; confiance au sceau d'un tiers pour une liste de transmetteurs vide par défaut. |
| **W13** | (Q13) `TLS-Required: No` honoré pour les seuls utilisateurs authentifiés, jamais pour un message transféré ; compté. |
| **W14** | (Q14) DANE de nos propres serveurs reporté (lot 13, TLSA et DNSSEC dans `lyxal_infra`) ; inscrit aux feuilles de route. |
| **W15** | (Q15) Droit nouveau `mail.report.read`, donné aux administrateurs de l'organisation, attribuable seul. |
| **W16** | (Q16) Cache des politiques MTA-STS en base, partagé par les nœuds, plus un cache mémoire de 5 minutes. |

### 17.1. Décisions prises en cours d'exécution

**Sous-lot 7a (rapports reçus).** Validées par le CTO le 2026-12-05 ; aucune ne touche `lyxal_crypto`,
le Core ou un autre module.

*Données et fonctions SurrealQL*

1. **Idempotence** : `mail_report.report_key`, empreinte BLAKE3 (`crypto::blake3` de SurrealDB)
   du domaine, de la sorte, du nom de l'émetteur en minuscules et de l'identifiant du rapport,
   sous un index unique, au lieu de l'index composé `(domain, kind, reporter_key, report_id)` du
   §12.1 (une seule clé, comparée en un accès ; fonction interne `fn::mail_report_key`).
2. **Lecture reprise** : un rapport resté `open` (lecture interrompue, `451` puis nouvel essai)
   est rendu `open` à la réouverture ; les lignes ont des identifiants déterministes (rang) et sont
   écrites par `INSERT IGNORE` ; `fn::mail_report_rows` prend un paramètre `offset` (rang de la
   première ligne, au plus le nombre déjà écrit, sinon `MAIL_REPORT_INVALID`).
3. **Clôture** : `fn::mail_report_close` exige toutes les lignes annoncées (`rows_expected`) et
   recalcule `messages` et `failures` depuis les lignes (aucun total reçu de Rust).
4. **Limite quotidienne** : rendue comme l'état `limited` de `fn::mail_report_open` (jamais une
   erreur : le message est accepté en `250` et compté) ; le code `MAIL_REPORT_LIMIT_REACHED` du
   §11.5 n'est donc pas créé. Le compte porte sur les rapports reçus (`received_at`) depuis le
   début du jour UTC. 7a crée quatre codes (`MAIL_REPORT_ADDRESS_CONFLICT`, `_INVALID`,
   `_NOT_FOUND`, `_RANGE_INVALID`) ; les codes MTA-STS et d'envoi restent aux sous-lots 7b et 7c.
5. **Champs des lignes** : `messages` au lieu de `count` (même nom que le total du rapport),
   `rank` (rang, indexé avec le rapport) et `failures` (échecs DMARC ou TLS de la ligne, sommés
   à la clôture).
6. **Consultation** : `fn::mail_report_list` ne montre que les rapports clos, période de
   400 jours au plus ; `fn::mail_report_summary` reste à 90 jours ; `reports` d'une source en
   échec compte les rapports distincts. Un rapport encore ouvert est introuvable
   (`MAIL_REPORT_NOT_FOUND`).
7. **Réglages** : `report_retention_days` est un réglage de l'installation seulement (refus
   `installation_only` à l'organisation) ; `reports_per_domain_per_day` est réglable par
   l'organisation, plafonné par l'installation.
8. **Parties locales** : `dmarc_report_local` et `tls_report_local` sont `string` avec `DEFAULT`
   (`dmarc-reports`, `tls-reports`) au lieu de `option<string>` (aucune absence à traiter).
9. **Droits** : action `report` de `fn::mail_can` (droit `mail.report.read`) ; la permission de
   lecture de `mail_domain` l'admet aussi, pour qu'un lecteur des rapports sans
   `mail.domain.manage` voie le domaine de ses rapports.
10. **Gardes** : les mises à jour d'une ligne sont arrêtées par ses champs `READONLY` avant la
    garde ; la branche de la garde reste en défense en profondeur.
11. **Publication DNS** : `fn::mail__dns_records` prend l'objet du domaine (parties locales
    comprises) ; fonction interne `fn::mail__dns_report_records`.

*Rust, hôte*

12. **Lecture** (`lyxal_mail_proto::report`) : XML par `quick-xml`, JSON par `serde_json` (MIT ou
    Apache-2.0, déjà dans l'arbre) au lieu de `crc-fast` (§11.6) : CRC-32 de gzip écrit en
    local (20 lignes, essai sur la valeur de référence), DEFLATE et ZIP repris de `extract` (lot
    9c) ; types `application/x-zip-compressed` et `application/tlsrpt+zip` acceptés en plus ;
    bornes supplémentaires de texte (`max_text_bytes`) et d'imbrication ; une seule entrée d'un
    ZIP lue.
13. **Mise en forme** avant l'appel : 5 résultats DKIM, 1 SPF et 32 MX au plus par ligne gardés,
    noms coupés à 255 caractères (vide : absent), contact de plus de 254 caractères retiré, nom
    d'émetteur TLS absent écrit `unspecified`, `pct` au-delà de 100 retiré.
14. **Authentifié** : `authenticated` vaut le verdict DMARC `pass` du message porteur.
15. **Domaine du rapport** : le domaine de la politique doit être celui de l'adresse ou un de ses
    sous-domaines (TLS : toutes les politiques), sinon écarté `foreign_domain`.
16. **Réponse SMTP** : rapport illisible, étranger, en double ou au-delà de la limite : `250`,
    compté (`report_discarded_<motif>`, `report_duplicate`, `report_limited`) ; seule une panne
    de la base rend `451 4.3.0`.
17. **Types** : deux paramètres de lignes typés (`DmarcRowsParams`, `TlsRowsParams`) pour la
    même fonction `fn::mail_report_rows`.
18. **Branchement** : `DeliveryPipeline::with_reports` ; `ReportLimits` réexporté par
    `lyxal_mail::report` (l'hôte ne dépend pas de `lyxal_mail_proto` hors essais) ; section
    `[reports]` de l'hôte (bornes de lecture, contrôlées au démarrage, réglage fautif nommé).
19. **Route locale** : un rapport envoyé par un compte de l'installation vers une adresse de
    rapport est lu et inscrit comme au port 25.
20. **Configuration** : `dns.publish.dmarc` portant `rua=` ou `ruf=` est refusé au démarrage
    (l'adresse de chaque domaine est ajoutée par `lyxal_mail`).
21. **Maintenance** : purge des rapports à l'étape 6 de `mail.maintenance` (rapports clos
    au-delà de la conservation, rapports restés ouverts plus d'une heure) ; mesures des rapports
    ajoutées à celles de la session SMTP.

**Sous-lot 7b (MTA-STS, collecte TLS).** Validées par le CTO le 2026-12-06 ; aucune ne touche `lyxal_crypto`, le Core
ou un autre module (`lyxal_outbound` utilisé tel quel).

*Données et fonctions SurrealQL*

1. **Lecture de la politique** (`lyxal_mail_proto::tls_policy`) : `max_age` au-delà de
   31 557 600 s rend la politique invalide (pas de bornage silencieux) ; 32 motifs `mx` et
   64 Kio au plus ; `version` et `mode` sensibles à la casse ; fins de ligne LF acceptées ; pour
   un champ répété (hors `mx`), la première valeur est gardée.
2. **`fn::mail_sts_policy_store`** : date de lecture prise par `time::now()` (aucun paramètre
   `fetched_at`) ; la forme « échec » n'est notée que sur une fiche existante et ajoute à
   `failures` ; l'erreur est un des types de la RFC 8460.
3. **`fn::mail_sts_policy_serve`** reçoit `mx` de l'hôte (la liste des MX publiés vit dans sa
   configuration, `[dns.publish] mx_hosts`, sinon `smtp.hostname`).
4. **Publication** : la configuration DNS gagne `mta_sts { host, certificates }` (facultatif) ; la
   couverture de `mta-sts.<domaine>` par un certificat (nom exact ou `*.<domaine>`) est calculée
   en SurrealQL ; `fn::mail_dns_sync` rend `sts_uncovered`, recopié par la tâche
   `mail.dkim_provision` dans la sonde (`StsCoverage`). Remplace le paramètre `mta_sts_hosts` du
   plan.
5. **Réglage du domaine** : `mta_sts` vaut `{ mode: none, max_age: 604800 }` par défaut.
6. **`mail_report_batch`** garde `{ kind, items, at }`, sans le nœud.
7. **Comptes** : `kind` limité à `tls` au 7b ; comptes purgés 7 jours après leur jour (7c passera
   à « 7 jours après l'envoi du rapport »), lots après 2 jours ; la maintenance rend
   `report_tallies` (comptes et lots). La table `mail_report_job` est reportée au 7c.

*Rust, envoi*

8. **`last_result.tls.policy`** vaut `none` ou `sts` (`tlsa` au 7e) ; rien n'est noté vers le relais.
9. **Mode `none`** : traité comme « pas de politique », compté `no-policy-found`.
10. **Échecs de lecture** : sans politique gardée, compté avec `policy_type: sts` et
    `sts-policy-fetch-error` ; tous les échecs de `lyxal_outbound` donnent `sts-policy-fetch-error`
    (`sts-webpki-invalid` ne peut pas être distingué à travers lui) ; texte illisible ou type autre
    que `text/plain` : `sts-policy-invalid`. Une politique `enforce` sans MX retenu est comptée
    `validation-failure`.
11. **Connexions comptées** : seules les connexions neuves vers un MX ; une connexion reprise du
    pool ne l'est pas.
12. **Échec TLS sous `enforce`** : compté comme une réponse du serveur, la destination n'est donc
    pas suspendue comme injoignable ; aucun MX en TLS valide : échec temporaire `451 4.7.5`
    « MTA-STS: no MX with valid TLS » (texte du plan pour « aucun MX retenu » :
    « MTA-STS: no MX matches policy »).
13. **Classement des certificats refusés** dans l'hôte (`NetError::TlsCertificate`, lecture de
    l'erreur de `rustls`) : dates → `certificate-expired`, nom → `certificate-host-mismatch`,
    autorité inconnue, signature, encodage, révocation, usage → `certificate-not-trusted`, le
    reste → `validation-failure`.
14. **`lyxal_outbound`** passe des dépendances d'essai aux dépendances de `lyxal_mail`.
15. **Conditions d'application** : MTA-STS n'est appliqué que si `outbound.mta_sts`, sans relais
    sortant, avec le TLS de l'hôte et un lecteur de politique ; sinon envoi du lot 6 et rien n'est
    compté pour TLS-RPT au titre de MTA-STS.
16. **`testing`** : après l'échec du TLS vérifié, la connexion de repli (opportuniste, puis en
    clair) est rangée dans le pool sous la clé opportuniste et n'est pas comptée une seconde fois.
17. **Mémoire du nœud** : les réponses négatives (pas de politique, lecture en échec) sont aussi
    gardées 5 minutes (au plus l'expiration de la politique).

*Hôte*

18. **`[reports] enabled`** ne règle au 7b que la collecte (registre et worker
    `lyxal_mail:mail.report_ledger`, qui exige aussi `outbound.enabled`) ; la réception des
    rapports n'en dépend pas. `organization`, `contact` et `from` arrivent au 7c.
19. **Sonde** : `sts_uncovered` n'est calculé que si `[dns.publish]` est actif ; avant le premier
    passage complet, la couverture est inconnue (pas de « dégradé »).
20. **Écoute `[mta_sts]`** : sockets liées par `bootstrap` avant l'installation et remises à
    `runtime::start` (nouveau paramètre, appelants mis à jour) ; worker `lyxal_mail:mail.mta_sts`
    (`Required`) ; pas de listes ni de limites par réseau des écoutes du courrier, mais 1 024
    connexions simultanées au plus (au-delà : fermée) ; `HEAD` accepté ; nom comparé sans port,
    point final ni casse, autorité de HTTP/2 lue comme `Host` ; réponses négatives gardées 60 s
    comme les politiques ; base en panne : `503`, non gardé. Dépendance `hyper-util`
    (`server-graceful`, déjà dans l'arbre par `lyxal_host`) pour l'arrêt gracieux.
21. **Tâche `mail.sts_refresh`** : handler inscrit sur chaque nœud et planification toujours
    créée ; sur un nœud sans MTA-STS, le passage rend `skipped` (comme `mail.dkim_provision` sans
    clé maîtresse).

**Sous-lot 7c (rapports émis).** Validées par le CTO le 2026-12-06 (délégation) ; aucune ne touche `lyxal_crypto`, le Core ou
un autre module (`lyxal_outbound` utilisé tel quel). Option prudente retenue à chaque fois.

*Écriture (`lyxal_mail_proto`)*

1. **Écriture écrite pour Lyxal** (`report::write`) depuis les RFC, sans portage de Stalwart
   (son écriture dépend de `flate2` et de son serveur) ; gzip par le DEFLATE de `miniz_oxide`
   déjà utilisé par `extract` (aucune dépendance nouvelle), membre sans nom ni date : sortie
   déterministe ; chaque document écrit est relu par les lecteurs du 7a.
2. **Message du rapport** : sujet `Report Domain: … Submitter: … Report-ID: <…>`, pièce
   `<submitter>!<domaine>!<début>!<fin>!<id>.xml.gz` (DMARC, `multipart/mixed`,
   `application/gzip`) ou `.json.gz` (TLS, `multipart/report; report-type="tlsrpt"`,
   `application/tlsrpt+gzip`, en-têtes `TLS-Report-Domain` et `TLS-Report-Submitter`), à
   confronter aux RFC (§16.3) ; `Message-ID` posé par la préparation de l'envoi.
3. **`tls_policy::discover_tlsrpt`** : un seul TXT `v=TLSRPTv1`, 8 adresses `rua` au plus ;
   plusieurs enregistrements ou `rua` vide : aucun rapport.

*Données et fonctions SurrealQL*

4. **Clé du travail** : chaîne `<sorte>_<AAAAMMJJ>_<domaine>` (`fn::mail_report_job_key`) ;
   index (`state`, `next_at`) ; `submissions` en liste (2 au plus) au lieu de `submission?` du
   §11.2 ; seul le nombre de destinations servies est gardé, jamais leurs adresses.
5. **Politique DMARC notée** : la dernière vue tant que le travail attend (`p`, `sp`, `pct`,
   `adkim`, `aspf`, `rua`) ; `ri` n'est pas gardé (rapport quotidien seulement).
6. **Purge** : comptes retirés 7 jours après la clôture du travail ; purges de sûreté : comptes
   de plus de 30 jours, travaux clos depuis 30 jours ou restés en attente 36 jours après leur
   échéance (`fn::mail_report_emitted_purge`, appelée par la maintenance, 20 travaux par appel).
7. **Origine `report`** : droit `mail.worker` (session système, compte de service), préparée et
   signée par le worker comme un dépôt (aucun préfixe ni jeton de retour) ; expéditeur et `From:` expéditeurs des modules d'un **même**
   domaine actif, sinon `MAIL_REPORT_SENDER_INVALID` ; un seul destinataire ; clé d'idempotence
   exigée ; ni événement `mail.submission.*` ni avis de non-remise ; compteur `report_messages`
   pris sous l'organisation du domaine expéditeur (le compteur est rangé par organisation), le
   plafond `report_messages_per_day` étant celui de l'installation (5 000 par défaut).
8. **Clé d'idempotence** : `blake3_hex("report:<travail>:<rang>")` (le travail porte la sorte, le
   jour et le domaine) au lieu du texte en clair du §7.4 : aucun domaine dans la clé gardée.
9. **Validation des comptes DMARC** : domaines DKIM et SPF contrôlés en texte borné (1 à 253
   caractères) et non comme noms DNS stricts : ils viennent de signatures et d'enveloppes reçues,
   parfois mal formées, et le rapport doit les rendre telles quelles.

*Rust, collecte*

10. **Moment du compte** : à la décision DMARC, avant son application : les messages refusés
    (`550`) et mis en quarantaine comptent avec leur disposition ; port 25 seulement, jamais la
    route locale.
11. **Échec temporaire** (`TempFail`) : non compté (le message est repris par l'expéditeur et
    sera compté à sa remise).
12. **Domaine d'enveloppe** : domaine de `MAIL FROM` ; expéditeur vide : nom du `HELO`.
13. **Raison de dérogation** (`policy_evaluated.reason`, ARC) : jamais écrite au 7c, laissée au 7d.
14. **Registre actif** quand `[reports] enabled` et que le nœud envoie **ou reçoit** au port 25
    (résolveur construit), et non plus seulement avec `outbound.enabled` (point 18 du 7b).

*Rust, envoi*

15. **Deux destinations au plus** par rapport ; une adresse DMARC d'un autre domaine
    organisationnel n'est servie que si le TXT `<domaine>._report._dmarc.<destination>` commence
    par `v=DMARC1` ; suffixe de taille `!<n>` respecté (rapport trop gros : destination écartée).
16. **10 000 lignes au plus** par rapport (pages de 1 000) ; au-delà, rapport tronqué et compté
    (`truncated`).
17. **Issue** : `sent` dès qu'une destination est servie (les autres ne sont pas reprises) ;
    `failed` quand aucune n'est servie et qu'un échec est temporaire (DNS temporaire, dépôt refusé
    par la file, HTTPS en échec), repris une heure plus tard et clos au troisième essai ;
    `skipped` sinon (TXT `_smtp._tls` absent compris), comptes purgés 7 jours après.
18. **HTTPS** : un seul essai par passage (`max_attempts(1)`, 30 s) ; un échec, issue inconnue
    comprise, est repris au passage suivant (même `report-id`, dédoublonné par le destinataire) :
    jamais rejoué dans le même passage.
19. **`report_id`** : 32 caractères de l'empreinte BLAKE3 de `lyxal-report|<travail>`.
20. **Tâche `mail.report_send`** : toutes les heures, chevauchement `skip`, handler inscrit sur
    chaque nœud, `skipped: reports_disabled` sur un nœud sans `[reports] enabled` ou sans DNS ;
    100 travaux par appel de `fn::mail_report_due`, 10 appels au plus par passage. Une panne de
    la base arrête le passage (erreur de la tâche).
21. **Mesures** : le résultat de la tâche porte les nombres (`jobs`, `sent`, `skipped`, `failed`,
    `messages`, `posts`, `truncated`) et une ligne de journal par rapport émis (sorte, empreinte
    courte du domaine, lignes, issue) ; la section `/metrics` des rapports émis du §14.4 est
    reportée aux mesures du lot 7.
22. **Essais** : `tests/it/emitted.rs` (au lieu de `report_send.rs`) ; faux transport HTTPS
    (`ReportPoster`) plutôt qu'un faux serveur HTTPS.

*Hôte*

23. **`[reports] organization`, `contact`, `from`** exigés quand `enabled` (démarrage refusé,
    réglage nommé) : nom de 1 à 256 caractères sans caractère de contrôle ; adresses ASCII,
    `local@domaine.tld`, 254 caractères au plus, mises en minuscules. L'appartenance de `from`
    aux expéditeurs des modules est contrôlée en base à chaque dépôt.

*Relevé hors du sous-lot (non corrigé)*

24. **Conflit d'écriture préexistant** : plusieurs envois préparés dans une même réservation, avec
    une clé DKIM pas encore en cache du nœud, peuvent échouer en `SURREAL_DATABASE_ERROR`
    (lectures des secrets journalisées en concurrence par `lyxal_secrets`, semble-t-il) ; les
    destinataires sont repris 5 minutes plus tard (`RETRY_LATER`). L'essai de bout en bout chauffe
    le cache par un premier envoi. À analyser avec `lyxal_secrets`.

**Sous-lot 7d (ARC).** Validées par le CTO le 2026-12-06 (délégation) ; aucune ne touche le Core ni un autre module ; dans
`lyxal_crypto`, seuls des vecteurs d'essai (chaînes `resources/arc/001.txt` et `002.txt` de
`mail-auth`, `tests/it/arc_vectors.rs`) et une phrase du contrat (Q4).

*Scellement*

1. **Transferts et redirections préparés par le worker** : jusqu'ici préparés dès le dépôt
   (`prepared_at` posé par `fn::mail_submission_begin`), ils ne passaient jamais par `Preparer`
   (§8.2). Ils restent désormais à préparer ; `fn::mail_queue_prepare` accepte les origines
   `forward` et `redirect` avec un préfixe seul (adresse de retour du dépôt gardée ; `return_token`
   et `malformed` refusés en `MAIL_INVALID_PARAMETERS`).
2. **Aucune signature DKIM d'un transfert** (inchangé depuis le lot 6) : le message de l'auteur
   n'est ni modifié ni signé, seul l'ensemble ARC est placé devant ; « avant la signature DKIM
   éventuelle » du §8.2 sans objet.
3. **`h=` de l'`ARC-Message-Signature`** : en-têtes de notre `DKIM-Signature` plus les
   `DKIM-Signature` présentes (jamais `ARC-*`, `Authentication-Results` ni `Received`).
4. **Scellement en `rsa-sha256` seulement** (RFC 8617 §4.1.3), clé RSA active du domaine de
   l'alias ou du compte (domaine de l'adresse d'enveloppe du dépôt) ; sans clé, en-tête de plus de
   256 Kio ou illisible, chaîne de 50 instances ou close : non scellé, compté
   (`arc_unsealed_no_key`, `_unreadable`, `_chain_ended`).
5. **`ARC-Authentication-Results`** (révisé après relecture, validé par le CTO le 2026-12-06, délégation) : notre
   `Authentication-Results`, écrit sous l'**`authserv-id` de l'installation** (`[smtp]
   authserv_id` de `lyxal-groupware`, obligatoire avec `hostname`, nom de domaine, le même sur
   tous les nœuds ; jamais le nom d'un nœud, qui diffère d'un nœud à l'autre) ; à défaut
   `<authserv-id>; none`. Le port 25 et la route locale écrivent leurs résultats sous ce nom et
   retirent toute copie reçue qui le porte (RFC 8601 §5) : un message reçu par un nœud et scellé
   par un autre garde ses résultats légitimes, et un `Authentication-Results` falsifié au nom de
   l'installation ou d'un nœud n'est jamais recopié. **`cv=`** : `none` pour l'instance 1 ;
   au-delà, `pass` quand notre réception a écrit `arc=pass`, `fail` sinon (A-R absent compris),
   le sceau ne couvrant alors que notre ensemble (RFC §5.1.1). Lecture des résultats reçus selon
   la RFC 8601 §2.2 : espaces repliés et commentaires permis autour de `=` et du `/` de version
   (`dmarc = pass header.from = exemple.fr`), en un passage sans récursion.
6. **Route locale** : clés du domaine scelleur chargées avec celles des domaines d'auteur pour
   vérifier la chaîne sans DNS.

*Vérification et dérogation*

7. **Aucune section `[arc]` de l'hôte** : vérification et scellement toujours actifs ; les
   scelleurs de confiance sont un réglage de l'installation dans `mail_settings`
   (`arc_trusted_sealers`, 50 domaines au plus, vide par défaut), lu par chaque nœud avec un cache
   de 60 s, liste précédente gardée (avertissement) si la lecture échoue ; aucune fonction
   publique ni code `MAIL_*` nouveau.
8. **Condition de dérogation** : en plus du §8.1, l'`ARC-Authentication-Results` du dernier
   scelleur doit montrer `dmarc=pass` avec `header.from` égal au domaine du `From` ; port 25
   seulement, **aucune dérogation sur la route locale** (vérification et résultat seulement).
9. **Raison au rapport DMARC** : `local_policy`, commentaire `arc=pass as[i].d=… as[i].s=…`
   (sans `remote-ip` : aucune adresse IP), gardée dans la clé des comptes DMARC (`reason`, 512
   caractères au plus) ; le point 13 du 7c est ainsi levé.
10. **Bornes** : vérification de 20 s au plus, toute anomalie (DNS compris) rend `fail` ; clés
    gardées le temps d'une vérification.
11. **Résultat écrit** : `arc=<résultat> (i=<n> d=<scelleur>) smtp.remote-ip=<IP>` ;
    `header.oldest-pass` non écrit.
12. **Mesures et journal** : `arc.none|pass|fail`, `arc_overrides` (réception), `arc_sealed`,
    `arc_unsealed_*` (envoi), mot `arc` au journal de la transaction ; un transfert préparé ne
    compte plus dans `submissions_prepared` ni `dkim_*`.
13. **Essais** (révisé après relecture, validé par le CTO le 2026-12-06, délégation) : `tests/it/arc.rs` reçoit au port 25 sur un
    nœud et scelle par le worker d'un autre nœud (noms différents, `authserv-id` commun) ; le
    message reçu porte des `Authentication-Results` falsifiés au nom de l'installation (retiré)
    et au nom du nœud qui scelle (gardé, jamais recopié dans l'`ARC-Authentication-Results`) ;
    oracle différentiel `tools/dkim_oracle/` non étendu à ARC (ROADMAP).

**Demande de fusion `lyxal_crypto` (W3).** Vérificateur TLSA (API §9.4) ; décisions prises en
cours d'exécution, **validées par le CTO le 2026-12-06 (délégation)**. Aucune ligne de `lyxal_mail` (sources) n'est
modifiée ; seuls les appelants du contrat changé sont mis à jour (§0.3 des règles).

1. **Aucune reprise de session en mode `Dane`** (au lieu du « magasin de reprise de session
   partagé » du §9.4) : une session reprise saute la vérification du certificat, et `rustls` ne lie
   pas une session au vérificateur qui l'a ouverte ; une session ouverte en mode opportuniste
   pourrait donc être reprise sous DANE. La configuration étant par connexion, aucune reprise n'est
   offerte dans ce mode, quel que soit `session_cache_entries`. Coût de construction d'une
   configuration non mesuré ici (objectif de 100 µs, mesure au 7e).
2. **`tls_peer_info(&ClientConnection, &TlsServerVerification)`** : le mode est passé par
   référence (`TlsServerVerification` n'est plus `Copy`) ; en mode `Dane`, la chaîne présentée est
   revérifiée à l'heure courante pour remplir `TlsPeerInfo.dane` (une connexion ne garde pas son
   vérificateur) ; `verified` vaut `dane.is_some()`.
3. **Erreurs** : deux variantes nouvelles de `CryptoError`, `InvalidTlsaRecord` (données mal
   formées d'un enregistrement utilisable, ensemble vide) et `InvalidServerName` (nom de
   référence absent, adresse IP, joker, nom invalide) ; bornes (`Full` de plus de 8 Kio, plus de
   32 enregistrements ou de 4 noms) en `InputTooLarge`. Données `Full` contrôlées : certificat
   lisible (sélecteur 0, `anchor_from_trusted_cert`), une seule séquence DER (sélecteur 1). Refus
   à la poignée de main en erreurs `rustls` : aucune correspondance
   `ApplicationVerificationFailure`, feuille illisible `BadEncoding`, ancre DANE-TA trouvée mais
   refusée : premier refus classé par `rustls` (échu, émetteur inconnu, nom), utile au classement
   TLS-RPT du 7e.
4. **Ordre** : enregistrements DANE-EE d'abord, puis DANE-TA, chacun dans l'ordre reçu ; le
   premier qui authentifie l'emporte (`TlsaMatch`).
5. **Ancre DANE-TA** : certificat entier porté par l'enregistrement (0 0) accepté comme ancre même
   si le serveur ne l'envoie pas (RFC 7671 §5.2.2, comme Mox) ; une clé seule (2 1 0) absente de la
   chaîne présentée ne peut pas servir d'ancre (`rustls-webpki` exige le nom du sujet), comme Mox.
6. **Noms de référence** : vérifiés seulement pour DANE-TA ; le nom de la connexion (SNI) n'est
   jamais un nom de référence ; un point final accepté et retiré, casse ignorée.
7. **Enregistrements inutilisables** : `from_parts` rend `Ok(None)` (PKIX-TA, PKIX-EE, valeurs
   inconnues ou privées) ou `Err` (mal formé) ; l'appelant écarte les deux et, s'il ne reste aucun
   enregistrement, n'emploie pas DANE (§9.3) ; `DaneTlsa::new` refuse un ensemble vide.
8. **W5 non rattachée** : le §9.4 ne la demande pas (les succès DANE-TA s'essaient par une ancre
   publiée dans l'enregistrement, sans autorité de confiance ajoutée) ; l'autorité d'essai
   `test-trust-anchors` reste à faire avec les essais de succès MTA-STS ou au 7e.
9. **Appelants mis à jour** : `lyxal-groupware` (`HostTlsConnector` construit une configuration
   `Dane` par connexion, `tls_peer_info` par référence) et les essais de `lyxal_mail`
   (`tests/it/outbound.rs`, `tests/it/mta_sts.rs` : champ `dane: None`).
10. **Garde-fou** : `rustls-webpki` ajouté aux crates interdites en dépendance directe hors de
    `lyxal_crypto` (`scripts/ci/check_crypto_dependencies.py`, liste du §11.3 des règles).
11. **Sources** : Mox relu (commit `b32f0def9763b2644ad7bd1e8b3894786e80858b`, `dane/dane.go`,
    `dane/dane_test.go`, MIT), comme référence de comportement et cas transposés, aucun code repris
    (`crates/lyxal_crypto/SOURCES.md`) ; RFC non relues en ligne (règles tirées du plan, de Mox
    et des commentaires de Mox qui citent les RFC). Feuille de route de `lyxal_crypto` : la ligne
    « ARC et vérificateur DANE et MTA-STS » (ARC fait au 7d, DANE ici, MTA-STS sans vérificateur
    nouveau, X3) remplacée par la relecture extérieure du vérificateur TLSA.
12. **Longueur de chemin de l'ancre DANE-TA** (après relecture, validée par le CTO le 2026-12-06, délégation) : remarque de relecture
    (P1) confirmée par un essai : une ancre désignée par son certificat entier (`2 0 0`, ou
    `2 0 1/2` sur un certificat présenté) perdait son `pathLenConstraint` en devenant ancre de
    `rustls-webpki` (`pathlen:0` et un intermédiaire : accepté). Correction : contraintes du
    certificat de l'ancre appliquées (RFC 7672 §3.1.2) ; `pathLenConstraint` lu en DER par
    `lyxal_crypto` (lecture bornée écrite dans le crate, aucune dépendance nouvelle), puis
    recherche de chemin de `rustls-webpki` reprise avec un contrôle du nombre d'intermédiaires
    (`verify_path`) quand l'ancre porte une contrainte, après la vérification habituelle qui garde
    le classement des refus ; dépassement refusé en `PathLenConstraintViolated` (erreur
    `rustls-webpki` dans `CertificateError::Other`), sauf autre chemin conforme. Choix : tout
    intermédiaire compte (émis par lui-même compris, comme `rustls-webpki`) ; contrainte appliquée
    dès qu'elle est présente, `cA` posé ou non ; `cA=TRUE` non exigé de l'ancre (ni RFC 7671 ni
    7672 ne l'exige, RFC 5280 §6.1 ne traite pas l'ancre comme un certificat du chemin) ; ancre
    sans `basicConstraints` sans limite ; extension mal formée ou répétée refusée (`BadEncoding`) ;
    ancre désignée par sa clé (sélecteur 1) sans contrainte (seule la clé est authentifiée),
    documenté. Contraintes de nom de l'ancre déjà gardées par `anchor_from_trusted_cert`. Essais :
    chaînes d'essai `dane_pathlen0.pem`, `dane_pathlen1.pem`, `dane_nobc.pem` (OpenSSL,
    `tests/fixtures/README.md`).

**Décisions prises en 7e, absentes du plan (validées par le CTO le 2026-12-06, délégation).** Sous-lot 7e (DANE à l'envoi) ;
aucune ne touche `lyxal_crypto` (vérificateur de la demande W3 utilisé tel quel), le Core ni un
autre module ; aucune crate nouvelle.

*Résolveur (W2)*

1. **Lectures validées par la couche basse** : `hickory_resolver::NameServerPool` sur les
   serveurs de `[dns] servers`, sans le cache de `hickory-resolver` (le résolveur local a le
   sien) ; question avec `DO` (EDNS) et `AD`, bit `AD` de la réponse cru ; une suite de `CNAME`
   est rendue par le résolveur dans la même réponse, que son bit `AD` couvre en entier (dernier
   nom gardé comme nom de base des TLSA ; sécurité du premier maillon lue à part, point 13) ;
   réponse tronquée, `SERVFAIL` (réponse `Bogus` du résolveur) ou panne → échec temporaire. Les
   dénégations (`NXDOMAIN`, aucune donnée) sont rendues sans leur bit `AD` : leur sécurité n'est
   pas lue, ce sont les adresses du MX qui décident (MX implicite, TLSA absents).
2. **`trust_ad` exige des serveurs explicites** : `[dns] servers` vide (configuration du système)
   refusé avec `dnssec = "trust_ad"` ; chaque serveur en boucle locale (`127.0.0.0/8`, `::1`,
   adresses IPv4 dans IPv6 comprises) ou nommé dans `trusted_ad_servers` (8 au plus).
3. **Sonde** : enregistrement `SOA` de la racine (zone signée par construction, aucun nom
   extérieur choisi par Lyxal) au démarrage puis toutes les 10 minutes, par le worker supervisé
   `lyxal_mail:mail.dnssec_probe` (criticité `Optional`) ; états `off`, `unknown` (avant la
   première sonde), `validating`, `not_validating` ; DANE appliqué seulement en `validating`
   (`unknown` compris dans « suspendu ») ; sonde de santé « dégradé » en `not_validating`.

*Envoi*

4. **TLSA tous inutilisables** (usages 0 et 1, valeurs inconnues, données mal formées) : le
   §9.3 disait « opportuniste » ; appliqué : `STARTTLS` **exigé** sans authentification du
   certificat (`TargetTls::Encrypted`), jamais de repli en clair, compté `tlsa-invalid` (RFC 7672
   §2.2 : un ensemble TLSA signé mais inutilisable impose TLS sans authentification ; choix le
   plus prudent).
5. **Lecture validée des MX en échec** : échec temporaire de tous les destinataires (`4.4.3`,
   « DANE: DNSSEC lookup failed »), compté `dnssec-invalid` sur le premier MX ; **adresses ou
   TLSA d'un MX en échec**, ou adresses lues hors validation mais absentes de la réponse validée :
   MX écarté (`dnssec-invalid`), MX suivant ; aucun MX joint → `451 4.7.5` « DANE: no MX with
   valid TLS » (destinataires retenus, `dane_recipients_held`).
6. **MX implicite** (aucun MX) : domaine traité comme signé, décision par les adresses du domaine.
7. **Plus de 32 TLSA utilisables** : les 32 premiers gardés (borne de `DaneTlsa`) ; refus de
   certificat sous DANE classé comme au 7b (`certificate-expired`, `certificate-host-mismatch`,
   sinon `validation-failure` ou `certificate-not-trusted`).
8. **DANE prime sur MTA-STS par MX** : un MX dont les TLSA sont signés (utilisables ou non) est
   retenu même hors des motifs d'une politique `enforce` et vérifié par ses seuls TLSA ; les
   autres MX suivent la politique MTA-STS.
9. **Comptes TLS-RPT `tlsa`** : identifiant de politique = 32 caractères hexadécimaux de
   l'empreinte BLAKE3 de `tlsa|<MX>|<lignes>` (`lyxal_crypto::blake3_hex`) ; lignes de politique
   en forme de présentation (`3 1 1 <hex>`), 40 au plus, ligne de plus de 260 caractères
   (certificat entier) omise ; `policy-domain` = domaine destinataire, `mx-host` = nom du MX dont
   les TLSA forment la politique ; lecture validée en échec comptée sans identifiant ni lignes.
10. **`[outbound] dane`** : facultatif, suit `[dns] dnssec` (actif avec `trust_ad`) ;
    `dane = true` avec `dnssec = "off"` refusé au démarrage. `last_result.tls.policy` vaut
    `tlsa` pour une connexion en `Dane` ou `Encrypted`.
11. **Mesures** : `policy_connections.dane.*`, `dnssec_lookups.secure|insecure|failed`,
    `dane_suspended` (envois servis sans DANE faute de validation), `dane_recipients_held`,
    `tls_failures.tlsa-invalid|dnssec-invalid` ; journal : nombre de MX protégés, jamais de nom.
12. **Non fait au 7e, reporté** : autorité d'essai `test-trust-anchors` (W5) — les essais
    passent par un faux TLS qui reçoit la vérification `Dane` et par les poignées de main réelles
    de `lyxal_crypto` ; coût de construction d'une configuration DANE (objectif 100 µs) non
    mesuré ; essai `hickory` contre un faux serveur qui pose `AD` non écrit (lectures validées
    essayées sur le résolveur statique).
13. **`CNAME` signé vers une zone non signée** (RFC 7672 §2.2.2 ; validée par le CTO le
    2026-12-07 (délégation)) : quand la réponse d'adresses d'un MX n'est pas validée et porte une
    suite de `CNAME`, le premier maillon est lu seul au résolveur qui valide (question `CNAME` au
    nom du MX, `MailResolver::cname_secure` : le bit `AD` ne couvre alors que ce maillon, seul
    moyen sûr avec le bit `AD` d'une réponse entière). Signé → TLSA cherchés au **seul** nom du
    MX, le nom final non signé n'étant ni base TLSA ni nom de référence ; non signé → aucun DANE ;
    absent (réponse changée entre deux lectures) ou panne → MX écarté (`dnssec-invalid`). Suite
    entièrement signée : inchangé (nom final, puis nom du MX). Réponse non signée sans `CNAME` :
    aucun DANE.
14. **Noms de référence DANE-TA** (RFC 7672 §3.2.2 ; validée par le CTO le 2026-12-07
    (délégation)) : le domaine de l'étape suivante (domaine destinataire) et sa forme après la
    suite de `CNAME` signée de la lecture des MX sont gardés pendant la résolution
    (`DaneNextHop`, rendu par `DaneDomain::Secure`) et ajoutés aux noms remis à
    `DaneTlsa::new` : base TLSA, nom du MX, domaine, domaine développé, sans doublon (4 au plus,
    borne de `DaneTlsa`). MX implicite : un seul nom.

**Décisions prises en 7f, absentes du plan (validées par le CTO le 2026-12-07, délégation).** Sous-lot 7f (`REQUIRETLS`,
RFC 8689, relue pour ce sous-lot, et `TLS-Required: No`) ; aucune ne touche `lyxal_crypto`, le
Core ni un autre module ; aucune crate nouvelle, aucun code `MAIL_*` nouveau.

*Réception et dépôt*

1. **Annonce** : `REQUIRETLS` annoncé dans `EHLO` seulement sur une session chiffrée (port 25
   après `STARTTLS`, 587 après `STARTTLS`, 465), en dernier mot-clé ; le « à confirmer » du §10
   est tranché ainsi (RFC 8689 §2).
2. **Paramètre hors TLS** : `MAIL FROM … REQUIRETLS` sur une session en clair refusé
   `530 5.7.10 REQUIRETLS requires a TLS session` (code de Mox ; la RFC n'en fixe pas), erreur
   de session comptée ; paramètre avec valeur `501`, répété `501` (lecture de
   `lyxal_mail_proto`). Mesures `requiretls_accepted`, `requiretls_refused` du serveur SMTP.
3. **`TLS-Required: No`** honoré seulement s'il y a **un seul** champ `TLS-Required` de valeur
   `No` (casse et blancs ignorés) ; ignoré sous `REQUIRETLS` (RFC §4.1) ; laissé dans le message.
   Dépôt : `fn::mail_submission_begin` refuse `require_tls` et `tls_required_no` ensemble
   (`tls_required_no: require_tls_exclusive`), `tls_required_no` hors origine `submission`
   (`submission_only`) et `require_tls` pour un rapport émis (`require_tls: not_allowed`), tous en
   `MAIL_INVALID_PARAMETERS` ; la garde `fn::mail_submission_refusal` refuse les mêmes rangées
   écrites en direct (`MAIL_WRITE_FORBIDDEN`). Un module peut demander `require_tls`.
4. **Le drapeau suit** : transfert d'alias (port 25 et route locale), redirection et réponse
   d'absence Sieve, avis de refus d'un filtre et avis de non-remise d'un envoi `require_tls`
   portent `require_tls` (RFC §4.1, §5, §6). Aucune trace sur un message remis en boîte.

*Envoi*

5. **Nom validé** : MX dont la lecture des MX du domaine est signée (DNSSEC, résolveur qui
   valide, `[outbound] dane` actif), ou MX conforme à une politique MTA-STS `enforce` **ou**
   `testing` lue ; même règle pour un MX implicite. Sans DANE actif, seule MTA-STS valide un nom.
   Aucun MX au nom validé : `451 4.7.10 REQUIRETLS: no MX with a validated name`, sans connexion.
6. **TLS vérifié** : TLSA utilisables → DANE ; sinon `webpki-roots` avec le nom du MX
   (`TargetTls::Verified`), jamais de repli opportuniste ni en clair, même en `testing` ; TLSA
   tous inutilisables (`Encrypted`, certificat non authentifié) ou lecture validée en échec : MX
   refusé. Connexions gardées réutilisées seulement sous la même vérification.
7. **Serveur sans `REQUIRETLS`** : connexion rendue au pool pour les autres envois, MX suivant ;
   aucun serveur conforme : échec temporaire `451 4.7.30 REQUIRETLS: not supported by the
   receiving server` si un serveur a répondu en TLS vérifié sans l'annoncer, sinon
   `451 4.7.10 REQUIRETLS: no server with verified TLS` ; destinataires retenus jusqu'à la fin
   de vie de l'envoi, puis **`5.7.30` ou `5.7.10`** au lieu de `4.4.7` (fonction interne
   `fn::mail_queue_expired_status`, RFC §4.2.1) et avis à l'expéditeur.
8. **Relais** : son TLS est déjà vérifié (`starttls` ou `implicit`, `webpki-roots`) et son nom
   est celui de la configuration ; `REQUIRETLS` exigé de lui (`4.7.30` sinon). **Route locale** :
   remise permise (aucun réseau), drapeau recopié.
9. **Expéditeur vide** (avis, réponse d'absence) d'un envoi `require_tls` : nom validé et TLS
   vérifié exigés comme ci-dessus, mais l'annonce de `REQUIRETLS` par le serveur ne l'est pas
   (RFC §5 : l'avis n'est pas écarté pour cela) ; paramètre transmis s'il l'annonce. Choix plus
   prudent que la seule lecture de la RFC, qui ne demande pas la vérification pour un avis.
10. **Avis d'un envoi `require_tls`** : `RET=HDRS` forcé (RFC §5), même quand `RET=FULL` est
    demandé ; l'avis est lui-même `require_tls`.
11. **`TLS-Required: No`** : ni MTA-STS ni DANE lus pour l'envoi, TLS opportuniste (puis en
    clair, décision E9) ; **non compté aux rapports TLS** émis (il fausserait la politique du
    destinataire) mais compté par la mesure `tls_required_no_recipients`.
12. **Mesures de l'envoi** : `requiretls_sent` (transactions avec le paramètre),
    `requiretls_recipients_held.tls|unsupported`, `tls_required_no_recipients` ; journal : une
    ligne par refus (empreinte du domaine, issue), jamais d'adresse.
13. **Non fait au 7f, reporté** : mesures de bout en bout et conformité (§15.3), suppression de
    ce plan après examen de ces décisions ; essai d'un vrai serveur qui annonce `REQUIRETLS`
    (faux MX du banc seulement).

---

## 18. Checklist (§13 des standards)

* [x] Responsabilité dans le module courrier ; Core vérifié (validation, sanitize, security,
  utils) ; aucun besoin nouveau ; entrées par le moteur du Core (§11.1).
* [x] Dépendances : aucune circulaire ; `lyxal_mail` (AGPL) → `lyxal_outbound` (permissif)
  permis ; aucun paquet permissif vers un paquet AGPL ; aucun code AGPL dans `lyxal_crypto`.
* [x] SurrealQL : `$params: object`, `fn::result_ok` / `fn::error_result`, `COMMENT`, 300 lignes au
  plus, écriture principale vérifiée (`MAIL_WRITE_FORBIDDEN`), bancs prévus (§15.1).
* [x] Possibilités SurrealDB évaluées, avec mesures sur `surreal` 3.3.4 (§13).
* [x] Rust : `XxxParams` / `XxxResult` (§11.4), `store.call_fn`, aucun `panic!`, aucun `unsafe`,
  aucun `raw_query()` métier, aucun secret exposé.
* [x] HTTP sortant par `lyxal_outbound` seulement (§5.3, §7.4).
* [x] Erreurs : huit codes `MAIL_*` nouveaux (thème `rapports`), aucune erreur silencieuse
  (chaque rejet compté et journalisé).
* [x] Événements : `mail.report.received` par `fn::event_publish` vérifié ; producteur sans
  consommateur connu ; aucune donnée personnelle.
* [x] Cryptographie : tout par `lyxal_crypto` ; extension DANE et autorité d'essai **soumises**
  (Q3, Q5), aucune implémentation avant validation ; ARC sans primitive nouvelle (Q4) ;
  aucune crate cryptographique dans `lyxal_mail` ; DNSSEC sans cryptographie hors de
  `lyxal_crypto` (Q2, voie B).
* [x] Zéro dette : fonctions réécrites en place avec tous leurs appelants (§11.3), refus
  `REQUIRETLS` du lot 6 retiré, une migration réécrite en place ; ce plan supprimé après le lot ;
  `ROADMAP.md` tenues (§16.2).
* [x] Provenance : portages inscrits dans `SOURCES.md` (`smtp-report` ; modèles `reporting`,
  `mta_sts`, `dane` de Stalwart ; Mox), aucune partie `LicenseRef-SEL` (extraits de
  `reporting/{analysis,index}.rs` non repris).
* [x] **Validation explicite du CTO** (plan entier, Q1 à Q16) : 2026-12-05, décisions W1 à W16
  (§17) ; décisions d'exécution en §17.1 (7a validées par le CTO le 2026-12-05 ; 7b soumises au CTO).
