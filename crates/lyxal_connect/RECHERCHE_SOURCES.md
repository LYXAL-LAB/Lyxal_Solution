# `lyxal_connect` — recherche : connecteurs vers les services externes

Recherche qui accompagne le plan [`implementation_plan.md`](implementation_plan.md) (validé par
le CTO le 2026-11-30). Elle réunit :

* **Partie A** (§1 à §4, 2026-11-08) : analyse en lecture seule des dépôts clonés de Composio,
  Activepieces et Nango (modèle de données des connexions, catalogue, mécanique OAuth) ;
* **Partie B** (§5 à §14, 2026-11-30) : n8n, Activepieces (cadre des « pieces »), Windmill,
  Pipedream, Airbyte, Nango (catalogue `providers.yaml`), Kestra et Apache Camel, génération depuis
  OpenAPI ; règles des fournisseurs de la V1 (Google, Microsoft, Slack, Stripe) ; code sortant déjà
  présent dans Lyxal ; essais sur SurrealDB 3.3.4 ;
* **Partie C** (§15 à §20, 2026-11-30) : étude demandée par le CTO, « SurrealDB peut-il faire
  lui-même les appels sortants, pour écrire les connecteurs en `.surql` et les changer à chaud ? »
  (modules Surrealism, fork de SurrealDB, appel dans une transaction ; modèle hybride retenu,
  décision **L27** du plan).

Les licences sont notées en une ligne par source, à titre de fait (§12) : leur appréciation
appartient au CTO et n'a orienté aucune recommandation.

**Conditions de la recherche du 2026-11-30.** Les sites de documentation (`docs.n8n.io`,
`www.activepieces.com`, `www.windmill.dev`, `nango.dev`) n'étaient **pas joignables** depuis la
session (nom non résolu : hors du réseau autorisé). Le moteur de recherche et les fichiers bruts
de GitHub (`raw.githubusercontent.com`) l'étaient : les faits marqués **[source]** ont été lus dans
le code source à la date indiquée ; ceux marqués **[mémoire]** viennent de connaissances antérieures
et sont **à vérifier** avant la PR qui s'en sert ; ceux marqués **[essai]** ont été constatés sur
le binaire `surreal` 3.3.4 de la session. La partie C ajoute **[web]** (pages publiques de
SurrealDB et de crates.io).

## Partie A — Analyse de Composio, Activepieces et Nango

> Analyse en lecture seule des dépôts clonés (état au 2026-11-08). Les chemins cités sont relatifs à la racine de chaque dépôt. Rien n'a été modifié dans les dépôts.

---

## 1. Ce que contient réellement chaque dépôt

| | **Composio** | **Activepieces** | **Nango** |
|---|---|---|---|
| Licence | MIT (`LICENSE`, © 2025 Sampark Inc.), pour tout le dépôt | MIT Expat **sauf** `packages/ee/` et `packages/server/api/src/app/ee/`, sous licence Enterprise propriétaire (`packages/ee/LICENSE`) | Elastic License 2.0 pour tout le dépôt (`LICENSE`, `LICENSE_SHORT` « © Nango Inc, all rights reserved ») ; aucun sous-dossier sous une autre licence (13 `package.json` renvoient au fichier LICENSE, 2 déclarent `Elastic-2.0`) |
| Langage | TypeScript (`ts/packages/*`) + Python (`python/`) | TypeScript (Node / Bun), PostgreSQL ou SQLite via TypeORM, Redis | TypeScript (Node), PostgreSQL via Knex, Redis |
| Nature | **SDK client et CLI seulement** | **Plateforme complète** : API, worker, moteur d'exécution en bac à sable, interface web, catalogue | **Plateforme complète** : serveur, tâches, orchestrateur, runner, interface web, CLI, client |
| Serveur inclus ? | **Non.** Le SDK appelle l'API hébergée `https://backend.composio.dev` (`ts/packages/core/src/composio.ts`) via `@composio/client` | Oui (`packages/server/api`, `worker`, `engine`, `sandbox`) | Oui (`packages/server`, `jobs`, `orchestrator`, `runner`…) |
| Catalogue de connecteurs | **Pas d'implémentation.** Seulement un fichier de métadonnées pour la documentation : `docs/public/data/toolkits.json` (30 Mo, 1 718 toolkits, environ 77 000 noms d'outils et 716 déclencheurs) : slug, nom, description, catégorie, modes d'authentification, champs à saisir, scopes par défaut. Aucune URL d'autorisation ni de jeton, aucun code d'action | **Inclus** : `packages/pieces/community/*` (745 connecteurs) + `packages/pieces/core/*` (28 utilitaires) | **Définitions d'authentification incluses** : `packages/providers/providers.yaml` (≈ 1 200 fournisseurs). Les scripts d'actions et de synchronisation (« integration templates ») sont dans un **autre dépôt**, `NangoHQ/integration-templates` (cf. `scripts/sanity-templates-sync.ts`) |
| Gestion des comptes connectés | **Côté API hébergée uniquement.** Le SDK expose `connectedAccounts.list/get/refresh/revoke/updateStatus` et `authConfigs.*` (`ts/packages/core/src/models/ConnectedAccounts.ts`, `AuthConfigs.ts`), qui ne font que des appels HTTP. Stockage, chiffrement et renouvellement des jetons : tout est chez Composio | Dans le dépôt (`packages/server/api/src/app/app-connection/`) | Dans le dépôt (`packages/shared/lib/services/connection.service.ts`, `connections/credentials/refresh.ts`) |

**Conclusion pour Composio** : le dépôt ne contient ni les définitions des toolkits, ni la gestion OAuth, ni le stockage des comptes connectés. Il ne sert qu'à **lire un vocabulaire** : les statuts et les modes d'authentification exposés par les types Zod du SDK. Ce vocabulaire est décrit en §2.3.

---

## 2. Modèle de données des connexions

### 2.1. Activepieces (entités TypeORM, 414 migrations PostgreSQL)

| Entité / table | Champs principaux | Rôle | Licence |
|---|---|---|---|
| `app_connection` (`app-connection/app-connection.entity.ts`) | `id`, `created`, `updated`, `externalId` (clé fonctionnelle), `displayName`, `type` (enum ci-dessous), `status` (`ACTIVE` / `MISSING` / `ERROR`), `platformId`, `projectIds[]` (index GIN), `scope` (`PROJECT` / `PLATFORM`), `pieceName`, `pieceVersion`, `ownerId` → `user`, **`value` (jsonb chiffré `{iv, data}`)**, `metadata`, `preSelectForNewProjects`. Index `(platformId, externalId)` | Compte connecté : identifiants, jetons et état de la connexion | MIT |
| `oauth_app` (`ee/oauth-apps/oauth-app.entity.ts`) | `platformId`, `pieceName`, `clientId`, `clientSecret` (jsonb chiffré) ; unicité `(platformId, pieceName)` | Application OAuth propre au locataire (client_id et secret par connecteur) | **EE, propriétaire** |
| `piece_metadata` (`pieces/metadata/piece-metadata-entity.ts`) | `name`, `version`, `displayName`, `logoUrl`, `description`, `authors`, `platformId`, `minimum/maximumSupportedRelease`, **`auth` (jsonb)**, **`actions` (jsonb)**, **`triggers` (jsonb)**, `pieceType`, `packageType`, `categories`, `deprecated`, `archiveId` | Catalogue des connecteurs installés, avec leur description sérialisée | MIT |
| `app_event_routing` (`trigger/app-event-routing/…`) | `appName`, `projectId`, `flowId`, `identifierValue`, `event` ; unicité sur les cinq colonnes | Routage des webhooks d'application (stratégie `APP_WEBHOOK`) vers les flux abonnés | MIT |
| `trigger_event` | événements reçus par déclencheur | Historique des déclenchements | MIT |
| `secret_manager` (`ee/secret-managers/`) | — | Coffres externes (Vault, etc.) | **EE** |

Types de `value` (`packages/core/shared/src/lib/automation/app-connection/app-connection.ts`) :

| `type` | Contenu chiffré |
|---|---|
| `OAUTH2` | `client_id`, `client_secret`, `redirect_url`, `access_token`, `refresh_token`, `token_type`, `expires_in`, `claimed_at`, `scope`, `token_url`, `authorization_method`, `grant_type`, `props`, `data` |
| `CLOUD_OAUTH2` | identique sans `client_secret` : l'application OAuth appartient à Activepieces, et le jeton est renouvelé par `https://secrets.activepieces.com/refresh` (service fermé) |
| `PLATFORM_OAUTH2` | identique, avec l'application OAuth du locataire (EE) |
| `SECRET_TEXT` | `secret_text` (clé API) |
| `BASIC_AUTH` | `username`, `password` |
| `CUSTOM_AUTH` | `props` libres, plus `access_token` et `token_refresh_at` si le connecteur sait renouveler son jeton |
| `OIDC`, `NO_AUTH` | `props` ; rien |

### 2.2. Nango (290 migrations Knex dans `packages/database/lib/migrations`, types dans `packages/types/lib`)

| Table | Champs principaux | Rôle |
|---|---|---|
| `_nango_accounts` / `_nango_environments` | compte (équipe) → environnements (prod, dev…) | Locataire et cloisonnement |
| `_nango_configs` (`IntegrationConfig`, `integration/db.ts`) | `unique_key` (clé d'intégration), `provider` (renvoie à `providers.yaml`), `oauth_client_id`, `oauth_client_secret` + `_iv` + `_tag` (chiffrés), `oauth_scopes`, `app_link`, `custom` (paramètres propres au fournisseur), `missing_fields`, `display_name`, `forward_webhooks`, `allow_unverified_webhooks`, `shared_credentials_id`, `environment_id` | **Intégration** (« auth config ») : application OAuth configurée par environnement |
| `providers_shared_credentials` | identifiants OAuth gérés par Nango, avec un indicateur `enabled` | Applications OAuth mutualisées |
| `_nango_connections` (`DBConnection`, `connection/db.ts`) | `connection_id` (identifiant fonctionnel), `config_id`, `environment_id`, `end_user_id`, `tags`, `connection_config` (scopes, paramètres d'autorisation, sous-domaine…), `metadata`, **`credentials.encrypted_credentials` + `credentials_iv` + `credentials_tag`**, `credentials_expires_at`, `last_fetched_at`, **`last_refresh_success`, `last_refresh_failure`, `refresh_attempts`, `refresh_exhausted`**, `webhook_url_override`, horodatages, suppression logique | **Compte connecté** |
| `_nango_end_users` (`DBEndUser`) | `end_user_id`, `email`, `display_name`, `organization_id`, `organization_display_name`, `tags` | Utilisateur final du client SaaS qui possède la connexion |
| `_nango_oauth_sessions` (`DBOAuthSession`) | `id` (sert de `state`), `provider_config_key`, `provider`, `connection_id`, `callbackUrl`, `authMode`, `connect_session_id`, `connection_config`, **`code_verifier`** (PKCE), `request_token_secret` (OAuth 1.0a), `web_socket_client_id`, `activity_log_id` | État temporaire de la danse OAuth (contre le CSRF, PKCE) |
| `connect_sessions` | jeton de session de l'interface de connexion | Lien de connexion délivré à l'utilisateur final |
| `_nango_sync_configs` (`DBSyncConfig`) | `sync_name`, `nango_config_id`, `type` (sync / action), `version`, `models`, `models_json_schema`, `runs` (fréquence), `track_deletes`, `auto_start`, `webhook_subscriptions`, `input`, `enabled`, `file_location` | Définition déployée d'une synchronisation ou d'une action |
| `_nango_syncs` (`DBSync`) | `nango_connection_id`, `name`, `variant`, `sync_config_id`, `frequency`, `last_sync_date`, `last_fetched_at` | Instance de synchronisation par connexion |
| `records` (paquet `records`) | enregistrements synchronisés, par modèle | Cache des données synchronisées |
| webhooks | `forward_webhooks` sur l'intégration ; scripts `webhook_routing_script` déclarés dans `providers.yaml` ; webhooks sortants vers le client (création, renouvellement, échec de connexion) | Webhooks entrants et sortants |

### 2.3. Composio (vocabulaire visible dans le SDK seulement ; le schéma réel est fermé)

| Entité | Champs exposés par le SDK |
|---|---|
| Auth config | `type` (`use_custom_auth` ou `use_composio_managed_auth`), `authScheme` (15 valeurs : `OAUTH2`, `OAUTH1`, `API_KEY`, `BASIC`, `BEARER_TOKEN`, `GOOGLE_SERVICE_ACCOUNT`, `SERVICE_ACCOUNT`, `SAML`, `DCR_OAUTH`, `CIMD_OAUTH`, `S2S_OAUTH2`, `NO_AUTH`…), `credentials`, `proxyConfig`, `toolsAvailableForExecution` |
| Connected account | `id`, `userId`, `status` (`INITIALIZING`, `INITIATED`, `ACTIVE`, `FAILED`, `EXPIRED`, `INACTIVE`, `REVOKED`), `statusReason`, `accountType` (`PRIVATE` ou `SHARED`, avec une liste d'accès `allowAllUsers` / `allowedUserIds`), `authConfig` |
| Trigger, webhook | abonnements gérés côté API |

Le cycle d'états `INITIATED → ACTIVE → EXPIRED / FAILED / REVOKED` et la notion de compte partagé avec liste d'accès sont de bonnes idées de conception à reprendre.

---

## 3. Catalogue de connecteurs

| | Activepieces | Nango | Composio |
|---|---|---|---|
| Volume | 745 connecteurs communautaires + 28 de base | ≈ 1 200 fournisseurs (définitions d'authentification et de proxy) | 1 718 toolkits (métadonnées seulement) |
| Organisation | un paquet npm par connecteur : `packages/pieces/community/<nom>/src/index.ts` et `src/lib/{auth.ts, actions/*.ts, triggers/*.ts, common/}` | un seul fichier `packages/providers/providers.yaml` | `docs/public/data/toolkits.json` |
| Format | Code TypeScript : `createPiece({ auth, actions, triggers, categories, logoUrl, minimumSupportedRelease })`, `createAction({ name, auth, props, run, classification })`, `createTrigger({ type: POLLING \| WEBHOOK \| APP_WEBHOOK \| MANUAL, onEnable, onDisable, run, test, onRenew, renewConfiguration, handshakeConfiguration, sampleData })` | YAML déclaratif : `display_name`, `categories`, `auth_mode`, `authorization_url`, `token_url`, `default_scopes`, `authorization_params`, `token_params`, `refresh_params`, `disable_pkce`, `token_expiration_buffer`, `proxy.base_url`, `proxy.retry`, `proxy.paginate`, `webhook_routing_script`, `post_connection_script`, `docs` | JSON : `slug`, `authSchemes`, `authConfigDetails.fields` (champs requis et facultatifs, scopes par défaut), liste `tools` et `triggers` (nom et description) |
| Modes d'authentification | `PieceAuth.SecretText` (571 connecteurs), `CustomAuth` (243), **`OAuth2` (125)**, `None` (24), `BasicAuth` (12), `OIDC` | `API_KEY` 464, **`OAUTH2` 315**, `BASIC` 115, `OAUTH2_CC` 111, `TWO_STEP` 71, `MCP_OAUTH2` 39, `OAUTH1` 5, `JWT` 4, et d'autres plus rares (`AWS_SIGV4`, `APP`, `SIGNATURE`, `TBA`, `BILL`…) | 15 valeurs `authScheme` |
| Définition OAuth | dans le code de chaque connecteur, par exemple `gmail/src/lib/auth.ts` : `PieceAuth.OAuth2({ authUrl, tokenUrl, scope: [...], prompt, pkce, pkceMethod, authorizationMethod, grantType, extra, props })`, avec des URL paramétrables par `{prop}` | dans le YAML, par exemple `microsoft:` avec `authorization_url: https://login.microsoftonline.com/common/oauth2/v2.0/authorize`, `token_url`, `default_scopes: [offline_access, .default]`, `refresh_params` | scopes par défaut seulement |
| Connecteurs utiles à Lyxal présents | `google-*` (Calendar, Drive, Sheets, Docs, Contacts…), `microsoft-*` (Outlook, Teams, SharePoint, OneDrive, Excel 365, Dynamics BC), `slack`, `dropbox`, `odoo`, `sage-accounting`, `quickbooks`, `xero` | équivalents, plus de nombreux ERP et logiciels de comptabilité | — |
| Licence (fait, §12) | MIT, sauf `packages/ee/` et `packages/server/api/src/app/ee/` (licence Enterprise) | Elastic License 2.0 | MIT (SDK et métadonnées ; le service est fermé) |
| Forme exploitable par Lyxal | Code TypeScript, non exécutable dans Lyxal (Rust et SurrealQL) ; les **définitions d'authentification** (URL, scopes, paramètres) et la structure actions / déclencheurs se lisent comme des données | YAML déclaratif : la meilleure forme de catalogue « en données » étudiée | Métadonnées sans URL ni code |

---

## 4. Mécanique OAuth

| Aspect | Activepieces | Nango |
|---|---|---|
| Chiffrement des jetons | `helper/encryption.ts` : **AES-256-CBC**, IV de 16 octets, **sans authentification** (pas de tag), une seule clé globale `AP_ENCRYPTION_KEY`, sans rotation ni AAD. Tout l'objet `value` est chiffré d'un bloc | `utils/lib/encryption.ts` : **AES-256-GCM** avec `iv` et `tag` stockés en colonnes, clé `NANGO_ENCRYPTION_KEY` (rotation refusée : `encryption.manager.ts`), enveloppe KMS facultative (`packages/kms`, Azure Key Vault et AWS) |
| Renouvellement | **Paresseux, à l'usage** : `lockAndRefreshConnection` avec un verrou distribué Redis de 60 s ; seuil `isExpired` = expiration − **15 min** (`oauth2-util.ts`) ; un `CUSTOM_AUTH` est renouvelé par une tâche du moteur (`EXECUTE_TOKEN_REFRESH`) | **À l'usage et en tâche de fond** : verrou Redis `lock:refresh:{env}:{intégration}:{connexion}` ; marge de **15 min** (`REFRESH_MARGIN_MS`, réglable par fournisseur avec `token_expiration_buffer`) ; tâche planifiée `server/lib/crons/refreshConnections.ts` qui renouvelle, sous un verrou global, les connexions non consultées depuis un jour |
| Gestion des erreurs | `invalid_grant` est la seule erreur considérée comme une erreur utilisateur : la connexion passe en `status = ERROR`. Les autres erreurs sont relancées. Sur expiration du délai du moteur, les identifiants existants sont conservés (avec un avertissement) | Délai de 30 s après un échec (`connection_refresh_backoff`) ; compteur `refresh_attempts` ; au bout de **4 jours consécutifs d'échec**, `refresh_exhausted = true` (`connection_refresh_exhausted`) ; horodatages du dernier succès et du dernier échec ; webhook sortant et alerte Slack |
| Multi-locataire | `platformId` → `projectIds[]`, avec une portée `PROJECT` ou `PLATFORM` ; application OAuth par plateforme (EE) | compte → environnement → intégration → connexion → utilisateur final (`end_user_id`, organisation) |
| Danse OAuth | `oauth2-service.ts`, `oauth2-discovery.ts` (découverte), PKCE, `client_credentials` | table `_nango_oauth_sessions` (state, `code_verifier`), sessions de connexion, OAuth 1.0a, PKCE désactivable par fournisseur |

**À retenir** : Nango a la meilleure conception (GCM, colonnes de santé du renouvellement, abandon après N jours, renouvellement de fond). Le chiffrement CBC non authentifié d'Activepieces ne doit **pas** servir de modèle. Dans Lyxal, le chiffrement passera de toute façon par `lyxal_crypto` (`CryptoEngine::seal`, enveloppe `enc:v2`, AAD `SecretContext::with_tenant`).


---

## Partie B — Étude du 2026-11-30

## 5. n8n : nœuds, identifiants, nœuds « déclaratifs »

Lu dans `packages/workflow/src/interfaces.ts` (branche `master`, 2026-11-30) **[source]**, complété
par la recherche web (pages de documentation non ouvertes, voir l'en-tête).

| Notion n8n | Ce que c'est | Ce que Lyxal en retient |
| :--- | :--- | :--- |
| **Type d'identifiant** (`ICredentialType`) | Description d'un moyen de s'authentifier : `name`, `properties` (champs à saisir), `extends` (ex. `oAuth2Api`), `authenticate`, `preAuthentication`, `test`, `genericAuth`, `supportedNodes`, `restrictToSupportedNodes`, `allowedDomains`, `sendCredentialsOnCrossOriginRedirect` (faux par défaut), `dynamicClientRegistration` | Séparer le **type** d'authentification (catalogue) de la **connexion** (valeurs d'une organisation). Trois idées de sécurité à reprendre telles quelles : un identifiant n'est utilisable que par les connecteurs qui le déclarent (`restrictToSupportedNodes`) ; une liste de domaines où il peut être envoyé (`allowedDomains`) ; jamais renvoyé lors d'une redirection vers un autre domaine |
| `authenticate` de type `generic` | Règle **déclarative** d'injection : `header`, `qs`, `body` ou `auth` (Basic), valeurs prises dans `$credentials` | Notre « application » de l'authentification sera déclarative (en-tête, paramètre, Basic), jamais un gabarit libre qui verrait le secret |
| `preAuthentication` | Fonction qui fabrique un jeton (échange préalable) et le range avec son expiration (`n8n_expires_at`) ; nouvel essai après un `401` (ou un autre code choisi, `preAuthenticationRetryStatusCode`) | Cas « jeton obtenu par un appel préalable » (jeton de session, `client_credentials`) : un genre d'authentification à part, renouvelé à l'expiration et une seule fois après un `401` |
| `test` (`ICredentialTestRequest`) | Requête d'essai d'un identifiant, avec règles de réussite (`responseCode`, `responseSuccessBody`) | Chaque connecteur déclare une **opération d'essai** ; bouton « Tester la connexion » |
| Nœud déclaratif : `requestDefaults` + `routing` | `requestDefaults` : adresse de base et en-têtes ; chaque opération porte un `routing` (requête, `preSend`, `postReceive`, `output`) ; expressions `={{$parameter...}}` | Modèle de définition en **données** ; mais n8n y mêle un **langage d'expressions** JavaScript : Lyxal confie cette part à des fonctions SurrealQL pures, contrôlées sur liste blanche (partie C ; plan §7.5), jamais à JavaScript |
| Pagination déclarative | `generic` (`continue`, `request` recalculée) ou `offset` (`limitParameter`, `offsetParameter`, `pageSize`, `rootProperty`, emplacement `body` ou `query`), ou fonction | Page suivante rendue par la fonction de réponse du connecteur et redonnée à sa fonction de requête, sous un plafond de pages (plan §7.2) |
| Déclencheurs | `webhookMethods` (`checkExists`, `create`, `delete`) pour inscrire l'adresse chez le service ; `IPollFunctions` pour l'interrogation périodique | Cycle de vie d'un abonnement : vérifier, créer, supprimer, **renouveler** |
| OAuth2 | Type `oAuth2Api` commun, étendu par chaque service (URL, scopes, `authQueryParameters`, `authentication: header|body`) ; inscription dynamique du client (`dynamicClientRegistration`) | Un seul moteur OAuth2 paramétré par le catalogue |

Plusieurs fils du forum signalent des écarts entre `requestDefaults` et `routing` (valeur
d'identifiant non résolue dans `routing`, Basic `sendImmediately` ignoré) **[recherche web,
anecdotique]** : un format déclaratif doit être **petit et entièrement testé**, plutôt que riche.

## 6. Activepieces : cadre des « pieces »

Lu dans `packages/pieces/framework/src/lib/property/authentication/oauth2-prop.ts` et
`.../trigger/trigger.ts` (branche `main`, 2026-11-30) **[source]** ; comptes de la partie A §3.

* **OAuth2** (`OAuth2ExtraProps`) : `authUrl`, `tokenUrl`, `scope[]`, `prompt`
  (`none` / `consent` / `login` / `omit`), `pkce`, `pkceMethod` (`plain` / `S256`),
  `authorizationMethod` (`HEADER` / `BODY` : où envoyer le secret client), `grantType`
  (code, `client_credentials`, ou les deux), `extra` (paramètres supplémentaires), `discovery`
  (adresses lues sur un serveur choisi par l'utilisateur), `props` (champs saisis, ex. sous-domaine).
  Valeur rangée : `access_token`, `props`, `data` (réponse brute).
* **Déclencheurs** (`TriggerStrategy`) : `POLLING`, `WEBHOOK` (adresse propre à chaque flux),
  `APP_WEBHOOK` (une adresse par application, routage par identifiant de compte),
  `MANUAL` ; crochets `onEnable`, `onDisable`, `run`, `test`, `onRenew` avec
  `renewConfiguration` (renouvellement périodique d'un abonnement), `handshakeConfiguration`
  (poignée de main : renvoyer un défi), `sampleData`.
* **Versions** : chaque piece est un paquet npm versionné ; `minimumSupportedRelease` /
  `maximumSupportedRelease` ; métadonnées sérialisées en base (`piece_metadata`).

À retenir : le trio **polling / webhook par abonnement / webhook d'application** et la
**poignée de main** et le **renouvellement** comme propriétés déclarées d'un déclencheur.

## 7. Windmill, Pipedream, Airbyte, Kestra, Apache Camel

| Produit | Modèle **[mémoire, à vérifier]** | Idée retenue |
| :--- | :--- | :--- |
| **Windmill** | *Resource type* = schéma JSON d'un objet de connexion (ex. `postgresql`, `stripe`) partagé sur un « hub » ; *resource* = instance rangée dans un dossier ou un espace, champs secrets renvoyant à des *variables* chiffrées (`$var:...`) ; OAuth géré par l'instance (`oauth.json` des clients) avec renouvellement ; un script reçoit la ressource typée en paramètre | Une connexion est un **objet typé par le catalogue** ; ses champs secrets sont des **références** vers le coffre-fort, jamais des valeurs |
| **Pipedream** | *Component* (action ou source) en code ; `props` dont l'application (`app`) ; `$auth` donne les jetons ; sources par webhook (`http`) ou par minuterie (`$.interface.timer`) avec `$.service.db` pour garder un curseur ; déduplication déclarée (`dedupe: "unique" | "greatest" | "last"`) | **Déduplication déclarée** par déclencheur (identifiant unique, plus grand horodatage) et **état du curseur** propre à chaque abonnement |
| **Airbyte** | Connecteurs « low-code » décrits en YAML (Connector Builder / *declarative manifest*) : `requester` (adresse, authentificateur), `paginator` (curseur, décalage, numéro de page), `record_selector`, `incremental_sync` (curseur de date), `error_handler` (`backoff_strategies`, `response_filters`) ; essais d'acceptation communs à tous les connecteurs | Un format déclaratif **fait pour des centaines de connecteurs**, avec un banc d'essai commun obligatoire ; preuve qu'une grande part des API REST tient dans un vocabulaire fermé |
| **Kestra** | Greffons Java ; tâches et déclencheurs typés ; secrets par `{{ secret('X') }}` résolus à l'exécution | Rien de plus que ci-dessus |
| **Apache Camel** | Composants par URI (`scheme:chemin?options`), ~300 composants ; Kamelets (gabarits YAML) | Le nom stable d'un connecteur et de ses opérations est le contrat ; le reste peut évoluer |

## 8. Nango : catalogue `providers.yaml`

Lu dans `packages/providers/providers.yaml` (branche `master`, 2026-11-30) **[source]** :
**1 514** entrées `auth_mode` (≈ 1 200 en novembre). Exemples (résumés, non recopiés) :

| Entrée | Champs utiles |
| :--- | :--- |
| `microsoft` | `auth_mode: OAUTH2`, adresses `login.microsoftonline.com/common/oauth2/v2.0/{authorize,token}`, `disable_pkce: true`, scopes par défaut `offline_access`, `.default`, `proxy.base_url: https://graph.microsoft.com`, `proxy.retry.after: [retry-after]`, `webhook_routing_script`, `webhook_allowed_query_params: [validationToken]` |
| `google-calendar` | `alias: google`, `proxy.base_url: https://www.googleapis.com`, pagination `cursor` (`nextPageToken` → `pageToken`, `items`), `retry.error_code: [403, 5xx, 401, 429]`, `webhook_routing_script`, `post_connection_script` |
| `slack` | `scope_separator: ','`, `alternate_access_token_response_path: authed_user`, `disable_pkce: true`, `token_response_metadata` (`team.id`, `bot_user_id`, `incoming_webhook.*`), pagination `response_metadata.next_cursor` |
| `stripe`, `stripe-express`, `stripe-app` | OAuth de Stripe Connect et application Stripe ; `proxy.base_url: https://api.stripe.com` |

Ce que montre ce fichier : **un fournisseur = données** (adresses, paramètres, pagination,
reprises, métadonnées à garder de la réponse du jeton), et les cas particuliers (routage d'un
webhook, action après connexion) sont des **scripts nommés** en petit nombre. Le plan validé en
garde l'idée (données du connecteur + schémas spéciaux nommés en Rust) et confie en plus la forme de
chaque appel à deux fonctions SurrealQL pures (partie C).

## 9. Génération depuis OpenAPI

**[mémoire, à vérifier]** Les produits qui génèrent leurs connecteurs depuis une description
OpenAPI (n8n « HTTP Request » avec import cURL, Pipedream et Composio pour certains catalogues,
générateurs `openapi-generator`) obtiennent vite **beaucoup d'opérations peu utilisables** :
noms techniques, paramètres trop nombreux, schémas incomplets, pagination et authentification
mal décrites (OpenAPI 3 décrit `securitySchemes` mais rarement la pagination, les limites de débit
ou les webhooks de façon exploitable ; OpenAPI 3.1 ajoute `webhooks`). Pratique retenue :
**générer un brouillon** (opérations, paramètres, schémas d'entrée et de sortie, moyens
d'authentification), **puis curer à la main** (choix d'une vingtaine d'opérations utiles, noms
stables, libellés traduits, pagination, codes d'erreur, enregistrements d'essai), et ne jamais
générer au moment de l'exécution.

## 10. Règles des fournisseurs de la V1

Toutes **[mémoire, à vérifier]** dans la documentation officielle avant la PR concernée.

| Fournisseur | Authentification | Jetons | Webhooks / déclencheurs | Débit et reprises | Points délicats |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Google** (Gmail, Agenda, Drive) | OAuth2 code + PKCE (S256), `access_type=offline` et `prompt=consent` pour obtenir un jeton de renouvellement, `include_granted_scopes=true` (autorisation progressive) ; compte de service (JWT RS256, RFC 7523) avec délégation à l'échelle du domaine pour Workspace | Jeton d'accès ≈ 1 h ; jeton de renouvellement durable, **expirant après 7 jours** pour une application en mode « test » ; révocation `oauth2.googleapis.com/revoke` | Agenda et Drive : canaux `watch` (adresse HTTPS, jeton `X-Goog-Channel-Token`, expiration de l'ordre d'une semaine, à renouveler ; message de synchronisation initial) ; Gmail : `users.watch` vers Google Cloud Pub/Sub (renouveler au moins tous les 7 jours ; poussée Pub/Sub authentifiée par un JWT OIDC signé par Google) ; sinon interrogation par `historyId` / `syncToken` | `429` et `403 rateLimitExceeded` / `userRateLimitExceeded`, recul exponentiel | Les scopes Gmail « restreints » demandent une **vérification de l'application** par Google (évaluation de sécurité tierce) avant la publication ; scopes « sensibles » de l'Agenda et de Drive : vérification plus légère |
| **Microsoft Graph** (Outlook, Agenda, OneDrive, Teams) | OAuth2 code + PKCE (plateforme v2.0), `offline_access` ; `client_credentials` pour les permissions d'application (consentement d'un administrateur du locataire) ; locataire `common`, `organizations` ou identifiant de locataire | Jeton d'accès 60 à 90 min ; jeton de renouvellement **renouvelé à chaque usage** (garder le nouveau), durée glissante ≈ 90 jours | *Subscriptions* : poignée de main par `validationToken` (renvoyer le texte en clair sous 10 s), `clientState` comparé à chaque notification, expiration courte selon la ressource (≈ 3 jours pour courrier et agenda), notifications de cycle de vie (`reauthorizationRequired`, `missed`) | `429` avec `Retry-After` ; regroupement `$batch` | Notifications « riches » chiffrées (clé RSA fournie à l'abonnement) : hors V1 |
| **Slack** | OAuth v2 (`oauth.v2.access`), scopes séparés par des **virgules** ; jeton de robot (`xoxb-`) et éventuellement d'utilisateur (`authed_user`) | Jeton de robot sans expiration, **sauf** si la rotation des jetons est activée (jeton 12 h + renouvellement) | Events API : défi `url_verification` à renvoyer ; signature `X-Slack-Signature: v0=` HMAC-SHA256 hexadécimal de `v0:{horodatage}:{corps}` sous le *signing secret*, horodatage à moins de 5 min ; réponse attendue sous 3 s, sinon nouvelles tentatives (`X-Slack-Retry-Num`, `X-Slack-Retry-Reason`) ; une adresse par application, routage par `team_id` | Paliers par méthode (Tier 1 à 4), `429` + `Retry-After` | Une seule adresse d'événements pour toute l'application Slack de l'installation : routage vers la bonne connexion par `team_id` / `api_app_id` |
| **Stripe** | Clé secrète (`sk_live_` / `sk_test_`) ou **clé restreinte** (`rk_`) en `Authorization: Bearer` ; OAuth de Stripe Connect pour agir pour un autre compte | Clés sans expiration ; rotation par le tableau de bord | Signature `Stripe-Signature: t=…,v1=…` : HMAC-SHA256 hexadécimal de `{t}.{corps brut}` sous le secret `whsec_…`, tolérance 5 min, plusieurs `v1` pendant une rotation ; points d'arrivée créables par API (le secret n'est rendu qu'à la création) ; identifiant d'événement `evt_…` pour la déduplication | En-tête `Idempotency-Key` sur les `POST` (rejeu sûr, 24 h) ; `429` ; pagination `starting_after` / `has_more` | Un mode test et un mode réel distincts : deux connexions |
| **HTTP générique** | Aucune, clé d'API (en-tête ou paramètre), Basic, Bearer, OAuth2 `client_credentials`, OAuth2 code avec adresses saisies | Selon le cas | Webhook entrant générique : adresse opaque + signature HMAC configurable ou secret partagé | Réglages par connexion | **Adresse choisie par une personne** : toute la protection contre la falsification de requêtes côté serveur s'applique |

## 11. Code sortant déjà présent dans Lyxal (lu le 2026-11-30)

| Fichier | Ce qu'il fait | Écart à résorber |
| :--- | :--- | :--- |
| `crates/lyxal_notification/src/outbound.rs` (483 lignes) | `OutboundClient` : appels vers une **adresse choisie par une personne** : HTTPS seul, ni identifiants ni IP littérale dans l'adresse, règle d'hôte (`HostRule::Official` / `AnyPublic` + liste de l'installation), résolution à chaque envoi et **toutes** les adresses vérifiées (`forbidden_ip` : privées, boucle locale, lien local et métadonnées, partagées, multidiffusion, documentation, IPv4 portées par IPv6, Teredo…), connexion **à l'adresse vérifiée** (`resolve_to_addrs`), aucun mandataire, aucune redirection, 10 s, 64 Kio ; `StaticResolver` et `for_local_tests` pour les essais | TLS par `use_rustls_tls()` (feature `rustls-tls` de `reqwest`) : configuration `rustls` **construite hors de `lyxal_crypto`** (règle 10 du §11.3) |
| `crates/lyxal_notification/src/provider/http.rs` | Adresses fixes des API d'e-mail (`ApiEndpoints::production` / `local`), en-têtes marqués sensibles, lecture bornée (`read_bounded`), classement `classify_status` (429 et 5xx temporaires, le reste définitif) | Même TLS ; même code de lecture et de classement recopié dans `sms.rs` et `push.rs` |
| `crates/lyxal_notification/src/provider/push.rs` | Jeton d'accès FCM obtenu par **assertion JWT RS256 d'un compte de service Google** (`fcm_assertion`, `oauth2.googleapis.com/token`), cache des jetons en mémoire, oubli après refus ; jetons APNs ES256 en cache | Mécanisme « compte de service Google » dont le connecteur Google aura aussi besoin |
| `crates/lyxal_notification/src/provider/mod.rs` | Identifiants lus dans `lyxal_secrets` (`SecretsClient::read`, chemin tracé, module consommateur), jamais journalisés, `Debug` masqué ; `ProviderError { class, code, detail }` | Bon modèle, à garder |
| `crates/lyxal_notification/src/webhook.rs` | Retours signés (Mailgun, Resend/Svix, Postmark et Brevo en Basic comparé en temps constant, Twilio HMAC-SHA1, Vonage) par `lyxal_crypto` ; horodatage à moins de 5 min ; 256 Kio | Même famille que les webhooks entrants des connecteurs ; vérifications à garder dans `lyxal_notification` (elles sont propres à ses fournisseurs) |
| `crates/lyxal_infra/src/provider/http.rs` (661 lignes) | Adresse fixe ; TLS par `lyxal_crypto::tls_client_config(WebPki)` et `use_preconfigured_tls` ; pas de redirection ni de mandataire ; 10 s / 30 s / 4 Mio ; seau à jetons par compte (rafale ×2) ; `429` → `Retry-After` (60 s max) sinon recul exponentiel à gigue complète ; lecture reprise sur 5xx, réseau, délai ; **écriture reprise seulement sur `429`**, jamais rejouée après un envoi d'issue inconnue (`outcome_unknown`) ; annulation coopérative ; mesures | Le meilleur des deux pour le transport ; à rendre commun |

Les deux modules ont donc chacun : un client `reqwest` construit à la main, une lecture bornée,
un classement des erreurs, une variante d'adresses de test sur la boucle locale. C'est l'objet de
la brique commune décidée par le CTO (feuille de route du noyau, commit `ce68bee4c`, pas encore
dans la branche de départ de ce plan).

## 12. Licences (faits, sans appréciation)

| Source | Licence constatée | Où |
| :--- | :--- | :--- |
| n8n | *Sustainable Use License* 1.0 ; fichiers `.ee.` sous licence Enterprise | `LICENSE.md` **[source]** |
| Activepieces | MIT, sauf `packages/ee/` et `packages/server/api/src/app/ee/` (Enterprise) | `LICENSE` **[source]** |
| Nango | Elastic License 2.0 | `LICENSE` **[source]** |
| Windmill | AGPLv3 par défaut (dont `backend/`, `frontend/`), Apache 2.0 pour les clients et la spécification OpenFlow / OpenAPI, code propriétaire derrière l'option `enterprise` | `LICENSE` **[source]** |
| Pipedream | *Pipedream Source Available License* 1.0 | `LICENSE` **[source]** |
| Airbyte | Elastic License 2.0 à la racine (licences propres à certains connecteurs non vérifiées) | `LICENSE` **[source]** |
| Kestra | Apache 2.0 | `LICENSE` **[source]** |
| Composio | MIT (SDK) | partie A |
| Apache Camel | Apache 2.0 | **[mémoire]** |

Contrainte du dépôt, indépendante de ce qui précède : un paquet sous licence permissive de Lyxal
ne dépend d'aucun paquet AGPL (`scripts/ci/check_agpl_isolation.py`) ; `lyxal_mail_proto` (AGPL)
n'est donc pas utilisable par `lyxal_connect` pour fabriquer un message MIME (Gmail `send`).

## 13. Essais sur SurrealDB 3.3.4 (binaire `surreal` de la session)

Serveur en mémoire lancé localement, petit serveur HTTP de test sur `127.0.0.1:8765`. Résultats
**[essai]** ; leur usage est discuté au §4 du plan.

| Essai | Constat |
| :--- | :--- |
| `http::get` sans `--allow-net` | Refusé : `Access to network target 'example.com:443' is not allowed` (réseau fermé par défaut) |
| `--allow-funcs memory` (option mal placée) | L'option avale l'argument suivant ; `http::*` refusé : attention à l'ordre des options au démarrage |
| `http::get(url, { Authorization: … })` et `http::post(url, objet, en-têtes)` | Fonctionnent ; corps JSON décodé ; `User-Agent: SurrealDB` ; l'en-tête d'autorisation part en clair dans la requête SurrealQL |
| Réponse `429` avec `Retry-After: 3` | Erreur `429 Too Many Requests` **sans code exploitable, sans en-têtes ni corps** : `Retry-After` perdu |
| Redirection `302` vers une cible non autorisée | Refusée (`error following redirect for url (http://127.0.0.1:8765/redir)`) : la cible est contrôlée, mais **l'adresse complète apparaît dans le message d'erreur** |
| Nom autorisé (`--allow-net=localhost:8765`) qui se résout vers une adresse refusée (`--deny-net=127.0.0.1`) | Refusé (`127.0.0.1/32`) : l'adresse résolue est contrôlée |
| Réponse lente (8 s) | Attendue jusqu'au bout ; aucun délai par appel (troisième argument refusé : « Expected 1 to 2 arguments ») ; seul le délai global de requête borne l'attente |
| Réponse de 20 Mio sans type de contenu | Rendue `NONE` **sans erreur** |
| `http::head` | `501` du serveur d'essai (rien de plus appris) |
| `DEFINE API "/hook/:org" FOR post …` puis `POST /api/t/t/hook/acme` sans authentification | Accepté par défaut (`PERMISSIONS FULL`) ; corps brut disponible en `bytes`, en-têtes et paramètres de chemin lisibles ; écriture en base possible ; la réponse doit être une chaîne ou des octets ; `GET` → `404` |
| `crypto::sha256` | Présent ; **`crypto::hmac::sha256` absent** (erreur d'analyse) : aucune vérification HMAC en SurrealQL natif |
| `DEFINE EVENT … ASYNC RETRY 2 MAXDEPTH 1` | Accepté et exécuté |
| `DEFINE TABLE … CHANGEFEED 1h` puis `SHOW CHANGES FOR TABLE … SINCE 0` | Fonctionne ; chaque changement porte un `versionstamp` |
| Index `FULLTEXT ANALYZER … snowball(french) BM25` | Fonctionne (« courriel » trouve « courriels ») |
| Index `HNSW DIMENSION 3 DIST COSINE` et `<|1,40|>` | Fonctionne |
| `DEFINE TABLE … TYPE RELATION IN … OUT …` | Accepté (son usage demande la validation du CTO dans ce dépôt) |
| Utilisateur d'accès `RECORD` sur une table `PERMISSIONS … WHERE org = $auth.org` avec un champ `PERMISSIONS FOR select NONE` | Ne voit que la ligne de son organisation, **sans** le champ caché ; `WHERE champ_caché = "…"` ne trouve rien (pas de fuite par le filtre) ; `UPDATE` d'une ligne d'une autre organisation : `[]` sans erreur (écriture filtrée silencieuse, §11.4 des règles) |

Non essayé : requêtes `LIVE` (usage déjà en place dans `lyxal_notification` et l'hôte :
`apps/lyxal-server/src/modules/notification_feed.rs`), coût d'écriture sous charge, rétention réelle
des flux de changements, `DEFINE API` derrière un mandataire, `http::*` en HTTPS.

## 14. Sources consultées

* Code : `n8n-io/n8n` `packages/workflow/src/interfaces.ts` ; `activepieces/activepieces`
  `packages/pieces/framework/src/lib/property/authentication/oauth2-prop.ts`,
  `packages/pieces/framework/src/lib/trigger/trigger.ts` ; `NangoHQ/nango`
  `packages/providers/providers.yaml` ; fichiers `LICENSE` des dépôts du §12 (tous lus sur
  `raw.githubusercontent.com` le 2026-11-30).
* Recherche web : [credentials files (n8n)](https://docs.n8n.io/integrations/creating-nodes/build/reference/credentials-files),
  [declarative style parameters (n8n)](https://docs.n8n.io/integrations/creating-nodes/build/reference/node-base-files/declarative-style-parameters),
  [Authentication in Declarative nodes (forum n8n)](https://community.n8n.io/t/authentication-in-declarative-nodes/23764),
  [Custom node issue (forum n8n)](https://community.n8n.io/t/custom-node-issue/130783),
  [Unable to sign without access token (forum n8n)](https://community.n8n.io/t/unable-to-sign-without-access-token/20956)
  (résultats de recherche ; pages non ouvertes).
* Dépôt Lyxal : fichiers du §11, `crates/lyxal_secrets/README.md`, `crates/lyxal_auth/README.md`,
  `crates/lyxal_core/functions/`, `apps/lyxal-server/src/http/`, plan de `lyxal_infra`
  (`git show 2b24a47b7~1:crates/lyxal_infra/implementation_plan.md`).

---

## Partie C — SurrealDB peut-il faire lui-même les appels sortants ? (2026-11-30)

Étude demandée par le CTO avant la validation du plan : au lieu de faire les appels en Rust,
étendre SurrealDB pour que les connecteurs s'écrivent en `.surql` et se changent à chaud.
Marqueurs : **[essai]** constaté sur le binaire `surreal` 3.3.4 ; **[source]** lu dans le code des
crates `surrealdb-core` 3.3.5 et 4.0.1, `surrealism-runtime` 0.6.5, `surrealism` 0.6.5 ;
**[web]** documentation de SurrealDB ou crates.io ; **[mémoire]** connaissance générale non
vérifiée ici. Conclusion reprise par le plan : décision **L27** (modèle hybride), **L15**
confirmée.

## 15. Résultat en une table

| Piste | Verdict | Raison principale |
| :--- | :--- | :--- |
| **Modules Surrealism** (extensions WASM) | **Écartée** | Expérimental en 3.3 et encore en 4.0.1 ; écrit en Rust compilé en WASM, donc à recompiler (pas du `.surql`) ; réseau limité à du TCP brut vers des adresses figées au chargement, sans DNS ; ni HTTP ni TLS fournis, et `lyxal_crypto` ne compile pas pour la cible ; absent du SDK embarqué de nos essais |
| **Fork de SurrealDB** pour réparer `http::*` | **Écartée** | Statut, en-têtes et délai : petit travail ; mais secrets résolus à l'appel et listes d'adresses par espace de noms touchent le cœur du moteur et mettraient des clés dans la base ; versions toutes les 1 à 3 semaines à suivre, 4.0 en route, SDK embarqué à forker aussi |
| **Appel dans une transaction** (toute variante où SurrealDB appelle) | **Bloquant** | Une transaction annulée ne défait pas l'appel ; une transaction rejouée après un conflit le renvoie |
| **Définitions JSON du plan d'origine** | Bonne base, à compléter | Données exécutées par Rust ; mais installées comme seeds, donc pas modifiables à chaud |
| **Hybride** | **Retenue** | SurrealQL décrit chaque appel par deux fonctions pures, remplaçables à chaud ; Rust fait le transport |

Licences (constat, sans appréciation) : serveur SurrealDB, `surrealdb-core`, SDK `surrealdb` et
crates Surrealism sous **Business Source License 1.1** (usage comme « Database Service » exclu par
l'« Additional Use Grant », passage en Apache-2.0 le 1er janvier 2030 pour la 3.x) **[source]**
(fichiers `LICENSE` des crates).

## 16. Modules Surrealism

| Point | Constat |
| :--- | :--- |
| Nature | Extension WebAssembly écrite en **Rust** avec la crate `surrealism` (0.6.x pour SurrealDB 3.3, 0.7.1 pour la 4.0), compilée en `wasm32-wasip2` par `surreal module build`, archive `.surli` ; moteur wasmtime 48 **[essai]** **[source]** ; seul Rust est pris en charge **[source]** |
| Activation | Capacité expérimentale `--allow-experimental=surrealism,files` ; `--allow-all` ne suffit pas **[essai]** ; dossier d'un bucket local autorisé par `SURREAL_BUCKET_FOLDER_ALLOWLIST` **[essai]** ; feature Cargo `surrealism` de `surrealdb-core` **[source]** ; `surreal validate` refuse `DEFINE MODULE` (capacité non activée par l'outil) **[essai]** |
| Stabilité | Expérimental en 3.3.x et en 4.0.1 (même garde `ExperimentalTarget::Surrealism`) **[source]** ; « experimental functionality under active development » **[web]** ; en 3.3.4, `DEFINE MODULE mod::x FROM f"bucket:/x.surli" UNSIGNED;` (`UNSIGNED` obligatoire) **[essai]** ; en 4.0, `DEFINE EXTENSION` avec `DIGEST`, `SIGNER`, `CAPABILITIES`, `BINDINGS`, définitions anciennes à réinstaller **[source]** |
| SDK embarqué | `surrealdb` et `surrealdb-engine-local` 3.3.5 n'ont pas de feature `surrealism` : nos essais Rust en mémoire ne chargeraient pas de module **[source]** |
| Réseau | TCP brut (WASI sockets) vers une cible d'`allow_net` : la réponse entière est visible (statut, `Retry-After`, corps) **[essai]** ; cible non déclarée refusée **[essai]** ; pas d'UDP ni d'écoute **[source]** ; `allow_net` doit être inclus dans l'autorisation réseau du serveur, donc réseau sortant du serveur ouvert **[source]** |
| DNS | Aucun dans le module **[essai]** ; noms d'`allow_net` résolus une seule fois, au chargement **[source]** : inutilisable pour Google, Microsoft ou Slack |
| HTTP et TLS | Pas de `wasi:http` **[source]** : HTTP et TLS à compiler dans le module ; `lyxal_crypto` ne compile pas pour `wasm32-wasip2` (`aws-lc-sys` sans cible WASI) **[essai]** ; `http::*` appelé depuis le module garde ses défauts (429 sans en-têtes) **[essai]** |
| Requêtes | `sql()` dans la transaction de l'appelant : voit les lignes non validées, écritures annulées avec elle **[essai]** ; session de l'appelant **[essai]** ; `allow_arbitrary_queries` requis **[source]** |
| Bornes | Délai par module (`max_execution_time`) : arrêt d'une boucle après 3 s **[essai]** ; lecture réseau bornée par le délai que le module fixe lui-même **[essai]** ; plafonds de mémoire par module et par serveur, aucun par défaut **[source]** |
| Isolation | Cache et mémoire par espace de noms et base ; stockage clé-valeur propre au module, volatil **[source]** ; aucune vérification de signature en 3.3 **[source]** |

## 17. Fork de SurrealDB

* Code concerné : `surrealdb-core/src/fnc/http.rs` (142 lignes), `src/fnc/util/http/mod.rs`
  (149 lignes : `error_for_status()` transforme tout code ≥ 400 en texte ; corps lu seulement si
  JSON ou texte, sinon `NONE`), `src/http/mod.rs` (154 lignes : filtre DNS, redirections
  revérifiées), `src/http/config.rs` (10 redirections, connexion 30 s) **[source]**.
* Nuance au plan d'origine : `SELECT * FROM http::get(…) TIMEOUT 1s` s'arrête bien après 1 s
  **[essai]** ; c'est un délai d'instruction, pas d'appel, et l'erreur ne dit pas que le réseau a
  expiré.
* Ampleur estimée : statut et en-têtes (nouvelle fonction rendant `{ status, headers, body }`),
  délai par appel, taille maximale : **petit** (200 à 400 lignes) ; secrets résolus à l'appel
  (clés maîtresses dans le processus SurrealDB, contraire au §11.3 des règles) et listes d'adresses
  par espace de noms (nouvelle définition stockée, parseur, catalogue, export) : **gros**,
  plusieurs milliers de lignes au jugé.
* Entretien : versions 3.0.0 (17 février 2026), 3.1.0 (26 mai), 3.2.0 (2 juillet), 3.3.0
  (24 septembre), 3.3.1 à 3.3.4 (7 au 13 octobre), 4.0.0 (3 novembre), 4.0.1 (9 novembre)
  **[web]** ; passage à la 4.0 reporté par le dépôt (`docs/14-roadmap/SURREALDB_4.md`) ; le SDK
  embarqué (`kv-mem`) compile `surrealdb-core`, donc `[patch.crates-io]` sur une dizaine de crates
  et binaire serveur à construire nous-mêmes **[source]**.

## 18. Le problème de fond : un appel dans une transaction

1. **Annulation sans effet sur l'appel** : une fonction crée une ligne, appelle un serveur local,
   lève une erreur ; la ligne disparaît, **le serveur a reçu la requête** **[essai]**.
2. **Rejeu en cas de conflit** : Lyxal rejoue les transactions en conflit (`is_transient_conflict`
   dans `lyxal_event`, `lyxal_notification`, `lyxal_storage`, `lyxal_runtime`) **[source]** ; un
   appel dans la transaction part une fois par essai.
3. **Transactions longues** : un appel de 2 à 30 s garde la transaction ouverte ; plus de conflits
   avec un moteur optimiste, verrous tenus avec un moteur pessimiste **[mémoire]**.
4. **Pas de reprise propre** : attendre un `Retry-After` de 42 s n'a pas de sens dans une
   transaction ; il faut une file et un échéancier.
5. **Bon schéma** : préparer (transaction courte), appeler (hors transaction), enregistrer le
   résultat (transaction courte) : c'est celui du plan.

Ce point vaut pour `http::*` d'origine, `http::*` forké et module WASM.

## 19. Le modèle hybride retenu

| Critère | Plan d'origine (JSON) | Surrealism | Fork | **Hybride** |
| :--- | :--- | :--- | :--- | :--- |
| Écrit en `.surql` | Non | Non | Oui | **Oui** |
| Modifiable à chaud, sans recompiler | Non (seed par release) | Non | Oui | **Oui** |
| Appel hors transaction | Oui | Non | Non | **Oui** |
| Secrets jamais en SurrealQL | Oui | Non | Seulement avec un gros travail | **Oui** |
| SSRF, TLS `lyxal_crypto`, `Retry-After`, délais, taille | Oui | Non | En partie | **Oui** |
| Stable en 3.3.4 et en 4.0 | Oui | Non | Fork à suivre | **Oui** |
| SDK embarqué des essais | Oui | Non | Fork requis | **Oui** |
| Puissance d'expression | Faible (emplacements) | Totale | Totale | **Grande** (SurrealQL, `lyxal_core`) |

* Chaque opération : une fonction pure qui construit la requête (méthode, chemin, paramètres,
  en-têtes, corps, nom du moyen d'authentification, jamais de secret) et une qui transforme
  `{ status, headers, body }` en `fn::result_ok` / `fn::error_result`. Remplacement à chaud par
  `DEFINE FUNCTION OVERWRITE`.
* Rust garde le transport : contrôle de la description, secret lu dans `lyxal_secrets`, envoi par
  `lyxal_outbound` (TLS `lyxal_crypto`, SSRF, délai, taille, `Retry-After`, reprises), et les
  mécanismes à état ou cryptographiques (signatures de webhooks, OAuth, abonnements).
* Faisabilité **[essai]** : une fonction `fn::slack_chat_post_message_request` rend la requête
  attendue (corps nettoyé par `string::trim`, `auth.scheme = "bearer"`, sans secret), appelée par
  un utilisateur de base au rôle **VIEWER**.
* Garde-fous constatés **[essai]** : sous VIEWER, une fonction qui fait `CREATE` **n'écrit aucune
  ligne**, mais l'échec est **silencieux** (la fonction annonce « wrote ») et **la table est
  définie** au passage ; d'où le mode strict ou les tables déclarées (plan, §7.5). En 3.3.4, les
  instructions d'un bloc `BEGIN … CANCEL` **ne sont pas exécutées du tout** : une transaction
  toujours annulée ne sert donc pas de garde-fou.
* Limite : un aller-retour SurrealDB de plus par fonction appelée (requête, réponse), **non
  mesuré** ; le plan le compte et le mesure en PR 3 (§4 du plan).

## 20. Vérifié, non vérifié, sources

**Vérifié par essai (3.3.4)** : activation de Surrealism par `--allow-experimental` et non par
`--allow-all` ; syntaxe `FROM … UNSIGNED` ; refus par `surreal validate` ; module compilé et
chargé depuis un bucket ; TCP brut avec `Retry-After` lisible ; cible non permise refusée ; pas de
DNS ; `http::*` depuis un module avec ses défauts ; module dans la transaction de l'appelant ;
**appel extérieur fait malgré l'annulation** ; délais du module et de son socket ; `TIMEOUT`
d'instruction sur `http::get` ; `lyxal_crypto` non compilable en `wasm32-wasip2` ; fonction de
requête sous VIEWER ; écriture sous VIEWER silencieuse avec table définie ; `BEGIN … CANCEL` sans
exécution.

**Lu dans le code source** : capacité expérimentale et feature Cargo ; toujours expérimental en
4.0.1 ; `DEFINE EXTENSION` en 4.0 ; wasmtime 48 et WASI Preview 2 sans `wasi:http` ; résolution
d'`allow_net` au chargement ; plafonds ; isolation ; stockage volatil ; pas de signature en 3.3 ;
implémentation de `http::*` ; pas de feature `surrealism` dans le SDK embarqué ; rejeu des
transactions dans les stores de Lyxal ; licences BSL 1.1.

**Non vérifié** : verrous et conflits d'un appel long sur TiKV ou SurrealKV **[mémoire]** ;
compilation d'`aws-lc-sys` en WASI avec `wasi-sdk` (probablement non) ; lecture réseau sans délai
bloquée chez l'hôte ; chiffrage du fork (estimation) ; coût mesuré de l'aller-retour en plus ;
lecture de toutes les tables par un utilisateur VIEWER sans permissions de table **[mémoire]** ;
mode strict de 3.3.4 (à essayer en PR 1).

**Repères dans le code source** (crates téléchargées) : `surrealdb-core-3.3.5/src/surrealism/`
(`host.rs`, `config.rs`, `cache.rs`) ; `surrealism-runtime-0.6.5/src/{wasi_context,net_allow,epoch,controller}.rs` ;
`surrealism-0.6.5/wit/surrealism.wit` (imports de l'hôte : `sql`, `run`, `kv-*`) ;
`surrealdb-core-3.3.5/src/fnc/http.rs`, `src/fnc/util/http/mod.rs`, `src/http/{mod,config}.rs` ;
`surrealdb-core-4.0.1/src/surrealism/` ; `surrealdb-rpc-3.3.5/src/capabilities/mod.rs`
(`ExperimentalTarget { Files, Surrealism, Gql, KvExport }`).

**Sources** :
[surrealdb-core (crates.io, versions)](https://crates.io/crates/surrealdb-core/versions),
[surrealdb (crates.io, versions)](https://crates.io/crates/surrealdb/versions),
[surrealism (crates.io)](https://crates.io/crates/surrealism),
[surrealism-runtime (crates.io)](https://crates.io/crates/surrealism-runtime),
[dépôt surrealdb/surrealdb (GitHub)](https://github.com/surrealdb/surrealdb).
Effets de bord de l'étude : rien de modifié dans le dépôt ; cible `wasm32-wasip2` ajoutée à la
chaîne Rust de la session ; fichiers d'essai dans une zone de travail jetable.
