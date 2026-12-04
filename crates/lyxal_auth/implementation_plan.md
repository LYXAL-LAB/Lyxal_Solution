# Plan d'implémentation — `lyxal_auth` : mot de passe d'application limité à des protocoles

**État : en attente de validation du CTO** (`.agents/AGENTS.md` §3). Aucune ligne de code
applicatif n'est écrite avant cette validation. Ce plan sera supprimé une fois exécuté et
fusionné (§0.3, point 4) ; son texte restera dans l'historique Git.

Origine : question Q7 du lot 10 du courrier, décision du CTO au sous-lot 10d (« la restriction
par protocole fait l'objet d'un petit lot séparé de `lyxal_auth`, sur plan propre ») ;
[`crates/lyxal_mail/ROADMAP.md`](../lyxal_mail/ROADMAP.md) (« Lot 10 (réalisé) : points
ouverts ») et [`apps/lyxal-groupware/ROADMAP.md`](../../apps/lyxal-groupware/ROADMAP.md).

Paquets touchés : `lyxal_auth` (schéma, fonctions, événements, master data, Rust, essais) ;
`apps/lyxal-server` (route de création, liste, options) ; `apps/lyxal-groupware` (traduction du
nouveau refus, essais) ; `lyxal_mail` (commentaire de `login.rs`, essai SurrealQL qui crée un mot
de passe en direct, documents) ; `lyxal_notification` (essai qui crée un mot de passe en direct).
Aucune extension de `lyxal_core` ni de `lyxal_crypto`. Aucune dépendance nouvelle ; aucun paquet
permissif ne dépend d'un paquet AGPL (le sens reste `lyxal-groupware` → `lyxal_auth`).
`lyxal_booking/` n'est pas touché.

---

## 1. Périmètre

Aujourd'hui, un mot de passe d'application porte des **permissions** (`mail.send`,
`mail.mailbox.access`, `calendar.access`…) mais pas de **protocoles**. Un mot de passe créé pour
la permission `mail.mailbox.access` ouvre donc IMAP, POP3 **et** ManageSieve : celui d'un
téléphone qui ne fait que lire le courrier permet aussi de poser un filtre Sieve qui redirige
tout le courrier. Ce lot permet à l'utilisateur de choisir, à la création, les protocoles où le
mot de passe sera accepté, et fait refuser par `lyxal_auth` toute connexion par un autre
protocole.

Dans le périmètre :

* un champ `protocols` (liste fermée, non vide) dans `auth_app_password`, choisi à la création,
  non modifiable ;
* le contrôle à la vérification (`fn::auth_app_password_verify`), en SurrealQL, avant toute
  ouverture de session, avec un code nouveau `AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED` ;
* la liste, le journal, l'événement de création et l'aide à la création (protocoles proposés)
  qui montrent ces protocoles ;
* la mise à jour, dans le même changement, de tous les appelants du dépôt (§0.3, point 1).

Hors périmètre (questions Q6 et Q8, feuille de route) : cohérence entre permissions et
protocoles déclarée par les modules, politique d'organisation qui interdit un protocole,
modification des protocoles d'un mot de passe existant.

---

## 2. État actuel

### 2.1. `lyxal_auth`

* Table `auth_app_password` (`schema/17_auth_app_password.surql`) : titulaire, organisation,
  nom, empreinte HMAC illisible, `permissions` (`READONLY`), expiration, dernier usage
  (`last_used_at`, `last_used_protocol`, `last_used_ip`), révocation définitive. Écriture par la
  session système seulement (`FOR create, update, delete NONE`).
* Table `auth_app_password_use` : journal regroupé, une ligne par mot de passe, protocole et
  adresse IP (`count`, `first_seen_at`, `last_seen_at`, logiciel). Aucun refus n'y est écrit.
* La liste des protocoles est écrite **trois fois** en SurrealQL :
  `["smtp", "imap", "pop3", "managesieve", "dav", "jmap"]` dans les `ASSERT` de
  `last_used_protocol` et de `auth_app_password_use.protocol`, et dans la règle `enum` de
  `fn::auth_app_password_verify` ; une quatrième fois en Rust (`AppProtocol`,
  `src/services/app_password.rs`).
* `fn::auth_app_password_verify` (`functions/app_password/auth_app_password.surql`) : reçoit
  `protocol`, ne s'en sert **que** pour le journal (`fn::auth_app_password_log`). Ordre actuel :
  adresse IP bloquée → mot de passe inconnu ou d'une autre identité (échec compté) →
  `fn::auth_app_password_session_open` (révoqué ou expiré refusé sans compter, politique,
  identité et organisation actives, droits recalculés) → journal.
* La session `app_password` est **une par mot de passe**, partagée par toutes ses connexions,
  quel que soit le protocole ; `fn::auth_app_password_session_renew` ne connaît pas le
  protocole.
* Rust : `AppPasswordService::create(caller, name, permissions, expires_at)` ;
  `authenticate(AppPasswordAttempt { protocol: AppProtocol, … })` ; la mémoire courte des
  vérifications réussies a pour clé (empreinte, identifiant, **protocole**, adresse IP) : une
  vérification gardée pour IMAP ne sert jamais SMTP.

### 2.2. Appelants

| Appelant | Ce qu'il fait aujourd'hui |
| :--- | :--- |
| `apps/lyxal-server/src/http/auth_app_passwords.rs` | `POST /auth/app-passwords` (`name`, `permissions`, `expires_at`) → `create` ; `GET /auth/app-passwords` et `/identities/{id}/app-passwords` (liste) ; `GET /auth/app-passwords/permissions` (`fn::auth_app_password_eligible`) ; journal |
| `apps/lyxal-groupware/src/login.rs` | `MailProtocol` → `AppProtocol` (`Submission` → `Smtp`, `Imap`, `Pop3`, `ManageSieve`) ; refus de `lyxal_auth` traduit en `LoginRefusal` (`AUTH_TOO_MANY_ATTEMPTS` → `Locked`, tout autre refus métier → `Invalid`) ; permission du protocole (`lyxal_mail::login::required_permission`) contrôlée après la vérification → `Forbidden` |
| `lyxal_mail` (IMAP, POP3, ManageSieve, dépôt 587/465) | traite `Invalid` et `Forbidden` **de la même façon pour le client** (`NO [AUTHENTICATIONFAILED]`, `-ERR [AUTH]`, `NO "Authentication failed."`, `535 5.7.8`), compte l'échec de la session, sépare seulement les mesures (`auth_invalid`, `auth_forbidden`) |
| Essais | `lyxal_auth` (`tests/motsdepasseapp.test.surql`, `tests/it/app_passwords.rs`), `lyxal-server` (`tests/it/auth_routes.rs`), `lyxal-groupware` (`tests/it/submission.rs::people`, repris par les essais IMAP, POP3, ManageSieve, imaptest, pop3test), `lyxal_mail` (`tests/plages.test.surql`, `CREATE auth_app_password` direct), `lyxal_notification` (`tests/it/flow.rs`, `CREATE auth_app_password` direct) |

`lyxal_auth` n'a pas de dossier `migrations/` : son schéma cible est dans `schema/*.surql`,
réécrits en place (§0.3, point 2 : une base de développement est supprimée et recréée). Aucune
migration n'est ajoutée.

---

## 3. Contrat cible

### 3.1. Protocoles : liste fermée

| Valeur | Protocole servi | Où | Permission exigée par l'hôte (rappel, `lyxal_mail::login`) |
| :--- | :--- | :--- | :--- |
| `smtp` | dépôt authentifié, ports 587 et 465 | `lyxal-groupware` (lot 6) | `mail.send` |
| `imap` | IMAP, ports 143 et 993 | `lyxal-groupware` (lot 8) | `mail.mailbox.access` |
| `pop3` | POP3, ports 110 et 995 | `lyxal-groupware` (9e) | `mail.mailbox.access` |
| `managesieve` | ManageSieve, port 4190 | `lyxal-groupware` (10d) | `mail.mailbox.access` |
| `dav` | CalDAV et CardDAV (à venir) | `lyxal-groupware`, HTTP | permissions des agendas et des contacts |
| `jmap` | JMAP (à venir) | `lyxal-groupware`, HTTP | selon les objets JMAP |

Ce sont les six valeurs déjà enregistrées au journal ; aucune n'est renommée (Q5, Q9). Le port
25 (réception SMTP) n'accepte jamais de mot de passe d'application : `smtp` désigne le seul
dépôt.

**Une seule source en SurrealQL** : fonction interne nouvelle
`fn::auth_app_password_protocols($params: object) -> array` qui rend la liste triée. Elle
remplace les trois listes écrites en dur : `ASSERT $value IS NONE OR $value IN
fn::auth_app_password_protocols({})` (dernier usage), `ASSERT $value IN …` (journal),
`ASSERT … ALLINSIDE …` (nouveau champ), et `allowed: fn::auth_app_password_protocols({})` dans
les règles `enum` du Core. Vérifié sur `surreal` 3.3.4 : un `ASSERT` peut appeler une fonction
définie **après** le champ (les schémas sont installés avant les fonctions). Le pendant Rust
reste `AppProtocol` (frontière de langage, inévitable), avec un essai unitaire qui compare ses
noms à la liste rendue par la base (essai `tests/it`).

### 3.2. Champ `protocols`

```surql
DEFINE FIELD OVERWRITE protocols ON TABLE auth_app_password
    TYPE array<string>
    ASSERT array::len($value) >= 1
        AND array::len(array::distinct($value)) = array::len($value)
        AND $value ALLINSIDE fn::auth_app_password_protocols({})
    READONLY
    COMMENT "Protocoles où le mot de passe est accepté (choisis à la création, non vides, sans doublon, triés ; liste fermée de fn::auth_app_password_protocols)";
```

* **Obligatoire à la création, sans valeur par défaut** (recommandation de Q1) : l'utilisateur
  coche les protocoles du logiciel qu'il configure. Pas de « tous » implicite : ce serait
  l'état d'aujourd'hui, que ce lot veut justement fermer, et un défaut ajouté « pour ne pas
  casser un appelant » est interdit en pré-production (§0.2).
* **Non modifiable** (`READONLY`, recommandation de Q4), comme `permissions` : changer de
  protocoles, c'est créer un autre mot de passe et révoquer l'ancien. Conséquence utile : la
  session partagée n'a pas à porter de protocole, ni à être revérifiée au renouvellement (§3.4).
* Le champ ne porte aucune donnée personnelle.

### 3.3. Création (`fn::auth_app_password_create`)

Paramètre nouveau `protocols`, validé et nettoyé par le moteur du Core (§5.7.8), dans le même
rapport que les autres champs :

```surql
protocols: { pipeline: [
    { rule: "array_of_strings", options: { allow_empty: false } },
    { rule: "array_length", options: { min_length: 1, max_length: 6 } },
    { rule: "array_unique" },
    { rule: "each", options: { pipeline: [{ rule: "enum", options: { allowed: fn::auth_app_password_protocols({}), case_sensitive: true } }] } }
], required: true },
```

puis `fn::sanitize_object_execute` avec `protocols: { pipeline: [{ rule: "array_sort" }] }`
(la même règle remplace l'`array::sort` écrit à la main pour `permissions`, au passage). Valeur
absente, vide, inconnue, en majuscules ou en double : `AUTH_INVALID_PARAMETERS` avec
`fields.protocols` (codes du Core). Aucun code d'erreur nouveau à la création.

Le résultat (`app_password`) et l'événement `auth.app_password.created` portent `protocols`.

### 3.4. Vérification : où et comment le protocole est refusé

Le contrôle est en **SurrealQL, dans `lyxal_auth`** (la règle vit avec les données, §10 des
standards ; l'hôte ne fait que traduire le code), dans
`fn::auth_app_password_session_open`, qui reçoit un paramètre interne facultatif `protocol`
(donné par `fn::auth_app_password_verify`, absent au renouvellement). Ordre cible :

1. adresse IP bloquée → `AUTH_TOO_MANY_ATTEMPTS` (inchangé) ;
2. mot de passe inconnu ou présenté avec l'identifiant d'une autre identité → échec compté,
   `AUTH_APP_PASSWORD_INVALID` (inchangé) ;
3. mot de passe révoqué ou expiré → `AUTH_APP_PASSWORD_INVALID` sans compter (inchangé) ;
4. **protocole absent de `protocols` → `AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED`** :
   * **pas compté** dans les échecs (ni par adresse IP, ni par identifiant) : le mot de passe
     est juste, et un logiciel mal réglé (Thunderbird qui envoie le même mot de passe en IMAP et
     en SMTP) bloquerait sinon l'adresse de tout un bureau (même raison que pour un mot de passe
     révoqué) ;
   * **aucune session** ouverte ni reprise, aucun jeton signé ;
   * refus noté au journal regroupé (Q3, §3.6), `last_used_*` inchangés ;
   * aucun événement (comme pour un échec ordinaire sous le seuil) ;
5. politique, identité et organisation actives, droits recalculés (inchangé).

Placer le contrôle après le point 3 évite d'écrire au journal une tentative d'un mot de passe
révoqué, et de laisser deviner qu'un mot de passe révoqué était limité à tel protocole.

Le **renouvellement** (`fn::auth_app_password_session_renew`) ne contrôle pas le protocole : la
session n'a été obtenue que par une vérification d'un protocole permis, et les protocoles ne
changent jamais (§3.2). La mémoire courte de `AppPasswordService` ne garde que des succès, par
protocole : rien à changer.

### 3.5. Réponse au client (recommandation sécurité, Q2)

**Même réponse qu'un mauvais mot de passe**, sans aucun détail : `NO [AUTHENTICATIONFAILED]`
(IMAP), `-ERR [AUTH]` (POP3), `NO "Authentication failed."` (ManageSieve), `535 5.7.8` (dépôt).
Dire « protocole non permis » confirmerait à un voleur que le mot de passe est bon et lui
indiquerait quels protocoles essayer. C'est déjà le comportement de `lyxal_mail` pour
`LoginRefusal::Forbidden` ; il suffit que `lyxal-groupware` traduise le nouveau code en
`Forbidden` (au lieu de `Invalid`), pour que les mesures `auth_forbidden` de chaque protocole le
comptent à part. Le titulaire voit la cause dans le journal de ses connexions (§3.6), le support
dans les mesures et le journal du nœud (code seulement, jamais l'identifiant ni le mot de
passe).

### 3.6. Journal regroupé (Q3)

`auth_app_password_use` garde une ligne par (mot de passe, protocole, adresse IP), créée à la
première tentative **acceptée ou refusée pour son protocole** :

| Champ | Sens cible |
| :--- | :--- |
| `count` | connexions acceptées (inchangé) |
| `refused` (nouveau, `int`, défaut 0) | connexions refusées parce que le protocole n'est pas permis |
| `first_seen_at`, `last_seen_at` | première et dernière tentative, acceptée ou refusée |
| `last_refused_at` (nouveau, `option<datetime>`) | dernier refus de protocole |

`fn::auth_app_password_log` reçoit `refused: bool` ; un refus ne touche ni `count`, ni
`last_used_*` du mot de passe. `fn::auth_app_password_uses` rend les deux champs nouveaux.
Le journal reste lisible du seul titulaire et des administrateurs (règles des tables
inchangées) ; l'adresse IP y est déjà en clair, comme aujourd'hui. Purge inchangée
(`app_password.log_days`).

### 3.7. Aide à la création (Q7)

`fn::auth_app_password_eligible` rend `{ permissions: [...], protocols: [...] }` au lieu du
seul tableau de permissions : l'interface affiche les cases à cocher sans liste écrite en dur.
La route devient `GET /auth/app-passwords/eligible` (rend le même objet) et remplace
`GET /auth/app-passwords/permissions`.

---

## 4. Ruptures de contrat et appelants mis à jour dans le même changement (§0.3)

| Contrat | Rupture | Appelants mis à jour |
| :--- | :--- | :--- |
| `fn::auth_app_password_create` | `protocols` exigé | `AppPasswordService::create` ; route `POST /auth/app-passwords` ; essais SurrealQL et Rust de `lyxal_auth` ; `lyxal-server` (`tests/it/auth_routes.rs`) ; `lyxal-groupware` (`tests/it/submission.rs::people`) |
| Table `auth_app_password` | champ `protocols` exigé à l'écriture | `crates/lyxal_mail/tests/plages.test.surql`, `crates/lyxal_notification/tests/it/flow.rs` (`CREATE` direct sous la session racine) |
| `fn::auth_app_password_list`, `AppPasswordSummary` | champ `protocols` en plus | route de liste (`summary_json`), essais |
| `fn::auth_app_password_uses`, `AppPasswordUse` | champs `refused`, `last_refused_at` | route `GET /auth/app-passwords/{id}/uses`, essais |
| `fn::auth_app_password_eligible` | résultat objet `{ permissions, protocols }` | route renommée `GET /auth/app-passwords/eligible`, `AuthStore::app_password_eligible`, essais |
| `fn::auth_app_password_verify` | nouveau refus `AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED` | `lyxal-groupware/src/login.rs` (`refusal` → `Forbidden`) |
| `fn::auth_app_password_session_open`, `fn::auth_app_password_log` (internes) | paramètres `protocol`, `refused` | appels internes de `lyxal_auth` seulement |
| Événement `auth.app_password.created` | champ `protocols` en plus dans `data` | aucun : le consommateur `lyxal_notification` lit un `SecurityAlertPayload` tolérant (champs inconnus ignorés) ; texte de l'alerte inchangé |
| `AppPasswordService::create` (Rust) | arguments remplacés par `AppPasswordRequest { name, permissions, protocols, expires_at }` | route de création, essais `lyxal_auth`, `lyxal-groupware` |

Aucun alias, aucune ancienne forme gardée, aucune valeur par défaut de compatibilité.

---

## 5. Données (SurrealQL)

### 5.1. `schema/17_auth_app_password.surql` (réécrit en place)

* `auth_app_password.protocols` (§3.2) ;
* `last_used_protocol` et `auth_app_password_use.protocol` : `ASSERT` par
  `fn::auth_app_password_protocols({})` au lieu de la liste écrite en dur ;
* `auth_app_password_use.refused` (`int`, `DEFAULT 0`, `ASSERT $value >= 0`) et
  `last_refused_at` (`option<datetime>`) ;
* commentaire d'en-tête mis à jour (mot de passe limité à des permissions **et** à des
  protocoles).

Permissions des tables inchangées (lecture : titulaire, `auth.identity.manage`,
`auth.member.manage` de l'organisation ; écriture : aucune hors session système). Aucun index
nouveau : la recherche se fait toujours par l'index unique de l'empreinte.

### 5.2. Fonctions (`functions/app_password/auth_app_password.surql`, réécrites en place)

| Fonction | Changement |
| :--- | :--- |
| `fn::auth_app_password_protocols` (**nouvelle**, interne) | `($params: object) -> array` : `["dav", "imap", "jmap", "managesieve", "pop3", "smtp"]` ; `COMMENT` |
| `fn::auth_app_password_create` | `protocols` (§3.3) ; `array_sort` du Core pour `permissions` et `protocols` ; résultat avec `protocols` |
| `fn::auth_app_password_list` | projection avec `protocols` |
| `fn::auth_app_password_uses` | projection avec `refused`, `last_refused_at` |
| `fn::auth_app_password_eligible` | `{ permissions, protocols }` |
| `fn::auth_app_password_verify` | règle `enum` par `fn::auth_app_password_protocols({})` ; `protocol` remis à `_session_open` ; sur `AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED`, journal du refus puis `fn::error_result` ; `COMMENT` mis à jour |
| `fn::auth_app_password_session_open` (interne) | `protocol` facultatif, contrôlé après « révoqué ou expiré » (§3.4) |
| `fn::auth_app_password_log` (interne) | `refused` : `refused += 1`, `last_refused_at` ; sinon comportement actuel |

Toutes restent sous 300 lignes (la plus longue, `_create`, passe d'environ 80 à 90 lignes).
Écriture principale vérifiée : `_create` garde son contrôle `AUTH_WRITE_FORBIDDEN` ; le
journal des refus est écrit par la session système seule (`UPSERT` dont le résultat est
contrôlé comme aujourd'hui).

### 5.3. Événements (`events/auth_events.surql`)

`auth_app_password_created_event` : `data.protocols` (noms de protocoles, aucune donnée
personnelle). Aucun événement nouveau : un refus de protocole n'est pas publié (pas d'alerte au
titulaire à chaque essai d'un logiciel mal réglé). L'alerte « nouvel appareil » reste à la
feuille de route.

---

## 6. Contenu exigé par `AGENTS.md` §3

### 6.1. Fonctions de `lyxal_core` réutilisées

* `fn::validation_object_execute` (règles `array_of_strings`, `array_length`, `array_unique`,
  `each`, `enum`, et celles déjà employées par ces fonctions) ;
* `fn::sanitize_object_execute` (règle `array_sort`, déjà au catalogue :
  `crates/lyxal_core/functions/sanitize/functions/step_catalog.surql`) ;
* `fn::result_ok`, `fn::error_result` (`lyxal_error`), `fn::event_publish` par
  `fn::auth_mfa_publish` (inchangé).

### 6.2. Fonctions métier nouvelles

`fn::auth_app_password_protocols` (interne, liste fermée). Les autres sont réécrites en place
(§5.2).

### 6.3. Fonctions du Core manquantes

Aucune. (Rappel : la règle `array_of_strings` avec `allow_empty: false` laisse passer `[]`, déjà
noté à la `ROADMAP.md` ; `array_length` avec `min_length: 1` couvre le cas ici, comme pour
`permissions`.)

### 6.4. Types Rust (`src/models/app_password.rs`, `src/services/app_password.rs`)

| Type | Changement |
| :--- | :--- |
| `AppPasswordCreateParams` | `protocols: Vec<String>` (visible dans le `Debug`) |
| `AppPasswordSummary` | `protocols: Vec<String>` |
| `AppPasswordUse` | `refused: i64`, `last_refused_at: Option<AuthDatetime>` |
| `AppPasswordEligible` (**nouveau**, `SurrealValue`) | `permissions: Vec<EligiblePermission>`, `protocols: Vec<String>` ; résultat de `AuthStore::app_password_eligible` |
| `AppPasswordRequest` (**nouveau**) | `name: String`, `permissions: Vec<String>`, `protocols: Vec<String>`, `expires_at: Option<AuthDatetime>` ; argument de `AppPasswordService::create(caller, request)` (remplace les arguments un par un) |
| `AppProtocol` | inchangé (`as_str`) ; ajout de `AppProtocol::ALL` (les six, dans l'ordre de la base) pour l'essai de cohérence avec `fn::auth_app_password_protocols` |

`protocols` est une liste de chaînes, comme `permissions` : la route HTTP remet les valeurs
reçues telles quelles et c'est la base qui les refuse (rapport du Core), sans contrôle recopié
en Rust (§5.1 des règles : une responsabilité, un endroit). Les appelants Rust (essais, hôtes)
les écrivent par `AppProtocol::Imap.as_str()`.

Wrappers `store.call_fn(...)` inchangés dans leur forme (un appel, une fonction). Aucun
`panic!`, aucun secret exposé, aucun `raw_query()` métier.

### 6.5. Codes d'erreur (master data, `error/app_passwords/error_app_passwords.surql`)

Un code nouveau, ajouté sous la forme rejouable `IF !record::exists(...) THEN ( CREATE ... ) END;` :

| Code | Catégorie | HTTP | `retryable` | fr | en |
| :--- | :--- | :-: | :-: | :--- | :--- |
| `AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED` | `authorization` | 403 | non | **Protocole non permis pour ce mot de passe** — « Ce mot de passe d'application n'est pas accepté par ce protocole. » ; résolution : « Créez un mot de passe d'application pour ce protocole, ou utilisez celui prévu pour ce logiciel. » | **Protocol not allowed for this password** — “This application password is not accepted for this protocol.” ; resolution: “Create an application password for this protocol, or use the one meant for this app.” |

Ce texte n'atteint jamais le logiciel du client (§3.5) ; il sert à la console et au journal.

### 6.6. Besoins signalés au CTO

Aucun besoin de `lyxal_core` ni de `lyxal_crypto`.

---

## 7. Hôtes

* **`lyxal-server`** (`src/http/auth_app_passwords.rs`) : `CreateBody.protocols: Vec<String>`
  (exigé ; absent → refus de lecture du corps, comme `permissions` aujourd'hui) ;
  `summary_json` avec `protocols` ; journal avec `refused` et `last_refused_at` ; route
  `GET /auth/app-passwords/eligible` (Q7). `README.md` du serveur (table des routes).
* **`lyxal-groupware`** (`src/login.rs`) : `refusal()` traduit
  `AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED` en `LoginRefusal::Forbidden` (et
  `AUTH_APP_PASSWORD_NO_PERMISSION` aussi, Q10) ; commentaires mis à jour (« le protocole est
  seulement noté au journal » devient faux). Rien d'autre : l'authentificateur commun passe
  déjà le protocole de chaque session.
* **`lyxal_mail`** (`src/login.rs`) : commentaire de `required_permission` mis à jour (le
  protocole est désormais contrôlé par `lyxal_auth`) ; aucune logique changée.

---

## 8. Essais

### 8.1. Banc SurrealQL (`tests/motsdepasseapp.test.surql`, `scripts/ci/test_lyxal_modules.py`)

Cas ajoutés (les créations existantes reçoivent `protocols`) :

1. création avec `["smtp", "imap"]` : enregistrée triée `["imap", "smtp"]`, rendue dans le
   résultat et dans l'événement `auth.app_password.created` ;
2. création refusée (`AUTH_INVALID_PARAMETERS`, `fields.protocols`) : absent, `[]`, `["ftp"]`,
   `["IMAP"]`, `["imap", "imap"]`, sept valeurs ;
3. écriture directe de `protocols` refusée au titulaire (règle de la table) et à la session
   système (`READONLY`) ;
4. vérification par un protocole permis : session ouverte, journal `count` = 1 ;
5. vérification par un protocole non permis : `AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED` ;
   compteurs d'échecs (`auth_login_failure`) inchangés ; aucune session `app_password` créée ;
   ligne du journal `refused` = 1, `count` = 0, `last_refused_at` posé ; `last_used_*` du mot
   de passe inchangés ; aucun événement ;
6. vingt et un refus de protocole depuis la même adresse : adresse **non** bloquée (seuil
   `ip_max_failures` = 20) ;
7. mot de passe révoqué présenté par un protocole non permis : `AUTH_APP_PASSWORD_INVALID`,
   aucune ligne de journal ;
8. renouvellement d'une session ouverte par un protocole permis : accepté (aucun protocole
   exigé) ;
9. liste : `protocols` visible du titulaire, de l'administrateur de l'organisation et de celui
   de l'installation ; invisible pour `marc` et l'administrateur de `beta` (règles inchangées) ;
10. `fn::auth_app_password_eligible` : `{ permissions, protocols }`, protocols = les six ;
11. un `last_used_protocol` hors liste est refusé par l'`ASSERT` (garde de la fonction unique).

Mise à jour : `crates/lyxal_mail/tests/plages.test.surql` (`protocols: ["imap"]` dans le
`CREATE` direct).

### 8.2. Essais Rust

* `lyxal_auth` (`tests/it/app_passwords.rs`) : mot de passe limité à `imap` refusé en `Smtp`
  (`AuthError::Rejected("AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED")`), accepté en `Imap` ; un
  succès IMAP gardé en mémoire courte ne sert pas une tentative SMTP ; `AppProtocol::ALL`
  égal à `fn::auth_app_password_protocols({})`.
* `lyxal-server` (`tests/it/auth_routes.rs`) : `POST` avec `protocols` (rendus), sans
  `protocols` (refusé), valeur inconnue (`400`, `AUTH_INVALID_PARAMETERS`) ;
  `GET /auth/app-passwords/eligible` ; journal avec `refused`.
* `lyxal-groupware` (`tests/it/submission.rs::people` et essais des protocoles) : les mots de
  passe de jean reçoivent leurs protocoles (« Thunderbird » : `smtp`, `imap` ; « Liseuse » :
  `imap`, `pop3` ; « Imprimante » : `smtp`) ; nouveau mot de passe « Filtres »
  (`managesieve`, permission `mail.mailbox.access`). Cas : « Liseuse » refusée par
  ManageSieve avec la réponse d'un mauvais mot de passe et la mesure `auth_forbidden` ;
  « Filtres » refusé par IMAP et POP3, accepté par ManageSieve ; « Imprimante » refusée par
  IMAP. imaptest et pop3test gardent un mot de passe qui permet leur protocole.
* `lyxal_notification` (`tests/it/flow.rs`) : `protocols` dans les `CREATE` directs ;
  l'alerte de création reste la même.

### 8.3. Commandes

`scripts/ci/test_lyxal_modules.py`, `cargo test -p lyxal_auth`, `-p lyxal-server`,
`-p lyxal-groupware`, `-p lyxal_notification`, `scripts/ci/ci_local.sh`.

---

## 9. Mesures

* Aucune mesure nouvelle dans `lyxal_auth` (il n'en a pas ; les refus sont comptés au journal
  regroupé, §3.6).
* `lyxal_mail` compte déjà `auth_forbidden` par protocole (IMAP, POP3, ManageSieve, dépôt) :
  les refus de protocole y apparaissent dès que `lyxal-groupware` les traduit en `Forbidden`.
* Coût : un test d'appartenance à une liste de six au plus, dans une vérification qui lit déjà
  la fiche du mot de passe ; aucune lecture ni écriture de plus sur le chemin d'un succès.
  Aucun objectif de temps nouveau ; le temps de vérification est relevé avant et après sur le
  banc existant, pour s'assurer qu'il ne bouge pas.

---

## 10. Possibilités SurrealDB évaluées

Checklist §13 des standards ; points marqués « vérifié » essayés sur le binaire `surreal` 3.3.4
(base en mémoire, 4 décembre 2026).

| Fonction de SurrealDB 3.3.4 | Décision |
| :--- | :--- |
| Champ `array<string>` avec `ASSERT` (non vide, sans doublon, `ALLINSIDE` d'une fonction) et `READONLY` | **utilisé** (vérifié : `[]`, `["ftp"]` et doublon refusés ; réécriture refusée « field is readonly » ; `"imap" IN protocols` vrai ou faux comme attendu ; fonction appelée par l'`ASSERT` définie après le champ acceptée) |
| Type ensemble `set<"smtp" \| …>` (dédoublonnage et tri par la base) | **non retenu** (vérifié : coercition depuis un tableau et dédoublonnage corrects, mais `array::len` et les fonctions `array::*` refusent un ensemble, et la lecture d'un ensemble par le trait `SurrealValue` en `Vec<String>` n'est pas garantie) ; tri et dédoublonnage faits par le Core à l'entrée |
| Type littéral `array<"smtp" \| "imap" \| …>` | **non retenu** (vérifié : valeurs fermées par le type, message clair) : la liste serait recopiée dans chaque champ ; une fonction unique la porte. Attention relevée : `array<T, 6>` impose une longueur **exacte** de 6, pas un maximum |
| Champ calculé (`VALUE`, `COMPUTED`) | **non retenu** : la liste est choisie par l'utilisateur, rien à calculer |
| Index (unique, composé, `COUNT`) sur `protocols` | **non retenu** : aucune recherche par protocole ; la vérification passe par l'index unique de l'empreinte |
| Tables de relation (mot de passe → protocole) | **non retenues** : six valeurs fermées au plus, lues avec la fiche ; aucun parcours de graphe |
| `FLEXIBLE`, objets imbriqués | **non retenus** : champ à forme fermée |
| Permissions par table et par champ | **utilisées, inchangées** : lecture du titulaire et des administrateurs, aucune écriture hors session système |
| Événements (`DEFINE EVENT`) | **utilisés** : `auth.app_password.created` porte `protocols` ; aucun événement de refus |
| Transactions | **utilisées, inchangées** : création, vérification et journal dans l'appel de fonction |
| `LIVE SELECT` | **non retenu** : rien à suivre en direct ; la révocation agit déjà par la session relue à chaque opération |
| `CHANGEFEED` / `SHOW CHANGES` | **non retenu** : le journal regroupé suffit et les protocoles ne changent jamais |
| Séquences, vues calculées (`DEFINE TABLE … AS SELECT`) | **non retenues** : compteurs du journal par ligne (`count`, `refused`), sans agrégat à tenir |
| Recherche plein texte, index vectoriels `HNSW` | **non retenus** : rien à chercher |
| `DEFINE ACCESS` | **non retenu** : accès `lyxal_auth_a\|b` existants |

---

## 11. Risques

| Risque | Effet | Parade |
| :--- | :--- | :--- |
| Utilisateur qui coche IMAP mais oublie SMTP pour Thunderbird | l'envoi échoue avec « mot de passe refusé » | journal des connexions du mot de passe (refus visibles avec le protocole, §3.6) ; aide de l'interface (protocoles rendus par `_eligible`) ; texte de l'erreur dans la console |
| Mot de passe dont les protocoles ne correspondent à aucune permission (IMAP sans `mail.mailbox.access`) | mot de passe inutile, sans danger | refusé par l'hôte (`Forbidden`) ; cohérence à la création à trancher (Q6) |
| Refus de protocole répétés depuis une adresse | aucun blocage, donc essais sans limite d'un voleur qui connaît le mot de passe | le voleur a déjà le mot de passe : il n'apprend rien (réponse identique, §3.5) et ne gagne aucun droit ; la session de chaque protocole limite déjà les connexions |
| Liste des protocoles en deux langages (SurrealQL, Rust) | écart silencieux | une seule fonction SurrealQL, essai Rust qui compare `AppProtocol::ALL` à la base |
| Oubli d'un appelant qui crée un mot de passe | compilation ou banc en échec | tous listés au §4 ; `cargo test` et banc complets |

---

## 12. Documents mis à jour dans le même changement

* `crates/lyxal_auth/README.md` : §3 ter (création, connexion, journal), §4 (fonctions), tables,
  événements, §6 (`AppPasswordRequest`), §7 (essais).
* `crates/lyxal_auth/ROADMAP.md` : ajouts selon Q6 et Q8 si renvoyés à plus tard.
* `crates/lyxal_mail/ROADMAP.md` et `README.md` : point « Mot de passe d'application limité à
  un protocole » retiré (fait), mentions « protocole … du journal de `lyxal_auth` » corrigées.
* `apps/lyxal-groupware/ROADMAP.md` (point retiré) et `README.md` (protocoles contrôlés par
  `lyxal_auth`, refus traduit en `Forbidden`).
* `apps/lyxal-server/README.md` : table des routes `/auth/app-passwords`.
* `.agents/AGENTS.md` §6 (description de `lyxal_mail`) : « restriction d'un mot de passe
  d'application par protocole dans un lot séparé de lyxal_auth » retiré de « à venir » et
  décrit dans `lyxal_auth`, sur accord du CTO puisque c'est le fichier de règles.
* Ce plan, supprimé après fusion.

---

## 13. Questions au CTO

| # | Question | Recommandation |
| :-: | :--- | :--- |
| **Q1** | **Défaut à la création.** Faut-il exiger que l'utilisateur choisisse les protocoles, ou prendre « tous » quand il ne dit rien, ou les déduire des permissions choisies ? | **Choix obligatoire**, au moins un protocole, aucune valeur par défaut : c'est le seul moyen d'avoir des mots de passe réellement limités, et rien n'est à préserver (pré-production). |
| **Q2** | **Réponse au logiciel** quand le protocole n'est pas permis : la même que pour un mauvais mot de passe, ou un message qui dit la cause ? Et ce refus compte-t-il comme un échec (blocage de l'adresse au-delà de 20) ? | **Même réponse qu'un mauvais mot de passe** (ne rien confirmer à un voleur) ; code interne distinct `AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED` pour la console, le journal et les mesures ; **non compté** comme échec (le mot de passe est juste ; un logiciel mal réglé ne doit pas bloquer l'adresse d'un bureau). |
| **Q3** | **Noter ces refus au journal des connexions** du mot de passe (compteur `refused` et date du dernier refus, par protocole et adresse IP), pour que l'utilisateur comprenne pourquoi un logiciel n'arrive pas à se connecter ? | **Oui**, dans la ligne regroupée existante, sans événement ni alerte. |
| **Q4** | **Modifier les protocoles** d'un mot de passe existant ? | **Non**, comme les permissions : on en crée un autre et on révoque l'ancien. Cela évite de recontrôler le protocole à chaque renouvellement de session. |
| **Q5** | **Liste fermée** : garder les six valeurs déjà notées au journal (`smtp`, `imap`, `pop3`, `managesieve`, `dav`, `jmap`), avec `dav` unique pour CalDAV **et** CardDAV, et permettre de cocher `dav` et `jmap` dès maintenant alors qu'ils ne sont pas encore servis ? | **Oui aux trois** : CalDAV et CardDAV sont servis au même endroit et réglés ensemble dans les logiciels (DAVx⁵, Apple), les agendas et les contacts sont déjà séparés par les permissions ; cocher `dav` aujourd'hui évite de recréer le mot de passe quand le serveur arrivera. |
| **Q6** | **Cohérence permissions / protocoles à la création** : refuser par exemple « IMAP » sans la permission `mail.mailbox.access` ? Il faudrait que chaque module déclare, avec sa permission, les protocoles qui l'utilisent (champ de `auth_permission`, posé par `fn::auth_permission_register`). | **Pas dans ce lot** : un tel mot de passe est inutile mais sans danger (l'hôte le refuse). À inscrire à la `ROADMAP.md` de `lyxal_auth`, avec les écrans de la console. |
| **Q7** | **Protocoles proposés à l'interface** : `fn::auth_app_password_eligible` rend `{ permissions, protocols }` et la route devient `GET /auth/app-passwords/eligible` (au lieu de `/permissions`) ? | **Oui** : une seule aide à la création, aucune liste écrite en dur dans l'interface. |
| **Q8** | **Politique d'organisation** qui interdit un protocole à tous ses membres (par exemple POP3) ? | **Pas dans ce lot** ; à la `ROADMAP.md` (thème `app_password` de la politique, une organisation ne peut que restreindre). |
| **Q9** | **Nom `smtp`** pour le dépôt (ports 587 et 465), ou le renommer `submission` ? | **Garder `smtp`** : c'est le mot des réglages des logiciels, déjà écrit au journal ; le port 25 n'accepte jamais de mot de passe d'application, il n'y a pas d'ambiguïté. |
| **Q10** | **Mesures de l'hôte** : traduire aussi `AUTH_APP_PASSWORD_NO_PERMISSION` (mot de passe sans droit encore détenu) en `Forbidden` au lieu de `Invalid` dans `lyxal-groupware` ? La réponse au client ne change pas, seules les mesures. | **Oui**, dans le même changement : les mesures `auth_forbidden` regroupent alors « mot de passe juste, accès refusé », `auth_invalid` les vrais mauvais mots de passe. |

---

## 14. Checklist (§13 des standards)

* [x] Responsabilité de `lyxal_auth` (règle des mots de passe d'application) ; contrôle en
  SurrealQL ; l'hôte ne fait que traduire le code.
* [x] Core vérifié (validation, sanitize, security, utils) ; entrées par
  `fn::validation_object_execute` et `fn::sanitize_object_execute` ; aucune règle réécrite ;
  aucun `THROW` pour une donnée invalide ; aucun besoin nouveau.
* [x] Aucune dépendance nouvelle ni circulaire ; aucun paquet permissif vers un paquet AGPL.
* [x] SurrealQL : `$params: object`, `fn::result_ok` / `fn::error_result`, `COMMENT`, moins de
  300 lignes par fonction, écriture principale vérifiée (`AUTH_WRITE_FORBIDDEN`), banc prévu
  (nominal, refus, identités).
* [x] Possibilités SurrealDB évaluées et vérifiées sur `surreal` 3.3.4 (§10).
* [x] Rust : `XxxParams` / résultats nommés, `store.call_fn`, aucun `panic!`, aucun secret
  exposé, aucun `raw_query()` métier, aucun appel HTTP sortant.
* [x] Erreurs : un code `AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED` en master data rejouable.
* [x] Événements : `auth.app_password.created` complété par `fn::auth_mfa_publish` →
  `fn::event_publish` ; aucune donnée personnelle ajoutée ; consommateur inchangé.
* [x] Cryptographie : rien de nouveau.
* [x] Zéro dette : schéma et fonctions réécrits en place, aucun défaut de compatibilité, tous les
  appelants mis à jour (§4), listes de protocoles réunies en une fonction, ce plan supprimé
  après fusion, `ROADMAP.md` tenues ; versions `0.y.z` inchangées.
* [ ] **Validation explicite du CTO** (plan entier, Q1 à Q10).
