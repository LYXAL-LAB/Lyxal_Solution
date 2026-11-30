# Plan d'implémentation — connecteurs vers les services extérieurs (`lyxal_outbound`, `lyxal_connect`)

Plan de création de deux briques du noyau technique, soumis au CTO (`.agents/AGENTS.md` §3).
Aucune ligne de code avant sa validation. Recherches et sources :
[`RECHERCHE_SOURCES.md`](RECHERCHE_SOURCES.md).

> **État : soumis au CTO, non validé.** Décisions **L1** à **L26** et questions **Q1** à **Q9**
> à trancher (§22, §23). Le préfixe `X` étant déjà pris par les décisions du lot 4 de
> `lyxal_scheduler`, les décisions de ce plan portent le préfixe **L** (comme « liaison ») ; les
> demandes de fusion s'appellent **PR 0** à **PR 6** pour éviter toute confusion.

| Brique | Ce que c'est, en clair | PR |
| :--- | :--- | :-: |
| Client sortant commun (`lyxal_outbound`) | La seule façon, dans Lyxal, d'appeler un service extérieur en HTTP : adresses contrôlées, refus des réseaux internes, délais, taille des réponses, TLS par `lyxal_crypto`, débit, nouvelles tentatives, erreurs classées, journal sans secret. `lyxal_notification` et `lyxal_infra` y passent dans le même chantier | 0 |
| Catalogue des connecteurs | La description, **en données**, de chaque service : adresses, façon de s'authentifier, opérations (« envoyer un message Slack »), déclencheurs (« un paiement Stripe a réussi ») | 1, 3 |
| Applications OAuth | L'inscription de Lyxal chez Google, Microsoft ou Slack (identifiant et secret du client), pour l'installation ou pour une organisation | 1, 2 |
| Connexions | Le lien entre **une organisation** de Lyxal et **un compte** chez un service (« le Google Workspace de la société Dupont »), avec ses jetons rangés dans le coffre-fort, son état, ses droits | 1, 2 |
| Autorisation | Le parcours « Se connecter avec Google » : l'utilisateur accepte chez Google, Google renvoie vers Lyxal, Lyxal range les jetons ; puis leur renouvellement automatique | 2 |
| Exécution d'une opération | Appeler une opération d'un connecteur avec une connexion : contrôle des droits et des entrées en SurrealQL, appel HTTP en Rust | 3 |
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
SurrealDB 3.3.4 (§4). **Rien n'a été compilé ; aucun appel n'a été fait chez un fournisseur.**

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
   requête, réponse de 20 Mio rendue `NONE` sans erreur).
3. **Catalogue en données** (décision **L8**) : un fichier JSON par connecteur, vocabulaire fermé,
   aucun langage d'expressions ; les cas particuliers (signature Stripe, poignée de main Microsoft)
   sont des **schémas nommés** écrits une fois en Rust (décision **L9**). C'est ce qui permet de
   passer de 6 à plusieurs centaines de connecteurs sans multiplier le code.
4. **Jetons dans `lyxal_secrets` seulement** (décision **L12**) ; renouvellement sous réservation à
   génération (un seul nœud à la fois), cache en mémoire ; jamais de jeton dans une table du module.
5. **V1 = 6 connecteurs qui éprouvent chaque mécanisme** (décision **L19**) : HTTP générique,
   webhook entrant générique, Google (Agenda, Drive, Gmail), Microsoft Graph (Outlook, Agenda,
   OneDrive), Slack, Stripe.
6. **Découpage** : PR 0 (client commun et bascule) → 1 (SurrealQL) → 2 (autorisation et jetons) →
   3 (définitions et exécution) → 4 (webhooks) → 5 (interrogation) → 6 (essais réels) (§17).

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
  réservations, sessions d'autorisation, déduplication, journal, événements) en SurrealQL ; le
  dialogue avec les services (HTTP, OAuth, JWT, signatures, poignées de main) en Rust
  (`.agents/rules/…` §10).

## 2. Bilan de réutilisation (`AGENTS.md` §3, §5.7)

### 2.1. `lyxal_core` (fonctions présentes, vues dans `crates/lyxal_core/functions/`)

| Besoin | Fonction du Core |
| :--- | :--- |
| Entrées des fonctions d'administration | `fn::validation_object_execute`, `fn::sanitize_object_execute`, `fn::security_object_execute` |
| Entrées des fonctions appelées souvent (`fn::connect_operation_prepare`, `fn::connect_inbox_record`, `fn::connect_refresh_*`) | `fn::validation_fields_execute` (contrôles par fermetures) |
| **Entrées d'une opération de connecteur** | Le schéma d'entrée de l'opération est écrit **dans le format de règles du Core** et exécuté par `fn::validation_object_execute` (décision **L10**) |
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
| `lyxal_secrets` | Jetons, clés d'API et secrets clients rangés par `SecretsClient` (session système, consommateur annoncé `lyxal_connect`, lecture tracée), chemins `connect/…` (§8.5) ; droit de l'appelant contrôlé à la création d'une application comme le fait `fn::notification_integration_secret_check` ; plus tard `SecretRotator` pour les clés qui se changent par API |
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

Aucun besoin bloquant : la V1 se fait sans toucher `lyxal_core` ni `lyxal_crypto`.

## 3. Modèle, en clair

| Notion | Définition | Exemple |
| :--- | :--- | :--- |
| **Définition** (connecteur) | Description en données d'un service, versionnée : hôtes, moyens d'authentification, opérations, déclencheurs, vérification des webhooks | `google@0.1.0` |
| **Opération** | Une action d'un connecteur : méthode, chemin, entrées, sortie, effet (`read` ou `write`), portées exigées | `google/calendar_event_create` |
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
                                              └──(suppression)──► deleted (secret détruit, §8.7)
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
| **`DEFINE FUNCTION`** pour les définitions | Une fonction par connecteur qui rendrait sa définition | **Écarté** pour porter les **données** du catalogue : une ligne par version est interrogeable, indexable et a une empreinte ; **retenu** pour **toute la logique** (droits, états, préparation d'un appel, déduplication) | **[dépôt]** |
| **Fonctions `http::*` et `--allow-net`** | Appeler les services directement depuis SurrealQL | **Écarté** (décision **L15**), voir ci-dessous | **[essai]** |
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

Point positif constaté : la liste `--deny-net` s'applique à l'adresse **résolue** (un nom permis
qui se résout vers une adresse interdite est refusé) et aux redirections. Cela ne compense pas les
points 1 à 6. Recommandation d'exploitation : laisser le réseau sortant de SurrealDB **fermé**
(défaut constaté) et le noter dans `apps/lyxal-server/docs/PRODUCTION-CHECKLIST.md`.

**Pourquoi pas `DEFINE API`** (décision **L14**). Constaté sur 3.3.4 : la route répond **sans
authentification** par défaut, donne le corps brut en octets et les en-têtes, et peut écrire en
base — techniquement suffisant pour ranger un webhook. Mais : SurrealQL n'a **pas de HMAC**
(`crypto::hmac::sha256` absent) pour vérifier une signature Stripe ou Slack ; il faudrait **exposer
le port HTTP de la base sur Internet**, alors que les hôtes Lyxal refusent l'accès anonyme à la
base et ne l'exposent pas ; aucune limite de débit ni de taille propre à la route ; le retour OAuth
demande un échange de code en HTTP sortant (point précédent). Les routes restent donc dans l'hôte
(`lyxal-server`, Rust), qui vérifie puis appelle une fonction SurrealQL (§11).

**Charge** (à mesurer en PR 1 et PR 3, **[non mesuré]**) : une préparation d'appel = une requête
SurrealQL (droits, état, validation des entrées) ; un webhook reçu = une écriture et un événement ;
un renouvellement = une réservation, une version de secret et une mise à jour ; aucune écriture par
appel réussi (date de dernier usage mise à jour au plus une fois par minute et par connexion).

## 5. `lyxal_outbound` : le client sortant commun

### 5.1. Trois régimes de destination (décision **L5**)

| Régime | Qui choisit l'hôte | Contrôles | Utilisé par |
| :--- | :--- | :--- | :--- |
| `Destination::Fixed` | Le code (constantes) | HTTPS ; adresse locale permise **seulement** par `Endpoints::local` (essais, boucle locale) | API d'e-mail et de SMS de `lyxal_notification`, Scaleway de `lyxal_infra`, adresses de jeton connues (`oauth2.googleapis.com`) |
| `Destination::Declared` | La **définition** du connecteur (liste `hosts` : noms exacts et suffixes) ; un sous-domaine saisi (`{tenant}.zendesk.com`) n'est qu'**une étiquette** contrôlée insérée dans un suffixe déclaré | HTTPS ; hôte dans la liste ; résolution vérifiée (comme ci-dessous) | Connecteurs du catalogue |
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
seeds = ["seeds/connect_auth.surql", "seeds/connect_definitions.surql", "seeds/connect_i18n.surql"]
migrations = ["migrations/0001_initial.surql"]
```

### 6.2. Tables (toutes `TYPE NORMAL SCHEMAFULL`, permissions par organisation)

| Table | Contenu (sans aucun secret) |
| :--- | :--- |
| `connect_settings` | Réglages de l'installation, surchargés par organisation : connecteurs permis, hôtes permis et refusés pour le HTTP générique, taille maximale d'un webhook (256 Kio, 1 Mio au plus), conservation de la boîte d'arrivée (7 jours), marge de renouvellement (5 min), jours d'échec avant abandon (4, idée de Nango), qui peut créer une connexion |
| `connect_definition` | Clé `[id, version]` ; empreinte (`fn::security_hash_object`) ; contenu (objet) ; hôtes ; moyens d'authentification ; catégories ; clés de libellés ; état (`active`, `disabled`) ; index plein texte sur les libellés |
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
| `connect.installation.manage` | installation | applications de l'installation, connecteurs permis, réglages de l'installation |
| `connect.worker` | installation | compte de service : renouvellement, abonnements, purge, interrogation |

`organization_admin` reçoit les permissions d'organisation ; `platform_admin` reçoit
`connect.installation.manage` ; `connect.worker` n'est attribuée à aucun rôle (décision **L17**).
Le propriétaire d'une connexion `private` est seul à l'utiliser ; `organization` : tout titulaire de
`connect.connection.use` ; `roles` : les titulaires de l'un des rôles listés.

### 6.4. Fonctions publiques (`fn::connect_*($params: object)`)

| Domaine | Fonctions |
| :--- | :--- |
| Réglages | `connect_settings_get`, `_set` |
| Catalogue | `connect_definition_list` (recherche plein texte, catégories), `_get`, `_operation_get` ; `connect_definition_enable`, `_disable` (installation, organisation) |
| Applications | `connect_app_create`, `_update`, `_get`, `_list`, `_disable`, `_delete` ; `connect_app_resolve` (session système) |
| Connexions | `connect_connection_create` (clé, Basic, Bearer : connexion `pending` puis secret écrit par l'hôte), `_activate` (session système, après essai réussi), `_get`, `_list`, `_update` (libellé, visibilité, rôles), `_revoke`, `_delete`, `_test_record` (résultat d'un essai), `connect_connection_usable_list` (connexions qu'un acteur peut utiliser pour un connecteur) |
| Autorisation | `connect_oauth_begin` (session de l'appelant), `connect_oauth_consume` (session système, usage unique), `connect_oauth_complete`, `connect_oauth_fail` (session système) |
| Exécution | `connect_operation_prepare` (droit d'usage, état, portées, entrées validées par le Core ; rend définition de l'opération, configuration, chemin du secret, version du secret connue), `connect_usage_touch` (au plus une fois par minute) |
| Renouvellement | `connect_refresh_claim`, `_complete`, `_fail`, `connect_refresh_due` (worker ou session système) |
| Webhooks | `connect_webhook_create`, `_get`, `_list`, `_delete` ; `connect_webhook_resolve` (session système : clé → schéma, chemin du secret, connexion) ; `connect_inbox_record` (session système : déduplication, événement) ; `connect_inbox_list`, `_get`, `_ack` ; `connect_webhook_renew_due`, `_renewed` |
| Interrogation (PR 5) | `connect_trigger_subscribe`, `_unsubscribe`, `_list` ; `connect_poll_claim`, `_commit` |
| Journal | `connect_audit_list`, `_verify` |
| Maintenance | `connect_purge_due` (sessions expirées, boîte d'arrivée échue) |

Toutes : `fn::result_ok` / `fn::error_result`, `COMMENT`, moins de 300 lignes, entrées par le moteur
du Core (§2.1), écriture principale vérifiée (`CONNECT_WRITE_FORBIDDEN`).

### 6.5. Événements (`events/connect_events.surql`)

`connect.connection.created`, `.activated`, `.updated`, `.reauth_required`, `.refresh_failed`
(seuil franchi, pas chaque échec), `.error`, `.revoked`, `.deleted` ; `connect.app.created`,
`.updated`, `.disabled` ; `connect.webhook.created`, `.expired`, `.deleted` ;
`connect.webhook.received` ; `connect.trigger.items` (PR 5). Charge : organisation, identifiants
(connexion, connecteur, point d'arrivée, message de la boîte), type d'événement du fournisseur,
code d'erreur ; **jamais** de jeton, de corps de webhook, d'adresse ni de compte extérieur en clair
(décision **L18**). Le consommateur lit le corps par `fn::connect_inbox_get` avec ses droits.

### 6.6. Erreurs `CONNECT_*` (`error/<thème>/`, rejouables, `fr` et `en`)

| Thème | Codes |
| :--- | :--- |
| `parametres` | `CONNECT_INVALID_PARAMETERS`, `CONNECT_INPUT_INVALID` (entrées d'une opération, détail par champ) |
| `permissions` | `CONNECT_PERMISSION_DENIED`, `CONNECT_WRITE_FORBIDDEN`, `CONNECT_CONNECTION_NOT_USABLE` |
| `catalogue` | `CONNECT_DEFINITION_NOT_FOUND`, `_DISABLED`, `_INVALID`, `_CHECKSUM_MISMATCH`, `CONNECT_OPERATION_NOT_FOUND`, `CONNECT_TRIGGER_NOT_FOUND` |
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

`connect_auth.surql` (permissions, rôles), `connect_definitions.surql` (**généré** depuis les
fichiers JSON, §7.1 ; forme `IF !record::exists(connect_definition:[id, version]) THEN ( CREATE …
) END;`), `connect_i18n.surql` (libellés). Aucune application ni connexion d'exemple dans les seeds
(démonstrations : `tests/fixtures/`).

## 7. Les définitions de connecteurs (catalogue en données)

### 7.1. Forme et installation (décision **L8**)

* **Source** : un fichier `crates/lyxal_connect/connectors/<id>.json` par connecteur, relu par une
  personne comme du code. Un script (`scripts/connect/build_definitions.py`) les vérifie contre le
  schéma du format et **génère** `seeds/connect_definitions.surql` (fichier commité ; la CI refuse
  un fichier généré en retard).
* **Installation** : par le runtime comme tout seed (une fois par release), donc aussi dans un hôte
  sans le code Rust du module. Clé `[id, version]` **immuable** : une nouvelle teneur exige une
  nouvelle version. Une ligne présente avec une autre empreinte est signalée par la sonde
  (`CONNECT_DEFINITION_CHECKSUM_MISMATCH`) ; en pré-production, la base de développement est
  recréée (§0.3).
* **Versions** : `0.y.z` en pré-production ; une connexion est liée à la **version majeure** de sa
  définition ; une opération est désignée par `<connecteur>@<majeure>/<opération>`.

Esquisse (Slack, abrégée) :

```json
{
  "id": "slack", "version": "0.1.0",
  "labels": { "name": "connect.slack.name", "description": "connect.slack.description" },
  "categories": ["communication"],
  "hosts": { "exact": ["slack.com"], "suffixes": [] },
  "base_url": "https://slack.com/api",
  "auth": [{
    "kind": "oauth2_code",
    "authorize_url": "https://slack.com/oauth/v2/authorize",
    "token_url": "https://slack.com/api/oauth.v2.access",
    "pkce": "none", "scope_separator": ",", "client_auth": "client_secret_post",
    "default_scopes": ["chat:write"],
    "token_fields": { "account_id": "/team/id", "account_label": "/team/name" },
    "refresh": "when_rotation_enabled",
    "apply": { "scheme": "bearer" }
  }],
  "rate_limit": { "per_second": 1, "burst": 2, "level": "connection" },
  "test": { "operation": "auth_test" },
  "operations": [{
    "id": "chat_post_message", "effect": "write", "scopes": ["chat:write"],
    "method": "POST", "path": "/chat.postMessage",
    "input": { "fields": { "channel": { "pipeline": [{ "rule": "required_string", "options": { "max_length": 80 } }], "required": true },
                           "text":    { "pipeline": [{ "rule": "required_string", "options": { "max_length": 40000 } }], "required": true } },
               "unknown_keys": "reject" },
    "request": { "body": { "json": { "channel": "{input.channel}", "text": "{input.text}" } } },
    "response": { "success": { "json_true": "/ok" }, "error_code": "/error", "output": "/message" }
  }],
  "triggers": [{
    "id": "event", "kind": "webhook_app", "route_by": "/team_id",
    "verification": "slack_v0", "handshake": "slack_url_verification",
    "event_id": "/event_id", "event_type": "/event/type"
  }]
}
```

### 7.2. Vocabulaire fermé, aucun langage d'expressions

* **Emplacements** seulement : `{input.<champ>}`, `{config.<champ>}`, `{connection.account_id}`,
  insérés **encodés selon leur position** (segment de chemin, paramètre, JSON, formulaire). Pas de
  calcul, pas de condition, pas de JavaScript (n8n en a un : source de complexité et de failles).
* Les **secrets ne sont jamais des emplacements** : seule la règle `apply` du moyen
  d'authentification les utilise, en Rust.
* **Réponses** : succès par statut ou par champ (`/ok` de Slack), code d'erreur par pointeur JSON,
  sortie par pointeur JSON (`output`), pagination déclarée.
* **Pagination** : `cursor` (champ de réponse → paramètre), `offset`, `page`, `link_header`
  (RFC 8288), `next_url` (même hôte seulement, revérifié), avec plafond de pages.
* Toute transformation plus riche (mise en forme d'un message, calcul) relève du **module
  appelant** (plus tard l'automatisation), pas du connecteur.

### 7.3. Schémas nommés, écrits une fois en Rust (décision **L9**)

| Famille | Valeurs de la V1 |
| :--- | :--- |
| Authentification (`apply`, `kind`) | `none`, `api_key_header`, `api_key_query`, `basic`, `bearer`, `oauth2_code`, `oauth2_client_credentials`, `oauth2_jwt_bearer` |
| Vérification d'un webhook (`verification`) | `stripe_v1`, `slack_v0`, `hmac_sha256_hex` (en-tête et préfixe paramétrables : GitHub `sha256=`, webhook générique), `shared_token` (comparaison en temps constant : `clientState` Microsoft, `X-Goog-Channel-Token`), `none` (refusé hors HTTP générique, signalé « faible » à l'écran) |
| Poignée de main (`handshake`) | `slack_url_verification`, `ms_graph_validation_token`, `google_channel_sync` |
| Encodeurs d'entrée | `mime_base64url` (message Gmail fabriqué par `lettre`, déjà dans l'arbre, MIT/Apache ; jamais `lyxal_mail_proto`, AGPL) |
| Cycle de vie d'un abonnement | `google_watch` (Agenda, Drive), `ms_graph_subscription` (création, renouvellement, suppression, notifications de cycle de vie) |

Ajouter une valeur = une PR de `lyxal_connect` relue (code Rust testé). C'est l'équivalent des
« scripts nommés » de Nango (`webhook_routing_script`, `post_connection_script`), en nombre limité.

### 7.4. Catalogue de centaines de connecteurs (§9 de la recherche)

1. **Brouillon généré depuis OpenAPI** par un outil hors exécution (`scripts/connect/openapi_draft.py`) :
   opérations, paramètres et schémas convertis dans le format de règles du Core, moyens
   d'authentification lus dans `securitySchemes` ; puis **curation humaine** (une vingtaine
   d'opérations utiles, noms stables, libellés, pagination, erreurs). Jamais de génération à
   l'exécution.
2. **Banc commun obligatoire** pour chaque fichier (idée d'Airbyte) : schéma du format valide ;
   hôtes cohérents avec `base_url` et les adresses OAuth ; chaque opération a **au moins un
   enregistrement d'essai** (§15.2) ; aucun secret dans les enregistrements (recherche de motifs
   de jetons) ; libellés présents en `fr` et `en`.
3. **Propriétaire et état** par connecteur (`maintainers`, `stability`: `beta` / `stable`) affichés
   dans la console ; la sonde compte les erreurs par connecteur pour repérer celui qui casse.
4. **Recherche** plein texte (SurrealDB, §4) ; vecteurs plus tard.

## 8. Autorisation et jetons

### 8.1. Applications OAuth (décision **L11**)

Deux portées : **installation** (l'administrateur de la plateforme inscrit « Lyxal » chez Google,
Microsoft, Slack) et **organisation** (une organisation apporte sa propre application : exigée par
certains clients Microsoft, utile pour les portées Gmail « restreintes », §10). Une connexion
utilise l'application de son organisation si elle existe, sinon celle de l'installation. Le secret
client est dans `lyxal_secrets` (portée de l'application), jamais dans `connect_app`.

**Adresse de retour unique** de l'installation : `https://<public_base_url>/api/v1/connect/oauth/callback`
(section `[connect] public_base_url` de `lyxal-server`, obligatoire pour activer OAuth), à
inscrire une fois dans chaque application.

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
  rotation) : deux nœuds qui renouvellent ensemble perdraient la connexion.
* **Ordre** : nouvelle valeur écrite dans `lyxal_secrets` **avant** `complete` ; si l'écriture
  échoue après un renouvellement réussi chez un fournisseur à rotation, la connexion passe en
  `reauth_required` (rien n'est masqué ; événement).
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

Consommateur prévu `lyxal_connect` ; visibilité `restricted` ; lecture tracée à chaque lecture
**non servie par le cache**. Coût : une version par renouvellement (≈ 24 par jour pour une connexion
Google ou Microsoft **utilisée en continu**), les 10 dernières gardées par `lyxal_secrets`, et
autant d'entrées de journal (question **Q4**).

### 8.6. Révocation et suppression (décision **L24**)

Révocation : appel du point de révocation déclaré (Google `revoke`, Slack `auth.revoke`), au mieux
(un échec est noté au journal, pas bloquant), puis état `revoked`. Suppression : révocation, puis
**destruction immédiate** des versions du secret (pas seulement la suppression douce de 30 jours) ;
à vérifier en PR 2 : `lyxal_secrets` refuse de détruire une version étiquetée `current` et la purge
anticipée demande `secrets.secret.purge` (point ouvert, §21).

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
opération de liste avec curseur ; **déduplication déclarée** (identifiant unique ou plus grand
horodatage, idée de Pipedream) ; nouveaux éléments rangés dans la boîte d'arrivée et événement
`connect.trigger.items`. Premier passage : prendre le curseur courant **sans** signaler l'existant.
Curseur invalide (`410 Gone` de Google) : reprise d'un curseur neuf et événement d'avertissement.

## 10. Rust de `lyxal_connect`

| Élément | Rôle |
| :--- | :--- |
| `ConnectStore` | Un appel typé d'une ligne par fonction (`call_fn`), `XxxParams` / `XxxResult` nommés |
| `Catalog` | Définitions lues en base (cache par `[id, version]`), schémas nommés résolus ; une définition qui demande un schéma inconnu du binaire est refusée (`CONNECT_DEFINITION_INVALID`) |
| `ConnectClient::execute(ExecuteRequest) -> Result<ExecuteOutput, ConnectError>` | Contrat pour les autres modules (§14) : `fn::connect_operation_prepare` → jeton (`TokenSource`) → requête construite depuis la définition → `OutboundClient` → réponse classée → sortie |
| `TokenSource` | Cache mémoire, renouvellement réservé (§8.3), lecture des secrets par `SecretsClient` |
| `OAuthFlow` | Début, retour, échange, réautorisation (§8.2), pour les routes de l'hôte |
| `WebhookReceiver` | Taille, poignée de main, vérification, inscription (§9.1) |
| `SubscriptionManager` | Création, renouvellement, suppression des abonnements Google et Microsoft |
| `ConnectTasks` | Gestionnaires des tâches `connect.refresh`, `connect.webhook_renew`, `connect.purge`, `connect.poll` (inscrits par `lyxal-server`, comme `lyxal_infra`) |
| `ConnectModule`, `ConnectHealthCheck` | Descripteur ; sonde : base joignable, définitions incohérentes, connexions `refresh_exhausted`, taux d'échecs de vérification des webhooks, retard des abonnements à renouveler, boîte d'arrivée en attente |
| `ConnectMetrics` | Appels par connecteur et classe de statut, durées, reprises, attentes de débit ; **aucune** organisation ni connexion dans les étiquettes |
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

**Journal** (`connect_audit`, décision **L18**) : création, autorisation, portées changées,
partage, révocation, suppression de connexions ; applications ; points d'arrivée ; échecs répétés.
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
| Catalogue | `fn::connect_definition_list`, `_get`, `_operation_get` : opérations avec entrées (format de règles du Core, exportable en schéma JSON pour l'éditeur), sorties d'exemple, portées, effet |
| Connexions utilisables | `fn::connect_connection_usable_list({ tenant, definition, actor })` |
| Exécution | Rust `ConnectClient::execute(ExecuteRequest { tenant, connection, operation: "slack@0/chat_post_message", input, actor, idempotency_key, cancellation })` → `ExecuteOutput { status, output, pages }` ou `ConnectError` (code, retentable, `outcome_unknown`) ; l'automatisation décide des reprises au niveau de l'enchaînement |
| Déclencheurs | `fn::connect_webhook_create` / `connect_trigger_subscribe` avec `subscriber: { module, ref }` ; événements `connect.webhook.received`, `connect.trigger.items` ; corps par `fn::connect_inbox_get` |
| Identité d'exécution | L'automatisation agit par son compte de service **et** nomme l'acteur (le propriétaire de l'enchaînement) : `lyxal_connect` contrôle le droit d'usage de l'acteur |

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

### 15.2. Rust

* `lyxal_outbound` : tous les essais actuels de `outbound.rs` et de `lyxal_infra` (adresses
  interdites, règles d'hôte, débit, `Retry-After`, `outcome_unknown`, annulation), plus PKCE
  (vecteur de la RFC 7636 annexe B), assertion JWT, `client_credentials`.
* `lyxal_connect` : **enregistrements d'essai** (`tests/fixtures/<connecteur>/<opération>.json` :
  requête attendue sans secret, réponse) rejoués par un faux fournisseur sur la boucle locale
  (`Endpoints::local`, comme `lyxal_infra` et `lyxal_notification`) ; parcours OAuth complet contre
  un faux serveur d'autorisation (dont `state` rejoué, témoin absent, autre compte) ; deux tâches
  qui renouvellent en même temps (un seul appel au faux fournisseur) ; webhooks signés, mal signés,
  trop vieux, trop gros, en double ; poignées de main.
* Hôte : routes (`lyxal-server/tests/connect_http.rs`), sans session, avec session, cookie.

### 15.3. Essais réels (PR 6, comptes d'essai fournis par le CTO)

Projet Google Cloud en mode « test », inscription d'application Microsoft Entra, application Slack
d'un espace d'essai, compte Stripe en mode test : un parcours complet par connecteur, renouvellement,
révocation, réception d'un webhook réel. **Jamais en CI.**

## 16. Hébergement (`apps/lyxal-server`)

`build.rs` (fichiers de `[resources]`), `src/modules/connect.rs` (`ConnectModule`, client sortant,
tâches, sonde), `src/http/connect.rs` (routes §11), section de configuration `[connect]`
(`public_base_url`, tailles), tâches déclarées par l'hôte (`connect.refresh` toutes les 15 min,
`connect.webhook_renew` toutes les heures, `connect.purge` toutes les heures, `connect.poll` en
PR 5), définitions d'erreurs de l'hôte inchangées.

## 17. Découpage en demandes de fusion (décision **L22**)

| PR | Contenu | Touche | Taille |
| :- | :--- | :--- | :-: |
| **0** | `lyxal_outbound` (régimes, client, résolveurs, débit, reprises, erreurs, mécanismes d'authentification sans état, essais) ; **bascule** de `lyxal_notification` (dont TLS par `lyxal_crypto` et jeton FCM) et de `lyxal_infra` ; `check_crypto_dependencies.py` et `deny.toml` si besoin | `lyxal_outbound`, `lyxal_notification`, `lyxal_infra` | L (≈ 3 000 ajoutées, ≈ 2 000 retirées) |
| **1** | SurrealQL complet de `lyxal_connect` sans interrogation (§6), banc, `ConnectStore` et modèles, `README.md`, `ROADMAP.md` | `lyxal_connect` | L (≈ 5 000) |
| **2** | Autorisation et jetons (§8) : `OAuthFlow`, `TokenSource`, connexions par clé, révocation, routes, tâches `connect.refresh` et `connect.purge`, sonde, hébergement | `lyxal_connect`, `lyxal-server` | L (≈ 4 500) |
| **3** | Format des définitions, script de génération et banc commun, `Catalog`, `ConnectClient::execute`, pagination, recherche ; connecteurs **HTTP générique, Google, Microsoft, Slack, Stripe** (opérations) avec leurs enregistrements | `lyxal_connect`, `scripts/connect/` | L (≈ 6 000, dont définitions et enregistrements) |
| **4** | Webhooks entrants (§9.1) : réception, schémas de vérification et poignées de main, abonnements Google et Microsoft, tâche `connect.webhook_renew`, webhook générique | `lyxal_connect`, `lyxal-server` | M (≈ 3 500) |
| **5** | Interrogation (§9.2) : `connect_poll_state`, tâche `connect.poll`, Gmail et Agenda | `lyxal_connect`, `lyxal-server` | M (≈ 2 500) |
| **6** | Essais réels (§15.3), corrections, `apps/lyxal-server/docs/PRODUCTION-CHECKLIST.md`, nettoyage (plan et recherche retirés, §0.3) | documents, corrections | S |

Ordre : 0 → 1 → 2 → 3 → 4 → 5 → 6 ; chaque PR compile, passe la CI et laisse le dépôt cohérent.
La PR 0 a de la valeur seule (règle TLS respectée, code commun) et peut être faite tout de suite.
**V1 = PR 0 à 5** ; la PR 6 la confirme.

## 18. Documents mis à jour

`crates/lyxal_outbound/README.md` (PR 0) ; `crates/lyxal_connect/{README,ROADMAP}.md` (PR 1) ;
`crates/lyxal_notification/{README,ROADMAP}.md` et `crates/lyxal_infra/README.md` (PR 0 : client
commun) ; `.agents/AGENTS.md` §6 (les deux briques au noyau) et `.agents/rules/…` §11.3 si la règle
« client HTTP sortant par `lyxal_outbound` » est ajoutée (décision **L3**) ;
`docs/14-roadmap/ROADMAP_NOYAU.md` (la section « connecteurs sortants communs » renvoie à ce plan,
retirée une fois les briques créées) ; `apps/lyxal-server/README.md` et
`apps/lyxal-server/docs/PRODUCTION-CHECKLIST.md` (applications OAuth, `public_base_url`, réseau sortant de SurrealDB
fermé) ; ce plan et `RECHERCHE_SOURCES.md` supprimés après la PR 6 (ce qui reste vrai repris dans le
`README.md`).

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

## 20. Risques

| Risque | Parade |
| :--- | :--- |
| **Régression de `lyxal_notification` ou `lyxal_infra` à la PR 0** | Essais existants inchangés ; codes et classes identiques ; bascule seule dans la PR (aucune fonction nouvelle pour eux) |
| **Perte d'une connexion à jeton tournant** (deux renouvellements simultanés) | Réservation à génération ; secret écrit avant la fin ; essai dédié |
| **Volume de versions et de journal dans `lyxal_secrets`** | Renouvellement à l'usage seulement ; cache ; question **Q4** |
| **Vérification Google des portées Gmail restreintes** (délais, coût d'un audit tiers) | Gmail en application « test » pour les essais ; question **Q2** |
| **Format déclaratif qui enfle** | Vocabulaire fermé, schémas nommés relus, banc commun ; refus d'un langage d'expressions |
| **Changements d'API des fournisseurs** | Définitions versionnées ; enregistrements d'essai ; sonde par connecteur ; essais réels réguliers |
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
* `lyxal_secrets` : destruction immédiate d'une version `current` par la session système (§8.6) ;
  coût du journal à grand volume.
* `reqwest` 0.12 avec `use_preconfigured_tls` pour **tous** les usages de `lyxal_notification`
  (HTTP/2 des API push) : fait pour `lyxal_infra` seulement.
* `lettre` est compilé par `lyxal_notification` avec la feature `ring` : à regarder en PR 0 avec
  `check_crypto_dependencies.py` (constat, hors du périmètre de ce plan).
* SurrealDB 3.3.4 : requêtes `LIVE` non réessayées ici ; coût de `fn::connect_operation_prepare`
  avec `fn::validation_object_execute` sous charge ; rétention des flux de changements.
* La feuille de route du noyau (commit `ce68bee4c`) n'est pas dans la branche de départ.

## 22. Décisions soumises au CTO

| N° | Question | Recommandation |
| :- | :--- | :--- |
| **L1** | Découpage | Deux briques : `lyxal_outbound` (transport et mécanismes sans état) et `lyxal_connect` (état et métier) (§1.1) |
| **L2** | Place, licence, hébergement | `lyxal_outbound` juste au-dessus de `lyxal_crypto` ; `lyxal_connect` après `lyxal_scheduler`, avant `lyxal_notification` ; `MIT OR Apache-2.0` ; hébergé par `lyxal-server` |
| **L3** | Bascule des modules existants | PR 0 : `lyxal_notification` et `lyxal_infra` utilisent `lyxal_outbound`, code recopié retiré ; TLS de `lyxal_notification` par `lyxal_crypto` ; règle ajoutée au §11 : « tout appel HTTP sortant passe par `lyxal_outbound` » |
| **L4** | Erreurs de `lyxal_outbound` | Sans code : classes traduites par chaque module (`NOTIFICATION_*`, `INFRA_*`, `CONNECT_*`) |
| **L5** | Destinations | Trois régimes : fixe, déclarée par la définition, choisie par une personne (SSRF complet) ; aucune redirection hors même hôte ; jamais d'adresse dans un journal |
| **L6** | Reprises | Règles de `lyxal_infra` (I17) pour tous ; écriture idempotente reprise si l'opération déclare une clé d'idempotence |
| **L7** | Débit | Seaux en mémoire par connexion, application et fournisseur ; débit divisé par le nombre de nœuds vivants |
| **L8** | Catalogue | Fichiers JSON par connecteur, seed généré, ligne `[id, version]` immuable avec empreinte |
| **L9** | Cas particuliers | Schémas nommés en Rust (authentification, vérification, poignée de main, encodeurs, abonnements), vocabulaire fermé, aucun langage d'expressions |
| **L10** | Entrées d'une opération | Format de règles de `lyxal_core`, validé par `fn::validation_object_execute` dans `fn::connect_operation_prepare` |
| **L11** | Applications OAuth | Installation et organisation ; adresse de retour unique |
| **L12** | Jetons et états | `lyxal_secrets` seulement ; cache mémoire ; renouvellement à l'usage et tâche ciblée, sous réservation à génération ; états `pending`, `active`, `reauth_required`, `error`, `revoked`, `deleted` ; abandon après 4 jours d'échecs |
| **L13** | Parcours OAuth | PKCE S256 par défaut ; `state` 256 bits haché, usage unique, 10 min ; témoin de navigateur ; vérificateur rangé illisible |
| **L14** | Webhooks entrants | Routes Rust de l'hôte (pas `DEFINE API`) ; adresse opaque ; signature obligatoire ; boîte d'arrivée dédoublonnée ; réponse rapide ; événement |
| **L15** | `http::*` de SurrealDB | Non utilisé ; réseau sortant de SurrealDB fermé en production |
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

## 23. Questions au CTO

| N° | Question | Recommandation |
| :- | :--- | :--- |
| **Q1** | Quand pouvez-vous fournir les comptes d'essai (projet Google Cloud, inscription Microsoft Entra, application Slack d'un espace d'essai, compte Stripe en mode test) ? | **À la fusion de la PR 3**, pour les essais réels avant les webhooks |
| **Q2** | Gmail en V1 malgré la vérification Google des portées « restreintes » (obligatoire pour publier l'application au-delà de 100 utilisateurs d'essai) ? | **Oui en mode « test »** (essais, premiers clients avec leur propre application), vérification lancée plus tard quand un client la demande ; Agenda et Drive d'abord |
| **Q3** | Les organisations peuvent-elles apporter leur propre application OAuth dès la V1 ? | **Oui** : peu de travail en plus (portée de `connect_app`), et nécessaire pour certains clients Microsoft et pour Gmail sans vérification |
| **Q4** | Acceptez-vous ≈ 24 versions et entrées de journal par jour dans `lyxal_secrets` pour une connexion Google ou Microsoft utilisée en continu, ou faut-il prévoir dans `lyxal_secrets` une sorte « jeton » plus légère (2 versions, journal des seules lectures humaines) ? | **Accepter en V1** et mesurer ; la sorte « jeton » serait un plan de `lyxal_secrets` si la mesure l'impose |
| **Q5** | Adresse publique de l'installation (`public_base_url`) pour les retours OAuth et les webhooks : même domaine que la console ? | **Oui**, sous `/api/v1/connect/` ; le cookie `__Host-` l'exige |
| **Q6** | Conserver le corps des webhooks reçus (données personnelles possibles) 7 jours ? | **Oui, 7 jours** (réglable de 1 à 30), purge par tâche ; le corps n'est jamais dans un événement |
| **Q7** | Qui peut créer une connexion HTTP générique (adresse libre) ? | **Seulement `connect.connection.manage`** (administrateur d'organisation), avec la liste d'hôtes de l'installation ; les autres connecteurs : `connect.connection.create` |
| **Q8** | Faire la PR 0 tout de suite, avant le reste et indépendamment des autres programmes ? | **Oui** : elle corrige un écart à la règle TLS et ne dépend de rien |
| **Q9** | Nom des briques : `lyxal_outbound` et `lyxal_connect` ? | **Oui** (noms déjà employés par les plans de `lyxal_infra` et la recherche existante) |

## Checklist (`.agents/rules/lyxal_standards_and_checklist.md` §13)

* [ ] **Architecture** : responsabilités nouvelles, absentes des autres modules (le code recopié de
  `lyxal_notification` et `lyxal_infra` est **déplacé**, pas dupliqué) ; dépendances du §1.2 ; aucun
  cycle ; aucun paquet AGPL ; métier en SurrealQL, protocoles en Rust.
* [ ] **Core** : validation, nettoyage et sécurité vérifiés (§2.1) ; entrées par le moteur unique,
  y compris celles des opérations (L10) ; aucune règle générique réécrite ; besoins signalés (L25),
  non contournés.
* [ ] **SurrealQL** : `fn::connect_<action>($params: object)`, `fn::result_ok` /
  `fn::error_result`, `COMMENT`, moins de 300 lignes, écritures vérifiées
  (`CONNECT_WRITE_FORBIDDEN`), banc complet sous identités, une seule migration.
* [ ] **Rust** : `XxxParams` / `XxxResult` nommés, wrappers `store.call_fn`, aucun `panic!`, aucun
  `raw_query()` métier, aucun secret exposé, aucun `tokio::spawn` hors du planificateur.
* [ ] **Erreurs** : codes `CONNECT_*` en master data `fr` / `en` (§6.6) ; aucune erreur silencieuse
  (chaque échec de renouvellement, de vérification ou d'appel compté, visible dans la sonde).
* [ ] **Événements** : `fn::event_publish` vérifié ; charges sans corps ni secret ; aucun consommateur
  connu.
* [ ] **Cryptographie** : aucune primitive nouvelle en V1 ; TLS, signatures, HMAC et empreintes par
  `lyxal_crypto` ; aucune crate cryptographique directe ; besoin éventuel (L26) signalé.
* [ ] **Zéro dette** : code recopié retiré dans la PR 0 ; schéma à l'état cible ; versions `0.1.0` ;
  plan et recherche supprimés après la PR 6 ; `ROADMAP.md` tenue.
* [ ] **Validation CTO** : ce plan, décisions L1 à L26, questions Q1 à Q9.
