# Écrire et publier un connecteur

Guide pour la personne qui écrit, relit ou publie un connecteur de `lyxal_connect` : forme d'un
paquet, opérations déclarées, fonctions propres et leur liste blanche, schémas spéciaux, ce que
fait l'exécution, essais, générateur depuis OpenAPI, Swagger, GraphQL, Discovery et Stone et
relecture outillée (§11), tableau de bord du catalogue et suivi des spécifications (§11.1),
catalogue publié et installation, publication à chaud, webhooks (§14) et déclencheurs par
interrogation (§15).

Exemples : le connecteur d'essai [`connectors/test_echo/`](connectors/test_echo/) (toutes les
formes : opérations déclarées, fonctions propres, pagination par curseur, en-tête `Link` et
suite par une autre opération, en-tête JSON, formulaire en plusieurs parties, sortie binaire,
déclencheurs), le connecteur d'essai [`connectors/test_shop/`](connectors/test_shop/) (adresses
paramétrées et opérations GraphQL, dont une mutation à résultat en union), le connecteur d'essai
[`connectors/test_auth/`](connectors/test_auth/) (installation d'application GitHub, clé
composée, signature AWS SigV4, jeton fixe à gabarit d'en-tête, jeton de session), le connecteur d'essai
[`connectors/test_region/`](connectors/test_region/) (choix fermé d'hôtes par région) et les connecteurs du §13 ; leurs essais dans
[`tests/connectors/`](tests/connectors/), [`tests/declarees.test.surql`](tests/declarees.test.surql)
et [`tests/fixtures/recorded/`](tests/fixtures/recorded/).

## 1. Le principe

Un connecteur **décrit** chaque appel, Rust le **fait** (décision L27). Un connecteur ne touche ni
au réseau, ni aux secrets, ni aux tables : il dit comment parler à un service. La forme HTTP
d'une opération est **une donnée** (opération déclarée, décision L33), lue par deux fonctions
pures du module, écrites et essayées une fois pour tout le catalogue ; un connecteur n'écrit de
SurrealQL que pour ses cas particuliers (fonctions propres). Rust contrôle ce que rendent ces
fonctions, applique le secret, envoie la requête par `lyxal_outbound` (adresse contrôlée, TLS de
`lyxal_crypto`, délais, débit, reprises) et rend le résultat avec la version et l'empreinte du
paquet qui l'a produit.

## 2. Le paquet

Un répertoire `connectors/<id>/` par connecteur (décisions L34, L35) :

| Fichier | Rôle |
| :--- | :--- |
| `connector.json` | En-tête : identifiant, version, libellés, hôtes, adresse de base, moyens d'authentification, débit, essai, « qui suis-je », services, déclencheurs (§3) |
| `services/<service>.json` | Opérations d'un service : `{ "operations": [ … ] }` (§4, §5) ; un fichier par service de l'en-tête, rien d'autre |
| `functions/<nom>.surql` | Fonctions propres (cas particuliers et aides, §6), sous la liste blanche (§7) ; facultatif |

* `<id>` : `snake_case`, 64 caractères au plus, égal au nom du répertoire ;
* **un connecteur = un compte chez un fournisseur** (une application OAuth, une connexion, des
  portées progressives) ; ses opérations sont groupées en **services** (Google : `calendar`,
  `drive`, `gmail`…) ;
* **version** : `MAJEURE.MINEURE.CORRECTIF` (`0.y.z` en pré-production) ; une connexion est liée
  à une majeure ; une version publiée n'est jamais modifiée ;
* **empreinte** du paquet : SHA-256 de la liste triée des lignes `<chemin>:<SHA-256 du fichier>` ;
* **limites** (décision L40) : 3 000 opérations, 64 services, 200 déclencheurs, 512 fichiers,
  16 Mio pour le paquet entier, 256 Kio par fichier SurrealQL, 300 lignes par fonction ;
* une opération est désignée par `<id>@<majeure>/<opération>` (`slack@0/chat_post_message`).

**Contrôle du paquet** (`ConnectorPackage::check`, seul endroit de ces règles : CI,
enregistrement, installation, publication) : disposition des fichiers (`layout`), tailles
(`size`), JSON **fermé** (toute clé inconnue est refusée, `json`), cohérence des déclarations
(`declaration` : liaisons, styles de pagination et d'erreur, corps, fonctions propres présentes
et toutes utilisées, identifiants uniques, opérations nommées par l'en-tête existantes, moyens
connus du binaire), fichiers SurrealQL sur liste blanche (§7). Un refus rend la règle, le
fichier et la ligne : `CONNECT_PACKAGE_INVALID` (règle du paquet) ou
`CONNECT_DEFINITION_FORBIDDEN_STATEMENT` (règle d'un fichier SurrealQL). Les règles de valeur
(hôtes déclarés, adresses OAuth, déclencheurs, schémas d'entrée) sont ensuite celles du moteur
de `lyxal_core`, à l'installation.

## 3. L'en-tête (`connector.json`)

| Clé | Forme | Exemple, règles |
| :--- | :--- | :--- |
| `id` | texte | `"test_echo"`, égal au nom du répertoire |
| `version` | `MAJEURE.MINEURE.CORRECTIF` | `"0.1.0"` |
| `labels` | `{ name, description }` | clés `lyxal_i18n` (`connect.<id>.name`), surchargeables par organisation |
| `categories` | liste `snake_case` | `["communication"]` (clés `connect.category.<catégorie>`) |
| `stability`, `maintainers`, `documentation` | `beta` ou `stable` ; noms ; adresse HTTPS | facultatifs |
| `destination` | `declared` (défaut), `user_chosen` ou `none` | `none` : connecteur de réception seule (webhook générique), sans opération, sans `hosts` ni `base_url`, moyen `none` seulement ; `user_chosen` : connecteur HTTP générique ; l'adresse de base est `config.base_url` de la connexion (HTTPS, hôte permis par `http_allowed_hosts` de l'installation et non refusé par `http_denied_hosts`, sinon `CONNECT_DESTINATION_FORBIDDEN`), ni `hosts` ni `base_url` dans l'en-tête |
| `hosts` | `{ exact, suffixes }` | hôtes permis ; obligatoires pour `declared` ; un suffixe vaut pour le nom lui-même et ses sous-noms |
| `base_url` | adresse HTTPS | son hôte est dans `hosts` ; peut porter un chemin (`https://graph.microsoft.com/v1.0`), auquel s'ajoutent les segments de la requête ; gabarit à étiquettes permis (`https://{shop}.myshopify.com/admin`, §3.1), ou à début d'hôte rendu par le point de jeton (`{nom.*}`, §3.1) |
| `address_labels` | `{ <nom>: { source, pointer, pipeline } }`, ou `{ <nom>: { source: "config", hosts, default } }` | étiquettes des gabarits d'adresses (§3.1) : `source` `config`, `app` ou `token` ; `pointer` (source `token` seulement) ; `pipeline` : règles de la valeur au format du Core ; ou `hosts`, choix fermé d'hôtes complets, et `default` facultatif ; chacune utilisée par une adresse |
| `auth` | liste (1 à 10) de moyens | `kind` et `apply` de la liste fermée (§8) ; `authorize_url`, `token_url`, `revoke_url` HTTPS d'un hôte déclaré ; `default_scopes`, `offered_scopes` (portées que l'autorisation peut demander en plus de `default_scopes` et des portées des opérations : celles des exigences alternatives d'une description, ou les permissions plus larges de la table des permissions du fournisseur (`[permissions]` du générateur, Microsoft Graph), qu'aucune opération n'exige ; 500 au plus, écrites par le générateur), `pkce` (`S256` par défaut, ou `none`), `scope_separator`, `token_fields` (pointeurs JSON `account_id` et `account_label` du compte extérieur dans la réponse du point de jeton ; sinon « qui suis-je » du moyen ou du connecteur : un moyen `oauth2_code` d'un connecteur `declared` sans aucune de ces sources est refusé, son autorisation ne pourrait pas se conclure ; en `user_chosen`, le compte est à défaut l'application propre à la connexion), `keep_alive_days` (renouvellement de fond d'un jeton à fenêtre glissante), `client_auth` (`client_secret_basic` par défaut, ou `client_secret_post`), `authorize_params` (paramètres propres de l'adresse d'autorisation, textes), `issuer` (émetteur comparé au paramètre `iss` du retour, RFC 9207), `header` (en-tête de la clé pour `api_key_header`, en minuscules, refusé aux requêtes), `header_config` (connecteur à adresse choisie : champ de la configuration d'une connexion qui choisit le nom de l'en-tête de la clé, `key_header` du connecteur `http`), `param` (paramètre de la clé pour `api_key_query`), `test` et `whoami` (`{ operation }` : essai et « qui suis-je » propres à ce moyen, à la place de ceux de l'en-tête ; une connexion d'application `client_credentials` n'a pas d'utilisateur) ; `oauth2_jwt_bearer` (compte de service) : `token_url` exigé (`CONNECT_OAUTH_URLS_REQUIRED` ; audience de l'assertion), ni `authorize_url` ni `revoke_url` (`CONNECT_OAUTH_URLS_FORBIDDEN`), `default_scopes` ajoutées aux portées choisies par chaque connexion ; `github_app_installation` (installation d'une application GitHub, `apply: "bearer"`) : `token_url` exigé, gabarit dont une étiquette `config` désigne l'installation (`https://api.github.com/app/installations/{installation_id}/access_tokens`), ni `authorize_url`, ni `revoke_url`, ni `default_scopes` ni `offered_scopes`, jamais à adresse choisie ; `composite_key` (clé en plusieurs parties, `apply: "composite_key"`) : `parts` (2 à 4 noms `snake_case`, chacun utilisé) et `headers` (1 à 4 `{ name, template }` : nom en minuscules, ni réservé ni AWS sauf `authorization`, gabarit de 256 octets au plus dont les étiquettes `{partie}` sont des parties déclarées) ; `aws_sigv4` (signature AWS Signature Version 4, `apply: "aws_sigv4"`) : `service` (`[a-z0-9-]`, 64 au plus ; `s3` : empreinte du corps en en-tête et chemin encodé une fois) et `region` (littérale, ou `{étiquette}` d'une étiquette `config` ou `app`) ; aucun point OAuth pour ces deux moyens (`CONNECT_OAUTH_URLS_FORBIDDEN`) ; `token_template` (gabarit de l'en-tête `authorization` d'un moyen appliqué en `bearer` : 256 octets au plus, exactement une étiquette `{token}` ; absent : `Bearer {token}` ; Alma : `Alma-Auth {token}`) ; `session` (jeton de session obtenu par un appel de connexion, §8.1 ; `apply: "bearer"`, ou `api_key_header` avec `header`) : `parts`, `login` exigé (`CONNECT_OAUTH_URLS_REQUIRED`), `logout` facultatif, ni point OAuth ni portée (`CONNECT_OAUTH_URLS_FORBIDDEN`), jamais à adresse choisie (`CONNECT_AUTH_MODE_UNSUPPORTED`) ; en-têtes secrets joints à un jeton (§8.2) : `parts` et `headers` d'un moyen `oauth2_client_credentials` ou `session`, posés en plus du jeton ; `encoding` (`base64`) d'un en-tête composé ; adresses `authorize_url`, `token_url`, `revoke_url` : gabarits à étiquettes permis (§3.1). Connecteur à adresse choisie (`destination: "user_chosen"`) : moyens `oauth2_code` et `oauth2_client_credentials` **sans** adresse ni `default_scopes` ni `offered_scopes` (`CONNECT_OAUTH_URLS_FORBIDDEN`), `oauth2_jwt_bearer` refusé ; adresses, portées, séparateur, authentification du client, PKCE et pointeurs du compte saisis dans l'application propre de chaque connexion (§13) |
| `rate_limit` | `{ per_second, burst, level, wait }` | débit permis pour toute l'installation, divisé par Rust entre les nœuds vivants ; `level` : `connection` (défaut), `app` (quotas d'une application OAuth), `provider` (tout le connecteur) ; `burst` informatif ; `wait` (lot F5) `{ header, unit }` : en-tête d'un `429` qui dit l'attente quand le fournisseur n'envoie pas `Retry-After`, `unit` parmi `seconds`, `milliseconds`, `unix_seconds`, `unix_milliseconds` (documentée par lui, jamais supposée) |
| `test` | `{ operation }` | opération d'essai d'une connexion (route `POST /api/v1/connect/connections/{id}/test`, activation d'une connexion par clé), existante, sans entrée obligatoire |
| `whoami` | `{ operation }` | opération « qui suis-je », existante, sans entrée obligatoire : sa sortie porte `{ account_id, account_label }` (compte extérieur). Appelée après l'essai d'une connexion par clé, et au retour OAuth quand `token_fields` ne donne pas le compte. Identité : l'entreprise ou le compte du service quand la connexion porte sur lui, sinon la personne. Peut être la même que `test`. Un moyen peut avoir ses propres `test` et `whoami`, qui l'emportent (Microsoft, SumUp, Swan) |
| `services` | liste (64 au plus) | `{ id, labels: { fr, en } }` : un fichier `services/<id>.json` chacun ; libellés dans le paquet (décision L39) |
| `triggers` | liste (200 au plus) | webhooks (§14) et déclencheurs par interrogation (§15) ; libellés `{ name }` en clés `lyxal_i18n` |

**Portées équivalentes.** Le contrôle compare des noms : une portée large accordée ne remplace pas la
portée fine qu'une opération exige (`read` ne vaut pas `tickets:read` chez Zendesk, `root_readwrite`
ne vaut pas `root_readonly` chez Box). Déclarer ces
équivalences, quand l'éditeur les documente, par `scopes_any` (§4). N'offrir dans `offered_scopes`
qu'une portée qu'au moins une opération exige ou accepte : l'offrir sans cela ouvre des connexions
dont chaque appel est refusé.

### 3.1. Adresses paramétrées (décision L42)

Une adresse par compte (sous-domaine, région, locataire, instance) s'écrit en gabarit : chaque
étiquette `{nom}` occupe un **label entier de l'hôte**, suivi d'un nom fixe
(`https://{shop}.myshopify.com/admin`), ou un **segment entier du chemin**
(`https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token`), jamais les paramètres ni le
fragment. L'hôte obtenu doit rester dans `hosts` (un suffixe pour une étiquette d'hôte :
`myshopify.com`).

```json
"hosts": { "exact": [], "suffixes": ["shop.lyxal.test"] },
"base_url": "https://{shop}.shop.lyxal.test/admin/api/2026-10",
"address_labels": {
  "shop": { "source": "config", "pipeline": [{ "rule": "regex", "options": { "pattern": "^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$" } }] },
  "grant": { "source": "token", "pointer": "/grant", "pipeline": [{ "rule": "regex", "options": { "pattern": "^[A-Za-z0-9_-]{1,64}$" } }] }
}
```

| Source | D'où vient la valeur | Où elle peut servir |
| :--- | :--- | :--- |
| `config` | saisie à la création de la connexion (`config.<nom>`) ou au début de l'autorisation OAuth (`config` de la route `oauth/start`) ; gardée à part, fixée ensuite | toutes les adresses |
| `app` | réglage de l'application OAuth (`settings.<nom>`) ; absent : `CONNECT_TENANT_REQUIRED` | toutes les adresses |
| `token` | réponse du point de jeton, au `pointer` déclaré (moyen `oauth2_code` seulement) | adresse de base et de révocation (jamais d'autorisation ni de jeton) |

Seules les étiquettes des adresses du moyen choisi sont demandées. Les valeurs sont vérifiées par
les règles déclarées (moteur du Core, `CONNECT_ADDRESS_LABEL_INVALID` avec le détail par
étiquette), puis Rust contrôle chaque valeur au remplacement (label DNS dans l'hôte : jamais
`.`, `/`, `@`, `:` ; caractères non réservés dans le chemin, jamais `.` ni `..`) et l'hôte
obtenu.

**Choix fermé d'hôtes (lot M4).** Un service dont chaque région ou centre de données a son hôte entier
déclare `hosts` à la place de `pipeline` :

```json
"hosts": { "exact": ["api.eu.exemple.com", "api.exemple.com", "comptes.exemple.com", "comptes.exemple.eu"], "suffixes": [] },
"base_url": "https://{region.api}/v1",
"address_labels": {
  "region": { "source": "config", "default": "eu", "hosts": {
    "eu": { "api": "api.eu.exemple.com", "comptes": "comptes.exemple.eu" },
    "us": { "api": "api.exemple.com", "comptes": "comptes.exemple.com" }
  } }
}
```

* La personne donne la valeur courte (`config.region = "eu"`), jamais un hôte. Elle est vérifiée par
  l'énumération du Core, gardée avec la connexion et fixée ensuite. `default` est facultatif : sans lui,
  la valeur est obligatoire. Ne pas en donner quand la région décide où sont lues les données.
* `{region.api}` occupe **tout l'hôte** (`https://{region.api}/v1`), ou tout ce qui suit des étiquettes
  ordinaires quand chaque compte a son sous-domaine : `https://{account}.{environment.domain}` de Lucca,
  dont le texte est un domaine (`ilucca-test.net`) couvert par `hosts.suffixes`. Jamais
  `https://x.{region.api}` ni un segment du chemin. Les adresses OAuth prennent un autre texte du même choix
  (`https://{region.comptes}/oauth/token`), ou une adresse littérale quand elle est commune.
* Contrôlé en Rust et à la publication : source `config`, 1 à 32 valeurs `snake_case`, les mêmes 1 à 8
  textes pour chacune, tous utilisés, chaque texte étant un nom d'hôte complet de `hosts`
  (`CONNECT_ADDRESS_LABEL_INVALID`, `CONNECT_HOST_NOT_DECLARED`).
* Un appel ne quitte pas l'hôte de sa connexion : une page suivante vers une autre région est refusée
  (`CONNECT_DESTINATION_FORBIDDEN`). Une opération servie par un autre hôte le prend dans le même choix :
  `http.base_url: "https://{environment.userinfo}"` (« qui suis-je » de QuickBooks) ; une adresse écrite y
  est refusée, elle ignorerait le choix.
* Générateur : `[connector] base_url = "https://{region.api}"`, étiquette écrite à la main dans
  `connector.json` et gardée ; hôtes du choix ajoutés à `hosts.exact` ; un `servers` d'opération qui nomme
  l'un d'eux est l'adresse du connecteur ; région des cas dans `[cases] config = { region = "eu" }`.

Exemples : `test_region` (essai), `intercom`, `sendgrid`, `typeform`.

**Début d'hôte rendu par le point de jeton (lot P2).** Un service qui rend l'adresse complète du compte
(`instance_url` de Salesforce) la déclare par `{nom.*}`, en tête de l'hôte et suivi d'un nom fixe de `hosts` :

```json
"base_url": "https://{instance.*}.my.salesforce.com/services",
"address_labels": { "instance": { "source": "token", "pointer": "/instance_url", "pipeline": [{ "rule": "hostname", "options": { "allow_single_label": true } }] } }
```

* L'adresse rendue n'est jamais appelée telle quelle : Rust en garde les 1 à 3 labels qui précèdent le nom
  fixe (`acme`, `acme--dev.sandbox`), les règles déclarées les vérifient, puis ils remplissent le gabarit.
* Une adresse d'un autre domaine, ou qui n'est pas une adresse HTTPS nue (chemin, port, identifiant), est
  refusée avant tout rangement des jetons (`CONNECT_ADDRESS_LABEL_INVALID`).
* Source `token` seulement.

**Environnement de test.** Un éditeur qui a un bac à sable officiel sur d'autres hôtes se déclare par le
même choix, toujours sous le nom `environment` : `"default": "production"`, seconde valeur `sandbox` (nom
de l'éditeur gardé quand il en a plusieurs : `test` et `demo` de Lucca). Hôtes lus dans la documentation de
l'éditeur, jamais devinés ; tous les hôtes qui changent sont des textes du choix (API, autorisation, jeton,
révocation, « qui suis-je »). Deux cas enregistrés écrits à la main, `<opération>.sandbox.json` et
`<opération>.production.json` (§10), prouvent l'hôte de test et le défaut.

## 4. Les opérations (`services/<service>.json`)

```json
{
  "operations": [
    {
      "id": "customer_list",
      "effect": "read",
      "scopes": [],
      "labels": { "fr": "Lister les clients", "en": "List customers" },
      "input": {
        "fields": {
          "limit": { "pipeline": [{ "rule": "integer", "options": { "min_value": 1, "max_value": 100 } }], "default": 20 },
          "email": { "pipeline": [{ "rule": "email", "options": { "max_length": 254 } }] }
        },
        "unknown_keys": "reject"
      },
      "http": { "method": "GET", "path": ["customers"], "query": { "limit": "input.limit", "email": "input.email" } },
      "pagination": { "style": "cursor_param", "param": "starting_after", "next": "/data/-1/id", "has_more": "/has_more" },
      "output": { "pointer": "/data", "key": "customers" },
      "errors": { "style": "stripe" },
      "max_pages": 50
    }
  ]
}
```

| Clé | Rôle |
| :--- | :--- |
| `id` | `snake_case`, unique dans le connecteur (tous services confondus) |
| `effect` | `read` ou `write` : gouverne les reprises (§9) |
| `scopes` | portées exigées d'une connexion OAuth (`CONNECT_SCOPE_MISSING` avec les portées manquantes : autorisation progressive) |
| `scopes_any` (lot F6) | facultatif, avec `scopes` : 1 à 50 ensembles distincts de 1 à 10 portées ; la connexion qui a `scopes` **ou** l'un de ces ensembles est acceptée (portée plus large du fournisseur). L'autorisation demande toujours `scopes`, la plus étroite |
| `labels` | `{ fr, en }`, 1 à 200 caractères ; verbe à l'infinitif (« Lister les clients ») |
| `input` | schéma d'entrée au format de règles de `lyxal_core` (absent : aucune entrée) ; vérifié par le moteur du Core à l'installation ; les entrées d'un appel sont validées par lui avant tout (`CONNECT_INPUT_INVALID` avec le détail par champ) |
| `input.requires` (lot F6) | `{ <champ>: [champs exigés avec lui] }`, 1 à 8 entrées de champs déclarés : `start` exige `end`, `search` exige `consistency_level` ; champ manquant : `CONNECT_INPUT_INVALID` (`CORE_VALIDATION_REQUIRED` sur ce champ) |
| `input.zoned` (lot F6) | `{ fields, zone }` : date et heure sans décalage horaire admise dans `fields` seulement si le champ `zone` (fuseau) est donné |
| `http` | forme HTTP déclarée (§5) ; absente avec une fonction de requête propre |
| `pagination`, `output`, `errors` | lecture déclarée de la réponse (§5) ; `output` (sauf `redact`) et `errors` absents avec une fonction de réponse propre |
| `idempotency_header` | écriture seulement : en-tête d'idempotence (`idempotency-key`), la même clé envoyée à chaque essai |
| `max_pages` | plafond de pages de l'opération (1 à 100 ; 1 par défaut) ; exigé par la CI pour toute liste suivie page par page, déclarée ou à réponse propre |
| `functions` | `{ request, response }` : fonction propre à la place de la déclaration de ce côté (§6) |

## 5. Les opérations déclarées

Deux fonctions du module, pures, exécutées sous l'accès sans droits `lyxal_connect_runner`, lisent
la déclaration (`functions/connect_declared.surql`) :

* `fn::connect_declared_request($op, $p)` : description de requête (même contrat que §6.1) ;
* `fn::connect_declared_response($op, $p)` : lecture de la réponse (même contrat que §6.2).

**Liaisons.** Un texte `input.<champ>`, `config.<champ>`, `account.<champ>` ou `page.<champ>`
(chemin dans les paramètres, éléments `[A-Za-z0-9_-]`, imbrication permise : `input.a.b`) est
remplacé par la valeur ; tout autre texte, nombre ou booléen est un littéral ; `{ "$value": x }`
est le littéral `x` tel quel (un littéral qui ressemble à une liaison). Une valeur absente est
**omise** (paramètre, en-tête, champ de formulaire, membre d'un objet JSON, élément d'une liste).
Dans un gabarit, `{ "$optional": { … } }` est un objet facultatif : rempli comme les autres, il est
omis quand aucune de ses valeurs n'est donnée, au lieu d'être envoyé vide (`relationships` d'un
document JSON:API) ; il compte pour un niveau du gabarit.
Aucune autre expression : ni calcul, ni condition (un besoin de calcul = une fonction propre).
Textes des paramètres, en-têtes, segments et champs de formulaire : booléen `true` / `false`,
entier, nombre décimal sans suffixe, liste de textes.

| Clé de `http` | Forme |
| :--- | :--- |
| `method` | `GET`, `POST`, `PUT`, `PATCH`, `DELETE` |
| `base_url` | adresse HTTPS littérale propre à l'opération (API servie par un autre hôte déclaré du connecteur : `https://sheets.googleapis.com/v4`), à la place de l'adresse de base de l'en-tête ; quand celle-ci prend un choix fermé d'hôtes, un texte du même choix (`https://{environment.userinfo}`, §3.1), et aucune autre étiquette ; sans paramètre, fragment ni identifiants ; hôte dans `hosts` (contrôlé à la publication par `ConnectorPackage`, puis à chaque appel par `lyxal_outbound`) |
| `path` | segments (liaison ou littéral chacun, ou segment composé `{ "join": [parties] }` : 2 à 4 liaisons ou textes sans `/` mis bout à bout, identifiant suivi d'une action `{name}:batchUpdate` de Google, ou `{ "double_encode": liaison }` : valeur encodée une fois de plus si elle commence par `/` ou contient `//`, UUID de Zoom), 32 au plus, jamais vides ni `.` ni `..`, sans accolade dans un texte (étiquette de la description envoyée telle quelle au service) ; encodés par Rust, joints à l'adresse de base |
| `trailing_slash` | `true` : barre oblique finale après le dernier segment (chemin non vide), posée par Rust au transport ; fournisseur qui l'exige et redirige sans elle (Django REST Framework : RNB), les redirections n'étant jamais suivies ; sans effet sur une page suivante à adresse complète |
| `redirect` | `{ "suffixes": [1 à 8 hôtes] }` (lot F6) : fichier que le fournisseur sert par une redirection vers une adresse signée (OneDrive). `GET` d'un connecteur à hôtes déclarés, `output.format: "binary"`, sans pagination. Suivie **une seule fois**, en HTTPS, vers un de ces hôtes ou de leurs sous-noms, **sans le jeton** ni autre en-tête ; seconde redirection, autre hôte ou adresse absente : échec. Sans cette clé, aucune redirection n'est suivie |
| `query` | nom → liaison ou littéral |
| `headers` | nom en minuscules → liaison ou littéral ; refusés : `authorization`, `proxy-authorization`, `cookie`, `host`, `content-length`, `transfer-encoding`, `connection`, `te`, `upgrade` et l'en-tête de la clé |
| `json_headers` | nom → **gabarit d'objet**, sérialisé en JSON par Rust dans l'en-tête (caractères hors ASCII en `\uXXXX`), contrôlé comme un en-tête (`Dropbox-API-Arg`, décision L45) |
| `body` | un seul genre : `{ "json": gabarit }` (objet ou liste, liaisons aux feuilles, 8 niveaux au plus), `{ "form": { nom: liaison } }`, `{ "graphql": { query, variables, operation_name } }` (§5.1), ou `{ "encoder": nom, "value": gabarit }` (§8) ; jamais pour `GET` |
| `auth` | `default` (défaut, moyen de la connexion), `none`, ou le nom d'un moyen |

Une valeur liée (objet, liste) est rendue telle quelle dans un gabarit, jamais relue comme
gabarit.

**Pagination** (`pagination.style`, liste fermée). La page suivante est rendue à l'appelant et
remise telle quelle à la requête suivante (`page`) :

| Style | Déclaration | Requête de la page suivante | Page suivante rendue |
| :--- | :--- | :--- | :--- |
| `none` | — | — | — |
| `cursor_param` | `param`, `next` (pointeur) ou `next_header` (en-tête), `tie` (`{ param, next }`, facultatif), `has_more` (pointeur, facultatif), `stop_on_empty`, `increasing`, `items` | paramètre `param` = curseur, et `tie.param` = sa valeur de départage | `{ <param>: curseur }` (Stripe `starting_after`, Slack `cursor`) |
| `page_token` | `param`, `next`, `has_more`, `stop_on_empty`, `items` | paramètre `param` = jeton | `{ <param>: jeton }` (Google `pageToken`) |
| `next_url` | `next` (pointeur de l'adresse), `stop_on_empty`, `items`, `resume` | adresse complète, ou chemin absolu `/…` | `{ url }` (Microsoft `@odata.nextLink`, HubSpot `paging.next.link`, Bridge `pagination.next_uri`) |
| `link_header` | — | adresse complète | `{ url }` de l'en-tête `Link` `rel="next"` (GitHub, Shopify REST) |
| `offset_limit` | `param` ou `field`, `size` (liaison ou nombre, facultatif), `start` (0), `items` (pointeur, défaut : la sortie), `has_more`, `total`, `step_by_size`, `max_rank` | paramètre `param` = décalage | décalage + éléments rendus, si la page est pleine ou, sans `size`, non vide (avec `total` : tant que ce décalage reste sous le total) ; première page : le décalage donné en entrée (paramètre `param` lié à une entrée), sinon `start` |
| `page_number` | `param` ou `field`, `size` (facultatif), `start` (1), `items`, `has_more`, `total`, `max_rank` | paramètre `param` = numéro | numéro suivant, si la page est pleine ou, sans `size`, non vide (avec `total` : tant que les pages lues, fois leur taille, restent sous le total) ; première page : le numéro donné en entrée, sinon `start` |
| `body_cursor` | `field`, `next`, `has_more`, `increasing`, `items` ; corps JSON objet | champ `field` du corps = curseur | `{ <field>: curseur }` (Notion `start_cursor`) |
| `continue_operation` | `operation` (opération de suite, déclarée, en lecture), `next`, `has_more` | **l'opération de suite**, avec `{ cursor }` pour entrées | `{ cursor }` (Dropbox `…/continue`) |
| `graphql_cursor` | `field` (variable du curseur), `next` (`/data/…/pageInfo/endCursor`), `has_more` (`…/hasNextPage`) ; corps `graphql` | variable `field` = curseur | `{ <field>: curseur }` (Shopify, GitHub GraphQL) |

Sans page suivante : `has_more` faux, valeur absente ou vide. Une adresse complète (`url`) est
contrôlée par Rust comme l'adresse de base : HTTPS, hôte déclaré (ou seul hôte permis du
connecteur HTTP générique) ; sinon `CONNECT_DESTINATION_FORBIDDEN`, rien n'est envoyé.

Options de la pagination (lot F1) :

* **`total`** (`page_number`, `offset_limit` ; pointeur du nombre total d'éléments de la liste,
  `/meta/pagination/total` de Spendesk) : pour les services où demander une page après la
  dernière est une erreur, ou qui plafonnent la taille d'une page. La suite ne dépend plus d'une
  page pleine : elle continue tant que les éléments lus restent sous le total — décalage plus
  éléments rendus pour `offset_limit` ; rang de la page (compté depuis `start`) fois sa taille
  pour `page_number`, dont la taille doit donc être connue à chaque appel (`size` en nombre, ou
  liée à une entrée obligatoire ou à valeur par défaut ; refusé par `ConnectorPackage` sinon).
  Total absent ou qui n'est pas un nombre, ou page sans élément : aucune suite.
* **`step_by_size`** (`offset_limit` avec `total`, lot P10) : le décalage avance de la taille demandée,
  jamais du nombre d'éléments rendus, et seul le total finit la liste. Pour un service qui compte rang
  et total avant de réunir des lignes (versions d'une commande d'Innovorder) : une page courte, ou même
  vide, n'y est pas la dernière. Taille connue à chaque appel exigée, comme pour `page_number`.
* **`size` absent** (`page_number`, `offset_limit`, lot F5) : seule une page vide finit la liste. À
  choisir dès que le maximum du service n'est pas connu, ou s'il rend moins que demandé (BDNB : 10
  lignes) : une page plus courte que demandé ne prouve pas la fin. Avec `size`, l'entrée de taille
  porte ce maximum.
* **Liste contrôlée** (lot P12) : `items`, sinon `output.pointer`, doit désigner une liste dans la réponse enregistrée de
  l'opération. Une opération `*_list` qui a une entrée de page (`after`, `before`, `cursor`, `offset`, `page`…) déclare
  sa suite. La CI refuse les deux cas sinon, sauf raison écrite dans `[pagination.exceptions]` des réglages :
  `{ <opération> = "<raison>" }`.
* **Déclencheur lu par date de modification** (lot F7) : un élément modifié pendant la lecture passe en fin de liste et décale
  les numéros de page. La page suivante se relit depuis la dernière date rendue (borne comprise, doublons écartés par la clé) ; le
  numéro n'avance que si la page entière porte cette date (`gitlab`, `sage_accounting`).
* **Cas enregistré d'une interrogation bornée par l'âge du curseur** (`lightspeed_restaurant`, 364 jours ; `hibob`, 180 jours) : le curseur est
  daté de 2099, sinon le cas échoue quand sa date dépasse la limite. Aucun résultat attendu ne dépend de la date du jour.
* **Date reçue d'un service** (lot F7) : `fn::validation_iso8601(valeur, true).valid AND string::trim(valeur) = valeur`, jamais une
  expression régulière seule. « 2026-13-01T00:00:00Z » a la bonne forme, mais `<datetime>` lève une erreur et arrête la passe sans
  code ; gardée comme curseur, elle bloquerait les suivantes. Une date sans fuseau est contrôlée une fois complétée par « Z ». Le
  Core accepte des espaces autour, `<datetime>` non : d'où la seconde condition. L'essai du connecteur envoie un mois 13 ;
  `check_connectors.py` refuse une fonction qui contrôle une date par une expression régulière seule.
* **`max_rank`** (`page_number`, `offset_limit` avec `size`, lot F5) : rang au-delà duquel le service
  refuse de lire (10 000 pour Opendatasoft). La page qui le dépasserait n'est pas demandée ; si elle
  pouvait exister, la sortie de l'appel porte `truncated: true`.
* **`next_header`** (`cursor_param`, lot P10) : en-tête de la réponse qui porte le curseur suivant
  (`x-cursor-next` de HubRise), à la place de `next`. Nom en minuscules, jamais un en-tête du transport,
  `set-cookie`, ni un nom qui contient `token`. Absent ou vide : fin de la liste. Plus de 2 048 caractères,
  caractère non imprimable, ou curseur égal à celui de la page lue : `CONNECT_RESPONSE_INVALID`.
* **Curseur qui n'avance pas** (`next` de `cursor_param` et de `page_token`, lot P11) : un curseur égal à
  celui de la page lue rend `CONNECT_RESPONSE_INVALID`, comme pour `next_header`, au lieu de faire
  tourner l'appelant en rond. Deux fins normales restent : `has_more` faux, et page vide (service qui
  rend encore le curseur du dernier élément, forme possible chez Sellsy).
* **`stop_on_empty: true`** (`cursor_param`, `page_token`, `next_url`) : pour les services qui rendent
  encore un jeton ou une adresse sur la dernière page (HelloAsso `continuationToken`, Mailgun
  `paging.next`). Aucune suite après une page
  sans élément (les éléments sont ceux du pointeur `items`, sinon la sortie).
* **`increasing: true`** (`cursor_param` avec `next`, sans `stop_on_empty`, lot P12) : pour un service dont un filtre
  peut vider une page avant la fin de la liste (`payment_type_list` de Lightspeed Retail). Le curseur est un entier et
  doit dépasser celui de la page demandée (zéro, ou l'entrée de l'appelant, sur la première). Zéro, valeur absente ou
  borne qui n'avance pas : fin de la liste si la page est vide, `CONNECT_RESPONSE_INVALID` si elle porte des éléments
  (valeur absente : fin dans les deux cas).
* **Page suivante posée dans le corps** (`field` à la place de `param`, `page_number` et `offset_limit`, lot F8) : champ du
  corps JSON (Légifrance `pageNumber`) ou variable GraphQL (monday `page`), au premier niveau. Le numéro est écrit en nombre.
  Le champ est lié à une entrée du même corps (`"pageNumber": "input.page_number"`), sinon le paquet est refusé : un nom mal
  écrit relirait la première page. Mêmes règles que pour un paramètre (`size`, `total`, `max_rank`, départ donné en entrée).
* **Rang rendu par le service, posé dans le corps** (`increasing: true` de `body_cursor`, lot F8 ; PostHog `nextOffset`) : même
  contrôle que pour `cursor_param`, curseur écrit en nombre.
* **Curseur et départage** (`tie`, `cursor_param` avec `next`, lot F8) : second paramètre quand plusieurs éléments partagent le
  curseur (ClickUp : `start`, une date, et `start_id`). Les deux valeurs viennent du même élément et partent ensemble. Départage
  absent ou vide, ou deux valeurs égales à celles de la page lue : `CONNECT_RESPONSE_INVALID`. Liste vide : fin.
* **Page égale à la précédente** (`field` de `page_number` et `offset_limit`, lot F8) : un service qui ignore le numéro demandé
  rendrait sans fin la première page, sans que la réponse le dise. Rust compare les éléments de deux pages lues dans le même
  appel : égaux et non vides, l'appel s'arrête sur `CONNECT_RESPONSE_INVALID`. Un appelant qui demande une page à la fois
  compare lui-même.
* **Corps d'une lecture en POST** (`next_url`, `link_header`) : le corps déclaré, filtres compris, repart
  avec chaque page suivante ; les paramètres de requête sont ceux de l'adresse rendue.
* **`resume`** (`next_url`, lot F6) : liaison d'une entrée facultative qui porte l'adresse gardée
  d'une lecture précédente (`@odata.deltaLink` de Graph) : appelée telle quelle à la place de la
  première page, son hôte contrôlé comme celui d'une page suivante. L'entrée porte une règle `regex`
  entière (`^https://…$`, sans alternative hors d'un groupe), liée à la collection de l'opération :
  sans elle, l'appelant ferait lire toute page du service avec le jeton ; `ConnectorPackage` refuse
  le paquet sinon. La rendre par `output.keep` ;
* **Adresse suivante relative** (`next_url`, `link_header`) : un chemin absolu (`/v3/…?after=…`,
  Bridge) est rendu tel quel à l'appelant, puis rendu complet par Rust sur l'hôte de l'adresse
  de base (celle de l'opération si elle déclare `http.base_url`) — jamais un autre hôte, un
  autre port ni un autre schéma ; `//hôte/…`, une barre oblique inversée, une espace ou un
  caractère de contrôle sont refusés (`CONNECT_REQUEST_INVALID`, rien n'est envoyé). Tout autre
  texte doit être une adresse HTTPS complète ; au pointeur de `next_url`, un texte qui n'est ni
  un chemin absolu ni une adresse (`schéma://…`), comme `"null"`, n'annonce aucune suite. Une adresse égale à celle de la page lue n'est
  jamais rendue (un service qui la répète ne fait pas tourner l'appelant en rond).

**À côté de la liste** (`output`, lot F6 ; réponse JSON seulement) :

| Clé | Règle |
| :--- | :--- |
| `empty` | `[]`, avec un `pointer` : liste que le service omet quand elle est vide (Google) ; absente ou nulle, elle est rendue vide au lieu d'échouer. À ne déclarer que si le service le documente |
| `keep` | `{ <clé>: <pointeur> }`, 1 à 8, avec `key` : champs rendus à côté de la liste (`incompleteSearch` de Drive, adresse de reprise de Graph) |
| `headers` | `{ <clé>: <en-tête> }`, 1 à 8 : en-têtes de réponse rendus (`location` d'une opération longue) ; jamais un témoin, un jeton ni un en-tête réservé |

**Refus partiel** (`errors.partial`, lot F6) : pointeur d'un membre qui, présent et non vide dans un
2xx, dit qu'une partie du lot est refusée (`insertErrors` de BigQuery, `partialFailureError` de Google
Ads). Écriture seulement ; rendu en `CONNECT_REMOTE_REJECTED`, jamais rejoué.

**Erreurs** (`errors.style`, liste fermée ; `http_status` par défaut). Succès : statut 2xx (et
`ok` vrai pour `slack_ok`, sans `errors`, `userErrors` ni type de rejet pour `graphql_errors`, code égal à `success` ou absent
pour `success_code`). Sinon un code de la liste fermée
(§6.2), avec `details: { status, provider_code, retry_after }` :

| Style | Code du fournisseur (`provider_code`) | Règles propres |
| :--- | :--- | :--- |
| `http_status` | — | 401 : identifiants refusés ; 429 : débit ; 5xx : indisponible ; autre : refus |
| `stripe` | `error.code`, sinon `error.type` | 400 `invalid_request_error` avec `param` : `CONNECT_INPUT_INVALID` (`param`) |
| `google` | `error.errors[0].reason`, `error.details[0].reason`, sinon `error.status` | 403 `rateLimitExceeded`, `userRateLimitExceeded`, `RATE_LIMIT_EXCEEDED` : débit ; 403 `insufficientPermissions`, `ACCESS_TOKEN_SCOPE_INSUFFICIENT` : portée manquante |
| `graph` | `error.code` | 403 `Authorization_RequestDenied`, `ErrorAccessDenied`, `AccessDenied` : portée manquante |
| `slack_ok` | `error` | `ratelimited` : débit ; `invalid_auth`, `not_authed`, `token_revoked`, `token_expired`, `account_inactive` : identifiants refusés ; `missing_scope` : portée manquante |
| `graphql_errors` | `errors[0].extensions.code` ; `userErrors[0].code` ; nom du type de rejet rendu (`rejection`) | `THROTTLED` : débit (attente : `Retry-After`, sinon coût `extensions.cost` : coût demandé moins disponible, divisé par le débit de reconstitution) ; `UNAUTHENTICATED` : identifiants refusés ; `user_errors` (pointeur des `userErrors` d'une mutation) non vide : refus ; `rejection` (lot F2 : `{ pointer, success }`, résultat en union d'une mutation, §5.1) : `__typename` rendu hors des types de succès : refus `CONNECT_REMOTE_REJECTED`, jamais repris, nom du type en `provider_code` (jamais le libellé du rejet) |
| `github` | `errors[0].code` (erreurs de validation `422`) | 403 avec `x-ratelimit-remaining: 0` ou `retry-after` : débit (attente : `Retry-After`, sinon `x-ratelimit-reset` moins l'heure) ; sinon règles de `http_status` |
| `meta` | `error.code` (Graph API de Meta) | codes 4, 17, 32, 613, 80007, 130429, 131048, 131056 : débit ; 190 : identifiants refusés ; 10 et 200 à 299 : portée manquante |
| `hubspot` | `category` | `RATE_LIMITS` : débit ; `MISSING_SCOPES` : portée manquante |
| `json_pointer` | valeur au pointeur `code` | règles de `http_status` |
| `success_code` (lot F1) | valeur au pointeur `code` (128 caractères au plus ; jamais le libellé) | « code dans un succès » (`codeRetour` de Chorus Pro) : dans une réponse 2xx, une valeur au pointeur `code` autre que `success` (texte, nombre ou booléen, comparé sans conversion) est un refus `CONNECT_REMOTE_REJECTED`, jamais repris ; pointeur sans valeur : succès ; `code: ""` avec `success: true` seulement (lot P1) : réponse qui n'est qu'un booléen, `false` est un refus (Magento) ; hors 2xx : règles de `http_status` |

Dans tous les styles : 429 donne le débit (`retry_after` lu dans `Retry-After`), 5xx
l'indisponibilité, 401 les identifiants refusés.

### 5.1. GraphQL (décision L44)

Une opération GraphQL déclare un document **littéral** : une seule opération, `query` (ou forme
abrégée `{ … }`) pour une lecture, `mutation` pour une écriture, jamais `subscription`
(fragments permis ; contrôlé par Rust). Les variables sont un gabarit lié aux entrées ; rien
n'est construit à l'exécution. Méthode `POST`, corps JSON `{ query, variables, operationName }`.

```json
{
  "id": "products_list", "effect": "read",
  "http": { "method": "POST", "path": ["graphql.json"], "body": { "graphql": {
    "query": "query Products($first: Int!, $after: String) { products(first: $first, after: $after) { nodes { id title } pageInfo { hasNextPage endCursor } } }",
    "variables": { "first": "input.first" } } } },
  "pagination": { "style": "graphql_cursor", "field": "after", "next": "/data/products/pageInfo/endCursor", "has_more": "/data/products/pageInfo/hasNextPage" },
  "output": { "pointer": "/data/products/nodes", "key": "products" },
  "errors": { "style": "graphql_errors" }
}
```

Une mutation déclare en plus `"errors": { "style": "graphql_errors", "user_errors": "/data/productCreate/userErrors" }`.

**Résultat en union d'une mutation** (lot F2 ; Swan : un succès, ou un rejet typé `… Rejection`
rendu dans un `200` sans `errors`). Le document sélectionne `__typename` et les seuls membres de
succès ; le style `graphql_errors` lit le membre rendu par `rejection` :

```json
{
  "id": "close_account", "effect": "write",
  "http": { "method": "POST", "path": ["graphql"], "body": { "graphql": {
    "query": "mutation CloseAccount($input: CloseAccountInput!) { closeAccount(input: $input) { __typename ... on CloseAccountSuccessPayload { consent { id status consentUrl } } } }",
    "variables": { "input": "input.input" } } } },
  "output": { "pointer": "/data/closeAccount/consent", "key": "consent" },
  "errors": { "style": "graphql_errors",
              "rejection": { "pointer": "/data/closeAccount", "success": ["CloseAccountSuccessPayload"] } }
}
```

* `rejection.pointer` : pointeur du résultat de la mutation (`/data/<champ>`) ; `rejection.success` :
  noms des types de succès de l'union (1 à 16 noms GraphQL distincts). Contrôle du paquet :
  style `graphql_errors`, effet `write`, document qui sélectionne `__typename`.
* Réponse `2xx` sans `errors` dont le `__typename` au pointeur est un texte hors de `success` :
  refus `CONNECT_REMOTE_REJECTED`, jamais repris, avec `details: { status, provider_code }` où
  `provider_code` est **le nom du type rendu** (`AccountNotFoundRejection`) s'il a la forme d'un
  nom GraphQL (128 caractères au plus), omis sinon. Un rejet
  `{ "data": { "closeAccount": { "__typename": "AccountNotFoundRejection" } } }` sort donc en
  refus du service avec son type.
* **Rien d'un rejet n'est sélectionné ni rendu** : son libellé (`message`) et ses champs peuvent
  porter des données personnelles ; le type suffit à l'appelant pour décider.
* Type de succès, ou résultat sans `__typename` lisible (nul, absent) : aucun rejet lu, la
  sortie décide — un pointeur sans valeur donne `CONNECT_RESPONSE_INVALID`, un champ de succès
  **nul** (consentement facultatif d'un remboursement) est une valeur et est rendu. Les
  `errors` GraphQL et les statuts HTTP gardent leurs règles et passent avant le membre rendu.
* Plusieurs succès sans champ commun (`updateAccountSettings` de Swan : compte modifié, ou
  consentement attendu) : la sortie pointe le résultat entier (`/data/<champ>`), rendu avec son
  `__typename`.

**Sortie** (`output`) : la valeur au pointeur JSON `pointer` du corps (défaut : le corps entier ;
pointeur sans valeur : `CONNECT_RESPONSE_INVALID`), rendue sous la clé `key` si elle est donnée.

**Forme du corps** (`output.format`, lot F5). Le corps d'un `2xx` est du JSON ; sinon l'appel échoue
en `CONNECT_RESPONSE_INVALID` (page HTML d'une maintenance rendue en `200`). Exceptions, déclarées
par opération :

| `format` | Corps d'un `2xx` admis | Remis |
| :--- | :--- | :--- |
| absent | JSON, ou vide | valeur JSON |
| `text` | texte (CSV, XML), jamais une page HTML entière | texte ; hors UTF-8 : comme `binary` |
| `binary` | tout contenu | `{ size, content_type, content_base64 }` (§9) |
| `any` | JSON, texte ou fichier selon le type annoncé, jamais une page HTML ; pour un succès que le service ne décrit pas | selon le type |
| `multipart` (lot P11) | plusieurs parties (`multipart/*`) : un document JSON et des fichiers, 8 au plus | objet dont chaque clé est le nom d'une partie : sa valeur pour une partie JSON, `{ size, content_type, content_base64 }` pour toute autre |
| `raw` | tout, page HTML comprise ; connecteur `destination: "user_chosen"` seulement | selon le type |

`format` ne va pas avec `redact` (sauf `multipart`) : un secret ne se retire que d'un JSON lu. Hors
`2xx`, le corps est remis tel qu'il se lit.

**Plusieurs parties** (`multipart`, `src/multipart.rs`) : étiquette de transport et documents
douaniers rendus avec leur numéro. Le nom d'une partie vient de `Content-Disposition` (`name`), sinon
de `Content-ID` sans ses chevrons, sinon de son rang (`part_2`) ; mêmes règles que les noms d'un
formulaire envoyé. Bornes : séparation de 1 à 70 caractères de la RFC 2046, 16 en-têtes et 8 Kio
d'en-têtes par partie, 4 Mio de fichiers décodés **et** 4 Mio une fois en Base64 (soit 3 Mio de
fichiers en tout), `content-transfer-encoding` absent, `7bit`, `8bit` ou `binary` (contenu tel
quel) ou `base64`, tout autre refusé (`quoted-printable` compris). Séparateur
final absent (réponse tronquée), nom répété, partie JSON illisible, type ni `multipart/*` ni JSON ou
succès sans corps : `CONNECT_RESPONSE_INVALID`, sans citer ni nom ni type reçu ; pour une écriture, l'issue
est inconnue et l'appel n'est pas rejoué. La lecture est la même à tous les statuts : le code d'un
refus rendu dans une partie JSON se lit par `errors.code` (`/infos/messages/0/id`) ; un refus en JSON
simple aussi, même dans un `2xx` (Colissimo) : le document est remis à l'opération, qui lit son refus ;
sans refus, une opération déclarée répond `CONNECT_RESPONSE_INVALID` et une fonction propre exige
elle-même ses fichiers. Un refus illisible garde son statut. `redact` s'applique aux parties, avant toute
fonction SurrealQL.

**Secrets retirés** (`output.redact`, lot F4) : un secret (mot de passe, clé, jeton d'accès, code
d'accès, adresse signée) ne passe jamais par une opération. Quand il est accessoire dans une
réponse utile, l'opération nomme ce qui en est retiré :

```json
"output": { "redact": ["temp_clone_token", "/attachments/*/url", "/**/file/url"] }
```

| Entrée | Retire |
| :--- | :--- |
| nom (`temp_clone_token`) | la propriété **à toute profondeur** (réponses récursives comprises) |
| pointeur (`/attachments/*/url`) | la propriété à cet endroit du corps entier de la réponse ; `*` : chaque élément ou chaque clé ; `~0` et `~1` de la RFC 6901 |
| pointeur flottant (`/**/file/url`) | ce chemin à toute profondeur, sans toucher aux autres `url` |

* 1 à 64 entrées sans doublon. `output.redact` va avec ou sans `pointer` et `key` ; avec
  `output.format`, c'est la seule clé d'`output` permise à une opération à fonction de réponse
  propre.
* Retrait **complet** (la propriété disparaît, aucune valeur masquée), fait en Rust sur la réponse
  décodée, en un parcours, avant toute fonction SurrealQL déclarée ou propre, pour chaque page et
  chaque statut : le secret n'entre ni en base, ni dans la boîte d'arrivée d'un déclencheur, ni
  dans un journal ou une erreur. Un corps qui n'est pas du JSON est alors remis sans son contenu.
* Paquet **refusé** (`declaration`) si une entrée est mal formée ou retire ce que l'opération lit :
  `output.pointer`, la pagination (`next`, `has_more`, `items`, `total`…) ou l'erreur.

Comment choisir entre retirer, exclure et accepter : §11.2.

## 6. Les fonctions propres (cas particuliers)

Quand une déclaration ne suffit pas (calcul d'une valeur, sortie remodelée, encodeur à remplir,
pagination irrégulière), l'opération nomme ses fonctions propres (`"functions": { "request":
true }` et / ou `"response": true`), écrites dans `functions/*.surql` :

```surql
DEFINE FUNCTION OVERWRITE fn::connect_op_<id>_v<majeure>_<opération>_request($p: object) -> object { … } COMMENT "…" PERMISSIONS FULL;
DEFINE FUNCTION OVERWRITE fn::connect_op_<id>_v<majeure>_<opération>_response($p: object) -> object { … } COMMENT "…" PERMISSIONS FULL;
DEFINE FUNCTION OVERWRITE fn::connect_op_<id>_v<majeure>_<aide>(…) { … } COMMENT "…" PERMISSIONS FULL;
```

Toutes sous le préfixe du connecteur, `COMMENT` obligatoire, `PERMISSIONS FULL` seulement. Une
fonction `…_<opération>_request` ou `…_response` que l'opération ne déclare pas est refusée (code
mort). Un côté peut être déclaré et l'autre propre (Slack `auth_test` : requête déclarée,
réponse propre).

### 6.1. La fonction de requête

Elle reçoit `$p = { input, config, account, page, language }` : entrées validées, configuration
non secrète de la connexion (sous-domaine, région), compte extérieur (`{ id, label }`), page
suivante (absente au premier appel), langue. Jamais de secret, d'organisation ni d'adresse
complète. Elle rend une **description de requête** :

| Champ | Forme | Contrôle de Rust |
| :--- | :--- | :--- |
| `method` | `GET`, `POST`, `PUT`, `PATCH`, `DELETE` | liste fermée ; l'effet (reprises) vient de l'opération, pas de la méthode |
| `path` | liste de segments | encodés par Rust, joints à `base_url` ; jamais vides, ni `.` ni `..` ; 32 segments, 1 024 octets chacun |
| `trailing_slash` | booléen | barre oblique finale ajoutée par Rust après le dernier segment ; chemin non vide, jamais avec `url` |
| `base_url` | adresse HTTPS | adresse de base propre à l'opération (§5), à la place de celle du connecteur ; jamais avec `url` ; hôte contrôlé comme celui de l'adresse de base |
| `url` | adresse HTTPS complète | à la place de `path` et `query` : page suivante, ou première requête vers un autre hôte déclaré du connecteur (hôte de contenu de Dropbox, `content.dropboxapi.com`, sous le suffixe `dropboxapi.com`) ; hôte contrôlé comme celui de l'adresse de base ; 8 Kio au plus |
| `query` | objet de textes ou de listes de textes | 64 paramètres, 8 Kio au plus |
| `headers` | objet, noms en minuscules | en-têtes réservés refusés (§5) ; 32 en-têtes, 8 Kio |
| `json_headers` | objet d'objets | sérialisés en JSON ASCII par Rust, contrôlés comme des en-têtes |
| `body` | `{ json }`, `{ form }`, `{ text, content_type }`, `{ base64, content_type }` ou `{ encoder, value }` | un seul genre ; 4 Mio au plus ; encodeur de la liste fermée (§8) ; le type de contenu d'un corps JSON est `application/json`, ou celui que pose la fonction (`content-type: application/json; charset=utf-8`) ; un formulaire n'a que des textes |
| `auth` | `"default"`, `"none"`, ou le nom du moyen (`apply`) de la connexion | le secret est appliqué par Rust, au dernier moment, vers un hôte déclaré |

Toute autre clé, ou une valeur hors forme : `CONNECT_REQUEST_INVALID`, rien n'est envoyé. Une
valeur absente (`NONE`) dans `query` ou un formulaire est refusée : construire ces objets sans
les champs absents (`object::from_entries(array::filter(object::entries({ … }), |$e| $e[1] IS NOT
NONE))`, aide `_compact` de `connectors/google/functions/google.surql`). Les nombres et booléens
se convertissent en texte (`<string> $p.input.limit`).

### 6.2. La fonction de réponse

Elle reçoit `$p = { response: { status, headers, body }, input, page, language }` : en-têtes en
minuscules (sans `set-cookie`), corps décodé en objet si JSON, en texte si texte, sinon
`{ size, content_type, content_base64 }`. Elle est appelée sur la réponse **finale**, après les
reprises de `lyxal_outbound` et le retrait des secrets déclarés (`output.redact`, §5). Elle rend :

* `fn::result_ok({ output, next })` : `output` va à l'appelant ; `next` (facultatif, à omettre
  sur la dernière page) est remis tel quel comme `page` à la fonction de requête ;
* ou `fn::error_result(code, $p.language, details)` avec un code de la **liste fermée** :
  `CONNECT_REMOTE_REJECTED`, `CONNECT_REMOTE_RATE_LIMITED`, `CONNECT_REMOTE_UNAVAILABLE`,
  `CONNECT_REMOTE_AUTH_FAILED`, `CONNECT_SCOPE_MISSING`, `CONNECT_RESPONSE_INVALID`,
  `CONNECT_INPUT_INVALID`, `CONNECT_RESPONSE_TOO_LARGE` (liste trop longue pour être lue en entier),
  `CONNECT_POLL_CURSOR_INVALID` (curseur d'un déclencheur par
  interrogation refusé par le fournisseur, §15) ; `details` peut porter `provider_code`,
  `status`, `retry_after`.

Tout autre résultat, un code hors liste, une erreur levée ou un délai dépassé :
`CONNECT_CONNECTOR_FAILED` (avec l'identifiant, la version et l'empreinte, jamais les données).
Un champ absent d'une sortie (`NONE`) arrive à l'appelant comme `null`. Choisir le code compte,
car l'exécution s'en sert (§9).

## 7. La liste blanche (`ConnectorChecker`)

Appliquée aux fichiers `functions/*.surql`, à la CI, à l'enregistrement, à l'installation et à
la publication. Dans le corps d'une fonction :

* **permis** : expressions, `LET`, `IF`, `RETURN`, `THROW` ; fonctions des familles `string`,
  `array`, `object`, `math`, `time`, `duration`, `type` (sauf `type::record`, `type::thing`,
  `type::table`, `type::field(s)`, `type::file`), `value`, `encoding::base64`, `parse::url`,
  `parse::email` ; primitives pures de `lyxal_core`
  ([`src/checker/core_allowlist.txt`](src/checker/core_allowlist.txt)) ; `fn::result_ok`,
  `fn::error_result` ; les fonctions du connecteur ; les fermetures (`|$x| …`) en dernier
  argument d'une fonction de SurrealQL ou du Core ; les plages aux bornes littérales (`0..10`)
  et les tranches (`$tableau[0..$n]`) ; les variables déclarées par la fonction ;
* **refusé** (règle entre parenthèses) : `CREATE`, `UPDATE`, `UPSERT`, `DELETE`, `RELATE`,
  `INSERT`, `SELECT`, `FROM`, `DEFINE`, `REMOVE`, `ALTER`, `LIVE`, `KILL`, `USE`, `BEGIN`,
  `COMMIT`, `CANCEL`, `SLEEP`, `INFO`, `SHOW`, `OPTION`, `ACCESS`, `REBUILD` (`keyword`) ; toute
  autre fonction, dont `http::*`, `record::*`, `session::*`, `search::*`, `rand::*`, `crypto::*`
  et les fonctions des modules (`function`) ; primitives du Core qui fabriquent un
  enregistrement (`function`) ; identifiant d'enregistrement littéral `table:clé`,
  `table:clé.champ`, `r"…"`, `⟨…⟩` (`record_literal`) ; type ou conversion `record` / `thing`
  (`record_type`) ; parcours de graphe `->`, `<-` (`graph`) ; `$auth`, `$session`, `$token`,
  `$access` et toute variable non déclarée (`parameter`) ;
* **refusé, toute boucle** (décision L32, `loop`) : `FOR` ; plage aux bornes non littérales hors
  tranche ; `array::range`, `array::sequence`, `array::repeat`, `string::repeat`, `type::range`
  aux arguments non littéraux ; fonction du connecteur qui s'appelle elle-même ou appel croisé, y compris entre deux fichiers du paquet (graphe des appels du paquet entier) ;
  fermeture rangée dans une variable, un tableau ou un objet, remise à une fonction du connecteur
  ou ailleurs qu'en dernier argument, ou variable appelée comme une fonction ;
* au niveau du fichier, toute instruction autre qu'un `DEFINE FUNCTION OVERWRITE` (`statement`),
  une fonction hors du préfixe (`prefix`) ou sans `COMMENT` (`statement`) ; fichier de plus de
  256 Kio ou fonction de plus de 300 lignes (`size`) ; chaîne ou commentaire non fermé
  (`syntax`).

Un mot-clé écrit dans une chaîne, un commentaire ou une clé d'objet (`{ select: 1 }`) n'est pas
une instruction. Écrire une clé d'objet avec une espace après les deux-points (`key: valeur`) :
`clé:valeur` collé se lit comme un identifiant d'enregistrement. Les fonctions propres et
déclarées s'exécutent sous l'accès sans droits `lyxal_connect_runner` (aucune table lisible ni
modifiable, jamais la session système) ; le `TIMEOUT` d'instruction n'interrompt pas un calcul
pur : d'où le refus de toute boucle (voir le `README.md`).

## 8. Les schémas spéciaux

Écrits une fois en Rust, désignés par leur nom (`src/schemes.rs`). Un paquet qui nomme un schéma
inconnu du binaire est refusé. Ajouter une valeur demande une PR de `lyxal_connect`, jamais une
publication à chaud.

| Famille | Valeurs |
| :--- | :--- |
| Authentification (`kind`) | `none`, `api_key_header`, `api_key_query`, `basic`, `bearer`, `oauth2_code`, `oauth2_client_credentials`, `oauth2_jwt_bearer`, `github_app_installation`, `composite_key`, `body_key`, `aws_sigv4`, `session` |
| Application des identifiants (`apply`) | `none`, `api_key_header`, `api_key_query`, `basic`, `bearer`, `composite_key`, `body_key`, `aws_sigv4` (un moyen OAuth, `github_app_installation` ou `session` s'applique en `bearer`, ou en `api_key_header` avec `header` quand le fournisseur attend le jeton dans un autre en-tête : Shopify, `X-Shopify-Access-Token`) |
| Vérification d'un webhook | `hmac` (paramétré par `signature`, §14), `ed25519`, `rsa_sha256` (clé publique saisie), `shared_token` (aucune valeur « sans vérification ») |
| Poignée de main | `POST` : `slack_url_verification`, `ms_graph_validation_token`, `google_channel_sync`, `zoom_url_validation`, `asana_hook_secret`, `notion_verification_token`, `webhook_id_ping` ; `GET` : `meta_hub_challenge`, `dropbox_challenge`, `twitter_crc` ; `HEAD` : `head_ok` |
| Encodeur de corps | `mime_base64url` : `value: { from, to, cc, bcc, reply_to, subject, text, html, thread_id }` → message RFC 5322 fabriqué par `lettre`, corps JSON `{ raw, threadId }` (Gmail) ; `multipart_related` : `value: { metadata, content_base64, content_type }` → corps `multipart/related` (partie JSON des métadonnées sérialisée par Rust, contenu décodé) ; `form_brackets` : `value: { <nom>: valeur }` → corps `application/x-www-form-urlencoded` à crochets (Stripe : objets en `nom[clé]`, listes en `nom[0]`, valeurs absentes ou nulles omises, booléens `true` / `false` ; 8 niveaux et 4 096 champs au plus ; noms sans crochet ni caractère de contrôle) ; `multipart_form_data` : `value: { fields: { <nom>: texte }, file: { field, filename, content_type, content_base64 } }` → corps `multipart/form-data` (64 parties texte au plus, un fichier facultatif ; noms sans guillemet, barre oblique inverse ni caractère de contrôle). Séparations tirées par `OsRng` |
| En-tête JSON | `json_headers` d'une déclaration ou d'une description : objet sérialisé par Rust (§5) |
| Cycle de vie d'un abonnement | `google_watch`, `ms_graph_subscription`, `stripe_webhook_endpoint`, `github_hook` (forme confirmée en B1 sur la spécification de GitHub : `name: web`, `config { url, content_type, secret, insecure_ssl }`, `events`, `active`), `brevo_webhook` (forme confirmée en B2 sur la spécification de Brevo : `POST webhooks` `{ url, description, events, type, auth { type: bearer, token } }` → `201 { id }`, `PUT webhooks/<id>` sans `type` → `204`, `DELETE webhooks/<id>`), `qonto_webhook_subscription` (forme corrigée en B3 sur la spécification de Qonto : `POST v2/webhook_subscriptions` `{ callback_url, types }` → `{ id, secret }`, `DELETE v2/webhook_subscriptions/<id>`), `pennylane_webhook_subscription` (forme confirmée en B3 : `POST webhook_subscriptions` `{ callback_url, events }` → `201 { id, secret }`), `shopify_webhook_subscription` (forme corrigée en B3 sur le schéma `2026-10` : mutation `webhookSubscriptionCreate` avec `topic` et `webhookSubscription { uri }`, `callbackUrl` étant déprécié) (§14) |

Clé dans l'adresse (`api_key_query`) : seulement quand le service ne la lit nulle part ailleurs, car une
adresse reste dans les journaux d'accès. Un service qui lit ses identifiants dans le corps prend `body_key`
(§8.4).

### 8.1. Jeton de session (`session`, lot M1)

Un appel de connexion, fait par Rust avec des valeurs saisies à la création de la connexion,
rend un jeton de courte durée (Evoliz, INPI RNE). Aucune fonction du connecteur ne voit ces
valeurs ni le jeton. Le jeton gardé par un nœud est lié aux champs de configuration que le corps
de `login` lit (empreinte) : un champ modifié refait l'appel de connexion, et l'ancien jeton expire
seul chez le fournisseur.

```json
{
  "kind": "session",
  "apply": "bearer",
  "parts": ["public_key", "secret_key"],
  "login": {
    "url": "https://api.fournisseur.example/login",
    "body": { "json": { "public_key": "secret.public_key", "secret_key": "secret.secret_key" } },
    "token": "/access_token",
    "expires_at": "/expires_at",
    "ttl_seconds": 1200
  },
  "logout": { "method": "DELETE", "url": "https://api.fournisseur.example/token" }
}
```

| Clé | Règle |
| :--- | :--- |
| `parts` | 1 à 4 noms `snake_case` distincts : valeurs saisies (`credentials.parts` de la route de création), **toutes** rangées dans `lyxal_secrets`, aucune en base ; chacune sert au moins une fois (corps ou en-têtes de `login`, ou en-tête joint au jeton, §8.2) |
| `login.url` | adresse HTTPS d'un hôte déclaré (`CONNECT_HOST_NOT_DECLARED`) ; étiquettes d'adresse de source `config` permises (préproduction), jamais de source `app` ni `token` |
| `login.method` | facultatif : `POST` par défaut, ou `GET`, à écrire (Beds24). En `GET` : aucun `body`, au moins un en-tête, aucune étiquette d'adresse du nom d'une partie ; les secrets ne passent que par `login.headers`, jamais par l'adresse |
| `login.body` | un seul genre : `{ "json": objet }` (6 niveaux au plus) ou `{ "form": { nom: valeur } }` ; 32 feuilles au plus ; feuille : littéral, `"secret.<partie>"`, `"config.<champ>"` (réglage non secret de la connexion, ou valeur d'une étiquette d'adresse de source `config`), ou `{ "$value": littéral }` pour un texte littéral qui commence par `secret.` ou `config.` ; pas de liste dans un formulaire |
| `login.headers` | facultatif, 1 à 4 `{ name, template, encoding }` aux règles d'une clé composée (`authorization` permis ; `content-type` et `accept` fixés par Rust ; `encoding: "base64"` : §8.2) |
| `headers` | facultatif : en-têtes secrets joints au jeton à chaque appel (§8.2) |
| `login.token` | pointeur JSON du jeton dans la réponse, exigé |
| `login.expires_in`, `login.expires_at` | pointeur de la durée en secondes, ou de l'échéance (date RFC 3339 ou secondes Unix) ; l'un des deux au plus |
| `login.ttl_seconds` | 60 à 86 400, exigé : durée supposée quand la réponse n'en donne pas, plafond dans tous les cas |
| `logout` | facultatif : `{ method: "POST" | "DELETE", url }` (mêmes règles d'adresse), appelé au mieux avec le jeton en cours à la révocation ou la suppression de la connexion |
| `token_template` | gabarit de l'en-tête du jeton (§3), comme pour tout moyen appliqué en `bearer` |

### 8.2. En-têtes secrets joints à un jeton (lot M2)

Un moyen `oauth2_client_credentials` ou `session` peut poser, **en plus** de son jeton, des
en-têtes composés de valeurs saisies à la création de la connexion (Chorus Pro : jeton OAuth et
en-tête `cpro-account`, Base64 de `login:mot de passe` ; Bridge : identifiants du client et jeton
d'utilisateur). Aucune fonction du connecteur ne voit ces valeurs.

```json
{
  "kind": "oauth2_client_credentials",
  "apply": "bearer",
  "token_url": "https://api.fournisseur.example/oauth/token",
  "parts": ["login", "password"],
  "headers": [
    { "name": "x-account", "template": "{login}:{password}", "encoding": "base64" }
  ]
}
```

| Clé | Règle |
| :--- | :--- |
| `parts` | `oauth2_client_credentials` : 1 à 4 noms `snake_case` distincts, déclarés avec `headers`, chacun utilisé par un en-tête ; `session` : les parties du moyen (§8.1), dont un en-tête joint peut employer une partie que `login` n'emploie pas. Valeurs saisies (`credentials.parts`), rangées dans `lyxal_secrets` au chemin de la connexion, aucune en base |
| `headers` | 1 à 4 `{ name, template, encoding }` : nom en minuscules, ni réservé ni AWS, **jamais `authorization` ni l'en-tête du jeton** (`header` d'un jeton appliqué en `api_key_header`), sans répétition ; gabarit de 256 octets au plus dont les étiquettes `{partie}` sont des parties déclarées |
| `encoding` | facultatif, liste fermée : `base64` (Base64 standard avec remplissage de la valeur composée, UTF-8) ; valable pour tout en-tête composé (`headers` d'une clé composée, `login.headers`) |
| `apply` | `bearer` (gabarit `token_template` permis) ou `api_key_header` avec `header` |

Refusés : `parts` et `headers` sur tout autre moyen (`oauth2_code`, `bearer`, clés…), et sur un
moyen `oauth2_client_credentials` d'un connecteur à adresse choisie
(`CONNECT_AUTH_MODE_UNSUPPORTED`). Une connexion dont le moyen déclare des parties doit toutes
les saisir (`CONNECT_INVALID_PARAMETERS` sinon). Une valeur saisie hors ASCII n'est utilisable
que dans un en-tête encodé : posée telle quelle dans un en-tête, elle est refusée à l'appel.

**Jeton d'une personne ou d'un compte de service** (lot F6). `oauth2_code` et `oauth2_jwt_bearer`
acceptent aussi `parts` et `headers`. Les parties d'`oauth2_code` sont rangées avec le secret client de
l'application (`{ "client_secret": …, "developer_token": … }`), celles d'`oauth2_jwt_bearer` avec la clé
du compte de service (`credentials.parts` à la création). Partie jamais saisie :
`CONNECT_SECRET_UNAVAILABLE` avec son nom, rien n'est envoyé.

**`hosts`** (lot F6, facultatif) d'un en-tête joint : 1 à 8 noms d'hôtes. L'en-tête ne part que vers
eux ; vers les autres hôtes du connecteur le jeton part seul et les parties ne sont pas lues
(`developer-token`, pour `googleads.googleapis.com` seulement).

**En-tête d'un environnement de test** (Qonto exige `X-Qonto-Staging-Token` dans son bac à sable et le
refuse en production) :

* `"token_request": true` (moyen `oauth2_code` seulement) : l'en-tête part aussi avec l'échange du code, le
  renouvellement et la révocation, si le point appelé est l'un de ses `hosts` ;
* `hosts` vaut aussi pour un en-tête d'une clé composée (`composite_key`) ; un en-tête au moins reste sans
  `hosts`. Une partie que nomment les seuls en-têtes à `hosts` est facultative à la création de la
  connexion.

La partie manque alors que l'hôte appelé la demande : refus, rien n'est envoyé.

### 8.3. Signature HTTP de chaque requête (`request_signature`, lot M3)

Un moyen `oauth2_code` ou `oauth2_client_credentials` d'un connecteur à hôtes déclarés peut
exiger que chaque requête soit signée par la clé privée RSA de l'application, **en plus** de son
jeton. Aucune fonction du connecteur ne voit la clé ni ne pose les en-têtes de la signature.

```json
{
  "kind": "oauth2_code",
  "apply": "bearer",
  "authorize_url": "https://api.fournisseur.example/oauth/authorize",
  "token_url": "https://api.fournisseur.example/oauth/token",
  "request_signature": {
    "scheme": "http_signature_rsa_sha256",
    "key_id": "app.client_id",
    "digest": "sha-256",
    "request_id_header": "x-request-id"
  }
}
```

| Clé | Règle |
| :--- | :--- |
| `scheme` | liste fermée du binaire (famille `signature`) : `http_signature_rsa_sha256` (brouillon « HTTP Signatures », `rsa-sha256`) |
| `key_id` | liste fermée : `app.client_id` (identifiant du client de l'application, annoncé dans `keyId`) |
| `digest` | liste fermée : `sha-256` (`Digest: SHA-256=<Base64>` posé et signé quand la requête a un corps) |
| `request_id_header` | facultatif : nom en minuscules de l'en-tête d'un identifiant de requête (UUID v4) tiré par Lyxal, posé et signé ; ni réservé, ni `signature`, `digest`, `date`, ni l'en-tête du jeton ou d'un en-tête joint |

Composants signés, fixés par le schéma : `(request-target)`, `date`, `digest` (s'il y a un
corps), l'identifiant de requête (s'il est déclaré). Les en-têtes `signature`, `digest`, `date`
et celui de l'identifiant sont refusés à une fonction de requête. La demande de jeton n'est pas
signée. La clé (PEM PKCS#8 ou PKCS#1, RSA de 2048 à 4096 bits) se remet à l'application par
`PUT /api/v1/connect/apps/{id}/signing-key` ; sans elle, tout appel est refusé
(`CONNECT_SIGNING_KEY_INVALID`). Refusé : `request_signature` sur un autre moyen ou un
connecteur à adresse choisie (`CONNECT_AUTH_MODE_UNSUPPORTED`).

Cas enregistré d'une opération signée : `"connection": "oauth"` (`"auth_mode": "oauth2_code"`)
ou `"connection": "application"` (connexion d'application, §10) et
`"signature": { "key_id": "client-essai", "headers": "(request-target) date digest
x-request-id" }` (`key_id` : identifiant du client de l'application du banc) ; le rejeu range la
clé d'essai sur l'application du connecteur, puis vérifie la signature reçue par la clé
publique. `generate.py` écrit cette clé dans chaque cas d'un moyen qui déclare
`request_signature` (`digest` quand la requête attendue a un corps).

### 8.4. Champs supplémentaires de la demande de jeton (`token_params`, lot CM3)

Un fournisseur peut exiger, dans le formulaire de la demande de jeton d'une connexion
d'application (`grant_type=client_credentials`), un champ de plus que ceux de la RFC 6749.
Fintecture attend `app_id`, égal à l'identifiant du client déjà envoyé en `Basic` ; Shopify attend
`expiring=1` à l'échange du code (lot F5). Un moyen `oauth2_client_credentials` ou `oauth2_code` le
déclare :

```json
{
  "kind": "oauth2_client_credentials",
  "apply": "bearer",
  "token_url": "https://api.fournisseur.example/oauth/accesstoken",
  "default_scopes": ["pis"],
  "token_params": [{ "name": "app_id", "source": "client_id" }]
}
```

| Clé | Règle |
| :--- | :--- |
| `token_params` | 1 à 4 `{ name, source }` ou `{ name, value }`, noms distincts ; aucune autre clé, jamais les deux à la fois |
| `name` | nom du champ de formulaire : 1 à 64 minuscules, chiffres ou `_`, commençant par une lettre ; jamais un champ de la demande (`grant_type`, `scope`, `client_id`, `client_secret`, `assertion`, `client_assertion`, `client_assertion_type`, `code`, `code_verifier`, `redirect_uri`, `refresh_token`, `token`, `token_type_hint`) |
| `source` | liste fermée : `client_id` (identifiant du client de l'application de la connexion). **Jamais le secret, jamais une entrée ni la configuration** |
| `value` | texte fixe du connecteur (`"1"`) : 1 à 64 lettres, chiffres, `_`, `.` ou `-` ; ou, lot P10, une adresse HTTPS fixe (`audience` de TheFork, `"https://api.thefork.io"`) : 256 caractères au plus, hôte DNS en minuscules, ni adresse IP, ni port, ni identifiant, ni paramètre, ni fragment, ni étiquette. Jamais saisi ; simple champ du formulaire, jamais une destination |

Pour `oauth2_code`, les champs partent avec l'échange du code seulement, pas avec un renouvellement.

Les champs s'ajoutent au formulaire ; l'authentification du client (`client_auth` : `Basic` ou
formulaire) et les portées (`default_scopes`) ne changent pas. Sans `token_params`, la demande
est celle de la RFC. Refusé : `token_params` sur un autre moyen ou sur un connecteur à adresse
choisie (`CONNECT_AUTH_MODE_UNSUPPORTED` à la publication, règle `declaration` du contrôle du
paquet ; paquet refusé d'essai : `tests/fixtures/packages_refused/jeton_champ_secret`). Contrôle
en Rust : `src/token_params.rs` ; envoi : `lyxal_outbound::auth::oauth2::client_credentials`
(paramètre `extra`, recontrôlé avant tout envoi).

### 8.5. Champs secrets du corps (`body_key`)

Pour un service qui lit ses identifiants dans le corps de chaque requête, jamais dans un en-tête (Mews,
corps JSON ; Moodle, formulaire). Rust lit les valeurs saisies dans `lyxal_secrets` et les ajoute au
corps à l'envoi : ni l'adresse, ni les fonctions du connecteur ne les voient.

```json
{
  "kind": "body_key",
  "apply": "body_key",
  "parts": ["client_token", "access_token"],
  "body_key": {
    "format": "json",
    "fields": { "ClientToken": "client_token", "AccessToken": "access_token" }
  }
}
```

| Clé | Règle |
| :--- | :--- |
| `parts` | 1 à 4 noms `snake_case` distincts, valeurs saisies (`credentials.parts`), toutes rangées dans `lyxal_secrets` |
| `body_key.format` | `form` (`application/x-www-form-urlencoded`) ou `json` (objet) |
| `body_key.fields` | nom du champ → partie ; champs de premier niveau seulement, chaque partie une fois ; nom de 1 à 64 lettres, chiffres, `_`, `-` ou `.` |

* **Noms réservés** : ces champs sont refusés au contrôle du paquet dans les entrées, les paramètres, le
  corps et la pagination ; à l'exécution, une requête (fonctions propres comprises) qui les pose n'est pas
  envoyée (`CONNECT_REQUEST_INVALID`).
* **Forme du corps** : une opération appelée avec ce moyen a un corps de la forme déclarée ; en `form`, un
  corps `form` ou l'encodeur `form_brackets` ; un corps vide s'écrit `{}`. Sinon le paquet est refusé.
* **Opérations concernées** : celles dont `http.auth` nomme le moyen, ou qui ne nomment rien quand il est
  le seul du connecteur. Dans un connecteur à plusieurs moyens, les autres ne partent pas avec une
  connexion `body_key`.
* **Réponse** : une valeur que le service répéterait est remplacée par `[REDACTED]` avant toute lecture.
  Le corps envoyé n'est jamais journalisé ni rendu dans une erreur.

## 9. Ce que fait l'exécution

`ConnectClient::execute` (README, « Exécution d'une opération ») ; à savoir pour écrire un
connecteur :

* les entrées arrivent **validées** par le schéma de l'opération (valeurs par défaut appliquées) ;
* `config` est la configuration non secrète de la connexion, `account` son compte extérieur ;
* le secret est appliqué par Rust selon `apply` ; aucune fonction ne voit de secret ;
* compte de service (`oauth2_jwt_bearer`) : Rust signe l'assertion RS256 avec la clé lue dans
  `lyxal_secrets` (émetteur = adresse du compte, `sub` = utilisateur incarné de la connexion,
  portées de la connexion, audience = `token_url` déclaré), l'échange au `token_url` déclaré
  (jamais au `token_uri` du fichier de clé) et garde le jeton en mémoire par nœud ; une opération
  dont une portée manque à la connexion est refusée avant tout appel (`CONNECT_SCOPE_MISSING`) ;
* installation d'application GitHub (`github_app_installation`) : Rust signe le jeton JWT RS256
  de l'application (émetteur = identifiant de l'application de la connexion, `iat` une minute
  dans le passé, `exp` neuf minutes après) avec la clé PKCS#8 lue dans `lyxal_secrets`,
  l'échange au `token_url` déclaré rempli par l'installation de la connexion et garde le jeton
  d'installation en mémoire par nœud jusqu'à son échéance (moins une minute), redemandé après un
  `401` ;
* jeton de session (`session`) : Rust lit les parties dans `lyxal_secrets`, compose l'appel de
  connexion déclaré et l'envoie par `lyxal_outbound` (destination déclarée ; repris sur `429` seulement), garde
  le jeton en mémoire par nœud jusqu'à son échéance moins une minute (la moitié de sa durée s'il
  vit moins de deux minutes) ; un seul appel de connexion à la fois par connexion ; après un
  `401`, le jeton est oublié et redemandé une fois dans le budget d'essais ; identifiants
  refusés : plus aucun appel de connexion de ce nœud pendant 5 minutes, doublées jusqu'à 1 heure
  (`CONNECT_REMOTE_AUTH_FAILED` sans rien envoyer) ;
* gabarit de l'en-tête du jeton (`token_template`) : Rust compose la valeur de `authorization`
  et la pose en en-tête sensible ;
* en-têtes joints à un jeton (§8.2) : Rust lit les parties dans `lyxal_secrets` à chaque appel
  (jamais gardées en mémoire), compose les en-têtes et les pose avec l'en-tête du jeton en
  en-têtes sensibles ; après un `401`, le jeton est renouvelé sans relire les parties ; ces
  en-têtes sont refusés aux requêtes ; l'appel de connexion et la déconnexion d'un moyen
  `session` ne les portent pas ;
* clé composée (`composite_key`) : chaque en-tête déclaré est rempli par Rust avec les parties
  saisies (rangées ensemble dans `lyxal_secrets`) ; ces en-têtes sont refusés aux requêtes ;
* signature AWS (`aws_sigv4`) : `lyxal_outbound` signe chaque essai (requête canonique, en-têtes
  `x-amz-date`, `x-amz-security-token` avec un jeton de session, `x-amz-content-sha256` pour
  `s3`, `authorization`), la requête étant envoyée sous sa forme canonique ; ces en-têtes sont
  refusés aux requêtes ;
* reprises génériques de `lyxal_outbound` avant la lecture de la réponse : une lecture (et une
  écriture qui déclare `idempotency_header`) est reprise sur `429`, `5xx` et panne de réseau,
  une écriture seulement sur `429` ; une écriture qui reçoit un `5xx` est d'issue inconnue
  (`outcome_unknown`), jamais rejouée ;
* budget commun : 3 essais au plus, reprises demandées par la lecture de la réponse comprises ;
* `idempotency_header` : la même clé (celle de l'appelant, contrôlée par `lyxal_core`, sinon tirée
  au hasard) est envoyée à chaque essai ;
* pagination : la page suivante est remise telle quelle comme `page`, jusqu'au plafond de
  l'appelant (`max_pages`, 1 par défaut) et à celui de l'opération ; la page suivante non lue est
  rendue à l'appelant pour reprendre plus tard ; une pagination `continue_operation` appelle
  l'opération de suite avec la page pour entrées ;
* attente demandée par le fournisseur : `Retry-After` (secondes ou date), sinon l'en-tête déclaré par
  `rate_limit.wait` (§3), bornée à 60 s ;
* réponse compressée en `gzip`, même non demandée : décodée, la limite de taille portant sur le
  contenu décompressé ; tout autre encodage : `CONNECT_RESPONSE_INVALID` ;
* liste arrêtée par `pagination.max_rank` : `truncated: true` à côté de `next` ;
* corps binaire d'une réponse : `{ size, content_type, content_base64 }`, borné par la taille des
  réponses (4 Mio) ; les fichiers plus grands en flux vers `lyxal_storage` sont à venir ;
* chaque sortie et chaque erreur portent la version et les empreintes du paquet qui les a
  produites.

## 10. Les essais

**Banc SurrealQL** (`scripts/ci/test_lyxal_modules.py`) : la ligne `-- connecteurs: <id>, …`
installe les fonctions propres des paquets et définit `fn::test_connector_<id>()`, qui rend les
données du paquet telles que Rust les remet à la base (`{ connector, version, major, fingerprint,
header, operations, summaries, profiles, functions }`) ; un bloc de préparation installe le
connecteur comme `DefinitionInstaller` (`fn::connect_package_register`,
`fn::connect_definition_publish_begin`, `fn::connect_operations_register` pour toutes les
opérations, `fn::connect_definition_register`). Chaque connecteur a son fichier
`tests/connectors/<id>.test.surql`, joué **sous l'identité sans droits** :

```surql
-- lyxal-test: assertions
-- connecteurs: stripe
-- identité runner: { "id": "connect_runner:runner" }

-- test: customer_list : première page
-- en tant que: runner
RETURN fn::connect_declared_request(array::find(fn::test_connector_stripe().operations, |$o| $o.id = "customer_list"), { input: { limit: 20 }, config: {}, account: {}, language: "fr" })
    == { method: "GET", path: ["customers"], query: { limit: "20" }, headers: {}, auth: "default" };
```

Pour chaque opération : la requête rend **exactement** la description attendue, la réponse le
résultat attendu, erreurs du fournisseur et page suivante comprises ; chaque fonction propre,
aides comprises, est appelée au moins une fois (le banc le vérifie). Les fonctions déclarées du
module ont leur banc exhaustif (`tests/declarees.test.surql` : chaque liaison, corps, style de
pagination et d'erreur, Unicode, bornes). Aucun secret dans les essais.

**Cas enregistrés rejoués en Rust** : un fichier
`tests/fixtures/recorded/<id>/<opération>.json` par opération (et autant de cas
`<opération>.<cas>.json` que voulu : `client_list.404.json`, `client_list.429.json`), rejoué
contre un faux fournisseur local par `tests/it/execute.rs`
(`recorded_cases_*`, un test par groupe de connecteurs) ; l'opération est le nom du fichier avant
le premier point :

```json
{
  "connection": "static", "auth_mode": "bearer", "input": { "channel": "C1", "text": "Bonjour" },
  "request": { "method": "POST", "path": "/api/chat.postMessage",
               "headers": { "authorization": "Bearer jeton-essai" },
               "body_json": { "channel": "C1", "text": "Bonjour" } },
  "response": { "status": 200, "headers": { "content-type": "application/json" },
                "body": { "ok": false, "error": "channel_not_found" } },
  "error": "CONNECT_REMOTE_REJECTED"
}
```

`connection` : `static` (connexion par clé, `auth_mode`, `config`) ou `oauth` (connexion OAuth
aux portées `scopes`, jeton `jeton-essai`) ; `request` : méthode, chemin reçu par le fournisseur,
`host` (facultatif : hôte appelé, admis aussi dans `token.request` et `login.request`),
`query`, `headers`, `headers_present`, `body_json`, `body_form` ou `body_contains` ; `output` (et
`next`), la réponse portant `body` (JSON) ou `text` (corps servi tel quel : plusieurs parties) ; ou `error` (avec `provider_code`, facultatif : code du fournisseur attendu dans le
détail de l'erreur, type d'un rejet GraphQL) ; `requests` (facultatif, 1 par défaut) : nombre de requêtes attendues, la
réponse étant servie autant de fois (un `429` est repris trois fois par le transport avant
`CONNECT_REMOTE_RATE_LIMITED`) ; moyen `session` : `credentials.parts` (parties saisies du
cas) et `login` (`request` attendue et `response` servie de l'appel de connexion, joué une fois
par cas sur une connexion neuve ; jeton servi `jeton-session-essai`, échéance `{window_end}` remplacée au rejeu) ; `connection: "application"` (lots CM2 et CM3 : connexion d'application
`oauth2_client_credentials` à parties jointes ou à champs supplémentaires de la demande de
jeton) : application créée par le banc (client `client-essai`, secret `secret-client`),
connexion créée (avec `credentials.parts` quand le cas en porte) puis activée, demande de jeton
`token` (`request` : méthode et chemin attendus au point de jeton, et ce qui doit s'y trouver —
`headers`, `body_form` ou `body_contains`, par exemple `app_id=client-essai` ; `response`
servie, jeton `jeton-essai`), reçue une seule fois, sans aucun en-tête joint et jamais signée ; `auth_mode: "composite_key"` : `credentials.parts`. Le secret appliqué est toujours `jeton-essai` (ou `cle-essai`), écrit selon le gabarit `token_template` du moyen quand il en déclare un ; `auth_mode: "basic"` : identifiant `identifiant-essai` et mot de passe `mot-de-passe-essai`, en-tête `Authorization: Basic` attendu (lot C7 bis) ; un fichier
qui contient un motif de vrai jeton (`sk_live_`, `xoxb-`, `ya29.`, `eyJ`…) fait échouer l'essai.

**Libellés** : les opérations et les services portent leurs libellés `fr` et `en` dans le paquet
(décision L39) ; le nom, la description, les catégories et les déclencheurs sont des clés de
`seeds/connect_i18n.surql`.

`python3 -I scripts/ci/check_connectors.py` contrôle tous les paquets de `connectors/` et, pour
un connecteur généré (§11), la reproduction de la génération, les points à relire cochés, les
libellés français écrits et un cas enregistré au moins par opération. Il refuse aussi une opération
paginée qui offre un paramètre contraire à son curseur (`scripts/connect/paging_names.py` : `before`
ou `last` à côté de `after`, numéro de page à côté d'un jeton ou d'un décalage ; `before` et `after`
restent permis comme bornes de date à côté d'un numéro ou d'un jeton), et une liste suivie page par
page sans `max_pages`. Le générateur écarte lui-même ces paramètres et le note au rapport.

## 11. Générateur depuis OpenAPI, GraphQL, Discovery et Stone

`python3 -I scripts/connect/generate.py connectors/<id> [--spec description.json] [--check]`
écrit le paquet d'un connecteur depuis sa spécification (plan §6) ; il ne s'exécute jamais dans
Lyxal en marche, ne traduit rien et n'appelle ni réseau ni IA.

* **Entrées** : OpenAPI 3.0, 3.1 et 3.2 (lot P3 ; ses formes nouvelles non lues, comme la méthode
  `query`, arrêtent la génération) en JSON, ou en YAML si le module `yaml` (PyYAML) est installé
  (lecteur en C quand il est compilé ; sans PyYAML, la génération n'est pas rejouée, comme une
  spécification absente) ; une description recopiée compressée (`<nom>.<suffixe>.gz` :
  Microsoft Graph, 45 Mio en YAML) est lue décompressée et son empreinte est celle du contenu ;
  Swagger 2.0, converti ; GraphQL (schéma SDL `.graphql`, `.graphqls`, `.gql`, ou résultat
  d'introspection JSON) ; Google Discovery (`discovery#restDescription`) ; Dropbox Stone (fichier
  `.stone` ou répertoire de fichiers `.stone`) ; les réglages `connectors/<id>/generate.toml`.
  GraphQL, Discovery et Stone sont ramenés à une description OpenAPI 3 à extensions `x-lyxal-*`
  avant la lecture (README, « Décisions prises en PR G2 »).
* **GraphQL** : une opération par requête et mutation racine (clé `query <champ>` ou `mutation
  <champ>` dans `[names]` et `[exclude]` ; abonnements et champs dépréciés exclus), à l'adresse
  `[connector] base_url` + `[graphql] path` (défaut `graphql`) ; document minimal (champs
  scalaires et énumérations, objets du premier niveau développés, au-delà `{ id }`), à relire ;
  une entrée par argument ; pagination `graphql_cursor` d'une connexion (`pageInfo { hasNextPage
  endCursor }` et argument `after`, retiré des entrées) ; sortie : éléments d'une connexion, objet
  rendu par une mutation, sinon le champ ; erreurs `graphql_errors` (`user_errors` quand le
  résultat a `userErrors`). Noms : `<champ>_list`, `<champ>_get`, mutation en `snake_case`.
  **Résultats en union** (lot C6 bis, Swan ; réglages ci-dessous) : avec `[graphql]
  union_results`, une union est développée par fragments (`__typename`, puis `... on Membre`).
  Une requête rend l'union entière. Une **mutation** dont l'union réunit des succès et des rejets
  typés (membres reconnus par `rejections`) ne sélectionne que `__typename` et les succès, et
  déclare `errors.rejection` (pointeur du résultat, noms des succès ; lot F2, §5.1) : un rejet
  rendu dans un `200` sort en `CONNECT_REMOTE_REJECTED` avec le nom de son type, rien d'un rejet
  n'est sélectionné. Sa sortie pointe le champ du succès (son seul champ, sinon celui que nomme
  `[graphql.results]`) ; sans champ de succès unique, le membre de succès rendu sort entier
  (signalé au rapport). Deux fragments d'une même sélection ne gardent un champ de même nom que
  s'il a la même forme (règle de fusion des champs de GraphQL) : le second est écarté et signalé.
* **Discovery** : une opération par méthode (noms tirés de l'identifiant : `calendars.events.list`
  → `calendar_event_list`, service = première ressource) ; `{+nom}` remplacé par `flatPath` ;
  paramètres communs de Google non repris (sauf `[discovery] common_parameters`, ex. `fields`) ;
  erreurs `google` ; moyens OAuth écrits dans `[auth] entries` (le document ne donne pas les
  adresses). **Plusieurs documents** (connecteur `google`, PR V1-3) : un répertoire de documents
  Discovery (`--spec <répertoire>`, ou `[source] download` sur l'annuaire
  `discovery/v1/apis`) est réuni en une description ; chaque API garde son hôte et son chemin de
  base (`http.base_url` de chaque opération, hôtes ajoutés à `hosts`) ;
  `[discovery.apis.<fichier>]` donne le préfixe des noms (`name`), les ressources retenues
  (`only`, avec `only_reason` : le reste exclu et noté) et les ressources écartées des noms
  (`name_skip`, ex. `projects`, `locations`). **Portées** (`[discovery] scopes = "one"`) : les
  portées d'une méthode sont des alternatives ; une seule est exigée, la première de
  `[discovery] scope_order` que la méthode accepte (sinon une portée de lecture pour une lecture,
  jamais `cloud-platform`), les autres sont offertes (`offered_scopes`). **Médias**
  (`[discovery] media = true`) : une méthode qui accepte un envoi de contenu reçoit une variante
  `<nom>_upload` (`multipart_related`, `uploadType=multipart`, 4 Mio au plus) ; une méthode qui
  rend du contenu, une variante `<nom>_download` (`alt=media`, sortie binaire, portées
  `.metadata` écartées) ; une méthode sans réponse décrite dont le contenu est la réponse
  (export de Drive) rend directement le contenu (sortie binaire, sans `alt=media`).
* **Stone** : une opération par route (`POST /<espace>/<route>[_v<n>]` sous `[connector]
  base_url`, exigée ; noms `<espace>_<route>[_v<n>]` ; service = espace de noms) ; effet `read`
  pour une portée en `.read` ; routes `download` / `upload`, d'un autre hôte que `api` ou
  `is_preview` exclues ; suite `<route>/continue` en `continue_operation` ; erreurs `json_pointer`
  sur `/error/.tag` ; moyens OAuth écrits dans `[auth] entries`. La spécification est
  donnée par `--spec` ou par `[source] path` (chemin relatif au répertoire du connecteur ; une
  spécification tierce n'est pas recopiée dans le dépôt quand sa licence l'interdit).
* **Sorties** : `connector.json`, `services/<service>.json` (toutes les opérations non exclues :
  service complet), les cas enregistrés `tests/fixtures/recorded/<id>/` (§10) et le rapport
  `coverage.md` (titre, version et empreinte de la spécification lue, opérations couvertes et
  exclues, écarts, points à relire). `generate.toml` et `coverage.md` restent dans `connectors/<id>/` mais **hors du
  paquet** : ni la liasse embarquée, ni l'empreinte, ni `lyxal-connect-check` ne les lisent, et
  une publication à chaud qui les envoie est refusée (`layout`).
* **Merge-patch** (lot P12, systeme.io ; automatique, aucun réglage) : un corps décrit sous le seul type
  `application/merge-patch+json` déclare ce type dans `http.headers` ; décrit aussi en `application/json`, il part en JSON simple.
* **JSON:API** (lot C7 septies ; automatique, aucun réglage) : un corps
  `application/vnd.api+json` d'une seule ressource, `{ data: { type, id, attributes,
  relationships } }`, donne une entrée par attribut et par relation ; le gabarit du corps écrit
  l'enveloppe et `http.headers` déclare le type de contenu. `type` est fixe quand la description
  n'admet qu'une valeur, sinon c'est une entrée ; `id` est lié au dernier segment du chemin d'un
  `PATCH`, sinon c'est une entrée. Toute autre forme (liste, union, opérations atomiques, nom
  partagé par un attribut et une relation, attributs non décrits) garde son enveloppe : l'appelant
  écrit `data`, et le point `inputs` du rapport le signale. Une réponse JSON:API qui décrit
  `included`, ou dont l'opération déclare le paramètre `include`, est rendue entière. Suite des
  pages : `next_url` sur `/links/next` ; erreurs : `json_pointer` sur `/errors/0/code`. Une entrée
  à `null` vaut absente : un attribut n'est pas effaçable par `null`. Un attribut ou une relation
  obligatoire ne l'est que si `data.required` exige son conteneur ; sinon l'entrée est facultative,
  la contrainte (« fourni, il exige… ») est notée au point `inputs` et contrôlée par le
  fournisseur, et le conteneur sans valeur n'est pas envoyé (`$optional`). Exception : hors d'un
  `PATCH`, les attributs obligatoires le restent même si la description oublie d'exiger
  `attributes` (création ou suppression sans objet sinon), ce que le rapport note. Un document
  réduit à son `type` et à l'`id` du chemin s'écrit sans entrée de corps.
* **Réglages** (`generate.toml`) : `[graphql]` (`path`, `title`, `version`, `skip_connections` :
  connexions imbriquées jamais sélectionnées dans les documents, `page_size` : valeur par défaut
  de `first` des connexions de premier niveau ; `success_field` (lot C10 a, Linear : `"success"`) :
  nom du champ booléen non nul du résultat d'une mutation, lu en `success_code` — toute autre valeur
  que `true` est un refus — ; `union_results` : unions développées par
  fragments, `rejections` : expression régulière des membres de rejet d'une union de mutation
  (lus par `errors.rejection`, jamais sélectionnés),
  `[graphql.results]` : `"mutation <champ>" = "<champ du succès>"` pour rendre un seul champ d'un
  succès qui en porte plusieurs ; `edge_nodes` : nœuds des arêtes d'une connexion sélectionnés comme des objets de
  premier niveau (connexion sans `nodes`) ; `implementations` : expression régulière des
  implémentations d'une interface dont les champs propres sont sélectionnés par fragment ;
  `expand` : types toujours développés au-delà de la profondeur 2 ; `omit_fields` : champs
  `Type.champ` jamais sélectionnés (secrets) ; `[graphql.scalars]` : scalaire propre au schéma →
  `string`, `integer`, `number` ou `boolean`, à la place d'une valeur de taille bornée), `[stone]` (`title`,
  `version`), `[connector]` (`id`, `version` initiale, `stability`,
  `categories`, `documentation`, `base_url`, `host_suffixes`, `names_from`, `max_pages`, et
  `destination = "user_chosen"` (lot C9 a, WooCommerce) : adresse saisie à la connexion, `base_url` ne
  servant plus que d'adresse d'exemple des cas, ni elle ni ses hôtes n'étant écrits dans le paquet),
  `[source]` (`path`, `url`, `download`, `license`, `several_hosts` ; `download` : adresse HTTPS du fichier publié,
  lue seulement par `spec_watch.py --fetch`, §11.1 ; `form_json = true` : une description Swagger 2.0 qui
  décrit des champs de formulaire mais accepte le JSON est lue comme un corps JSON, les noms à crochets
  (`planning[date]`, `quantities[][unit_id]`) devenant des objets et des listes, ceux d'un `GET` des
  paramètres de requête : Mapotempo), `[services]` (`map` étiquette → service, `prefix` par
  préfixe de chemin, `files` nom du fichier source → service pour une API décrite en plusieurs
  fichiers, `labels`, `default` ; `[[services.pattern]]` : `regex` sur la clé de l'opération
  (`query products`, `mutation productCreate`, `GET /v2/cards`) et `service`, pour un schéma
  sans étiquette), `[paths.fixed]` (paramètre de chemin fixé à un segment
  littéral, ex. version `{Version}` de Meta : jamais une entrée ; ou, lot C9 a, à une étiquette du
  chemin de `base_url`, `AccountSid = "{account_sid}"` de Twilio), `[exclude]` (`"MÉTHODE /chemin" = "raison"`),
  `[labels_fr]` (opération → libellé français), `[labels_en]` (libellé anglais relu, à la place du
  résumé de la spécification quand il est absent ou trompeur), `[scope]` (périmètre d'une grande
  API : `reason` des opérations sans règle et règles `[[scope.rules]]` lues dans l'ordre, la
  première dont `path`, expression régulière, trouve tout le chemin (ou dont `tag`, expression
  régulière, trouve toute une étiquette de l'opération, lot C7 : API rangée par étiquettes comme
  Procore ; `path` et `tag` donnés ensemble sont tous deux exigés), et `methods` s'il est donné,
  décide : retenue, dans le service `service` s'il est donné, ou exclue pour sa raison avec
  `keep = false` et `reason` ; exclusions du périmètre comptées par raison dans `coverage.md`),
  `[auth] entries` (moyens écrits à la main), `[auth.operations]` (lot CM2 :
  `<opération> = "<apply d'un moyen de [auth] entries>"`, écrit dans `http.auth` : opération
  réservée aux connexions de ce moyen, refusée localement pour les autres — opérations de
  Bridge appelées avec le jeton d'un utilisateur ; opération inconnue, moyen absent ou moyen des
  cas incompatible refusés),
  `[inputs]` (`headers_omitted` : en-têtes jamais repris comme entrées ; `headers_fixed`
  (lot C12 a, Cal.com : `cal-api-version`) : en-têtes dont la description impose la valeur opération
  par opération (`default` ou `example` du paramètre), écrits tels quels dans `http.headers` au lieu
  d'être une entrée ; `skip_marked` :
  extensions `x-…` qui écartent une propriété des entrées comme `readOnly` (navigations
  `x-ms-navigationProperty` de Graph) ; `keep_marked` (`[inputs.keep_marked]`,
  `"MÉTHODE /chemin" = { <propriété> = "required" | "optional" }`) : propriétés marquées gardées
  malgré `skip_marked` pour une opération (navigations que le fournisseur exige ou accepte à la
  création : `members` d'une conversation ou d'une équipe de Graph), contrôlées par leur seule
  taille sérialisée (leurs membres portent des annotations que le schéma ne décrit pas) ;
  `odata_bind` (`[inputs.odata_bind]`, `"MÉTHODE /chemin" = { <navigation> = { many, required,
  max_items } }`) : liaisons OData `<navigation>@odata.bind` ajoutées au corps (entrée
  `<navigation>_odata_bind` : adresse de la ressource liée, ou liste d'adresses avec `many`) ;
  une opération inconnue, une propriété absente du corps ou une valeur mal formée arrête la
  génération ; `never_required` : propriétés jamais exigées
  (`@odata.type`) ; `comma_lists` : paramètre de requête liste `style: form` sans `explode` lu
  comme un texte à virgules (`$select`, filtres à plusieurs valeurs de Lucca), sans règle
  d'identifiant déduite du nom, exemple de la liste écrit `a,b` dans les cas ; une liste de noms à
  la place de `true` (lot C9 a, Typeform) désigne des paramètres déclarés éclatés que le service lit
  pourtant en texte à virgules, un nom inconnu étant refusé ; les valeurs admises restent
  contrôlées, par un motif, comme avec `comma_lists = true` et `comma_enums = true` ; une liste sans
  `explode` que ni `comma_lists` ni `bracket_lists` ne règle arrête la génération (envoyée en
  paramètre répété, le service n'en lirait souvent qu'une valeur, sans erreur) ; `query_omitted` :
  paramètres de requête jamais repris (curseur arrière `ending_before` de Stripe, la suite des
  pages n'allant qu'en avant), ou d'une seule opération sous son nom stable (`"<opération>:<nom>"`,
  lot C10 b), un membre d'un filtre `deepObject` s'écrivant `"<opération>:<nom>[<membre>]"`
  (opérateurs en double de Chargebee, une requête portant 64 paramètres au plus) ; une opération
  inconnue est refusée ; `[inputs.list_query]` (lot C7 quinquies, Mailjet :
  `{ <paramètre> = { type, minimum, maximum } }`, type `integer`, `string` ou `boolean` ; nom à
  crochets admis entre guillemets, `"page[number]"`) :
  paramètres de requête communs des listes que la description documente sans les déclarer
  (`Limit`, `Offset`, `Sort`), ajoutés aux `GET` dont le chemin finit par un segment littéral,
  sauf à l'opération qui déclare déjà ce paramètre et à celle que `[pagination.operations]` dit
  sans pagination (`style = "none"`, sous son nom stable déjà écrit dans `[names]`), nombre
  d'ajouts noté dans le rapport ; `skip_binary` (`true`, lot C7 quinquies, Front) : propriété de corps au
  format `binary`, ou liste de `binary`, non reprise en entrée à tout niveau (pièces jointes
  qu'un service déclare dans son corps JSON mais n'accepte qu'en `multipart/form-data`) ;
  `[inputs.body_omitted]` (lot C7 sexies, lemlist : `"MÉTHODE /chemin" = ["propriété", …]` ; lot
  C8 b, Zoom : `"objet/propriété"` pour une propriété d'un objet du corps, retirée de chaque
  élément si c'est une liste d'objets ; l'objet refuse alors toute clé inconnue, lot C9 a) :
  propriétés de premier niveau du corps de cette opération jamais reprises, ni en entrée, ni
  dans le corps envoyé, ni dans le cas (adresse de rappel `url` d'une étape de séquence) ; le
  schéma partagé avec d'autres opérations n'est pas touché ; une liste vide, une opération
  inconnue, exclue ou sans corps objet, une propriété absente ou exigée arrêtent la génération ;
  noté dans le rapport ; `empty_strings` : texte vide accepté dans les champs facultatifs
  sans longueur minimale des corps d'écriture, seule la longueur maximale contrôlée (Stripe :
  `""` efface la valeur) ; `untyped_values` (`true`) : valeur sans type déclaré admise sous
  tout type JSON (`allowed_types`), au lieu d'un objet ou d'une liste bornés par leur taille
  sérialisée (Lucca : valeur d'un attribut, texte, nombre ou objet), noté dans le rapport ;
  `mixed_items` (`true`, lot C12 a, Attio) : listes au choix dont les éléments n'ont pas le même
  type d'une forme à l'autre (adresses en texte, ou objets), chaque élément admis sous l'un de ces
  types, au lieu de la première forme seule ;
  `typed_texts` (`true`, lot P3, GoCardless) : champ « entier ou texte », ou « booléen ou texte
  `true` / `false` », lu sous sa seule forme typée (un montant en centimes est alors contrôlé comme un
  entier), et champ « texte ou liste » sans éléments décrits lu comme un texte à virgules ;
  `merge_alternatives` (`true`) : partie d'un `allOf` qui n'est qu'un `oneOf` / `anyOf` d'objets
  décrits lue comme les propriétés de toutes ses formes, aucune exigée (Sendcloud : commande
  désignée par son identifiant ou par son numéro) ; `"all"` (lot C9 a, Zendesk) y ajoute le schéma qui
  n'est qu'un choix d'objets : une propriété n'est exigée que si toutes les formes l'exigent, et une
  forme sans type qui ne fait que décrire ou exiger des propriétés d'un objet en est une ; une
  propriété décrite autrement par deux formes (`true` et `"all"`) garde les valeurs admises et les
  bornes les plus larges des deux (lot C10 a, Intercom : `type` vaut `user` ou `admin`) ;
  `numeric_texts` (lot C8 a, Calendly) :
  propriétés dont la liste de valeurs est faite d'entiers écrits en texte (`enum: ["1"]`) alors
  que le service attend des nombres, lues et envoyées en entiers, un nom sans telle liste étant
  refusé ; `integers` :
  paramètres de requête déclarés en texte lus comme entiers, bornes `minimum` et `maximum` du
  schéma texte gardées, sinon celles de `[inputs.integer_bounds]` (`<paramètre> = { minimum,
  maximum }` : rang `debut` de l'Insee compté depuis 0), sinon entier positif ; `max_depth` : niveaux d'objets
  décrits champ par champ, 4 par défaut et au plus, un objet plus profond n'étant contrôlé que
  par sa taille sérialisée ; `deep_object` : paramètre de
  requête `style: deepObject` déplié, membres simples d'un objet en `nom[membre]`, liste en
  `nom[]` ; `form_objects` (lot C3, Melodi) : paramètre de requête objet de style `form` éclaté,
  une entrée et un paramètre de requête par membre simple déclaré, au nom du membre, un membre
  non déclaré n'étant jamais une entrée ; `bracket_lists` (lot C4, Sellsy) : liste de requête que la
  description déclare `nom` et que le service lit sous `nom[]`, écrite à crochets, l'entrée gardant
  le nom simple ; « une valeur ou une liste » (`oneOf`, lot C9 a, ActiveCampaign) devient une
  liste ; un nom qui ne désigne aucune liste est refusé ; `free_objects` (lot
  C4, Axonaut) : propriétés objets à clés libres (champs personnalisés dont la description ne
  déclare qu'un nom d'exemple), bornées par leur taille sérialisée, un nom inconnu étant refusé ;
  `base64_content` (lot F1, Chorus Pro) : propriétés de texte qui portent le contenu d'un fichier
  en Base64 et que la description déclare sans format : règles `max_length` de 4 000 000 de
  caractères (un fichier de 3 000 000 d'octets, sous la limite de 4 Mio du corps d'une requête)
  et `base64` du Core à la place de la limite par défaut des textes (4 096), noté au rapport, un
  nom inconnu étant refusé ;
  une liste de libellés déclarée pour un entier ou un nombre, dont aucune valeur ne se lit comme
  un nombre (« 1: Debit »), n'est pas reprise : type seul contrôlé, noté dans le rapport ; des
  valeurs admises déclarées sur un tableau au lieu de ses éléments (lot C5, Factorial : `type:
  array` avec `enum` et `items` sans `enum`) sont lues comme celles des éléments (`each`), noté
  dans le rapport, une énumération de tableaux restant celle du tableau ; un schéma `type: date`, inconnu d'OpenAPI, est lu comme un texte
  au format date ; `form_texts` (lot C10 b) : listes et objets d'un formulaire que le service lit en un
  seul texte (destinataires séparés par des virgules, variables en JSON de Mailgun ; `metadata` de
  Chargebee), donnés et envoyés comme un texte ; `single_items` (lot C10 b, Zoho CRM) : propriété liste
  du corps dont l'entrée n'est qu'**un** élément, exigé, le corps portant une liste d'un élément — pour
  un service qui rend un résultat par élément dans un `2xx` : le code de cet élément se lit alors par
  `success_code` ; un nom inconnu est refusé dans les deux cas ; `single_root` (`true`, lot P9, Beds24) :
  même règle quand le corps **est** une liste d'objets : les entrées sont les propriétés de l'élément), `[body] form_encoder` (`"form_brackets"` : corps de formulaire encodé à crochets par
  Rust, objets et listes gardés : Stripe), `[body] multipart_as_form` (`true`, lot C10 b, Mailgun :
  corps décrit en `multipart/form-data` envoyé en formulaire simple quand il n'exige aucun fichier ;
  fichier facultatif non repris, fichier exigé : opération exclue ; à n'employer que si le service
  accepte les deux), `[pagination]` (`[pagination.operations]` par opération ;
  `max_pages` y fixe le plafond d'une seule liste, lot C9 a : recherches de Freshdesk), `[errors]` (style et pointeur du code, par défaut ou par opération), `[output]`
  (`operations` : sortie propre d'une opération, `{}` pour la réponse entière ; `envelope` : propriétés
  de l'enveloppe des listes propres au fournisseur, `["status", "timestamp"]` de Boxtal ;
  `list_keys` : seules clés de liste projetées par une lecture, `["value"]` des collections de
  Graph ; règle ci-dessous, « Sortie »), `[permissions]` (table des permissions du fournisseur,
  format de Kibali de Microsoft Graph : `path` relatif au connecteur, `.gz` permis, `url`,
  `license`, `aliases` (paires de préfixes de chemin équivalents, `/me` ↔ `/users/{id}`) ; pour
  une description qui ne déclare aucune portée : permission déléguée de moindre privilège
  (`least=DelegatedWork`, sinon la plus étroite) exigée par l'opération, lue pour son chemin, son
  alias, ou sa collection parente ; les autres permissions déléguées du chemin et ses
  `AlsoRequires` offertes au moyen `oauth2_code` (`offered_scopes`, 500 au plus), jamais à
  `oauth2_client_credentials` (portée `.default`, aucune portée contrôlée à l'appel) ; chemin
  absent de la table : aucune portée exigée ; empreinte de la table notée dans `coverage.md`),
  `[scopes]` (et `scopes_any` : portées d'une même exigence données comme des
  alternatives, une seule exigée), `[writes] idempotency_header` (de toutes les écritures, ou des
  seules écritures nommées par `idempotent`, lot C9 a : création d'un ticket Zendesk) et `sensitive` (lot C4 : noms d'écritures que ni la méthode ni le
  chemin ne désignent, ajoutés au point à relire `sensitive` ; nom inconnu ou lecture refusés), `[rate_limit]`, `[test]`, `[whoami]`, `keep`
  (opérations écrites à la main, gardées telles quelles), `[headers]` (en-têtes littéraux ajoutés
  à chaque opération : version de l'API, type accepté ; jamais un en-tête réservé ni une
  liaison), `[effects]` (`"MÉTHODE /chemin" = "read"` ou `"write"` : effet imposé, ex. lecture
  par `POST`), `[cases] auth` et `config` (configuration de la connexion des cas : étiquettes
  d'adresse, écrites aussi pour une connexion OAuth et données à sa connexion de rejeu ;
  `auth = "session"` : chaque cas reçoit `credentials.parts`, valeurs fictives `<partie>-essai`,
  et l'appel de connexion `login` composé depuis le gabarit du corps déclaré, les champs
  `config.<champ>` étant lus dans `[cases] config`, avec la réponse servie : jeton au pointeur
  déclaré, `expires_in` = `ttl_seconds` ou `expires_at` = `{window_end}` ; pointeur mal formé
  ou champ de configuration absent refusés ; en-têtes joints du moyen, `headers`, attendus
  dans la requête de chaque cas, encodage Base64 compris, et `login.headers` dans l'appel de
  connexion ; `auth = "oauth2_client_credentials"` d'un moyen à parties ou à `token_params` :
  cas de forme `connection: "application"`, avec `credentials.parts` s'il y a des parties et la
  demande de jeton `token` servie — les champs de `token_params` y sont cherchés
  (`body_contains` : `<champ>=client-essai`), une source hors de `client_id` étant refusée ;
  `auth = "composite_key"` (lot C7 sexies, Algolia) : chaque cas reçoit `credentials.parts`
  et attend dans sa requête les en-têtes composés du moyen ;
  moyen qui déclare `request_signature` : clé `signature` de chaque cas, §8.3),
  `[cases.replace]` (`"texte de l'exemple" = "texte fictif"` : remplacement dans les entrées et
  les réponses des cas, le plus long d'abord, pour qu'aucune donnée personnelle d'un exemple
  n'entre dans le dépôt ; un texte absent de tous les exemples est refusé ; nombre noté dans le
  rapport ; un entier d'exemple hors de l'intervalle signé de 64 bits, identifiant `uint64`, est
  écarté des cas au profit de la valeur minimale du schéma, lot C7 ter : SurrealDB le lirait
  comme un flottant arrondi ; une borne entière déclarée hors de ce même intervalle est écartée,
  et l'exemple d'une liste à virgules s'arrête aux valeurs qui tiennent dans 4 096 caractères,
  lot C8 a ; le schéma écrit à côté de la référence d'un paramètre,
  `{"$ref": …, "schema": {"default": 1}}` d'OpenAPI 3.1, complète celui du paramètre référencé
  au lieu de le remplacer, et une liste de valeurs admises d'un texte toutes écrites entre
  guillemets les perd, lot C7 quater ; quand `[output.operations]` déclare le pointeur d'une
  liste paginée et que l'exemple de réponse n'y porte pas une liste, le cas y met une liste —
  l'objet d'exemple, sinon vide — et le rapport le note, lot C7 quinquies ; un paramètre de chemin
  déclaré sans schéma ni contenu est lu comme un texte, noté dans le rapport, lot C7 quinquies ; un
  corps décrit sous le seul type `*/*` est lu comme du JSON, lot C8 c, Typeform), `[inputs] plain` (noms d'entrées sans règle d'identifiant déduite du nom : texte
  libre à nettoyer, adresse d'établissement, pays en toutes lettres ; format de date écarté aussi
  pour ces noms, lot C3 : filtres « opérateur.valeur » des tables PostgREST de la BDNB), `[inputs] open_values`
  (lot C7 : noms de propriétés dont la liste de valeurs déclarée n'est pas reprise, type seul
  contrôlé et noté dans le rapport — « liste » d'une phrase qui renvoie à un référentiel, unités
  de mesure de Procore ; une liste qui contient un texte vide ou fait d'espaces n'en a pas besoin :
  elle devient une règle `enum_any`, qui admet ce texte et garde le contrôle des valeurs, là où la
  règle `enum` du Core la refuse, lot C8 c), `[inputs.text_lengths]` (lots C8 b et C8 c, corps d'un courriel ou d'un message : `champ = longueur`, de
  4 097 à 1 000 000 : longueur admise d'un texte du corps que la description ne borne pas, 4 096
  sinon ; à toute profondeur, noté dans le rapport ; un `maxLength` déclaré l'emporte, un nom jamais
  rencontré est refusé), `[output] binary`
  (`true` : réponse de succès dont tous les types sont non textuels, PDF, image,
  `application/octet-stream`, rendue `{ size, content_type, content_base64 }`, notée dans le
  rapport), `[cases.input.<opération>]` (entrées du cas fixées quand l'exemple
  de la spécification contredit son propre schéma ; noté dans le rapport ; un exemple de
  paramètre contraire à son schéma, type ou énumération, est écarté du cas et noté),
  `[inputs.defaults.<opération>]` (`<entrée> = valeur` : texte, nombre ou booléen ; paramètre
  rendu facultatif avec cette valeur par défaut, pour une opération d'essai appelable sans entrée
  (zone `metropole` des jours fériés) ; une entrée inconnue arrête la génération ; noté dans le
  rapport), `[inputs.patterns]` (`<paramètre> = "^…$"` : motif d'un paramètre de chemin, de
  requête ou d'en-tête qui remplace celui de la description, pour toutes les opérations où il
  apparaît ; motif ancré, la règle `regex` du Core cherchant le motif dans la valeur ; compilé,
  sans anticipation ni référence arrière, refusées par SurrealDB ; un paramètre jamais rencontré
  ou qui n'est pas un texte arrête la génération ; il l'emporte aussi sur le format déclaré, UUID par
  exemple ; noté dans le rapport : codes INSEE et de
  département de la Corse de l'API Carto, longitudes négatives de la Géoplateforme),
  `[inputs.body_patterns]` (`<champ> = "^…$"` : même remplacement pour un champ de corps, à tout
  niveau, nommé comme dans la description et qui y porte un motif ; mêmes contrôles ; numéro de
  voie de l'Urssaf, écrit avec une anticipation), `[paths]
  trailing_slash` (`true` : barre oblique finale d'un chemin de la description gardée,
  `http.trailing_slash`, et attendue dans les cas ; Django REST Framework, RNB),
  `[inputs.maximums]` (lot C12 a, BambooHR : `"<opération>.<entrée>" = 200`, plus grande valeur d'un
  entier de requête que la description n'écrit que dans son texte ; une taille de page au-delà du
  maximum du service couperait la suite d'une pagination par rang ; une entrée inconnue, qui n'est
  pas un entier ou déjà bornée plus bas est refusée),
  `[inputs.list_lengths]` (lot C11 a, Klaviyo : `"<opération>.<champ>.<champ>" = 1`, nombre
  d'éléments admis d'une liste d'un corps, 1 au moins, pour un travail à plusieurs éléments dont la
  réponse ne rend aucun résultat par élément ; une liste jamais rencontrée arrête la génération), `[paths]
  skip_external` (lot C11 a, Grist : raison pour laquelle les chemins décrits par un `$ref` vers un
  autre fichier, absent de la description, sont exclus ; sans ce réglage la génération s'arrête, et
  un réglage sans chemin concerné l'arrête aussi), et en dernier la
  table `[names]`, tenue par le générateur.
* **Extension collée à un paramètre** : `{annee}.json` se déclare comme `{name}:batchUpdate` de
  Google, segment composé `{ "join": ["input.annee", ".json"] }` ; de même un paramètre au milieu
  d'un segment (`{contentType}-ids` de 360Learning, `by-{kind}`). Un segment à plusieurs
  paramètres arrête la génération.
* **Paramètre de chemin absent du chemin** : retiré et noté dans le rapport (`id` à côté de
  `/proposals/{code}`, Wedof) ; écrit autrement que l'étiquette (« Workorder ID » pour
  `{workorder_id}`, Yuman), il en prend le nom. Toute entrée que ni la requête ni la pagination
  n'emploient arrête la génération.
* **Listes de Swagger 2.0** : paramètre de requête `type: array` en `collectionFormat` `csv` (par
  défaut) ou `multi` converti en `style: form` sans ou avec `explode` ; avec `[inputs]
  comma_lists`, la liste `csv` est lue comme un texte à virgules (API Géo).
* **Codes de réponse YAML** : `200:` sans guillemets, lu comme un entier, ramené au texte comme en
  JSON.
* **Adresse à étiquettes** : un hôte de `base_url` à étiquettes (`https://{account}.ilucca.net`
  de Lucca) n'est jamais rangé dans `hosts.exact` : il est couvert par `host_suffixes`, contrôlés
  à chaque appel ; les règles des étiquettes (`address_labels`) s'écrivent dans `connector.json`
  et sont gardées par la régénération. Un choix fermé peut suivre l'étiquette
  (`https://{account}.{environment.domain}`) : ses domaines sont écrits dans `host_suffixes`.
* **Motifs sans espace en tête ni en fin** : `^(?!\s)[…]+(?<!\s)$` (Yousign) réécrit
  `^[…sans espace](?:[…]*[…sans espace])?$`, l'anticipation étant refusée par SurrealDB ; noté
  dans le rapport ; toute autre anticipation ou référence arrière reste un motif à relire.
* **YAML** : dates et horodatages d'une description YAML gardés en texte tels qu'écrits (aucune
  conversion en date par le lecteur) ; un `=` seul est un texte (lot C9 a, Zendesk).
* **Plusieurs fichiers** : une API décrite par plusieurs descriptions OpenAPI 3 (HubSpot : une
  par API) se lit dans un répertoire (`--spec <répertoire>` ou `[source] path`) : descriptions
  réunies (composants préfixés par le nom du fichier, portées des moyens OAuth réunies, opération
  déjà décrite par un fichier précédent gardée et notée, une seule adresse exigée, ou des
  adresses HTTPS du même hôte : adresse réunie au plus long chemin commun, chemins de chaque
  fichier préfixés par le reste du chemin de son adresse, sans barre finale — Géoplateforme :
  `/geocodage`, `/geocodage/completion`, `/recherche`) ; avec `[source] several_hosts` (lot C9 a,
  Twilio : une API par hôte), chaque opération garde l'adresse HTTPS de sa description ; fichiers
  compressés `.json.gz` admis ; empreinte : SHA-256 de la liste triée
  « nom:SHA-256 » des fichiers.
* **Noms stables** : `<ressource>_<action>` dérivé du chemin et de la méthode (segments de
  version `v1`, `v2.1` et datés `2026-09` écartés) (`GET
  /customers/{id}` → `customer_get`, `POST /invoices/{id}/send` → `invoice_send`) ; chaque nom
  est inscrit dans `[names]` à la première génération et n'en change plus (le modifier à la main
  est un renommage, donc une rupture).
* **Filtres d'intervalle** (lot C9 a, Twilio) : `DateSent<` et `DateSent>` donnent les entrées
  `date_sent_before` et `date_sent_after` ; deux paramètres d'une opération qui donneraient la même
  entrée arrêtent la génération.
* **Entrées** converties en règles de `lyxal_core` (§5) : longueurs, `pattern` → `regex`,
  formats `email`, `uri`, `date`, `date-time`, `ipv4`/`ipv6`, `byte`, bornes, `enum`, tableaux,
  objets imbriqués jusqu'à 4 niveaux (`[inputs] max_depth`) puis `max_serialized_length` (aussi pour un objet dont toutes les propriétés sont en lecture seule), `allOf`/`oneOf`/`anyOf` (une
  seule forme : retenue ; jour ou jour et heure, `date` et `date-time` au choix (lot P2, Close) : les
  deux écritures admises par un motif ; formes d'objets : la plus large, `max_serialized_length` ; formes
  mêlées dont un scalaire, ou types déclarés ensemble `type: [string, object]` dont un scalaire : `allowed_types`, types admis seulement ; signalé), identifiants propres (`iban`, `siret` par la clé de Luhn sur 14 chiffres, `phone`…) déduits du nom et
  signalés ; un format `uuid`, `date` ou `date-time` contredit par l'exemple de la spécification est écarté et noté. Un `oneOf` de `const` est lu comme une énumération. Une règle absente du Core est notée dans le rapport, jamais ajoutée (ainsi un UUID en
  texte passe par `regex`, la règle `uuid` n'acceptant qu'un UUID natif).
* **Effet** : `read` pour `GET`, `write` sinon (une lecture par `POST` : recherche, lecture
  par lot, aperçu, est déclarée par `[effects]` ; sa réponse se rend entière par
  `[output.operations]` vide quand la liste extraite perdrait le total, le curseur ou les échecs
  partiels) ; `idempotency_header` quand la spécification
  déclare l'en-tête (`Idempotency-Key`) ; écritures de suppression, de paiement ou de
  remboursement marquées sensibles dans le rapport.
* **Sortie** (lot F3) : une réponse qui est un objet à un seul tableau est réduite à ce tableau
  (`{ pointer, key }`) si la liste est désignée (`[output.operations]`, `list_keys`, GraphQL), si
  l'opération est paginée d'après sa propre description ou son réglage propre (un
  `[pagination] default` ne suffit pas), ou si toutes les autres propriétés sont l'enveloppe de la
  liste (page, compte, réussite, reconnues par nom et type, ou nommées par `[output] envelope`).
  Sinon elle est rendue **entière**, avec dans le rapport le nom des propriétés que la réduction
  aurait perdues. Les secrets d'une réponse demandent un choix explicite (§11.2).
* **Forme d'une réponse** (lot F5) : `output.format` tiré du contenu décrit (`text/*` et XML : `text` ;
  PDF, image, archive : `binary` ; succès sans contenu décrit : `any`, listé au rapport) ;
  `[output] undescribed = "json"` quand la documentation montre du JSON partout, `[output.formats]`
  par opération.
* **Taille et plafond des listes** (lot F5) : `size` n'est déclaré que si l'entrée de taille a un
  maximum, celui de la description ou `[pagination] size_max` (documenté) ; `short_pages = true` : le
  service rend moins que demandé ; `max_rank` : rang refusé par le service. Une pagination par
  `total` et numéro de page sans maximum arrête la génération.
* **Chemin sous l'adresse saisie** (lot P1) : `[paths] prefix = "/api/explore/v2.1"`, posé devant
  chaque chemin de la description quand l'adresse est saisie à la connexion (`destination =
  "user_chosen"`, refusé sinon) : la personne ne donne que l'adresse du site, et les noms des
  opérations viennent des chemins de la description.
* **Encodage double** (lot F5) : `[paths] double_encode = ["meetingId"]`, paramètres de chemin.
* **Pagination sans liste désignée** (lot F3) : `offset_limit`, `page_number` et `stop_on_empty`
  comptent les éléments de la page ; sans `output`, sans `items` et sans réponse en tableau, la page
  suivante ne serait jamais demandée : la génération **s'arrête** et nomme les opérations. Désigner
  la liste, ou déclarer `style = "none"`.
* **Portées** : celles de l'exigence de l'opération ; exigences alternatives (une seule suffit) :
  portées communes seules exigées, les autres écrites dans `offered_scopes` des moyens OAuth
  (demandables à l'autorisation, exigées par aucune opération) ; `[scopes]` impose les portées
  d'une opération.
* **Pagination et erreurs** : styles existants seulement (§5), reconnus par motifs (`cursor`,
  `starting_after`, `page_token`/`nextPageToken`, `page`/`per_page`, `offset`/`limit`, en-tête
  `Link`, champ `next` en adresse) ; erreurs par le pointeur du code dans le schéma d'erreur
  (`json_pointer`) ou `http_status`. Un cas non reconnu reste `none` et est signalé.
* **Déclencheurs par interrogation** : proposés dans le rapport pour les listes à filtre de date
  (`created[gte]`, `updated_since`…), jamais générés (ils demandent une fonction de réponse
  propre, §15). **Webhooks** : lus (`webhooks`, `callbacks`) et listés ; la vérification et le
  cycle de vie s'écrivent à la main (§14).
* **Exclusions automatiques** : `HEAD`, `OPTIONS`, `TRACE`, opérations dépréciées, corps autre que
  JSON ou formulaire, corps sur `GET` ; listées dans le rapport avec leur raison.
* **Cas générés** : un cas par opération (entrées tirées des exemples, sinon valeur minimale
  conforme ; requête attendue calculée par le générateur indépendamment des fonctions déclarées ;
  réponse tirée des exemples), plus un `404` et un `429` pour la première opération de chaque
  service. Aucun secret : une valeur d'exemple à l'allure d'un vrai jeton (`ghp_`, `github_pat_`,
  `ntn_`, `sk_live_`, `whsec_`, `ory_at_`, `shpat_`, `AKIA`…) est remplacée par `jeton-exemple`.
* **Régénération** : la version de la spécification lue est notée ; le rapport donne les écarts
  (opérations ajoutées, retirées, modifiées, entrées obligatoires ajoutées) et la version du
  connecteur change : en `0.y.z` (pré-production), une rupture (opération retirée ou renommée,
  entrée obligatoire ajoutée) donne `0.(y+1).0`, un ajout ou une modification compatible
  `0.y.(z+1)` ; après `1.0.0`, majeure et mineure. Les opérations écrites à la main (fonctions
  propres, `keep`), les déclencheurs et les cases déjà cochées du rapport sont gardés.
* **Relecture** (plan §6.3) : `coverage.md` liste les points à relire (`- [ ]`) : moyens
  d'authentification et portées, règles déduites, règles manquantes du Core, exclusions,
  pagination non reconnue, libellés français, débit, licence, écritures sensibles, déclencheurs
  proposés, webhooks. Chaque point relu se coche `- [x]` (gardé à la régénération tant que son
  texte ne change pas).
* **Libellés français** : écrits dans `[labels_fr]` par la personne ou l'agent qui relit, avec le
  glossaire `scripts/connect/glossaire.toml` ; un libellé manquant est écrit « (à traduire) »
  suivi du libellé anglais, que la CI refuse.
* **CI** (`scripts/ci/check_connectors.py`) : génération reproduite à l'identique
  (`generate.py --check` ; non rejouée si la spécification n'est pas dans le dépôt), aucun point
  non coché, aucun libellé « (à traduire) », chaque opération avec au moins un cas, aucun cas
  d'une opération inconnue, aucune adresse hors de `hosts` (hôtes absents compris). Essais du générateur : `scripts/connect/tests/test_generate.py`,
  `test_graphql.py`, `test_discovery.py`, `test_stone.py`, `test_secrets.py`.

Preuve de bout en bout : `connectors/test_openapi/` (connecteur d'essai, hôte
`api.atelier.lyxal.test`), généré depuis `tests/fixtures/openapi/test_openapi.json`, écrite pour
les essais ; `connectors/test_graphql/`, `test_discovery/` et `test_stone/` (hôtes
`api.vitrine.lyxal.test`, `api.agenda.lyxal.test`, `api.coffre.lyxal.test`), générés depuis
`tests/fixtures/graphql/`, `tests/fixtures/discovery/` et `tests/fixtures/stone/` ; leurs cas sont
rejoués par `tests/it/execute.rs`. Essais du générateur : `scripts/connect/tests/`.

**Réglages du lot F6.** Chacun corrige ce que la description tait ou dit mal ; la preuve (page de
l'éditeur) est écrite en commentaire. Un réglage jamais rencontré arrête la génération.

| Réglage | Effet |
| :--- | :--- |
| `[inputs.required]`, `[inputs.not_required]` | champs exigés, ou non, malgré la description |
| `[inputs.values]` | valeurs admises d'un champ (sans « UNSPECIFIED » de Google) |
| `[inputs.added."MÉTHODE /chemin"]`, `[inputs.fixed."…"]` | propriété du corps ajoutée (schéma OpenAPI) — nommée aussi par `[inputs.body_omitted]`, elle remplace celle de la description, exigence comprise —, ou fixée et jamais demandée à l'appelant ; `[inputs.fixed."*"]` : fixée dans chaque opération qui décrit la propriété (`Client` de Mews) |
| `[inputs.body_types]` | corps d'un type dérivé (`fileAttachment` d'une pièce jointe) : un seul, `@odata.type` fixé ; plusieurs, exigé parmi eux |
| `[inputs.requires]` | champ → champs exigés avec lui (`input.requires`) |
| `[inputs] free_bodies`, `[inputs.object_sizes]` | corps à clés libres ; taille permise d'un objet |
| `[[inputs.headers]]` | en-tête d'entrée : `header`, `operations` (expression sur tout le nom), `service`, `required`, `pattern`, `values`, `max_length`, `default` |
| `[output] keep`, `empty_lists`, `[output.headers.<opération>]` | `output.keep`, `output.empty` (toujours pour Google Discovery), `output.headers` |
| `[errors] partial` | propriétés de réponse qui disent un refus partiel |
| `[redirect]` | `operations` et `suffixes` (`http.redirect`) |
| `[pagination.resume]` | `path`, `input`, `keep` : reprise d'une lecture delta ; le motif de l'adresse est tiré du chemin de chaque opération (littéraux sans casse, identifiants `/x` ou `('x')`), jamais écrit à la main. `namespace` : espace de noms facultatif devant la fonction ; `aliases` : autres formes du premier segment (`me` → `users/{id}`) ; `[pagination.resume.paths]` : autres chemins documentés d'une opération |

Sans réglage : `scopes_any` (§4) est écrit pour Google Discovery et pour une table des permissions
(`[permissions]`), qui disent chacune que l'une des portées suffit ; un objet dont la seule propriété est `@odata.type` (type de base) est borné par
sa taille au lieu de refuser ses types dérivés.

### 11.1. Tableau de bord et suivi des spécifications (PR G3)

Deux outils hors exécution complètent le générateur ; ni l'un ni l'autre n'écrit dans le dépôt
ni n'est appelé par Lyxal en marche.

**Tableau de bord** : `python3 -I scripts/connect/coverage.py [--json] [--output FICHIER]` lit tous
les paquets de `connectors/`, les rapports `coverage.md` et les cas enregistrés, et rend :

* par connecteur : version, origine (spécification et son entrée, ou écrit à la main), version et
  empreinte de la spécification notées à la dernière génération, opérations déclarées (générées,
  écrites à la main et gardées, exclues), opérations rejouées par au moins un cas, points à relire
  non cochés, écarts depuis la génération précédente ;
* par entrée (OpenAPI, Swagger 2.0, GraphQL, Google Discovery, Dropbox Stone, écrit à la main) :
  connecteurs, opérations déclarées, générées et exclues ;
* les **anomalies** : connecteur généré sans rapport ou à rapport illisible, version ou compte
  d'opérations du rapport différents du paquet, empreinte non notée, opération d'un connecteur
  généré sans cas enregistré. Sortie 1 s'il y en a, 2 si un paquet est illisible.

La relecture (plan §6.3) s'y suit : le tableau compte les points « à relire » non cochés de
chaque rapport, que la CI refuse (§11).

**Suivi des spécifications** : `python3 -I scripts/connect/spec_watch.py [connectors/<id> …]
[--fetch] [--download-dir DIR] [--json]`, lancé à la main ou par une tâche planifiée **hors
production** (machine d'outillage), jamais par la CI. Pour chaque connecteur généré :

* l'**empreinte** de la spécification (SHA-256 du fichier, fins de ligne `CRLF` ramenées à `LF` ;
  répertoire Stone : SHA-256 des lignes triées `<fichier>:<SHA-256>` de ses fichiers `.stone`)
  et sa **version** sont comparées à celles que `generate.py` a notées dans `coverage.md` ;
* source lue : `[source] path` par défaut ; avec `--fetch`, `[source] download` (extension du
  fichier téléchargé donnée par `[source] suffix`, `.yaml` par exemple, quand l'adresse n'en a
  pas : description de l'Insee), téléchargée par la
  bibliothèque standard de Python : HTTPS seulement, sans identifiants dans l'adresse, délai
  (`--timeout`, 30 s), taille bornée (`--max-bytes`, 32 Mio), redirections suivies vers le même
  hôte en HTTPS seulement (3 au plus), réponse `200` exigée ; fichier gardé dans
  `--download-dir` pour la régénération (`generate.py --spec`), sinon effacé ; un répertoire
  Stone ne se télécharge pas ;
* empreinte différente : la génération est rejouée **en mémoire** et le suivi dit ce qui
  changerait (opérations ajoutées, retirées, modifiées, entrées obligatoires ajoutées, en-tête,
  version du connecteur qui en résulterait et s'il s'agit d'une rupture) ;
* sortie 0 sans changement (ou spécification indisponible sur le poste), 1 si un changement est
  signalé (empreinte ou version différente, empreinte non notée), 2 sur une erreur.

Ensuite la personne qui suit le connecteur régénère (`generate.py`), relit les points nouveaux
(§11) et propose la nouvelle version par une PR. Essais : `scripts/connect/tests/test_coverage.py`
et `test_spec_watch.py` (aucun appel réseau : spécifications des connecteurs d'essai, faux
téléchargement).

### 11.2. Secrets d'une réponse ou d'une entrée : le choix obligatoire (lots F4 et P5)

Ce à quoi un secret se reconnaît est écrit une seule fois, dans `scripts/connect/secret_names.py` :
nom de la propriété (mots `password`, `token`, `secret`… et paires `api key`, `access code`,
`upload url`… ; sauf si le dernier mot dit autre chose que la valeur : `token_type`,
`password_updated_at` ; jetons de page exceptés), valeur (adresse signée, identifiants dans
l'adresse, clé privée, paire `{ key, value }` d'un en-tête au nom secret), adresse que sa description dit signée ou temporaire
(OpenAPI, champ GraphQL ou Stone), petit objet qui ne
porte guère qu'une adresse et son échéance, adresses d'une opération nommée `…_download_url_…`,
`…_signed_url_…`, `…_temporary_link_…`. La reconnaissance est large : un faux positif coûte une
ligne avec sa raison, un oubli coûte un secret. Deux gardes s'en servent :

* le **générateur** lit la description de la réponse, à toute profondeur, et ses exemples. Il
  **s'arrête** tant qu'un champ trouvé est sans choix, en nommant le champ et les opérations. Un
  pointeur ne traite que son endroit : le même nom ailleurs dans la réponse demande son propre choix ;
* la **CI** (`scripts/ci/check_connectors.py`) relit les cas enregistrés de **tous** les
  connecteurs, écrits à la main compris : ni la réponse après le retrait déclaré, ni la sortie
  attendue ne portent un tel champ sans choix.

| Champ | Choix | Où |
| :--- | :--- | :--- |
| Secret accessoire d'une réponse utile (`client_secret` d'un paiement, `temp_clone_token` d'un dépôt, adresse signée d'une pièce jointe) ; donnée utile à une personne mais qui ouvre un accès (code d'une visioconférence, avatar à adresse signée) | **retirer** | `[secrets] redact` (partout), `[secrets.operations]` (une opération, noms ou pointeurs), `[secrets.undeclared]` (champ que la description ne dit pas, retiré là où est le champ témoin nommé) |
| Secret qui est tout l'objet de l'opération (jeton d'inscription, code de secours, adresse de téléversement ou de téléchargement, session ouverte sans connexion) | **exclure** l'opération | `[exclude]` avec sa raison |
| Pas un secret : valeur masquée, libellé, identifiant public, adresse qui exige les identifiants de la connexion, référence sans effet sans eux ; page hébergée à remettre à un tiers pour payer, signer ou prouver son identité | **accepter** | `[secrets.exceptions]` : `"<champ>"` ou `"<opération>:<champ>" = "raison"`, `*` admis, 10 caractères au moins |

Un réglage jamais rencontré est refusé. Un connecteur sans `generate.toml` déclare ses retraits
dans ses services et ses exceptions dans `SECRET_EXCEPTIONS` de `check_connectors.py`. Dans le cas
enregistré, la réponse du fournisseur reste **entière** ; seule la sortie attendue perd le champ.
Un secret dont Lyxal a besoin (secret de signature d'un abonnement, jeton) est lu et rangé par
Rust, jamais par une opération (§14). Essais : `scripts/connect/tests/test_secrets.py`.

**Entrées (lot P5).** Une opération ne demande jamais un secret : il se saisit avec les identifiants de
la connexion. Les deux gardes lisent les entrées de chaque opération du paquet, à toute profondeur,
sous leur nom et sous celui que la requête envoie ; la CI lit aussi les étiquettes d'adresse et la
configuration des déclencheurs. S'ajoute aux mots ci-dessus l'adresse d'une source distante
(`import_url`, `mirror_url`, `clone_url`), qui peut porter un identifiant et un mot de passe. Un
drapeau ou un choix (`boolean`, `enum`) et le jeton de la page suivante déclaré par la pagination ne
sont pas des secrets.

| Entrée | Choix | Où |
| :--- | :--- | :--- |
| Secret accessoire (mot de passe d'une page, jeton d'un webhook) | **retirer**, même exigée par la description | `[inputs] query_omitted`, `headers_omitted`, `[inputs.body_omitted]` ; un corps entièrement retiré disparaît |
| En-tête à valeur imposée (anti-CSRF) | **fixer** | `[inputs] headers_fixed` |
| Secret sans lequel l'opération ne sert à rien (changer un mot de passe, code à usage unique) | **exclure** l'opération | `[exclude]` avec sa raison |
| Pas un secret : référence sans effet sans la connexion, version d'un objet, suite d'un envoi, réglage | **accepter** | `[secrets.inputs]` : `"<entrée>"` ou `"<opération>:<entrée>" = "raison"`, `*` admis, 10 caractères au moins ; `SECRET_INPUTS` de `check_connectors.py` sans `generate.toml` |

Limite : une entrée en JSON libre (bornée par `max_serialized_length`) ne dit pas ses clés. La relecture
la retire si la documentation du service y attend un secret.

### 11.3. Vérifier un service avant d'écrire son connecteur (lot F5)

Sans compte, par la documentation et des appels anonymes en lecture. Le constat va dans
`coverage.md` ; ce qui reste ouvert, dans les points « à confirmer aux essais réels » du README.

1. **Adresse de base et opération d'essai** sans identifiant : statut, type de contenu,
   `content-encoding`, redirection.
2. **Point de jeton** sans identifiant, en formulaire puis en JSON : forme acceptée, statut des
   erreurs, champ exigé en plus de la RFC 6749.
3. **Chaque liste** : taille maximale réelle, comportement au-delà (refus ou réduction muette),
   dernière page, plafond de rang (`size_max`, `short_pages`, `max_rank`).
4. **Refus** : jeton refusé en `401` ou en `403` ; débit dépassé : statut, en-tête d'attente et son
   unité.
5. **Portées** : séparateur de la demande et de la réponse ; chaque portée exigée est offerte, aucune
   portée offerte sans opération.
6. **Succès trompeurs** : refus rendu dans un `2xx`, `204`, page HTML, contenu qui n'est pas du JSON.
7. **Webhook** : corps en objet ou en tableau, en-tête et contenu signés, encodage, unité de
   l'horodatage, requête de contrôle (`HEAD`, `GET`, `POST` non signé), identifiant unique.
8. **Dates de retrait** annoncées par l'éditeur (version d'API, point de jeton).
9. **Comparaison** avec deux intégrations existantes : tout désaccord est tranché par la
   documentation de l'éditeur, jamais par la majorité.

## 12. Catalogue publié, installation, publication à chaud

* **Release** : chaque paquet est embarqué compressé dans le binaire (`build.rs`, décision L46)
  et **annoncé** par le hook `install`, puis **enregistré** au catalogue par la tâche
  `connect.catalog_install`, un paquet à la fois et sans retarder l'hôte (`PackageRegistry`,
  `fn::connect_package_register`) : une ligne `connect_package`, les opérations cherchables
  (`fn::connect_operation_search`), **rien d'installé** (décision L36). Rejouable (même version,
  même empreinte : rien ne change) ; un paquet plus récent publié à chaud est gardé ; même
  numéro et autre empreinte : refusé.
* **Installation à l'activation** : à la première connexion d'une organisation (routes
  `POST /api/v1/connect/oauth/start`, `POST /api/v1/connect/connections`, et
  `POST /api/v1/connect/endpoints` pour un connecteur de réception seule), l'hôte installe le
  paquet s'il n'est pas la version en service (`DefinitionInstaller::ensure_installed`) :
  contrôle Rust du paquet, puis une transaction (fonctions propres, opérations par
  `fn::connect_operations_register` : forme et schémas d'entrée vérifiés par le moteur du Core
  une fois pour le paquet, une instruction `INSERT` ; en-tête par
  `fn::connect_definition_register` en dernier). Une empreinte déjà installée n'est
  jamais recontrôlée. `fn::connect_definition_enable` dit `install_required` quand le paquet le
  plus récent n'est pas en service. Sans installation, les fonctions SurrealQL d'un connecteur
  au catalogue rendent `CONNECT_DEFINITION_INSTALL_REQUIRED`.
* **Nouvelle release** : un paquet installé dont un paquet plus récent d'une autre empreinte est
  enregistré est réinstallé par la tâche `connect.catalog_install` (après
  l'enregistrement de la release, et chaque nuit à 03:17 UTC) ; l'ancienne version sert jusque-là.
* **Publication à chaud** : route `POST /api/v1/connect/definitions` de `lyxal-server` (corps JSON
  `{ files: { <chemin>: <texte> } }`, 16 Mio de fichiers au plus ; `DefinitionInstaller::publish`)
  avec la permission `connect.definition.publish` (attribuée nommément, à aucun rôle d'office)
  et l'assurance la plus haute et récente ; un paquet refusé rend la règle, son fichier et sa
  ligne. La version doit être plus grande que celle en service pour la même majeure ; même
  numéro et autre empreinte : refusé. Installé aussitôt, puis enregistré au catalogue (un paquet
  refusé n'y entre jamais). Un refus est journalisé (règle, fichier et ligne), jamais le
  contenu.
* **Retour arrière** : relire la liasse d'une version (`fn::connect_definition_source_get`,
  lue par `lyxal_connect::package::files_from_bundle_base64`) et la republier sous un
  **nouveau** numéro ; les numéros ne reculent jamais.
* **Report dans le dépôt** : une version publiée à chaud qui doit durer est reportée dans
  `connectors/<id>/` par une PR, avec un numéro au moins égal.
* Chaque version garde sa liasse, son empreinte, son origine et son auteur
  (`fn::connect_definition_versions`) ; toute empreinte rendue par un appel mène au paquet exact.

## 13. Les connecteurs actuels

| Connecteur | Services | Authentification | Opérations | À savoir |
| :--- | :--- | :--- | :--- | :--- |
| [`http`](connectors/http/) | `http` | aucune, Bearer, Basic, clé `X-API-Key` (ou l'en-tête choisi par la connexion : `config.key_header`) ou `?api_key=` ; OAuth 2.0 `oauth2_code` (PKCE S256 par défaut) et `client_credentials` à adresses saisies dans l'application propre de la connexion | `request` (propre) | Adresse choisie (`config.base_url`) ; connexion créée par un administrateur d'organisation ; `request` est une écriture (jamais rejouée après un `5xx`) ; essai : `GET` sur l'adresse de base. OAuth : application propre (`connect_app.dedicated`, réglages `authorize_url`, `token_url`, `revoke_url`, `scopes`, `scope_separator` `space` ou `comma`, `client_auth`, `pkce`, `account_id_pointer`, `account_label_pointer`), hôtes permis par `http_allowed_hosts` relus à chaque usage, points de jeton et de révocation appelés en destination choisie de `lyxal_outbound` (adresse résolue interne refusée, épinglée, sans redirection) ; compte extérieur au pointeur, sinon `app:<clé>` ; application fixée à la création, une seule connexion, supprimée avec elle |
| [`google`](connectors/google/) | 36 services (généré depuis 55 documents Google Discovery ; spécification non recopiée, aucune licence) : Agenda, Drive, Gmail, Sheets, Docs, Slides, Forms, Contacts, Tasks, Chat, Meet, Keep, Groupes, Administration, Business Profile, Search Console, Analytics, Ads, BigQuery, Cloud Storage, YouTube, Traduction, Maps, Vertex AI, Gemini, Vision, Classroom, Books, Perspective, Play, Photos, Merchant Center, Workspace Events, plus `account` | OAuth 2.0, PKCE S256, accès hors ligne ; compte de service (`oauth2_jwt_bearer`, point de jeton `oauth2.googleapis.com/token`, portées par défaut `openid email`) avec délégation à l'échelle du domaine (utilisateur incarné par connexion) ; clé d'API (`x-goog-api-key` : Maps, Traduction, Gemini, Perspective) | 1 756 : 1 742 générées, plus 14 écrites à la main : `userinfo` (essai, « qui suis-je »), Agenda : `calendar_event_list`, `_create`, `_update`, `_delete`, `calendar_freebusy`, `calendar_event_changes` (interrogation) ; Drive : `drive_file_list`, `drive_file_upload`, `drive_changes_list` (interrogation) ; Gmail : `gmail_message_send`, `gmail_message_list`, `gmail_message_get`, `gmail_history_list` (interrogation) | Adresse de base propre à chaque API (`http.base_url`, 43 hôtes déclarés) ; une portée exigée par opération (`scope_order` de `generate.toml`), les autres offertes ; dates `AAAA-MM-JJTHH:MM[:SS][décalage]` avec `time_zone` ; message Gmail par `mime_base64url`, téléversements par `multipart_related` et téléchargements `alt=media` (4 Mio au plus) ; Google Ads exige un en-tête `developer-token` non fourni (ROADMAP) |
| [`microsoft`](connectors/microsoft/) | 29 services de Microsoft Graph v1.0 (généré depuis `msgraph-metadata`, licence MIT, description recopiée compressée dans `specs/microsoft/`) : `account`, `outlook`, `calendar`, `contacts`, `people`, `onedrive`, `excel`, `sharepoint`, `teams`, `chats`, `teamwork`, `communications`, `planner`, `todo`, `onenote`, `users`, `groups`, `directory`, `applications`, `identity`, `role_management`, `intune`, `devices`, `security`, `reports`, `bookings`, `education`, `subscriptions`, `search` | OAuth 2.0 (point `common`), PKCE S256, `offline_access` ; connexion d'application `client_credentials` au point de jeton du locataire (étiquette `tenant` des réglages de l'application), portée `.default` | 2 658 : 2 633 générées (périmètre `[scope]` : 15 610 exclues avec leur raison), plus 25 écrites à la main : 13 écritures d'extensions ouvertes (`*_extension_create`, `*_extension_update`), `workbook_worksheet_range_cells_update`, `me` (essai, « qui suis-je »), `organization_get` (essai et « qui suis-je » d'une connexion d'application : compte extérieur = locataire), `mail_send`, `mail_message_list`, `mail_message_changes`, `calendar_event_create`, `calendar_event_list`, `calendar_event_changes`, `drive_item_list`, `drive_file_upload`, `drive_item_changes` (`*_changes` : requêtes delta, interrogation) | Jeton de renouvellement tournant (réservation à génération), renouvellement de fond après 30 jours sans usage ; page suivante = adresse `@odata.nextLink` ; erreurs `graph` ; permission déléguée de moindre privilège exigée par opération, lue dans la table des permissions de Graph (`[permissions]`, 1 671 opérations), les plus larges offertes à l'autorisation ; opérations absentes de la table sans portée exigée (refus de Graph en `CONNECT_SCOPE_MISSING`) ; `$select`, `$orderby`, `$expand` en textes à virgules ; contenus bruts (`$value`) exclus ; envoi simple de 4 Mio au plus |
| [`slack`](connectors/slack/) | 35 services de la Web API (généré depuis la documentation de Slack, `generate.toml` ; non recopiée) | OAuth 2.0 v2 (portées à virgules, sans PKCE, jeton de robot) ou jeton saisi (robot ou utilisateur) | 304 : générées (`POST` en formulaire), plus `auth_test` (essai, « qui suis-je ») (propre) | Erreurs en `200 { ok: false, error }` (style `slack_ok`) ; pages par `cursor` (`response_metadata.next_cursor`) ; `search.*` et `admin.*` : jeton d'utilisateur saisi ; envoi de fichier non offert (adresse de téléversement signée : chemin Rust à venir) ; compte extérieur = espace de travail (`team`) |
| [`stripe`](connectors/stripe/) | 38 services (généré depuis `stripe/openapi`, licence MIT recopiée dans `specs/stripe/`) | Clé secrète ou restreinte (Bearer) | 551 : générées, plus `account_whoami` (essai, « qui suis-je »), `event_changes` (interrogation) (propres) ; 63 exclues (relais d'une carte vers un autre service, aides de test, dépréciées, hôte `files.stripe.com`) | `Stripe-Version` fixé ; écritures en formulaire à crochets (`form_brackets`) avec `Idempotency-Key` ; listes par `starting_after`, recherches par `next_page` ; erreurs `stripe` |
| [`github`](connectors/github/) | 44 services de l'API REST (généré, `generate.toml`) | OAuth 2.0 (PKCE S256), installation d'application GitHub (`github_app_installation`), jeton personnel (Bearer) | 1 196 : générées, plus `user_whoami`, `installation_whoami` (essai, « qui suis-je »), `repo_content_get`, `notification_changes`, `repo_event_changes` (propres) | En-têtes `X-GitHub-Api-Version` et `Accept` fixés ; pages par l'en-tête `Link` ; erreurs `github` ; routes `302` seules et routes de l'application exclues |
| [`notion`](connectors/notion/) | 15 services (généré ; spécification non recopiée, aucune licence) | Jeton d'intégration (Bearer), OAuth 2.0 de l'intégration publique (client en Basic) | 65 : générées, plus `workspace_whoami` (essai, « qui suis-je »), `file_upload_send`, `skill_upload` (`multipart_form_data`), `page_changes`, `data_source_changes` (propres) | En-tête `Notion-Version` fixé ; pages par `start_cursor` ; erreurs au pointeur `/code` ; envoi d'un fichier en une partie (4 Mio au plus) |
| [`dropbox`](connectors/dropbox/) | 11 services (généré depuis Stone) | OAuth 2.0, PKCE S256, accès hors ligne ; jeton (Bearer) | 196 : générées (RPC en `POST`), plus `account_whoami` (essai, « qui suis-je »), `files_upload`, `files_download`, `files_get_thumbnail` (hôte de contenu, `Dropbox-API-Arg`), `files_changes` (propres) | Suites `…/continue` en `continue_operation` ; erreurs au pointeur `/error/.tag` ; contenu de 4 Mio au plus, métadonnées en texte JSON (`metadata_json`) |
| [`hubspot`](connectors/hubspot/) | 56 services (généré depuis 107 descriptions OpenAPI ; spécification non recopiée, aucune licence) | OAuth 2.0 de l'application publique (client en `client_secret_post`, sans PKCE), jeton d'application privée (Bearer) | 1 035 : générées, plus `account_whoami` (essai, « qui suis-je » : portail), `crm_object_changes` (interrogation) (propres) | Chemins versionnés (`/crm/objects/2026-09/…`) ; pages par `after` (`paging.next.after`) ; erreurs `hubspot` ; objets du CRM générés une fois par objet, chemins génériques dans `objects` ; déclencheur `events` |
| [`brevo`](connectors/brevo/) | 37 services (généré) | Clé d'API (en-tête `api-key`) | 310 : générées, plus `account_whoami` (essai, « qui suis-je » : organisation), `crm_file_upload` (`multipart_form_data`), `conversation_visitor_group_update`, `email_event_changes` (interrogation) (propres) | Erreurs au pointeur `/code` ; webhooks créés par l'API (`brevo_webhook`, jeton porteur) ; événements des courriels filtrés au jour par Brevo |
| [`whatsapp`](connectors/whatsapp/) | 13 services (généré) | Jeton d'utilisateur système (Bearer) | 84 : générées, plus `me_whoami` (essai, « qui suis-je »), `media_upload`, `flow_create`, `flow_update`, `flow_migrate`, `flow_asset_update`, `business_encryption_key_set` (`multipart_form_data`), `business_account_assigned_user_add` (corps JSON) (propres) | Version `v23.0` fixée dans le chemin ; erreurs `meta` ; opérations des fournisseurs de solutions exclues ; média de 4 Mio au plus |
| [`qonto`](connectors/qonto/) | 35 services (généré depuis les blocs OpenAPI de la référence ; spécification non recopiée, aucune licence) | OAuth 2.0 (client en `client_secret_post`, sans PKCE, `offline_access`), clé d'API `identifiant:clé secrète` (`composite_key`) | 185 : générées, plus `organization_whoami` (essai, « qui suis-je » : organisation), `transaction_changes` (interrogation) (propres) | Adresse de base à la racine de l'hôte (version dans le chemin) ; erreurs propres (`errors[0].code`) ; sessions d'authentification forte et du bac à sable exclues ; virements, cartes et suppressions sous des portées distinctes ; `environment` : `production` (défaut) ou `sandbox`, avec le jeton de bac à sable `staging_token` (§8.2) |
| [`pennylane`](connectors/pennylane/) | 29 services (généré ; spécification non recopiée, aucune licence) | OAuth 2.0 (client en `client_secret_post`, sans PKCE, révocation), jeton d'entreprise (Bearer) | 175 : générées, plus `me_whoami` (essai, « qui suis-je » : entreprise), `changelog_changes` (interrogation) (propres) | Portées `x:readonly` ou `x:all` en alternatives ; erreurs au pointeur `/code` ; `multipart/form-data` exclus |
| [`shopify`](connectors/shopify/) | 42 services (généré depuis le schéma GraphQL d'administration `2026-10` ; non recopié, aucune licence) | Jeton d'application personnalisée, OAuth 2.0 par boutique (étiquette d'adresse `shop`, portées à virgules, sans PKCE) ; jeton dans `X-Shopify-Access-Token` | 754 : générées (requêtes et mutations GraphQL), plus `shop_whoami` (essai, « qui suis-je » : boutique) (propre) | Adresse `https://{shop}.myshopify.com/admin/api/2026-10/graphql.json` ; erreurs `graphql_errors` (`ACCESS_DENIED` en portée manquante) ; connexions imbriquées non sélectionnées ; champs dépréciés et mutations qui rendent un secret exclus ; `expiring=1` à l'échange du code |
| [`payfit`](connectors/payfit/) | 4 services de l'API Partner (généré ; spécification non recopiée, aucune licence) | Clé d'API (Bearer) | 30 : générées, plus `company_whoami` (essai, « qui suis-je » : entreprise de `config.company_id`) (propre) ; 3 exclues | Pages par `nextPageToken` ; bulletins, documents et fichiers en sortie binaire ; déclencheur `events` : événements remis par Svix (`webhook_manual`, secret `whsec_…` saisi, signature de l'identifiant, de l'horodatage et du corps, dédoublonnés par `svix-id`) ; OAuth 2.0 des partenaires non fait |
| [`lucca`](connectors/lucca/) | 7 services de Lucca API `2024-11-01` (généré, licence Apache 2.0 recopiée dans `specs/lucca/`) | Connexion d'application `client_credentials` (point de jeton commun de Lucca) | 75 : générées, plus `account_whoami` (essai, « qui suis-je » : hôte du compte) (propre) | Adresse `https://{account}.{environment.domain}` : `production` (défaut), `test` ou `demo` ; en-tête `Api-Version` fixé ; pages par `page` (`links.next.cursor`) ou par l'adresse `links.next.href` ; comptes `.ch` et bacs à sable payants non faits |
| [`yousign`](connectors/yousign/) | 7 services de l'API v3 (généré ; spécification non recopiée, licence propriétaire) | Clé d'API (Bearer) | 161 : générées ; 17 exclues (dépréciées, `multipart/form-data`, abonnements de webhook qui rendent leur secret) | Adresse `https://{environment}.yousign.app/v3` (`api` ou `api-sandbox`) ; pages par `after` ; erreurs au pointeur `/type` ; documents signés et pistes d'audit en sortie binaire ; essai : `workspace_list` |
| [`dropcontact`](connectors/dropcontact/) | 2 services (généré ; spécification non recopiée, aucune licence) | Clé d'API (en-tête `X-Access-Token`) | 6 : générées | Essai : solde de crédits ; contacts à enrichir en texte libre (`[inputs] plain`) |
| [`insee_sirene`](connectors/insee_sirene/) | 3 services de l'API Sirene 3.11 (généré depuis la description YAML ; non recopiée) | Clé d'API (en-tête `X-INSEE-Api-Key-Integration`) | 8 : générées | Recherches `POST` en lecture ; pages par `debut` ou `curseur` laissées à l'appelant ; 1 appel par seconde |
| [`recherche_entreprises`](connectors/recherche_entreprises/) | `companies` (généré, licence MIT recopiée dans `specs/recherche_entreprises/`) | aucune | 3 : 2 générées, plus `service_check` (essai : recherche fixe) (propre) | Recherche par nom, identifiant, activité, territoire ou dirigeant ; pages par `page` ; 7 appels par seconde par adresse IP |
| [`api_geo`](connectors/api_geo/) | 5 services du découpage administratif (généré depuis Swagger 2.0 ; non recopiée, aucune licence) | aucune | 13 : générées | Listes `fields`, `type`, `zone` en textes à virgules ; 50 appels par seconde par adresse IP |
| [`geoplateforme`](connectors/geoplateforme/) | `geocoding`, `completion`, `search` (généré depuis trois descriptions réunies ; non recopiées) | aucune | 11 : générées ; 12 exclues (géocodage par lot CSV, projets asynchrones à jeton) | Adresse `https://data.geopf.fr`, chemins `/geocodage…`, `/recherche…` ; recherche dans un index par `POST` en lecture ; 50 appels par seconde par adresse IP |
| [`api_carto`](connectors/api_carto/) | 6 modules (cadastre, codes postaux, urbanisme, limites administratives, nature, RPG ; généré depuis six descriptions réunies ; non recopiées) | aucune | 38 : 37 générées, plus `service_check` (essai : code postal fixe) (propre) | Géométries GeoJSON en texte (`geom`) ; pages `_start` / `_limit` laissées à l'appelant ; codes INSEE et de département de la Corse acceptés (`[inputs.patterns]`) |
| [`jours_feries`](connectors/jours_feries/) | `holidays` (généré ; non recopiée) | aucune | 2 : générées | Zone `metropole` par défaut (`[inputs.defaults]`) ; chemin `/{zone}/{annee}.json` |
| [`bodacc`](connectors/bodacc/), [`boamp`](connectors/boamp/), [`journal_officiel`](connectors/journal_officiel/), [`annuaire_administration`](connectors/annuaire_administration/), [`open_urssaf`](connectors/open_urssaf/), [`data_economie`](connectors/data_economie/), [`info_financiere`](connectors/info_financiere/) | `catalog`, `datasets` de l'API Explore v2.1 d'Opendatasoft (généré depuis la description de chaque portail ; « Copyright Opendatasoft », non recopiée) | aucune | 7 chacun : générées ; 9 exclues (exports de fichiers entiers) | Un connecteur par portail (adresse fixe) ; filtres ODSQL (`where`, `select`, `refine`) ; pages par `offset` ; erreurs au pointeur `/error_code` ; jeux privés (clé `apikey`) non faits |
| [`data_ademe`](connectors/data_ademe/), [`data_laposte`](connectors/data_laposte/) | `catalog`, `datasets`, `lines` d'une instance Data Fair (généré ; non recopiée, aucune licence) | aucune | 17 chacun : générées (périmètre `[scope]` : lectures publiques) | Un connecteur par instance ; jeu de données en entrée `id` (RGE `liste-des-entreprises-rge-2`, DPE, codes postaux `laposte-hexasmal`) ; pages des lignes par l'adresse complète `next` ; fichiers entiers et écritures exclus |
| [`mon_entreprise`](connectors/mon_entreprise/) | `api` (généré ; non recopiée, aucune licence) | aucune | 6 : générées | Évaluations publicodes par `POST` en lecture (`[effects]`) ; modèles `as` (assimilé salarié) et `ti` (travailleur indépendant) |
| [`rnb`](connectors/rnb/) | `buildings`, `ogc` (généré ; non recopiée, aucune licence) | aucune | 18 : générées ; 11 exclues (écritures et double facteur d'un compte RNB, connexion par mot de passe) | Barre oblique finale des chemins (`[paths] trailing_slash`) ; listes par l'adresse complète `next` ; emprise `bbox` en texte `a,b,c,d` contrôlé ; essai : page d'accueil OGC |
| [`la_bonne_alternance`](connectors/la_bonne_alternance/) | 6 services (généré ; Licence Ouverte 2.0, recopiée) | Clé d'API en `Bearer` | 18 : générées | Recherche des formations et liste des organismes par pages comptées depuis 0 ; écritures d'offres et de candidatures ; essai : état du service |
| [`judilibre`](connectors/judilibre/) | `decisions` (généré ; non recopiée, aucune licence) | Clé d'API PISTE (en-tête `KeyId`) | 7 : générées ; 1 exclue (export déprécié) | Environnement PISTE (`api` ou `sandbox-api`) en étiquette d'adresse `environment` ; recherche par pages comptées depuis 0 ; essai : état du service |
| [`legifrance`](connectors/legifrance/) | 6 services (généré ; Licence Ouverte 2.0, recopiée) | Application PISTE OAuth 2.0 `client_credentials` | 61 : générées | Lectures en `POST` à corps JSON (`[effects]`) ; adresse de production à confirmer aux essais réels (la description ne déclare que le bac à sable) ; `environment` : `production` (défaut) ou `sandbox` ; essai : `consult_ping_get` |
| [`insee_melodi`](connectors/insee_melodi/) | `data`, `catalog`, `references` (généré ; Licence Ouverte 2.0, recopiée) | aucune | 13 : générées ; 2 exclues (CSV sans pagination, fichiers entiers) | Filtres `GEO` et `maxResult` (`[inputs] form_objects`) ; page suivante par l'adresse `paging.next` ; essai : liste des fréquences |
| [`insee_series`](connectors/insee_series/) | `series`, `dataflows`, `structures` (généré ; non recopiée, aucune licence) | aucune | 4 : générées | Réponses SDMX-ML (XML) rendues en texte ; barre oblique finale de `/data/{dataflow}/` ; essai : liste de codes des périodicités (valeurs par défaut) |
| [`insee_metadonnees`](connectors/insee_metadonnees/) | 4 services (généré ; non recopiée, aucune licence) | aucune | 99 : générées ; 6 exclues (réponses décrites par des schémas extérieurs non publiés) | Code officiel géographique et ses filiations à une date ; JSON demandé (`accept`) ; essai : liste des régions |
| [`webstat`](connectors/webstat/) | `catalog`, `datasets` (généré ; non recopiée, « Copyright Opendatasoft ») | Clé d'API (paramètre `apikey`) | 7 : générées ; 9 exclues (exports) | Portail Opendatasoft de la Banque de France : mêmes réglages que `bodacc` ; essai : liste des jeux de données |
| [`bdnb`](connectors/bdnb/) | `tables`, `buildings`, `metadata`, `autocomplete` (généré ; non recopiée, aucune licence) | aucune | 53 : générées ; 22 exclues (tuiles, géocodage à clé, tables dépréciées, tables de plus de 64 colonnes) | Tables PostgREST : filtres « opérateur.valeur » en texte (`[inputs] plain`), pages de 10 lignes au plus par `limit` et `offset`, jusqu'à une page vide ; essai : table des fournisseurs |
| [`axonaut`](connectors/axonaut/) | 36 services (généré ; non recopiée, aucune licence) | Clé d'API, en-tête `userApiKey` | 136 : générées | Page par l'en-tête `page` ; PDF en binaire ; champs personnalisés à clés libres (`[inputs] free_objects`) ; essai `me_get` sans la clé rendue ; pas de « qui suis-je » |
| [`sellsy`](connectors/sellsy/) | 53 services (généré ; non recopiée, aucune licence) | OAuth 2.0 PKCE ; application `client_credentials` | 429 : 428 générées, `staff_whoami` propre ; 21 exclues (dépréciées, `/batch`, envois `multipart/form-data`) | Pagination par recherche de position (`offset`) ; listes à crochets (`[inputs] bracket_lists`) ; lectures en `POST` (`[effects]`) ; compte extérieur = collaborateur du jeton ; corps de la demande de jeton à confirmer aux essais réels |
| [`abby`](connectors/abby/) | 20 services (généré ; non recopiée, aucune licence) | Clé d'API en `Bearer` | 147 : générées ; 19 exclues (dépréciées, webhook qui rend son secret, routes doublées, téléversements par adresse signée) | Enveloppe `{ docs, hasNextPage, nextPage }` (`cursor_param` avec `has_more`) ; erreurs au pointeur `/type` ; essai `company_me_get` ; pas de « qui suis-je » |
| [`factorial`](connectors/factorial/) | 38 services, un par module (généré ; non recopiée, aucune licence) | OAuth 2.0 PKCE (jeton d'entreprise) ; clé d'API, en-tête `x-api-key` | 602 : 601 générées, « qui suis-je » écrit à la main ; 14 exclues (abonnements de webhook qui rendent leur secret, envois `multipart/form-data`, 1 dépréciée) | Version `2026-10-01` dans l'adresse de base ; listes par le curseur `after_id` (`[pagination.operations]`) ; filtres objets dépliés (`[inputs] deep_object`) ; essai et « qui suis-je » `company_whoami` (entreprise de l'accès) ; `environment` : `production` (défaut) ou `sandbox` (démonstration) |
| [`taleez`](connectors/taleez/) | 11 services (généré ; non recopiée, aucune licence) | Clé secrète, en-tête `X-taleez-api-secret` | 38 : générées ; 3 exclues (envois de document, 1 dépréciée) | Chemins sous `/0` ; listes `{ hasMore, list }` par pages comptées depuis 0 ; essai `job_list` ; pas de « qui suis-je » |
| [`urssaf_tiers_prestation`](connectors/urssaf_tiers_prestation/) | `particulier`, `demande_de_paiement` (généré depuis Swagger 2.0 ; non recopiée, aucune licence) | Application OAuth 2.0 `client_credentials` (habilitation de l'Urssaf) | 3 : générées | Recherche en `POST` en lecture (`[effects]`) ; erreurs au pointeur `/0/code` ; motif d'un champ de corps récrit (`[inputs.body_patterns]`) ; adresse confirmée par data.gouv.fr ; aucun environnement de test public |
| [`sumup`](connectors/sumup/) | 10 services (généré ; Apache 2.0, recopiée) | Clé d'API en `Bearer` ; OAuth 2.0 par code | 44 : 43 générées, « qui suis-je » écrit à la main ; 5 exclues (codes d'un lecteur, données de carte, session Apple Pay, jeton du marchand) | Ventes par `pagination_token` ; historique des transactions sans pagination déclarée ; portées en alternatives offertes, non exigées ; essai `membership_list` ; « qui suis-je » `merchant_whoami` du seul moyen OAuth (compte marchand ; le plus ancien accès s'il y en a plusieurs) |
| [`helloasso`](connectors/helloasso/) | 8 services (généré ; non recopiée, aucune licence) | Application `client_credentials` ; OAuth 2.0 PKCE (partenaire, compte extérieur = association liée) | 32 : générées ; 4 exclues (remboursement à authentification forte, réponses portant la clé de signature) | Listes par pages `pageIndex` comptées depuis 1 ; annuaire et associations d'un partenaire suivis par `continuationToken` jusqu'à la page vide (`stop_on_empty`) ; recherches en `POST` en lecture (`[effects]`) ; déclencheur `notifications` (`webhook_manual`, `x-ha-signature`, clé de signature du partenaire saisie) ; essai `organization_category_list` ; pas de « qui suis-je » ; `environment` : `production` (défaut) ou `sandbox` |
| [`spendesk`](connectors/spendesk/) | 14 services (généré ; non recopiée, aucune licence) | Application `client_credentials` (clé d'API, Basic) ; OAuth 2.0 PKCE | 106 : 105 générées, « qui suis-je » écrit à la main ; 19 exclues (points de jeton, MCP, webhooks qui rendent leur secret, téléversements par adresse signée, dépréciées) | Listes de la version 2 par curseur avec `has_more` ; listes de la version 1 par pages jusqu'au total rendu (`pagination.total` : `/meta/pagination/total`, 30 par page par défaut ; plan comptable par décalage jusqu'à `/totalResults`) ; en-tête `X-Company-Id` en entrée ; essai et « qui suis-je » `company_whoami` (portefeuille de l'entreprise) ; `environment` : `production` (défaut) ou `sandbox` (démonstration) |
| [`swan`](connectors/swan/) | 16 services (généré depuis le schéma GraphQL « Partner » de Swan, licence MIT, recopié dans `specs/swan/`) | Jeton de projet (application `client_credentials`, identifiants dans le corps) ; jeton d'utilisateur OAuth 2.0 par code (`openid offline`, sans PKCE) | 167 : 165 générées, 2 « qui suis-je » écrits à la main ; 50 exclues (dépréciées, parcours sans jeton, numéros de carte, secrets des webhooks, téléversements par adresse signée, consentement par signature du serveur, annoncées mais pas servies) | Environnement `live-partner` ou `sandbox-partner` en étiquette d'adresse ; mutations à résultat en union : sortie au champ du succès, rejet typé dans un `200` rendu en `CONNECT_REMOTE_REJECTED` avec le nom de son type (`errors.rejection`, lot F2) ; webhook saisi `events` (secret partagé `x-swan-secret`) ; adresse de consentement `consentUrl` rendue ; connexions Relay par arêtes ; essai et « qui suis-je » `project_whoami` (jeton de projet) ou `user_whoami` (jeton d'utilisateur) |
| [`evoliz`](connectors/evoliz/) | 28 services (généré ; non recopiée, aucune licence) | `session` : clé publique et clé secrète, jeton de 20 minutes par `POST /api/login`, déconnexion `DELETE /api/v1/token` | 226 : générées ; 10 exclues (connexion et révocation du jeton, création d'une clé d'API qui rend son secret, clé d'un tiers en entrée, envois `multipart/form-data`, dépréciée) | Listes par l'adresse complète `links.next` ; erreurs `{ error, message }` ; débit d'une requête par seconde (rafale 20) ; téléphones en texte libre ; essai `company_list` ; pas de « qui suis-je » |
| [`alma`](connectors/alma/) | 3 services (généré depuis 17 blocs OpenAPI de la référence ; non recopiés, aucune licence) | Clé d'API, en-tête `Authorization: Alma-Auth <clé>` (`token_template`) | 16 : générées ; 1 exclue (dépréciée) | Description publique mince (réponses non décrites) ; listes `{ data, has_more }` par `starting_after` ; éligibilité en `POST` en lecture (`[effects]`) ; essai `payment_list` ; pas de « qui suis-je » ; débit non déclaré ; `environment` : `production` (défaut) ou `sandbox` |
| [`chorus_pro`](connectors/chorus_pro/) | `invoices`, `payment_requests` (généré depuis la description Swagger 2.0 de l'API « Factures », copie publique de betagouv ; non recopiée, aucune licence) | Application PISTE `client_credentials` **et** en-tête joint `cpro-account` (Base64 de `login:mot de passe` du compte technique, parties dans `lyxal_secrets`) | 22 : générées, toutes en `POST` (12 lectures par `[effects]`) | Environnement de PISTE en deux étiquettes d'adresse (`environment`, `oauth_environment`) ; refus rendu dans un `200` par `codeRetour` ≠ 0 lu par le style d'erreur `success_code` (aucune fonction propre) ; contenus de fichier en Base64 (`fichier_facture`, `fichier_flux`) de 4 000 000 de caractères au plus (`[inputs] base64_content`) ; recherches paginées par leurs entrées ; essai `invoice_supplier_search` ; pas de « qui suis-je » ; débit non déclaré |
| [`bridge`](connectors/bridge/) | 13 services (généré depuis 43 blocs OpenAPI de la référence ; non recopiés, licence « Proprietary ») | `session` : en-têtes `Client-Id` et `Client-Secret` joints au jeton d'un utilisateur (`POST /v3/aggregation/authorization/token`, `user_uuid` de la configuration, 2 heures) ; `composite_key` : les deux en-têtes seuls | 39 : générées ; 4 exclues (appel de connexion, pièce jointe rendue par une adresse sans authentification) | En-tête `Bridge-Version` fixé ; 13 opérations réservées au moyen `session` (`http.auth`) ; listes `{ resources, pagination.next_uri }` déclarées en `next_url`, suite relative rendue complète par le transport sur l'adresse de base (aucune fonction propre) ; erreurs sur `/errors/0/code` ; débit d'une requête par seconde, rafale de 60 ; essais `provider_list` et `item_list` (`session`) ; pas de « qui suis-je » |
| [`fintecture`](connectors/fintecture/) | `payments`, `settlements`, `transactions` (généré depuis 73 blocs OpenAPI de la référence ; non recopiés, aucune licence) | Jeton d'application `client_credentials` (identifiants en `Basic`, portée `pis`, champ `app_id` de la demande de jeton par `token_params`) **et** signature HTTP de chaque requête par la clé privée RSA de l'application (`request_signature`, `x-request-id`) | 11 : générées ; 62 exclues (jetons, bac à sable, virement sortant, AIS, ressources, clients, mandats, administration OAC) | `environment` : `production` (défaut) ou `sandbox` ; clé de signature à ranger sur l'application avant le premier appel ; listes `{ data, links, meta }` en `next_url` sur `/links/next` ; erreurs sur `/errors/0/code` ; créations de paiement, de demande de paiement, de remboursement et modification d'un paiement sensibles, sans en-tête d'idempotence ; essai `pis_payment_list` ; pas de « qui suis-je », pas de déclencheur ; débit non déclaré |
| [`inpi_rne`](connectors/inpi_rne/) | 3 services (écrit à la main depuis les documentations PDF publiques de l'INPI, non recopiées) | `session` : identifiant et mot de passe, jeton par `POST /api/sso/login` (durée non documentée : `ttl_seconds` 3 600), sans déconnexion | 14 : lectures seulement (10 déclarées, 4 listes à fonctions propres) | Suite des listes à curseur lue dans l'en-tête `pagination-search-after` (`functions/inpi_rne.surql`) ; recherche des entreprises par `page` ; PDF d'actes et de comptes en sortie binaire (4 Mio au plus) ; essai `service_check` ; pas de « qui suis-je » ; `environment` : `production` (défaut) ou `sandbox` (préproduction) |
| [`procore`](connectors/procore/) | 14 services du cœur d'un chantier (généré, périmètre `[scope]` par étiquettes ; non recopiée, aucune licence) : `account`, `company`, `projects`, `company_directory`, `project_directory`, `documents`, `rfis`, `drawings`, `observations`, `punch_list`, `daily_logs`, `photos`, `tasks`, `budget` | OAuth 2.0 par code (`login.procore.com`, client en `client_secret_post`, sans PKCE, révocation) ; compte de service en application `client_credentials` | 575 : 574 générées, « qui suis-je » écrit à la main ; 2 889 des 3 463 opérations de la description exclues (2 775 hors du périmètre, 4 points OAuth, 60 versions antérieures, 3 téléchargements par redirection, 37 dépréciées, 8 envois `multipart/form-data`, 1 corps sur `GET`) | Entreprise de l'appel en entrée `procore_company_id` (en-tête `Procore-Company-Id`) ; version de chaque opération dans son chemin (`/rest/v1.0`… `/rest/v2.0`), la plus récente retenue ; listes par l'en-tête `Link` ; filtres de date en intervalle « début...fin » ; `environment` : `production` (défaut) ou `sandbox` (bac à sable de développeur) ; essai et « qui suis-je » `user_whoami` (personne, sans en-tête d'entreprise) |
| [`inqom`](connectors/inqom/) | 7 services (généré, périmètre `[scope]` : chemins `/v1` et `/provisioning` ; non recopiée, aucune licence) : `accounting`, `entries`, `documents`, `companies`, `folders`, `assignments`, `references` | OAuth 2.0 par code (`auth.inqom.com`, client en `client_secret_post`, sans PKCE, portées `openid email offline_access apidata accountingdocumentsapi`) | 70 : 69 générées, « qui suis-je » écrit à la main ; 817 des 886 opérations de la description exclues (800 de l'API interne de l'application, 14 dépréciées, 2 envois `multipart/form-data`, 1 fichier binaire mal déclaré) | Pages des lignes d'écriture demandées par l'appelant (`page_number`, 1 000 lignes par page, nombre de pages par les opérations `…_count_get`) ; recherche des dossiers d'un cabinet par numéro de page ; deux `GET` qui écrivent et un `POST` qui lit (`[effects]`) ; corps en PascalCase ; `environment` : `production` (défaut) ou `sandbox` (recette) ; « qui suis-je » `user_whoami` (personne, au service d'identité de l'environnement) |
| [`sendcloud`](connectors/sendcloud/) | 16 services (généré depuis 32 descriptions OpenAPI de l'API v3, licence Apache 2.0 recopiée dans `specs/sendcloud/`) : `shipments`, `parcels`, `shipping_options`, `orders`, `integrations`, `returns`, `pickups`, `service_points`, `addresses`, `contracts`, `shipping_settings`, `invoices`, `analytics`, `support`, `event_subscriptions`, `account` | Connexion d'application OAuth 2.0 `client_credentials` (`account.sendcloud.com`, client en Basic, portée `api`), ou clés de l'intégration en Basic | 117 : générées ; 11 exclues (2 dépréciées, 2 envois `multipart/form-data`, 4 secrets en entrée, 1 autorisation d'un service tiers) | Listes par l'en-tête `Link` ; 7 `POST` qui lisent (`[effects]`) ; documents d'un colis en binaire ; aucune portée fine exigée ; déclencheur `events` (webhook saisi, HMAC-SHA256 hexadécimal du corps, `Sendcloud-Signature`) |
| [`boxtal`](connectors/boxtal/) | 2 services (généré ; non recopiée, aucune licence) : `parcel_points`, `shipping_orders` | Clés de l'application « API v3 » en Basic | 7 : générées ; 7 exclues (4 souscriptions aux webhooks à clé de validation, jeton temporaire, 1 dépréciée) | Erreurs lues dans `errors[0].code` ; `environment` : `production` (défaut) ou `sandbox` |
| [`weezevent`](connectors/weezevent/) | 6 services (généré depuis les descriptions OpenAPI de WeezTicket, WeezAccess et WeezPay, licence Apache 2.0 recopiée dans `specs/weezevent/`) : `ticket`, `access`, `pay_events`, `pay_catalog`, `pay_wallets`, `pay_transactions` | Connexion d'application OAuth 2.0 `client_credentials` (`accounts.weezevent.com`, client en `client_secret_post`, aucune portée) | 122 : 121 générées, plus `service_check` (essai, écrit à la main) ; 8 exclues (3 points de jeton ; 5 qui reçoivent ou rendent un secret : mot de passe d'un utilisateur de WeezPay, secret TOTP d'un billet) | `organization_id` en entrée de chaque opération ; listes de WeezPay par l'en-tête `Link` ; webhooks non repris (PBKDF2-HMAC-SHA256) |
| [`ringover`](connectors/ringover/) | 10 services (généré ; non recopiée, licence propriétaire) : `team`, `users`, `calls`, `campaigns`, `workflow`, `empower`, `contacts`, `conversations`, `whatsapp`, `meets` | Clé d'API posée telle quelle dans `Authorization` (`bearer`, `token_template` `{token}`) ; région en étiquette d'adresse `region` (`public-api`, `public-api-us`) | 165 : générées ; 36 exclues (7 webhooks à clé de signature rendue, 5 autres qui reçoivent ou rendent un secret (clé dans le chemin du point MCP, codes d'accès des conférences et des réunions), 17 SCIM, point MCP, 2 envois `multipart/form-data` ou CSV, 4 formes non déclarables ou dépréciées) | Listes par décalage `limit_offset` / `limit_count` ou par curseur ; 6 `POST` qui lisent (`[effects]`) ; erreurs lues dans le statut HTTP ; débit de 2 appels par seconde ; aucun déclencheur (webhooks à tenir en Rust) |
| [`iadvize`](connectors/iadvize/) | 6 services (généré depuis le schéma GraphQL, chaîne G2 ; non recopié, aucune licence) : `projects`, `conversations`, `users`, `routing`, `knowledge`, `messages` | Moyen `session` : adresse électronique et mot de passe d'un utilisateur échangés au point `oauth2/token` (`grant_type=password`) contre un jeton de 12 heures | 55 : générées (31 requêtes, 24 mutations) ; 23 exclues (6 qui reçoivent ou rendent un secret ou une clé, 8 mutations à refus dans `userErrors`, 2 anonymisations à issue `succeeded`, 3 requêtes non sélectionnables, 4 dépréciées) | `POST /graphql` ; listes par curseur `pageInfo` (`graphql_cursor`, `edge_nodes`) ; erreurs `graphql_errors` ; `publicKey` jamais sélectionné (`omit_fields`) |
| [`scaleway`](connectors/scaleway/) | 13 services (généré ; non recopiées, aucune licence) : `billing`, `block`, `database`, `dns`, `iam`, `ipam`, `kubernetes`, `load_balancer`, `marketplace`, `public_gateway`, `registry`, `transactional_email`, `vpc` | Clé secrète d'une clé d'API dans `X-Auth-Token` (`api_key_header`) | 331 : générées ; 62 exclues (58 qui reçoivent ou rendent un secret ou relèvent des identifiants de la console : clés d'API, JWT, SCIM, SAML, second facteur, kubeconfig, données utilisateur des nœuds, clé TSIG, certificats, mots de passe des bases, adresses de téléchargement signées ; 1 code de coupon, 1 sans description, 2 dépréciées) | Zone ou région en entrée ; listes `page` / `page_size` ; erreurs `http_status` ; aucun déclencheur |
| [`infomaniak`](connectors/infomaniak/) | 8 services (généré ; non recopiée, « MIT License » déclarée sans texte) : `account`, `reference`, `domains`, `dns`, `mail`, `web_hosting`, `public_cloud`, `swiss_backup` | Jeton d'API en `Bearer` | 225 : générées ; 1 436 exclues (1 400 hors du périmètre `[scope]`, 23 qui reçoivent ou rendent un secret, 4 achats ou transferts de nom de domaine, 4 autres, 5 dépréciées) | Listes `page` / `per_page` (`[pagination] default`) ; 2 `POST` en lecture ; erreurs sur `/error/code` ; débit de 1 par seconde ; aucun déclencheur |
| [`ovhcloud`](connectors/ovhcloud/) | 4 services (généré ; non recopiées, aucune licence) : `account`, `domains`, `dns`, `vps` | Compte de service OAuth 2.0 `client_credentials` (point de jeton `www.ovh.com/auth/oauth2/token`, portée `all`) ; signature propre de l'API v1 non écrite | 164 : générées ; 427 exclues (392 de l'API `me` hors périmètre, 22 dépréciées, 12 qui reçoivent ou rendent un secret, 1 commande facturée) | API v1, Europe ; listes entières ; erreurs `http_status` ; aucun déclencheur |
| [`agorapulse`](connectors/agorapulse/) | 5 services (généré ; non recopiée, aucune licence) : `core`, `reports`, `publishing`, `inbox`, `listening` | Clé d'API dans `x-api-key` (`api_key_header`) | 43 : générées ; 3 exclues (2 des médias : adresse de téléversement signée ; 1 dépréciée) | Listes par le curseur `offset` ; 1 `POST` en lecture ; erreurs `http_status` ; aucun déclencheur |
| [`mailjet`](connectors/mailjet/) | 8 services (généré ; non recopiée, aucune licence) : `send`, `messages`, `statistics`, `contacts`, `templates`, `campaigns`, `senders`, `account` | Clé d'API et clé secrète en `Basic` | 101 : 100 générées et `email_send` écrite à la main (requête déclarée, réponse propre : un statut par message du lot) ; 53 exclues de la génération (l'envoi v3.1 écrit à la main ; 29 dépréciées ; 19 qui reçoivent ou rendent un secret : clés d'API, adresses de rappel des webhooks et de la Parse API, jeton de propriété DNS, clé d'inscription, adresse de téléchargement ; 3 de l'import CSV ; 1 vérification facturée) | Listes `{ Count, Data, Total }` par `Offset` (`[inputs.list_query]`) ; erreurs `http_status` ; `email_send` : message refusé dans un `2xx` ou un `400` rendu en `CONNECT_REMOTE_REJECTED` (nombres acceptés et refusés, jamais repris) ; aucun déclencheur |
| [`front`](connectors/front/) | 12 services (généré ; non recopiée, dépôt sans licence) : `conversations`, `messages`, `contacts`, `accounts`, `inboxes`, `knowledge`, `templates`, `team`, `planning`, `settings`, `analytics`, `events` | Jeton d'API en `Bearer`, ou OAuth 2.0 par code (client en `Basic`, sans PKCE) | 227 : 226 générées et le « qui suis-je » `me_whoami` écrit à la main (`GET /me`, entreprise du jeton) ; 21 exclues (11 dépréciées et 1 du même groupe déprécié ; 5 téléchargements binaires ; 4 qui reçoivent ou rendent un secret : canaux, exports d'activité) | Listes par l'adresse `_pagination.next` sous `<entreprise>.api.frontapp.com` (suffixe d'hôte) ; pièces jointes non reprises (`skip_binary`) ; erreurs `http_status` ; débit de 1 par seconde ; aucun déclencheur |
| [`lemlist`](connectors/lemlist/) | 14 services (généré ; non recopiée, aucune licence) : `campaigns`, `sequences`, `leads`, `contacts`, `companies`, `inbox`, `activities`, `unsubscribes`, `team`, `templates`, `enrichment`, `signals`, `people_database`, `deliverability` | Clé d'API en `Basic`, nom d'utilisateur vide (`basic`) | 205 : 204 générées et le « qui suis-je » `team_whoami` écrit à la main (`GET /team`, équipe de la clé) ; 75 exclues de la génération (18 qui reçoivent ou rendent un secret ou une adresse signée : webhooks, comptes d'envoi, fournisseurs d'enrichissement, exports de statistiques, appels, brouillons, `GET /team` ; 8 à résultat par élément dans un `2xx` ; 23 vues, tableaux de bord et achats de domaines ; 5 exports CSV ; 3 à paramètres de requête à noms libres ; 8 autres ; 9 dépréciées ; 1 multipart) | Listes par décalage (`offset`, `skip`) ou par page ; 4 `POST` en lecture ; 29 écritures en `success_code` (refus dans un `2xx`) ; adresses de rappel non reprises (`webhookUrl`, `url` d'une étape) ; débit de 10 par seconde ; aucun déclencheur |
| [`algolia`](connectors/algolia/) | 7 services (généré depuis les descriptions OpenAPI des API Search et Recommend, licence MIT recopiée dans `specs/algolia/`) : `search`, `records`, `indices`, `synonyms`, `rules`, `dictionaries`, `recommend` | Identifiant de l'application et clé d'API en deux en-têtes (`composite_key`) ; application en étiquette d'adresse `app_id` (`{app_id}.algolia.net`) | 44 : générées ; 40 exclues (9 qui reçoivent ou rendent une clé d'API ; journal des requêtes ; 4 sources IP autorisées ; 17 méthodes et requêtes libres des bibliothèques clientes ; 9 dépréciées) | 10 `POST` en lecture ; pages demandées dans le corps, réponses de recherche entières ; écritures asynchrones (`taskID`) ; erreurs `http_status` ; aucun déclencheur |
| [`livestorm`](connectors/livestorm/) | 7 services (généré ; non recopiée, aucune licence) : `account`, `events`, `sessions`, `people`, `team`, `jobs`, `webhooks` | Jeton d'API posé tel quel dans `Authorization` (`token_template`), ou OAuth 2.0 par code avec PKCE | 41 : 40 générées et le « qui suis-je » `organization_whoami` écrit à la main (`GET /organization`) ; 1 exclue (création d'un webhook : adresse de rappel, appels non signés) | JSON:API ; listes par `page[number]` et `/meta/next_page` ; réponses à ressources liées entières ; lien de connexion personnel, code d'accès et adresses d'enregistrement retirés ; aucun déclencheur |
| [`ankorstore`](connectors/ankorstore/) | 7 services (généré depuis la description CC0 1.0 recopiée dans `specs/ankorstore/`) : `account`, `brands`, `catalog`, `orders`, `shipping`, `stock`, `webhooks` | OAuth 2.0 `client_credentials`, portée `*` ; `environment` : `production` (défaut) ou `sandbox` | 67 : 66 générées et le « qui suis-je » `brand_whoami` écrit à la main (`GET /api/v1/brands/me`, première marque) ; 58 exclues (43 dépréciées ; 15 par les réglages : inscriptions, vérifications, abonnements de webhook, commande de test, export, médias par cookie) | JSON:API ; listes par `links.next`, versements par décalage ; erreurs `/errors/0/code` ; rapport d'erreurs en binaire ; secrets d'application et de signature, adresses de téléchargement et d'étiquette retirés |
| [`asana`](connectors/asana/) | 22 services (généré depuis la description Apache 2.0 recopiée dans `specs/asana/`), dont `tasks`, `projects`, `portfolios`, `goals`, `custom_fields`, `users`, `teams`, `time_tracking`, `tables`, `command` | Jeton d'accès en `Bearer`, ou OAuth 2.0 par code avec PKCE | 302 : 301 générées et le « qui suis-je » `user_whoami` écrit à la main (`GET /users/me`) ; 10 exclues (opérations groupées, exports à adresse signée, création de webhook, suivi d'événements, multipart, dépréciée) | Corps sous `data` ; listes par `offset` et `/next_page/offset` ; aucune portée exigée avant l'appel ; adresses de fichiers et adresse de rappel retirées ; déclencheur `events` |
| [`clickup`](connectors/clickup/) | 17 services (généré ; non recopiée, aucune licence), dont `spaces`, `folders`, `lists`, `tasks`, `comments`, `goals`, `time_tracking`, `views` | Jeton d'API posé tel quel dans `Authorization` (`token_template`), ou OAuth 2.0 par code sans PKCE | 130 : 129 générées et `user_whoami` écrit à la main (`GET /v2/user`) ; 9 exclues (échange de jeton, création et modification de webhook, ancien suivi du temps, multipart) | Listes de tâches par numéro de page ; erreurs sur `/ECODE` ; jetons de vue, adresses électroniques d'écriture et adresses de pièces jointes retirés ; déclencheur `events` |
| [`calendly`](connectors/calendly/) | 10 services (généré ; non recopiée, aucune licence) : `scheduled_events`, `event_types`, `availability`, `links`, `contacts`, `users`, `organizations`, `routing_forms`, `meeting_recaps`, `webhooks` | Jeton d'accès personnel en `Bearer`, ou OAuth 2.0 par code avec PKCE | 84 : 83 générées et `user_whoami` écrit à la main (`GET /users/me`) ; 5 exclues (création de webhook, résultats rendus contact par contact, exemple de remise) | Listes par `page_token` ; une portée par opération ; `numeric_texts` ; liens personnels d'annulation et de report, accès à la réunion retirés ; déclencheur `events` |
| [`todoist`](connectors/todoist/) | 9 services (généré ; non recopiée, aucune licence) : `tasks`, `projects`, `sections`, `comments`, `labels`, `reminders`, `templates`, `workspaces`, `user` | Jeton d'API en `Bearer`, ou OAuth 2.0 par code avec PKCE | 104 : 103 générées et `user_whoami` écrit à la main (`GET /api/v1/user`) ; 23 exclues (jetons, codes d'invitation, adresses électroniques secrètes, sauvegardes, pages de paiement, multipart) | Listes par `cursor` ; erreurs sur `/error_tag` ; portées tirées de la documentation ; jeton d'API, code d'invitation, clé d'un projet partagé et adresses de facturation retirés ; déclencheur `events` |
| [`trello`](connectors/trello/) | 14 services (généré ; non recopiée, aucune licence), dont `boards`, `lists`, `cards`, `checklists`, `custom_fields`, `members`, `organizations`, `enterprises` | `composite_key` : clé d'API et jeton de la personne dans l'en-tête `Authorization: OAuth …`, jamais dans l'adresse | 203 : 202 générées et `member_whoami` écrit à la main (`GET /members/me`) ; 59 exclues (jetons, webhooks à adresse de rappel, exports, lectures et écritures d'un seul champ, multipart, requêtes groupées) | Entrées en paramètres de requête ; listes entières ou pages demandées par l'appelant ; adresse électronique d'une carte, clés du calendrier et du courriel d'un tableau retirées ; déclencheur `events` |
| [`discord`](connectors/discord/) | 13 services (généré depuis la description MIT recopiée dans `specs/discord/`), dont `messages`, `channels`, `threads`, `guilds`, `members`, `roles`, `moderation`, `commands` | Jeton de robot (`Bot {token}`), ou OAuth 2.0 par code avec PKCE (`identify`) | 181 : 180 générées et `user_whoami` écrit à la main (`GET /users/@me`) ; 70 exclues (jeton ou code d'invitation dans le chemin, création de webhook, multipart, dépréciées) | Liste des membres suivie par identifiant, les autres page par page ; erreurs sur `/code` ; jetons, adresses de rappel et adresses signées retirés ; aucun déclencheur |
| [`mailchimp`](connectors/mailchimp/) | 10 services (généré ; non recopiée, licence propriétaire) : `account`, `audiences`, `lists`, `members`, `campaigns`, `automations`, `content`, `reports`, `ecommerce`, `sms` | Clé d'API en `Bearer`, ou OAuth 2.0 par code sans PKCE ; étiquette d'adresse `dc` | 288 : 287 générées et `account_whoami` écrit à la main (`GET /3.0/`) ; 22 exclues (lots, exports, création de webhook) | Listes par décalage et `/total_items` ; `[inputs.text_lengths]` ; liens personnels et partages retirés ; déclencheur `events` |
| [`webflow`](connectors/webflow/) | 11 services (généré depuis la description MIT recopiée dans `specs/webflow/`), dont `sites`, `cms`, `pages`, `forms`, `assets`, `ecommerce`, `analytics` | Jeton de site en `Bearer`, ou OAuth 2.0 par code sans PKCE | 116 : 115 générées et `user_whoami` écrit à la main (`GET /token/authorized_by`) ; 11 exclues (secret de webhook, téléversements signés, refus par élément dans un `2xx`) | Listes par décalage et `/pagination/total` ; erreurs sur `/code` ; portées par opération ; déclencheur `events` |
| [`zoom`](connectors/zoom/) | 8 services (généré depuis 3 descriptions ; non recopiées, aucune licence) : `meetings`, `webinars`, `registrants`, `recordings`, `reports`, `users`, `groups`, `phone` | OAuth 2.0 par code sans PKCE | 189 : 188 générées et `user_whoami` écrit à la main (`GET /users/me`) ; 505 exclues (hors périmètre, jetons, codes d'accès, multipart, dépréciées) | Listes par `next_page_token` ; erreurs sur `/code` ; liens d'entrée, mots de passe et adresses d'enregistrement retirés, jamais saisis ; aucun déclencheur |
| [`monday`](connectors/monday/) | 9 services (généré depuis le schéma GraphQL, chaîne G2 ; non recopié, aucune licence) : `workspaces`, `boards`, `columns`, `items`, `updates`, `timeline`, `docs`, `users`, `webhooks` | Jeton d'API posé tel quel dans `Authorization`, ou OAuth 2.1 par code avec PKCE | 93 : 89 générées et 4 écrites à la main (`user_whoami`, `board_item_list`, `item_search`, `item_next_page_list`) ; 246 champs racines exclus | `API-Version` fixé ; `continue_operation` vers `next_items_page` ; `Idempotency-Key` ; adresses publiques de fichiers et adresse d'écriture d'un élément jamais demandées ; aucun déclencheur |
| [`typeform`](connectors/typeform/) | 8 services (généré ; non recopiée, aucune licence) : `account`, `forms`, `translations`, `images`, `themes`, `workspaces`, `responses`, `webhooks` | Jeton d'accès personnel en `Bearer`, ou OAuth 2.0 par code sans PKCE | 38 : 37 générées et `account_whoami` écrit à la main (`GET /me`) ; 12 exclues (fichiers et enregistrements des répondants, adresses signées, secret d'un webhook) | Listes par numéro de page et `/total_items`, réponses par `before` ; erreurs sur `/code` ; fichiers des répondants, secret et adresse de rappel d'un webhook retirés ; déclencheur `events` |
| [`airtable`](connectors/airtable/) | 7 services (généré ; non recopiée, aucune licence) : `account`, `records`, `comments`, `bases`, `collaborators`, `workspaces`, `webhooks` | Jeton personnel en `Bearer`, ou OAuth 2.0 par code avec PKCE | 56 : 54 générées, `user_whoami` et `record_list` écrits à la main ; 55 exclues (administration d'entreprise, partages publics, secret MAC d'un webhook, téléversement) | `record_list` par `POST …/listRecords`, curseur `offset` dans le corps ; erreurs sur `/error/type` ; adresses signées des pièces jointes retirées ; aucun déclencheur |
| [`jotform`](connectors/jotform/) | 6 services (généré ; non recopiée, aucune licence) : `account`, `forms`, `questions`, `submissions`, `labels`, `reports` | Clé d'API dans l'en-tête `APIKEY`, jamais dans l'adresse ; étiquette d'adresse `region` | 38 : 32 générées et 6 écrites à la main ; 22 exclues (réglages du compte, webhooks, doublons en formulaire, dossiers dépréciés) | Refus rendu dans un `200` lu par `success_code` (`/responseCode`) ; fichiers et signatures des répondants retirés par fonction propre ; encodeur `form_brackets` ; aucun déclencheur |
| [`activecampaign`](connectors/activecampaign/) | 11 services (généré depuis les blocs OpenAPI de la référence ; non recopiés, aucune licence), dont `contacts`, `lists`, `campaigns`, `automations`, `deals`, `accounts`, `ecommerce`, `custom_objects` | Clé d'API dans l'en-tête `Api-Token` ; étiquette d'adresse `account` | 197 : 196 générées et `user_whoami` écrit à la main (`GET /users/me`) ; 377 exclues (hors périmètre, webhooks à adresse de rappel) | Listes par décalage, 100 par page ; réponses entières ; erreurs sur `/errors/0/code` ; empreinte des liens personnels et jetons de réseau social retirés ; aucun déclencheur |
| [`quickbooks`](connectors/quickbooks/) | 8 services (**écrit à la main** depuis deux sources publiques d'Intuit sous licence Apache 2.0) : `company`, `records`, `customers`, `sales`, `vendors`, `purchases`, `items`, `accounting` | OAuth 2.0 par code sans PKCE ; étiquette d'adresse `realm_id` (entreprise) | 51 : 14 sortes de fiches, `record_list`, `company_info_get`, `preferences_get` et `user_whoami` | Modification partielle (`sparse`) avec `SyncToken` ; `record_list` par le langage de requête ; erreurs sur `/Fault/Error/0/code` ; lien de paiement et identifiants fiscaux retirés ; déclencheurs `events` et `events_legacy` ; `environment` : `production` (défaut) ou `sandbox`, « qui suis-je » compris |
| [`zendesk`](connectors/zendesk/) | 9 services (généré ; non recopiée, aucune licence) : `tickets`, `suspended`, `requests`, `users`, `organizations`, `groups`, `fields`, `rules`, `search` | Jeton d'API en `Basic`, jeton OAuth en `Bearer`, ou OAuth 2.0 par code avec PKCE ; étiquette d'adresse `subdomain` | 203 : 202 générées et `user_whoami` écrit à la main (`GET /users/me`) ; 498 exclues (hors périmètre, mots de passe, jetons, sessions, webhooks) | Listes par `/next_page`, export de recherche par curseur ; erreurs sur `/error` ; adresses de pièces jointes et d'enregistrements retirées ; déclencheur `events` |
| [`twilio`](connectors/twilio/) | 9 services (généré depuis 4 descriptions de `twilio-oai`, licence MIT recopiée) : `messages`, `calls`, `conferences`, `recordings`, `numbers`, `account`, `messaging`, `verify`, `lookup` | SID et jeton d'accès, ou clé d'API et secret, en `Basic` ; étiquette d'adresse `account_sid` | 150 : 149 générées et `account_whoami` écrit à la main (`GET /Balance.json`) ; 179 exclues (sous-comptes, clés, SIP, paiements, contrôle d'un code) | Quatre hôtes (`http.base_url`) ; corps de formulaire ; listes par adresse relative `/next_page_uri` ; erreurs sur `/code` ; adresses de rappel ni rendues ni saisies ; déclencheur `events` |
| [`mailerlite`](connectors/mailerlite/) | 5 services (généré depuis une description écrite par Lyxal d'après la documentation) : `subscribers`, `groups`, `forms`, `campaigns`, `automations` | Jeton d'API en `Bearer` | 61 ; 9 exclues (webhooks, appels groupés, étapes d'automatisation) | Listes par numéro de page et `/meta/total`, ou par curseur ; secret d'une étape webhook et adresses d'aperçu retirés ; déclencheur `events` |
| [`woocommerce`](connectors/woocommerce/) | 10 services (généré depuis une description écrite par Lyxal d'après la documentation) : `orders`, `refunds`, `customers`, `coupons`, `products`, `catalog`, `reports`, `taxes`, `shipping`, `data` | Clé client et clé secrète en `Basic` ; adresse de la boutique saisie (`config.base_url`, hôte permis par l'installation) | 106 ; 10 exclues (webhooks, réglages, moyens de paiement, appels groupés) | `destination: "user_chosen"` ; listes par l'en-tête `Link` ; erreurs sur `/code` ; clé d'une commande, lien de paiement et `meta_data` retirés ; déclencheur `events` |
| [`freshdesk`](connectors/freshdesk/) | 8 services (généré depuis une description écrite par Lyxal d'après la documentation) : `tickets`, `conversations`, `contacts`, `companies`, `agents`, `time`, `solutions`, `settings` | Clé d'API en `Basic` ; étiquette d'adresse `domain` | 94 : 93 générées et `user_whoami` écrit à la main (`GET /agents/me`) ; 6 exclues (clés d'API, boîtes, exports) | Listes par l'en-tête `Link`, recherches de dix pages au plus ; erreurs sur `/errors/0/code` ; adresses de pièces jointes et HTML qui les porte retirés ; aucun déclencheur |
| [`acuity`](connectors/acuity/) | 5 services (généré depuis une description réécrite par Lyxal d'après la référence) : `appointments`, `availability`, `clients`, `sales`, `settings` | Identifiant et clé d'API en `Basic`, ou OAuth 2.0 par code (`api-v1`) | 30 : 29 générées et `user_whoami` écrit à la main (`GET /me`) ; 7 exclues (webhooks, codes de forfait, lien de visioconférence) | Aucune liste paginée ; erreurs sur `/error` ; page de confirmation, code de forfait et lieu retirés ; déclencheur `events` |
| [`linear`](connectors/linear/) | 7 services (généré depuis le schéma GraphQL, licence MIT recopiée) : `issues`, `comments`, `projects`, `initiatives`, `documents`, `teams`, `customers` | Clé d'API telle quelle (`token_template: "{token}"`), ou OAuth 2.0 par code avec PKCE (`read`, `write`) | 199 : 198 générées et `user_whoami` écrit à la main ; 395 exclues (administration, secrets, abonnements) | Listes par `graphql_cursor` ; écritures en `success_code` sur `success` ; déclencheur `events` |
| [`intercom`](connectors/intercom/) | 7 services (généré, licence MIT recopiée) : `conversations`, `tickets`, `contacts`, `companies`, `articles`, `workspace`, `data` | Jeton d'accès en `Bearer`, ou OAuth 2.0 par code (sans portée) | 213 : 212 générées et `user_whoami` écrit à la main (`GET /me`) ; 79 exclues | En-tête `intercom-version` ; listes par numéro de page ou curseur ; erreurs sur `/errors/0/code` ; adresses signées retirées ; déclencheur `events` |
| [`sendgrid`](connectors/sendgrid/) | 11 services (généré depuis 27 descriptions, licence MIT recopiée) : `mail`, `templates`, `designs`, `contacts`, `senders`, `singlesends`, `suppressions`, `stats`, `domains`, `settings`, `account` | Clé d'API en `Bearer` | 187 ; 26 exclues, et les fichiers à secrets non repris | Listes par adresse suivante ou décalage ; erreurs par statut ; aucun « qui suis-je » (moyen saisi seul) ; aucun déclencheur |
| [`box`](connectors/box/) | 11 services (généré depuis 3 descriptions, licence Apache 2.0 recopiée) : `files`, `folders`, `collaborations`, `metadata`, `search`, `users`, `sign`, `hubs`, `ai`, `workflows`, `enterprise` | OAuth 2.0 par code | 198 : 194 générées, `user_whoami` et 3 modifications en JSON Patch écrites à la main ; 189 exclues (contenu des fichiers, liens partagés, jetons, webhooks, conformité) | En-tête `box-version` par opération ; curseur `marker` ou rang ; erreurs sur `/code` ; liens partagés et adresses signées retirés ; déclencheur `events` |
| [`mailgun`](connectors/mailgun/) | 9 services (généré ; non recopiée, aucune licence) : `messages`, `domains`, `dkim`, `events`, `suppressions`, `mailing_lists`, `templates`, `analytics`, `limits` | Clé d'API en `Basic` (nom `api`) ; région `us` ou `eu` choisie par connexion | 118 ; 149 exclues (IP dédiées, webhooks, comptes, clés, identifiants SMTP, réacheminements) | Corps de formulaire ; listes par `/paging/next` arrêtées à la page vide ; mot de passe SMTP, adresse d'archivage et adresses des messages conservés retirés ; aucun déclencheur |
| [`chargebee`](connectors/chargebee/) | 16 services (généré, licence MIT recopiée), dont `customers`, `subscriptions`, `invoices`, `credit_notes`, `quotes`, `transactions`, `catalog`, `coupons`, `usages` | Clé d'API en `Basic` ; étiquette d'adresse `site` | 377 ; 143 exclues (moyens de paiement, pages hébergées, portail, adresses signées, webhooks) | Formulaires à crochets ; curseur `/next_offset` ; en-tête `chargebee-idempotency-key` ; cartes, comptes bancaires et jetons de passerelle retirés ; aucun déclencheur |
| [`zoho_crm`](connectors/zoho_crm/) | 7 services (généré depuis 55 descriptions ; non recopiées, aucune licence) : `records`, `related_records`, `notes`, `sales`, `tags`, `metadata`, `organization` | OAuth 2.0 par code sans PKCE, en-tête `Zoho-oauthtoken` ; centre de données `us`, `eu`, `in`, `au` ou `cn` choisi par connexion | 82 : 81 générées et `organization_whoami` écrit à la main (`GET /org`) ; 181 exclues (administration, automatisations, appels groupés) | Un seul élément par écriture, son code lu par `success_code` ; listes par numéro de page ou jeton ; aucun déclencheur |
| [`pipedrive`](connectors/pipedrive/) | 18 services (généré depuis 2 descriptions ; non recopiées, aucune licence), dont `deals`, `leads`, `persons`, `organizations`, `products`, `activities`, `projects`, `notes`, `search` | Jeton d'API dans `x-api-token`, ou OAuth 2.0 par code avec PKCE ; étiquette d'adresse `company` | 262 : 261 générées et `user_whoami` écrit à la main (`GET /v1/users/me`) ; 117 exclues (dépréciées, administration, fichiers envoyés) | `success_code` sur `/success` ; curseur (v2) ou rang (v1) ; adresses de copie cachée retirées ; déclencheur `events` |
| [`klaviyo`](connectors/klaviyo/) | 20 services (généré, licence MIT recopiée), dont `profiles`, `lists`, `segments`, `events`, `campaigns`, `flows`, `templates`, `catalogs`, `coupons` | Clé privée (`token_template: "Klaviyo-API-Key {token}"`), ou OAuth 2.0 par code avec PKCE | 234 : 233 générées et `account_whoami` écrit à la main (`GET /api/accounts`) ; 203 exclues (API publique, objets propres, travaux groupés, secrets de webhook) | JSON:API ; en-tête `revision` ; `next_url` sur `/links/next` ; aucun déclencheur |
| [`figma`](connectors/figma/) | 9 services (généré, licence MIT recopiée) : `account`, `files`, `comments`, `folders`, `libraries`, `variables`, `dev_resources`, `analytics`, `webhooks` | Jeton personnel dans `X-Figma-Token`, ou OAuth 2.0 par code avec PKCE | 38 : 37 générées et `user_whoami` écrit à la main (`GET /v1/me`) ; 22 exclues (images signées, administration, secrets de webhook) | `passcode` et vignettes signées retirés ; `folder_meta_get` réservée à OAuth ; déclencheur `events` |
| [`grist`](connectors/grist/) | 7 services (généré ; non recopiée, CC BY-SA 4.0) : `account`, `workspaces`, `documents`, `tables`, `records`, `attachments`, `webhooks` | Clé d'API en `Bearer`, ou OAuth 2.0 par code avec PKCE ; étiquette d'adresse `team` | 50 : 49 générées et `user_whoami` écrit à la main (`GET /profile/user`) ; 84 exclues (écriture des droits d'accès, administration, SCIM, jetons) | Requête SQL en lecture (`SELECT` seul chez Grist) ; aucune pagination ; aucun déclencheur |
| [`posthog`](connectors/posthog/) | 16 services (généré ; non recopiée, aucune licence déclarée), dont `insights`, `dashboards`, `feature_flags`, `experiments`, `cohorts`, `persons`, `surveys`, `error_tracking` | Clé personnelle en `Bearer` ; région `us` ou `eu` choisie par connexion | 144 : 143 générées et `user_whoami` écrit à la main (`GET /api/users/@me/`) ; 2 946 exclues (requêtes libres, clés, partages, intégrations, routes internes) | Barre oblique finale ; `next_url` sur `/next` ; aucun déclencheur |
| [`hunter`](connectors/hunter/) | 8 services (généré depuis une description écrite pour Lyxal) : `account`, `search`, `enrichment`, `leads`, `companies`, `sequences`, `messages`, listes | Clé d'API dans `x-api-key` | 90 : 88 générées, `user_whoami` (`GET /v2/account`) et `email_verify` écrits à la main ; 26 exclues (clés, webhooks, travaux groupés) | Vérification en cours (`202`) à reprendre ; un destinataire de séquence par appel (`success_code`) ; aucun déclencheur |
| [`freshservice`](connectors/freshservice/) | 10 services (généré depuis une description écrite pour Lyxal) : `tickets`, `requests`, `conversations`, `tasks`, `problems`, `changes`, `people`, `assets`, `solutions`, `settings` | Clé d'API en `Basic` ; étiquette d'adresse `domain` | 166 générées ; 12 exclues (agents, effacements définitifs, pièce jointe, journal) | En-tête `Link`, ou page et total ; textes HTML retirés quand le texte simple existe ; aucun déclencheur |
| [`baserow`](connectors/baserow/) | `rows`, `tables` (généré ; extrait sous licence MIT recopié) | Jeton de base sous `Token {token}` | 11 générées ; 6 exclues | Barre oblique finale ; service hébergé par Baserow seulement ; adresses des fichiers retirées ; aucun déclencheur |
| [`tally`](connectors/tally/) | 6 services (généré ; non recopiée) : `account`, `forms`, `submissions`, `analytics`, `workspaces`, `webhooks` | Clé d'API en `Bearer` | 29 : 28 générées et `user_whoami` écrit à la main (`GET /users/me`) ; 10 exclues (membres, webhooks) | En-tête `tally-version` ; déclencheur `events` |
| [`fathom`](connectors/fathom/) | 4 services (généré ; non recopiée, aucune licence) : `meetings`, `recordings`, `teams`, `webhooks` | Clé d'API dans `x-api-key` | 8 générées ; 3 exclues (téléchargements, création de webhook) | Curseur `next_cursor` ; liens de partage et d'entrée retirés ; déclencheur `events` |
| [`bamboohr`](connectors/bamboohr/) | 7 services (généré ; non recopiée, aucune licence) : `account`, `people`, `time_off`, `time_tracking`, `goals`, `recruiting`, `settings` | Clé d'API en `Basic` ; étiquette d'adresse `company` | 81 : 76 générées et 5 écrites à la main (`user_whoami`, lectures des fiches) ; 320 exclues ou hors périmètre (paie, identité, fichiers, rapports) | Champs des fiches en liste fermée ; aucun déclencheur |
| [`cal_com`](connectors/cal_com/) | 14 services (généré ; non recopiée, dépôt sous AGPL-3.0) : réservations, types de rendez-vous, horaires, créneaux, absences, équipes, webhooks | Clé d'API en `Bearer`, ou OAuth 2.0 par code | 106 : 105 générées et `user_whoami` écrit à la main (`GET /v2/me`) ; clés, clients OAuth, organisations, agendas externes et visio exclus (386) | En-tête `cal-api-version` par opération ; refus lus sur `/status` (`success_code`) ; liens de réunion retirés ; déclencheur `events` |
| [`attio`](connectors/attio/) | 14 services (généré ; non recopiée, aucune licence) : objets, attributs, fiches, listes, notes, tâches, commentaires, réunions, séquences | Jeton d'accès en `Bearer`, ou OAuth 2.0 par code avec PKCE | 98 : 97 générées et `user_whoami` écrit à la main (`GET /v2/self`) ; 11 exclues (SQL libre, courriels, fichiers, secrets de webhook) | Compte extérieur : espace de travail ; déclencheur `events` |
| [`pandadoc`](connectors/pandadoc/) | 12 services (généré, licence MIT recopiée) : documents, destinataires, modèles, contacts, devis, catalogue, notaires, membres | Clé d'API sous `API-Key {token}`, ou OAuth 2.0 par code (`read`, `write`) ; région `us` ou `eu` | 100 : 99 générées et `user_whoami` écrit à la main ; sessions, téléchargements, clés, envois de fichiers et lots exclus (37) | Liens et codes d'accès des destinataires retirés ; aucun déclencheur |
| [`bitly`](connectors/bitly/) | 10 services (généré, licence Apache 2.0 recopiée) : liens, liens personnalisés, domaines, groupes, campagnes, codes QR, pages, mesures | Jeton d'accès en `Bearer`, ou OAuth 2.0 par code avec PKCE | 135 : 134 générées et `user_whoami` écrit à la main (`GET /user`) ; 11 exclues (lots, images, webhooks) | Aucune portée chez Bitly ; aucun déclencheur |
| [`surveymonkey`](connectors/surveymonkey/) | 14 services (généré depuis une description écrite pour Lyxal), dont `surveys`, `questions`, `collectors`, `messages`, `contacts`, `responses`, `results`, `workgroups` | Jeton d'accès en `Bearer`, ou OAuth 2.0 par code ; centre de données `us`, `eu` ou `ca` choisi par connexion | 128 : 127 générées et `user_whoami` écrit à la main (`GET /users/me`) ; 17 exclues (lots, page publique, secrets de webhook) | `next_url` sur `/links/next` ; mots de passe et liens personnels retirés ; aucun déclencheur |
| [`opendatasoft`](connectors/opendatasoft/) | `catalog`, `datasets` de tout portail Opendatasoft (généré ; non recopiée) | aucune, ou clé d'API (`Apikey`) ; adresse saisie | 7 : générées ; 9 exclues (exports) | Portail à l'adresse saisie ; mêmes réglages que `bodacc` ; essai : liste des jeux de données |
| [`data_fair`](connectors/data_fair/) | `catalog`, `datasets`, `lines` de toute instance Data Fair (généré ; non recopiée) | aucune, ou clé d'API (`x-apiKey`) ; adresse saisie | 17 : générées ; 62 exclues (écritures, administration, fichiers) | Mêmes réglages que `data_ademe` ; pages des lignes par l'adresse `next` |
| [`odoo`](connectors/odoo/) | `account`, `records`, `documents` (écrit à la main, API JSON-2) | Clé d'API (`Bearer`), base facultative ; adresse saisie | 15 | Modèles d'une liste fermée, champs à secret refusés ; page dans le corps, tri complété par `id` ; « qui suis-je » `user_whoami` |
| [`prestashop`](connectors/prestashop/) | `products`, `catalog`, `customers`, `settings`, `webservice` (généré depuis une description écrite par Lyxal ; webservice à la main) | Connexion d'application propre (Admin API 9), ou clé du webservice en `Basic` ; adresse saisie | 47 : 44 générées | Chaque opération est réservée à son moyen ; commandes et paiements lus par `webservice_record_list` ; écritures par l'Admin API seule |
| [`dolibarr`](connectors/dolibarr/) | 7 services (généré depuis une description écrite par Lyxal) | Clé d'API (`DOLAPIKEY`) ; adresse saisie | 71 : 70 générées et `record_list` | Liste vide rendue en `404` lue comme une fin de liste ; prix et taux de TVA exigés sur chaque ligne |
| [`wordpress`](connectors/wordpress/) | `posts`, `comments`, `taxonomies`, `media`, `site` (généré depuis une description écrite par Lyxal) | Mot de passe d'application en `Basic` ; adresse saisie | 34 : générées | Listes par l'en-tête `Link` ; champs `meta` retirés ; en-tête `cache-control` fixé |
| [`magento`](connectors/magento/) | 8 services (généré depuis une description écrite par Lyxal) | Jeton d'intégration (`Bearer`) ; adresse saisie jusqu'à la vue de boutique | 41 : 40 générées et `record_list` | Fin de liste par `total_count` ; réponse `false` lue comme un refus (`success_code`, pointeur vide) |
| [`salesforce`](connectors/salesforce/) | `organization`, `records`, `search`, `processes`, `files` (écrit à la main, API REST v67.0) | OAuth 2.0 par code avec PKCE (`api`, `refresh_token`) ; `environment` `production` ou `sandbox` | 35 | Adresse par `{instance.*}` ; compte extérieur `/id` ; SOQL en lecture seule, noms à secret refusés ; écritures sur une liste fermée d'objets, à valeurs simples |
| [`aircall`](connectors/aircall/) | 12 services (généré depuis une description écrite par Lyxal) | Clé d'API en `Basic`, ou OAuth 2.0 par code (`public_api`) | 131 : 130 générées et `account_whoami` | `next_page_link` ; enregistrements et leurs liens retirés ; déclencheur `events` |
| [`crisp`](connectors/crisp/) | 8 services (généré depuis une description écrite par Lyxal) | Jeton d'un site en `Basic`, en-tête `x-crisp-tier` ; étiquette d'adresse `website_id` | 117 : générées | Page dans le chemin, donnée par l'appelant ; aucun déclencheur |
| [`nocrm`](connectors/nocrm/) | 8 services (généré depuis une description écrite par Lyxal) | Clé d'API (`x-api-key`) ; étiquette d'adresse `subdomain` | 72 : générées | 2 000 requêtes par jour ; aucun déclencheur |
| [`folk`](connectors/folk/) | 9 services (généré ; non recopiée) | Clé d'API en `Bearer` | 90 : générées ; 18 exclues (lots, dépréciées, création de webhook) | `Idempotency-Key` sur les écritures ; déclencheur `events` |
| [`close`](connectors/close/) | 21 services (généré ; non recopiée) | Clé d'API en `Basic`, ou OAuth 2.0 par code | 259 : 248 générées, 11 écrites à la main ; 49 exclues (corps non décrits, exports, fichiers, webhook) | `_skip` et `_limit` ; champs personnalisés contrôlés un par un ; aucun déclencheur |
| [`gocardless`](connectors/gocardless/) | 8 services (généré ; non recopiée) | Jeton en `Bearer`, ou OAuth 2.0 par code ; `environment` | 119 : 118 générées et `creditor_whoami` ; 21 exclues (virements sortants signés, adresses signées, dépréciées) | `GoCardless-Version` ; `Idempotency-Key` ; montants en entier ; déclencheur `events` |
| [`mollie`](connectors/mollie/) | 7 services (généré ; non recopiée) | Clé ou jeton en `Bearer`, ou OAuth 2.0 par code sans PKCE | 155 : 153 générées et deux « qui suis-je » ; 16 exclues (requêtes signées, adresses signées, codes, secrets) | Montants en texte ; suite `/_links/next/href` ; `testmode` ; déclencheur `events` |
| [`paypal`](connectors/paypal/) | 14 services (généré depuis 12 descriptions OpenAPI 3.2 ; non recopiées) | `client_credentials` ; `environment` | 137 : 136 générées et `transaction_changes` ; 3 exclues | `PayPal-Request-Id` là où il est déclaré ; montants en texte ; carte par `vault_id` seulement ; déclencheur `transactions_polled` |
| [`payplug`](connectors/payplug/) | `payments`, `installment_plans` (généré depuis une description écrite par Lyxal) | Clé d'API en `Bearer` | 16 : 11 générées, 5 écrites à la main ; 2 exclues (relevés) | `PayPlug-Version` ; pages depuis 0, `has_more` ; aucune clé d'idempotence ; déclencheur `payments_polled` |
| [`stancer`](connectors/stancer/) | `payments`, `customers`, `account`, `api` (généré ; non recopiée) | Clé d'API en `Basic` | 66 : 65 générées et `payment_changes` ; 13 exclues (carte, secret d'alerte, dépréciées) | `Idempotency-Key` ; listes `start` et `limit` ; déclencheur `payments_polled` |
| [`square`](connectors/square/) | 15 services (généré ; non recopiée) | Jeton en `Bearer`, ou OAuth 2.0 par code ; `environment` | 294 : 293 générées et `merchant_whoami` ; 39 exclues | `Square-Version` ; `idempotency_key` dans le corps ; source de paiement enregistrée ou notée à la main ; déclencheur `events` |
| [`chift`](connectors/chift/) | 17 services (généré ; non recopiée) | Clé d'API en trois parties, jeton de 30 minutes (`session`) | 237 : générées ; 11 exclues | `x-chift-client-requestid` ; client désigné par `consumer_id` ; déclencheur `events` |
| [`xero`](connectors/xero/) | 14 services (généré ; recopiées dans `specs/xero/`) | OAuth 2.0 par code sans PKCE, portées fines | 256 : 253 générées et 3 écrites à la main ; 22 exclues (corps binaire brut) | `xero_tenant_id` à chaque appel ; `Idempotency-Key` ; 60 appels par minute ; déclencheur `events` |
| [`sage_accounting`](connectors/sage_accounting/) | 15 services (généré ; non recopiée) | OAuth 2.0 par code avec PKCE (`filter=apiv3.1`) | 286 : 283 générées et 3 écrites à la main | Canada, Royaume-Uni et Irlande seulement ; `x_business` ; `idempotency_id` ; déclencheur `documents_polled` |
| [`vosfactures`](connectors/vosfactures/) | 7 services (généré depuis une description écrite par Lyxal) | Code API en `Bearer` ; étiquette d'adresse `account` | 64 : 62 générées et 2 écrites à la main ; 9 exclues | `oid` et `oid_unique` contre les doublons ; déclencheur `documents_polled` |
| [`myunisoft`](connectors/myunisoft/) | 12 services (généré depuis une description écrite par Lyxal) | Clé de dossier ou de cabinet (`composite_key`), ou compte de cabinet (`session`) ; clé de partenaire en en-tête | 153 : 151 générées et 2 écrites à la main ; 25 exclues | `society_id` avec un accès cabinet ; déclencheurs `events` et `entries_polled` |
| [`sage_active`](connectors/sage_active/) | 10 services (écrit à la main, GraphQL) | OAuth 2.0 par code sans PKCE ; `subscription_key` en en-tête `x-api-key` ; région `fr`, `es` ou `de` | 202 | `organization_id` à chaque appel ; `errors` d'un `200` lu comme un refus ; déclencheur `records_polled` |
| [`jira`](connectors/jira/) | 11 services (généré ; recopiée dans `specs/jira/`) | Jeton d'API à portées en `Basic`, ou OAuth 2.0 par code sans PKCE ; étiquette d'adresse `cloud_id` | 271 : 266 générées et 5 écrites à la main ; 366 exclues | Textes riches au format ADF ; déclencheurs `events` et `issues_polled` |
| [`confluence`](connectors/confluence/) | 14 services (généré depuis les API v2 et v1 ; non recopiées) | Les mêmes que `jira` | 204 : 142 générées et 62 écrites à la main (dont 59 listes à curseur) ; 248 exclues | `body-format` choisit la forme du texte ; déclencheur `pages_polled` |
| [`gitlab`](connectors/gitlab/) | 9 services (généré ; périmètre `[scope]` ; non recopiée) | Jeton en `Bearer`, ou OAuth 2.0 par code ; adresse saisie | 373 : 367 générées et 6 écrites à la main ; 1 620 exclues | gitlab.com ou site du client ; déclencheurs `events`, `events_token`, `issues_polled` et `merge_requests_polled` |
| [`bitbucket`](connectors/bitbucket/) | 9 services (généré ; non recopiée) | Jeton d'API à portées en `Basic`, ou OAuth 2.0 par code sans PKCE | 190 : 183 générées et 7 écrites à la main ; 115 exclues | Portées cochées sur le consommateur OAuth ; déclencheur `events` |
| [`miro`](connectors/miro/) | 8 services (généré ; non recopiée) | Jeton en `Bearer`, ou OAuth 2.0 par code sans PKCE | 80 : 72 générées et 8 écrites à la main ; 125 exclues | Webhooks retirés par Miro ; déclencheur `boards_polled` |
| [`smartsheet`](connectors/smartsheet/) | 12 services (généré ; non recopiée) | Jeton en `Bearer`, ou OAuth 2.0 par code sans PKCE ; région `us`, `eu` ou `au` | 169 : 167 générées et 2 écrites à la main ; 22 exclues | Offre Business ou Enterprise ; déclencheur `row_changes` |
| [`kizeo_forms`](connectors/kizeo_forms/) | 6 services (généré d'après une description écrite par Lyxal, `specs/kizeo_forms/`) | Jeton posé tel quel dans `Authorization` | 50 : 48 générées et 2 écrites à la main ; 1 exclue | Refus rendus dans un `200` sur 6 écritures ; déclencheur `form_data_polled` |
| [`yuman`](connectors/yuman/) | 8 services (généré ; non recopiée) | Clé en `Bearer` | 152 : 151 générées et 1 écrite à la main | Recherches en POST lues comme des lectures ; déclencheur `workorders_polled` |
| [`synchroteam`](connectors/synchroteam/) | 15 services (généré d'après une description écrite par Lyxal, `specs/synchroteam/`) | Domaine et clé d'API en `Basic` | 107 : 106 générées et 1 écrite à la main | Une seule opération pour créer ou modifier (`*_upsert`) ; déclencheur `jobs_polled` |
| [`dashdoc`](connectors/dashdoc/) | 8 services (généré ; non recopiée) | Jeton sous le gabarit `Token {token}` ; environnement `production` ou `sandbox` | 169 ; 7 exclues | Module payant ; déclencheur `events` |
| [`mapotempo`](connectors/mapotempo/) | 7 services (généré depuis Swagger 2.0 ; non recopiée) | Clé personnelle posée telle quelle dans `Authorization` | 182 ; 29 exclues | Corps JSON à la place des formulaires décrits ; `ref:<référence>` à la place d'un identifiant ; aucun déclencheur |
| [`samsara`](connectors/samsara/) | 9 services (généré ; non recopiée) | Jeton en `Bearer`, ou OAuth 2.0 par code sans PKCE ; région `eu`, `ca` ou `us` | 268 : 265 générées et 3 écrites à la main ; 184 exclues | Versions stables seulement ; déclencheurs `routes_polled` et `form_submissions_polled` |
| [`learning360`](connectors/learning360/) | 9 services (généré ; non recopiée) | Identifiant et secret d'API échangés contre un jeton (`session`) ; région `eu` ou `us` | 148 : 145 générées et 3 écrites à la main ; 12 exclues | Déclencheur `events` (Standard Webhooks) |
| [`edusign`](connectors/edusign/) | 13 services (généré ; non recopiée) | Clé en `Bearer` | 240 : 239 générées et 1 écrite à la main ; 13 exclues | Anciennes routes à refus rendu dans un `200` ; déclencheur `events` |
| [`wedof`](connectors/wedof/) | 10 services (généré ; non recopiée) | Clé dans `x-api-key` | 228 : 223 générées et 5 écrites à la main ; 20 exclues | Dossiers CPF ; déclencheurs `registration_folders_polled` et `certification_folders_polled` |
| [`dendreo`](connectors/dendreo/) | 7 services (généré ; non recopiée) | Clé et identifiant du compte (`composite_key`) | 85 : 83 générées et 2 écrites à la main | API V2 ; déclencheurs `actions_de_formation_polled` et `participants_polled` |
| [`moodle`](connectors/moodle/) | 7 services (écrit à la main) | Jeton de service web (`body_key`) ; adresse saisie | 55 | Une seule adresse, fonction dans `wsfunction`, paramètres en formulaire à crochets ; refus rendus dans un `200` (`errorcode`) ; déclencheur `submissions_polled` |
| [`welcome_to_the_jungle`](connectors/welcome_to_the_jungle/) | 3 services (généré ; non recopiée) | Jeton en `Bearer` | 33 : 32 générées et 1 écrite à la main ; 3 exclues | Déclencheur `candidates_polled` (une offre) |
| [`teamtailor`](connectors/teamtailor/) | 9 services (généré ; non recopiée) | Clé sous le gabarit `Token token={token}` ; région `eu` ou `na` | 197 : 195 générées et 2 écrites à la main ; 2 exclues | JSON:API, en-tête `x-api-version` fixé ; déclencheur `job_applications_polled` |
| [`personio`](connectors/personio/) | 10 services (généré ; non recopiée) | `oauth2_client_credentials` | 69 ; 6 exclues | API v2 ; déclencheur `events` |
| [`hibob`](connectors/hibob/) | 9 services (généré ; non recopiée) | Utilisateur de service en `Basic` | 202 : 201 générées et 1 écrite à la main ; 32 exclues | Déclencheur `time_off_requests_polled` |
| [`recruitee`](connectors/recruitee/) | 7 services (généré ; non recopiée) | Jeton personnel en `Bearer` ; étiquette `company` | 227 ; 48 exclues | Déclencheur `events` |
| [`workable`](connectors/workable/) | 8 services (généré ; non recopiée) | Jeton en `Bearer` ; étiquette `subdomain` | 101 : 100 générées et 1 écrite à la main ; 6 exclues | Une requête par seconde ; déclencheur `candidates_polled` |
| [`mews`](connectors/mews/) | 12 services (généré ; non recopiée) | `body_key` : deux jetons dans le corps JSON ; étiquette `environment` | 204 : 202 générées et 2 écrites à la main ; 23 exclues | Toutes les opérations en `POST` ; déclencheur `reservations_polled` |
| [`cloudbeds`](connectors/cloudbeds/) | 11 services (généré ; non recopiée) | Clé en `x-api-key` | 277 : 275 générées et 2 écrites à la main ; 38 exclues | Refus lus dans `success` ; déclencheurs `events`, `reservations_polled` |
| [`guesty`](connectors/guesty/) | 13 services (généré ; non recopiée) | `oauth2_client_credentials` | 335 : 333 générées et 2 écrites à la main ; 52 exclues | Cinq jetons par 24 heures ; déclencheurs `events`, `reservations_polled` |
| [`hostaway`](connectors/hostaway/) | 10 services (généré ; non recopiée) | `oauth2_client_credentials` | 108 : 106 générées et 2 écrites à la main ; 27 exclues | Refus lus dans `status` ; déclencheur `reservations_polled` |
| [`beds24`](connectors/beds24/) | 6 services (généré ; non recopiée) | `session` en `GET`, ou jeton de lecture en en-tête `token` | 26 : 24 générées et 2 écrites à la main ; 14 exclues | Écritures par un seul élément (`single_root`) ; déclencheur `bookings_polled` |
| [`lightspeed_retail`](connectors/lightspeed_retail/) | 10 services (généré ; non recopiée) | `oauth2_code`, ou jeton personnel (`bearer`) ; étiquette `domain_prefix` | 196 : 194 générées et 2 écrites à la main ; 22 exclues | Suite des listes par `version` ; déclencheur `sales_polled` |
| [`lightspeed_restaurant`](connectors/lightspeed_restaurant/) | 5 services (généré ; non recopiée) | `oauth2_code` ; étiquette `environment` | 72 : 70 générées et 2 écrites à la main ; 18 exclues | Quatre paginations selon la famille ; déclencheur `sales_polled` |
| [`thefork`](connectors/thefork/) | 4 services (généré ; non recopiée) | `oauth2_client_credentials`, `token_params` `audience` | 17 : 15 générées et 2 écrites à la main ; 6 exclues | Essai par une réservation inconnue (404 attendu) ; déclencheur `reservations_polled` |
| [`innovorder`](connectors/innovorder/) | 6 services (généré ; non recopiée) | `session` en formulaire ; étiquette `environment` | 120 : 118 générées et 2 écrites à la main ; 267 exclues | Déclencheur `orders_polled` |
| [`hubrise`](connectors/hubrise/) | 6 services (généré ; non recopiée) | `oauth2_code`, jeton en `x-access-token`, révocation | 62 : 60 générées et 2 écrites à la main ; 2 exclues | Suite des listes par `next_header` ; déclencheur `orders_polled` |
| [`shippo`](connectors/shippo/) | 8 services (généré ; non recopiée) | `bearer` sous gabarit `ShippoToken` | 58 : 53 générées et 5 écrites à la main ; 15 exclues | Statut `ERROR` d'un 201 lu comme un refus ; déclencheur `labels_polled` |
| [`back_market`](connectors/back_market/) | 5 services (généré ; non recopiée) | `bearer` sous gabarit `Basic` ; étiquette `platform` | 37 : 36 générées et 1 écrite à la main ; 6 exclues | Déclencheur `orders_polled` |
| [`lengow`](connectors/lengow/) | 6 services (généré ; non recopiée) | `session` | 21 : 19 générées et 2 écrites à la main ; 4 exclues | Déclencheur `orders_polled` |
| [`ups`](connectors/ups/) | 8 services (généré ; recopiée dans `specs/ups/`) | `oauth2_client_credentials` ; étiquette `environment` | 31 générées | Aucun déclencheur |
| [`ebay`](connectors/ebay/) | 11 services (généré ; non recopiée) | `session` sur un jeton de renouvellement, `oauth2_client_credentials` ; étiquette `environment` | 151 : 146 générées et 5 écrites à la main ; 9 exclues | Déclencheur `orders_polled` |
| [`colissimo`](connectors/colissimo/) | 2 services (fonctions propres ; non recopiée) | `api_key_header` ; `config.environment` | 9 ; 8 exclues | Fichiers en plusieurs parties (`multipart`) ; aucun déclencheur |
| [`smsmode`](connectors/smsmode/) | 3 services (généré ; non recopiée) | `api_key_header` | 29 : 28 générées et 1 écrite à la main | Déclencheur `replies_polled` |
| [`la_growth_machine`](connectors/la_growth_machine/) | 13 services (généré ; non recopiée) | `bearer` | 63 : 58 générées et 5 écrites à la main ; 12 exclues | Déclencheur `replies_polled` |
| [`systeme_io`](connectors/systeme_io/) | 16 services (généré ; non recopiée) | `api_key_header` | 172 générées ; 23 exclues | Modifications en merge-patch ; déclencheur `events` |
| [`octopush`](connectors/octopush/) | 13 services (généré ; non recopiée) | `composite_key` | 47 générées ; 8 exclues | Déclencheur `events` à secret partagé |
| [`batch`](connectors/batch/) | 8 services (généré ; non recopiée) | `composite_key` | 28 générées ; 2 exclues | Déclencheurs `events` et `event_batches` à secret partagé |
| [`customer_io`](connectors/customer_io/) | 18 services (généré ; non recopiée) | `bearer` ; étiquette `region` | 230 générées ; 50 exclues | Deux hôtes par région ; déclencheur `events` |
| [`avis_verifies`](connectors/avis_verifies/) | 3 services (généré ; non recopiée) | `oauth2_client_credentials` | 8 : 6 générées et 2 écrites à la main | Déclencheurs `product_reviews_polled` et `brand_reviews_polled` |
| [`partoo`](connectors/partoo/) | 6 services (généré ; non recopiée) | `api_key_header` ; étiquette `environment` | 142 : 141 générées et 1 écrite à la main ; 27 exclues | Déclencheurs `events` (signature Ed25519) et `reviews_polled` |
| [`trustpilot`](connectors/trustpilot/) | 7 services (généré ; non recopiée) | `oauth2_client_credentials` avec la clé jointe, ou `api_key_header` seule pour les lectures publiques | 77 : 76 générées et 1 écrite à la main ; 5 exclues | Déclencheur `reviews_polled` |
| [`mention`](connectors/mention/) | 3 services (généré ; non recopiée) | `bearer`, `oauth2_code` | 35 : 33 générées et 2 écrites à la main | Déclencheur `mentions_polled` |
| [`buffer`](connectors/buffer/) | 6 services (GraphQL, généré ; non recopiée) | `bearer`, `oauth2_code` (PKCE) | 74 : 72 générées et 2 écrites à la main ; 2 exclues | Commentaires avec la clé d'API seulement ; déclencheur `posts_polled` |
| [`pinterest`](connectors/pinterest/) | 6 services (généré ; non recopiée) | `oauth2_code` ; étiquette `environment` | 96 : 95 générées et 1 écrite à la main ; 229 exclues | Publicité en lecture ; aucun déclencheur |
| [`docusign`](connectors/docusign/) | 7 services (généré sur un périmètre écrit ; non recopiée) | `oauth2_code` (PKCE) ; étiquettes `environment`, `server`, `account_id` | 56 : 54 générées et 2 écrites à la main | Déclencheurs `events` (HMAC) et `envelopes_polled` |
| [`dropbox_sign`](connectors/dropbox_sign/) | 5 services (généré ; non recopiée) | `basic` (clé d'API) | 46 : 44 générées et 2 écrites à la main ; 39 exclues | En-tête `idempotency-key` ; aucun déclencheur |
| [`goodflag`](connectors/goodflag/) | 7 services (généré ; non recopiée) | `bearer` ; adresse de la plateforme saisie | 51 : 49 générées et 2 écrites à la main ; 24 exclues | Déclencheur `events` (secret partagé) |
| [`universign`](connectors/universign/) | 7 services (généré sur une description écrite ; non recopiée) | `bearer` ; étiquette `environment` | 40 : 37 générées et 3 écrites à la main ; 33 exclues | Déclencheur `transactions_closed` |
| [`docuseal`](connectors/docuseal/) | 3 services (généré ; non recopiée) | `api_key_header` ; région `us` ou `eu` | 23 : 20 générées et 3 écrites à la main ; 3 exclues | Déclencheur `submitters_completed` |
| [`pdfmonkey`](connectors/pdfmonkey/) | 4 services (généré sur une description écrite ; non recopiée) | `bearer` | 24 : 22 générées et 2 écrites à la main | Déclencheur `documents_generated` |
| [`webhook`](connectors/webhook/) | aucun | aucune (réception seule) | aucune | Webhook entrant générique : déclencheurs `received` (HMAC-SHA256 horodaté) et `received_token` (jeton partagé) ; point d'arrivée de l'organisation, sans connexion |

Déclencheurs de webhooks (§14) : `slack` → `events` (webhook d'application, signature `v0`,
défi `url_verification`, routage par `team_id`) ; `stripe` → `events` (point d'arrivée par
connexion, signature `v1`, créé par l'API si la clé le permet) ; `google` → `calendar_events`
(canal `watch` d'un agenda, jeton de canal, message `sync`) ; `microsoft` → `mail_messages` et
`calendar_events` (abonnements Graph, `clientState`, poignée de main `validationToken`, cycle de
vie) ; `github` → `repo_events` et `org_events` (abonnement `github_hook` créé par l'API,
`X-Hub-Signature-256`) ; `notion` → `events` (webhook saisi, jeton reçu par la poignée de main
`notion_verification_token`, `X-Notion-Signature`) ; `dropbox` → `changes` (webhook saisi,
poignée de main `dropbox_challenge`, `X-Dropbox-Signature`) ; `brevo` → `transactional_events` et
`marketing_events` (abonnement `brevo_webhook` créé par l'API, jeton porteur vérifié en
`shared_token`) ; `whatsapp` → `events` (webhook saisi, poignée de main `meta_hub_challenge`,
`X-Hub-Signature-256`, éléments `entry[]`) ; `qonto` → `events` (abonnement
`qonto_webhook_subscription`, `X-Qonto-Signature` `t=…,v1=…`, secret rendu par Qonto) ;
`pennylane` → `events` (abonnement `pennylane_webhook_subscription`, `X-Pennylane-Signature`) ;
`shopify` → `events` (abonnement `shopify_webhook_subscription` par sujet, `X-Shopify-Hmac-Sha256`
en Base64, secret de l'application saisi, identifiant `X-Shopify-Webhook-Id`, sujet
`X-Shopify-Topic`) ; `swan` → `events` (webhook saisi, secret partagé choisi dans Swan et saisi,
vérifié en `shared_token` sur `x-swan-secret`, identifiant `/eventId`, type `/eventType`) ;
`ankorstore` → `events` (webhook saisi, HMAC-SHA256 du corps dans `signature`, secret affiché par
Ankorstore et saisi, identifiant `/meta/event/id`, type `/meta/event/type`) ; `asana` → `events`
(webhook saisi, secret reçu par la poignée de main `asana_hook_secret`, `X-Hook-Signature`,
éléments `/events`) ; `clickup` → `events` (webhook saisi, HMAC-SHA256 du corps dans
`X-Signature`, type `/event`) ; `calendly` → `events` (webhook saisi, `Calendly-Webhook-Signature`
`t=…,v1=…`, type `/event`) ; `todoist` → `events` (webhook d'application,
`X-Todoist-Hmac-SHA256` en Base64, routage par `/user_id`, identifiant `X-Todoist-Delivery-ID`,
type `/event_name`) ; `mailchimp` → `events` (webhook saisi, `X-Mailchimp-Signature` `t=…,v1=…`,
corps de formulaire, type `/type`) ; `typeform` → `events` (webhook saisi, `Typeform-Signature`
`sha256=` en Base64, identifiant `/event_id`, type `/event_type`) ; `quickbooks` → `events` (webhook
d'application saisi, `intuit-signature` en Base64, tableau CloudEvents : identifiant `/id`, type
`/type` de chaque élément) et `events_legacy` (éléments `/eventNotifications`) ; `hubspot`, `trello`,
`intercom`, `webflow`, `box` et `zendesk` → `events` (lot F5, tableau du README) ; `twilio` → `events` (webhook saisi, `X-Twilio-Signature`, HMAC-SHA1 de l'adresse et des
paramètres triés, corps de formulaire, secret : jeton d'accès du compte) ; `mailerlite` → `events`
(webhook saisi, HMAC-SHA256 du corps en hexadécimal dans `Signature`) ; `woocommerce` → `events`
(webhook saisi, `X-WC-Webhook-Signature` en Base64, identifiant `X-WC-Webhook-Delivery-ID`, type
`X-WC-Webhook-Topic`) ; `acuity` → `events` (webhook saisi, `X-Acuity-Signature`, HMAC-SHA256 du corps
en Base64, corps de formulaire, secret : clé d'API) ; `linear` → `events` (webhook saisi,
`Linear-Signature` en hexadécimal, identifiant `Linear-Delivery`) ; `pipedrive` → `events` (webhook
saisi, identifiants `Basic` de l'en-tête `Authorization` comparés en entier, `shared_token`) ; `figma` →
`events` (webhook saisi, `passcode` recopié dans le corps, `shared_token`) ; `tally` → `events` (webhook
saisi, `Tally-Signature`, HMAC-SHA256 du corps en Base64) ; `fathom` → `events` (webhook saisi, signature
Svix : `webhook-id`, `webhook-timestamp`, `webhook-signature`, secret `whsec_…`) ; `cal_com` → `events`
(webhook saisi, `X-Cal-Signature-256`, HMAC-SHA256 du corps en hexadécimal, type `/triggerEvent`) ;
`attio` → `events` (webhook saisi, `Attio-Signature`, HMAC-SHA256 du corps en hexadécimal, identifiant
`Idempotency-Key`, type `/events/0/event_type`) ; `folk` → `events` (webhook saisi, « Standard
Webhooks » : `webhook-id`, `webhook-timestamp`, `webhook-signature`) ; `aircall` → `events` (webhook
saisi, jeton `/token` du corps, `shared_token`) ; `gocardless` → `events` (webhook saisi, lot d'événements,
`Webhook-Signature`, HMAC-SHA256 du corps en hexadécimal) ; `mollie` → `events` (webhook saisi de nouvelle
génération, `X-Mollie-Signature`, préfixe `sha256=`) ; `square` → `events` (webhook saisi,
`x-square-hmacsha256-signature`, HMAC-SHA256 de l'adresse suivie du corps, en Base64) ; `chift` → `events` (webhook saisi,
`x-chift-signature`, HMAC-SHA256 du corps en hexadécimal, type `/event`) ; `xero` → `events` (webhook saisi, lot
`/events`, `x-xero-signature` en Base64, type `/eventCategory`) ; `myunisoft` → `events` (webhook saisi, tableau à
la racine, en-tête `signature`, HMAC-SHA256 du corps suivi de l'en-tête `date` en millisecondes, type `/name`) ; `jira` → `events` (webhook saisi,
`X-Hub-Signature`, préfixe `sha256=`, identifiant `X-Atlassian-Webhook-Identifier`, type `/webhookEvent`) ;
`dashdoc` → `events` (webhook saisi, jeton comparé dans `Authorization`) ;
`bitbucket` → `events` (webhook saisi, `X-Hub-Signature`, préfixe `sha256=`, identifiant `X-Request-UUID`, type
`X-Event-Key`) ; `gitlab` → `events` (webhook saisi, « Standard Webhooks », secret `whsec_…`, GitLab 19.1) et
`events_token` (jeton `X-Gitlab-Token` comparé, `shared_token`, pour les sites plus anciens).
Déclencheurs par interrogation (§15) : `google` → `gmail_messages` (historique Gmail,
curseur `historyId`), `calendar_changes` (Agenda, curseur `syncToken`) et `drive_changes` (Drive,
curseur `pageToken` de `changes.getStartPageToken` puis `newStartPageToken`) ; `microsoft` →
`mail_changes`, `calendar_changes` et `drive_changes` (requêtes delta, curseur `@odata.deltaLink` ;
agenda par `calendarView/delta` dans une fenêtre `past_days` / `future_days`, curseur précédé du
début de la fenêtre, fenêtre glissée par un curseur repris neuf) ;
`stripe` → `events_polled` (liste des événements, curseur = plus grand `created` vu) ; `github`
→ `notifications` (curseur = plus grand `updated_at`) et `repo_events_polled` (curseur = plus
grand identifiant d'événement) ; `notion` → `pages` (recherche triée par `last_edited_time`) et
`entries` (requête d'une source de données filtrée `on_or_after`) ; `dropbox` → `files` (curseur
de `files/list_folder`, `reset` repris neuf) ; `hubspot` → `crm_objects` (recherche d'un type
d'objet filtrée sur la date de dernière modification, curseur = plus grand `updatedAt`) ;
`brevo` → `email_events` (événements des courriels transactionnels, fenêtre au jour, curseur =
plus grand horodatage à la seconde) ; `qonto` → `transactions` (transactions d'un compte,
curseur = plus grand `updated_at`) ; `pennylane` → `changes` (journal des changements d'une
ressource, curseur = plus grand `processed_at`, 4 semaines conservées) ; `paypal` →
`transactions_polled` (fenêtres closes d'un jour au plus, finies trois heures plus tôt, curseur = fin de la
fenêtre) ; `payplug` → `payments_polled` (paiements réussis, liste relue jusqu'à 15 jours avant le curseur,
curseur = plus grand `paid_at`) ; `stancer` → `payments_polled` (paiements créés, curseur = plus grand `created`) ;
`sage_accounting` → `documents_polled` (une ressource, `updated_or_created_since`, curseur = plus grand
`updated_at`) ; `vosfactures` → `documents_polled` (documents triés par date de modification, lus jusqu'au curseur) ;
`myunisoft` → `entries_polled` (écritures enregistrées depuis le curseur, clé = identifiant de l'écriture) ;
`sage_active` → `records_polled` (une ressource, curseur = plus grande `modificationDate`) ; `jira` → `issues_polled` (recherche JQL triée par date de
modification, filtre `jql` facultatif) ; `confluence` → `pages_polled` (pages triées par date de modification, lues
jusqu'au curseur) ; `gitlab` → `issues_polled` et `merge_requests_polled` (un projet, `updated_after`, curseur = plus
grand `updated_at`) ; `miro` → `boards_polled` (tableaux d'une équipe, lus jusqu'au curseur) ; `smartsheet` →
`row_changes` (une feuille, `rowsModifiedSince`, curseur = plus grand `modifiedAt`) ; `kizeo_forms` →
`form_data_polled` (saisies d'un formulaire triées par date de modification, relues depuis la veille du curseur) ;
`yuman` → `workorders_polled` et `synchroteam` → `jobs_polled` (interventions, filtre au jour, relues depuis la veille du
curseur jusqu'à lui) ; `samsara` → `routes_polled` et `form_submissions_polled` (curseur du fournisseur ou date de
début) ; `learning360` → `events` (Standard Webhooks) ; `edusign` → `events` (`x-edusign-hmac`) ;
`wedof` → `registration_folders_polled` et `certification_folders_polled`, `dendreo` → `actions_de_formation_polled` et
`participants_polled` (tri par date de modification, repère de la première page) ; `moodle` → `submissions_polled` (devoirs choisis
dans la configuration, `since` = plus grand `timemodified`) ; `personio` → `events` (`x-personio-webhook-signature`, contenu
`timestamp.body`) ; `recruitee` → `events` (`x-recruitee-signature`) ; `welcome_to_the_jungle` → `candidates_polled` (une
offre, relecture depuis la veille du curseur) ; `teamtailor` → `job_applications_polled` et `workable` →
`candidates_polled` (relecture depuis dix minutes avant le curseur) ; `hibob` → `time_off_requests_polled` (relecture depuis la
veille du curseur, 180 jours au plus) ; `cloudbeds` → `events` (`shared_token` dans `x-webhook-secret`, tiré par Lyxal) et
`reservations_polled` ; `guesty` → `events` (Svix) et `reservations_polled` ; `hostaway` → `reservations_polled` ; `mews` →
`reservations_polled` et `beds24` → `bookings_polled` (relecture depuis dix minutes avant le curseur) ; `lightspeed_retail` et
`lightspeed_restaurant` → `sales_polled` ; `thefork` → `reservations_polled` ; `innovorder` → `orders_polled` ; `hubrise` →
`orders_polled` (commandes nouvelles seulement) ; `shippo` →
`labels_polled` (étiquettes nouvelles) ; `back_market`, `lengow` et `ebay` → `orders_polled` ;
`smsmode` et `la_growth_machine` → `replies_polled` (réponses reçues) ; `avis_verifies` → `product_reviews_polled` et
`brand_reviews_polled` ; `partoo` → `events` (Ed25519, `x-partoo-signature-v1`) et `reviews_polled` ; `trustpilot` →
`reviews_polled` ; `mention` → `mentions_polled` ; `buffer` → `posts_polled` (publications créées) ; `docusign` → `events`
(HMAC, `x-docusign-signature-1`) et `envelopes_polled` ; `goodflag` → `events` (`shared_token` sur `x-webhook-secret`) ;
`universign` → `transactions_closed` ; `docuseal` → `submitters_completed` ; `pdfmonkey` → `documents_generated`.

La complétion de ces connecteurs (services complets) et les nouveaux connecteurs viennent des
lots suivants (`ROADMAP.md`).

## 14. Déclarer un webhook

Un webhook entrant est un **déclencheur** de l'en-tête (`triggers`). Le paquet n'a rien d'autre
à écrire : la réception, la vérification, les poignées de main et le cycle de vie des
abonnements sont faits par le Rust de `lyxal_connect` (schémas spéciaux, §8), selon ce que le
déclencheur déclare. Les clés sont contrôlées à l'installation (`fn::connect_definition_check`,
clés inconnues refusées ; incohérences : `fn::connect_trigger_problems`).

| Clé | Rôle |
| :--- | :--- |
| `id`, `labels` | identifiant `snake_case` unique ; libellé `lyxal_i18n` (`connect.<id>.<déclencheur>`) |
| `kind` | `webhook_app` : une adresse pour une application OAuth (Slack), message routé vers la connexion de l'application dont le compte extérieur est la valeur de `route_by` ; `webhook_subscription` : une adresse par abonnement, créé, renouvelé et supprimé chez le fournisseur par le schéma `subscription` ; `webhook_manual` : une adresse par connexion (ou par organisation pour un connecteur `destination: "none"`), collée par une personne chez l'expéditeur, ou créée chez lui par le schéma `subscription` |
| `verification` | `hmac`, `ed25519`, `rsa_sha256`, `shared_token` (obligatoire ; aucun webhook sans signature ni jeton) |
| `signature` | `hmac` (décision L43 ; Svix : lot F1) : `{ header, prefix, list, timestamp_header, timestamp_unit, tolerance_seconds, algorithm, encoding, content, id_header, secret_encoding, secret_prefix }` — en-tête de la signature (obligatoire) ; préfixe à retirer (`sha256=`, `v0=`) **ou** liste de l'en-tête : paires `k=v,…` (`list: { timestamp: "t", signature: "v1" }`, forme `pairs` par défaut, Stripe) ou entrées `<version>,<signature>` séparées par des espaces (`list: { form: "versioned", signature: "v1" }`, Svix : l'horodatage est alors dans `timestamp_header`, jamais dans la liste) — une des signatures suffit, 16 lues au plus ; identifiant du message signé avec lui (`id_header`, avec le contenu `id.timestamp.body` et lui seul) ; secret saisi encodé (`secret_encoding: "base64"` : la clé du HMAC est le secret décodé, son préfixe `secret_prefix` — `whsec_` — retiré d'abord s'il est saisi ; secret `supplied` ou `provider` seulement, contrôlé à la saisie : `CONNECT_INVALID_PARAMETERS` s'il ne se décode pas) ; horodatage (en-tête, ou clé de la liste ; `seconds` par défaut, `milliseconds` ou `iso8601`, signé tel que reçu ; tolérance de 30 à 3 600 s, 300 par défaut ; toujours contrôlé quand il est déclaré, exigé par un contenu horodaté) ; `algorithm` `sha256` (défaut) ou `sha1` (vérification seulement) ; `encoding` `hex` (défaut) ou `base64` ; `content` (contenu signé) : `body` (défaut), `timestamp.body`, `timestamp+body`, `v0:timestamp:body`, `body+timestamp`, `timestamp:body`, `url+body`, `body+url`, `method+url+body+timestamp`, `id.timestamp.body`, `url+sorted_params` (l'adresse est l'adresse publique appelée, paramètres compris ; les paramètres triés sont ceux d'un corps de formulaire). `ed25519`, `rsa_sha256` : `{ header, encoding, content, timestamp_header, … }` sans `algorithm` ni `list` (encodage par défaut : `hex` pour Ed25519, `base64` pour RSA) ; secret `supplied` obligatoire (clé publique : Ed25519 en hexadécimal ou Base64, RSA en PEM ou DER Base64, contrôlée à la création). `shared_token` : `{ header, prefix }` (jeton dans un en-tête, préfixe permis : `Bearer`) ou `{ pointer }` (jeton dans chaque élément du lot, `/clientState` de Microsoft) ; le jeton lu par `pointer` est retiré de l'élément avant son rangement, et l'en-tête de la signature ou du jeton n'est jamais gardé. Incohérences refusées (`CONNECT_SIGNATURE_REQUIRED`, `CONNECT_SIGNATURE_INVALID`) |
| `secret` | origine du secret de signature : `generated` (défaut : tiré par Lyxal), `supplied` (saisi à la création ; obligatoire pour `webhook_app` et les signatures asymétriques), `provider` (rendu une seule fois par le fournisseur à la création du point chez lui, Stripe, Qonto, Pennylane ; sinon saisi), `handshake` (envoyé par le fournisseur à sa poignée de main, Asana et Notion ; reçu une seule fois, jamais changé par une rotation ; obligatoire avec `asana_hook_secret` et `notion_verification_token`, refusé sans eux : `CONNECT_HANDSHAKE_REQUIRED`) |
| `handshake` | `POST` : `slack_url_verification` (défi renvoyé en texte **après** la vérification de la signature), `ms_graph_validation_token` (paramètre `validationToken` renvoyé en texte, avant toute vérification), `google_channel_sync` (message `sync` du canal accepté, rien de rangé), `zoom_url_validation` (après la vérification : `{ plainToken, encryptedToken }`, HMAC-SHA256 hexadécimal du jeton), `asana_hook_secret` (`X-Hook-Secret` rangé et renvoyé), `notion_verification_token` (`verification_token` du corps rangé ; réaffiché par la route de l'adresse pour être recopié dans Notion) ; `GET` (la réception n'accepte `GET` que pour elles) : `meta_hub_challenge` (`hub.challenge` renvoyé si `hub.verify_token` est le jeton de vérification tiré par Lyxal, rendu à la création et au réaffichage), `dropbox_challenge` (`challenge` renvoyé en texte), `twitter_crc` (`{ response_token: "sha256=<Base64>" }`) ; `HEAD` : `head_ok` (`200` à la requête qui éprouve l'adresse, Trello, Intercom ; `404` sans cette déclaration). `webhook_id_ping` (`POST`) : `200` sans rien ranger au seul corps `webhook_id=<nombre>` non signé (activation de WooCommerce) |
| `body_format` | `json` (défaut) ou `form` (corps `application/x-www-form-urlencoded`, Twilio : rangé en objet de textes) |
| `subscription`, `subscription_options` | `google_watch` : `{ path, stop_path, ttl_seconds }` (segments ; `:nom` remplacé par la configuration du point) ; `ms_graph_subscription` : `{ resource, change_type, ttl_seconds }` ; `stripe_webhook_endpoint` : `{ enabled_events }` (remplacés par `config.events` s'ils sont donnés) ; `github_hook` : `{ path, events }` (`path` obligatoire : `["repos", ":owner", ":repo", "hooks"]`) ; `shopify_webhook_subscription` : `{ path, topic }` (`graphql.json` par défaut, `config.topic` prioritaire ; adresse rendue dans `uri`) ; `brevo_webhook` : `{ path, events, type }` (`webhooks` et `transactional` par défaut ; vérifier en `shared_token` sur `authorization`, préfixe `Bearer`) ; `qonto_webhook_subscription`, `pennylane_webhook_subscription` : `{ path, events }` (`v2/webhook_subscriptions` par défaut pour Qonto, dont l'adresse de base est à la racine de l'hôte, `webhook_subscriptions` pour Pennylane ; événements envoyés dans `types` pour Qonto, `events` pour Pennylane ; secret `provider`) ; `config.events` remplace `events` |
| `scopes` | portées exigées d'une connexion OAuth pour créer le point (`CONNECT_SCOPE_MISSING`) |
| `config` | schéma de la configuration du point au format de règles de `lyxal_core` ; sans schéma : aucune configuration |
| `items` | pointeur JSON d'un lot d'éléments dans le corps (`/value` de Microsoft), ou `""` : le corps est lui-même un tableau (HubSpot, QuickBooks), refusé en `400` sans cette déclaration ; chaque élément (objet, 500 au plus) est rangé à part ; lot vide signé au pointeur déclaré (contrôle de l'adresse par Xero, lot P4) : `200`, rien n'est rangé ; tableau vide à la racine, ou lot vide dont le jeton se lit dans chaque élément : `400` |
| `event_id`, `event_id_headers`, `event_id_fields` | identifiant de l'événement chez le fournisseur (déduplication) : pointeur JSON dans l'élément, en-têtes joints par `:`, ou 2 à 6 pointeurs de l'élément joints par `:` quand aucun champ n'est unique à lui seul (HubSpot) ; à défaut, l'empreinte SHA-256 de l'élément |
| `event_type`, `event_type_header` | type de l'événement : pointeur JSON ou en-tête |
| `keep_headers` | en-têtes gardés avec le message, jamais celui de la signature, `authorization` ni `cookie` |
| `route_by` | `webhook_app` : pointeur JSON du compte extérieur (`/team_id`) |

Exemple (signature HMAC horodatée, déduplication par en-tête) :

```json
"triggers": [{
  "id": "received",
  "kind": "webhook_manual",
  "verification": "hmac",
  "signature": { "header": "x-lyxal-signature", "prefix": "sha256=", "timestamp_header": "x-lyxal-timestamp", "content": "timestamp.body" },
  "event_id_headers": ["x-lyxal-event-id"],
  "event_type_header": "x-lyxal-event-type",
  "labels": { "name": "connect.webhook.received" }
}]
```

Exemples de vérifications (lot B et au-delà) :

```json
{ "verification": "hmac", "signature": { "header": "x-slack-signature", "prefix": "v0=", "timestamp_header": "x-slack-request-timestamp", "content": "v0:timestamp:body" } }
{ "verification": "hmac", "signature": { "header": "stripe-signature", "list": { "timestamp": "t", "signature": "v1" }, "content": "timestamp.body" } }
{ "verification": "hmac", "signature": { "header": "x-shopify-hmac-sha256", "encoding": "base64" }, "secret": "supplied" }
{ "verification": "hmac", "signature": { "header": "x-hubspot-signature-v3", "encoding": "base64", "timestamp_header": "x-hubspot-request-timestamp", "timestamp_unit": "milliseconds", "content": "method+url+body+timestamp" }, "secret": "supplied" }
{ "verification": "hmac", "signature": { "header": "x-twilio-signature", "algorithm": "sha1", "encoding": "base64", "content": "url+sorted_params" }, "secret": "supplied", "body_format": "form" }
{ "verification": "hmac", "signature": { "header": "svix-signature", "id_header": "svix-id", "timestamp_header": "svix-timestamp", "content": "id.timestamp.body", "encoding": "base64", "secret_encoding": "base64", "secret_prefix": "whsec_", "list": { "form": "versioned", "signature": "v1" } }, "secret": "supplied", "event_id_headers": ["svix-id"] }
{ "verification": "hmac", "signature": { "header": "x-hub-signature-256", "prefix": "sha256=" }, "secret": "supplied", "handshake": "meta_hub_challenge" }
{ "verification": "hmac", "signature": { "header": "x-notion-signature", "prefix": "sha256=" }, "secret": "handshake", "handshake": "notion_verification_token" }
{ "verification": "ed25519", "signature": { "header": "x-signature-ed25519", "timestamp_header": "x-signature-timestamp", "content": "timestamp+body" }, "secret": "supplied" }
```

**Adresse et rotation** (README, « Points d'arrivée (PR A4) ») : l'adresse se réaffiche par
`GET /api/v1/connect/endpoints/{id}/url` (journalisé) ; le secret tourne sans coupure par
`POST /api/v1/connect/endpoints/{id}/rotate` (ancien secret accepté pendant le chevauchement,
24 h par défaut, puis détruit ; abonnement recréé ou modifié avec le nouveau secret). Rien à
déclarer pour cela dans le paquet.

**Ce que fait la réception** (`POST`, `GET` et `HEAD /api/v1/connect/webhooks/<clé>` de `lyxal-server`,
sans session ; README, « Webhooks entrants ») : débit par adresse IP et par adresse ; adresse
inconnue, retirée ou expirée : `404` identique ; taille bornée (`webhook_max_bytes`, 256 Kio par
défaut, 1 Mio au plus) avant lecture ; poignée de main ; vérification (`401` sans détail) ; corps : un
objet JSON (vide : `{}`), ou un tableau si `items` vaut `""` ; chaque élément rangé une seule fois dans la boîte d'arrivée
(`connect_inbox`, gardé 7 jours) avec l'événement `connect.webhook.received` (sans corps), que
l'abonné lit par `fn::connect_inbox_get` ; `200`. Aucun traitement pendant la requête.

**Côté expéditeur du webhook générique** (`connectors/webhook/`) : `POST` de l'adresse rendue,
corps JSON, en-têtes `X-Lyxal-Timestamp: <secondes Unix>` et `X-Lyxal-Signature:
sha256=<HMAC-SHA256 hexadécimal de « horodatage.corps » avec le secret rendu>`, et
facultativement `X-Lyxal-Event-Id` (déduplication) et `X-Lyxal-Event-Type` ; ou, avec
`received_token`, le secret tel quel dans `X-Lyxal-Token`.

**Essais d'un déclencheur** : en-tête contrôlé par le banc SurrealQL
(`tests/connectors/<id>.test.surql`) ; réception, vérification et cycle de vie en Rust contre le
faux fournisseur (`tests/it/webhook.rs`, avec les déclencheurs du connecteur d'essai
`test_echo` : `event`, `app_event`, `watch`, `graph`, `payments`, et pour la PR A4 `meta`,
`dropbox`, `zoom`, `asana`, `notion`, `crc`, `discord`, `wise`, `twilio`, `repo`, `brevo`, `shop`,
`bank` dans `tests/it/webhook_secret.rs`).

## 15. Déclarer un déclencheur par interrogation

Pour un service sans webhook, ou en complément, un déclencheur `polling` fait demander
régulièrement « quoi de neuf ? » par la tâche `connect.poll` et ne signale que le nouveau
(décision L21). Le connecteur déclare le déclencheur et **une opération de liste ordinaire** ;
tout le reste (réservation, curseur, déduplication, boîte d'arrivée, événement) est fait par
`lyxal_connect`.

| Clé du déclencheur | Rôle |
| :--- | :--- |
| `id`, `labels` | identifiant `snake_case` unique ; libellé `lyxal_i18n` |
| `kind` | `polling` |
| `operation` | opération de liste (obligatoire) : en **lecture**, dont le schéma d'entrée déclare `cursor` (curseur du fournisseur, absent au premier passage) et chaque champ de `config` |
| `dedup` | `key` (un élément est signalé une fois par clé) ou `timestamp` (seulement s'il n'est pas plus ancien que le plus grand horodatage des passes terminées, et une fois par clé ; `at` obligatoire dans chaque élément) — obligatoire |
| `interval_seconds` | intervalle par défaut entre deux passes (60 à 86 400 ; 300 sans lui) ; l'abonné peut en choisir un autre dans ces bornes |
| `scopes` | portées exigées d'une connexion OAuth pour s'abonner, avec celles de l'opération |
| `config` | schéma de la configuration de l'abonnement au format de règles de `lyxal_core` ; ses valeurs sont remises en entrées de l'opération à chaque passe |

Aucune clé de webhook (`verification`, `signature`, `handshake`, `subscription`, `route_by`,
`items`) : refusée (`CONNECT_POLL_WEBHOOK_FIELD`). Les autres contrôles
(`fn::connect_poll_trigger_problems`, sur les profils des opérations) :
`CONNECT_POLL_OPERATION_REQUIRED`, `CONNECT_POLL_DEDUP_REQUIRED`,
`CONNECT_POLL_OPERATION_NOT_READ`, `CONNECT_POLL_CURSOR_INPUT_REQUIRED`,
`CONNECT_POLL_CONFIG_NOT_INPUT`.

**Contrat de l'opération de liste.** La requête reçoit `input = config + { cursor }` (`cursor`
absent au **premier passage**) et `page` comme toute opération. Un premier passage qui rend un
`cursor` est aussitôt suivi d'une seconde lecture avec ce curseur, elle aussi silencieuse : ce que le
service rend encore à la borne est noté comme déjà vu, quel qu'en soit le nombre. Au premier passage, elle demande
seulement le curseur courant quand le service le permet (Gmail : `users.getProfile` rend
l'`historyId`), sinon la liste complète (Agenda : synchronisation complète jusqu'au
`nextSyncToken`) : rien de ce qu'elle rend n'est signalé. La sortie est `{ items, cursor }` :

* `items` : liste d'objets `{ key, at, type, data }` — `key` (texte de 1 à 256 caractères, clé de
  déduplication : identifiant chez le fournisseur s'il est borné par son contrat, sinon une forme
  bornée et stable, `fn::utils_cache_key("<préfixe>", [id, version])`), `at` (horodatage ISO 8601,
  obligatoire en `timestamp`), `type` (128 caractères au plus), `data` (objet de 64 Kio au plus,
  rangé tel quel dans la boîte d'arrivée) ; 500 au plus par page ;
* un type « créé » se décide sur le **curseur lui-même**, jamais sur le début d'une lecture à
  recouvrement (deux heures, un jour… avant lui) ni par `>=` : date de création strictement
  postérieure au curseur, ou égale à la date de modification (fiche jamais modifiée, que sa clé ne
  laisse signaler qu'une fois). Sinon une fiche déjà vue serait dite « créée » une seconde fois à sa
  première modification. Cas restant, jamais une perte : une création antérieure au curseur et
  déjà modifiée quand elle est lue est dite « modifiée » ;
* `cursor` (4 096 caractères au plus) : curseur à garder ; retenu seulement sur la **dernière
  page** d'une passe (sans page suivante) ; absent : le curseur précédent est gardé.

Ces opérations remodèlent la réponse : ce sont des fonctions de réponse propres (le curseur
refusé se rend par `CONNECT_POLL_CURSOR_INVALID`, `410 Gone` de l'Agenda et des requêtes delta de
Microsoft Graph, `404` de l'historique Gmail et de Drive). `lyxal_connect` remet alors le curseur à
zéro, refait le premier passage sans rien signaler et publie `connect.trigger.cursor_reset`. Les
autres codes comptent la passe en échec.

**Formes de curseur** (PR A5) : un jeton du fournisseur (`historyId`, `syncToken`, `pageToken`),
un repère calculé par la fonction de réponse (plus grand `created` des événements Stripe, porté
de page en page dans la page suivante rendue, `{ starting_after, top }`), ou une **adresse
complète** rendue par le fournisseur (`@odata.deltaLink` de Microsoft Graph) : la fonction de
requête l'appelle telle quelle (`url`, à la place de `path` et `query`, hôte contrôlé par Rust comme
celui de l'adresse de base), comme une page suivante `next_url` (`{ url }` : `@odata.nextLink`) ;
l'entrée `cursor` la contrôle par le Core (`optional_string` de 4 096 caractères au plus, puis
`regex` de l'hôte). Une adresse ou une page de plus de 4 096 caractères fait échouer la passe
(contrat de `fn::connect_poll_commit`). Les données rangées sont des **résumés bornés** (sans
corps de message ni objet complet) : un élément de plus de 64 Kio ferait échouer toute la page.

Un abonnement peut changer d'intervalle (`fn::connect_trigger_update`, route `PATCH
/api/v1/connect/triggers/{id}`) ; rien à déclarer pour cela.

Exemple (connecteur d'essai) :

```json
{
  "id": "changes_list", "effect": "read", "scopes": ["echo:read"], "max_pages": 5,
  "labels": { "fr": "Lister les changements", "en": "List changes" },
  "input": { "fields": {
    "list": { "pipeline": [{ "rule": "snake_case_name", "options": { "min_length": 1, "max_length": 64 } }], "required": true },
    "cursor": { "pipeline": [{ "rule": "optional_string", "options": { "min_length": 1, "max_length": 512 } }] }
  }, "unknown_keys": "reject" },
  "functions": { "request": true, "response": true }
}
```

```json
"triggers": [{
  "id": "changes", "kind": "polling", "operation": "changes_list", "dedup": "key", "interval_seconds": 300,
  "scopes": ["echo:read"],
  "config": { "fields": { "list": { "pipeline": [{ "rule": "snake_case_name", "options": { "min_length": 1, "max_length": 64 } }], "required": true } }, "unknown_keys": "reject" }
}]
```

**Ce que fait une passe** (tâche `connect.poll`, chaque minute, et tout de suite pour un
abonnement neuf ; README, « Déclencheurs par interrogation ») : réservation de l'abonnement sous
bail à génération, juste avant sa passe ; opération appelée au nom de l'auteur de
l'abonnement, **une page à la fois** (10 pages au plus par passe, la suite à la passe suivante),
avec le budget d'essais, les reprises et le renouvellement du jeton de toute exécution ; chaque
page enregistrée par `fn::connect_poll_commit` (garde de génération) : éléments déjà vus écartés (`connect_poll_seen`, toutes les clés de la borne),
nouveautés rangées dans la boîte d'arrivée et signalées en un lot par `connect.trigger.items`
(identifiants seulement). Passe en échec : comptée, prochaine passe repoussée (intervalle doublé
à chaque échec, 6 heures au plus).

**Essais d'un déclencheur par interrogation** : fonctions de l'opération de liste au banc
SurrealQL (premier passage, page avec curseur, page suivante, curseur refusé) ; cas enregistré de
l'opération (avec `cursor` en entrée) ; passes complètes contre le faux fournisseur dans
`tests/it/polling.rs`.
