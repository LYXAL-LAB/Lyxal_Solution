# Plan d'implémentation — connecteurs vers les services extérieurs (`lyxal_outbound`, `lyxal_connect`)

Plan de création de deux briques du noyau technique (`.agents/AGENTS.md` §3). Recherches et
sources : [`RECHERCHE_SOURCES.md`](RECHERCHE_SOURCES.md).

> **État : validé par le CTO le 2026-11-30.** La validation couvre les décisions **L1** à **L26**
> telles que modifiées par le modèle hybride des connecteurs (**L8**, **L9**, **L10** réécrites ;
> **L15** confirmée), les nouvelles décisions **L27** à **L30** (§22), et les réponses aux
> questions **Q1** à **Q9** (§23) : conformes aux recommandations du plan, sauf **Q1** (comptes
> d'essai fournis à la fin, pour la PR 6) et **Q4** (sorte « jeton » plus légère dans
> `lyxal_secrets`). Le préfixe `X` étant déjà pris par les décisions du lot 4 de
> `lyxal_scheduler`, les décisions de ce plan portent le préfixe **L** (comme « liaison ») ; les
> demandes de fusion s'appellent **PR 0** à **PR 6** pour éviter toute confusion.
>
> **Consigne du CTO : tout ce qui est construit reste bien documenté.** Chaque PR met à jour, dans
> le même changement, le `README.md` de ce qu'elle touche et le guide d'écriture des connecteurs
> (§18) ; une PR dont le code n'est pas décrit n'est pas terminée.

| Brique | Ce que c'est, en clair | PR |
| :--- | :--- | :-: |
| Client sortant commun (`lyxal_outbound`) | La seule façon, dans Lyxal, d'appeler un service extérieur en HTTP : adresses contrôlées, refus des réseaux internes, délais, taille des réponses, TLS par `lyxal_crypto`, débit, nouvelles tentatives, erreurs classées, journal sans secret. `lyxal_notification` et `lyxal_infra` y passent dans le même chantier | 0 |
| Catalogue des connecteurs | Un fichier `connectors/<id>.surql` par service, fait **de fonctions SurrealQL pures** : une rend les données du connecteur (adresses, façon de s'authentifier, opérations, déclencheurs), et chaque opération (« envoyer un message Slack ») a deux fonctions, l'une qui construit la requête, l'autre qui lit la réponse. Remplaçable à chaud, sans recompiler ; jamais de réseau ni de secret dans SurrealDB | 1, 3 |
| Applications OAuth | L'inscription de Lyxal chez Google, Microsoft ou Slack (identifiant et secret du client), pour l'installation ou pour une organisation | 1, 2 |
| Connexions | Le lien entre **une organisation** de Lyxal et **un compte** chez un service (« le Google Workspace de la société Dupont »), avec ses jetons rangés dans le coffre-fort, son état, ses droits | 1, 2 |
| Autorisation | Le parcours « Se connecter avec Google » : l'utilisateur accepte chez Google, Google renvoie vers Lyxal, Lyxal range les jetons ; puis leur renouvellement automatique | 2 |
| Exécution d'une opération | Appeler une opération d'un connecteur avec une connexion : contrôle des droits et des entrées en SurrealQL, requête construite par la fonction du connecteur, appel HTTP en Rust, réponse lue par la fonction du connecteur | 3 |
| Publication à chaud | Publier ou remplacer un connecteur pendant que Lyxal tourne, sans nouvelle release : contrôle du fichier, droit propre, journal, version et empreinte gardées pour savoir quel code a produit chaque appel | 1, 3 |
| Webhooks entrants | Recevoir ce qu'un service envoie (« paiement réussi »), vérifier sa signature, le ranger une seule fois, prévenir par un événement | 4 |
| Déclencheurs par interrogation | Pour les services sans webhook : demander régulièrement « quoi de neuf ? » et ne signaler que le nouveau | 5 |

**Ce que fait l'ensemble, une fois la V1 fusionnée.** L'administrateur de la plateforme inscrit
Lyxal chez Google, Microsoft et Slack et range les secrets de ces applications dans le coffre-fort.
Dans l'organisation « Dupont », une responsable clique sur « Connecter Google » : Lyxal l'envoie
chez Google, elle accepte l'accès à son agenda, Google la renvoie vers Lyxal, qui range les jetons
dans `lyxal_secrets` et affiche « Google — marie@dupont.fr — active ». Un module (plus tard
l'automatisation) demande « créer un événement d'agenda avec la connexion Google de Dupont » :
`lyxal_connect` vérifie le droit d'utiliser cette connexion, contrôle les entrées par `lyxal_core`,
renouvelle le jeton si besoin, appelle Google par le client commun et rend le résultat. Le
comptable connecte Stripe avec une clé restreinte ; Stripe envoie « paiement réussi » à une adresse
propre à cette connexion ; Lyxal vérifie la signature, range l'événement une seule fois et publie
`connect.webhook.received`. Aucun jeton n'apparaît dans un journal, un événement ou une table
lisible.

Touche : nouveaux dossiers `crates/lyxal_outbound` (Rust seul) et `crates/lyxal_connect`
(SurrealQL et Rust), `crates/lyxal_notification` et `crates/lyxal_infra` (bascule sur le client
commun, PR 0), `apps/lyxal-server` (hébergement, routes), documents. `lyxal_booking/` n'est pas
touché.

Méthode : lecture du dépôt (`.agents/AGENTS.md`, règles, les quatre skills ; feuille de route du
noyau, sections « connecteurs sortants communs » et « automatisation », lues dans le commit
`ce68bee4c`, **absent** de la branche de départ `2b24a47b7`) ; code sortant existant
(`lyxal_notification` : `src/outbound.rs`, `src/provider/{mod,http,push}.rs`, `src/webhook.rs` ;
`lyxal_infra` : `src/provider/{mod,http}.rs`) ; `crates/lyxal_secrets/README.md`,
`crates/lyxal_auth/README.md`, `crates/lyxal_core/functions/`, `apps/lyxal-server/src/http/` ;
plan de `lyxal_infra` (modèle de forme). Sources extérieures : code de n8n, Activepieces et Nango
lu sur GitHub, recherche web (les sites de documentation n'étaient pas joignables). Essais sur
SurrealDB 3.3.4 (§4). Étude demandée par le CTO : « SurrealDB peut-il faire lui-même les appels
sortants ? » (modules Surrealism, fork, appel dans une transaction ; résumé dans
`RECHERCHE_SOURCES.md`, partie C). **Rien n'a été compilé ; aucun appel n'a été fait chez un
fournisseur.**

## 0. Recommandations en une page

1. **Deux briques, pas une** (décision **L1**) :
   * **`lyxal_outbound`** : bibliothèque Rust sans base de données, qui fait **le transport** (HTTP
     sortant contrôlé, débit, reprises, erreurs) et **les mécanismes d'authentification sans
     état** (appliquer une clé, signer une assertion JWT, échanger un code OAuth, renouveler un
     jeton). Elle remplace le code recopié de `lyxal_notification` et `lyxal_infra` (PR 0).
   * **`lyxal_connect`** : module du noyau (SurrealQL + Rust) qui tient **l'état** : catalogue,
     applications OAuth, connexions par organisation, parcours d'autorisation, renouvellement
     réservé, webhooks entrants, déclencheurs.
2. **Le métier dans SurrealDB, le réseau en Rust** (décisions **L15**, **L16**) : droits par ligne et
   par champ, états, réservations, déduplication, journal et événements en SurrealQL ; HTTP, TLS,
   OAuth, signatures et vérifications en Rust. Les fonctions `http::*` de SurrealDB ne sont **pas**
   utilisées (essais du §4 : `Retry-After` perdu, aucun délai par appel, secret en clair dans la
   requête, réponse de 20 Mio rendue `NONE` sans erreur ; et surtout, un appel fait dans une
   transaction n'est pas défait par son annulation et part deux fois quand Lyxal rejoue une
   transaction en conflit). L'étude du CTO écarte aussi les modules Surrealism et un fork de
   SurrealDB (décision **L27**).
3. **Connecteurs hybrides** (décisions **L8**, **L27**) : un fichier `connectors/<id>.surql` par
   connecteur. Chaque opération est faite de **deux fonctions SurrealQL pures** : l'une construit la
   requête (méthode, chemin, paramètres, en-têtes, corps, nom du moyen d'authentification, jamais
   de secret), l'autre transforme la réponse (`{ status, headers, body }`) en `fn::result_ok` ou
   `fn::error_result`. Elles se remplacent à chaud (`DEFINE FUNCTION OVERWRITE`), sans recompiler,
   et peuvent utiliser `lyxal_core`. **Rust ne garde que le transport** : SSRF, TLS par
   `lyxal_crypto`, secrets, délais, `Retry-After`, nouvelles tentatives, et la liste fermée des
   **schémas spéciaux** (signatures de webhooks, OAuth, cycle de vie des abonnements), écrits une
   fois en Rust (décision **L9**). C'est ce qui permet de passer de 6 à plusieurs centaines de
   connecteurs sans multiplier le code Rust.
4. **Publication à chaud et garde-fous** (décisions **L28**, **L29**) : une fonction publique, à
   droit propre et journalisée, publie ou remplace un connecteur sans release ; chaque version
   garde son numéro, son empreinte et son texte. Les fonctions d'un connecteur s'exécutent sous une
   identité en lecture seule ; la CI et la publication refusent tout fichier qui écrit, appelle
   `http::*` ou une fonction réseau, lit une table, ou définit autre chose que ses propres
   fonctions.
5. **Jetons dans `lyxal_secrets` seulement** (décision **L12**) ; renouvellement sous réservation à
   génération (un seul nœud à la fois), cache en mémoire ; jamais de jeton dans une table du module.
   Les jetons renouvelés par Lyxal prennent une sorte plus légère de `lyxal_secrets`,
   `managed_token` (2 versions, pas une entrée de journal par renouvellement ni par lecture du
   module), ajoutée par un petit sous-plan dans la PR 2 (§8.8, décision **L30**, réponse **Q4**).
6. **V1 = 6 connecteurs qui éprouvent chaque mécanisme** (décision **L19**) : HTTP générique,
   webhook entrant générique, Google (Agenda, Drive, Gmail), Microsoft Graph (Outlook, Agenda,
   OneDrive), Slack, Stripe.
7. **Découpage** : PR 0 (client commun et bascule, **en premier**, réponse **Q8**) → 1 (SurrealQL,
   format des connecteurs, contrôle et publication) → 2 (autorisation, jetons, sorte
   `managed_token`) → 3 (exécution et connecteurs) → 4 (webhooks) → 5 (interrogation) → 6 (essais
   réels) (§17).

## 1. Noms, découpage et place

### 1.1. Pourquoi deux briques (décision **L1**)

| Option | Pour | Contre |
| :--- | :--- | :--- |
| **A. Un seul module `lyxal_connect`** qui contient aussi le client HTTP | Un seul endroit | `lyxal_infra` et `lyxal_notification` devraient dépendre d'un module à base de données, à catalogue et à droits, pour un simple client HTTP ; `lyxal_connect` dépendrait de `lyxal_scheduler`, `lyxal_secrets`… : le transport remonterait dans la hiérarchie |
| **B. Deux briques (recommandé)** : `lyxal_outbound` (transport et mécanismes sans état, sans base) et `lyxal_connect` (état et métier) | Le transport reste bas dans la hiérarchie (juste au-dessus de `lyxal_crypto`), utilisable par tous ; `lyxal_connect` porte ce qui demande une base | Deux noms à retenir |
| C. Laisser chaque module garder son client et créer seulement `lyxal_connect` | Moins de travail tout de suite | Contraire à la décision du CTO (feuille de route) et au §5.1 (une responsabilité, un endroit) ; la règle TLS (§11.3 règle 10) reste enfreinte dans `lyxal_notification` |

Préfixes de `lyxal_connect` : tables `connect_*`, fonctions `fn::connect_*`, erreurs
`CONNECT_*`, événements `connect.<entité>.<action>`, permissions `connect.*`. `lyxal_outbound` n'a
ni table, ni fonction, ni code d'erreur (comme `lyxal_host`, décision **L4**).

Autres noms possibles : `lyxal_http_client` (trop étroit : JWT, OAuth), `lyxal_integration`
(ambigu avec les intégrations de `lyxal_notification`). `lyxal_outbound` était déjà le nom envisagé
par la décision **I9** du plan de `lyxal_infra`.

### 1.2. Place dans la hiérarchie (`AGENTS.md` §6, décision **L2**)

```text
lyxal_core
   │
lyxal_error · lyxal_surreal · lyxal_crypto · lyxal_parsing
   │                              │
   │                       lyxal_outbound   (nouveau : Rust seul, dépend de lyxal_crypto)
   │                              │
lyxal_event · lyxal_runtime · lyxal_auth · lyxal_i18n · lyxal_base · lyxal_secrets · lyxal_storage
   │
lyxal_scheduler
   │
lyxal_connect   (nouveau : dépend de lyxal_core, _error, _event, _auth, _secrets, _scheduler,
   │             et de lyxal_outbound pour le Rust)
   │
lyxal_notification · lyxal_infra   (utilisent lyxal_outbound ; lyxal_notification pourra
   │                                utiliser lyxal_connect pour Slack / Teams en V3)
   │
lyxal_mail … · module d'automatisation (à concevoir) · modules métiers
```

* `lyxal_outbound` dépend de `lyxal_crypto` (TLS, signatures) et de crates déjà dans l'arbre
  (`reqwest`, `tokio`, `tokio-util` pour le jeton d'annulation, `url`, `serde_json`, `base64`) ;
  **ni** de `lyxal_secrets` **ni** de `lyxal_surreal` : les secrets lui sont remis en `SecretString`.
* `lyxal_connect` se place **avant** `lyxal_notification` : celle-ci pourra s'en servir pour les
  connexions OAuth de Slack et Teams (sa V3) ; `lyxal_connect` ne la connaît pas (ses alertes
  passent par des événements).
* `lyxal_auth` reste **en dessous** : la connexion d'un utilisateur à Lyxal par Google ou
  Microsoft (fédération) reste à `lyxal_auth` avec sa propre configuration (décision **D7** déjà
  prise, reprise en **L23**) ; `lyxal_connect` sert à **agir chez un tiers** pour une organisation.
* Licence **`MIT OR Apache-2.0`** pour les deux (celle du workspace). Aucun paquet AGPL dans leur
  arbre (`scripts/ci/check_agpl_isolation.py`).
* **Hébergement** : `lyxal_connect` par `lyxal-server` (module, tâches, routes). `lyxal-groupware`
  ne l'héberge pas en V1. `lyxal_outbound` est une bibliothèque, liée par qui l'utilise.

### 1.3. Nature

* `lyxal_outbound` : **Rust seul**, sans manifeste ni SurrealQL (comme `lyxal_parsing` ou
  `lyxal_mail_proto`).
* `lyxal_connect` : **hybride**. Le métier lié aux données (catalogue, connexions, droits, états,
  réservations, sessions d'autorisation, déduplication, journal, événements) en SurrealQL ; la
  **forme** de chaque appel (construire la requête, lire la réponse) en fonctions SurrealQL pures
  des fichiers de connecteurs ; le dialogue avec les services (HTTP, OAuth, JWT, signatures,
  poignées de main) en Rust (`.agents/rules/…` §10).

## 2. Bilan de réutilisation (`AGENTS.md` §3, §5.7)

### 2.1. `lyxal_core` (fonctions présentes, vues dans `crates/lyxal_core/functions/`)

| Besoin | Fonction du Core |
| :--- | :--- |
| Entrées des fonctions d'administration | `fn::validation_object_execute`, `fn::sanitize_object_execute`, `fn::security_object_execute` |
| Entrées des fonctions appelées souvent (`fn::connect_operation_prepare`, `fn::connect_inbox_record`, `fn::connect_refresh_*`) | `fn::validation_fields_execute` (contrôles par fermetures) |
| **Entrées d'une opération de connecteur** | Le schéma d'entrée de l'opération est écrit **dans le format de règles du Core**, dans les données du connecteur, et exécuté par `fn::validation_object_execute` dans `fn::connect_operation_prepare` ; la fonction de requête reçoit les entrées déjà validées (décision **L10**) |
| **Fonctions de requête et de réponse des connecteurs** | Peuvent appeler les primitives pures du Core (`fn::sanitize_*`, `fn::validation_*`, `fn::utils_*` sans lecture de table), listées une fois dans le contrôle des fichiers (§7.5) ; aucune copie locale |
| Adresses, hôtes | `fn::validation_http_url`, `fn::validation_url`, `fn::validation_hostname`, `fn::validation_dns_name`, `fn::validation_origin`, `fn::sanitize_url`, `fn::sanitize_hostname` |
| Adresse de retour après autorisation (jamais une redirection ouverte) | `fn::sanitize_safe_redirect`, `fn::security_detect_open_redirect`, `fn::sanitize_relative_url` |
| Identifiants, clés, versions | `fn::validation_record`, `fn::validation_identifier`, `fn::validation_slug`, `fn::validation_snake_case_name`, `fn::validation_semantic_version`, `fn::validation_idempotency_key`, `fn::validation_http_method`, `fn::validation_webhook_path` |
| Listes, bornes, états | `fn::validation_enum`, `fn::validation_array_of_strings`, `fn::validation_array_unique`, `fn::validation_array_length`, `fn::validation_integer_range`, `fn::validation_duration`, `fn::validation_max_serialized_length`, `fn::validation_language_code` |
| Portées OAuth (`scope`) | `fn::validation_array_of_strings` + `fn::validation_regex` (motif RFC 6749 §3.3) ; voir §2.3 |
| Journal chaîné, empreintes | `fn::security_audit_entry`, `fn::security_audit_verify`, `fn::security_hash_object` (empreinte d'une définition), `fn::security_hash_sha256` |
| Rien de personnel dans un journal | `fn::security_redact_email`, `fn::security_redact_ip`, `fn::security_redact_object` |
| Pagination des listes | `fn::utils_collection_paginate` |

### 2.2. Autres modules

| Module | Ce qui est réutilisé |
| :--- | :--- |
| `lyxal_secrets` | Jetons, clés d'API et secrets clients rangés par `SecretsClient` (session système, consommateur annoncé `lyxal_connect`, lecture tracée), chemins `connect/…` (§8.5) ; jetons renouvelés par Lyxal dans la nouvelle sorte `managed_token` (sous-plan §8.8, PR 2) ; droit de l'appelant contrôlé à la création d'une application comme le fait `fn::notification_integration_secret_check` ; plus tard `SecretRotator` pour les clés qui se changent par API |
| `lyxal_auth` | `fn::auth_has_permission`, `fn::auth_context`, `fn::auth_session_valid` ; permissions déclarées par seed ; rôles `organization_admin`, `platform_admin` ; compte de service de l'hôte pour les tâches |
| `lyxal_scheduler` | Tâches `handler` dans `lyxal-server` : renouvellement de fond, renouvellement des abonnements webhook, purge, interrogation (PR 5) ; `fn::scheduler_run_enqueue` pour lancer une interrogation tout de suite |
| `lyxal_event` | `fn::event_publish` vérifié dans chaque `DEFINE EVENT` |
| `lyxal_i18n` | Libellés du catalogue (nom, description, opérations) par clés traduites |
| `lyxal_runtime` | `LyxalModule`, `ModuleHealthCheck`, nœuds vivants (`runtime_node`) pour répartir le débit (§5.4) ; aucun `LyxalWorker` propre (comme `lyxal_infra`, décision **I10**) |
| `lyxal_crypto` | `tls_client_config(WebPki)`, `RsaSigningKey::sign_rs256` (assertion JWT d'un compte de service), `sha256` (PKCE S256), `verify_external_hmac_sha256` / `ExternalHmacKey` (Stripe, Slack, HMAC générique), comparaison en temps constant par `verify_hmac_sha256` sous une clé éphémère (jeton `clientState` de Microsoft, `X-Goog-Channel-Token` de Google), `SecretString`, `SecretBytes` ; `rand_core::OsRng` pour `state`, `code_verifier` et clés d'adresses |
| `lyxal_notification`, `lyxal_infra` | Leur code sortant devient `lyxal_outbound` (§5.6) |

### 2.3. Besoins du Core et de `lyxal_crypto` (signalés, **non ajoutés**)

| Besoin | Où | Nécessaire ? | Recommandation |
| :--- | :--- | :--- | :--- |
| `fn::validation_oauth_scope` : jeton de portée OAuth (caractères `%x21 / %x23-5B / %x5D-7E`, RFC 6749 §3.3) | `lyxal_core/validations` | Non : `fn::validation_regex` du Core suffit | **Ne pas ajouter** sauf si un deuxième module en a besoin (décision **L25**) |
| `RsaPublicKey::from_jwk(n, e)` : clé publique RSA construite depuis un JWK (modulus, exposant) | `lyxal_crypto` | Seulement pour vérifier le JWT OIDC d'une poussée Google Pub/Sub (notifications Gmail en temps réel) | **Pas en V1** : Gmail par interrogation (`historyId`, PR 5). À soumettre au CTO le jour où la poussée Gmail sera voulue (décision **L26**) |
| Signature AWS SigV4 (services compatibles S3, AWS) | `lyxal_crypto` (HMAC-SHA256 enchaîné) | Non en V1 ; `sign_external_hmac_sha256` existe déjà | Hors V1 |
| PKCE S256 | — | `sha256` (`lyxal_crypto`) + `base64` (encodage, pas de cryptographie) + `OsRng` | **Aucune extension** |
| Assertion JWT RS256 (compte de service Google, RFC 7523) | — | `RsaSigningKey::sign_rs256` (déjà utilisé par FCM) | **Aucune extension** |
| Vérification HMAC des webhooks | — | `verify_external_hmac_sha256` | **Aucune extension** |

Aucun besoin bloquant : la V1 se fait sans toucher `lyxal_core` ni `lyxal_crypto`. Le seul autre
module modifié par ce plan, hors de la bascule de la PR 0, est `lyxal_secrets` (sorte
`managed_token`, §8.8, validée par la réponse **Q4**).

## 3. Modèle, en clair

| Notion | Définition | Exemple |
| :--- | :--- | :--- |
| **Définition** (connecteur) | Un fichier `connectors/<id>.surql` de fonctions pures, versionné : ses **données** (hôtes, moyens d'authentification, opérations, déclencheurs, vérification des webhooks) rendues par une fonction, et deux fonctions par opération | `google@0.1.0` |
| **Version publiée** | Une ligne par `[id, version]` : numéro, empreinte SHA-256 du texte, texte complet, origine (`release` ou `publication`), auteur ; une seule version **en service** par version majeure, celle dont les fonctions sont en place | `slack@0.2.0`, empreinte `9f2c…` |
| **Opération** | Une action d'un connecteur : entrées (format de règles du Core), effet (`read` ou `write`), portées exigées, fonction de requête, fonction de réponse | `google/calendar_event_create` |
| **Déclencheur** | Une source d'événements : `webhook_app` (une adresse pour toute l'application, routage par compte), `webhook_subscription` (abonnement créé par API, à renouveler), `webhook_manual` (adresse collée par un humain chez le service), `polling` | `stripe/event`, `google/calendar_event_changed` |
| **Application OAuth** | L'inscription de Lyxal chez un fournisseur : identifiant du client, secret (dans le coffre-fort), adresse de retour ; de l'installation ou d'une organisation | « Lyxal » chez Google |
| **Connexion** | Lien entre une organisation et un compte extérieur : définition, mode d'authentification, application, propriétaire, visibilité, portées accordées, compte extérieur (identifiant, libellé), état, santé du renouvellement, chemin du secret | « Google de Dupont — marie@dupont.fr » |
| **Session d'autorisation** | État temporaire d'un parcours OAuth : `state` (haché), vérificateur PKCE (illisible), identité, organisation, portées demandées, adresse de retour ; 10 min, usage unique | — |
| **Point d'arrivée** (webhook) | Une adresse opaque `https://…/api/v1/connect/webhooks/<clé>` liée à une connexion (ou à une application), avec son schéma de vérification, son secret, son expiration | — |
| **Boîte d'arrivée** | Les messages reçus et vérifiés, une fois chacun (identifiant de l'événement chez le fournisseur) | `evt_1Q…` |

États d'une connexion (décision **L12**, vocabulaire inspiré de Composio et Nango, partie A) :

```text
pending ──(autorisation ou essai réussi)──► active ──(jeton refusé : invalid_grant, 401 répété)──► reauth_required
   │                                          │  ▲                                                 │
   │                                          │  └──────────(nouvelle autorisation)───────────────┘
   └─(abandon, 10 min)──► deleted             ├──(échecs temporaires répétés)──► error ──(succès)──► active
                                              ├──(révoquée par un humain)──► revoked ──► deleted
                                              └──(suppression)──► deleted (secret détruit, §8.6)
```

## 4. SurrealDB 3.3.4 : jusqu'où peut-il porter ce module ?

Méthode : essais sur le binaire `surreal` 3.3.4 de la session (serveur en mémoire, petit serveur
HTTP local), détail dans `RECHERCHE_SOURCES.md` §13. **[essai]** = constaté ; **[dépôt]** = déjà en
usage et éprouvé dans Lyxal ; **[doc/mémoire]** = non essayé ici.

| Capacité | Usage possible ici | Verdict | Preuve |
| :--- | :--- | :--- | :--- |
| **Permissions par ligne** (`PERMISSIONS FOR select … WHERE`) | Une organisation ne voit que ses connexions, applications, points d'arrivée, messages reçus | **Retenu** : c'est le cœur du cloisonnement | **[essai]** ligne d'une autre organisation invisible ; `UPDATE` interdit rendu `[]` sans erreur (d'où la vérification `CONNECT_WRITE_FORBIDDEN`) ; **[dépôt]** tous les modules |
| **Permissions par champ** (`FOR select NONE`) | Vérificateur PKCE, empreinte du `state`, clé du point d'arrivée : illisibles pour tout utilisateur, lus par la session système | **Retenu** | **[essai]** champ absent du résultat ; un `WHERE` sur ce champ ne trouve rien ; **[dépôt]** enveloppes de `lyxal_secrets` |
| **`DEFINE EVENT` + `fn::event_publish`** | `connect.connection.*`, `connect.webhook.received`… publiés dans la même transaction que l'écriture | **Retenu** (règle §5.6.1) | **[dépôt]** |
| `DEFINE EVENT … ASYNC` | Événement exécuté hors transaction | **Écarté** : la boîte d'envoi de `lyxal_event` donne déjà l'asynchrone avec reprise et ordre ; deux mécanismes concurrents seraient source d'erreurs | **[essai]** syntaxe acceptée et exécutée |
| **Requêtes `LIVE`** | Console : état d'une connexion en direct (« active » après le retour de Google), arrivée d'un webhook pendant un essai | **Retenu pour l'interface seulement** (comme le fil de `lyxal_notification`) ; **jamais** pour déclencher un traitement : une requête `LIVE` ne rejoue rien après une coupure, la boîte d'envoi si | **[dépôt]** `apps/lyxal-server/src/modules/notification_feed.rs` |
| **Flux de changements** (`CHANGEFEED`, `SHOW CHANGES`) | Curseur pour « ce qui a changé dans Lyxal » | **Écarté en V1** : les déclencheurs de ce module interrogent des services **extérieurs** ; leur curseur est une valeur du service (`syncToken`, `historyId`, `starting_after`), rangée dans une ligne. Candidat pour le futur module d'automatisation (déclencheur « une fiche Lyxal a changé »), à étudier dans son plan | **[essai]** fonctionne, `versionstamp` par changement |
| **`DEFINE ACCESS` (utilisateurs `RECORD`)** | Identités propres au module | **Écarté** : les identités sont celles de `lyxal_auth` (sessions vérifiées par `fn::auth_session_valid`) ; un webhook entrant n'a pas d'identité, il a une signature | **[essai]** syntaxe ; **[dépôt]** `lyxal_secrets` a fait le même choix |
| **Relations de graphe** (`TYPE RELATION`) | « connexion partagée avec » (identités, rôles) | **Écarté** (validation CTO requise, `AUDIT_SURREALDB_RELATION_TABLES.md`) : la visibilité tient en trois valeurs et une liste de rôles (§6.2) | **[essai]** accepté par 3.3.4 |
| **`DEFINE FUNCTION`** pour les connecteurs | Les fonctions pures d'un connecteur : ses données, la construction de chaque requête, la lecture de chaque réponse | **Retenu** (décision **L27**) : remplaçables à chaud par `DEFINE FUNCTION OVERWRITE`, stables en 3.3.4 comme en 4.0, utilisables avec le SDK embarqué des essais. Les données rendues sont **recopiées** à l'installation ou à la publication dans une ligne `connect_definition` par version (interrogeable, indexable, avec empreinte et texte) ; **retenu** aussi pour **toute la logique** du module (droits, états, préparation d'un appel, déduplication) | **[essai]** fonction de requête Slack appelée par un utilisateur VIEWER (étude, partie C) ; **[dépôt]** |
| **Fonctions `http::*` et `--allow-net`** | Appeler les services directement depuis SurrealQL | **Écarté** (décision **L15**, confirmée par l'étude), voir ci-dessous | **[essai]** |
| **Modules Surrealism** (extensions WASM) | Écrire les appels dans un module chargé par SurrealDB | **Écarté** (décision **L27**) : expérimental en 3.3 et en 4.0, syntaxe déjà changée en 4.0 (`DEFINE EXTENSION`), écrit en Rust compilé en WASM (pas du `.surql`), sans DNS ni HTTP ni TLS utilisables, `lyxal_crypto` non compilable pour cette cible, absent du SDK embarqué, et exécuté dans la transaction | **[essai]**, **[source]** (partie C de la recherche) |
| **Fork de SurrealDB** | Réparer `http::*` (statut, en-têtes, délai, secrets, listes d'adresses par espace de noms) | **Écarté** (décision **L27**) : la partie facile ne règle pas le fond ; secrets et listes par espace de noms touchent le cœur du moteur et mettraient les clés dans la base ; versions toutes les 1 à 3 semaines à suivre, SDK embarqué à forker aussi | **[source]**, **[web]** |
| **Appel extérieur dans une transaction** | Toute variante où SurrealDB fait l'appel | **Écarté** (décision **L27**) : une transaction annulée ne défait pas l'appel ; une transaction rejouée après un conflit (Lyxal le fait dans plusieurs stores) renvoie l'appel | **[essai]** (requête reçue malgré l'annulation) ; **[source]** (`is_transient_conflict`) |
| **`DEFINE API`** (routes HTTP servies par la base) | Retour OAuth, webhooks entrants servis par SurrealDB | **Écarté** (décision **L14**), voir ci-dessous | **[essai]** |
| **Recherche plein texte** (`FULLTEXT`, `BM25`, analyseur `snowball(french)`) | Chercher un connecteur ou une opération (« envoyer un courriel ») dans un catalogue de centaines d'entrées | **Retenu** (PR 3) : index sur les libellés traduits français et anglais | **[essai]** « courriel » trouve « courriels » |
| **Vecteurs** (`HNSW`) | Recherche par le sens (« prévenir l'équipe » → Slack, Teams) | **Plus tard** : demande un modèle de plongement (*embedding*) que Lyxal n'a pas ; l'index existe et fonctionne | **[essai]** |
| `DEFINE MODEL` / `ml::*` | — | Sans objet | **[doc/mémoire]** |
| **Réservations conditionnelles** (`UPDATE … WHERE claim_until < time::now()`) à génération | Un seul nœud renouvelle un jeton ; une seule passe par abonnement | **Retenu** : même motif que les baux de `lyxal_event` et `lyxal_runtime` | **[dépôt]** |
| **Index uniques** | Déduplication des webhooks (`[point d'arrivée, identifiant d'événement]`) ; une connexion par compte extérieur et par organisation | **Retenu** | **[dépôt]** |

**Pourquoi pas `http::*`** (décision **L15**). Constaté sur 3.3.4 :

1. Une réponse `429` devient le texte `429 Too Many Requests` : **ni `Retry-After`, ni en-têtes, ni
   corps** ; impossible de respecter le débit d'un fournisseur ou de lire son code d'erreur
   (`invalid_grant`, `rateLimitExceeded`).
2. **Aucun délai par appel** (troisième argument refusé) : une réponse lente bloque la requête, donc
   la transaction, jusqu'au délai global.
3. Le **jeton circule en clair dans le texte SurrealQL** (en-tête passé en objet) : contraire à la
   règle « secrets en `SecretString`, en Rust seulement » (§11.3), et visible de tout journal de
   requêtes.
4. Le message d'erreur d'une redirection contient **l'adresse complète** (avec un éventuel secret
   en paramètre).
5. Une réponse de 20 Mio sans type de contenu est rendue **`NONE` sans erreur** : erreur
   silencieuse (§11.4).
6. L'autorisation du réseau (`--allow-net`) vaut **pour tout le serveur**, pas pour une fonction ni
   un utilisateur : l'ouvrir pour un connecteur l'ouvrirait à toute fonction SurrealQL.
7. **L'appel se fait dans la transaction** (étude du CTO, partie C de la recherche) : une fonction
   qui crée une ligne, appelle un serveur puis lève une erreur laisse la base intacte, **mais le
   serveur a reçu la requête** ; une transaction rejouée après un conflit d'écriture renvoie
   l'appel (deux messages, deux paiements). Un `TIMEOUT` d'instruction borne bien `http::get`, mais
   ne règle aucun de ces points.

Point positif constaté : la liste `--deny-net` s'applique à l'adresse **résolue** (un nom permis
qui se résout vers une adresse interdite est refusé) et aux redirections. Cela ne compense pas les
points 1 à 7. Règle d'exploitation : laisser le réseau sortant de SurrealDB **fermé** (défaut
constaté) et le noter dans `apps/lyxal-server/docs/PRODUCTION-CHECKLIST.md`.

**Ce que l'étude retient à la place** (décision **L27**) : SurrealQL **décrit** l'appel et Rust
le **fait**, selon le schéma « préparer (transaction courte), appeler (hors transaction), lire et
enregistrer (transaction courte) ». Les fonctions d'un connecteur sont pures et appelées hors de
toute transaction d'écriture ; l'appel HTTP est fait par `lyxal_outbound`, jamais par la base.

**Pourquoi pas `DEFINE API`** (décision **L14**). Constaté sur 3.3.4 : la route répond **sans
authentification** par défaut, donne le corps brut en octets et les en-têtes, et peut écrire en
base — techniquement suffisant pour ranger un webhook. Mais : SurrealQL n'a **pas de HMAC**
(`crypto::hmac::sha256` absent) pour vérifier une signature Stripe ou Slack ; il faudrait **exposer
le port HTTP de la base sur Internet**, alors que les hôtes Lyxal refusent l'accès anonyme à la
base et ne l'exposent pas ; aucune limite de débit ni de taille propre à la route ; le retour OAuth
demande un échange de code en HTTP sortant (point précédent). Les routes restent donc dans l'hôte
(`lyxal-server`, Rust), qui vérifie puis appelle une fonction SurrealQL (§11).

**Charge** (à mesurer en PR 1 et PR 3, **[non mesuré]**) : un appel d'opération = **trois
allers-retours** SurrealDB : la préparation (droits, état, validation des entrées), puis la
fonction de requête et la fonction de réponse du connecteur, chacune sur la connexion en lecture
seule (§7.5). Les deux derniers sont le **coût du modèle hybride** : avec les définitions JSON du
plan d'origine, Rust construisait la requête en mémoire. Ce sont deux lectures courtes, sans
écriture ; la PR 3 les mesure (durée médiane et 99ᵉ centile par appel, sur la base de
développement et sur un serveur distant) et le résultat est noté dans le `README.md`. Si la mesure
montre un coût trop élevé, les remèdes possibles (par exemple regrouper préparation et construction
de la requête) sont soumis au CTO, sans être appliqués d'office. Un webhook reçu = une
écriture et un événement ; un renouvellement = une réservation, une version de secret et une mise à
jour ; aucune écriture par appel réussi (date de dernier usage mise à jour au plus une fois par
minute et par connexion).

## 5. `lyxal_outbound` : le client sortant commun

### 5.1. Trois régimes de destination (décision **L5**)

| Régime | Qui choisit l'hôte | Contrôles | Utilisé par |
| :--- | :--- | :--- | :--- |
| `Destination::Fixed` | Le code (constantes) | HTTPS ; adresse locale permise **seulement** par `Endpoints::local` (essais, boucle locale) | API d'e-mail et de SMS de `lyxal_notification`, Scaleway de `lyxal_infra`, adresses de jeton connues (`oauth2.googleapis.com`) |
| `Destination::Declared` | La **définition** du connecteur (liste `hosts` : noms exacts et suffixes) ; un sous-domaine saisi (`{tenant}.zendesk.com`) n'est qu'**une étiquette** contrôlée insérée dans un suffixe déclaré. La fonction de requête ne donne qu'un **chemin** relatif à l'adresse de base déclarée (et, si la définition le permet, l'étiquette de sous-domaine) : elle ne choisit jamais un hôte | HTTPS ; hôte dans la liste ; résolution vérifiée (comme ci-dessous) | Connecteurs du catalogue |
| `Destination::UserChosen` | Une **personne** (HTTP générique, webhook sortant, Mattermost, adresse OAuth saisie) | Tous les contrôles actuels de `OutboundClient` : HTTPS, ni identifiants ni IP littérale, liste d'hôtes de l'installation et de l'organisation, **résolution à chaque appel et toutes les adresses vérifiées** (`forbidden_ip`), **connexion à l'adresse vérifiée** (pas de second DNS), aucun mandataire | `lyxal_notification` (messageries, adresse web), connecteur HTTP générique |

Pour **tous** les régimes : aucune redirection suivie par défaut (une définition peut permettre les
redirections **vers le même hôte**, suivies à la main, chaque cible revérifiée, l'authentification
jamais renvoyée vers un autre hôte — idée `sendCredentialsOnCrossOriginRedirect` de n8n) ;
`User-Agent: lyxal-<module>` ; en-têtes d'authentification marqués sensibles ; délais de connexion
et de requête ; taille de réponse bornée (défaut 4 Mio, au plus 32 Mio ; au-delà, lecture en flux
vers `lyxal_storage`, hors V1) ; une adresse n'apparaît **jamais** dans une erreur ni un journal
(seulement l'hôte et le nom de l'opération).

**TLS** : toujours `lyxal_crypto::tls_client_config(WebPki)` remis par `use_preconfigured_tls`
(modèle de `lyxal_infra`). `lyxal_notification` abandonne `use_rustls_tls()` et la feature
`rustls-tls` de `reqwest` (règle 10 du §11.3, décision **L3**).

### 5.2. Contrat Rust (esquisse)

```rust
/// Client sortant d'un module : un par module, partagé.
pub struct OutboundClient { /* reqwest::Client par régime, résolveur, réglages, mesures */ }

pub struct OutboundRequest<'a> {
    pub destination: Destination<'a>,        // Fixed(&Url) | Declared { url, hosts } | UserChosen { url, allowed_hosts }
    pub method: Method,
    pub effect: Effect,                      // Read | Write | IdempotentWrite { key_header, key }
    pub headers: HeaderMap,                  // valeurs sensibles déjà marquées
    pub auth: Option<&'a AppliedAuth>,       // appliquée au dernier moment, jamais journalisée
    pub body: Option<Body>,                  // Json | Form | Bytes
    pub operation: &'static str,             // pour les erreurs et mesures, jamais d'adresse
}

impl OutboundClient {
    pub async fn send(&self, request: OutboundRequest<'_>, limiter: &RateLimiter,
                      cancellation: &CancellationToken) -> Result<OutboundResponse, OutboundError>;
}

pub struct OutboundResponse { pub status: u16, pub headers: SafeHeaders, pub body: Bytes }

pub struct OutboundError {
    pub class: ErrorClass,       // Transient | RateLimited | Auth | Permanent | Forbidden | TooLarge | Cancelled
    pub status: Option<u16>,
    pub retry_after: Option<Duration>,
    pub outcome_unknown: bool,   // écriture partie sans réponse : jamais rejouée
    pub detail: &'static str,    // court, sans secret, sans adresse
}
```

`HostResolver`, `SystemResolver`, `StaticResolver`, `forbidden_ip`, `RateLimiter`, `RetryPolicy`,
`HttpSettings`, la lecture bornée et le classement des statuts **déménagent** de
`lyxal_notification` et `lyxal_infra` (aucune recopie, §5.1 et §0.3).

### 5.3. Nouvelles tentatives et idempotence (décision **L6**)

Règles de `lyxal_infra` (décision **I17**), généralisées :

* **Lecture** : reprise sur `429`, `5xx`, panne réseau, délai dépassé ; 3 essais ; `Retry-After`
  respecté (60 s au plus), sinon recul exponentiel à gigue complète (1 s, plafond 30 s).
* **Écriture** : reprise seulement sur un refus **certain avant exécution** (`429`, connexion
  impossible) ; une écriture partie sans réponse (coupure, délai, `5xx`) porte `outcome_unknown`
  et **n'est jamais rejouée** par le client.
* **Écriture idempotente** : si l'opération déclare une clé d'idempotence (Stripe
  `Idempotency-Key`), la même clé est renvoyée à chaque essai et l'écriture est reprise comme une
  lecture. La clé vient de l'appelant (`fn::validation_idempotency_key`) ou est tirée par `OsRng`.
* **Annulation** : vérifiée avant chaque envoi et pendant les attentes ; une lecture en cours est
  abandonnée ; une écriture partie est menée à son terme (son issue doit être connue).

### 5.4. Débit (décision **L7**)

Seau à jetons en mémoire (celui de `lyxal_infra`), à trois niveaux : **connexion**, **application
OAuth** (quotas d'une application Google ou Slack), **fournisseur pour l'installation**. Le débit
déclaré par la définition est **divisé par le nombre de nœuds vivants** de l'hôte (lu dans
`runtime_node`, relu chaque minute) : sans coordination en base à chaque appel, l'ensemble des nœuds
reste sous le débit permis. Un `429` reçu met le seau en pause pour la durée de `Retry-After`.
Limiteur partagé en base : écarté en V1 (une écriture par appel).

### 5.5. Mécanismes d'authentification sans état

| Mécanisme (`AuthScheme`) | Fait par `lyxal_outbound` | Exemple |
| :--- | :--- | :--- |
| `api_key_header` / `api_key_query` | Ajoute la clé (en-tête sensible ; paramètre : toléré seulement si la définition l'exige, l'adresse étant alors masquée partout) | Brevo, clés d'API diverses |
| `basic` | `Authorization: Basic` | Mailgun, services anciens |
| `bearer` | `Authorization: Bearer` | Stripe (clé secrète ou restreinte), Slack (jeton de robot) |
| `oauth2_client_credentials` | Demande un jeton, le garde en mémoire jusqu'à l'expiration moins une marge, en redemande après un `401` (une fois) | Microsoft Graph en permissions d'application |
| `oauth2_jwt_bearer` (RFC 7523) | Signe l'assertion RS256 par `lyxal_crypto` et l'échange contre un jeton ; cache | Compte de service Google (déjà fait pour FCM : `fcm_assertion` déménage ici) |
| `oauth2_code` | Fabrique l'adresse d'autorisation (avec PKCE S256), échange le code, renouvelle un jeton, révoque ; **sans état** : `state`, vérificateur et jetons sont remis et rendus par l'appelant | Google, Microsoft, Slack |

Les jetons APNs (ES256, propres à Apple) restent dans `lyxal_notification`.

### 5.6. Bascule de `lyxal_notification` et `lyxal_infra` (PR 0, décision **L3**)

| Module | Retiré | Remplacé par | Inchangé |
| :--- | :--- | :--- | :--- |
| `lyxal_notification` | `outbound.rs` (client, résolveurs, `forbidden_ip`), clients `reqwest` de `http.rs`, `sms.rs`, `push.rs`, `read_bounded`, `classify_status` recopiés, cache du jeton FCM | `OutboundClient` (`Fixed` pour les API, `UserChosen` pour messageries et adresse web), `oauth2_jwt_bearer` pour FCM | Corps propres à chaque fournisseur, codes `NOTIFICATION_*` (traduction de `ErrorClass`, mêmes codes qu'aujourd'hui), vérification des retours (`webhook.rs`), SMTP (`lettre`) |
| `lyxal_infra` | `ApiClient`, `RateLimiter`, `RetryPolicy`, `HttpSettings`, `Endpoints` génériques | `OutboundClient` (`Fixed`), mêmes règles | Adaptateur Scaleway, codes `INFRA_*`, `outcome_unknown` et passe de réconciliation |

Critère de la PR 0 : **les essais existants des deux modules passent sans changement de
comportement** (codes, classes, délais), plus les essais propres de `lyxal_outbound`.

## 6. `lyxal_connect` : SurrealQL

### 6.1. Manifeste

```toml
manifest_version = 1
id = "lyxal_connect"
name = "Lyxal Connect"
version = "0.1.0"
description = "Connecteurs vers les services extérieurs : catalogue, connexions par organisation, autorisation, webhooks entrants"
capabilities = ["database", "events"]

[runtime]
min_version = ">=0.1.0"

[[dependencies]]
id = "lyxal_core"
version = ">=0.1.0"
# … de même : lyxal_error, lyxal_event, lyxal_auth, lyxal_i18n, lyxal_secrets, lyxal_scheduler

[resources]
schemas = ["schema/00_connect_settings.surql", "…", "schema/10_connect_audit.surql"]
functions = ["functions/connect_*.surql"]                 # liste exacte dans le manifeste réel
error_definitions = ["error/<thème>/connect_errors.surql"]
events = ["events/connect_events.surql"]
seeds = ["seeds/connect_auth.surql", "seeds/connect_i18n.surql"]
migrations = ["migrations/0001_initial.surql"]
```

Les fichiers `connectors/*.surql` ne figurent **pas** dans `[resources]` : le runtime les
installerait par `DEFINE FUNCTION OVERWRITE` à chaque release, avant tout contrôle, et écraserait
une version publiée à chaud plus récente. Ils sont embarqués dans le crate `lyxal_connect` et
installés par son hook `install` à travers le même chemin que la publication (contrôle, version,
empreinte, §7.4). `lyxal_connect` n'est hébergé que par `lyxal-server`, qui a son code Rust.

### 6.2. Tables (toutes `TYPE NORMAL SCHEMAFULL`, permissions par organisation)

| Table | Contenu (sans aucun secret) |
| :--- | :--- |
| `connect_settings` | Réglages de l'installation, surchargés par organisation : connecteurs permis, hôtes permis et refusés pour le HTTP générique, taille maximale d'un webhook (256 Kio, 1 Mio au plus), conservation de la boîte d'arrivée (7 jours), marge de renouvellement (5 min), jours d'échec avant abandon (4, idée de Nango), qui peut créer une connexion |
| `connect_definition` | Une ligne par version publiée, clé `[id, version]`, jamais modifiée après sa création sauf son état : version majeure ; empreinte SHA-256 du texte du fichier ; **texte complet du fichier** (lisible par `connect.installation.manage` seulement) ; données rendues par la fonction de données (hôtes, moyens d'authentification, opérations et leurs schémas d'entrée, déclencheurs, débit, pagination, catégories, clés de libellés) ; origine (`release`, `publication`) ; auteur et date ; état (`in_service`, `superseded`, `disabled`) ; une seule ligne `in_service` par `[id, majeure]` (index unique conditionnel ou garde) ; index plein texte sur les libellés |
| `connect_app` | Application OAuth : portée (installation ou organisation), connecteur, `client_id`, **chemin** du secret client dans `lyxal_secrets`, paramètres non secrets (locataire Microsoft), état |
| `connect_connection` | Organisation, connecteur et version majeure, mode d'authentification, application, propriétaire (identité), visibilité (`private`, `organization`, `roles` + liste de rôles), libellé, compte extérieur (identifiant, libellé), configuration non secrète (sous-domaine, région), portées accordées, **chemin** du secret, expiration du jeton, santé du renouvellement (`last_refresh_success`, `last_refresh_failure`, `refresh_attempts`, `refresh_exhausted`), réservation (`claim_node`, `claim_until`, `claim_generation`), état, dernier usage, auteur, dates |
| `connect_oauth_session` | `state_hash` (illisible), vérificateur PKCE (illisible), empreinte du témoin de navigateur (illisible), organisation, identité, session, connecteur, application, connexion à réautoriser, portées demandées, adresse de retour, expiration (10 min), consommation |
| `connect_webhook` | Clé opaque de l'adresse (illisible), organisation, connexion ou application, déclencheur, schéma de vérification, **chemin** du secret de signature, identifiant de l'abonnement chez le fournisseur, expiration, date de renouvellement, abonné (module et référence), état |
| `connect_inbox` | Point d'arrivée, organisation, identifiant de l'événement chez le fournisseur, type, reçu le, empreinte du corps, corps (objet JSON borné), état (`received`, `dispatched`, `failed`) ; index unique `[webhook, provider_event_id]` |
| `connect_poll_state` (PR 5) | Abonnement d'interrogation : connexion, déclencheur, curseur du fournisseur, fenêtre d'identifiants déjà vus, prochaine passe, réservation |
| `connect_audit`, `connect_audit_head` | Journal chaîné par organisation (`fn::security_audit_entry`), en ajout seul |

Aucune table n'a de flux de changements. Aucun champ ne contient un jeton, une clé ou un secret ;
les seuls champs « illisibles » (`FOR select NONE`) sont des empreintes, la clé d'adresse et le
vérificateur PKCE de 10 minutes (décision **L13**, alternative au §8.2).

### 6.3. Permissions (`seeds/connect_auth.surql`, rejouable)

| Permission | Portée | Donne |
| :--- | :--- | :--- |
| `connect.catalog.read` | organisation | voir les connecteurs permis (accordée à tout membre) |
| `connect.connection.read` | organisation | voir les connexions visibles (sans secret) |
| `connect.connection.create` | organisation | créer une connexion (la sienne) |
| `connect.connection.use` | organisation | faire exécuter une opération avec une connexion visible (programme ou personne) |
| `connect.connection.manage` | organisation | voir, réautoriser, partager, révoquer, supprimer **toutes** les connexions de l'organisation |
| `connect.app.manage` | organisation | applications OAuth propres à l'organisation |
| `connect.webhook.manage` | organisation | points d'arrivée et boîte d'arrivée |
| `connect.audit.read` | organisation | journal |
| `connect.settings.manage` | organisation | réglages de l'organisation |
| `connect.installation.manage` | installation | applications de l'installation, connecteurs permis, réglages de l'installation, lecture du texte des versions publiées |
| `connect.definition.publish` | installation | publier ou remplacer un connecteur à chaud (§7.4) ; exige en plus l'assurance la plus haute et récente (`fn::auth_assurance_check`), car le code publié sert à toutes les organisations |
| `connect.worker` | installation | compte de service : renouvellement, abonnements, purge, interrogation |

`organization_admin` reçoit les permissions d'organisation ; `platform_admin` reçoit
`connect.installation.manage` ; `connect.worker` et `connect.definition.publish` ne sont
attribuées à aucun rôle : l'administrateur de l'installation donne `connect.definition.publish`
nommément aux personnes qui écrivent les connecteurs (décisions **L17**, **L28**). La création
d'une connexion du connecteur **HTTP générique** demande `connect.connection.manage`
(administrateur d'organisation), avec la liste d'hôtes de l'installation (réponse **Q7**).
Le propriétaire d'une connexion `private` est seul à l'utiliser ; `organization` : tout titulaire de
`connect.connection.use` ; `roles` : les titulaires de l'un des rôles listés.

### 6.4. Fonctions publiques (`fn::connect_*($params: object)`)

| Domaine | Fonctions |
| :--- | :--- |
| Réglages | `connect_settings_get`, `_set` |
| Catalogue | `connect_definition_list` (recherche plein texte, catégories), `_get`, `_operation_get` ; `connect_definition_enable`, `_disable` (installation, organisation) ; `connect_definition_versions` (versions d'un connecteur, empreintes, origine, auteur) et `connect_definition_source_get` (texte d'une version, `connect.installation.manage`) |
| Publication (§7.4) | `connect_definition_publish_begin` (session de l'appelant : droit `connect.definition.publish`, assurance, version plus récente que celle en service, empreinte annoncée ; rend un jeton de publication de 60 s), `connect_definition_register` (session système : lit les données par la fonction de données qui vient d'être définie, les contrôle contre le format, vérifie que chaque opération a ses deux fonctions, écrit la ligne de version, passe l'ancienne en `superseded`, journal), `connect_definition_publish_fail` (session système : publication refusée ou interrompue, journal) |
| Applications | `connect_app_create`, `_update`, `_get`, `_list`, `_disable`, `_delete` ; `connect_app_resolve` (session système) |
| Connexions | `connect_connection_create` (clé, Basic, Bearer : connexion `pending` puis secret écrit par l'hôte), `_activate` (session système, après essai réussi), `_get`, `_list`, `_update` (libellé, visibilité, rôles), `_revoke`, `_delete`, `_test_record` (résultat d'un essai), `connect_connection_usable_list` (connexions qu'un acteur peut utiliser pour un connecteur) |
| Autorisation | `connect_oauth_begin` (session de l'appelant), `connect_oauth_consume` (session système, usage unique), `connect_oauth_complete`, `connect_oauth_fail` (session système) |
| Exécution | `connect_operation_prepare` (droit d'usage, état, portées, entrées validées par le Core ; rend la version en service et son empreinte, les noms des deux fonctions de l'opération, le moyen d'authentification, la configuration, le chemin du secret, la version du secret connue), `connect_usage_touch` (au plus une fois par minute). Les fonctions des connecteurs (`fn::connect_op_*`, §7.2) ne sont pas des fonctions publiques du module : elles ne sont appelées que par le Rust de `lyxal_connect`, sous l'identité en lecture seule |
| Renouvellement | `connect_refresh_claim`, `_complete`, `_fail`, `connect_refresh_due` (worker ou session système) |
| Webhooks | `connect_webhook_create`, `_get`, `_list`, `_delete` ; `connect_webhook_resolve` (session système : clé → schéma, chemin du secret, connexion) ; `connect_inbox_record` (session système : déduplication, événement) ; `connect_inbox_list`, `_get`, `_ack` ; `connect_webhook_renew_due`, `_renewed` |
| Interrogation (PR 5) | `connect_trigger_subscribe`, `_unsubscribe`, `_list` ; `connect_poll_claim`, `_commit` |
| Journal | `connect_audit_list`, `_verify` |
| Maintenance | `connect_purge_due` (sessions expirées, boîte d'arrivée échue, secrets des connexions supprimées restés à détruire) |

Toutes : `fn::result_ok` / `fn::error_result`, `COMMENT`, moins de 300 lignes, entrées par le moteur
du Core (§2.1), écriture principale vérifiée (`CONNECT_WRITE_FORBIDDEN`).

### 6.5. Événements (`events/connect_events.surql`)

`connect.connection.created`, `.activated`, `.updated`, `.reauth_required`, `.refresh_failed`
(seuil franchi, pas chaque échec), `.error`, `.revoked`, `.deleted` ; `connect.app.created`,
`.updated`, `.disabled` ; `connect.definition.published` (identifiant, version, empreinte,
origine ; jamais le texte) ; `connect.webhook.created`, `.expired`, `.deleted` ;
`connect.webhook.received` ; `connect.trigger.items` (PR 5). Charge : organisation, identifiants
(connexion, connecteur, point d'arrivée, message de la boîte), type d'événement du fournisseur,
code d'erreur ; **jamais** de jeton, de corps de webhook, d'adresse ni de compte extérieur en clair
(décision **L18**). Le consommateur lit le corps par `fn::connect_inbox_get` avec ses droits.

### 6.6. Erreurs `CONNECT_*` (`error/<thème>/`, rejouables, `fr` et `en`)

| Thème | Codes |
| :--- | :--- |
| `parametres` | `CONNECT_INVALID_PARAMETERS`, `CONNECT_INPUT_INVALID` (entrées d'une opération, détail par champ) |
| `permissions` | `CONNECT_PERMISSION_DENIED`, `CONNECT_WRITE_FORBIDDEN`, `CONNECT_CONNECTION_NOT_USABLE` |
| `catalogue` | `CONNECT_DEFINITION_NOT_FOUND`, `_DISABLED`, `_INVALID` (données hors format, opération sans ses deux fonctions, schéma spécial inconnu du binaire), `_CHECKSUM_MISMATCH`, `CONNECT_OPERATION_NOT_FOUND`, `CONNECT_TRIGGER_NOT_FOUND` |
| `publication` | `CONNECT_DEFINITION_FORBIDDEN_STATEMENT` (instruction ou fonction interdite dans le fichier, avec la ligne et la règle), `CONNECT_DEFINITION_VERSION_NOT_NEWER`, `CONNECT_DEFINITION_PUBLISH_EXPIRED` (jeton de publication échu), `CONNECT_DEFINITION_FINGERPRINT_MISMATCH` (texte installé différent du texte annoncé) |
| `connecteurs` | `CONNECT_REQUEST_INVALID` (description de requête refusée par Rust : forme, hôte, méthode, en-tête réservé, taille), `CONNECT_CONNECTOR_FAILED` (erreur levée par une fonction de connecteur, ou résultat qui n'est ni `fn::result_ok` ni `fn::error_result` ; avec l'identifiant, la version et l'empreinte, jamais les données) |
| `applications` | `CONNECT_APP_NOT_FOUND`, `_NOT_CONFIGURED`, `_DISABLED` |
| `connexions` | `CONNECT_CONNECTION_NOT_FOUND`, `_STATE_INVALID`, `_EXISTS`, `CONNECT_REAUTH_REQUIRED`, `CONNECT_SCOPE_MISSING` |
| `autorisation` | `CONNECT_OAUTH_STATE_INVALID`, `_STATE_EXPIRED`, `_DENIED` (refus de l'utilisateur chez le fournisseur), `_EXCHANGE_FAILED`, `_ACCOUNT_MISMATCH` (réautorisation avec un autre compte) |
| `renouvellement` | `CONNECT_REFRESH_IN_PROGRESS`, `_FENCED`, `_FAILED`, `_EXHAUSTED`, `CONNECT_SECRET_UNAVAILABLE` |
| `appels` | `CONNECT_DESTINATION_FORBIDDEN`, `CONNECT_REMOTE_UNAVAILABLE`, `_RATE_LIMITED`, `_REJECTED`, `_AUTH_FAILED`, `CONNECT_OUTCOME_UNKNOWN`, `CONNECT_RESPONSE_TOO_LARGE`, `CONNECT_RESPONSE_INVALID`, `CONNECT_CANCELLED` |
| `webhooks` | `CONNECT_WEBHOOK_NOT_FOUND`, `_SIGNATURE_INVALID`, `_TIMESTAMP_INVALID`, `_TOO_LARGE`, `_DUPLICATE` (informatif), `_SUBSCRIPTION_FAILED` |
| `declencheurs` | `CONNECT_POLL_IN_PROGRESS`, `CONNECT_POLL_FAILED` |

Retentables (`retryable: true`) : indisponibilité, débit, renouvellement en cours, secret
momentanément illisible. Statuts HTTP de l'hôte : 400, 403, 404, 409, 422, 429, 502, 503.

### 6.7. Seeds

`connect_auth.surql` (permissions, rôles), `connect_i18n.surql` (libellés). Les connecteurs ne
sont **pas** des seeds : ils sont installés par le hook `install` (§6.1, §7.4), lui aussi
rejouable (une version déjà en service avec la même empreinte ne change rien). Aucune application
ni connexion d'exemple dans les seeds (démonstrations : `tests/fixtures/`).

## 7. Les connecteurs : fichiers SurrealQL hybrides

Le CTO a demandé que les connecteurs s'écrivent en `.surql` et se changent à chaud. L'étude
(partie C de la recherche) a montré qu'on peut l'obtenir **sans** faire partir les appels de
SurrealDB : SurrealQL décrit chaque appel par des fonctions pures, Rust le fait (décision **L27**).
Ce chapitre remplace le format JSON et le « vocabulaire fermé » du plan d'origine.

### 7.1. Forme d'un fichier de connecteur (décision **L8**)

* **Source** : un fichier `crates/lyxal_connect/connectors/<id>.surql` par connecteur, relu par une
  personne comme du code. Il ne contient **que** des `DEFINE FUNCTION OVERWRITE` et des
  commentaires (§7.5) :
  * `fn::connect_op_<id>_v<majeure>_definition()` rend les **données** du connecteur : identifiant
    et version, libellés (clés `lyxal_i18n`), catégories, hôtes permis, adresse de base, moyens
    d'authentification (avec leurs schémas spéciaux, §7.3), débit, opération d'essai, et pour
    chaque opération : effet (`read` ou `write`), portées exigées, schéma d'entrée au format de
    règles du Core (décision **L10**), en-tête d'idempotence éventuel, plafond de pages ; pour
    chaque déclencheur : sorte, schéma de vérification, poignée de main, pointeurs JSON de
    l'identifiant et du type d'événement, champ de routage ;
  * pour chaque opération, `fn::connect_op_<id>_v<majeure>_<operation>_request($p)` et
    `fn::connect_op_<id>_v<majeure>_<operation>_response($p)` (§7.2) ;
  * pour un déclencheur par interrogation (PR 5), les mêmes deux fonctions sur l'opération de liste,
    dont la réponse rend en plus le curseur suivant et la clé de déduplication de chaque élément.
* **Noms** : le préfixe `fn::connect_op_` garde la convention `fn::<module>_<action>` (§7 des
  règles) et désigne sans ambiguïté le code des connecteurs ; `<id>` en `snake_case`, `<majeure>`
  le premier nombre de la version (`v0` en pré-production). Une connexion est liée à une version
  majeure ; une opération est désignée par `<connecteur>@<majeure>/<opération>`
  (`slack@0/chat_post_message`).
* **Versions** : `0.y.z` en pré-production. Une version publiée n'est jamais modifiée : une
  nouvelle teneur exige un nouveau numéro, plus grand que celui en service (§7.4).
* **Pas de seed généré** : le script `build_definitions.py` du plan d'origine disparaît ; les
  données sont lues en appelant la fonction de données au moment de l'installation ou de la
  publication, puis recopiées dans `connect_definition` (§6.2).

Esquisse (Slack, abrégée) :

```surql
-- connectors/slack.surql : connecteur Slack, version 0.1.0.
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret (§7.5).

DEFINE FUNCTION OVERWRITE fn::connect_op_slack_v0_definition() -> object {
    RETURN {
        id: "slack", version: "0.1.0",
        labels: { name: "connect.slack.name", description: "connect.slack.description" },
        categories: ["communication"],
        hosts: { exact: ["slack.com"], suffixes: [] },
        base_url: "https://slack.com/api",
        auth: [{
            kind: "oauth2_code",
            authorize_url: "https://slack.com/oauth/v2/authorize",
            token_url: "https://slack.com/api/oauth.v2.access",
            pkce: "none", scope_separator: ",", client_auth: "client_secret_post",
            default_scopes: ["chat:write"],
            token_fields: { account_id: "/team/id", account_label: "/team/name" },
            refresh: "when_rotation_enabled",
            apply: "bearer"
        }],
        rate_limit: { per_second: 1, burst: 2, level: "connection" },
        test: { operation: "auth_test" },
        operations: [{
            id: "chat_post_message", effect: "write", scopes: ["chat:write"],
            input: {
                fields: {
                    channel: { pipeline: [{ rule: "required_string", options: { max_length: 80 } }], required: true },
                    text: { pipeline: [{ rule: "required_string", options: { max_length: 40000 } }], required: true }
                },
                unknown_keys: "reject"
            }
        }],
        triggers: [{
            id: "event", kind: "webhook_app", route_by: "/team_id",
            verification: "slack_v0", handshake: "slack_url_verification",
            event_id: "/event_id", event_type: "/event/type"
        }]
    };
} COMMENT "Slack 0.1.0 : données du connecteur" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_slack_v0_chat_post_message_request($p: object) -> object {
    RETURN {
        method: "POST",
        path: ["chat.postMessage"],
        headers: { "content-type": "application/json; charset=utf-8" },
        body: { json: { channel: $p.input.channel, text: string::trim($p.input.text) } },
        auth: "bearer"
    };
} COMMENT "Slack chat.postMessage : construit la requête ({ input, config, account, page, language })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_slack_v0_chat_post_message_response($p: object) -> object {
    LET $language = $p.language ?? "fr";
    IF $p.response.body.ok == true {
        RETURN fn::result_ok({ output: $p.response.body.message });
    };
    IF $p.response.body.error == "ratelimited" {
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language,
            { provider_code: "ratelimited", retry_after: $p.response.headers["retry-after"] });
    };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language,
        { status: $p.response.status, provider_code: $p.response.body.error });
} COMMENT "Slack chat.postMessage : lit la réponse ({ response: { status, headers, body }, input, page, language })" PERMISSIONS FULL;
```

### 7.2. Contrat des fonctions de requête et de réponse (décision **L27**)

**Fonction de requête.** Elle reçoit `$p = { input, config, account, page, language }` :
entrées **déjà validées** par `fn::connect_operation_prepare` (schéma de l'opération, moteur du
Core), configuration non secrète de la connexion (sous-domaine, région, utilisateur incarné),
compte extérieur (identifiant et libellé), page suivante (rien au premier appel), langue. Elle ne
reçoit **jamais** de secret, d'identifiant d'organisation ni d'adresse complète. Elle rend une
**description de requête**, que Rust contrôle champ par champ avant tout envoi :

| Champ | Forme | Contrôle de Rust |
| :--- | :--- | :--- |
| `method` | `GET`, `POST`, `PUT`, `PATCH`, `DELETE` | Liste fermée ; l'effet (`read` ou `write`) qui gouverne les reprises (§5.3) vient des **données**, pas de la méthode |
| `path` | Liste de segments (`["calendars", $p.input.calendar_id, "events"]`) | Chaque segment encodé par Rust, jamais `.` ni `..`, joint à l'adresse de base déclarée ; la fonction ne choisit jamais l'hôte. Seule exception, déclarée dans les données : l'étiquette de sous-domaine (`config.subdomain`), contrôlée comme une étiquette DNS et insérée dans un suffixe déclaré (§5.1) |
| `query` | Objet de chaînes ou de listes de chaînes | Encodé par Rust ; 64 paramètres, 8 Kio au plus |
| `headers` | Objet, noms en minuscules | Refusés : `authorization`, `proxy-authorization`, `cookie`, `host`, `content-length`, `transfer-encoding`, `connection`, `te`, `upgrade`, et tout en-tête où le moyen d'authentification met le secret ; 32 en-têtes, 8 Kio au plus |
| `body` | `{ json }`, `{ form }`, `{ text, content_type }`, `{ base64, content_type }`, ou `{ encoder, value }` (encodeur nommé du §7.3, ex. `mime_base64url`) | Taille plafonnée (4 Mio) ; un seul genre de corps |
| `auth` | Nom d'un moyen `apply` des données de la connexion, ou `"none"` si les données le permettent | Le secret est lu dans `lyxal_secrets` et appliqué par `lyxal_outbound` (§5.5), au dernier moment, seulement vers un hôte déclaré |

Toute autre clé, ou une valeur hors forme, donne `CONNECT_REQUEST_INVALID` (sans envoi).

**Fonction de réponse.** Elle reçoit `$p = { response, input, page, language }` où `response =
{ status, headers, body }` : en-têtes en minuscules, sans `set-cookie` ; corps décodé en objet si
le type est JSON, en texte si c'est du texte, sinon remplacé par `{ size, content_type }` (le corps
binaire n'est pas confié à SurrealQL en V1). Elle est appelée sur la **réponse finale**, après les
reprises génériques de `lyxal_outbound` (`429`, `5xx`, réseau : §5.3). Elle rend :

* `fn::result_ok({ output, next })` : `output` est rendu à l'appelant ; `next` (facultatif) est
  donné tel quel à la fonction de requête comme `page` pour la page suivante, jusqu'au plafond de
  pages demandé par l'appelant et à celui des données ;
* ou `fn::error_result(code, language, details)` avec un code **de la liste fermée** des
  connecteurs : `CONNECT_REMOTE_REJECTED`, `CONNECT_REMOTE_RATE_LIMITED`,
  `CONNECT_REMOTE_UNAVAILABLE`, `CONNECT_REMOTE_AUTH_FAILED`, `CONNECT_SCOPE_MISSING`,
  `CONNECT_RESPONSE_INVALID`, `CONNECT_INPUT_INVALID` ; `details` peut porter `provider_code`,
  `status` et `retry_after`. Rust applique la classe ainsi rendue selon les règles du §5.3, dans le
  même budget d'essais (une lecture `CONNECT_REMOTE_RATE_LIMITED` est reprise ; une écriture sans
  clé d'idempotence ne l'est pas) ; `CONNECT_REMOTE_AUTH_FAILED` provoque au plus un
  renouvellement du jeton (§8.3).

Un résultat qui n'est ni l'un ni l'autre, un code hors liste, une erreur levée par la fonction ou
un délai dépassé donnent `CONNECT_CONNECTOR_FAILED`, avec l'identifiant, la version et
l'empreinte du connecteur, jamais les données.

Ce que ces fonctions **ne font pas** : elles ne touchent ni au réseau, ni aux secrets, ni aux
tables, et ne décident ni des reprises ni du débit. Toute transformation propre à un enchaînement
(mise en forme d'un message, calcul entre deux étapes) relève du **module appelant** (plus tard
l'automatisation), pas du connecteur.

### 7.3. Schémas spéciaux, écrits une fois en Rust (décision **L9**)

Ce qui demande un état, de la cryptographie ou un dialogue en plusieurs temps reste en Rust, dans
une **liste fermée** de schémas nommés que les données d'un connecteur désignent par leur nom :

| Famille | Valeurs de la V1 |
| :--- | :--- |
| Authentification (`apply`, `kind`) | `none`, `api_key_header`, `api_key_query`, `basic`, `bearer`, `oauth2_code`, `oauth2_client_credentials`, `oauth2_jwt_bearer` |
| Vérification d'un webhook (`verification`) | `stripe_v1`, `slack_v0`, `hmac_sha256_hex` (en-tête et préfixe paramétrables : GitHub `sha256=`, webhook générique), `shared_token` (comparaison en temps constant : `clientState` Microsoft, `X-Goog-Channel-Token`), `none` (refusé hors HTTP générique, signalé « faible » à l'écran) |
| Poignée de main (`handshake`) | `slack_url_verification`, `ms_graph_validation_token`, `google_channel_sync` |
| Encodeurs de corps (`encoder`) | `mime_base64url` (message Gmail fabriqué par `lettre`, déjà dans l'arbre, MIT/Apache ; jamais `lyxal_mail_proto`, AGPL) |
| Cycle de vie d'un abonnement | `google_watch` (Agenda, Drive), `ms_graph_subscription` (création, renouvellement, suppression, notifications de cycle de vie) |

Ajouter une valeur = une PR de `lyxal_connect` relue (code Rust testé), jamais une publication à
chaud. Une définition qui nomme un schéma inconnu du binaire est refusée
(`CONNECT_DEFINITION_INVALID`). C'est l'équivalent des « scripts nommés » de Nango
(`webhook_routing_script`, `post_connection_script`), en nombre limité.

### 7.4. Installation et publication à chaud (décision **L28**)

Un seul chemin, en Rust (`DefinitionInstaller`), sert à la release et à la publication :

1. **Contrôle** du texte par `ConnectorChecker` (§7.5) ; empreinte SHA-256 du texte
   (`lyxal_crypto::sha256`).
2. **Ouverture** :
   * publication : `fn::connect_definition_publish_begin` dans la **session de l'appelant**
     (droit `connect.definition.publish`, assurance la plus haute et récente, version plus grande
     que celle en service pour cette majeure, ou majeure nouvelle) rend un jeton de publication de
     60 s ;
   * release : hook `install` de `ConnectModule`, session système, origine `release`. Une version
     déjà en service avec la même empreinte ne change rien (rejouable) ; une version **plus
     récente publiée à chaud** est gardée, et la sonde signale « version du binaire plus ancienne
     que la version en service » (information, pas dégradation) ; même numéro et autre empreinte :
     `CONNECT_DEFINITION_CHECKSUM_MISMATCH` (en pré-production, la base de développement est
     recréée, §0.3).
3. **Installation dans une seule transaction**, par la session système : les
   `DEFINE FUNCTION OVERWRITE` du fichier ; les `REMOVE FUNCTION` des fonctions de la version
   précédente absentes de la nouvelle (liste calculée par Rust, jamais écrite dans le fichier) ;
   puis `fn::connect_definition_register({ token ou origine, id, version, fingerprint, source,
   functions })`, qui appelle la fonction de données, contrôle les données contre le format, vérifie
   que chaque opération a exactement ses deux fonctions dans la liste `functions` relevée par le
   contrôle, écrit la ligne de version (`in_service`), passe l'ancienne en `superseded`, écrit le
   journal et publie `connect.definition.published`. Tout refus lève une erreur : la transaction
   est annulée et **les fonctions précédentes restent en place** (à vérifier en PR 1 : un
   `DEFINE FUNCTION` est bien défait par l'annulation de sa transaction en 3.3.4).
4. **Échec** : `fn::connect_definition_publish_fail` journalise le refus (règle du contrôle et
   ligne, ou code de la base), sans le texte.

Route : `POST /api/v1/connect/definitions` (session, texte du fichier dans le corps, 256 Kio au
plus ; §11). **Retour arrière** : republier le texte d'une version antérieure (lisible par
`fn::connect_definition_source_get`) sous un **nouveau** numéro ; les numéros ne reculent jamais.
**Report dans le dépôt** : une version publiée à chaud qui doit durer est reportée dans
`connectors/<id>.surql` par une PR, avec un numéro au moins égal ; la sonde liste les connecteurs
dont la version en service ne vient pas du binaire.

**Savoir quel code a fait quel appel.** `fn::connect_operation_prepare` rend la version en service
et son empreinte. Les requêtes en lecture seule qui appellent `_request` puis `_response` lisent,
**dans la même instruction**, l'empreinte en service : la fonction et l'empreinte viennent donc du
même état de la base. `ExecuteOutput` et `ConnectError` portent `definition: { id, version,
request_fingerprint, response_fingerprint }` (les deux empreintes ne diffèrent que si une
publication a eu lieu entre la requête et la réponse ; c'est noté, pas refusé, car la requête est
déjà partie). L'historique de l'appelant (plus tard l'automatisation) garde ces valeurs ; le
journal de `lyxal_connect` garde chaque publication avec son empreinte, et la ligne de version
garde le texte : toute empreinte mène au code exact.

### 7.5. Garde-fous (décision **L29**)

SurrealDB ne garantit pas qu'une fonction est pure. Les garde-fous sont donc cumulés :

1. **Contrôle du fichier** (`ConnectorChecker`, en Rust, à un seul endroit), appliqué **par la
   CI** (`scripts/ci/check_connectors.py` lance le contrôle sur `connectors/*.surql` et vérifie que
   chaque fichier de `tests/fixtures/connectors_refused/` est refusé avec la règle attendue), **à
   l'installation** et **à la publication**. Il fonctionne sur **liste blanche** :
   * instructions permises : `DEFINE FUNCTION OVERWRITE fn::connect_op_<id>_v<majeure>_…` (même
     `<id>` et même majeure que les données, `COMMENT` obligatoire), et dans leur corps `LET`,
     `IF`, `FOR`, `RETURN`, `THROW` ; tout le reste est refusé, en particulier `CREATE`, `UPDATE`,
     `UPSERT`, `DELETE`, `RELATE`, `INSERT`, tout autre `DEFINE`, `REMOVE`, `ALTER`, `LIVE`, `KILL`,
     `USE`, `BEGIN`, `COMMIT`, `CANCEL`, `SLEEP`, `INFO`, `SHOW` ;
   * aucune lecture de table : ni `SELECT`, ni `FROM`, ni identifiant d'enregistrement littéral
     (`table:id`), ni parcours de graphe (`->`, `<-`), ni fonction `record::*`, `search::*`,
     `session::*` ;
   * fonctions permises : familles pures de SurrealQL (`string::*`, `array::*`, `object::*`,
     `math::*`, `time::*`, `duration::*`, `type::is::*`, conversions `<…>`, `encoding::base64::*`,
     `value::*`), primitives du Core d'une liste nommée (`fn::validation_*`, `fn::sanitize_*`,
     `fn::utils_*` qui ne lisent aucune table), `fn::result_ok`, `fn::error_result`, et les
     fonctions du connecteur lui-même ; **aucune fonction réseau** (`http::*`) ni aucune autre ;
   * taille du fichier (256 Kio), d'une fonction (environ 300 lignes, §5.3 des règles).
   Analyse : par l'analyseur de SurrealDB si le SDK 3.3 l'expose, sinon par un découpage lexical
   propre (chaînes, commentaires, mots-clés) ; **à trancher en PR 1**.
2. **Identité en lecture seule** : `_definition`, `_request` et `_response` sont appelées par une
   connexion propre de l'hôte, ouverte sous un utilisateur de base de rôle **VIEWER**
   (`lyxal_connect_runner`), avec un `TIMEOUT` d'instruction (2 s ; essai de l'étude : le
   `TIMEOUT` d'instruction est bien respecté). Constaté sur 3.3.4 **[essai]** : sous VIEWER, une
   fonction qui fait `CREATE` **n'écrit aucune ligne**, mais l'échec est **silencieux** (la
   fonction continue) et **la table est quand même définie**. Un utilisateur VIEWER lit aussi
   toutes les tables, sans les permissions par ligne **[mémoire, à vérifier en PR 1]** : c'est
   pourquoi le contrôle 1 interdit toute lecture de table. Alternative à comparer en PR 1 : un
   accès d'enregistrement sans aucun droit de table (plus étroit que VIEWER). Création de
   l'utilisateur et rangement de son mot de passe (configuration de l'hôte) précisés en PR 1.
3. **Mode strict** : parce qu'une écriture refusée peut quand même définir une table, la base
   tourne en **mode strict** (aucune table créée implicitement) si la PR 1 montre qu'il est
   compatible avec l'installation par le runtime ; sinon, toutes les tables étant déclarées par les
   manifestes, la sonde compare chaque minute les tables de la base à cette liste et passe en
   « dégradé », avec une entrée de journal, dès qu'une table non déclarée apparaît.
4. **Pas de transaction annulée** comme garde-fou : constaté sur 3.3.4 **[essai]**, les
   instructions d'un bloc `BEGIN … CANCEL` **ne sont pas exécutées du tout** ; ce moyen ne sert à
   rien ici et n'est pas utilisé.
5. **Rust ne fait pas confiance au résultat** : description de requête contrôlée (§7.2), hôte
   jamais choisi par la fonction, secret jamais visible d'elle, codes d'erreur sur liste fermée,
   sortie bornée en taille.
6. **Droit, assurance et journal** pour la publication (§7.4) ; relecture humaine par PR pour les
   fichiers du dépôt.

### 7.6. Catalogue de centaines de connecteurs (§9 de la recherche)

1. **Brouillon généré depuis OpenAPI** par un outil hors exécution (`scripts/connect/openapi_draft.py`) :
   fichier `connectors/<id>.surql` avec la fonction de données (opérations, schémas d'entrée
   convertis dans le format de règles du Core, moyens d'authentification lus dans
   `securitySchemes`) et des fonctions de requête et de réponse simples ; puis **curation
   humaine** (une vingtaine d'opérations utiles, noms stables, libellés, pagination, erreurs du
   fournisseur). Jamais de génération à l'exécution.
2. **Banc commun obligatoire** pour chaque fichier (idée d'Airbyte) : contrôle du §7.5 ; données
   conformes au format ; hôtes cohérents avec `base_url` et les adresses OAuth ; chaque opération a
   **au moins un cas enregistré** (entrée → description de requête attendue ; réponse enregistrée →
   résultat attendu), joué dans le banc SurrealQL et par le faux fournisseur Rust (§15) ; aucun
   secret dans les enregistrements (recherche de motifs de jetons) ; libellés présents en `fr` et
   `en`.
3. **Propriétaire et état** par connecteur (`maintainers`, `stability`: `beta` / `stable`, dans les
   données) affichés dans la console ; la sonde compte les erreurs par connecteur et par version
   pour repérer celui qui casse.
4. **Recherche** plein texte (SurrealDB, §4) ; vecteurs plus tard.

## 8. Autorisation et jetons

### 8.1. Applications OAuth (décision **L11**)

Deux portées : **installation** (l'administrateur de la plateforme inscrit « Lyxal » chez Google,
Microsoft, Slack) et **organisation** (une organisation apporte sa propre application : exigée par
certains clients Microsoft, utile pour les portées Gmail « restreintes », §10). Une connexion
utilise l'application de son organisation si elle existe, sinon celle de l'installation. Le secret
client est dans `lyxal_secrets` (portée de l'application), jamais dans `connect_app`.

Les organisations peuvent apporter leur propre application **dès la V1** (réponse **Q3**).

**Adresse de retour unique** de l'installation : `https://<public_base_url>/api/v1/connect/oauth/callback`
(section `[connect] public_base_url` de `lyxal-server`, obligatoire pour activer OAuth), à
inscrire une fois dans chaque application. `public_base_url` est **le domaine de la console**
(réponse **Q5**) : retours OAuth et webhooks sont servis sous `/api/v1/connect/` de ce domaine, ce
qu'exige le cookie `__Host-` du témoin de navigateur.

### 8.2. Parcours d'autorisation (décision **L13**)

1. `POST /api/v1/connect/oauth/start` (session de l'utilisateur) : l'hôte tire `state` (32 octets,
   `OsRng`), `code_verifier` (32 octets → 43 caractères base64url) et un témoin de navigateur ;
   `fn::connect_oauth_begin` contrôle le droit, le connecteur permis, les portées demandées (au plus
   celles de la définition), l'adresse de retour (`fn::sanitize_safe_redirect` : chemin relatif de
   la console seulement) et range `sha256(state)`, le vérificateur et `sha256(témoin)` ; l'hôte
   pose le témoin dans un cookie `__Host-` `HttpOnly`, `Secure`, `SameSite=Lax`, 10 min, et rend
   l'adresse d'autorisation (PKCE `S256` sauf si la définition dit `none` ; `prompt`,
   `access_type=offline`, `include_granted_scopes` selon la définition).
2. Le navigateur va chez le fournisseur ; l'utilisateur accepte.
3. `GET /api/v1/connect/oauth/callback?state&code` (sans session obligatoire) :
   `fn::connect_oauth_consume` (session système) trouve la session par `sha256(state)`, vérifie
   l'expiration et **le témoin du cookie** (empêche qu'un tiers fasse atterrir son propre compte
   chez la victime), la **consomme** (usage unique) et rend le vérificateur et le contexte ; une
   erreur du fournisseur (`error=access_denied`) donne `CONNECT_OAUTH_DENIED`. Si le fournisseur
   renvoie `iss` (RFC 9207), il est comparé à celui de la définition.
4. L'hôte échange le code (`lyxal_outbound`, `Fixed` sur `token_url`), lit le compte extérieur
   (champs déclarés de la réponse, ou opération `whoami`), écrit le secret (§8.5) puis appelle
   `fn::connect_oauth_complete` (connexion `active`, portées **réellement accordées**). Une
   réautorisation doit revenir avec **le même compte extérieur** (`CONNECT_OAUTH_ACCOUNT_MISMATCH`
   sinon).
5. Redirection vers l'adresse de retour de la console, avec un code de résultat, jamais de jeton.

Alternative au vérificateur rangé en base : le dériver de `state` par HKDF sous une clé de l'hôte
(rien à ranger). Écartée : une clé de plus à gérer pour un gain faible, le champ étant illisible et
détruit au bout de 10 minutes.

**Autorisation progressive** : une opération exigeant une portée non accordée rend
`CONNECT_SCOPE_MISSING` avec la liste ; la console propose « Autoriser l'accès supplémentaire »
(nouveau parcours avec l'union des portées).

### 8.3. Renouvellement (décision **L12**)

* **À l'usage** : avant un appel, si l'expiration est à moins de la marge (5 min), renouveler.
* **Réservation** : `fn::connect_refresh_claim({ connection, node })` pose
  `claim_node`, `claim_until` (30 s) et incrémente `claim_generation` si la réservation est libre ;
  sinon `CONNECT_REFRESH_IN_PROGRESS` et l'appelant attend puis relit le secret. Le résultat est
  enregistré par `fn::connect_refresh_complete({ connection, generation, … })` **seulement** si la
  génération est toujours la sienne (`CONNECT_REFRESH_FENCED` sinon). Indispensable pour les
  fournisseurs qui **changent le jeton de renouvellement à chaque usage** (Microsoft ; Slack avec
  rotation) : deux nœuds qui renouvellent ensemble perdraient la connexion. Pendant l'échange, le
  nœud **prolonge** sa réservation toutes les 10 s (`fn::connect_refresh_extend`, même garde) :
  les reprises sur `429` et `Retry-After` (jusqu'à 60 s) ne la laissent pas échoir ; réservation
  perdue : échange abandonné (relecture de PR 2).
* **Écriture gardée** (relecture de PR 2) : la nouvelle valeur est scellée en Rust par
  `lyxal_secrets` (`SecretsClient::seal_managed_token`, `SealedVersion`) puis écrite par
  `fn::connect_refresh_complete` **dans la transaction qui vérifie la réservation**, par le contrat
  public `fn::secrets_version_add` (numéro de version attendu) : un nœud qui a perdu sa
  réservation, ou un écrivain en retard sur une valeur plus récente, n'écrit rien. Si l'écriture
  est refusée après un renouvellement réussi chez un fournisseur à rotation, la connexion passe en
  `reauth_required` (rien n'est masqué ; événement), sauf réservation perdue ou valeur plus récente
  déjà écrite.
* **Erreurs** : `invalid_grant` (ou `401` répété) → `reauth_required` ; autres échecs →
  `refresh_attempts` + 1, nouvel essai à l'usage suivant ou par la tâche ; après 4 jours d'échecs
  continus → `refresh_exhausted`, état `error`, événement `connect.connection.refresh_failed`.
* **Tâche de fond** `connect.refresh` (toutes les 15 min) : ne renouvelle que les connexions dont le
  jeton de renouvellement risque d'expirer faute d'usage (fenêtre glissante Microsoft ≈ 90 jours,
  rotation Slack) ; une connexion inutilisée à jeton durable n'est pas touchée (pas d'écriture
  inutile).
* **Cache en mémoire** par nœud : jeton d'accès gardé jusqu'à l'expiration moins la marge, clé
  `(connexion, version du secret)` ; un `401` vide l'entrée, relit le secret (un autre nœud a pu
  renouveler), puis renouvelle une fois au plus.

### 8.4. Autres moyens

* **Clé d'API, Basic, Bearer** : saisis dans la console, envoyés à l'hôte dans le corps d'un `POST`,
  écrits directement dans `lyxal_secrets`, puis **opération d'essai** ; `active` seulement si l'essai
  réussit.
* **`client_credentials`** : jeton jamais rangé (cache en mémoire seulement) ; seul le secret client
  est dans le coffre-fort.
* **Compte de service Google** (JWT RS256, délégation à l'échelle du domaine) : clé privée dans
  `lyxal_secrets` (`export_pkcs8` / `import_pkcs8`), utilisateur à incarner dans la configuration de
  la connexion. Mécanisme en PR 0 (FCM) ; usage par le connecteur Google en V1.1 (décision **L19**).

### 8.5. Rangement dans `lyxal_secrets`

| Chemin (portée de l'organisation, ou de l'installation pour une application de l'installation) | Valeur JSON |
| :--- | :--- |
| `connect/apps/<clé de l'application>/client_secret` | `{ client_secret }` |
| `connect/connections/<clé de la connexion>/credentials` | OAuth : `{ access_token, refresh_token, token_type, expires_at, scope }` ; clé : `{ api_key }` ; Basic : `{ username, password }` ; compte de service : `{ private_key_pkcs8, client_email }` |
| `connect/webhooks/<clé du point d'arrivée>/signing_secret` | `{ secret }` (Stripe `whsec_…`, *signing secret* Slack, `clientState` Microsoft) |

Consommateur prévu `lyxal_connect` ; visibilité `restricted`. Les identifiants d'une connexion
OAuth (jetons renouvelés par Lyxal) sont de la sorte **`managed_token`** (§8.8) : 2 versions
gardées, pas d'entrée de journal ni d'événement par renouvellement ou par lecture du module,
compteurs sur la fiche et une entrée de journal par jour d'activité. Sans elle, une connexion
Google ou Microsoft utilisée en continu produirait ≈ 24 versions et autant d'entrées de journal
par jour, plus une entrée par lecture non servie par le cache (constat qui a motivé la question
**Q4**). Les clés d'API, mots de passe, secrets clients et secrets de signature, saisis par des
personnes, gardent la sorte ordinaire (`api_key`, `password`, `oauth_client`, `generic`) et son
journal complet.

### 8.6. Révocation et suppression (décision **L24**)

Révocation : appel du point de révocation déclaré (Google `revoke`, Slack `auth.revoke`), au mieux
(un échec est noté au journal, pas bloquant), puis état `revoked`. Suppression : abonnements de ses
points d'arrivée supprimés chez le fournisseur au mieux (**décision du CTO, PR 5**, §21), puis
révocation, puis **destruction immédiate** des versions du secret (pas seulement la suppression douce de 30 jours).
Pour un `managed_token`, c'est une règle du sous-plan §8.8 (point 5). Pour un secret ordinaire
(clé d'API, mot de passe, secret de signature d'un webhook), **décision du CTO (PR 4)** :
destruction immédiate aussi, par le contrat public `fn::secrets_consumer_secret_destroy` de
`lyxal_secrets` (session système, fiche `restricted` dont `lyxal_connect` est le seul
consommateur, sans protection contre la purge, entrées `secret.delete` et `secret.purge`).

Nettoyage repérable (relecture de PR 2) : la destruction est notée sur la connexion
(`secret_destroyed_at`, par `fn::connect_connection_secret_destroy`, session système). Si le
coffre-fort la refuse, la connexion reste `deleted` avec son secret marqué restant : la suppression
est rejouable (révocation et destruction retentées) et la tâche `connect.purge` reprend la
destruction des connexions supprimées depuis plus de 15 minutes.

### 8.7. Corps des webhooks reçus

Le corps d'un webhook reçu est gardé **7 jours** dans `connect_inbox` (réponse **Q6** ; réglable de
1 à 30 jours par `connect_settings`), puis purgé par la tâche `connect.purge` ; il n'est jamais
recopié dans un événement.

### 8.8. Sous-plan `lyxal_secrets` : sorte `managed_token` (PR 2, décision **L30**, réponse **Q4**)

Le CTO a retenu une sorte « jeton » plus légère dans `lyxal_secrets`. C'est une **dépendance** de
ce plan envers un changement de `lyxal_secrets`, faite dans la PR 2, la première qui écrit des
jetons. Ce sous-plan en fixe le contenu ; il a été relu par le CTO avec la PR 2 (point 5
validé le 2026-11-30).

**Ce qui existe aujourd'hui** (lu dans `crates/lyxal_secrets`, README et SurrealQL) :

* `secrets_secret.kind` prend une valeur parmi `api_key`, `password`, `token`, `oauth_client`,
  `certificate`, `private_key`, `signing_key`, `connection_string`, `generic` ; c'est une
  **étiquette descriptive** : aucune règle ne dépend d'elle.
* Chaque écriture de valeur crée une version (`fn::secrets_version_add`, numéro suivant
  obligatoire) ; `current` passe sur la nouvelle, l'ancienne devient `previous` ; au-delà de
  `max_versions` (réglage de l'installation ou de l'organisation, 10 par défaut, de 1 à 100), les
  plus anciennes sans étiquette sont détruites.
* Journal chaîné (`secrets_audit`, une entrée par opération, rang unique par organisation, écrit
  par les `DEFINE EVENT`) : l'événement `secrets_version_journal` écrit `version.create` à chaque
  version et publie `secrets.version.created` ; chaque lecture crée un ticket
  (`secrets_read_ticket`, usage unique, 60 s) dont la garde écrit l'entrée `secret.read`.
* Pour un jeton renouvelé toutes les heures, cela fait par jour ≈ 24 versions, 24 entrées
  `version.create`, 24 événements, 24 destructions de versions (au-delà de 10), et une entrée
  `secret.read` par lecture non servie par le cache.

**Pourquoi une sorte nouvelle et pas `token`** : `token` décrit aujourd'hui un jeton **saisi par
une personne** (jeton d'API d'un fournisseur de SMS, par exemple) ; l'alléger ferait perdre le
journal complet à ces secrets-là. La nouvelle valeur `managed_token` veut dire « jeton écrit et
renouvelé par un module de l'hôte ».

**Règles de `managed_token`** :

1. **Création** par la session système seulement, avec **un seul** consommateur annoncé (le module,
   ici `lyxal_connect`), visibilité `restricted` ; jamais `revealable` ; aucune lecture humaine (une
   tentative est refusée et journalisée comme aujourd'hui). La sorte ne change plus après la
   création (ni vers `managed_token`, ni depuis).
2. **Versions** : 2 gardées (`current` et `previous`), quel que soit `max_versions` ; la plus
   ancienne est détruite à chaque nouvelle version. Pas de période de rotation (`rotation_period`
   refusé : c'est le module qui renouvelle), pas de demande de changement (la session système n'y
   est déjà pas soumise).
3. **Écriture d'une version par la session système pour le consommateur annoncé** : ni entrée
   `version.create`, ni entrée de destruction de l'avant-dernière version, ni événement
   `secrets.version.created` ; la fiche reçoit `token_writes` (compteur) et `last_token_write_at`.
   La **première** version, et toute écriture par un autre chemin, restent journalisées comme
   aujourd'hui.
4. **Lecture par la session système pour le consommateur annoncé** : pas de ticket ni d'entrée
   `secret.read` par lecture ; la fiche reçoit `token_reads` et `last_token_read_at`, mis à jour au
   plus une fois par minute (même motif que `connect_usage_touch`). Les contrôles d'aujourd'hui
   s'appliquent (secret actif, version active, consommateur dans la liste) ; un refus est
   journalisé comme aujourd'hui (`fn::secrets_audit_denied`).
5. **Suppression** par la session système : purge immédiate des versions et de la fiche ; la
   protection contre la purge ne s'applique pas à cette sorte (**validé par le CTO le
   2026-11-30**, comme le font Nango, Pipedream et Zapier : révocation chez le fournisseur, puis
   destruction des identifiants), car le jeton vient d'être révoqué
   chez le fournisseur et le garder 30 jours prolongerait le risque sans rien apporter. Entrées de
   journal `secret.delete` et `secret.purge` comme aujourd'hui.
6. **Résumé journalier** : la maintenance de `lyxal_secrets` (toutes les 10 min) écrit, pour chaque
   `managed_token` qui a eu de l'activité, **une entrée par jour** `token.activity` (écritures et
   lectures du jour, première et dernière heure, versions en cours), puis remet les compteurs du
   jour à zéro. Le journal reste chaîné et vérifiable par `fn::secrets_audit_verify`.
7. **Rescellement** après rotation d'une clé d'organisation, désactivation, destruction humaine,
   lecture refusée : journalisés comme aujourd'hui.

**Changements dans `lyxal_secrets`** : valeur `managed_token` de `kind` et ses gardes
(`schema/02_secrets_secret.surql`, événements) ; champs `token_writes`, `token_reads`,
`last_token_write_at`, `last_token_read_at` ; conservation à 2 dans `fn::secrets_version_add` et
la garde des versions ; branche sans entrée par opération dans `secrets_version_journal` ; lecture
sans ticket pour la session système (`fn::secrets_read_envelope` ou fonction voisine, à nommer
dans la PR) ; purge immédiate ; entrée `token.activity` dans `SecretsMaintenance` ; méthodes de
`SecretsClient` (`write_managed_token`, `read_managed_token`) ; code d'erreur
`SECRETS_KIND_RESERVED` (sorte réservée à la session système, ou changement de sorte) ;
essais SurrealQL (création refusée hors session système, 2 versions, aucune entrée par écriture ni
lecture, entrée journalière, refus journalisés, purge sans protection, chaîne vérifiée) ;
`crates/lyxal_secrets/README.md` et `ROADMAP.md` mis à jour dans la même PR. Taille : S
(≈ 1 000 lignes). Aucune autre sorte ne change de comportement.

## 9. Webhooks entrants et déclencheurs

### 9.1. Réception (décision **L14**)

`POST /api/v1/connect/webhooks/<clé>` sur `lyxal-server`, **sans session** :

1. Taille bornée (réglage, 256 Kio par défaut) **avant** lecture complète ; débit par adresse et
   par adresse IP (masquée au journal).
2. `fn::connect_webhook_resolve` (session système) : clé inconnue ou désactivée → `404` identique
   en contenu et en délai approximatif.
3. **Poignée de main** si demandée par le schéma (renvoyer le `challenge` Slack, le
   `validationToken` Microsoft en texte, accepter le message `sync` Google).
4. **Vérification** par le schéma nommé, secret lu dans `lyxal_secrets` (cache court) ; horodatage
   signé à moins de 5 minutes ; échec → `401` sans détail, compteur pour la sonde.
5. `fn::connect_inbox_record` : déduplication par `[point d'arrivée, identifiant d'événement]`
   (réponse `200` à un doublon, sans nouvel événement), écriture, `connect.webhook.received`.
6. Réponse **rapide** (`200` ou `202`) : aucun traitement métier pendant la requête (Slack attend
   une réponse sous 3 s, Microsoft sous 3 s pour les notifications).

**Webhook d'application** (Slack) : une seule adresse pour l'application de l'installation ; la
connexion est trouvée par le champ de routage (`team_id`). **Abonnement** (Google, Microsoft) : une
adresse par abonnement, créée par l'API du fournisseur au moment de l'abonnement ; tâche
`connect.webhook_renew` (toutes les heures) qui renouvelle avant expiration et traite les
notifications de cycle de vie Microsoft. **Manuel** (Stripe, générique) : Lyxal crée l'adresse et
le secret, l'humain les colle chez le service (ou, pour Stripe, Lyxal crée le point d'arrivée par
l'API si la clé le permet et range le secret rendu une seule fois).

### 9.2. Interrogation (PR 5, décision **L21**)

Pour les services sans webhook ou en complément (Gmail par `historyId`, Agenda par `syncToken`) :
abonnement `connect_poll_state` ; tâche `connect.poll` du planificateur, réservée par abonnement ;
opération de liste du connecteur, dont la fonction de réponse rend les éléments, le curseur suivant
et la clé de chaque élément ; **déduplication déclarée** dans les données (identifiant unique ou
plus grand horodatage, idée de Pipedream), appliquée en SurrealQL par `fn::connect_poll_commit` ; nouveaux éléments rangés dans la boîte d'arrivée et événement
`connect.trigger.items`. Premier passage : prendre le curseur courant **sans** signaler l'existant.
Curseur invalide (`410 Gone` de Google) : reprise d'un curseur neuf et événement d'avertissement.

## 10. Rust de `lyxal_connect`

| Élément | Rôle |
| :--- | :--- |
| `ConnectStore` | Un appel typé d'une ligne par fonction (`call_fn`), `XxxParams` / `XxxResult` nommés |
| `Catalog` | Données des versions en service lues en base (cache par `[id, version, empreinte]`, vidé à l'événement `connect.definition.published`), schémas spéciaux résolus ; une définition qui demande un schéma inconnu du binaire est refusée (`CONNECT_DEFINITION_INVALID`) |
| `ConnectorChecker` | Contrôle d'un fichier de connecteur sur liste blanche (§7.5) ; le seul endroit où vivent ces règles, utilisé par la CI, l'installation et la publication |
| `DefinitionInstaller` | Installation des connecteurs embarqués (hook `install`) et publication à chaud (route de l'hôte) : contrôle, empreinte, transaction d'installation, enregistrement, échec journalisé (§7.4) |
| `ConnectorRunner` | Connexion propre en lecture seule (utilisateur VIEWER, §7.5) ; appelle `_definition`, `_request`, `_response` avec un `TIMEOUT` d'instruction et lit l'empreinte en service dans la même instruction ; contrôle la description de requête (§7.2) |
| `ConnectClient::execute(ExecuteRequest) -> Result<ExecuteOutput, ConnectError>` | Contrat pour les autres modules (§14) : `fn::connect_operation_prepare` → fonction de requête (`ConnectorRunner`) → description contrôlée → jeton (`TokenSource`) → `OutboundClient` → fonction de réponse (`ConnectorRunner`) → classe appliquée (reprise, renouvellement) → page suivante éventuelle → sortie avec la version et les empreintes |
| `TokenSource` | Cache mémoire, renouvellement réservé (§8.3), lecture des secrets par `SecretsClient` |
| `OAuthFlow` | Début, retour, échange, réautorisation (§8.2), pour les routes de l'hôte |
| `WebhookReceiver` | Taille, poignée de main, vérification, inscription (§9.1) |
| `SubscriptionManager` | Création, renouvellement, suppression des abonnements Google et Microsoft |
| `ConnectTasks` | Gestionnaires des tâches `connect.refresh`, `connect.webhook_renew`, `connect.purge`, `connect.poll` (inscrits par `lyxal-server`, comme `lyxal_infra`) |
| `ConnectModule`, `ConnectHealthCheck` | Descripteur, hook `install` (connecteurs embarqués) ; sonde : base joignable, définitions incohérentes, connecteurs dont la version en service ne vient pas du binaire, tables non déclarées si le mode strict n'est pas retenu (§7.5), connexions `refresh_exhausted`, taux d'échecs de vérification des webhooks, retard des abonnements à renouveler, boîte d'arrivée en attente |
| `ConnectMetrics` | Appels par connecteur, version et classe de statut, durées (dont celle des deux appels aux fonctions du connecteur, §4), reprises, attentes de débit, échecs `CONNECT_CONNECTOR_FAILED` ; **aucune** organisation ni connexion dans les étiquettes |
| `ConnectError` | Code `CONNECT_*` de la base ou traduit d'une `OutboundError` ; jamais de valeur |

Modèles (`src/models/`) : publics sans secret ; `Credentials` interne au crate, sans `Serialize`,
`Debug` masqué ; aucun `panic!` ; aucun `raw_query()` métier ; aucun `tokio::spawn` hors des tâches
du planificateur.

## 11. Routes de l'hôte (`lyxal-server`, `/api/v1/connect/…`)

| Route | Session | Rôle |
| :--- | :--- | :--- |
| `POST /oauth/start` | oui | Début d'autorisation, rend l'adresse du fournisseur, pose le témoin |
| `GET /oauth/callback` | non (témoin) | Retour du fournisseur, échange, redirection vers la console |
| `POST /connections` | oui | Connexion par clé, Basic ou Bearer (valeur dans le corps), essai |
| `POST /connections/{id}/test` | oui | Opération d'essai ; résultat sans détail sensible |
| `POST /connections/{id}/revoke`, `DELETE /connections/{id}` | oui | Révocation chez le fournisseur et ici ; suppression |
| `POST /webhooks/{clé}` | non (signature) | Réception (§9.1) |
| `POST /definitions` | oui (`connect.definition.publish`, assurance récente) | Publication à chaud d'un fichier de connecteur (§7.4) ; rend la version, l'empreinte, ou la règle refusée et sa ligne |

Le reste (listes, réglages, partage, catalogue) passe par les fonctions SurrealQL au nom de
l'appelant (la console les appelle directement, charte §15.2). Réponses `Cache-Control: no-store` ;
erreurs au contrat `{ ok, data, error }` sans détail interne.

## 12. Sécurité

| Menace | Parade |
| :--- | :--- |
| **Falsification de requêtes côté serveur** (SSRF) par une adresse saisie | Régimes du §5.1 ; résolution vérifiée et épinglée ; IP internes, métadonnées et IPv4 portées par IPv6 refusées ; aucune redirection ; aucun mandataire ; réseau sortant de SurrealDB fermé (§4) |
| **Jeton envoyé au mauvais hôte** | Un moyen d'authentification n'est appliqué qu'aux hôtes de sa définition (idée `allowedDomains` de n8n) ; jamais renvoyé sur une redirection vers un autre hôte ; HTTP générique : hôtes fixés dans la connexion |
| **Fuite d'un secret** | `lyxal_secrets` seulement ; `SecretString` ; en-têtes sensibles ; aucune adresse dans les erreurs ; enregistrements d'essai passés au crible ; événements sans corps |
| **Vol de compte par le parcours OAuth** (CSRF, injection de code, mix-up) | `state` de 256 bits haché, usage unique, 10 min ; témoin de navigateur ; PKCE S256 ; `iss` comparé quand présent ; adresse de retour fixe ; retour vers la console seulement (pas de redirection ouverte) |
| **Webhook forgé ou rejoué** | Signature obligatoire (sauf générique marqué « faible ») ; horodatage 5 min ; déduplication ; adresse opaque de 128 bits au moins |
| **Abus d'une connexion partagée** | Droit `connect.connection.use` et visibilité ; contrôle en SurrealQL à chaque préparation ; journal des partages |
| **Droits trop larges chez le fournisseur** | Portées minimales par opération ; demande progressive ; Stripe : clés restreintes recommandées à l'écran ; Microsoft : permissions déléguées par défaut, d'application seulement par l'administrateur |
| **Déni de service** (webhooks massifs) | Taille et débit par adresse ; réponse rapide ; boîte d'arrivée purgée ; sonde |
| **Fournisseur compromis ou réponse hostile** | Taille bornée ; JSON lu sans évaluation ; sortie rendue telle quelle à l'appelant, jamais exécutée |
| **Code de connecteur fautif ou hostile** (écriture en base, lecture de données d'autres modules envoyées dehors, appel réseau, boucle) | Contrôle sur liste blanche à la CI, à l'installation et à la publication (aucune écriture, aucune lecture de table, aucun `http::*`, aucun `DEFINE` hors des fonctions du connecteur) ; identité VIEWER ; mode strict ou comparaison des tables ; `TIMEOUT` d'instruction ; hôte jamais choisi par la fonction ; aucun secret visible d'elle (§7.5) |
| **Publication malveillante ou par erreur** | Droit `connect.definition.publish` à aucun rôle d'office ; assurance la plus haute et récente ; version qui ne recule jamais ; texte, empreinte et auteur gardés ; journal et événement ; retour arrière par republication |

**Journal** (`connect_audit`, décision **L18**) : création, autorisation, portées changées,
partage, révocation, suppression de connexions ; applications ; points d'arrivée ; publications
de connecteurs (version, empreinte, origine, auteur) et publications refusées ; échecs répétés.
**Pas** chaque appel (volume) : les appels sont comptés (mesures, dernier usage) ; l'historique des
exécutions appartiendra à l'appelant (automatisation).

## 13. Connecteurs de la V1 (décision **L19**)

| Connecteur | Ce qu'il éprouve | Opérations | Déclencheurs |
| :--- | :--- | :--- | :--- |
| **HTTP générique** | Adresse choisie (SSRF complet), clé, Basic, Bearer, `client_credentials`, OAuth2 code à adresses saisies | `request` (méthode, chemin, paramètres, corps) | — |
| **Webhook entrant générique** | Point d'arrivée manuel, `hmac_sha256_hex` paramétrable ou `shared_token` | — | `received` |
| **Google** (Agenda, Drive, Gmail) | OAuth2 + PKCE, renouvellement, portées progressives, pagination `nextPageToken`, abonnement `watch`, encodeur MIME | Agenda : lister, créer, modifier, supprimer un événement, disponibilités ; Drive : lister, lire les métadonnées, téléverser un petit fichier ; Gmail : envoyer, lister, lire | Agenda : `watch` ; Gmail : interrogation `historyId` (PR 5) |
| **Microsoft Graph** (Outlook, Agenda, OneDrive) | Jeton de renouvellement à rotation (réservation), locataire, `client_credentials`, abonnement avec poignée de main et cycle de vie | Courrier : envoyer, lister ; Agenda : créer, lister ; OneDrive : lister, téléverser un petit fichier | Abonnement (courrier, agenda) |
| **Slack** | Portées à virgules, jeton de robot, rotation facultative, webhook d'application routé par `team_id`, signature `v0` | Publier un message, lister les canaux, `auth.test` | Events API |
| **Stripe** | Bearer (clé restreinte), `Idempotency-Key`, pagination `starting_after`, signature `v1`, mode test et réel | Lister clients, paiements ; créer un client, une facture brouillon | Événements (`evt_…`) |

GitHub (signature `sha256=`, OAuth sans PKCE) est le premier candidat après la V1 : il n'éprouve
rien de neuf. Compte de service Google en V1.1.

## 14. Frontière avec le futur module d'automatisation

Hors périmètre : enchaînements, étapes, conditions, expressions de transformation, historique des
exécutions, interface d'édition. Ce que l'automatisation **consommera** (contrat public, stable au
sens du §1) :

| Contrat | Forme |
| :--- | :--- |
| Catalogue | `fn::connect_definition_list`, `_get`, `_operation_get` : opérations avec entrées (format de règles du Core, exportable en schéma JSON pour l'éditeur), sorties d'exemple, portées, effet ; version en service et empreinte |
| Connexions utilisables | `fn::connect_connection_usable_list({ tenant, definition, actor })` |
| Exécution | Rust `ConnectClient::execute(ExecuteRequest { tenant, connection, operation: "slack@0/chat_post_message", input, actor, idempotency_key, max_pages, cancellation })` → `ExecuteOutput { status, output, pages, definition: { id, version, request_fingerprint, response_fingerprint } }` ou `ConnectError` (code, retentable, `outcome_unknown`, même `definition`) ; l'automatisation décide des reprises au niveau de l'enchaînement et garde la version et les empreintes dans son historique |
| Déclencheurs | `fn::connect_webhook_create` / `connect_trigger_subscribe` avec `subscriber: { module, ref }` ; événements `connect.webhook.received`, `connect.trigger.items` ; corps par `fn::connect_inbox_get` |
| Identité d'exécution | L'automatisation agit par son compte de service **et** nomme l'acteur (le propriétaire de l'enchaînement) : `lyxal_connect` contrôle le droit d'usage de l'acteur |

Les fonctions `fn::connect_op_*` restent **internes** à `lyxal_connect` : l'automatisation ne les
appelle pas et n'en écrit pas. Le partage est net : un connecteur dit **comment parler à un
service** (forme de la requête, lecture de la réponse) ; l'automatisation dit **quoi faire avec**
(enchaîner, conditionner, transformer entre deux étapes). Si l'automatisation veut un jour des
étapes écrites en SurrealQL, son plan dira si elle réutilise `ConnectorChecker` et
`ConnectorRunner` (même liste blanche, même identité en lecture seule), sans les recopier.

## 15. Essais

### 15.1. SurrealQL (`tests/*.test.surql`, `scripts/ci/test_lyxal_modules.py`)

Catalogue (liste, recherche, désactivation par organisation) ; applications (portées, secret
absent) ; connexions (création, visibilité `private` / `organization` / `roles`, partage, révocation,
suppression ; **une organisation ne voit ni n'utilise celle d'une autre** ; écritures interdites →
`CONNECT_WRITE_FORBIDDEN`) ; préparation (droits, portées manquantes, entrées refusées par le Core
avec détail par champ) ; sessions d'autorisation (usage unique, expiration, champs illisibles) ;
réservations de renouvellement (génération, `FENCED`, épuisement après 4 jours) ; boîte d'arrivée
(doublon sans second événement) ; événements publiés ; journal vérifié ; seeds rejouables ;
chaque fonction publique appelée.

Publication : droit `connect.definition.publish` et assurance exigés, version qui recule refusée,
jeton échu refusé, même numéro avec une autre empreinte refusé, ancienne version passée en
`superseded`, texte lisible par `connect.installation.manage` seulement, entrée de journal et
événement. Installation rejouable (même empreinte : rien ne change).

**Fonctions des connecteurs** (`tests/connectors/<id>.test.surql`, une par connecteur, dans le
même banc) : pour chaque cas enregistré, la fonction de requête rend **exactement** la description
attendue (sans secret) et la fonction de réponse rend le résultat attendu, dont les erreurs du
fournisseur (refus, débit, autorisation) et la page suivante ; chaque fonction d'un connecteur est
appelée au moins une fois. Ces essais tournent **sous l'utilisateur VIEWER** de §7.5, et un essai
dédié montre qu'une fonction qui tente un `CREATE` sous cette identité n'écrit aucune ligne (et,
si le mode strict est retenu, ne définit aucune table).

**Contrôle des fichiers de connecteurs (CI).** `scripts/ci/check_connectors.py` : tous les `connectors/*.surql` passent le contrôle ; chaque
fichier de `tests/fixtures/connectors_refused/` est **refusé** avec la règle attendue (un fichier
par règle : `CREATE`, `UPDATE`, `UPSERT`, `DELETE`, `RELATE`, `INSERT`, `SELECT`, identifiant
d'enregistrement littéral, parcours de graphe, `http::get`, `http::post`, `DEFINE TABLE`,
`DEFINE FUNCTION` d'un autre préfixe, `REMOVE`, `BEGIN … CANCEL`, `SLEEP`, fonction hors liste
blanche, mot-clé caché dans une chaîne ou un commentaire, qui ne doit **pas** être refusé). Le
même contrôle, appelé par la publication, a ses essais Rust.

### 15.2. Rust

* `lyxal_outbound` : tous les essais actuels de `outbound.rs` et de `lyxal_infra` (adresses
  interdites, règles d'hôte, débit, `Retry-After`, `outcome_unknown`, annulation), plus PKCE
  (vecteur de la RFC 7636 annexe B), assertion JWT, `client_credentials`.
* `lyxal_connect` : **enregistrements d'essai** (`tests/fixtures/<connecteur>/<opération>.json` :
  description de requête attendue sans secret, requête HTTP attendue après application de
  l'authentification, réponse ; les mêmes cas que le banc SurrealQL) rejoués par un faux
  fournisseur sur la boucle locale
  (`Endpoints::local`, comme `lyxal_infra` et `lyxal_notification`) ; parcours OAuth complet contre
  un faux serveur d'autorisation (dont `state` rejoué, témoin absent, autre compte) ; deux tâches
  qui renouvellent en même temps (un seul appel au faux fournisseur) ; webhooks signés, mal signés,
  trop vieux, trop gros, en double ; poignées de main ; description de requête refusée (hôte,
  en-tête réservé, chemin `..`, taille) ; résultat de fonction hors contrat
  (`CONNECT_CONNECTOR_FAILED`) ; publication pendant un appel (deux empreintes notées) ; publication
  refusée qui laisse les fonctions précédentes en place ; mesure des allers-retours (§4).
* `lyxal_secrets` (PR 2) : essais du sous-plan §8.8.
* Hôte : routes (`lyxal-server/tests/connect_http.rs`), sans session, avec session, cookie.

### 15.3. Essais réels (PR 6, comptes d'essai fournis par le CTO)

Les comptes d'essai sont fournis **à la fin**, pour ces essais réels (réponse **Q1**) ; les PR 1
à 5 se font contre les faux fournisseurs. Gmail est essayé avec l'application Google en mode
« test » (réponse **Q2**). Projet Google Cloud en mode « test », inscription d'application
Microsoft Entra, application Slack
d'un espace d'essai, compte Stripe en mode test : un parcours complet par connecteur, renouvellement,
révocation, réception d'un webhook réel. **Jamais en CI.**

## 16. Hébergement (`apps/lyxal-server`)

`build.rs` (fichiers de `[resources]` ; les connecteurs sont embarqués par le crate
`lyxal_connect` lui-même), `src/modules/connect.rs` (`ConnectModule`, client sortant, connexion en
lecture seule du `ConnectorRunner`, tâches, sonde), `src/http/connect.rs` (routes §11), section de
configuration `[connect]` (`public_base_url` = domaine de la console, tailles, identifiants de
l'utilisateur VIEWER `lyxal_connect_runner`), mode strict de la base si retenu en PR 1 (noté dans
`PRODUCTION-CHECKLIST.md`), tâches déclarées par l'hôte (`connect.refresh` toutes les 15 min,
`connect.webhook_renew` toutes les heures, `connect.purge` toutes les heures, `connect.poll` en
PR 5), définitions d'erreurs de l'hôte inchangées.

## 17. Découpage en demandes de fusion (décision **L22**)

| PR | Contenu | Touche | Taille |
| :- | :--- | :--- | :-: |
| **0** | `lyxal_outbound` (régimes, client, résolveurs, débit, reprises, erreurs, mécanismes d'authentification sans état, essais) ; **bascule** de `lyxal_notification` (dont TLS par `lyxal_crypto` et jeton FCM) et de `lyxal_infra` ; `check_crypto_dependencies.py` et `deny.toml` si besoin | `lyxal_outbound`, `lyxal_notification`, `lyxal_infra` | L (≈ 3 000 ajoutées, ≈ 2 000 retirées) |
| **1** | SurrealQL complet de `lyxal_connect` sans interrogation (§6), dont versions publiées, fonctions de publication (`_publish_begin`, `_register`, `_publish_fail`) et droit `connect.definition.publish` ; **format des fichiers de connecteurs** (§7.1, §7.2) ; `ConnectorChecker` et `scripts/ci/check_connectors.py` avec les fichiers refusés (§7.5) ; `DefinitionInstaller` (installation et publication, sans route) ; `ConnectorRunner` et utilisateur VIEWER ; décision sur le mode strict et sur VIEWER ou accès sans droits, prise sur essais et notée dans le `README.md` ; connecteur d'essai `connectors/test_echo.surql` (fonctions pures seulement, jamais appelé chez un vrai service) ; banc, `ConnectStore` et modèles, `README.md`, `ROADMAP.md`, guide `CONNECTORS.md` (première version) | `lyxal_connect`, `scripts/ci/` | L (≈ 6 500) |
| **2** | Autorisation et jetons (§8) : `OAuthFlow`, `TokenSource`, connexions par clé, révocation, routes, tâches `connect.refresh` et `connect.purge`, sonde, hébergement ; **sous-plan `lyxal_secrets`** : sorte `managed_token` (§8.8) | `lyxal_connect`, `lyxal_secrets`, `lyxal-server` | L (≈ 5 500, dont ≈ 1 000 pour `lyxal_secrets`) |
| **3** | `Catalog`, `ConnectClient::execute` (préparation, fonctions du connecteur, transport, classes, pagination par `next`), route de publication `POST /definitions`, recherche ; **mesure des allers-retours** (§4) ; connecteurs **HTTP générique, Google, Microsoft, Slack, Stripe** écrits en `connectors/*.surql`, avec leurs essais SurrealQL (`tests/connectors/`) et leurs enregistrements Rust ; `scripts/connect/openapi_draft.py` (brouillon `.surql`) ; guide `CONNECTORS.md` complété | `lyxal_connect`, `lyxal-server`, `scripts/connect/` | L (≈ 7 500, dont ≈ 4 000 de connecteurs et d'essais) |
| **4** | Webhooks entrants (§9.1) : réception, schémas de vérification et poignées de main, abonnements Google et Microsoft, tâche `connect.webhook_renew`, webhook générique | `lyxal_connect`, `lyxal-server` | M (≈ 3 500) |
| **5** | Interrogation (§9.2) : `connect_poll_state`, tâche `connect.poll`, Gmail et Agenda | `lyxal_connect`, `lyxal-server` | M (≈ 2 500) |
| **6** | Essais réels (§15.3), corrections, `apps/lyxal-server/docs/PRODUCTION-CHECKLIST.md`, nettoyage (plan et recherche retirés, §0.3) | documents, corrections | S |

Ordre : 0 → 1 → 2 → 3 → 4 → 5 → 6 ; chaque PR compile, passe la CI, laisse le dépôt cohérent et
**documente ce qu'elle construit** (consigne du CTO, §18). La PR 0 passe **en premier** (réponse
**Q8**) : elle a de la valeur seule (règle TLS respectée, code commun). **V1 = PR 0 à 5** ; la PR 6
la confirme.

## 18. Documents mis à jour

Consigne du CTO : **tout ce qui est construit reste bien documenté**. Chaque PR met à jour ces
documents dans le même changement ; la relecture d'une PR vérifie que le `README.md` décrit le
code tel qu'il est.

`crates/lyxal_outbound/README.md` (PR 0) ; `crates/lyxal_connect/{README,ROADMAP}.md` (PR 1, puis
chaque PR) ; **`crates/lyxal_connect/CONNECTORS.md`** (PR 1, complété en PR 3 et 5) : guide
d'écriture d'un connecteur, pour la personne qui l'écrit ou le publie : forme du fichier, noms,
fonction de données, contrat des fonctions de requête et de réponse (§7.2), liste blanche et
règles refusées (§7.5), schémas spéciaux disponibles (§7.3), cas enregistrés et essais, publication
à chaud et retour arrière (§7.4), exemple complet commenté ; chaque connecteur commence par un
en-tête qui dit ce qu'il couvre et renvoie à la documentation du fournisseur ;
`crates/lyxal_secrets/{README,ROADMAP}.md` (PR 2 : sorte `managed_token`) ;
`crates/lyxal_notification/{README,ROADMAP}.md` et `crates/lyxal_infra/README.md` (PR 0 : client
commun) ; `.agents/AGENTS.md` §6 (les deux briques au noyau) et `.agents/rules/…` §11.3 si la règle
« client HTTP sortant par `lyxal_outbound` » est ajoutée (décision **L3**) ; skill `lyxal-surrealdb`
(règles propres aux fichiers `connectors/*.surql` et constats VIEWER et `BEGIN … CANCEL` de §7.5,
PR 1) ;
`docs/14-roadmap/ROADMAP_NOYAU.md` (la section « connecteurs sortants communs » renvoie à ce plan,
retirée une fois les briques créées) ; `apps/lyxal-server/README.md` et
`apps/lyxal-server/docs/PRODUCTION-CHECKLIST.md` (applications OAuth, `public_base_url` = domaine
de la console, réseau sortant de SurrealDB fermé, utilisateur VIEWER `lyxal_connect_runner`, mode
strict s'il est retenu, qui détient `connect.definition.publish`) ; ce plan et
`RECHERCHE_SOURCES.md` supprimés après la PR 6 (ce qui reste vrai repris dans le `README.md` et
`CONNECTORS.md`).

## 19. Reporté, avec la raison

| Élément | Raison | Quand |
| :--- | :--- | :--- |
| Moteur d'enchaînements (automatisation) | Module à part, son propre plan | Après la V1 |
| Poussée Gmail par Pub/Sub | Demande `RsaPublicKey::from_jwk` dans `lyxal_crypto` (**L26**) ; l'interrogation suffit | Sur demande |
| Notifications Microsoft « riches » chiffrées | Déchiffrement RSA-OAEP absent de `lyxal_crypto` | Sur demande |
| OAuth 1.0a, AWS SigV4, mTLS client | Aucun connecteur V1 n'en a besoin | Avec le premier connecteur qui les exige |
| Inscription dynamique des clients OAuth (RFC 7591), découverte (RFC 8414) | Utile aux serveurs MCP et OIDC génériques | Plus tard |
| Synchronisation de données (copie d'un CRM en base) | Relève des modules métiers ou d'un module de synchronisation | Plus tard |
| Téléchargements et envois volumineux en flux vers `lyxal_storage` | V1 bornée à 4 Mio | V2 |
| Recherche par vecteurs dans le catalogue | Modèle de plongement absent | V2 |
| Limiteur de débit partagé en base | Une écriture par appel ; la division par nœuds suffit | Si les mesures l'imposent |
| Écran de la console | Charte §15 ; la V1 se pilote par fonctions et routes | Après la V1 |
| Éditeur de connecteurs dans la console (écrire, essayer contre un cas enregistré, publier) | La V1 publie par la route ; l'éditeur relève de la console | Après la V1 |
| Extensions WASM de SurrealDB (Surrealism, `DEFINE EXTENSION` en 4.0) | Écartées par **L27** ; à réexaminer seulement si elles deviennent stables, avec DNS, HTTP et TLS, et hors transaction | Sur demande du CTO |

## 20. Risques

| Risque | Parade |
| :--- | :--- |
| **Régression de `lyxal_notification` ou `lyxal_infra` à la PR 0** | Essais existants inchangés ; codes et classes identiques ; bascule seule dans la PR (aucune fonction nouvelle pour eux) |
| **Perte d'une connexion à jeton tournant** (deux renouvellements simultanés) | Réservation à génération ; secret écrit avant la fin ; essai dédié |
| **Volume de versions et de journal dans `lyxal_secrets`** | Sorte `managed_token` (§8.8, réponse **Q4**) ; renouvellement à l'usage seulement ; cache |
| **Vérification Google des portées Gmail restreintes** (délais, coût d'un audit tiers) | Gmail en application « test » pour les essais ; question **Q2** |
| **Code SurrealQL de connecteur fautif ou hostile** | Liste blanche contrôlée par la CI, l'installation et la publication ; identité VIEWER ; mode strict ou comparaison des tables ; `TIMEOUT` ; Rust contrôle chaque description ; cas enregistrés obligatoires (§7.5, §7.6) |
| **Publication à chaud qui casse un connecteur** | Version et empreinte par appel ; sonde par connecteur et par version ; retour arrière par republication d'un texte gardé ; report dans le dépôt par PR |
| **Coût des deux allers-retours de plus par appel** | Lectures courtes sans écriture ; mesure en PR 3 ; remède éventuel soumis au CTO (§4) |
| **Constats SurrealDB non vérifiés** (VIEWER et permissions de table, mode strict, `DEFINE FUNCTION` défait par l'annulation) | Essais en tête de PR 1 ; plan B noté pour chacun (§7.4, §7.5) |
| **Changements d'API des fournisseurs** | Définitions versionnées, corrigeables à chaud ; enregistrements d'essai ; sonde par connecteur ; essais réels réguliers |
| **Webhooks perdus pendant une panne** | Les fournisseurs rejouent (Stripe, Slack, Microsoft) ; déduplication ; interrogation en complément pour Google |
| **Débit dépassé avec beaucoup de nœuds** | Division par nœuds vivants ; `429` respecté |
| **Charge SurrealDB** (préparation à chaque appel) | Une requête par appel ; à mesurer en PR 3 ; cache court des droits possible seulement sur décision |

## 21. Ce qui n'a pas pu être vérifié

* **Rien n'a été compilé ni exécuté** hors des essais SurrealDB du §4.
* Documentation des fournisseurs **non ouverte** (sites non joignables) : toutes les règles du §10 de
  la recherche (durées des jetons, expirations des abonnements, délais de réponse, signatures,
  paramètres OAuth, `iss`) sont **de mémoire** et à confirmer avant la PR qui s'en sert.
* n8n, Windmill, Pipedream, Airbyte, Kestra, Camel : modèles en partie de mémoire (seuls les
  fichiers cités en recherche §14 ont été lus).
* `lyxal_secrets` : destruction immédiate d'un secret **ordinaire** par la session système —
  tranchée par le CTO et faite en PR 4 (§8.6) ; pour les jetons, le volume du journal est traité
  par `managed_token` (§8.8).
* Abonnements chez le fournisseur d'une connexion supprimée (canal `watch` de Google, abonnement
  Microsoft Graph, point d'arrivée Stripe créé par l'API) — **tranché par le CTO, fait en PR 5** :
  à la suppression d'une connexion (comme au retrait d'un point d'arrivée), ils sont **d'abord
  supprimés chez le fournisseur, au mieux** (échec journalisé et compté, jamais bloquant), **puis**
  le jeton est révoqué et les secrets détruits aussitôt ; les abonnements d'interrogation de la
  connexion sont supprimés aussi (README, « Suppression d'une connexion et abonnements chez le
  fournisseur »). Pour la PR 6, le CTO demande aussi de réafficher l'adresse d'un point d'arrivée
  et de faire tourner son secret (`ROADMAP.md`).
* `reqwest` 0.12 avec `use_preconfigured_tls` pour **tous** les usages de `lyxal_notification`
  (HTTP/2 des API push) : fait pour `lyxal_infra` seulement.
* `lettre` est compilé par `lyxal_notification` avec la feature `ring` : à regarder en PR 0 avec
  `check_crypto_dependencies.py` (constat, hors du périmètre de ce plan).
* SurrealDB 3.3.4 : requêtes `LIVE` non réessayées ici ; coût de `fn::connect_operation_prepare`
  avec `fn::validation_object_execute` sous charge ; rétention des flux de changements.
* Modèle hybride (à essayer en tête de PR 1) : un utilisateur VIEWER lit-il toutes les tables sans
  les permissions par ligne (**[mémoire]**) ; mode strict de 3.3.4 et sa compatibilité avec
  l'installation par le runtime ; `DEFINE FUNCTION OVERWRITE` défait par l'annulation de sa
  transaction ; lecture de l'empreinte et appel de la fonction dans la même instruction vus du même
  état ; l'analyseur SurrealQL est-il exposé par le SDK 3.3 ; coût mesuré des deux allers-retours
  de plus. Vérifiés par l'étude **[essai]** : écriture sous VIEWER sans ligne mais silencieuse et
  table définie ; `BEGIN … CANCEL` qui n'exécute rien ; `TIMEOUT` d'instruction respecté ;
  fonction de requête Slack appelée sous VIEWER.
* Sous-plan `lyxal_secrets` (§8.8) : rédigé après la validation du plan, sur la direction
  retenue par la réponse **Q4** ; relu par le CTO avec la PR 2 ; l'exclusion de la protection
  contre la purge pour `managed_token` (point 5) a été **validée par le CTO le 2026-11-30**.
* La feuille de route du noyau (commit `ce68bee4c`) n'est pas dans la branche de départ.

## 22. Décisions validées par le CTO (2026-11-30)

Toutes validées. **L8**, **L9** et **L10** ont été réécrites pour le modèle hybride ; **L15** est
confirmée par l'étude ; **L27** à **L30** sont nouvelles.

| N° | Sujet | Décision |
| :- | :--- | :--- |
| **L1** | Découpage | Deux briques : `lyxal_outbound` (transport et mécanismes sans état) et `lyxal_connect` (état et métier) (§1.1) |
| **L2** | Place, licence, hébergement | `lyxal_outbound` juste au-dessus de `lyxal_crypto` ; `lyxal_connect` après `lyxal_scheduler`, avant `lyxal_notification` ; `MIT OR Apache-2.0` ; hébergé par `lyxal-server` |
| **L3** | Bascule des modules existants | PR 0 : `lyxal_notification` et `lyxal_infra` utilisent `lyxal_outbound`, code recopié retiré ; TLS de `lyxal_notification` par `lyxal_crypto` ; règle ajoutée au §11 : « tout appel HTTP sortant passe par `lyxal_outbound` » |
| **L4** | Erreurs de `lyxal_outbound` | Sans code : classes traduites par chaque module (`NOTIFICATION_*`, `INFRA_*`, `CONNECT_*`) |
| **L5** | Destinations | Trois régimes : fixe, déclarée par la définition, choisie par une personne (SSRF complet) ; aucune redirection hors même hôte ; jamais d'adresse dans un journal |
| **L6** | Reprises | Règles de `lyxal_infra` (I17) pour tous ; écriture idempotente reprise si l'opération déclare une clé d'idempotence |
| **L7** | Débit | Seaux en mémoire par connexion, application et fournisseur ; débit divisé par le nombre de nœuds vivants |
| **L8** (réécrite) | Catalogue | Un fichier `connectors/<id>.surql` par connecteur, fait seulement de fonctions pures `fn::connect_op_<id>_v<majeure>_*` : une fonction de données, deux fonctions par opération ; installé par le hook `install` ou publié à chaud, jamais par seed ; une ligne `[id, version]` par version, jamais modifiée, avec empreinte et texte (§7.1, §7.4) |
| **L9** (réécrite) | Cas particuliers | Liste fermée de schémas spéciaux en Rust (authentification, vérification et poignée de main des webhooks, encodeurs de corps, cycle de vie des abonnements), désignés par leur nom dans les données ; tout le reste de la forme d'un appel est dans les fonctions du connecteur (§7.3) |
| **L10** (réécrite) | Entrées d'une opération | Schéma d'entrée au format de règles de `lyxal_core`, dans les données du connecteur, validé par `fn::validation_object_execute` dans `fn::connect_operation_prepare` ; la fonction de requête reçoit des entrées déjà validées et peut utiliser les primitives pures du Core (§2.1, §7.2) |
| **L11** | Applications OAuth | Installation et organisation ; adresse de retour unique |
| **L12** | Jetons et états | `lyxal_secrets` seulement ; cache mémoire ; renouvellement à l'usage et tâche ciblée, sous réservation à génération ; états `pending`, `active`, `reauth_required`, `error`, `revoked`, `deleted` ; abandon après 4 jours d'échecs |
| **L13** | Parcours OAuth | PKCE S256 par défaut ; `state` 256 bits haché, usage unique, 10 min ; témoin de navigateur ; vérificateur rangé illisible |
| **L14** | Webhooks entrants | Routes Rust de l'hôte (pas `DEFINE API`) ; adresse opaque ; signature obligatoire ; boîte d'arrivée dédoublonnée ; réponse rapide ; événement |
| **L15** (confirmée) | `http::*` de SurrealDB | Non utilisé ; réseau sortant de SurrealDB fermé en production ; confirmée par l'étude : un appel dans une transaction n'est pas défait par l'annulation et part deux fois au rejeu (§4) |
| **L16** | Fonctions de SurrealDB retenues | Permissions par ligne et par champ, événements, réservations, index uniques, `LIVE` pour la console, plein texte pour le catalogue ; pas de `TYPE RELATION`, pas d'événements `ASYNC`, pas de flux de changements en V1 |
| **L17** | Droits | Permissions du §6.3 ; `connect.worker` à aucun rôle |
| **L18** | Journal et événements | Journal chaîné des actions d'administration, pas des appels ; événements sans corps ni secret |
| **L19** | Connecteurs de la V1 | HTTP générique, webhook générique, Google, Microsoft Graph, Slack, Stripe ; compte de service Google en V1.1 ; GitHub ensuite |
| **L20** | Message Gmail | Fabriqué par `lettre` (déjà dans l'arbre) |
| **L21** | Interrogation | Dans `lyxal_connect` (PR 5), déduplication déclarée, premier passage sans signaler l'existant |
| **L22** | Découpage | PR 0 à 6 (§17) ; V1 = PR 0 à 5 |
| **L23** | Frontière avec `lyxal_auth` | Inchangée (D7) : connexion à Lyxal par `lyxal_auth`, action chez un tiers par `lyxal_connect` |
| **L24** | Suppression d'une connexion | Révocation chez le fournisseur au mieux, puis destruction immédiate du secret (à confirmer avec `lyxal_secrets`) |
| **L25** | `fn::validation_oauth_scope` | Non ajoutée : `fn::validation_regex` du Core suffit |
| **L26** | `RsaPublicKey::from_jwk` (`lyxal_crypto`) | Non demandée en V1 ; à soumettre si la poussée Gmail est voulue |
| **L27** (nouvelle) | Modèle des connecteurs | **Hybride** : SurrealQL décrit chaque appel par deux fonctions pures (requête : méthode, chemin, paramètres, en-têtes, corps, nom du moyen d'authentification, jamais de secret ; réponse : `{ status, headers, body }` → `fn::result_ok` / `fn::error_result`), remplaçables à chaud ; Rust ne garde que le transport (SSRF, TLS par `lyxal_crypto`, secrets, délais, `Retry-After`, reprises) et les schémas spéciaux. **Écartés** : modules Surrealism (WASM), fork de SurrealDB, tout appel fait dans une transaction (§4, §7, partie C de la recherche) |
| **L28** (nouvelle) | Publication à chaud | Fonctions publiques de publication à droit propre (`connect.definition.publish`, à aucun rôle d'office, assurance la plus haute et récente) et journalisées ; version qui ne recule jamais, empreinte et texte gardés ; chaque appel rend la version et les empreintes du code qui l'a produit ; même chemin pour la release (§7.4) |
| **L29** (nouvelle) | Garde-fous | Contrôle sur liste blanche à un seul endroit (`ConnectorChecker`), appliqué par la CI, l'installation et la publication : aucune écriture, aucune lecture de table, aucun `http::*` ni fonction réseau, aucun `DEFINE` hors des fonctions du connecteur ; exécution sous une identité en lecture seule (VIEWER) avec `TIMEOUT` ; mode strict ou comparaison des tables déclarées ; `BEGIN … CANCEL` non utilisé (§7.5) |
| **L30** (nouvelle) | Jetons dans `lyxal_secrets` | Sorte `managed_token` : 2 versions, pas d'entrée de journal ni d'événement par renouvellement ou par lecture du module, compteurs et une entrée par jour d'activité, purge immédiate à la suppression, sans protection contre la purge (point 5 du §8.8, validé par le CTO le 2026-11-30) ; sous-plan §8.8, fait dans la PR 2 |
| **L31** (nouvelle, PR 1) | Mode strict de la base | Constat de la PR 1 : `DEFINE DATABASE … STRICT` (3.3.4) fait échouer l'installation, car `lyxal_core` écrit ses définitions d'erreurs avant que `lyxal_error` ne crée `error_definition`. **Décision** : corriger l'ordre d'installation du socle dans `lyxal_runtime` (table créée avant toute écriture) et activer le mode strict ; la sonde des tables déclarées n'est plus qu'un contrôle de plus. Fait dans la PR 2 |
| **L32** (nouvelle, PR 1) | Durée de calcul d'un connecteur | Constat de la PR 1 : `TIMEOUT` n'interrompt pas un calcul SurrealQL (serveur et moteur embarqué). **Décision** : le contrôle (`ConnectorChecker`) refuse toute boucle dans un fichier de connecteur (`FOR`, génération de plages non littérales, appel récursif d'une fonction du connecteur) ; une requête ou une réponse se décrit sans boucle (`array::map` et les autres fonctions du Core sur des tableaux bornés restent permises). Publication réservée au droit `connect.definition.publish`. Fait dans la PR 1 (corrections de revue), avec des fichiers refusés en exemple (`tests/fixtures/connectors_refused/loop_*.surql`) |

## 23. Réponses du CTO aux questions (2026-11-30)

Toutes conformes aux recommandations du plan, sauf **Q1** et **Q4**, tranchées autrement que la
recommandation d'origine.

| N° | Question | Réponse | Où dans le plan |
| :- | :--- | :--- | :--- |
| **Q1** | Quand fournir les comptes d'essai (Google Cloud, Microsoft Entra, Slack, Stripe en mode test) ? | **À la fin**, pour les essais réels de la PR 6 (la recommandation d'origine était la fusion de la PR 3) ; les PR 1 à 5 utilisent les faux fournisseurs | §15.3, §17 |
| **Q2** | Gmail en V1 malgré la vérification Google des portées « restreintes » ? | **Oui, en mode « test »** de Google ; vérification lancée plus tard quand un client la demande | §15.3, §20 |
| **Q3** | Les organisations peuvent-elles apporter leur propre application OAuth dès la V1 ? | **Oui** | §8.1 |
| **Q4** | Accepter ≈ 24 versions et entrées de journal par jour dans `lyxal_secrets`, ou une sorte « jeton » plus légère ? | **Sorte « jeton » plus légère**, `managed_token` (la recommandation d'origine était d'accepter et de mesurer) ; dépendance envers un changement de `lyxal_secrets`, faite dans la PR 2 par un sous-plan | §8.5, §8.8, **L30** |
| **Q5** | `public_base_url` des retours OAuth et des webhooks : même domaine que la console ? | **Oui**, le domaine de la console, sous `/api/v1/connect/` | §8.1, §16 |
| **Q6** | Garder le corps des webhooks reçus 7 jours ? | **Oui, 7 jours** (réglable de 1 à 30) | §8.7 |
| **Q7** | Qui peut créer une connexion HTTP générique ? | **Seulement les administrateurs d'organisation** (`connect.connection.manage`), avec la liste d'hôtes de l'installation | §6.3 |
| **Q8** | Faire la PR 0 tout de suite, avant le reste ? | **Oui, en premier** | §0, §17 |
| **Q9** | Noms `lyxal_outbound` et `lyxal_connect` ? | **Acceptés** | §1.1 |

Consigne générale du CTO : **tout ce qui est construit reste bien documenté** (§18).

## Checklist (`.agents/rules/lyxal_standards_and_checklist.md` §13)

* [ ] **Architecture** : responsabilités nouvelles, absentes des autres modules (le code recopié de
  `lyxal_notification` et `lyxal_infra` est **déplacé**, pas dupliqué) ; dépendances du §1.2 ; aucun
  cycle ; aucun paquet AGPL ; métier en SurrealQL, protocoles en Rust.
* [ ] **Core** : validation, nettoyage et sécurité vérifiés (§2.1) ; entrées par le moteur unique,
  y compris celles des opérations (L10) ; fonctions des connecteurs limitées aux primitives pures
  du Core de la liste blanche (§7.5) ; aucune règle générique réécrite ; besoins signalés (L25),
  non contournés.
* [ ] **SurrealQL** : `fn::connect_<action>($params: object)`, `fn::result_ok` /
  `fn::error_result`, `COMMENT`, moins de 300 lignes, écritures vérifiées
  (`CONNECT_WRITE_FORBIDDEN`), banc complet sous identités, une seule migration ; fichiers
  `connectors/*.surql` purs, contrôlés par la CI, chaque fonction essayée sous l'identité VIEWER.
* [ ] **Rust** : `XxxParams` / `XxxResult` nommés, wrappers `store.call_fn`, aucun `panic!`, aucun
  `raw_query()` métier, aucun secret exposé, aucun `tokio::spawn` hors du planificateur.
* [ ] **Erreurs** : codes `CONNECT_*` en master data `fr` / `en` (§6.6) ; aucune erreur silencieuse
  (chaque échec de renouvellement, de vérification ou d'appel compté, visible dans la sonde).
* [ ] **Événements** : `fn::event_publish` vérifié ; charges sans corps ni secret ; aucun consommateur
  connu.
* [ ] **Cryptographie** : aucune primitive nouvelle en V1 ; TLS, signatures, HMAC et empreintes par
  `lyxal_crypto` ; aucune crate cryptographique directe ; besoin éventuel (L26) signalé.
* [ ] **Zéro dette** : code recopié retiré dans la PR 0 ; schéma à l'état cible ; versions `0.1.0` ;
  plan et recherche supprimés après la PR 6 ; `ROADMAP.md` tenue ; documentation à jour à chaque PR
  (`README.md`, `CONNECTORS.md`, consigne du CTO).
* [x] **Validation CTO** : ce plan, décisions L1 à L32 (L31 et L32 validées après la PR 1) (L8, L9, L10 réécrites, L15 confirmée), réponses Q1 à Q9 (2026-11-30) ; sous-plan `lyxal_secrets` (§8.8) relu avec la PR 2, point 5 validé (2026-11-30).
