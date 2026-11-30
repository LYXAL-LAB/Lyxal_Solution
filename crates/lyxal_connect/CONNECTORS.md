# Écrire et publier un connecteur

Guide pour la personne qui écrit, relit ou publie un connecteur de `lyxal_connect`. Version de la
PR 1 : format des fichiers, contrat des fonctions, liste blanche, schémas spéciaux, essais,
publication. L'exécution réelle (appel HTTP) arrive avec la PR 3, les webhooks avec la PR 4,
l'interrogation avec la PR 5 ; ce guide sera complété à chacune.

Exemple complet : [`connectors/test_echo.surql`](connectors/test_echo.surql) et ses essais
[`tests/connectors/test_echo.test.surql`](tests/connectors/test_echo.test.surql).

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
| `destination` | `declared` (défaut) ou `user_chosen` | `user_chosen` : connecteur HTTP générique, hôte choisi par une personne |
| `hosts` | `{ exact: [...], suffixes: [...] }` | hôtes permis ; obligatoires pour `declared` |
| `base_url` | adresse HTTPS | son hôte est dans `hosts` |
| `auth` | liste (1 à 10) de moyens | `kind` et `apply` de la liste fermée (§7) ; `authorize_url`, `token_url`, `revoke_url` HTTPS d'un hôte déclaré ; `default_scopes`, `pkce` (`S256` par défaut, ou `none`), `scope_separator`, `token_fields` (pointeurs JSON `account_id` et `account_label` du compte extérieur dans la réponse du point de jeton, lus au retour OAuth), `keep_alive_days` (renouvellement de fond d'un jeton à fenêtre glissante), `client_auth` (`client_secret_basic` par défaut, ou `client_secret_post`), `authorize_params` (paramètres propres de l'adresse d'autorisation, textes : `access_type`, `prompt`…), `issuer` (émetteur comparé au paramètre `iss` du retour, RFC 9207), `header` (en-tête d'une clé) |
| `rate_limit`, `pagination` | objets | débit déclaré (PR 3) |
| `test` | `{ operation }` | opération d'essai d'une connexion, existante |
| `operations` | liste (200 au plus) | `id` (`snake_case`, unique), `effect` (`read` ou `write`, gouverne les reprises), `scopes`, `input` (schéma au format de règles de `lyxal_core`), `idempotency_header`, `max_pages` (1 à 100), `labels`, `output_example` |
| `triggers` | liste (50 au plus) | `id`, `kind` (`webhook_app`, `webhook_subscription`, `webhook_manual`, `polling`), `verification` (obligatoire pour un webhook), `handshake`, `subscription`, `event_id` et `event_type` (pointeurs JSON), `route_by`, `operation` |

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
| `body` | `{ json }`, `{ form }`, `{ text, content_type }`, `{ base64, content_type }` ou `{ encoder, value }` | un seul genre ; 4 Mio au plus ; encodeur de la liste fermée |
| `auth` | `"default"` (moyen de la connexion), `"none"`, ou le nom du moyen (`apply`) de la connexion | le secret est appliqué par Rust, au dernier moment, vers un hôte déclaré |

Toute autre clé, ou une valeur hors forme : `CONNECT_REQUEST_INVALID`, rien n'est envoyé.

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
  `CONNECT_INPUT_INVALID` ; `details` peut porter `provider_code`, `status`, `retry_after`.

Tout autre résultat, un code hors liste, une erreur levée ou un délai dépassé :
`CONNECT_CONNECTOR_FAILED` (avec l'identifiant, la version et l'empreinte, jamais les données).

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
| Vérification d'un webhook | `stripe_v1`, `slack_v0`, `hmac_sha256_hex`, `shared_token`, `none` |
| Poignée de main | `slack_url_verification`, `ms_graph_validation_token`, `google_channel_sync` |
| Encodeur de corps | `mime_base64url` |
| Cycle de vie d'un abonnement | `google_watch`, `ms_graph_subscription` |

## 8. Les essais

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
page suivante comprises ; chaque fonction du fichier est appelée au moins une fois (le banc le
vérifie). Aucun secret dans les cas enregistrés. `python3 -I scripts/ci/check_connectors.py`
contrôle tous les fichiers de `connectors/`.

## 9. Publier, revenir en arrière, reporter

* **Release** : le fichier est embarqué par le crate (`RELEASE_CONNECTORS`) et installé par le
  hook `install` ; rejouable (même version, même empreinte : rien ne change) ; une version plus
  récente publiée à chaud est gardée.
* **Publication à chaud** : `DefinitionInstaller::publish` (route `POST /api/v1/connect/definitions`
  en PR 3) avec la permission `connect.definition.publish` (attribuée nommément, à aucun rôle) et
  l'assurance la plus haute et récente. La version doit être plus grande que celle en service
  pour la même majeure ; même numéro et autre texte : refusé. Un refus est journalisé (règle et
  ligne), jamais le texte.
* **Retour arrière** : relire le texte d'une version (`fn::connect_definition_source_get`) et le
  republier sous un **nouveau** numéro ; les numéros ne reculent jamais.
* **Report dans le dépôt** : une version publiée à chaud qui doit durer est reportée dans
  `connectors/<id>.surql` par une PR, avec un numéro au moins égal.
* Chaque version garde son texte, son empreinte, son origine et son auteur
  (`fn::connect_definition_versions`) ; toute empreinte rendue par un appel mène au code exact.
