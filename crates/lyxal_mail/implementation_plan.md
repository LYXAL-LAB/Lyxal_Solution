# Plan d'implémentation — lot 10 du programme courrier : Sieve, ManageSieve, réponse d'absence

**État : validé par le CTO le 2026-12-03** (`.agents/AGENTS.md` §3) : recommandations des
questions Q1 à Q12 retenues (§15), décisions V1 à V13 adoptées. Ce plan sera supprimé après l'exécution du lot (§0.3, point 4) ; son
texte restera dans l'historique Git.

Crates touchés : `lyxal_mail_proto` et `lyxal_mail` (`AGPL-3.0-only`), l'hôte
`apps/lyxal-groupware` (AGPL) ; `lyxal_auth` seulement si la question Q7 retient une permission
nouvelle (seed de `lyxal_mail`, aucun code de `lyxal_auth`). Aucune extension de `lyxal_crypto`
ni de `lyxal_core` n'est demandée (§9.5). Aucun paquet permissif ne dépend d'un paquet AGPL
(`scripts/ci/check_agpl_isolation.py`). `lyxal-server`, `lyxal_connect` et `lyxal_booking/` ne
sont pas touchés.

Références : programme courrier (`implementation_plan.md` à la racine, ligne « 10. Sieve » du
§5, décisions F1 à F5, P1 à P15) ; feuilles de route de [`lyxal_mail`](ROADMAP.md) et de
[`lyxal_mail_proto`](../lyxal_mail_proto/ROADMAP.md) ; état des lots 5 (chaîne de remise), 6
(file d'envoi, contrat public de dépôt, transfert d'alias, avis), 8 (authentification commune,
IMAP) et 9 (index plein texte, POP3) dans le [`README.md`](README.md) ; README de l'hôte
([`apps/lyxal-groupware/README.md`](../../apps/lyxal-groupware/README.md), §4 et §5) ; Stalwart
1.1.1 au commit figé `3adead91f3c87e7415b58c9ed8e6ec05a5dda521` (copie triée par
`scripts/sources/strip_sel.py`).

---

## 1. Périmètre

Ligne « 10. Sieve » du programme : filtres Sieve, ManageSieve, réponse d'absence, filtres à la
réception ; RFC 5228 et extensions, 5804, 5230 ; sources Stalwart `sieve`, `managesieve`,
`email/sieve` ; prérequis lots 5 et 8 ; taille L ; risque « bac à sable des scripts (boucles,
envois) ».

| Élément | Lot 10 ? | Source |
| :--- | :-: | :--- |
| Interprète Sieve (compilation, code compilé, exécution) et extensions retenues (§5) | oui | Stalwart `crates/sieve` (porté) |
| Exécution du script actif de chaque compte à la réception, étape **filtres** de la chaîne de remise | oui | Stalwart `email/src/sieve/ingest.rs` (modèle), écrit pour Lyxal |
| Actions : `keep`, `fileinto` (dossier, rôle, identifiant, `:create`), drapeaux, `discard`, `redirect`, `reject` / `ereject`, `vacation`, `editheader` | oui | idem |
| Réponse d'absence (RFC 5230, 6131) envoyée par la file d'envoi du lot 6 | oui | idem ; contrat de dépôt du lot 6 |
| Serveur ManageSieve (RFC 5804) sur le port 4190 (STARTTLS) | oui | Stalwart `crates/managesieve` (syntaxe portée, opérations réécrites) |
| Stockage, activation, quotas et droits des scripts en SurrealQL | oui | écrit pour Lyxal |
| Réponse d'absence « simple » sans script (objet `VacationResponse` de JMAP, RFC 8621 §8) | **non** : lot 12 (question Q8) | — |
| JMAP pour Sieve (RFC 9661, `SieveScript/*`) | **non** : lot 12 | Stalwart `jmap/src/sieve` |
| Sieve à l'`APPEND` ou au déplacement (`imapsieve`, RFC 6785) | **non** (§5.2) | — |
| Scripts imposés par l'organisation (`include :global`, scripts d'administration) | **non** : lot 13 (question Q10) | — |
| Notifications (`enotify`, RFC 5435) | **non** (question Q6) | — |
| Anti-spam (`spamtest` rend « non analysé » jusqu'au lot 11) | lot 11 | — |

---

## 2. Ce qui existe, ce qui manque

### 2.1. Ce qui existe

* **Chaîne de remise** (`delivery/pipeline.rs`, décisions S9, S10) : ordre fixé par le type,
  antivirus → anti-spam → **filtres** → index → chiffrement. L'étape filtres (`FilterStage`)
  choisit aujourd'hui un seul dossier **par message** : `junk` si la quarantaine DMARC est
  appliquée, sinon `inbox`. Le dépôt est fait par compte (`MailIngest::receive`, un contenu par
  compte, décision M14), en parallèle, avec une empreinte d'idempotence par compte (S8).
* **Inscription** : `fn::mail_delivery_commit` (1 à 32 messages d'un compte en une transaction)
  prend un `role` (`inbox` ou `junk`) par élément ; un message est dans un seul dossier (M5), un
  contenu peut avoir plusieurs lecteurs (`refs` : `COPY` d'IMAP).
* **Résolution** : `fn::mail_recipient_resolve` rend, pour l'adresse de `RCPT TO`, l'adresse
  inscrite qui a servi et les comptes actifs ; la sous-adresse est retirée pour la résolution
  (`jean+factures` → `jean`), l'adresse d'origine n'est pas gardée dans `RecipientTarget`.
* **Envoi** (lot 6) : file `mail_submission` / `mail_queue_recipient`, origines `submission`,
  `module`, `forward`, `dsn` ; clé d'idempotence exigée pour `forward` et `dsn` ; adresse de
  retour `rp=<jeton>@<domaine>` ; signature DKIM des domaines d'auteur par le worker
  (`Preparer`) ; limites par compte et par organisation (`mail_send_counter`) ; transfert
  d'alias vers l'extérieur avec avis seulement à un expéditeur authentifié (6f).
* **Authentification commune** (`lyxal_mail::login`, lot 8) : `MailAuthenticator`, mots de
  passe d'application de `lyxal_auth` ; `AppProtocol::ManageSieve` existe déjà dans `lyxal_auth`
  (`managesieve`), mais `required_permission` rend `None` pour ManageSieve (protocole non servi).
* **Hôte** : `[[listeners]]` accepte `protocol = "managesieve"` (`starttls` seulement, ALPN
  `managesieve`, délai d'inactivité 300 s) ; la session est un refus poli `BYE (TRYLATER)`
  (`UnavailableHandler`, `apps/lyxal-groupware/src/runtime.rs`).
* **Syntaxe** : `lyxal_mail_proto::imap::Receiver` (récepteur borné porté de Stalwart
  `imap-proto`, que le ManageSieve de Stalwart réemploie) ; `lyxal_mail_proto::sasl` (`PLAIN`).

### 2.2. Ce qui manque

1. Un interprète Sieve sans `unsafe` (le code de Stalwart en a 17 occurrences, `#![forbid(unsafe_code)]`
   s'applique à `lyxal_mail_proto`, §4.3), borné (instructions, mémoire, temps, envois).
2. Le stockage des scripts, leur activation (un script actif par compte), leurs quotas et leurs
   droits, en SurrealQL.
3. Une étape filtres **par compte** : dossier(s), drapeaux, rejet, abandon, messages produits.
4. L'inscription d'un message dans **plusieurs dossiers** ou dans **aucun** (`discard`,
   `reject`) en gardant l'idempotence.
5. Deux origines d'envoi nouvelles (`redirect`, `vacation`) et le suivi des réponses déjà
   faites (`vacation`, `duplicate`).
6. Le serveur ManageSieve.

---

## 3. Sources

### 3.1. État des copies

Le dossier `.sources/` (copie triée par `fetch_sources.sh`) n'est pas présent dans ce poste de
travail : les mesures ci-dessous ont été refaites sur le commit figé `3adead9` (arborescence
complète du commit et lecture des fichiers cités), sans rien compiler ni exécuter. **Rien n'est
encore porté pour Sieve** : `SOURCES.md` des deux crates ne cite `sieve` et `managesieve` que
dans le rapport du tri (§2.1 de `crates/lyxal_mail/SOURCES.md`). Tri revérifié au début du
sous-lot 10a (`strip_sel.py --check`, comme aux sous-lots 8a et 9e).

| Crate ou dossier de Stalwart | Fichiers | Lignes | Parties propriétaires (tri F5) | Destination |
| :--- | -: | -: | :--- | :--- |
| `crates/sieve` (`sieve-rs` 1.1.1 dans le serveur) | 100 | 24 113 | aucune | `lyxal_mail_proto::sieve` (porté, §4.2) |
| dont `compiler/` (lexique, grammaire, émission) | | 11 525 | | porté sauf §3.2 |
| dont `bytecode/` (format, curseur, vérification) | | 1 340 | | porté |
| dont `runtime/` (contexte, évaluation, actions 2 243, tests 3 554, message 882) | | 10 555 | | porté sauf §3.2 |
| `crates/managesieve` | 17 | 2 008 (1 999 après tri) | 1 extrait de 9 lignes (`op/putscript.rs` : quota par organisation) | syntaxe (`core/client.rs`, réponses de `core/mod.rs`, environ 450 lignes) → `lyxal_mail_proto::managesieve` ; session et opérations (`core/session.rs`, `op/*`, environ 1 350 lignes) → modèle de `lyxal_mail::managesieve`, accès aux données réécrit |
| `crates/email/src/sieve` (`ingest.rs` 1 121, `mod.rs` 184, `index.rs` 81, `delete.rs` 79) | 4 | 1 465 | aucune dans ces fichiers | **modèle** de `lyxal_mail::sieve` (exécution à la remise, suivi des identifiants vus) ; stockage réécrit en SurrealQL |
| `crates/jmap/src/sieve`, `jmap-proto/src/object/sieve.rs` | 6 | — | — | lot 12 |
| `crates/common/src/scripts`, `smtp/src/scripts` | 24 | — | — | **non repris** : fonctions et greffons des scripts d'administration de Stalwart (DNS, HTTP, `exec`, IA) |

Dépôt `stalwartlabs/sieve` (archivé, `f213a84`, `sieve-rs` 0.7.3, `AGPL-3.0-only`) : non porté,
la copie du serveur est plus récente (décision P5). Il est consulté au sous-lot 10a pour ses
essais (`cargo test --all-features`, fuzzing `sieve`) ; ses fichiers d'essai, s'il en garde,
sont inscrits dans `SOURCES.md` avant toute copie. Les essais du serveur Stalwart sont privés
(`stalwart-tests`, absent du commit).

### 3.2. Ce qui n'est pas porté

| Partie de Stalwart | Lignes | Raison |
| :--- | -: | :--- |
| Expressions et boucles (`vnd.stalwart.expressions`, `while` : `compiler/grammar/expr/`, `runtime/expression.rs`) | environ 1 100 | extensions propres à Stalwart, réservées à ses scripts d'administration ; refusées aux scripts d'utilisateur (zéro dette : pas de code mort) |
| `convert` (RFC 6558 : compilation et exécution) | 191 | aucune conversion de format de pièce jointe (§5.2) |
| `enotify` (RFC 5435 : action `notify`, test `notify_method_capability`) | 977 | question Q6 |
| `extlists` (RFC 6134) | 57 | aucune liste extérieure |
| `mboxmetadata`, `servermetadata` (RFC 5490 §3, §4 : test `metadata`) | 117 | pas de `METADATA` dans l'IMAP de Lyxal (lot 8) |
| Fonctions extérieures (`FunctionMap`, `Handler::function`) | — | mécanisme des scripts d'administration |
| Lecture du code compilé sans vérification (`Sieve::from_bytes_unchecked`), arène de scripts à `UnsafeCell` (`ScriptArena`), allongement de durée de vie (`context.rs`, `extend`) | — | `unsafe` interdit ; réécrit (§4.3) |
| Extension d'essai `vnd.stalwart.testsuite` | — | absente du commit ; Lyxal écrit la sienne, réservée aux essais (§11.3) |

### 3.3. Écrit pour Lyxal

* Profil d'extensions (§5), bornes et échéance de temps de l'interprète, résumé d'un script
  (§4.2).
* Toute la partie SurrealQL (scripts, activation, quotas, droits, identifiants vus, inscription
  multi-dossiers, origines d'envoi).
* L'étape filtres par compte, la mise en file des messages produits, le refus SMTP (`ereject`),
  le cache des scripts compilés par nœud (`lyxal_mail::sieve`).
* La session ManageSieve sur le contrat réseau de Lyxal (`lyxal_mail::net`), l'authentification
  commune et les erreurs `MAIL_*`.

### 3.4. Dépendances

| Crate | Licence | État | Usage |
| :--- | :--- | :--- | :--- |
| `mail-parser` `=1.0.1` | Apache-2.0 OR MIT | déjà dépendance | message lu par l'interprète |
| `mail-builder` 2.0.1 | Apache-2.0 OR MIT | prévue au programme (`SOURCES.md` §1), **premier usage** | message de la réponse d'absence (comme Stalwart) |
| `regex` 1.x | MIT OR Apache-2.0 | déjà dans l'arbre | extension `regex` (question Q4) ; Stalwart emploie `fancy-regex` (MIT, à retour arrière) |
| `bumpalo` 3.20, `ahash` 0.8, `hashbrown`, `smallvec`, `hashify`, `memchr`, `encodify` | MIT ou Apache-2.0 | déjà dans l'arbre | arène bornée de l'exécution, tables du compilateur |

`cargo deny check licenses` à chaque sous-lot. Aucune crate cryptographique : les empreintes
des identifiants vus passent par `lyxal_crypto::blake3` (§11.3, règle 3).

---

## 4. Architecture

### 4.1. Répartition entre crates

| Crate | Contenu du lot 10 |
| :--- | :--- |
| `lyxal_mail_proto::sieve` | Compilateur, code compilé vérifié, exécution pas à pas (le moteur s'arrête sur une demande — inclusion, dossier existant, identifiant déjà vu — et reprend avec la réponse, comme Stalwart : aucune entrée-sortie dans le crate), actions, profil d'extensions, bornes, résumé d'un script. Rust pur, sans base. |
| `lyxal_mail_proto::managesieve` | Lecture des commandes (récepteur commun avec IMAP, littéraux `{n+}`), écriture des réponses et des codes (RFC 5804 §1.3), annonce des capacités. |
| `lyxal_mail` (SurrealQL) | Tables `mail_sieve_script`, `mail_sieve_seen` ; réglages ; fonctions publiques et internes (§9.2) ; gardes ; événements ; `fn::mail_delivery_commit`, `fn::mail_recipient_resolve`, `fn::mail_submission_begin` réécrites en place. |
| `lyxal_mail` (Rust) | `sieve` : moteur par nœud (cache des scripts compilés), exécution à la remise, messages produits mis en file ; `managesieve` : session ; `delivery` : étape filtres par compte ; `smtp` : `ereject` ; modèles et wrappers. |
| `apps/lyxal-groupware` | Écoutes `managesieve` servies ; sections `[sieve]` et `[managesieve]` ; retrait du refus « service indisponible » (dernier protocole qui l'employait) ; mesures. |

### 4.2. Interprète (`lyxal_mail_proto::sieve`)

* **API** (noms indicatifs) : `Compiler::new(Profile, CompileLimits).compile(&[u8]) ->
  Result<CompiledScript, CompileError>` ; `CompileError { line, column, kind }` (texte anglais
  stable, comme les réponses de ManageSieve) ; `CompiledScript` possédé et partagé (`Arc`),
  `summary() -> ScriptSummary { requires, redirect, vacation, reject, editheader, include }`
  (constantes lues dans le code compilé : un `redirect` dont la cible est une variable est
  marqué « dynamique ») ; `Runtime::new(Profile, RunLimits)` ;
  `Execution::new(&runtime, &script, &message, envelope)` puis `step() -> Step` avec
  `Step::Finished(Outcome)` ou `Step::Pending(Request)` et `resume(Input)`.
* **Demandes** (`Request`) : `Include { name }` (script personnel), `MailboxExists { names,
  special_use }`, `Duplicate { id_hash, expiry, last }`, `Vacation { id_hash, period }`.
  L'appelant (`lyxal_mail::sieve`) y répond par la base.
* **Issue** (`Outcome`) : liste ordonnée d'actions typées — `Keep { flags }`, `FileInto {
  target (chemin, rôle SPECIAL-USE, identifiant de dossier), create, flags, copy }`,
  `Discard`, `Reject { extended, reason }`, `Redirect { address, copy }`, `Vacation { to,
  from, subject, message: Vec<u8>, period, handle_hash }`, `EditedMessage { bytes }` (après
  `editheader`), identifiants vus à écrire ; erreur d'exécution (`RuntimeError` : borne
  atteinte, inclusion manquante…) ⇒ **garde implicite** (RFC 5228 §2.10.6).
* **Bornes** (§6) passées par l'appelant, jamais lues d'une configuration par le crate.
* **Échéance de temps** : contrôle de l'horloge toutes les 256 instructions (ajout de Lyxal au
  compteur d'instructions de Stalwart), erreur `Deadline` ⇒ garde implicite.

### 4.3. Portage sans `unsafe`

Stalwart emploie `unsafe` pour trois choses : l'arène de scripts inclus (`ScriptArena`,
`UnsafeCell`), la lecture du code compilé sans vérification, et l'allongement de durée de vie de
morceaux du message dans le contexte (`extend`, 3 appels). Réécriture prévue : scripts inclus
rangés dans un `Vec<Arc<CompiledScript>>` de l'exécution et désignés par leur rang ; code
compilé toujours vérifié (`bytecode/verify.rs`, gardé) ; morceaux du message désignés par
positions (`Range<usize>`) dans les octets possédés par l'exécution au lieu de références à
durée de vie allongée. Coût mesuré au sous-lot 10a contre le code d'origine (§12). Aucun
`catch_unwind` : bornes et `Result` partout, `clippy::unwrap_used`, `expect_used`, `panic`
refusés comme dans le reste du crate.

### 4.4. Exécution à la réception (`lyxal_mail::sieve`, étape filtres)

L'étape filtres passe **par compte** (chaque compte a son script) ; l'antivirus et l'anti-spam
restent une fois par message, l'ordre du type est gardé (antivirus → anti-spam → filtres →
index → chiffrement).

1. **Résolution** (`RCPT TO`, inchangée en coût) : `fn::mail_recipient_resolve` rend en plus,
   par compte, `sieve: { script, version } | NONE` (lecture de l'index unique du script actif,
   §8.1) ; la session garde l'adresse de `RCPT TO` d'origine (`rcpt`, sous-adresse comprise)
   dans `RecipientTarget`, pour l'enveloppe de Sieve (`:detail`, `envelope :to`).
2. **Réservation** : `fn::mail_delivery_begin` comme aujourd'hui ; un message déjà remis
   (`duplicate`) s'arrête là : **aucun script n'est rejoué** pour une remise déjà inscrite.
3. **Script** : compte sans script actif → garde (dossier par défaut de la réception : `inbox`,
   ou `junk` en quarantaine DMARC). Sinon, script compilé lu dans le cache du nœud par
   `(script, version)` ; absent : `fn::mail_sieve_prepare` (session système) rend le texte, les
   adresses du compte (pour `vacation`) et, si le script les emploie, les dossiers ; compilation
   puis mise en cache. Un script qui ne compile plus (texte écrit autrement que par
   ManageSieve, profil changé) ⇒ garde, script noté `broken` (`fn::mail_sieve_script_broken`),
   compté.
4. **Exécution** : message lu une fois par `mail-parser` pour tous les comptes (octets rangés :
   nos `Received` et `Authentication-Results` compris, visibles des scripts) ; enveloppe `from`
   (expéditeur de l'enveloppe), `to` (adresse de `RCPT TO` du compte) ; `spamtest` et
   `virustest` lisent les verdicts de la réception ; mémoire de l'exécution réservée sur le
   budget du nœud (classe « réception SMTP ») ; demandes servies par la base entre deux pas.
   Exécution sur le fil de la tâche si la mesure du sous-lot 10c tient l'objectif (§12 : p99
   sous 1 ms), sinon dans un fil bloquant dédié qui échange ses demandes par canal.
5. **Messages produits** (`redirect`, `vacation`) : mis en file **avant** l'inscription, chacun
   avec une clé d'idempotence (empreinte de remise du compte + rang de l'action) : un nouvel
   essai de l'expéditeur, après un échec de l'inscription, rejoue le script et retrouve les
   envois déjà en file sans en créer d'autres (même mécanisme que `forward` et `dsn`, lot 6).
   Une mise en file refusée (limite, redirection extérieure interdite) n'empêche jamais la
   remise : l'action est comptée et la garde implicite est rétablie si elle avait été annulée
   par cette action (RFC 5228 §2.10.6).
6. **Inscription** : `fn::mail_delivery_commit` réécrite (§8.3) : 0 à 8 cibles par élément
   (dossier par chemin, rôle ou identifiant, `create`, drapeaux et mots-clés), identifiants vus
   écrits dans la même transaction, fiche d'idempotence toujours écrite. 0 cible (`discard`,
   `reject`) : rien n'est inscrit ni écrit dans le stockage, le contenu réservé est rendu.
7. **Index** : termes calculés une fois par message ; un compte dont le script a modifié le
   message (`editheader`) a ses termes recalculés sur sa copie ; contenu partagé par plusieurs
   dossiers du compte : un seul document d'index (lot 9, un document par contenu).
8. **Réponse SMTP** (décision S8 inchangée : une réponse par transaction) : tous les comptes
   servis → `250` ; **tous** les comptes en `reject` / `ereject` (et ni adresse de retour ni
   transfert d'alias dans la transaction) → `550 5.7.1` suivi de la raison assainie (ASCII
   imprimable, 200 caractères) ; mélange → `250` et refus traités selon la question Q3.

Chemins concernés : réception du port 25, route locale du worker d'envoi (même chemin
`Reception`), messages remis sur l'adresse de retour d'un dépôt authentifié. **Non concernés** :
dépôt du titulaire (`APPEND`, dépôt authentifié), avis composés par le serveur et déposés dans
la boîte de l'expéditeur (`DsnComposer`), copies et déplacements IMAP.

### 4.5. Messages produits et envoi

| Action | Origine de l'envoi | Enveloppe | En-têtes | Règles |
| :--- | :--- | :--- | :--- | :--- |
| `redirect` | `redirect` (nouvelle) | `MAIL FROM:<rp=<jeton>@<domaine de l'adresse du compte>>` (adresse de retour du lot 6, aucune réécriture SRS) | message rangé (ou modifié par `editheader`) avec notre `Received` en tête ; ni signature DKIM ni ARC (lot 7), comme le transfert d'alias | cible locale : route locale (le script du compte cible s'exécute à son tour) ; cible extérieure : réglage `sieve_redirect_external` de l'organisation (question Q1), refus `MAIL_SIEVE_REDIRECT_FORBIDDEN` ; limite `forward_messages_per_day` de l'organisation (partagée avec les transferts d'alias) ; avis d'échec vers l'expéditeur d'origine **seulement** s'il était authentifié (règle de 6f) ; aucun `redirect` d'un message rangé en « Junk » par la réception ni (lot 11) jugé indésirable |
| `vacation` | `vacation` (nouvelle) | `MAIL FROM:<>` (RFC 5230 §5.1, RFC 3834) | `From` : adresse du compte qui a reçu, ou `:from` si `fn::mail_sender_allowed` l'accepte (sinon adresse du compte) ; `Auto-Submitted: auto-replied`, `In-Reply-To`, `References`, sujet `Auto: <sujet>` par défaut ; signé DKIM par le worker (domaine d'auteur de l'installation) | destinataire = expéditeur de l'enveloppe ; jamais vers `<>`, `MAILER-DAEMON`, `owner-*`, `*-request`, un message `Auto-Submitted` autre que `no`, `Precedence: bulk/list/junk`, `List-*`, `X-Auto-Response-Suppress`, un message dont aucune adresse du compte (ou de `:addresses`) n'est dans `To`, `Cc`, `Bcc`, `Resent-*` (RFC 5230 §4.5, contrôles portés de Stalwart) ; ni pour un message en « Junk », ni (lot 11) indésirable, ni à une adresse du compte lui-même ; une réponse par expéditeur et par période (`:days` de 1 à 30, 7 par défaut ; `:seconds` au-dessus du minimum de l'organisation) ; compte dans `messages_per_day` du compte, limite atteinte : réponse sautée et comptée |
| `fcc` de `vacation` (RFC 8580) | — | — | copie de la réponse rangée dans le dossier nommé (rôle `sent` par défaut), inscrite par le service de dépôt au nom du compte | même contrôle de dossier que `fileinto` |

Événements `mail.submission.*` inchangés (un par destinataire, origine `redirect` ou `vacation`
dans la charge, ni adresse ni texte). Mesures : redirections et réponses faites, sautées par
motif (`limit`, `forbidden`, `junk`, `list`, `auto`, `period`, `loop`).

**Anti-boucle.** (a) `redirect` refusé si le message porte déjà 3 `Received` écrits par nos
nœuds (nom `smtp.hostname`) ou plus de 30 `Received` en tout ; la réception refuse déjà au-delà
de 50 (`554 5.4.6`). (b) Réponse d'absence jamais vers une réponse automatique (RFC 3834) ni vers
nos propres adresses. (c) Une redirection vers une adresse du compte lui-même est ignorée
(garde). (d) Bornes par exécution : `max_redirects` et `max_out_messages` (§6).

### 4.6. ManageSieve (`lyxal_mail::managesieve`, servi par l'hôte)

* Écoutes `protocol = "managesieve"` : port 4190 en `starttls` seulement (G7) ; ALPN
  `managesieve`. Avant TLS : `CAPABILITY` avec `STARTTLS` et `SASL ""`, `AUTHENTICATE` refusé
  `NO (ENCRYPT-NEEDED)` ; après `STARTTLS`, capacités renvoyées d'office (RFC 5804 §2.2).
* Capacités : `IMPLEMENTATION "Lyxal"` (aucun numéro de version, comme l'accueil SMTP),
  `VERSION "1.0"`, `SASL "PLAIN"`, `SIEVE "<extensions du profil>"`, `MAXREDIRECTS "<n>"`,
  `OWNER` après authentification ; ni `NOTIFY` (Q6) ni `LANGUAGE`.
* Commandes : `AUTHENTICATE "PLAIN"` (réponse initiale ou continuation), `STARTTLS`, `LOGOUT`,
  `CAPABILITY`, `HAVESPACE`, `PUTSCRIPT`, `LISTSCRIPTS`, `SETACTIVE` (`""` désactive),
  `GETSCRIPT`, `DELETESCRIPT`, `RENAMESCRIPT`, `CHECKSCRIPT`, `NOOP`, `UNAUTHENTICATE`.
  Codes : `QUOTA/MAXSCRIPTS`, `QUOTA/MAXSIZE`, `QUOTA`, `NONEXISTENT`, `ACTIVE`,
  `ALREADYEXISTS`, `WARNINGS` (ex. redirection extérieure interdite par l'organisation, cible
  écrite en dur), `TRYLATER`, `ENCRYPT-NEEDED`, `AUTH-TOO-WEAK`.
* Authentification commune du lot 8 (`MailAuthenticator`) : mot de passe d'application de
  protocole `managesieve`, permission de la question Q7 ; session SurrealDB **au nom de
  l'utilisateur** pour toutes les fonctions de scripts ; trois échecs → `BYE`.
* `PUTSCRIPT` / `CHECKSCRIPT` : nom mis en forme NFC en Rust (comme `CREATE` d'IMAP), script
  compilé par le profil de l'organisation **avant** tout appel d'écriture (erreur rendue avec
  sa ligne et sa colonne, `NO "line 12: ..."`), puis `fn::mail_sieve_script_put` avec le résumé.
  Littéraux `{n+}` (exigés par la RFC 5804 §1.4) jusqu'à `sieve_max_script_bytes` de
  l'organisation, mémoire réservée sur le budget avant lecture ; au-delà : `NO (QUOTA/MAXSIZE)`
  et littéral lu sans être gardé.
* Bornes : lignes de 8 Kio, commandes de 4 Kio avant authentification, 5 connexions par compte
  et par nœud, 300 s d'inactivité (déjà réglé par l'hôte), 120 commandes par minute et par
  compte (retard, aucun refus). Journal : une ligne par session et par authentification (réseau
  masqué, issue) ; ni nom de script, ni contenu, ni adresse.

### 4.7. Chiffrement des boîtes (P15)

L'étape filtres reste avant le chiffrement : rien ne change pour le niveau A. Niveau B (lot 12
bis, chiffrement OpenPGP à la remise) : le script s'exécute sur le clair avant chiffrement, comme
l'index. Niveau C (bout en bout) : un message déjà chiffré par l'expéditeur n'expose que ses
en-têtes ; les tests `body` et `mime` voient le texte chiffré, aucun contrat de ce lot ne suppose
le corps lisible. Les scripts et le texte des réponses d'absence sont des réglages de
l'utilisateur, pas du courrier : rangés en base (question Q5).

---

## 5. Extensions Sieve

### 5.1. Retenues (annoncées dans `SIEVE`)

| Extension (`require`) | RFC | Remarques |
| :--- | :--- | :--- |
| base : `keep`, `discard`, `redirect`, `stop`, `if`, tests `address`, `header`, `exists`, `size`, `allof`, `anyof`, `not` ; comparateurs `i;octet`, `i;ascii-casemap` | 5228 | `redirect` soumis au §4.5 |
| `fileinto`, `envelope`, `encoded-character` | 5228 | |
| `comparator-i;ascii-numeric`, `relational` | 4790, 5231 | |
| `subaddress` | 5233 | séparateur du domaine (`+` ou aucun) remis par l'appelant, non fixé dans le crate |
| `copy` | 3894 | |
| `body` | 5173 | texte lu jusqu'à `max_body_bytes` (§6), au-delà ignoré |
| `imap4flags` | 5232 | drapeaux système et mots-clés soumis aux règles du lot 8 (`fn::mail_keyword_pattern`, limites) |
| `variables` | 5229 | |
| `vacation`, `vacation-seconds` | 5230, 6131 | §4.5 |
| `date`, `index` | 5260 | |
| `mailbox` (`:create`, `mailboxexists`), `special-use`, `mailboxid` | 5490 §2, 8579, 9042 | chemins `/` du modèle (lot 4), noms NFC |
| `duplicate` | 7352 | |
| `include` (`:personal`, `return`, `global` de variables) | 6609 | `:global` refusé à la compilation (Q10) ; 3 niveaux, 6 inclusions |
| `reject`, `ereject` | 5429 | §4.4 point 8, question Q3 |
| `editheader` | 5293 | en-têtes protégés : `Received`, `Authentication-Results`, `DKIM-Signature`, `ARC-*`, `Return-Path`, `Auto-Submitted` |
| `mime`, `foreverypart`, `extracttext`, `replace`, `enclose` | 5703 | `foreverypart` imbriqué 3 fois au plus |
| `environment` | 5183 | `domain`, `host` (`smtp.hostname`), `location` = `MS`, `phase` = `during`, `name` = `Lyxal`, `remote-host` et `remote-ip` non rendus |
| `ihave` | 5463 | |
| `regex` | brouillon `draft-ietf-sieve-regex-01` | moteur de la question Q4 |
| `spamtest`, `spamtestplus`, `virustest` | 5235 | jusqu'au lot 11 : « non analysé » ; `virustest` : sain (un message infecté est refusé avant) |
| `fcc` | 8580 | avec `vacation` seulement (Q6) |

### 5.2. Refusées (erreur à la compilation, jamais annoncées)

| Extension | RFC | Raison |
| :--- | :--- | :--- |
| `enotify` | 5435 | question Q6 |
| `envelope-dsn`, `redirect-dsn`, `envelope-deliverby`, `redirect-deliverby` | 6009 | le port 25 n'accepte pas les paramètres DSN (lot 5) ; aucun `DELIVERBY` |
| `convert` | 6558 | aucune conversion de pièces jointes |
| `extlists` | 6134 | aucune liste extérieure |
| `mboxmetadata`, `servermetadata` | 5490 §3, §4 | pas de `METADATA` IMAP |
| `imapsieve` | 6785 | scripts à la réception seulement |
| `include :global` | 6609 | question Q10 |
| `vnd.stalwart.expressions`, `vnd.stalwart.while`, fonctions extérieures | — | propres aux scripts d'administration de Stalwart |

---

## 6. Bac à sable : bornes et réglages

**Réglages de l'hôte** (`[sieve]`, protègent le nœud ; contrôlés au démarrage) :

| Réglage | Défaut | Bornes | Stalwart (défaut) |
| :--- | -: | :--- | :--- |
| `max_instructions` | 10 000 | 1 000 à 1 000 000 | `cpu_limit` 5 000 |
| `max_memory_bytes` (arène d'une exécution, réservée sur le budget) | 2 Mio | 256 Kio à 32 Mio | 32 Mio |
| `deadline_ms` (échéance d'une exécution, demandes à la base non comprises) | 200 | 10 à 5 000 | aucune |
| `max_body_bytes` (texte lu par `body`, `extracttext`) | 1 Mio | 64 Kio à 16 Mio | — |
| `max_variable_bytes` | 4 096 | 256 à 65 536 | 4 096 |
| `max_string_bytes`, `max_header_bytes` | 4 096, 1 024 | — | idem |
| `max_nested_blocks`, `max_nested_tests`, `max_nested_foreverypart` | 15, 15, 3 | — | idem |
| `max_match_variables`, `max_local_variables` | 30, 128 | — | idem |
| `max_includes`, `max_nested_includes` | 6, 3 | — | idem |
| `max_out_messages` (redirections, réponse d'absence) par exécution | 3 | 0 à 10 | 3 |
| `cache_scripts` (scripts compilés gardés par nœud) | 10 000 | 0 à 1 000 000 | — |

**Réglages de l'organisation** (`mail_settings`, plafonnés par l'installation, question Q9) :

| Réglage | Défaut | Bornes |
| :--- | -: | :--- |
| `sieve_max_scripts` (par compte) | 32 | 1 à 256 |
| `sieve_max_script_bytes` | 64 Kio | 1 Kio à 1 Mio |
| `sieve_max_total_bytes` (par compte) | 1 Mio | 64 Kio à 16 Mio |
| `sieve_max_redirects` (par message ; 0 : aucune) | 3 | 0 à 10 |
| `sieve_redirect_external` | `false` (Q1) | — |
| `sieve_vacation_min_seconds` | 86 400 (1 jour, RFC 5230 §4.1) | 3 600 à 2 592 000 |
| `sieve_duplicate_max_seconds` | 604 800 (7 jours) | 3 600 à 2 592 000 |

Une borne atteinte pendant l'exécution (instructions, mémoire, échéance, inclusion manquante)
⇒ erreur, **garde implicite**, compte rendu (`sieve.errors` par motif), aucune action déjà
décidée n'est appliquée (actions appliquées seulement à la fin d'une exécution réussie,
comme Stalwart). Scripts non comptés dans le quota de courrier du compte (Q9).

---

## 7. Droits, événements, isolement

* **Droits** : scripts du titulaire seulement (lecture, écriture, activation), sous sa session
  (ManageSieve, plus tard JMAP) ; compte de service `mail.worker` et session système pour la
  remise ; **jamais** l'administrateur (`mail.domain.manage`) pour le texte (M11). Question Q2 :
  l'administrateur voit-il, sans texte ni adresse, qu'un compte a un script actif qui redirige
  vers l'extérieur ?
* **Règle de lecture par fiche** (P1) : `mail_sieve_script` porte `tenant` et `owner` recopiés,
  même permission `select` que `mail_message` ; `mail_sieve_seen` lisible par la session
  système et le compte de service seulement.
* **Événements** (`fn::event_publish` depuis `DEFINE EVENT` sur `mail_sieve_script`, sans nom de
  script, sans texte, sans adresse) : `mail.sieve.activated` (`tenant`, `account`, `script`,
  `redirect`, `redirect_dynamic`, `vacation`, `reject`, `at`) à l'activation ou au changement du
  texte du script actif ; `mail.sieve.deactivated` (`tenant`, `account`, `script`, `at`). Usage
  attendu : avertir le titulaire qu'une règle de redirection vient d'être posée (signe classique
  d'un compte volé), par `lyxal_notification`, qui s'y abonne s'il le souhaite (§5.6.1 : le
  courrier ne connaît pas ses consommateurs). Exécuter un script ne publie rien (I29).
* **Organisations** : toutes les tables rattachées à `tenant` (`REFERENCE ON DELETE CASCADE`) ;
  la purge d'un compte supprimé retire ses scripts et ses identifiants vus
  (`fn::mail_account_purge_step`).

---

## 8. Données (SurrealQL)

### 8.1. Tables (`schema/21_mail_sieve_script.surql`, `schema/22_mail_sieve_seen.surql`)

`mail_sieve_script` — `TYPE NORMAL SCHEMAFULL`, identifiant `mail_sieve_script:s<UUID v7>` :

| Champ | Type | Règle |
| :--- | :--- | :--- |
| `tenant`, `account`, `owner` | liens | recopiés, immuables |
| `name` | chaîne | 1 à 128 caractères, NFC, sans caractère de contrôle ; `vacation` réservé au lot 12 (comme Stalwart) |
| `name_key` | chaîne calculée (`VALUE string::lowercase(name)`) | index unique `(account, name_key)` : noms comparés sans la casse, comme Stalwart |
| `content` | chaîne | texte du script (Q5), taille en octets `array::len(<array><bytes>content)` ≤ `sieve_max_script_bytes` |
| `size` | entier calculé | octets |
| `version` | entier | +1 à chaque écriture du texte ; clé du cache des nœuds |
| `summary` | objet typé | `{ requires: array<string>, redirect, redirect_dynamic, vacation, reject, editheader, include }` remis par Rust à l'écriture |
| `active` | booléen | |
| `active_account` | calculé (`VALUE IF active { account } ELSE { NONE }`) | **index unique** : un script actif par compte (vérifié sur `surreal` 3.3.4 : plusieurs `NONE` admis, un second actif refusé, bascule dans une transaction acceptée) |
| `broken` | objet facultatif | `{ version, at }` posé par la remise quand le texte ne compile plus ; effacé à la réécriture |
| `created_at`, `updated_at` | dates | |

`mail_sieve_seen` — identifiants déjà vus de `duplicate` et `vacation` :
`mail_sieve_seen:⟨<clé du compte>_<empreinte BLAKE3 hexadécimale de 32 caractères>⟩`, `tenant`,
`account`, `expires_at` (index pour la purge), `delivery` (remise qui l'a réservé) ; lu et réservé
pour une remise par `fn::mail_sieve_seen_claim` (une transaction, 15 minutes au plus), échéance
de la période écrite par `fn::mail_delivery_commit`, purgé par la maintenance ; fermé à
l'écriture directe. `mail_delivery` garde la raison d'un refus de filtre (`rejected`).

`mail_settings` : réglages de §6 (organisation plafonnée par l'installation).

### 8.2. Gardes

Événement de garde de `mail_sieve_script` (`fn::mail_write_refusal`) : `tenant`, `account`,
`owner` immuables ; compte désactivé ou en suppression → écritures refusées sauf exploitation ;
`version` ne fait qu'augmenter ; `content` et `summary` changent ensemble ; nombre et volume par
compte contrôlés **aussi** par la garde (une écriture directe ne contourne pas les limites).

### 8.3. Fonctions réécrites en place (zéro dette, tous les appelants mis à jour)

| Fonction | Changement |
| :--- | :--- |
| `fn::mail_recipient_resolve` | `accounts: [{ account, quota_full, sieve: { script, version } \| NONE }]` |
| `fn::mail_delivery_commit` | `role` remplacé par `targets` (0 à 8) : `{ mailbox?, path?, special_use?, create (faux), seen, flagged, answered, draft, deleted, keywords }` ; défaut : `[{ special_use: "inbox" }]` ; cible absente sans `create` → boîte de réception (RFC 5228 §4.1 : erreur ⇒ garde) ; un même dossier nommé deux fois → une seule inscription, drapeaux réunis ; `sieve: { seen: [{ hash, expires_at }] }` ; résultat par élément `{ messages: [{ message, uid, mailbox }], duplicate, discarded }` ; contrôle allégé par `fn::validation_checks_report` gardé (décisions S12, P4) |
| `fn::mail_delivery_begin` | inchangée ; reprise : un contenu réservé dont l'élément est rendu sans cible est libéré dans la transaction de l'inscription |
| `fn::mail_submission_begin` | origines `redirect` et `vacation` (session système, `mail.worker`) : clé d'idempotence exigée ; `redirect` : destinataire extérieur refusé si `sieve_redirect_external` est faux (`MAIL_SIEVE_REDIRECT_FORBIDDEN`), compté dans les transferts du jour ; `vacation` : expéditeur `<>`, `From` contrôlé par `fn::mail_sender_allowed`, compté dans les messages du compte |
| `fn::mail_account_purge_step`, `fn::mail_delivery_purge` | scripts et identifiants vus du compte ; identifiants vus échus |

Appelants Rust à mettre à jour : `DeliveryPipeline`, `MailIngest::receive`, `Reception`
(route locale, adresses de retour), `DsnComposer` (cible `inbox`), modèles `DeliveryItem`,
`ResolvedRecipient`, essais `reception.rs`, `returns.rs`, `outbound.rs`, `delivery.rs`.

---

## 9. Contenu exigé par `AGENTS.md` §3

### 9.1. Fonctions de `lyxal_core` réutilisées

* Fonctions appelées souvent (ManageSieve, remise) : `fn::validation_fields_execute` avec
  `fn::validation_record`, `fn::validation_required_string`, `fn::validation_string_length`,
  `fn::validation_integer_range`, `fn::validation_boolean`, `fn::validation_enum`,
  `fn::validation_array_length`, `fn::validation_array_of_strings`,
  `fn::validation_max_serialized_length`, `fn::validation_hexadecimal` (empreintes),
  `fn::validation_regex` (nom : refus de `[\x00-\x1F\x7F-\x9F  ]`),
  `fn::validation_email` (adresse d'une redirection).
* Réglages (`fn::mail_settings_set`) : moteur `fn::validation_object_execute`, comme aujourd'hui.
* Élément de `fn::mail_delivery_commit` : primitives appelées directement et
  `fn::validation_checks_report` (forme déjà décidée pour cette fonction, S12 et P4 : aucune
  décision nouvelle).
* Nettoyage : `fn::sanitize_object_execute` (`trim` du nom ; la forme NFC est faite en Rust,
  `lyxal_core` n'ayant pas de primitive NFC, besoin déjà signalé au lot 8).
* **Aucun besoin nouveau du Core.** Compilation et exécution Sieve sont en Rust (langage
  extérieur et traitement d'un message, §10 des standards).

### 9.2. Fonctions SurrealQL nouvelles (`$params: object`, `fn::result_ok` / `fn::error_result`, `COMMENT`)

| Fonction | Droit | Paramètres → résultat |
| :--- | :--- | :--- |
| `fn::mail_sieve_script_list` | titulaire | `{ account? }` → `{ items: [{ script, name, active, size, version, broken, updated_at }] }` (32 par défaut, 256 au plus, sans texte) |
| `fn::mail_sieve_script_get` | titulaire ; session système, `mail.worker` | `{ script }` ou `{ account?, name }` → `{ script, name, content, active, size, version, summary }` |
| `fn::mail_sieve_script_put` | titulaire | `{ account?, name, content, summary, version? (attendue : sinon MAIL_SIEVE_VERSION_CONFLICT) }` → `{ script, created, version }` ; crée ou remplace par nom ; nombre, taille et volume contrôlés ; écriture vérifiée (`MAIL_WRITE_FORBIDDEN`) |
| `fn::mail_sieve_script_space` | titulaire | `{ account?, name, size }` → `{ allowed, code }` (`HAVESPACE` : `MAIL_SIEVE_SCRIPT_LIMIT`, `_TOO_LARGE`, `MAIL_SIEVE_SPACE_EXCEEDED`) |
| `fn::mail_sieve_script_activate` | titulaire | `{ account?, script \| NONE }` → `{ active: script \| NONE, previous }` (une transaction : l'ancien désactivé, le nouveau activé ; script `broken` refusé) |
| `fn::mail_sieve_script_rename` | titulaire | `{ script, name }` → `{ script, name }` (`MAIL_SIEVE_SCRIPT_EXISTS`) |
| `fn::mail_sieve_script_delete` | titulaire | `{ script }` → `{ script }` ; script actif : `MAIL_SIEVE_SCRIPT_ACTIVE` ; `DELETE … RETURN BEFORE` vérifié |
| `fn::mail_sieve_prepare` | session système, `mail.worker` | `{ account, script, version, content (faux si le nœud l'a), mailboxes (faux) }` → `{ content?, version, addresses: [adresses du compte et alias qui le désignent], separator, mailboxes?: [{ id, path, role }] }` ; version changée entre-temps : la plus récente rendue |
| `fn::mail_sieve_seen_claim` | session système, `mail.worker` | `{ account, delivery_key, hash, expires_at }` → `{ seen }` : vu (inscrit, ou réservé par une autre remise, non échu), sinon réservé pour cette remise (15 minutes au plus) ; lecture et écriture dans une transaction (conflit rejoué par l'appelant) |
| `fn::mail_sieve_script_broken` | session système, `mail.worker` | `{ script, version }` → `{ marked }` (rien si la version a changé) |

Fonctions internes nouvelles : `fn::mail_sieve_limits` (réglages effectifs), `fn::mail_sieve_owner_check`
(compte du titulaire, `fn::mail_can` une fois par appel), `fn::mail_delivery_targets` (cibles
d'un élément → dossiers, création des parents par `fn::mail_mailbox_ensure`), `fn::mail_sieve_seen_purge`.
Chaque fonction sous 300 lignes ; `fn::mail_delivery_commit` découpée en conséquence.

### 9.3. Types Rust

`lyxal_mail::models::sieve` (`#[derive(SurrealValue)]`, wrappers `store.call_fn` d'une ligne) :
`SieveScriptListParams` / `SieveScriptPage` (`SieveScriptRow`) ; `SieveScriptGetParams` /
`SieveScriptRecord` ; `SieveScriptPutParams` / `SieveScriptPutResult` ; `SieveSpaceParams` /
`SieveSpaceResult` ; `SieveActivateParams` / `SieveActivateResult` ; `SieveRenameParams` /
`SieveRenameResult` ; `SieveDeleteParams` / `SieveDeleteResult` ; `SievePrepareParams` /
`SievePrepared` ; `SieveSeenClaimParams` / `SieveSeenClaim` ; `SieveBrokenParams` /
`SieveBrokenResult` ; `ScriptSummary` (miroir du résumé de `lyxal_mail_proto`). Réécrits :
`DeliveryItem.targets: Vec<DeliveryTarget>`, `DeliveryItem.sieve: Option<DeliverySieve>`,
`DeliveryItemResult.messages`, `RecipientAccount.sieve: Option<ActiveSieve>`,
`RecipientTarget.rcpt`, `SubmissionOrigin::{Redirect, Vacation}`. `DeliveryRole` disparaît
(zéro dette : remplacé par la cible par défaut de la réception).

`lyxal_mail::sieve` : `SieveEngine` (cache `(script, version)` → `Arc<CompiledScript>`, borné
par `cache_scripts`, retrait du plus ancien), `SieveSettings` (section `[sieve]`),
`FilterPlan` (par compte : cibles, abandon, rejet, messages produits, identifiants vus, message
modifié), `SieveMetrics`. `lyxal_mail::managesieve` : `ManageSieveHandler`, `ManageSieveConfig`,
`ManageSieveMetrics`, `errors` (traduction code par code des `MAIL_*` en réponses).
`lyxal_mail_proto` : `sieve::{Compiler, CompileError, CompiledScript, ScriptSummary, Profile,
CompileLimits, RunLimits, Runtime, Execution, Step, Request, Input, Outcome, Action}`,
`managesieve::{Command, Request, Response, ResponseCode, Capabilities}`.

### 9.4. Codes d'erreur nouveaux (master data, thème nouveau `error/filtres/`, fr / en)

| Code | Sens | Réponse ManageSieve | À réessayer |
| :--- | :--- | :--- | :-: |
| `MAIL_SIEVE_SCRIPT_NOT_FOUND` | script absent ou invisible | `NO (NONEXISTENT)` | non |
| `MAIL_SIEVE_SCRIPT_EXISTS` | nom déjà pris (renommage) | `NO (ALREADYEXISTS)` | non |
| `MAIL_SIEVE_SCRIPT_ACTIVE` | suppression du script actif | `NO (ACTIVE)` | non |
| `MAIL_SIEVE_SCRIPT_LIMIT` | nombre de scripts atteint | `NO (QUOTA/MAXSCRIPTS)` | non |
| `MAIL_SIEVE_SCRIPT_TOO_LARGE` | script plus grand que permis | `NO (QUOTA/MAXSIZE)` | non |
| `MAIL_SIEVE_SPACE_EXCEEDED` | volume des scripts du compte atteint | `NO (QUOTA)` | non |
| `MAIL_SIEVE_NAME_INVALID` | nom vide, trop long, caractère interdit, `vacation` | `NO` | non |
| `MAIL_SIEVE_SCRIPT_INVALID` | script qui ne compile pas (rendu par Rust, détail `{ line, column }`) ou script `broken` à l'activation | `NO "<ligne>: <erreur>"` | non |
| `MAIL_SIEVE_VERSION_CONFLICT` | texte changé entre lecture et écriture | `NO (TRYLATER)` | oui |
| `MAIL_SIEVE_REDIRECT_FORBIDDEN` | redirection extérieure interdite par l'organisation | (remise : action sautée et comptée) | non |

Codes réutilisés : `MAIL_INVALID_PARAMETERS`, `MAIL_PERMISSION_DENIED`, `MAIL_WRITE_FORBIDDEN`,
`MAIL_ACCOUNT_NOT_FOUND`, `MAIL_ACCOUNT_DISABLED`, `MAIL_MAILBOX_NOT_FOUND`, `MAIL_KEYWORD_LIMIT`,
`MAIL_SEND_LIMIT_EXCEEDED`. Code inattendu côté ManageSieve : `NO (TRYLATER)` compté
(`unexpected_codes`). 65 → 75 codes `MAIL_*`.

### 9.5. Besoins signalés au CTO

* **Cryptographie** : aucun besoin nouveau (BLAKE3 de `lyxal_crypto` pour les empreintes ; DKIM
  des réponses par le worker existant ; TLS de l'écoute par `lyxal_crypto::tls_server_config`).
* **Core** : aucun nouveau.
* **Dépendances** : `mail-builder` 2.0.1 (premier usage, déjà prévue par le programme) ; `regex`
  devient dépendance directe de `lyxal_mail_proto` (déjà dans l'arbre) si Q4 est retenue, sinon
  `fancy-regex` (MIT, nouvelle).
* **Nouvelle source figée** (P14) : Pigeonhole (question Q11).

---

## 10. Sous-lots

Chaque sous-lot est une PR qui compile, passe ses essais et met à jour `README.md`,
`ROADMAP.md` et `SOURCES.md`.

| Sous-lot | Contenu | Crates | Taille |
| :- | :--- | :--- | :-: |
| **10a — Interprète** | `lyxal_mail_proto::sieve` porté de `crates/sieve` (§3), sans `unsafe` (§4.3), profil d'extensions (§5), bornes et échéance (§6), résumé ; parties non retenues non portées ; dépendance `mail-builder` ; extension d'essai Lyxal et suite Pigeonhole (§11.3) ; cibles de fuzzing `sieve_compile`, `sieve_run` ; mesures de compilation et d'exécution (§12) | `lyxal_mail_proto` | L |
| **10b — Socle SurrealQL** | tables, réglages, gardes, événements, fonctions §9.2, réécritures §8.3 (`mail_recipient_resolve`, `mail_delivery_commit`, `mail_submission_begin`, purges) avec mise à jour des appelants Rust ; erreurs `error/filtres/` ; banc `tests/filtres.test.surql` ; mesure du coût de la résolution et de l'inscription multi-dossiers sur `surreal` 3.3.4 | `lyxal_mail` | M |
| **10c — Filtres à la réception** | `lyxal_mail::sieve` (moteur, cache, exécution, messages produits) ; étape filtres par compte ; `redirect`, `vacation`, `fcc` par la file ; `reject` / `ereject` dans la session SMTP et la route locale ; index d'un message modifié ; section `[sieve]` de l'hôte ; mesures | `lyxal_mail`, hôte | L |
| **10d — ManageSieve** | `lyxal_mail_proto::managesieve` (syntaxe portée, littéraux `{n+}`) ; `lyxal_mail::managesieve` (session, opérations réécrites) ; `required_permission` ; écoutes servies, section `[managesieve]`, retrait de `UnavailableHandler` ; cible de fuzzing `managesieve_request` | `lyxal_mail_proto`, `lyxal_mail`, hôte | M |
| **10e — Conformité, mesures, documentation** | suite Pigeonhole et oracle `sieve-test`, clients ManageSieve indépendants (§11.3), mesures de bout en bout (§12), `README.md`, `ROADMAP.md`, `SOURCES.md` définitifs, suppression de ce plan | tous | S |

Ordre : 10a et 10b en parallèle ; 10c après les deux ; 10d après 10a et 10b ; 10e en dernier.

---

## 11. Essais

### 11.1. Banc SurrealQL (`tests/filtres.test.surql`, `scripts/ci/test_lyxal_modules.py`)

Chaque fonction nouvelle ou réécrite appelée sous : session système, compte de service,
titulaire, autre membre, administrateur, autre organisation. Cas : création, remplacement par
nom, version attendue (conflit) ; nom invalide, `vacation`, casse (doublon refusé) ; limites de
nombre, de taille, de volume (fonction **et** écriture directe refusées par la garde) ; un seul
actif (activation qui bascule, désactivation, script `broken` refusé) ; suppression de l'actif
refusée ; renommage vers un nom pris ; texte invisible de l'administrateur et d'un autre membre ;
`prepare` refusé au titulaire ; identifiants vus (écrits par l'inscription, lus, échus, purgés) ;
inscription multi-dossiers (rôle, chemin, identifiant, `create` avec parents, dossier absent →
boîte de réception, même dossier deux fois, drapeaux et mots-clés, limite des mots-clés), sans
cible (contenu libéré, fiche d'idempotence posée, nouvel essai `duplicate`) ; résolution avec
`sieve` ; origines `redirect` (externe interdit, permis, limite du jour) et `vacation`
(`From` contrôlé) ; événements publiés une fois, sans nom ni texte ; écritures filtrées
(`MAIL_WRITE_FORBIDDEN`) ; purge d'un compte et suppression d'une organisation.

### 11.2. Essais Rust

* `lyxal_mail_proto::sieve` : exemples des RFC de chaque extension retenue ; extensions refusées
  à la compilation ; erreurs avec ligne et colonne ; bornes (instructions, mémoire, échéance,
  imbrication, inclusions, redirections) ⇒ erreur, jamais de panique ; résumé ; contrôles de la
  réponse d'absence (listes, `Auto-Submitted`, adresses) ; `editheader` sur en-têtes protégés ;
  identité des actions entre code porté et code d'origine sur un corpus de scripts (essai
  différentiel du sous-lot 10a, hors dépôt) ; fuzzing (`sieve_compile`, `sieve_run`).
* `lyxal_mail_proto::managesieve` : chaque commande, littéraux `{n}` et `{n+}`, chaînes
  échappées, lignes trop longues, réponses et codes ; fuzzing (`managesieve_request`).
* `lyxal_mail` (`tests/it/sieve.rs`, base embarquée, faux MX du lot 6) : `fileinto` (chemin,
  rôle, identifiant, `:create`), `imap4flags`, `discard`, `reject` d'un seul et de tous les
  comptes (`550` vs `250`), `ereject`, `redirect` local (script du compte cible exécuté) et
  extérieur (interdit, permis, limite), réponse d'absence (une par période, aucune vers une
  liste, un `<>`, une réponse automatique, un message en « Junk »), `duplicate`, `include`,
  borne atteinte et script cassé ⇒ garde, nouvel essai de l'expéditeur après échec de
  l'inscription ⇒ aucun envoi en double, `editheader` puis index du message modifié, alias vers
  deux comptes aux scripts différents, deux nœuds (script changé sur l'un, nouvelle version
  exécutée par l'autre), aucun texte de script, sujet ni adresse au journal.
* `tests/it/managesieve.rs` (vraies sockets, TLS d'essai) : refus avant TLS, `STARTTLS` et
  capacités renvoyées, authentification (mot de passe d'application `managesieve`, faux,
  révoqué, sans permission, troisième échec), chaque commande et chaque code, script de 64 Kio en
  `{n+}`, script trop grand lu sans être gardé, `CHECKSCRIPT` avec erreur à la bonne ligne,
  limites par compte, `UNAUTHENTICATE`.
* Hôte : écoutes `managesieve` servies, sections `[sieve]` et `[managesieve]` contrôlées, essai
  à deux hôtes étendu (script posé par ManageSieve sur un nœud, exécuté à la réception sur
  l'autre).

### 11.3. Conformité (outils extérieurs, hors CI jusqu'au lot 21, décision P10)

* **Pigeonhole** (Dovecot, `dovecot/pigeonhole`, LGPL-2.1, question Q11) : fichiers `.svtest`
  de sa suite, récupérés par `fetch_sources.sh` (jamais copiés dans le dépôt), lancés par une
  extension d'essai écrite pour Lyxal (`vnd.dovecot.testsuite` : `test`, `test_set`,
  `test_message`, `test_result_*`), compilée seulement pour les essais ; cible : tous les essais
  des extensions retenues passent, écarts écrits un par un dans le `README.md`. Son outil
  `sieve-test` sert d'**oracle différentiel** (mêmes scripts, mêmes messages, actions comparées ;
  sur le modèle de `tools/dkim_oracle/`).
* **ManageSieve** : `sievelib` (Python) et `sieve-connect` (Perl), licences à vérifier au sous-lot
  10e, lancés contre l'hôte par `scripts/conformance/managesieve.sh` ; `imtest`/`sivtest` de
  Cyrus si disponible.
* **Essais réels** (P11, P12 ; tableau de `ROADMAP.md`, ligne « 9, 10 ») : extension Sieve de
  Thunderbird, greffon `managesieve` de Roundcube, scripts réels exportés d'un autre serveur
  (compilés et exécutés à blanc), réponse d'absence reçue chez Gmail et Outlook.com (pas de
  boucle avec leurs propres réponses automatiques).

---

## 12. Objectifs de performance (mesurés aux sous-lots 10a, 10c et 10e)

Machine de mesure : celle des lots 8 et 9 (machine virtuelle de 4 cœurs), puis la machine de
référence demandée par le CTO après le 9f (serveur SurrealDB séparé).

| Mesure | Objectif proposé |
| :--- | :--- |
| Compilation d'un script de 5 Kio (≈ 100 règles) ; de 64 Kio | p95 ≤ 2 ms ; ≤ 50 ms |
| Exécution d'un script de 100 règles `header` / `address` / `fileinto` sur un message de 10 Kio | p99 ≤ 1 ms (sinon fil bloquant dédié, §4.4) |
| Exécution au pire (borne de 10 000 instructions, `body` sur 1 Mio, `regex`) | ≤ échéance de 200 ms, jamais au-delà |
| Portage sans `unsafe` comparé au code d'origine | même ordre de grandeur (écart ≤ 20 %) |
| Remise d'un message à un compte avec script (cache chaud) | écart p95 ≤ 5 ms par rapport à un compte sans script ; au plus un aller-retour de plus à la base (aucun si le script n'emploie ni `vacation`, ni `duplicate`, ni `mailboxexists`) |
| Débit de remise (banc du lot 5) avec 100 % des comptes à script | ≥ 90 % du débit sans script |
| Résolution de `RCPT TO` avec lecture du script actif | écart p95 ≤ 1 ms |
| Réponse d'absence : contrôle des identifiants vus et mise en file | p95 ≤ 30 ms, hors transaction d'inscription |
| ManageSieve : `PUTSCRIPT` de 64 Kio ; `LISTSCRIPTS` de 32 scripts ; `SETACTIVE` | p95 ≤ 150 ms ; ≤ 20 ms ; ≤ 30 ms |
| Mémoire : script compilé de 5 Kio dans le cache ; 10 000 scripts | mesurée ; ≤ 200 Mio par nœud |

---

## 13. Possibilités SurrealDB évaluées

Checklist §13 des standards ; points marqués « vérifié » essayés sur le binaire `surreal` 3.3.4
(base en mémoire, 3 décembre 2026) ; les mesures de coût sont faites au sous-lot 10b.

| Fonction de SurrealDB 3.3.4 | Décision |
| :--- | :--- |
| Champ calculé (`VALUE`) et **index unique** pour « un script actif par compte » (`active_account`) | **utilisé** (vérifié : `NONE` multiples admis, second actif refusé par l'index, bascule de l'actif dans une transaction acceptée) ; même forme que `connect_connection.dedicated_app` de `lyxal_connect` |
| Index unique composé `(account, name_key)` avec `name_key` calculé en minuscules | **utilisé** (noms sans casse, comme Stalwart) |
| Taille en octets d'une chaîne (`array::len(<array><bytes>$s)`) | **utilisé** pour `size` et les limites (vérifié : `é` → 2, `aé😀` → 7 ; `string::len` compte les caractères) |
| Table de relation compte → script | **non retenue** : un lien `record<mail_account>` suffit, aucun parcours de graphe ; le script actif se lit par l'index unique |
| Script actif rangé dans `mail_account` (lien) | **non retenu** : `mail_account` est écrit à chaque message (numéro de modification) ; l'index unique se lit sans toucher cette fiche ; mesuré en 10b, repli possible si la lecture par l'index coûte plus d'1 ms à la résolution |
| `LIVE SELECT` pour invalider les scripts compilés des nœuds | **non retenu** : la version rendue par la résolution sert de clé du cache, qui se met à jour seul ; aucune requête en direct de plus |
| `CHANGEFEED` / `SHOW CHANGES` pour l'historique des scripts | **non retenu** : seule la version courante sert (ManageSieve et JMAP n'exposent pas d'historique) ; les changements de l'actif sont publiés par événements |
| Événements (`DEFINE EVENT`) | **utilisés** : garde de `mail_sieve_script` et publication `mail.sieve.*` par `fn::event_publish` |
| Permissions par table, règle de lecture par fiche (P1) | **utilisées** : même texte que `mail_message` pour `mail_sieve_script` ; `mail_sieve_seen` fermée hors session système et compte de service |
| Transactions | **utilisées** : activation (deux fiches), inscription multi-dossiers et identifiants vus dans la transaction de remise existante |
| Identifiant composé (`⟨<compte>_<empreinte>⟩`) pour `mail_sieve_seen` | **utilisé** : lecture directe par identifiant, sans index ; index `expires_at` pour la purge par lots (même forme que `mail_delivery`) |
| Recherche plein texte, `HNSW` | **non retenus** : rien à chercher dans les scripts |
| Séquences (`DEFINE SEQUENCE`) pour `version` | **non retenues** : compteur propre à chaque script, incrémenté par la fonction d'écriture sous la garde |
| Vues (`DEFINE TABLE … AS SELECT`), index `COUNT` | **non retenus** : 32 scripts au plus par compte, comptés à l'écriture par l'index `(account, name_key)` |
| `FLEXIBLE` | **non retenu** : `summary` a une forme fermée, typée |
| `DEFINE ACCESS` | **non retenu** : sessions existantes (utilisateur, système, compte de service) |

---

## 14. Risques

| Risque | Effet | Parade |
| :--- | :--- | :--- |
| Portage de 21 700 lignes avec retrait de l'`unsafe` (arène, durées de vie) | retard, régression de performance | réécriture limitée aux trois endroits (§4.3) ; essai différentiel contre le code d'origine (10a) ; mesure §12 |
| Script hostile (boucle d'inclusions, expression coûteuse, `body` d'un gros message) | déni de service d'un nœud | instructions, mémoire, échéance, `max_body_bytes`, moteur d'expressions linéaire (Q4) ; garde implicite au-delà |
| Compte volé qui pose une redirection vers l'extérieur | fuite de tout le courrier entrant | redirection extérieure fermée par défaut (Q1), événement `mail.sieve.activated` avec `redirect` (avertissement du titulaire), visibilité de l'administrateur (Q2) |
| Boucles de redirection et de réponses d'absence entre serveurs | tempête de messages | §4.5 anti-boucle, RFC 3834, une réponse par période, limites d'envoi du lot 6 |
| Rétrodiffusion par `reject` | réputation de l'adresse IP | Q3 : refus SMTP quand c'est possible, avis seulement à un expéditeur authentifié |
| `reject` mêlé à d'autres comptes dans une transaction | réponse unique (S8) | Q3 ; documenté |
| Inscription multi-dossiers qui allonge la transaction de remise | débit (objectif C5 déjà non tenu) | 8 cibles au plus ; cas rare ; mesure en 10b |
| Script qui ne compile plus après un changement de profil ou de version | courrier mal classé en silence | garde implicite, `broken` posé et compté, refusé à l'activation ; liste rendue par `fn::mail_sieve_script_list` (le logiciel l'affiche) |
| Compatibilité des logiciels (Thunderbird, Roundcube, K-9/Thunderbird Android) | refus d'un script valide ailleurs | profil proche de Dovecot (extensions les plus employées), essais réels |
| Réponse d'absence envoyée par un message reçu deux fois (deux nœuds en même temps) | double réponse | identifiant vu réservé en base pour la remise avant les envois (`fn::mail_sieve_seen_claim`, une transaction) : une seule remise simultanée le voit non vu ; même règle pour `duplicate` |
| Suite Pigeonhole qui exige des comportements propres à Dovecot | écarts | écarts écrits un par un ; l'oracle tranche |

---

## 15. Questions au CTO

| # | Question | Recommandation |
| :-: | :--- | :--- |
| **Q1** | **Redirection vers l'extérieur.** Un utilisateur peut-il, par un filtre, faire suivre automatiquement son courrier vers une adresse hors de l'organisation ? C'est utile, mais c'est aussi la première chose que fait un pirate qui a volé un mot de passe. | **Fermée par défaut**, ouverte organisation par organisation par l'administrateur (réglage `sieve_redirect_external`) ; redirections entre comptes de l'installation toujours permises. |
| **Q2** | **Visibilité de l'administrateur.** L'administrateur de l'organisation peut-il voir quels comptes ont un filtre actif qui fait suivre le courrier vers l'extérieur (sans voir le texte du filtre ni les adresses) ? | **Oui** : liste des comptes concernés et date d'activation seulement, par une fonction réservée à `mail.domain.manage` ; le texte reste visible du seul titulaire (M11). |
| **Q3** | **Refus d'un message par un filtre** (`reject`). Si tous les destinataires refusent, le serveur expéditeur reçoit un refus immédiat. Si un seul destinataire sur plusieurs refuse, il faut soit envoyer un avis de refus à l'expéditeur (souvent une adresse usurpée : c'est du « courrier en retour » non sollicité, qui nuit à notre réputation), soit ne rien dire. | **Refus immédiat quand tous refusent** ; sinon **avis de refus seulement si l'expéditeur est authentifié** (même règle que les avis des transferts, lot 6), **sinon rien** (message écarté et compté) — écart assumé à la RFC 5429, écrit dans le `README.md`. |
| **Q4** | **Expressions régulières dans les filtres.** Prendre le moteur `regex` (déjà présent, temps de calcul garanti, sans « références arrière » rarement employées) plutôt que celui de Stalwart (`fancy-regex`, plus complet mais qu'un motif malveillant peut faire tourner très longtemps) ? | **`regex`** ; un motif avec références arrière est refusé à l'enregistrement, avec un message clair. |
| **Q5** | **Où ranger le texte des filtres** (qui peut contenir des adresses de correspondants et le texte d'un message d'absence) : dans la base, lisible du seul titulaire, comme l'enveloppe des messages ; ou dans un fichier chiffré du stockage, comme les messages eux-mêmes ? | **Dans la base** (petit, écrit et activé en une seule opération sûre) ; le corps des messages reste seul chiffré. |
| **Q6** | **Notifications par filtre** (`enotify` : un filtre envoie un court avis à une autre adresse quand un message arrive). Les offrir maintenant ? | **Non dans ce lot** : peu employées, autre porte d'envoi à surveiller ; à revoir avec le webmail et `lyxal_notification`. |
| **Q7** | **Quel droit pour gérer ses filtres ?** Le droit actuel « accéder à sa boîte » (`mail.mailbox.access`), ou un droit nouveau « gérer ses filtres » (`mail.sieve.manage`) que l'organisation pourrait retirer à part ? | **Le droit actuel**, avec un mot de passe d'application limité au protocole ManageSieve ; le risque principal (redirection extérieure) est réglé par Q1. |
| **Q8** | **Réponse d'absence « simple »** (dates, objet, texte, sans écrire de filtre). La faire dès ce lot, ou au lot 12 avec JMAP, dont c'est un objet standard (`VacationResponse`) ? | **Au lot 12**, sous la forme d'un filtre `vacation` engendré par le serveur ; ce lot réserve ce nom. D'ici là, la réponse d'absence passe par un filtre Sieve (Thunderbird, Roundcube). |
| **Q9** | **Limites par défaut** : 32 filtres par compte, 64 Kio par filtre, 1 Mio en tout, 3 redirections par message, une réponse d'absence par correspondant et par jour au plus souvent (l'organisation peut descendre jusqu'à une heure) ; filtres **non comptés** dans le quota de courrier. D'accord ? | **Oui**, réglables par l'organisation sous le plafond de l'installation (§6). |
| **Q10** | **Filtres imposés par l'organisation** (exécutés pour tous les comptes avant ou après ceux de l'utilisateur, par exemple « tout message marqué [EXTERNE] va dans un dossier »). Dans ce lot ? | **Non** : avec l'administration du courrier (lot 13) ; `include :global` refusé d'ici là. |
| **Q11** | **Nouvelle source pour les essais** : la suite d'essais de Pigeonhole (le Sieve de Dovecot, licence LGPL-2.1) et son outil `sieve-test` comme juge de comparaison ; récupérés hors du dépôt comme `imaptest`, jamais copiés ni livrés. Accord pour la figer (P14) ? | **Oui** (commit figé au sous-lot 10a, inscrit dans `SOURCES.md`). |
| **Q12** | **Filtres sur les messages que l'utilisateur range lui-même** (copie par son logiciel, `imapsieve`) et sur les avis d'échec que le serveur dépose dans sa boîte. Les appliquer ? | **Non** : filtres seulement sur le courrier reçu (port 25, entre organisations, adresses de retour). |

Décisions validées par le CTO le 2026-12-03 (numérotées pour le suivi ; recommandations de Q1 à Q12 retenues) : **V1** interprète porté de Stalwart dans
`lyxal_mail_proto::sieve`, sans `unsafe`, sans les extensions propres à Stalwart (§3, §4.3) ;
**V2** profil d'extensions du §5 ; **V3** bornes du §6 et garde implicite au-delà ; **V4** étape
filtres par compte, messages produits mis en file avant l'inscription avec clé d'idempotence
(§4.4) ; **V5** inscription multi-dossiers et sans cible par `fn::mail_delivery_commit` réécrite
(§8.3) ; **V6** origines d'envoi `redirect` et `vacation` (§4.5) ; **V7** redirection extérieure
fermée par défaut (Q1) ; **V8** `reject` selon Q3 ; **V9** moteur `regex` (Q4) ; **V10** texte
des scripts en base (Q5) ; **V11** ManageSieve sur le port 4190 en STARTTLS, droit de Q7 ;
**V12** événements `mail.sieve.activated` et `.deactivated` sans donnée personnelle (§7) ;
**V13** source Pigeonhole pour les essais (Q11).

### 15.1. Décisions prises en cours d'exécution (validées par le CTO les 2026-12-03 et 2026-12-04)

* **10b — liste de l'administrateur (Q2)** : une adresse de redirection peut être calculée à la
  réception ; la liste montre donc tous les comptes dont le script actif redirige (indication
  `redirect_dynamic`), compte et date seulement, sans texte ni adresse.
* **10b — script cassé** : non rendu par la résolution, le message est remis sans filtre.
* **10b — `sieve_redirect_external`** : réglé par l'organisation, sans plafond de l'installation.
* **10e — extensions DSN et `deliverby`** : leur lecture est retirée du compilateur si aucune
  n'entre au profil.
* **10e — suite Pigeonhole** : tous les échecs triés ; ceux des extensions retenues corrigés.
* **10e — `test_error :count`** : le compilateur s'arrête à la première erreur ; écart écrit dans
  le `README.md`.

* **10d — mot de passe limité au protocole ManageSieve (Q7)** : `lyxal_auth` ne restreint pas
  encore un mot de passe d'application à un protocole ; restriction par protocole (ManageSieve,
  IMAP, POP3, dépôt) dans un petit lot séparé de `lyxal_auth`, sur plan propre.
* **10d — `SETACTIVE`** (p95 39 ms, cible 30 ms) : activation par nom sans lecture du texte,
  au 10e.
* **10d — écoute sans service** : arrête le démarrage de l'hôte (erreur de configuration visible).
* **10c — avis reçus sur une adresse de retour (`rp=`)** : passés aux filtres au 10e (la
  résolution rend le script, Q12).
* **10c — `reject`** : avis de non-remise (DSN) au lieu d'un MDN (RFC 5429), écart écrit dans le
  `README.md`.
* **10c — avis de refus perdu** quand l'expéditeur réessaie après un refus temporaire : accepté
  le 2026-12-04, **limite levée** depuis : la raison du refus est gardée avec la fiche
  d'idempotence de la remise (`mail_delivery.rejected`) ; un nouvel essai reçoit le même refus
  (`550` si tous refusent, jamais `250` sans remise) et l'avis est repris sous sa clé
  d'idempotence (mis en file s'il ne l'avait pas été, jamais deux fois).
* **10c — décision « déjà vu » de `vacation` et `duplicate` coordonnée** entre remises et nœuds
  (correction, à confirmer par le CTO) : l'identifiant est réservé en base pour la remise
  (`fn::mail_sieve_seen_claim`, qui remplace `fn::mail_sieve_seen_check`) avant les envois ;
  réservation de 15 minutes au plus, échéance de la période posée par l'inscription.
* **10c — garde implicite** (correction, à confirmer par le CTO) : une copie `:fcc` de réponse
  d'absence ne compte pas comme un rangement du message reçu ; une redirection refusée rétablit
  la garde à côté d'elle.
* **10c — débit des réponses d'absence en rafale sur un même compte** (6 remises/s, compteurs
  d'envoi par compte) : accepté, repris avec les travaux de performance.

---

## 16. Checklist (§13 des standards)

* [x] Responsabilité du module ; Core vérifié (validation, sanitize, security, utils) ; aucun
  besoin nouveau ; entrées par le moteur du Core.
* [x] Dépendances : aucune circulaire ; aucun paquet permissif vers un paquet AGPL.
* [x] SurrealQL : `$params: object`, `fn::result_ok` / `fn::error_result`, `COMMENT`, 300
  lignes au plus, écriture principale vérifiée (`MAIL_WRITE_FORBIDDEN`), banc prévu.
* [x] Possibilités SurrealDB évaluées (§13).
* [x] Rust : `XxxParams` / `XxxResult`, `store.call_fn`, aucun `panic!`, aucun `unsafe`, aucun
  secret exposé (texte des scripts, sujets et adresses jamais au journal).
* [x] Erreurs : dix codes `MAIL_SIEVE_*` en master data (thème `filtres`).
* [x] Événements : `mail.sieve.activated`, `mail.sieve.deactivated` par `fn::event_publish`,
  producteur sans consommateur connu ; `mail.submission.*` inchangés.
* [x] Cryptographie : tout par `lyxal_crypto` ; aucune extension demandée.
* [x] HTTP sortant : aucun.
* [x] Zéro dette : `fn::mail_delivery_commit`, `fn::mail_recipient_resolve`,
  `fn::mail_submission_begin` réécrites en place, `DeliveryRole` et `UnavailableHandler` retirés,
  parties non retenues de Stalwart non portées ; ce plan supprimé après le lot ; `ROADMAP.md`
  tenue.
* [x] Provenance : portages inscrits dans `SOURCES.md` (`sieve`, `managesieve`, modèle
  `email/sieve`), aucune partie `LicenseRef-SEL` (l'extrait de `putscript.rs` n'est pas repris).
* [ ] **Validation explicite du CTO** (plan entier, Q1 à Q12, V1 à V13).
