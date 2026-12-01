# Écrire et publier un connecteur

Guide pour la personne qui écrit, relit ou publie un connecteur de `lyxal_connect`. Version de la
PR 5 : format des fichiers, contrat des fonctions, liste blanche, schémas spéciaux, ce que fait
l'exécution, essais (SurrealQL et cas enregistrés), brouillon depuis OpenAPI, publication,
déclaration des webhooks (§13) et des déclencheurs par interrogation (§14).

Exemples : le connecteur d'essai [`connectors/test_echo.surql`](connectors/test_echo.surql) (court,
commenté) et les connecteurs de la V1 (§11) ; leurs essais dans [`tests/connectors/`](tests/connectors/)
et [`tests/fixtures/recorded/`](tests/fixtures/recorded/).

## 1. Le principe

SurrealQL **décrit** chaque appel, Rust le **fait** (décision L27). Un connecteur ne touche ni au
réseau, ni aux secrets, ni aux tables : il dit comment parler à un service (forme de la requête,
lecture de la réponse). Rust contrôle ce qu'il rend, applique le secret, envoie la requête par
`lyxal_outbound` (adresse contrôlée, TLS de `lyxal_crypto`, délais, débit, reprises) et rend le
résultat avec la version et l'empreinte du code qui l'a produit.

## 2. Le fichier

Un fichier `connectors/<id>.surql` par connecteur, qui ne contient **que** des commentaires et
des instructions :

```surql
DEFINE FUNCTION OVERWRITE fn::connect_op_<id>_v<majeure>_<nom>(…) [-> type] { … } COMMENT "…" [PERMISSIONS FULL];
```

* `<id>` : `snake_case`, 64 caractères au plus, égal au nom du fichier ;
* `<majeure>` : premier nombre de la version (`v0` en pré-production) ; une connexion est liée à
  une version majeure ;
* `COMMENT` obligatoire sur chaque fonction ; `PERMISSIONS FULL` seulement ;
* un en-tête en commentaire dit ce que le connecteur couvre et renvoie à la documentation du
  fournisseur.

Fonctions :

| Fonction | Rôle |
| :--- | :--- |
| `fn::connect_op_<id>_v<majeure>_definition()` | Rend les **données** du connecteur (§3) ; une seule par fichier |
| `fn::connect_op_<id>_v<majeure>_<opération>_request($p)` | Construit la requête d'une opération (§4) |
| `fn::connect_op_<id>_v<majeure>_<opération>_response($p)` | Lit la réponse d'une opération (§5) |
| `fn::connect_op_<id>_v<majeure>_<aide>(…)` | Aide propre au connecteur (facultative) |

Une opération est désignée par `<id>@<majeure>/<opération>` (`slack@0/chat_post_message`).

## 3. Les données

L'objet rendu par `…_definition()` est recopié, à l'installation, dans `connect_definition`
(interrogeable par le catalogue). `id` et `version` y sont des **littéraux** (le contrôle du fichier
les lit avant l'installation).

| Clé | Forme | Exemple, règles |
| :--- | :--- | :--- |
| `id` | chaîne littérale | `"test_echo"`, égal au nom du fichier |
| `version` | chaîne littérale `MAJEURE.MINEURE.CORRECTIF` | `"0.1.0"` ; une version publiée n'est jamais modifiée |
| `labels` | `{ name, description }` | clés `lyxal_i18n` (`connect.<id>.name`) |
| `categories` | liste `snake_case` | `["communication"]` |
| `stability`, `maintainers`, `documentation` | `beta` ou `stable` ; noms ; adresse HTTPS | facultatifs |
| `destination` | `declared` (défaut), `user_chosen` ou `none` | `none` : connecteur de réception seule (webhook générique), sans opération, sans `hosts` ni `base_url`, moyen `none` seulement ; `user_chosen` : connecteur HTTP générique ; l'adresse de base est `config.base_url` de la connexion (HTTPS, hôte permis par `http_allowed_hosts` de l'installation et non refusé par `http_denied_hosts`, sinon `CONNECT_DESTINATION_FORBIDDEN`), ni `hosts` ni `base_url` dans les données |
| `hosts` | `{ exact: [...], suffixes: [...] }` | hôtes permis ; obligatoires pour `declared` ; un suffixe vaut pour le nom lui-même et ses sous-noms |
| `base_url` | adresse HTTPS | son hôte est dans `hosts` ; peut porter un chemin (`https://graph.microsoft.com/v1.0`), auquel s'ajoutent les segments de la requête |
| `auth` | liste (1 à 10) de moyens | `kind` et `apply` de la liste fermée (§7) ; `authorize_url`, `token_url`, `revoke_url` HTTPS d'un hôte déclaré ; `default_scopes`, `pkce` (`S256` par défaut, ou `none`), `scope_separator`, `token_fields` (pointeurs JSON `account_id` et `account_label` du compte extérieur dans la réponse du point de jeton, lus au retour OAuth ; sinon « qui suis-je »), `keep_alive_days` (renouvellement de fond d'un jeton à fenêtre glissante), `client_auth` (`client_secret_basic` par défaut, ou `client_secret_post`), `authorize_params` (paramètres propres de l'adresse d'autorisation, textes : `access_type`, `prompt`…), `issuer` (émetteur comparé au paramètre `iss` du retour, RFC 9207), `header` (en-tête de la clé pour `api_key_header`, en minuscules, refusé à la fonction de requête), `param` (paramètre de la clé pour `api_key_query`) |
| `rate_limit` | `{ per_second, level }` | débit permis pour toute l'installation, divisé par Rust entre les nœuds vivants ; `level` : `connection` (défaut), `app` (quotas d'une application OAuth), `provider` (tout le connecteur) |
| `pagination` | objet | informatif (la pagination se fait par `next`, §5) |
| `test` | `{ operation }` | opération d'essai d'une connexion (route `POST /api/v1/connect/connections/{id}/test`, activation d'une connexion par clé), existante, sans entrée obligatoire |
| `whoami` | `{ operation }` | opération « qui suis-je », existante, sans entrée obligatoire : sa sortie porte `{ account_id, account_label }` (compte extérieur). Appelée après l'essai d'une connexion par clé, et au retour OAuth quand `token_fields` ne donne pas le compte. Peut être la même que `test` |
| `operations` | liste (200 au plus) | `id` (`snake_case`, unique), `effect` (`read` ou `write`, gouverne les reprises), `scopes`, `input` (schéma au format de règles de `lyxal_core`), `idempotency_header`, `max_pages` (1 à 100), `labels`, `output_example` |
| `triggers` | liste (50 au plus) | `id`, `kind` (`webhook_app`, `webhook_subscription`, `webhook_manual`, `polling`), `verification` (obligatoire pour un webhook), `signature`, `secret`, `handshake`, `subscription`, `subscription_options`, `scopes`, `config`, `items`, `event_id`, `event_id_headers`, `event_type`, `event_type_header`, `keep_headers`, `route_by`, `labels`, `operation` : §13 ; déclencheur `polling` : `operation`, `dedup`, `interval_seconds`, `scopes`, `config`, `labels` : §14 |

Le **schéma d'entrée** d'une opération est celui du moteur de `lyxal_core` :

```surql
input: {
    fields: {
        channel: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 80 } }], required: true },
        urgent: { pipeline: [{ rule: "boolean" }], default: false }
    },
    unknown_keys: "reject"
}
```

Les entrées sont validées par `fn::connect_operation_prepare` avant l'appel (`CONNECT_INPUT_INVALID`
avec le détail par champ) : la fonction de requête reçoit des entrées **déjà validées**. Une
opération sans entrée : `{ fields: {}, unknown_keys: "reject" }`.

## 4. La fonction de requête

Elle reçoit `$p = { input, config, account, page, language }` : entrées validées, configuration non
secrète de la connexion (sous-domaine, région), compte extérieur (`{ id, label }`), page suivante
(absente au premier appel), langue. Jamais de secret, d'organisation ni d'adresse complète. Elle
rend une **description de requête** :

| Champ | Forme | Contrôle de Rust |
| :--- | :--- | :--- |
| `method` | `GET`, `POST`, `PUT`, `PATCH`, `DELETE` | liste fermée ; l'effet (reprises) vient des données, pas de la méthode |
| `path` | liste de segments | encodés par Rust, joints à `base_url` ; jamais `.` ni `..` ; 32 segments, 1 024 octets chacun |
| `query` | objet de chaînes ou de listes de chaînes | 64 paramètres, 8 Kio au plus |
| `headers` | objet, noms en minuscules | refusés : `authorization`, `proxy-authorization`, `cookie`, `host`, `content-length`, `transfer-encoding`, `connection`, `te`, `upgrade`, et l'en-tête où le moyen met la clé ; 32 en-têtes, 8 Kio |
| `body` | `{ json }`, `{ form }`, `{ text, content_type }`, `{ base64, content_type }` ou `{ encoder, value }` | un seul genre ; 4 Mio au plus ; encodeur de la liste fermée (§7) ; le type de contenu d'un corps JSON est `application/json`, ou celui que pose la fonction (`content-type: application/json; charset=utf-8`) ; un formulaire n'a que des textes |
| `auth` | `"default"` (moyen de la connexion), `"none"`, ou le nom du moyen (`apply`) de la connexion | le secret est appliqué par Rust, au dernier moment, vers un hôte déclaré |

Toute autre clé, ou une valeur hors forme : `CONNECT_REQUEST_INVALID`, rien n'est envoyé. Une
valeur absente (`NONE`) dans `query` ou un formulaire est refusée : construire ces objets sans
les champs absents (`object::from_entries(array::filter(object::entries({ … }), |$e| $e[1] IS NOT
NONE))`, voir `connectors/google.surql`, aide `_compact`). Les nombres et booléens se convertissent
en texte (`<string> $p.input.limit`).

```surql
DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_message_send_request($p: object) -> object {
    RETURN {
        method: "POST",
        path: ["channels", $p.input.channel, "messages"],
        headers: { "content-type": "application/json; charset=utf-8" },
        body: { json: { text: string::trim($p.input.text) } },
        auth: "default"
    };
} COMMENT "test_echo message_send : construit la requête" PERMISSIONS FULL;
```

## 5. La fonction de réponse

Elle reçoit `$p = { response: { status, headers, body }, input, page, language }` : en-têtes en
minuscules (sans `set-cookie`), corps décodé en objet si JSON, en texte si texte, sinon
`{ size, content_type }`. Elle est appelée sur la réponse **finale**, après les reprises de
`lyxal_outbound`. Elle rend :

* `fn::result_ok({ output, next })` : `output` va à l'appelant ; `next` (facultatif, à omettre sur
  la dernière page) est remis tel quel comme `page` à la fonction de requête ;
* ou `fn::error_result(code, $p.language, details)` avec un code de la **liste fermée** :
  `CONNECT_REMOTE_REJECTED`, `CONNECT_REMOTE_RATE_LIMITED`, `CONNECT_REMOTE_UNAVAILABLE`,
  `CONNECT_REMOTE_AUTH_FAILED`, `CONNECT_SCOPE_MISSING`, `CONNECT_RESPONSE_INVALID`,
  `CONNECT_INPUT_INVALID`, `CONNECT_POLL_CURSOR_INVALID` (curseur d'un déclencheur par
  interrogation refusé par le fournisseur, §14) ; `details` peut porter `provider_code`,
  `status`, `retry_after`.

Tout autre résultat, un code hors liste, une erreur levée ou un délai dépassé :
`CONNECT_CONNECTOR_FAILED` (avec l'identifiant, la version et l'empreinte, jamais les données).
Un champ absent d'une sortie (`NONE`) arrive à l'appelant comme `null`.

Choisir le code compte, car l'exécution s'en sert (§8) : `CONNECT_REMOTE_RATE_LIMITED` avec
`retry_after` (texte ou nombre de secondes) et `CONNECT_REMOTE_UNAVAILABLE` sont repris pour une
lecture ou une écriture idempotente ; `CONNECT_REMOTE_AUTH_FAILED` fait renouveler un jeton OAuth
une fois ; les autres sont rendus tels quels. Lire le code d'erreur du fournisseur dans le corps
(Slack répond `200 { ok: false, error }`, Google met la raison dans `error.errors[0].reason`) et le
rendre dans `provider_code`.

## 6. La liste blanche (`ConnectorChecker`)

Appliquée à la CI, à l'installation et à la publication. Dans le corps d'une fonction :

* **permis** : expressions, `LET`, `IF`, `RETURN`, `THROW` ; fonctions des familles
  `string`, `array`, `object`, `math`, `time`, `duration`, `type` (sauf `type::record`,
  `type::thing`, `type::table`, `type::field(s)`, `type::file`), `value`, `encoding::base64`,
  `parse::url`, `parse::email` ; primitives pures de `lyxal_core`
  ([`src/checker/core_allowlist.txt`](src/checker/core_allowlist.txt)) ; `fn::result_ok`,
  `fn::error_result` ; les fonctions du connecteur ; les fermetures (`|$x| …`) en dernier
  argument d'une fonction de SurrealQL ou du Core (`array::map($p.input.items, |$x| …)`,
  `$tableau.map(|$x| …)`) ; les plages aux bornes littérales (`0..10`) et les tranches
  (`$tableau[0..$n]`) ; les variables déclarées par la fonction (paramètres, `LET`, paramètres
  d'une fermeture) ;
* **refusé** (règle entre parenthèses) : `CREATE`, `UPDATE`, `UPSERT`, `DELETE`, `RELATE`,
  `INSERT`, `SELECT`, `FROM`, `DEFINE`, `REMOVE`, `ALTER`, `LIVE`, `KILL`, `USE`, `BEGIN`,
  `COMMIT`, `CANCEL`, `SLEEP`, `INFO`, `SHOW`, `OPTION`, `ACCESS`, `REBUILD` (`keyword`) ; toute
  autre fonction, dont `http::*`, `record::*`, `session::*`, `search::*`, `rand::*`, `crypto::*`
  et les fonctions des modules (`function`) ; primitives du Core qui fabriquent un enregistrement
  (`fn::validation_record`…, absentes de la liste) (`function`) ; identifiant d'enregistrement
  littéral `table:clé`, `table:clé.champ`, `r"…"`, `⟨…⟩` (`record_literal`) ; type ou conversion
  `record` / `thing` : paramètre, type de retour, `<record>`, `<array<record<t>>>` (`record_type`) ;
  parcours de graphe `->`, `<-` (`graph`) ; `$auth`, `$session`, `$token`, `$access` et toute
  variable non déclarée par la fonction (`parameter`) ;
* **refusé, toute boucle** (décision L32, `loop`) : `FOR` ; plage aux bornes non littérales
  (`0..$n`, `0..`) hors tranche ; `array::range`, `array::sequence`, `array::repeat`,
  `string::repeat`, `type::range` aux arguments non littéraux ; fonction du connecteur qui
  s'appelle elle-même ou appel croisé entre fonctions du connecteur ; fermeture rangée dans une
  variable, un tableau ou un objet, remise à une fonction du connecteur ou ailleurs qu'en dernier
  argument, ou variable appelée comme une fonction (`$f(1)`) ;
* au niveau du fichier, toute instruction autre qu'un `DEFINE FUNCTION OVERWRITE` (`statement`),
  une fonction hors du préfixe (`prefix`), sans `COMMENT` (`statement`), sans fonction de données
  ou sans littéraux `id` et `version` (`definition`) ; fichier de plus de 256 Kio ou fonction de
  plus de 300 lignes (`size`) ; chaîne ou commentaire non fermé (`syntax`).

Un mot-clé écrit dans une chaîne, un commentaire ou une clé d'objet (`{ select: 1 }`) n'est pas
une instruction. Écrire une clé d'objet avec une espace après les deux-points (`key: valeur`) :
`clé:valeur` collé se lit comme un identifiant d'enregistrement.

Aucune valeur d'enregistrement ne peut naître dans un connecteur : un accès à un champ
(`$x.champ`) ne lit donc jamais une ligne de la base. Les fonctions de requête et de réponse
s'exécutent sous l'accès sans droits `lyxal_connect_runner` (aucune table lisible ni modifiable,
jamais la session système) ; la fonction de données s'exécute dans la transaction d'installation,
par la session système (elle doit y voir les fonctions qui viennent d'être définies), et n'est
sûre que par ces règles. Le `TIMEOUT` d'instruction n'interrompt pas un calcul pur : d'où le
refus de toute boucle (voir le `README.md`).

## 7. Les schémas spéciaux

Écrits une fois en Rust, désignés par leur nom dans les données (`src/schemes.rs`). Une définition
qui nomme un schéma inconnu du binaire est refusée (`CONNECT_DEFINITION_INVALID`). Ajouter une
valeur demande une PR de `lyxal_connect`, jamais une publication à chaud.

| Famille | Valeurs |
| :--- | :--- |
| Authentification (`kind`, `apply`) | `none`, `api_key_header`, `api_key_query`, `basic`, `bearer`, `oauth2_code`, `oauth2_client_credentials`, `oauth2_jwt_bearer` (`apply` : les cinq premières) |
| Vérification d'un webhook | `stripe_v1`, `slack_v0`, `hmac_sha256_hex`, `shared_token` (aucune valeur « sans vérification ») |
| Poignée de main | `slack_url_verification`, `ms_graph_validation_token`, `google_channel_sync` |
| Encodeur de corps | `mime_base64url` : `value: { from, to, cc, bcc, reply_to, subject, text, html, thread_id }` → message RFC 5322 fabriqué par `lettre`, corps JSON `{ raw, threadId }` (Gmail) ; `multipart_related` : `value: { metadata, content_base64, content_type }` → corps `multipart/related` (partie JSON des métadonnées sérialisée par Rust, contenu décodé ; séparation tirée au hasard) |
| Cycle de vie d'un abonnement | `google_watch`, `ms_graph_subscription`, `stripe_webhook_endpoint` (§13) |

## 8. Ce que fait l'exécution

`ConnectClient::execute` (README, « Exécution d'une opération ») ; à savoir pour écrire un
connecteur :

* les entrées arrivent **validées** par le schéma de l'opération (valeurs par défaut appliquées) ;
* `config` est la configuration non secrète de la connexion, `account` son compte extérieur
  (`{ id, label }`, absents tant qu'ils ne sont pas connus) : l'expéditeur d'un courriel Gmail est
  `$p.account.label` ;
* le secret est appliqué par Rust selon `apply` ; la fonction ne voit jamais de secret ;
* reprises génériques de `lyxal_outbound` avant la fonction de réponse : une lecture (et une
  écriture qui déclare `idempotency_header`) est reprise sur `429`, `5xx` et panne de réseau, une
  écriture seulement sur `429` ; la fonction de réponse ne voit que la réponse finale ; une
  écriture qui reçoit un `5xx` est d'issue inconnue (`outcome_unknown`), jamais rejouée ;
* budget commun : 3 essais au plus, reprises demandées par la fonction de réponse comprises ;
* `idempotency_header` : la même clé (celle de l'appelant, contrôlée par `lyxal_core`, sinon tirée
  au hasard) est envoyée à chaque essai ;
* pagination : `next` est remis tel quel comme `page`, jusqu'au plafond de l'appelant
  (`max_pages`, 1 par défaut) et à celui des données ; la page suivante non lue est rendue à
  l'appelant pour reprendre plus tard ;
* chaque sortie et chaque erreur portent la version et les empreintes du code qui les a produites.

## 9. Les essais

Chaque connecteur a son fichier `tests/connectors/<id>.test.surql` (banc
`scripts/ci/test_lyxal_modules.py`), joué **sous l'identité sans droits** :

```surql
-- lyxal-test: assertions
-- connecteurs: test_echo
-- identité runner: { "id": "connect_runner:runner" }

-- test: message_send : requête attendue
-- en tant que: runner
RETURN fn::connect_op_test_echo_v0_message_send_request({ input: { channel: "general", text: " Bonjour ", urgent: true }, config: {}, account: {}, language: "fr" })
    == { method: "POST", path: ["channels", "general", "messages"], … };
```

Pour chaque opération : la fonction de requête rend **exactement** la description attendue, la
fonction de réponse le résultat attendu, erreurs du fournisseur (refus, débit, autorisation) et
page suivante comprises ; chaque fonction du fichier, aides comprises, est appelée au moins une
fois (le banc le vérifie). Aucun secret dans les cas enregistrés.

**Cas enregistrés rejoués en Rust** : un fichier
`tests/fixtures/recorded/<id>/<opération>.json` par opération, rejoué contre un faux fournisseur
local par `tests/it/execute.rs` (`recorded_cases_of_every_v1_operation_are_replayed`) :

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
`query`, `headers`, `headers_present`, `body_json`, `body_form` ou `body_contains` ; `output` (et
`next`) ou `error`. Le secret appliqué est toujours `jeton-essai` (ou `cle-essai`) ; un fichier
qui contient un motif de vrai jeton (`sk_live_`, `xoxb-`, `ya29.`, `eyJ`…) fait échouer l'essai.

**Libellés** : chaque clé `labels` (connecteur, opérations) a sa traduction `fr` et `en` dans
`seeds/connect_i18n.surql` ; les libellés traduits alimentent la recherche plein texte du
catalogue (`fn::connect_definition_list({ query })`). Une clé non traduite compte pour son nom.

`python3 -I scripts/ci/check_connectors.py` contrôle tous les fichiers de `connectors/`.

## 10. Brouillon depuis OpenAPI

`python3 -I scripts/connect/openapi_draft.py description.json --id <id> [--version 0.1.0]
[--tag <étiquette>] [--max-operations 20] -o connectors/<id>.surql` écrit un **brouillon** qui
passe le contrôle du fichier : fonction de données (hôte et adresse de base de `servers[0].url`,
moyens d'authentification de `components.securitySchemes`, une opération par `operationId`,
entrées converties dans le format de règles du Core), fonctions de requête (chemin en segments,
paramètres en texte, corps JSON sans les champs absents) et de réponse (codes génériques). À
reprendre à la main avant toute PR : choisir une vingtaine d'opérations utiles et leurs noms
stables, catégories, débit, `test` et `whoami`, pagination (`next`), erreurs du fournisseur
(`provider_code`), sorties utiles plutôt que le corps entier, libellés traduits, portées par
opération, essais (§9). Jamais de génération à l'exécution. La CI rejoue le générateur sur
`tests/fixtures/openapi/` et contrôle le brouillon.

## 11. Publier, revenir en arrière, reporter

* **Release** : le fichier est embarqué par le crate (`RELEASE_CONNECTORS`) et installé par le
  hook `install` ; rejouable (même version, même empreinte : rien ne change) ; une version plus
  récente publiée à chaud est gardée.
* **Publication à chaud** : route `POST /api/v1/connect/definitions` de `lyxal-server` (texte du
  fichier dans le corps, 256 Kio au plus ; `DefinitionInstaller::publish`) avec la permission
  `connect.definition.publish` (rôle d'installation attribué nommément, à aucun rôle d'office) et
  l'assurance la plus haute et récente ; un fichier refusé rend la règle et sa ligne. La version doit être plus grande que celle en service
  pour la même majeure ; même numéro et autre texte : refusé. Un refus est journalisé (règle et
  ligne), jamais le texte.
* **Retour arrière** : relire le texte d'une version (`fn::connect_definition_source_get`) et le
  republier sous un **nouveau** numéro ; les numéros ne reculent jamais.
* **Report dans le dépôt** : une version publiée à chaud qui doit durer est reportée dans
  `connectors/<id>.surql` par une PR, avec un numéro au moins égal.
* Chaque version garde son texte, son empreinte, son origine et son auteur
  (`fn::connect_definition_versions`) ; toute empreinte rendue par un appel mène au code exact.

## 12. Les connecteurs de la V1

| Connecteur | Authentification | Opérations | À savoir |
| :--- | :--- | :--- | :--- |
| [`http`](connectors/http.surql) | aucune, Bearer, Basic, clé `X-API-Key` ou `?api_key=` | `request` | Adresse choisie (`config.base_url`) ; connexion créée par un administrateur d'organisation ; `request` est une écriture (jamais rejouée après un `5xx`) ; essai : `GET` sur l'adresse de base |
| [`google`](connectors/google.surql) | OAuth 2.0, PKCE S256, accès hors ligne | `userinfo` (essai, « qui suis-je »), Agenda : `calendar_event_list`, `_create`, `_update`, `_delete`, `calendar_freebusy`, `calendar_event_changes` (interrogation) ; Drive : `drive_file_list`, `drive_file_get`, `drive_file_upload` ; Gmail : `gmail_message_send`, `gmail_message_list`, `gmail_message_get`, `gmail_history_list` (interrogation) | Une adresse de base (`www.googleapis.com`) ; portées par opération (autorisation progressive) ; dates `AAAA-MM-JJTHH:MM[:SS][décalage]` avec `time_zone` ; message Gmail par `mime_base64url`, téléversement par `multipart_related` (4 Mio au plus) |
| [`microsoft`](connectors/microsoft.surql) | OAuth 2.0 (point `common`), PKCE S256, `offline_access` | `me` (essai, « qui suis-je »), `mail_send`, `mail_message_list`, `calendar_event_create`, `calendar_event_list`, `drive_item_list`, `drive_file_upload` | Jeton de renouvellement tournant (réservation à génération), renouvellement de fond après 30 jours sans usage ; page suivante = paramètres de `@odata.nextLink` ; envoi simple de 4 Mio au plus |
| [`slack`](connectors/slack.surql) | OAuth 2.0 v2 (portées à virgules, sans PKCE) ou jeton de robot | `auth_test` (essai, « qui suis-je »), `chat_post_message`, `conversations_list` | Erreurs en `200 { ok: false, error }` lues par l'aide `_error` ; compte extérieur = espace de travail (`team`) |
| [`stripe`](connectors/stripe.surql) | Bearer (clé restreinte recommandée) | `account_get` (essai, « qui suis-je »), `customer_list`, `payment_intent_list`, `customer_create`, `invoice_create` | Écritures en formulaire avec `Idempotency-Key` (reprises sans double effet) ; facture toujours brouillon (`auto_advance` faux) ; pagination `starting_after` |
| [`webhook`](connectors/webhook.surql) | aucune (réception seule) | aucune | Webhook entrant générique : déclencheurs `received` (HMAC-SHA256 horodaté) et `received_token` (jeton partagé) ; point d'arrivée de l'organisation, sans connexion |

Déclencheurs de webhooks (§13) : `slack` → `events` (webhook d'application, signature `v0`,
défi `url_verification`, routage par `team_id`) ; `stripe` → `events` (point d'arrivée par
connexion, signature `v1`, créé par l'API si la clé le permet) ; `google` → `calendar_events`
(canal `watch` d'un agenda, jeton de canal, message `sync`) ; `microsoft` → `mail_messages` et
`calendar_events` (abonnements Graph, `clientState`, poignée de main `validationToken`, cycle de
vie). Déclencheurs par interrogation (§14) : `google` → `gmail_messages` (historique Gmail,
curseur `historyId`) et `calendar_changes` (Agenda, curseur `syncToken`).

## 13. Déclarer un webhook

Un webhook entrant est un **déclencheur** des données (`triggers`). Le fichier n'a rien d'autre à
écrire : la réception, la vérification, les poignées de main et le cycle de vie des abonnements
sont faits par le Rust de `lyxal_connect` (schémas spéciaux, §7), selon ce que le déclencheur
déclare. Les clés sont contrôlées à l'enregistrement (`fn::connect_definition_check`, clés
inconnues refusées ; incohérences : `fn::connect_trigger_problems`).

| Clé | Rôle |
| :--- | :--- |
| `id`, `labels` | identifiant `snake_case` unique ; libellé `lyxal_i18n` (`connect.<id>.<déclencheur>`) |
| `kind` | `webhook_app` : une adresse pour une application OAuth (Slack), message routé vers la connexion de l'application dont le compte extérieur est la valeur de `route_by` ; `webhook_subscription` : une adresse par abonnement, créé, renouvelé et supprimé chez le fournisseur par le schéma `subscription` ; `webhook_manual` : une adresse par connexion (ou par organisation pour un connecteur `destination: "none"`), collée par une personne chez l'expéditeur, ou créée chez lui par le schéma `subscription` |
| `verification` | `slack_v0`, `stripe_v1`, `hmac_sha256_hex`, `shared_token` (obligatoire ; aucun webhook sans signature ni jeton) |
| `signature` | `hmac_sha256_hex` : `{ header, prefix, timestamp_header }` — en-tête de la signature hexadécimale, préfixe à retirer (`sha256=`), en-tête de l'horodatage signé (le HMAC porte alors sur `<horodatage>.<corps>`, à 5 minutes près ; sans lui, sur le corps seul, style GitHub) ; `shared_token` : `{ header }` (jeton dans un en-tête, `X-Goog-Channel-Token`) ou `{ pointer }` (jeton dans chaque élément du lot, `/clientState` de Microsoft) ; le jeton lu par `pointer` est retiré de l'élément avant son rangement, et l'en-tête de la signature ou du jeton n'est jamais gardé, même nommé dans `keep_headers` |
| `secret` | origine du secret de signature : `generated` (défaut : tiré par Lyxal ; rendu une fois à la création d'un point manuel, gardé par Lyxal pour un abonnement), `supplied` (saisi à la création : secret d'une application Slack ; obligatoire pour `webhook_app`), `provider` (rendu une seule fois par le fournisseur à la création du point chez lui par `subscription`, Stripe ; sinon saisi) |
| `handshake` | `slack_url_verification` (défi renvoyé en texte **après** la vérification de la signature), `ms_graph_validation_token` (paramètre `validationToken` renvoyé en texte, avant toute vérification : Microsoft ne signe pas ce message), `google_channel_sync` (message `sync` du canal accepté, rien de rangé) |
| `subscription`, `subscription_options` | `google_watch` : `{ path, stop_path, ttl_seconds }` (segments ; `:nom` remplacé par la configuration du point) ; `ms_graph_subscription` : `{ resource, change_type, ttl_seconds }` ; `stripe_webhook_endpoint` : `{ enabled_events }` (remplacés par `config.events` s'ils sont donnés) |
| `scopes` | portées exigées d'une connexion OAuth pour créer le point (`CONNECT_SCOPE_MISSING`) |
| `config` | schéma de la configuration du point au format de règles de `lyxal_core` (agenda suivi, événements Stripe) ; sans schéma : aucune configuration |
| `items` | pointeur JSON d'un lot d'éléments dans le corps (`/value` de Microsoft) : chaque élément est rangé à part |
| `event_id`, `event_id_headers` | identifiant de l'événement chez le fournisseur (déduplication) : pointeur JSON dans l'élément, ou en-têtes joints par `:` (`x-goog-channel-id`, `x-goog-message-number`) ; à défaut, l'empreinte SHA-256 de l'élément |
| `event_type`, `event_type_header` | type de l'événement : pointeur JSON ou en-tête |
| `keep_headers` | en-têtes gardés avec le message (`x-goog-resource-state`…), jamais celui de la signature, `authorization` ni `cookie` |
| `route_by` | `webhook_app` : pointeur JSON du compte extérieur (`/team_id`) |

Exemple (signature HMAC horodatée, déduplication par en-tête) :

```surql
triggers: [{
    id: "received",
    kind: "webhook_manual",
    verification: "hmac_sha256_hex",
    signature: { header: "x-lyxal-signature", prefix: "sha256=", timestamp_header: "x-lyxal-timestamp" },
    event_id_headers: ["x-lyxal-event-id"],
    event_type_header: "x-lyxal-event-type",
    labels: { name: "connect.webhook.received" }
}]
```

**Ce que fait la réception** (`POST /api/v1/connect/webhooks/<clé>` de `lyxal-server`, sans
session ; README, « Webhooks entrants ») : débit par adresse IP et par adresse ; adresse inconnue,
retirée ou expirée : `404` identique ; taille bornée (`webhook_max_bytes`, 256 Kio par défaut,
1 Mio au plus) avant lecture ; poignée de main ; vérification (`401` sans détail) ; corps : un
objet JSON (vide : `{}`) ; chaque élément rangé une seule fois dans la boîte d'arrivée
(`connect_inbox`, gardé 7 jours) avec l'événement `connect.webhook.received` (sans corps), que
l'abonné lit par `fn::connect_inbox_get` ; `200`. Aucun traitement pendant la requête.

**Côté expéditeur du webhook générique** (`connectors/webhook.surql`) : `POST` de l'adresse
rendue, corps JSON, en-têtes `X-Lyxal-Timestamp: <secondes Unix>` et
`X-Lyxal-Signature: sha256=<HMAC-SHA256 hexadécimal de « horodatage.corps » avec le secret
rendu>`, et facultativement `X-Lyxal-Event-Id` (déduplication) et `X-Lyxal-Event-Type` ; ou,
avec `received_token`, le secret tel quel dans `X-Lyxal-Token`.

**Essais d'un déclencheur** : données contrôlées par le banc SurrealQL
(`tests/connectors/<id>.test.surql`) ; réception, vérification et cycle de vie en Rust contre le
faux fournisseur (`tests/it/webhook.rs`, avec les déclencheurs du connecteur d'essai
`test_echo` : `event`, `app_event`, `watch`, `graph`, `payments`).

## 14. Déclarer un déclencheur par interrogation

Pour un service sans webhook, ou en complément (adresse publique inutile), un déclencheur
`polling` fait demander régulièrement « quoi de neuf ? » par la tâche `connect.poll` et ne signale
que le nouveau (plan §9.2, décision L21). Le connecteur déclare le déclencheur et **une opération
de liste ordinaire** ; tout le reste (réservation, curseur, déduplication, boîte d'arrivée,
événement) est fait par `lyxal_connect`.

| Clé du déclencheur | Rôle |
| :--- | :--- |
| `id`, `labels` | identifiant `snake_case` unique ; libellé `lyxal_i18n` (`connect.<id>.<déclencheur>`) |
| `kind` | `polling` |
| `operation` | opération de liste des `operations` (obligatoire) : en **lecture** (`effect: "read"`), dont le schéma d'entrée déclare `cursor` (curseur du fournisseur, absent au premier passage) et chaque champ de `config` |
| `dedup` | `key` (un élément est signalé une fois par clé) ou `timestamp` (seulement s'il n'est pas plus ancien que le plus grand horodatage des passes terminées, repère fixe pendant toute la passe quel que soit l'ordre des pages, et une fois par clé ; `at` obligatoire dans chaque élément) — obligatoire |
| `interval_seconds` | intervalle par défaut entre deux passes (60 à 86 400 ; 300 sans lui) ; l'abonné peut en choisir un autre dans ces bornes |
| `scopes` | portées exigées d'une connexion OAuth pour s'abonner, avec celles de l'opération (`CONNECT_SCOPE_MISSING`) |
| `config` | schéma de la configuration de l'abonnement (libellé Gmail, agenda suivi) au format de règles de `lyxal_core` ; ses valeurs sont remises en entrées de l'opération à chaque passe |

Aucune clé de webhook (`verification`, `signature`, `handshake`, `subscription`, `route_by`,
`items`) : refusée à l'enregistrement (`CONNECT_POLL_WEBHOOK_FIELD`). Les autres contrôles
(`fn::connect_poll_trigger_problems`) : `CONNECT_POLL_OPERATION_REQUIRED`,
`CONNECT_POLL_DEDUP_REQUIRED`, `CONNECT_POLL_OPERATION_NOT_READ`,
`CONNECT_POLL_CURSOR_INPUT_REQUIRED`, `CONNECT_POLL_CONFIG_NOT_INPUT`.

**Contrat de l'opération de liste.** La fonction de requête reçoit `input = config + { cursor }`
(`cursor` absent au **premier passage**) et `page` comme toute opération. Au premier passage, elle
demande seulement le curseur courant quand le service le permet (Gmail : `users.getProfile` rend
l'`historyId`), sinon la liste complète (Agenda : synchronisation complète jusqu'au
`nextSyncToken`) : rien de ce qu'elle rend n'est signalé. La fonction de réponse rend
`fn::result_ok({ output: { items, cursor }, next })` :

* `items` : liste d'objets `{ key, at, type, data }` — `key` (texte de 1 à 256 caractères, clé de
  déduplication : identifiant chez le fournisseur s'il est borné par son contrat, sinon une forme
  bornée et stable ; pour signaler chaque version d'un élément, l'empreinte du couple identifiant /
  version par `fn::utils_cache_key("<préfixe>", [id, version])`, 73 caractères au plus pour un
  préfixe de 8 ; une clé de plus de 256 caractères fait refuser la page et bloque l'abonnement), `at` (horodatage ISO 8601, obligatoire en `timestamp`),
  `type` (type chez le fournisseur, 128 caractères au plus), `data` (objet de 64 Kio au plus,
  rangé tel quel dans la boîte d'arrivée : n'y mettre que ce dont l'abonné a besoin) ; 500 au plus
  par page ;
* `cursor` (texte de 4 096 caractères au plus) : curseur à garder ; il n'est retenu que sur la
  **dernière page** d'une passe (sans `next`) ; absent : le curseur précédent est gardé ;
* `next` : page suivante, comme pour toute opération.

Curseur refusé par le service (trop ancien, invalidé : `410 Gone` de l'Agenda, `404` de
l'historique Gmail) : la fonction de réponse rend `CONNECT_POLL_CURSOR_INVALID` (code de la liste
fermée, §5). `lyxal_connect` remet alors le curseur à zéro, refait le premier passage sans rien
signaler et publie `connect.trigger.cursor_reset` (des changements peuvent manquer). Les autres
codes comptent la passe en échec.

Exemple (connecteur d'essai) :

```surql
-- dans les données
operations: [{
    id: "changes_list", effect: "read", scopes: ["echo:read"], max_pages: 5,
    input: { fields: {
        list: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
        cursor: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 512 } }] }
    }, unknown_keys: "reject" }
}],
triggers: [{
    id: "changes", kind: "polling", operation: "changes_list", dedup: "key", interval_seconds: 300,
    scopes: ["echo:read"],
    config: { fields: { list: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true } }, unknown_keys: "reject" }
}]

-- réponse : éléments, curseur, page suivante ; curseur refusé
DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_changes_list_response($p: object) -> object {
    IF $p.response.status = 410 { RETURN fn::error_result("CONNECT_POLL_CURSOR_INVALID", $p.language ?? "fr", { status: 410 }); };
    ...
    RETURN fn::result_ok({ output: { items: array::map($p.response.body.changes ?? [], |$c| { key: $c.id, at: $c.at, type: $c.kind, data: $c }), cursor: $p.response.body.cursor }, next: ... });
} COMMENT "…" PERMISSIONS FULL;
```

**Ce que fait une passe** (tâche `connect.poll`, chaque minute, et tout de suite pour un
abonnement neuf ; README, « Déclencheurs par interrogation ») : réservation de l'abonnement sous
bail à génération, juste avant sa passe (un abonnement à la fois) ; opération appelée au nom de l'auteur de l'abonnement, **une page à la fois**
(10 pages au plus par passe, la suite à la passe suivante), avec le budget d'essais, les reprises
et le renouvellement du jeton de toute exécution ; chaque page enregistrée par
`fn::connect_poll_commit` (garde de génération) : éléments déjà vus écartés (fenêtre des 500
dernières clés, horodatage comparé au repère fixé au début de la passe, plus grand horodatage de
la passe promu à sa fin), nouveautés rangées dans la boîte d'arrivée et signalées en
un lot par `connect.trigger.items` (identifiants seulement), que l'abonné lit par
`fn::connect_inbox_get`. Passe en échec : comptée, prochaine passe repoussée (intervalle doublé à
chaque échec, 6 heures au plus).

**Essais d'un déclencheur par interrogation** : fonctions de l'opération de liste au banc
SurrealQL (`tests/connectors/<id>.test.surql` : premier passage, page avec curseur, page suivante,
curseur refusé) ; cas enregistré de l'opération (`tests/fixtures/recorded/<id>/<opération>.json`,
avec `cursor` en entrée) ; passes complètes contre le faux fournisseur dans `tests/it/polling.rs`
(déclencheurs `changes` et `recent` du connecteur d'essai, `gmail_messages` de Google).
