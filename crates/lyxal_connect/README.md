# `lyxal_connect` — connecteurs vers les services extérieurs

Module du noyau technique de Lyxal OS (SurrealQL et Rust, licence `MIT OR Apache-2.0`) qui tient
**l'état** des liaisons entre Lyxal et les services extérieurs : catalogue de connecteurs écrits
en SurrealQL et publiables à chaud, applications OAuth, connexions par organisation, parcours
d'autorisation, réservation du renouvellement des jetons, points d'arrivée des webhooks et boîte
d'arrivée, journal chaîné. Le transport HTTP est fait par
[`lyxal_outbound`](../lyxal_outbound/README.md) ; les secrets sont dans
[`lyxal_secrets`](../lyxal_secrets/README.md), jamais dans une table de ce module (jetons OAuth de
sorte `managed_token`).

Plan validé : [`implementation_plan.md`](implementation_plan.md) (décisions L1 à L32). Ce document
décrit ce qui existe après la **PR 2** ; la suite est dans [`ROADMAP.md`](ROADMAP.md). Écrire ou
publier un connecteur : [`CONNECTORS.md`](CONNECTORS.md).

## Ce qui existe

| Partie | Contenu |
| :--- | :--- |
| SurrealQL (`schema/`, `functions/`, `events/`, `error/`, `seeds/`) | Tables, fonctions publiques `fn::connect_*`, événements `connect.*`, 39 codes `CONNECT_*` (`fr`, `en`), 12 permissions `connect.*`, libellés `lyxal_i18n` de l'espace `connect` |
| Connecteurs (`connectors/`) | `test_echo.surql` : connecteur d'essai (fonctions pures, hôte `echo.lyxal.test`, jamais appelé chez un vrai service, installé par les essais seulement) |
| Rust (`src/`) | `ConnectStore`, `ConnectorChecker`, `DefinitionInstaller`, `ConnectorRunner`, `RequestDescription`, `Schemes`, `OAuthFlow`, `TokenSource`, `Connections`, `RefreshHandler`, `ConnectHealthCheck`, `ConnectModule`, binaire `lyxal-connect-check` |
| CI | `scripts/ci/check_connectors.py` ; banc SurrealQL `tests/**/*.test.surql` ; essais Rust `tests/it/` |

Hébergé par `lyxal-server` (`apps/lyxal-server/src/modules/connect.rs`, routes
`apps/lyxal-server/src/http/connect.rs`, section `[connect]`) : parcours OAuth, connexions par
clé, révocation, suppression, tâches `connect.refresh` et `connect.purge`, sonde. L'exécution des
opérations (et l'opération d'essai qui active une connexion par clé) arrive avec la PR 3.

### Tables (toutes `TYPE NORMAL SCHEMAFULL`, sans secret)

| Table | Rôle |
| :--- | :--- |
| `connect_settings` | Réglages de l'installation (`connect_settings:installation`), surchargés par organisation : connecteurs permis et désactivés, hôtes du connecteur HTTP générique, taille d'un webhook, conservation de la boîte d'arrivée, marge et abandon du renouvellement, qui crée une connexion |
| `connect_definition` | Une ligne `[connecteur, version]` par version publiée : empreinte SHA-256 du texte, texte complet (lisible par `connect.installation.manage` seulement), fonctions définies, données rendues par la fonction de données, origine (`release`, `publication`), auteur, état (`in_service`, `superseded`) ; une seule version en service par majeure (`service_key` unique) |
| `connect_publication` | Jeton d'une installation (60 s, usage unique) |
| `connect_app` | Applications OAuth de l'installation ou d'une organisation : identifiant du client, chemin du secret client |
| `connect_connection` | Connexions : organisation, connecteur et majeure, moyen d'authentification, application, propriétaire, visibilité (`private`, `organization`, `roles`), compte extérieur (unique par organisation et connecteur), portées, chemin du secret, état, santé et réservation du renouvellement |
| `connect_oauth_session` | Parcours d'autorisation (10 min, usage unique) ; empreinte du `state`, vérificateur PKCE et empreinte du témoin de navigateur illisibles (`FOR select NONE`) |
| `connect_webhook` | Points d'arrivée : empreinte de la clé de l'adresse (illisible), schéma de vérification, chemin du secret de signature, abonnement chez le fournisseur, abonné |
| `connect_inbox` | Messages reçus et vérifiés, une fois chacun (`[point d'arrivée, identifiant chez le fournisseur]` unique), corps gardé 7 jours |
| `connect_audit`, `connect_audit_head` | Journal chaîné par portée (`fn::security_audit_entry`) |

### Fonctions publiques

| Domaine | Fonctions |
| :--- | :--- |
| Réglages | `connect_settings_get`, `_set` |
| Catalogue | `connect_definition_list`, `_get`, `_operation_get`, `_enable`, `_disable`, `_versions`, `_source_get` |
| Publication | `connect_definition_publish_begin`, `_register` (session système, dans la transaction d'installation), `_publish_fail` |
| Applications | `connect_app_create`, `_update`, `_get`, `_list`, `_disable`, `_delete`, `_resolve` |
| Connexions | `connect_connection_create`, `_activate`, `_get`, `_list`, `_update`, `_revoke`, `_delete` (rejouable tant que le secret n'est pas détruit), `_secret_destroy` (session système), `_test_record`, `_usable_list` |
| Autorisation | `connect_oauth_begin`, `_consume`, `_complete`, `_fail` |
| Exécution | `connect_operation_prepare`, `connect_usage_touch` |
| Renouvellement | `connect_refresh_claim`, `_extend`, `_complete` (écrit le nouveau jeton ; session système), `_fail`, `_due` |
| Webhooks | `connect_webhook_create`, `_get`, `_list`, `_delete`, `_resolve`, `_renew_due`, `_renewed` ; `connect_inbox_record`, `_list`, `_get`, `_ack` |
| Journal, maintenance | `connect_audit_list`, `_verify` ; `connect_purge_due` |
| Appui de l'hôte | `connect_definition_auth` (moyen d'authentification de la version en service : adresses d'autorisation, de jeton et de révocation, PKCE, séparateur des portées, authentification du client, champs du compte ; session système ou `connect.worker`), `connect_connection_remote_revoke_record` (issue d'une révocation chez le fournisseur au journal ; session système), `connect_health` (résumé de la sonde, des nombres seulement ; session système ou `connect.worker`) |

Toutes : `$params: object` unique, entrées contrôlées par le moteur de `lyxal_core`
(`fn::validation_object_execute`, ou `fn::validation_fields_execute` pour les fonctions appelées à
chaque appel ou réception), retour `fn::result_ok` / `fn::error_result`, `COMMENT`, écriture
principale vérifiée (`CONNECT_WRITE_FORBIDDEN`). Les identifiants passent en texte `table:clé`.
Les fonctions `fn::connect_op_*` des connecteurs ne sont pas publiques : seul `ConnectorRunner`
les appelle.

### Droits (`seeds/connect_auth.surql`)

`organization_admin` reçoit les permissions d'organisation (`connect.catalog.read`,
`.connection.read`, `.connection.create`, `.connection.use`, `.connection.manage`, `.app.manage`,
`.webhook.manage`, `.audit.read`, `.settings.manage`) ; `organization_member` la lecture du
catalogue ; `platform_admin` `connect.installation.manage`. `connect.definition.publish` (publier
à chaud, avec l'assurance la plus haute et récente) et `connect.worker` (compte de service) ne
sont attribuées à aucun rôle. Le connecteur HTTP générique (`http`) ne se connecte qu'avec
`connect.connection.manage`.

Droits, appelant et rôles lus par les seuls contrats publics de `lyxal_auth`
(`fn::auth_has_permission`, `fn::auth_session_valid`, `fn::auth_context`,
`fn::auth_identity_permissions`, `fn::auth_assurance_check`, `fn::auth_organization_member_roles`
pour une connexion partagée avec des rôles) : aucune lecture de ses tables ni de `$auth`.

### Événements (`fn::event_publish` vérifié)

`connect.definition.published` ; `connect.app.created`, `.updated`, `.disabled` ;
`connect.connection.created`, `.activated`, `.updated`, `.reauth_required`, `.error`,
`.refresh_failed`, `.revoked`, `.deleted` ; `connect.webhook.created`, `.expired`, `.deleted`,
`.received`. Charges : identifiants, connecteur, état et codes ; jamais de jeton, de corps, de
compte extérieur ni de libellé. Le corps d'un message reçu se lit par `fn::connect_inbox_get`, avec
les droits du consommateur.

## Connecteurs : installation et publication

Un connecteur est un fichier `connectors/<id>.surql` de fonctions SurrealQL **pures**
(`fn::connect_op_<id>_v<majeure>_*`) : une fonction de données, deux par opération (requête et
réponse). Le format est décrit dans [`CONNECTORS.md`](CONNECTORS.md). Les fichiers ne sont pas
dans `[resources]` du manifeste : ils sont embarqués par le crate et installés par
`DefinitionInstaller`, seul chemin pour la release (hook `install` de `ConnectModule`,
`RELEASE_CONNECTORS`, vide en PR 1) et pour la publication à chaud :

1. `ConnectorChecker` contrôle le texte sur liste blanche ; empreinte SHA-256 (`lyxal_crypto`) ;
2. `fn::connect_definition_publish_begin` (session de l'appelant pour une publication : droit
   propre et `fn::auth_assurance_check({ min_aal: "highest_available", fresh: true })` ; session
   système pour une release) rend l'action : `install`, `unchanged` (rejeu), `keep_newer`
   (version plus récente publiée à chaud, gardée), ou refuse (`CONNECT_DEFINITION_VERSION_NOT_NEWER`,
   `CONNECT_DEFINITION_CHECKSUM_MISMATCH`) ;
3. une seule transaction de la session système : `DEFINE FUNCTION OVERWRITE` du fichier,
   `REMOVE FUNCTION` des fonctions de la version précédente absentes de la nouvelle, appel de la
   fonction de données, `fn::connect_definition_register` (données contrôlées contre le format et
   les schémas spéciaux du binaire, ancienne version `superseded`, journal, événement) ; un refus
   lève une erreur et annule tout, les fonctions précédentes restent en place ;
4. un refus est journalisé par `fn::connect_definition_publish_fail` (règle et ligne, jamais le
   texte).

La route `POST /api/v1/connect/definitions` arrive avec la PR 3.

## Autorisation, jetons et connexions (PR 2)

**Parcours OAuth** (`OAuthFlow`, plan §8.2, décision L13), pour les routes de l'hôte :

1. `start` (session de l'utilisateur) : `state` (256 bits), vérificateur PKCE et témoin de
   navigateur tirés par `OsRng` (`lyxal_outbound`) ; `fn::connect_oauth_begin` range les
   empreintes SHA-256 (`lyxal_crypto`) du `state` et du témoin et le vérificateur ; l'adresse du
   fournisseur est fabriquée par `lyxal_outbound` (PKCE `S256` sauf `pkce: "none"`, séparateur des
   portées et paramètres propres déclarés par la définition) ; l'hôte pose le témoin dans le
   cookie `__Host-lyxal_connect_oauth`.
2. `callback` (sans session) : `fn::connect_oauth_consume` (usage unique, 10 minutes, témoin
   identique) ; `iss` comparé à l'émetteur déclaré (`issuer`) s'il est renvoyé ; secret client lu
   dans `lyxal_secrets` (`{ client_secret }`) ; échange du code par `lyxal_outbound` à l'adresse
   fixe `token_url` de la définition (`client_secret_basic` par défaut, `client_secret_post` si
   déclaré) ; compte extérieur lu aux pointeurs JSON `token_fields.account_id` et
   `.account_label` de la réponse du point de jeton (sans les jetons) ; pour une réautorisation,
   **même compte vérifié avant d'écrire** (`CONNECT_OAUTH_ACCOUNT_MISMATCH`) ; jetons rangés
   (`{ access_token, refresh_token, token_type, expires_at, scope }`) dans une fiche
   `managed_token` au chemin `connect/connections/<clé>/credentials` ; `fn::connect_oauth_complete`
   (portées réellement accordées). Tout échec conclut le parcours par `fn::connect_oauth_fail`
   (journalisé, code seulement) ; une nouvelle connexion refusée (compte déjà relié) voit ses
   jetons purgés. Lire le compte par une opération `whoami` arrive avec l'exécution (PR 3).

**Jetons** (`TokenSource`, plan §8.3, décision L12) : jeton servi seulement pour une connexion
active ou en erreur de renouvellement (état contrôlé avant le cache et le coffre-fort ; à
réautoriser : `CONNECT_REAUTH_REQUIRED` ; en attente, révoquée ou supprimée :
`CONNECT_CONNECTION_STATE_INVALID` ; cache vidé) ; jeton d'accès gardé en mémoire par nœud,
clé `(connexion, version du secret)`, jusqu'à l'échéance moins la marge (5 min) ; à moins de la
marge, renouvelé d'abord. Renouvellement sous réservation à génération (`fn::connect_refresh_claim`,
30 s), **prolongée toutes les 10 s pendant l'échange** (`fn::connect_refresh_extend`, gardé par la
génération) : les reprises de `lyxal_outbound` sur `429` et `Retry-After` (jusqu'à 60 s) ne la
laissent pas échoir ; réservation perdue : échange abandonné. Une réservation tenue (ou prise au
même instant : conflit de transaction) fait attendre l'issue de l'autre nœud, comparée à l'état lu
avant la tentative, sans second appel au fournisseur. La nouvelle valeur est scellée par
`lyxal_secrets` (`SecretsClient::seal_managed_token`) puis écrite par
`fn::connect_refresh_complete` **dans la transaction qui vérifie la réservation** (contrat public
`fn::secrets_version_add`, numéro de version attendu) : un nœud qui a perdu sa réservation, ou un
écrivain en retard sur une valeur plus récente, n'écrit rien (`CONNECT_REFRESH_FENCED`,
`CONNECT_SECRET_UNAVAILABLE` de cause `SECRETS_VERSION_CONFLICT`). `invalid_grant`, ou jeton de
renouvellement changé chez le fournisseur mais non rangé → `reauth_required` ; autre échec compté
(`fn::connect_refresh_fail`, abandon après `refresh_failure_days`). `refresh_once` : sans attente
(tâche de fond).

**Connexions** (`Connections`, plan §8.4, §8.6) : connexion par clé, Basic ou Bearer créée au nom
de l'appelant (`pending`), valeur saisie rangée par la session système dans une fiche ordinaire
(`api_key`, `password` ou `token`, journal complet, `lyxal_connect` seul consommateur ; une
écriture en échec retire la connexion) ; révocation au nom de l'appelant puis au mieux chez le
fournisseur (RFC 7009, jeton de renouvellement d'abord, issue au journal) ; suppression :
révocation au mieux (si pas déjà révoquée), puis destruction du secret
(`fn::connect_connection_secret_destroy`, session système) — `managed_token` purgé aussitôt
(point 5 du sous-plan §8.8, validé par le CTO), secret saisi en suppression douce (la protection
contre la purge s'applique ; point ouvert du plan §21) — notée sur la connexion
(`secret_destroyed_at`). Destruction refusée par le coffre-fort : connexion supprimée, secret
marqué restant (`CONNECT_SECRET_UNAVAILABLE`) ; la suppression est rejouable (révocation et
destruction retentées) et `connect.purge` reprend la destruction.

**Tâches** (`tasks`, déclarées par `seeds/connect_tasks.surql`, planifiées par le hook
d'installation) : `connect.refresh` (handler `RefreshHandler`, toutes les 15 minutes : connexions
de `fn::connect_refresh_due`, renouvelées une à une sans attente) ; `connect.purge` (fonction
`fn::connect_purge_due`, toutes les heures : aussi les secrets des connexions supprimées depuis
plus de 15 minutes et restés à détruire, comptés dans `secrets_destroyed` et `secrets_failed`).
Aucun `tokio::spawn`.

**Sonde** (`ConnectHealthCheck`) : résumé `fn::connect_health` illisible → « malade » ; base hors
mode strict (avec le nombre de tables absentes des tables déclarées par les manifestes de l'hôte,
`declared_tables`), connexions abandonnées, renouvellement échu depuis plus d'une heure, messages
reçus en attente depuis plus d'une heure → « dégradé » ; versions publiées à chaud : information.

## Garde-fous et constats sur SurrealDB 3.3.4 (PR 1)

Vérifiés en tête de PR 1 (plan §21), sur le binaire `surreal` 3.3.4 et le moteur embarqué :

| Point | Constat | Décision |
| :--- | :--- | :--- |
| Utilisateur VIEWER | Lit **toutes** les tables sans leurs permissions (ligne et table) ; écrit dans une table dont les permissions le laissent faire ; `fn::auth_session_valid` le prend pour la **session système** (ni `$session.ac` ni `$auth`) | **Écarté** (alternative du plan) : accès d'enregistrement `lyxal_connect_runner` (`TYPE RECORD WITH JWT`, HS256), utilisateur `connect_runner:runner` sans aucun droit ; ses lectures et écritures suivent les permissions, il n'est jamais la session système. Exception : la ligne en service de `connect_definition` (empreinte lue dans l'instruction de l'appel) |
| Écriture sous l'identité sans droits | Refusée en silence (la fonction continue) ; la table est définie si elle n'existe pas | Écritures interdites par le contrôle du fichier ; essais `tests/connectors/test_echo.test.surql` et `tests/it/runner.rs` |
| Mode strict | `DEFINE DATABASE … STRICT` : toute table non définie est refusée (écriture et lecture). Le banc SurrealQL installait `lyxal_core` en entier (définitions d'erreurs comprises) avant `lyxal_error` ; l'installation du socle par le runtime (`install_foundation`, phase par phase) était déjà dans le bon ordre | **Décision L31, PR 2** : `lyxal_runtime::schema::install_foundation` passe la base en mode strict avant toute écriture (hôtes `lyxal-server` et `lyxal-groupware`) ; le banc SurrealQL crée ses bases en mode strict avec le même ordre du socle ; la sonde compare en plus les tables aux tables déclarées hors mode strict |
| `DEFINE FUNCTION` dans une transaction annulée | Défait, comme les `REMOVE FUNCTION` (serveur et moteur embarqué) | Installation en une transaction (essai `refused_publication_keeps_previous_functions`) |
| Analyseur SurrealQL dans le SDK 3.3 | `surrealdb::parse` n'expose que `value` ; l'analyseur d'instructions (`surrealdb-syn`) n'est pas exposé par le SDK | Contrôle par découpage lexical propre (`checker/lexer.rs`) ; syntaxe vérifiée ensuite par la base |
| `TIMEOUT` d'instruction | Un serveur rend l'erreur au client, **mais continue** une boucle pure jusqu'à son terme ; le moteur embarqué ne l'interrompt pas (et un délai `tokio` ne préempte pas un calcul qui ne rend pas la main) | Décision L32 : le contrôle refuse toute boucle (`FOR`, plage non littérale, générateur aux arguments non littéraux, appel récursif, fermeture qui pourrait se recevoir elle-même) ; le calcul d'une fonction est borné par la taille de ses entrées |

Autres garde-fous : contrôle sur liste blanche à la CI, à l'installation et à la publication ;
description de requête contrôlée en Rust (`RequestDescription`, `CONNECT_REQUEST_INVALID`) ;
résultat d'une fonction de réponse limité à `fn::result_ok({ output, next })` ou à un code de la
liste fermée (`CONNECT_CONNECTOR_FAILED` sinon) ; hôte jamais choisi par la fonction ; aucun
secret visible d'elle.

Gardes des champs : les permissions d'une table disent qui écrit une ligne, un `DEFINE EVENT` de
garde dit quels champs. Hors session système (et `connect.worker` pour les connexions, les points
d'arrivée et la boîte d'arrivée), une écriture directe qui sort de ce que font les fonctions
publiques de l'appelant est refusée (`CONNECT_WRITE_FORBIDDEN`) :

| Table | Écriture directe permise |
| :--- | :--- |
| `connect_connection` | Création `pending` sans champ du runtime, propriétaire et auteur = appelant, chemin du secret de la connexion elle-même ; libellé, visibilité, rôles, configuration ; révocation ; suppression. État, portées, compte extérieur, renouvellement, réservation, essais, dernier usage : session système et worker seulement |
| `connect_webhook` | Création active, auteur = appelant, chemin du secret de signature du point lui-même, connexion ou application de la même portée ; ensuite, retrait seulement |
| `connect_inbox` | Prise en compte (`dispatched` ou `failed`, horodatée) |
| `connect_app` | Création au chemin du secret client de l'application elle-même |
| `connect_oauth_session` | Parcours de l'appelant (identité, session), neuf, 10 minutes au plus ; réautorisation d'une connexion dont il est propriétaire, à sa propre clé. Au retour, une clé de nouvelle connexion qui désigne une connexion existante est refusée (`CONNECT_OAUTH_STATE_INVALID`) |
| `connect_publication` | Publication de l'appelant, 60 s au plus, avec l'assurance exigée par `fn::connect_definition_publish_begin` |

`connect_definition`, `connect_audit` et `connect_audit_head` n'acceptent aucune écriture d'un
utilisateur ; `connect_settings` ne porte que des réglages humains.

## Rust

| Élément | Rôle |
| :--- | :--- |
| `ConnectStore` | Un appel typé d'une ligne par fonction publique (`call_fn`) ; modèles dans `src/models/` |
| `ConnectorChecker` | Contrôle d'un fichier de connecteur (règles : `size`, `syntax`, `statement`, `prefix`, `definition`, `keyword`, `function`, `record_literal`, `record_type`, `graph`, `parameter`, `loop`) ; primitives du Core permises : `src/checker/core_allowlist.txt`, comparée aux sources du Core par la CI |
| `DefinitionInstaller` | `install_release(id, texte)`, `publish(&ConnectStore de l'appelant, texte)` → `InstallOutcome` |
| `ConnectorRunner` | `install_access(système, &RunnerKey)` (rejouable), `connect(client, RunnerKey, délai)` (session à part sur la même connexion), `definition`, `request` (description contrôlée), `response` (résultat contrôlé), chacun avec l'empreinte en service |
| `RunnerKey` | Clé HS256 de l'accès (32 caractères `A-Z a-z 0-9 _ -`), `Debug` masqué ; tirée par `OsRng` pour les essais, lue dans la configuration de l'hôte en PR 2 |
| `Schemes` | Schémas spéciaux connus du binaire (authentification, vérification, poignée de main, encodeur, abonnement), remis à l'enregistrement |
| `ConnectModule` | Descripteur conforme au manifeste ; hook `install` des connecteurs embarqués |
| `lyxal-connect-check` | Binaire de la CI : verdict JSON de chaque fichier ; `--core-allowlist` |

| `OAuthFlow` | `start(&session de l'appelant, StartRequest)` → `Started { authorize_url, browser_token, session, expires_at }` ; `callback(CallbackRequest)` → `CallbackOutcome { return_to, result }` ; `CALLBACK_PATH` |
| `TokenSource` | `access_token(connexion)` → `AccessToken` (`Debug` masqué), `refresh` (avec attente d'un autre nœud), `refresh_once` (sans attente), `forget` ; réglages `TokenSettings` (marge, attente, durée et prolongation de la réservation) |
| `Connections` | `create_with_credentials(&session, ConnectionCreateParams, StaticCredentials)`, `revoke`, `delete` |
| `Endpoints` | adresses OAuth déclarées → `FixedUrl` de `lyxal_outbound` (production : HTTPS ; essais : faux service local) |
| `tasks` | `RefreshHandler` (`connect.refresh`), `ensure_schedules` |
| `ConnectHealthCheck` | sonde ; `declared_tables` (tables déclarées par des fichiers SurrealQL) |

Identifiants internes au crate (`credentials.rs`) : sans `Serialize`, `Debug` masqué, valeur
rangée en `SecretBytes` et jetons lus en `SecretString`. Aucun `panic!` hors des essais, aucun
`tokio::spawn` hors des faux serveurs des essais ; appels HTTP par `lyxal_outbound` seulement
(points de jeton et de révocation, adresses fixes des définitions) ; cryptographie par
`lyxal_crypto` seulement (SHA-256, HMAC-SHA256 du jeton de l'exécutant ; PKCE et assertions par
`lyxal_outbound`).

## Essais

* SurrealQL : `python3 -I scripts/ci/test_lyxal_modules.py` — 8 fichiers (dont `tests/hote.test.surql` :
  fonctions d'appui de l'hôte, tâches déclarées), dont
  `tests/connectors/test_echo.test.surql` joué sous l'identité sans droits ; chaque fonction du
  module et du connecteur est appelée. La ligne `-- connecteurs: test_echo` installe le fichier
  du connecteur avec le module.
* Rust : `cargo test -p lyxal_connect` — contrôle des fichiers (refusés un par règle, mots-clés
  cachés acceptés), description de requête, installation rejouable, publication plus récente,
  release plus ancienne gardée, publication refusée qui laisse les fonctions en place, fonctions
  retirées, exécutant sans droits, contrats typés de bout en bout ; contre un faux serveur
  d'autorisation (`tests/it/oauth.rs`) : parcours complet avec PKCE et jetons en
  `managed_token`, témoin absent, `state` rejoué, refus de l'utilisateur, autre compte à la
  réautorisation (secret inchangé), deux renouvellements simultanés (un seul appel au
  fournisseur), `invalid_grant` → `reauth_required`, jeton proche de l'échéance renouvelé avant
  usage, échange long (réservation prolongée, toujours tenue), réservation échue (écriture
  refusée, secret inchangé), connexion révoquée, supprimée ou à réautoriser (jeton jamais servi),
  renouvellement terminé ailleurs constaté sans attente, connexion par jeton, révocation et
  suppression (secret détruit ; destruction en échec rejouée puis reprise par la purge), sonde
  (mode strict, connexion abandonnée).
* Hôte : `apps/lyxal-server/tests/connect_http.rs` (routes, cookie, redirection, base stricte,
  planifications, sonde).
* CI : `python3 -I scripts/ci/check_connectors.py`.
